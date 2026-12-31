pub mod chromium_dl;
pub mod launcher;

use crate::config::{AppConfig, BrowserMode};
use crate::extension::ExtensionManager;
use crate::fingerprint::validator::{validate, Severity, ValidationContext, ValidationReport};
use crate::platform::{
    locks::{clean_chromium_locks, cleanup_orphan_chromium_for_user_data_dir},
    PlatformAdapter, ProcessHandle,
};
use crate::proxy::{apply_preflight_to_profile, run_preflight, PreflightResult, ProxyBridge};
use crate::storage::Store;
use anyhow::{anyhow, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, RwLock};
use std::time::Duration;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct StartOptions {
    #[serde(default)]
    pub skip_preflight: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionStatus {
    pub profile_id: String,
    pub running: bool,
    #[serde(default)]
    pub starting: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub started_at: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub proxy_bridge_addr: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub launch_proxy: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub launch_storage: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub launch_engine: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub launch_kernel_version: String,
    pub automation_mode: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub automation_engine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cdp_port: Option<u16>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cdp_endpoint: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cleaned_locks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preflight: Option<PreflightResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationReport>,
}

struct RunningSession {
    status: SessionStatus,
    handle: Option<Box<dyn ProcessHandle>>,
    bridge: Option<ProxyBridge>,
}

pub struct RuntimeManager {
    app_cfg: Arc<RwLock<AppConfig>>,
    adapter: Arc<dyn PlatformAdapter>,
    store: Arc<Store>,
    ext_mgr: Arc<ExtensionManager>,
    sessions: Arc<RwLock<HashMap<String, RunningSession>>>,
    starting: Arc<RwLock<HashSet<String>>>,
}

/// RAII 启动过程锁：确保同一 Profile 在异步预检/建桥/拉起浏览器期间绝不重入，退出作用域自动解锁。
struct StartingGuard {
    starting: Arc<RwLock<HashSet<String>>>,
    profile_id: String,
}

impl Drop for StartingGuard {
    fn drop(&mut self) {
        if let Ok(mut set) = self.starting.write() {
            set.remove(&self.profile_id);
        }
    }
}

impl RuntimeManager {
    pub fn new(
        app_cfg: Arc<RwLock<AppConfig>>,
        adapter: Arc<dyn PlatformAdapter>,
        store: Arc<Store>,
        ext_mgr: Arc<ExtensionManager>,
    ) -> Self {
        Self {
            app_cfg,
            adapter,
            store,
            ext_mgr,
            sessions: Arc::new(RwLock::new(HashMap::new())),
            starting: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    pub fn resolve_chromium_path(&self) -> Result<PathBuf> {
        let (custom, data_dir) = {
            let cfg = self.app_cfg.read().unwrap();
            (cfg.chromium_path.clone(), cfg.data_dir.clone())
        };
        if !custom.trim().is_empty() {
            let p = PathBuf::from(custom.trim());
            if p.is_file() {
                return Ok(p);
            }
        }
        self.adapter.detect_chromium(&data_dir)
    }

    pub fn resolve_profile_browser(&self, mode: BrowserMode) -> Result<PathBuf> {
        match mode {
            BrowserMode::Inherit => self.resolve_chromium_path(),
            BrowserMode::SystemChrome => chromium_dl::detect_system_branded_chrome()
                .ok_or_else(|| anyhow!("System Chrome unavailable. Install Google Chrome first.")),
        }
    }

    /// 按 Profile 的 `browser_mode` 与 `kernel_version` 解析最终可执行文件、内核分类及生效版本号。
    pub fn resolve_profile_browser_for_config(
        &self,
        cfg: &crate::config::ProfileConfig,
    ) -> Result<(PathBuf, chromium_dl::BrowserEngineKind, String)> {
        let data_dir = self.app_cfg.read().unwrap().data_dir.clone();
        if cfg.browser_mode == BrowserMode::SystemChrome {
            let bin = self.resolve_profile_browser(BrowserMode::SystemChrome)?;
            return Ok((bin, chromium_dl::BrowserEngineKind::BrandedGoogleChrome, String::new()));
        }
        let kv = cfg.kernel_version.trim();
        if !kv.is_empty() && !kv.eq_ignore_ascii_case("auto") {
            let bin = chromium_dl::resolve_fp_kernel_by_version(&data_dir, kv).ok_or_else(|| {
                anyhow!(
                    "Bound C++ Fingerprint Kernel v{} is not installed. Download or register it in Settings -> Kernel Library.",
                    kv
                )
            })?;
            let exact_ver = chromium_dl::detect_kernel_version_for_path(&data_dir, &bin)
                .unwrap_or_else(|| kv.to_string());
            return Ok((bin, chromium_dl::BrowserEngineKind::FingerprintChromium, exact_ver));
        }
        let bin = self.resolve_chromium_path()?;
        let kind = chromium_dl::classify_browser_engine_with_data_dir(&data_dir, &bin);
        let ver = if kind == chromium_dl::BrowserEngineKind::FingerprintChromium {
            chromium_dl::detect_kernel_version_for_path(&data_dir, &bin).unwrap_or_default()
        } else {
            String::new()
        };
        Ok((bin, kind, ver))
    }

    #[allow(unreachable_code)]
    pub async fn start(
        &self,
        profile_id: &str,
        opts: StartOptions,
    ) -> Result<SessionStatus, (String, Option<SessionStatus>)> {
        // 原子获取单 Profile 启动过程锁，彻底杜绝并发双击或重复请求导致同一环境启动多个实例
        {
            let sessions = self.sessions.read().unwrap();
            if sessions.contains_key(profile_id) {
                return Err(("profile is already running".to_string(), None));
            }
            let mut starting = self.starting.write().unwrap();
            if starting.contains(profile_id) {
                return Err(("profile is already starting, please wait".to_string(), None));
            }
            starting.insert(profile_id.to_string());
        }
        let _start_guard = StartingGuard {
            starting: Arc::clone(&self.starting),
            profile_id: profile_id.to_string(),
        };

        let mut cfg = self
            .store
            .get(profile_id)
            .map_err(|e| (e.to_string(), None))?;

        #[cfg(target_os = "android")]
        {
            let px = &mut cfg.network_and_proxy.proxy;
            if px.enabled {
                px.local_bridge_enabled = true;
            }
            let mut preflight_res = None;
            if !opts.skip_preflight {
                let (default_eps, timeout_sec) = {
                    let ac = self.app_cfg.read().unwrap();
                    (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
                };
                let eps = if cfg.network_and_proxy.ip_preflight.probe_endpoints.is_empty() {
                    default_eps
                } else {
                    cfg.network_and_proxy.ip_preflight.probe_endpoints.clone()
                };
                let effective_timeout = timeout_sec.max(6);
                if let Ok(mut res) =
                    run_preflight(&cfg.network_and_proxy.proxy, &eps, effective_timeout).await
                {
                    apply_preflight_to_profile(&mut cfg, &mut res);
                    if let Ok(updated) = self.store.update(&cfg) {
                        cfg = updated;
                    }
                    preflight_res = Some(res);
                }
            }
            let mut bridge: Option<ProxyBridge> = None;
            let mut bridge_addr = String::new();
            if cfg.network_and_proxy.proxy.enabled && cfg.network_and_proxy.proxy.protocol != "direct" {
                let b = ProxyBridge::start(cfg.network_and_proxy.proxy.clone())
                    .await
                    .map_err(|e| (format!("Start local proxy bridge failed: {}", e), None))?;
                bridge_addr = b.addr_string();
                bridge = Some(b);
            }
            let status = SessionStatus {
                profile_id: profile_id.to_string(),
                running: true,
                starting: false,
                pid: Some(std::process::id()),
                started_at: Local::now().to_rfc3339(),
                proxy_bridge_addr: bridge_addr,
                launch_proxy: if cfg.network_and_proxy.proxy.enabled {
                    format!(
                        "{}://{}:{}",
                        cfg.network_and_proxy.proxy.protocol,
                        cfg.network_and_proxy.proxy.host,
                        cfg.network_and_proxy.proxy.port
                    )
                } else {
                    "direct".into()
                },
                launch_storage: "android_webview_isolated".into(),
                launch_engine: "android_webview".into(),
                launch_kernel_version: "Android Built-in".into(),
                automation_mode: false,
                automation_engine: String::new(),
                cdp_port: None,
                cdp_endpoint: String::new(),
                cleaned_locks: Vec::new(),
                preflight: preflight_res,
                validation: None,
            };
            self.sessions.write().unwrap().insert(
                profile_id.to_string(),
                RunningSession {
                    status: status.clone(),
                    handle: None,
                    bridge,
                },
            );
            return Ok(status);
        }

        let native = cfg.browser_mode.is_native();
        let (chromium_bin, engine_kind, launch_kernel_version) = self
            .resolve_profile_browser_for_config(&cfg)
            .map_err(|e| (e.to_string(), None))?;
        let px = &mut cfg.network_and_proxy.proxy;
        if px.enabled && px.protocol.eq_ignore_ascii_case("https") && !px.tls_cert_sha256.is_empty() {
            px.local_bridge_enabled = true;
        }
        // Check ownership before preflight can update profile data.
        let ud_dir = self.store.resolve_user_data_dir(&cfg).map_err(|e| (e.to_string(), None))?;

        // 1. 注入当前宿主机真实 CJK 回退字体策略，防止跨系统伪装中文乱码
        cfg.fonts.host_cjk_fallback_policy.enabled = true;
        cfg.fonts.host_cjk_fallback_policy.detected_host_os = self.adapter.os_name().to_string();
        cfg.fonts.host_cjk_fallback_policy.preserved_cjk_fonts =
            self.adapter.host_cjk_fallback_fonts();

        // 2. 启动前强制自动出口 IP / 时区 / 地理位置预检：
        // 无论是否配置代理、也不论此前是否手动点过“预检 IP”，每次正常启动都必须先实时探测最新出口 IP，
        // 拿到结果并对齐时区与经纬度后再拉起浏览器，彻底杜绝残留旧时区/旧位置导致指纹不一致。
        let mut preflight_res = None;
        let proxy_enabled = cfg.network_and_proxy.proxy.enabled;
        if !opts.skip_preflight {
            let (default_eps, timeout_sec) = {
                let ac = self.app_cfg.read().unwrap();
                (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
            };
            let eps = if cfg.network_and_proxy.ip_preflight.probe_endpoints.is_empty() {
                default_eps
            } else {
                cfg.network_and_proxy.ip_preflight.probe_endpoints.clone()
            };
            let effective_timeout = timeout_sec.max(6);
            match run_preflight(&cfg.network_and_proxy.proxy, &eps, effective_timeout).await {
                Ok(mut res) => {
                    apply_preflight_to_profile(&mut cfg, &mut res);
                    if let Ok(updated) = self.store.update(&cfg) {
                        cfg = updated;
                    }
                    preflight_res = Some(res);
                }
                Err(e) => {
                    return Err((
                        format!(
                            "Launch blocked: automatic exit IP preflight failed (timezone/location could not be aligned): {}",
                            e
                        ),
                        None,
                    ));
                }
            }
        }

        // 3. 启动本地零 MITM 透明认证代理桥
        let mut bridge: Option<ProxyBridge> = None;
        let mut bridge_addr = String::new();
        if cfg.network_and_proxy.proxy.enabled && cfg.network_and_proxy.proxy.local_bridge_enabled {
            let b = ProxyBridge::start(cfg.network_and_proxy.proxy.clone())
                .await
                .map_err(|e| (format!("Start local proxy bridge failed: {}", e), None))?;
            bridge_addr = b.addr_string();
            bridge = Some(b);
        }

        // 4. 探测浏览器内核并准备独立 user_data 与扩展目录
        std::fs::create_dir_all(&ud_dir).map_err(|e| (e.to_string(), None))?;

        let ext_dirs = if !native && engine_kind == chromium_dl::BrowserEngineKind::StandardChromium {
            self.ext_mgr
                .prepare_profile_extensions(&cfg)
                .map_err(|e| (format!("Prepare extensions failed: {}", e), None))?
        } else {
            // C++ 指纹内核（fingerprint-chromium）与官方 Chrome 均不加载扩展，杜绝任何 --load-extension 痕迹
            Vec::new()
        };

        let runtime_fp_path = if native {
            PathBuf::new()
        } else {
            self.store.write_runtime_fingerprint_config(&cfg)
                .map_err(|e| (e.to_string(), None))?
        };

        // 5. 按内核类型构建最优启动参数
        let plan = launcher::build_launch_plan_for_engine(
            &cfg,
            &ud_dir,
            &runtime_fp_path,
            if bridge_addr.is_empty() {
                None
            } else {
                Some(bridge_addr.as_str())
            },
            &ext_dirs,
            engine_kind,
        )
        .map_err(|e| (e.to_string(), None))?;

        // 6. R01~R16 防关联一致性强校验
        let existing_seeds = self.store.all_seeds(profile_id).unwrap_or_default();
        let host_cjk = self.adapter.host_cjk_fallback_fonts();
        let report = validate(
            &cfg,
            &ValidationContext {
                host_os: self.adapter.os_name(),
                host_cjk_fonts: &host_cjk,
                existing_seeds: Some(&existing_seeds),
                launch_args: &plan.args,
            },
        );
        if report.blocked {
            let blocks = report
                .issues
                .iter()
                .filter(|i| i.severity == Severity::Block)
                .count();
            let fail_st = SessionStatus {
                profile_id: profile_id.to_string(),
                running: false,
                starting: false,
                pid: None,
                started_at: String::new(),
                proxy_bridge_addr: String::new(),
                launch_proxy: String::new(),
                launch_engine: String::new(),
                launch_kernel_version: String::new(),
                launch_storage: String::new(),
                automation_mode: cfg.automation.enabled,
                automation_engine: String::new(),
                cdp_port: None,
                cdp_endpoint: String::new(),
                cleaned_locks: Vec::new(),
                preflight: preflight_res,
                validation: Some(report),
            };
            return Err((
                format!("Launch blocked by {} anti-association consistency rule(s)", blocks),
                Some(fail_st),
            ));
        }

        // 7. 清理残留孤立进程（防止 macOS 关窗残留复用失效代理端口）并清理单例锁文件
        let _cleaned_orphans = cleanup_orphan_chromium_for_user_data_dir(&ud_dir);
        let cleaned_locks = if cfg.storage.clean_locks_on_start {
            clean_chromium_locks(&ud_dir).unwrap_or_default()
        } else {
            Vec::new()
        };

        let mut cmd = Command::new(&chromium_bin);
        cmd.args(&plan.args);
        if !native {
            let _ = launcher::sync_chromium_preferences_locale(&ud_dir, &cfg);
            #[cfg(target_os = "macos")]
            if engine_kind == chromium_dl::BrowserEngineKind::FingerprintChromium {
                sync_macos_chromium_bundle_locale(
                    &chromium_bin,
                    &cfg.network_and_proxy.locale_and_timezone.intl_locale,
                    &cfg.network_and_proxy.locale_and_timezone.languages,
                );
            }
            self.adapter.apply_locale_launch_args(
                &mut cmd,
                &cfg.network_and_proxy.locale_and_timezone.intl_locale,
            );
            // 仅当有可靠时区（已启用代理、已关闭自动对齐、或刚通过出口 IP 预检对齐）时注入 TZ 环境变量；
            // 直连且离线未完成预检时沿用宿主机系统时区，避免硬塞假时区与出口 IP 冲突。
            let tz_verified = proxy_enabled
                || !cfg.network_and_proxy.locale_and_timezone.auto_align_with_exit_ip
                || preflight_res.is_some()
                || !cfg.network_and_proxy.ip_preflight.last_exit_ip.is_empty();
            if tz_verified {
                self.adapter.apply_timezone_env(
                    &mut cmd,
                    &cfg.network_and_proxy.locale_and_timezone.timezone,
                );
            }
        }
        self.adapter.configure_process_group(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| (format!("Spawn Chromium failed: {}", e), None))?;
        let handle = self
            .adapter
            .attach_process_handle(&child)
            .map_err(|e| (format!("Attach process handle failed: {}", e), None))?;
        let pid = handle.pid();

        let status = SessionStatus {
            profile_id: profile_id.to_string(),
            running: true,
            starting: false,
            pid: Some(pid),
            started_at: Local::now().to_rfc3339(),
            proxy_bridge_addr: bridge_addr,
            launch_engine: match cfg.browser_mode {
                BrowserMode::Inherit => engine_kind.as_str(),
                BrowserMode::SystemChrome => "system_chrome",
            }.into(),
            launch_kernel_version,
            launch_storage: cfg.storage.user_data_dir_rel.clone(),
            launch_proxy: {
                let px = &cfg.network_and_proxy.proxy;
                if px.enabled {
                    let tls = if px.protocol.eq_ignore_ascii_case("https") && px.local_bridge_enabled {
                        if px.tls_cert_sha256.is_empty() { " · WebPKI" } else { " · SHA-256 pin" }
                    } else { "" };
                    format!("{}://{}:{}{}", px.protocol, px.host, px.port, tls)
                } else {
                    "direct".into()
                }
            },
            automation_mode: cfg.automation.enabled,
            automation_engine: if cfg.automation.enabled {
                cfg.automation.engine.clone()
            } else {
                String::new()
            },
            cdp_port: if cfg.automation.enabled && plan.cdp_port > 0 {
                Some(plan.cdp_port)
            } else {
                None
            },
            cdp_endpoint: if cfg.automation.enabled && plan.cdp_port > 0 {
                format!("http://127.0.0.1:{}", plan.cdp_port)
            } else {
                String::new()
            },
            cleaned_locks,
            preflight: preflight_res,
            validation: Some(report),
        };

        self.sessions.write().unwrap().insert(
            profile_id.to_string(),
            RunningSession {
                status: status.clone(),
                handle: Some(handle),
                bridge,
            },
        );

        // 后台监控子进程退出，自动清理会话状态与本地代理桥
        let sessions_arc = Arc::clone(&self.sessions);
        let pid_key = profile_id.to_string();
        std::thread::spawn(move || {
            let _ = child.wait();
            if let Ok(mut map) = sessions_arc.write() {
                if let Some(mut sess) = map.remove(&pid_key) {
                    if let Some(mut b) = sess.bridge.take() {
                        b.stop();
                    }
                }
            }
        });

        Ok(status)
    }

    pub fn stop(&self, profile_id: &str) -> Result<()> {
        let sess_opt = self.sessions.write().unwrap().remove(profile_id);
        let Some(mut sess) = sess_opt else {
            return Err(anyhow!("profile is not running"));
        };
        if let Some(h) = sess.handle.as_ref() {
            let _ = h.terminate(Duration::from_secs(3));
        }
        if let Some(mut b) = sess.bridge.take() {
            b.stop();
        }
        Ok(())
    }

    pub fn stop_all(&self) {
        let drained: Vec<RunningSession> = {
            let mut map = self.sessions.write().unwrap();
            map.drain().map(|(_, v)| v).collect()
        };
        for mut sess in drained {
            if let Some(h) = sess.handle.as_ref() {
                let _ = h.terminate(Duration::from_secs(2));
            }
            if let Some(mut b) = sess.bridge.take() {
                b.stop();
            }
        }
    }

    pub fn status(&self, profile_id: &str) -> SessionStatus {
        if let Some(s) = self.sessions.read().unwrap().get(profile_id) {
            return s.status.clone();
        }
        let is_starting = self.starting.read().unwrap().contains(profile_id);
        SessionStatus {
            profile_id: profile_id.to_string(),
            running: false,
            starting: is_starting,
            pid: None,
            started_at: String::new(),
            proxy_bridge_addr: String::new(),
            launch_proxy: String::new(),
            launch_engine: String::new(),
            launch_kernel_version: String::new(),
            launch_storage: String::new(),
            automation_mode: false,
            automation_engine: String::new(),
            cdp_port: None,
            cdp_endpoint: String::new(),
            cleaned_locks: Vec::new(),
            preflight: None,
            validation: None,
        }
    }

    pub fn running_count(&self) -> usize {
        self.sessions.read().unwrap().len()
    }
}

/// macOS 专用：在启动 C++ 指纹内核（`org.chromium.Chromium`）前，同步该应用专属的 Cocoa `AppleLanguages` 与 `AppleLocale`，
/// 使 Chromium 渲染进程的 ICU 默认区域设置（`Intl.DateTimeFormat().resolvedOptions().locale`）与 `navigator.languages` / `Accept-Language` 100% 一致，
/// 彻底消除 BrowserScan 的 Internationalization API 语言冲突（同时绝不触碰用户个人 `com.google.Chrome` 域，也不传 `-AppleLanguages` 避免打开 `http://(en-us)/`）。
#[cfg(target_os = "macos")]
fn sync_macos_chromium_bundle_locale(
    chromium_bin: &std::path::Path,
    intl_locale: &str,
    languages: &[String],
) {
    let loc = intl_locale.trim();
    if loc.is_empty() {
        return;
    }
    // 从 <App>.app/Contents/Info.plist 提取 CFBundleIdentifier（回退 org.chromium.Chromium）
    let mut bundle_id = "org.chromium.Chromium".to_string();
    if let Some(contents_dir) = chromium_bin.parent().and_then(|p| p.parent()) {
        let plist = contents_dir.join("Info.plist");
        if plist.is_file() {
            if let Ok(out) = Command::new("defaults")
                .args(["read", &plist.to_string_lossy(), "CFBundleIdentifier"])
                .output()
            {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !s.is_empty() {
                        bundle_id = s;
                    }
                }
            }
        }
    }
    // 安全保护：绝不修改用户本机官方 Google Chrome 的偏好域
    if bundle_id.to_ascii_lowercase().starts_with("com.google.chrome") {
        return;
    }

    let apple_locale = loc.replace('-', "_");
    let mut arr: Vec<String> = languages
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if arr.is_empty() {
        arr.push(loc.to_string());
    } else if !arr[0].eq_ignore_ascii_case(loc) {
        arr.insert(0, loc.to_string());
    }

    let mut cmd_langs = Command::new("defaults");
    cmd_langs
        .args(["write", &bundle_id, "AppleLanguages", "-array"])
        .args(&arr);
    let _ = cmd_langs.status();

    let _ = Command::new("defaults")
        .args(["write", &bundle_id, "AppleLocale", &apple_locale])
        .status();
}
