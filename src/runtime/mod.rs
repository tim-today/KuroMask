pub mod chromium_dl;
pub mod launcher;

use crate::config::AppConfig;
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
    handle: Box<dyn ProcessHandle>,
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

        // 1. 注入当前宿主机真实 CJK 回退字体策略，防止跨系统伪装中文乱码
        cfg.fonts.host_cjk_fallback_policy.enabled = true;
        cfg.fonts.host_cjk_fallback_policy.detected_host_os = self.adapter.os_name().to_string();
        cfg.fonts.host_cjk_fallback_policy.preserved_cjk_fonts =
            self.adapter.host_cjk_fallback_fonts();

        // 2. 启动前出口 IP / 时区 / 语言预检
        let mut preflight_res = None;
        if cfg.network_and_proxy.ip_preflight.enabled
            && !opts.skip_preflight
            && cfg.network_and_proxy.proxy.enabled
        {
            let (default_eps, timeout_sec) = {
                let ac = self.app_cfg.read().unwrap();
                (ac.probe_endpoints.clone(), ac.preflight_timeout_sec)
            };
            let eps = if cfg.network_and_proxy.ip_preflight.probe_endpoints.is_empty() {
                default_eps
            } else {
                cfg.network_and_proxy.ip_preflight.probe_endpoints.clone()
            };
            match run_preflight(&cfg.network_and_proxy.proxy, &eps, timeout_sec).await {
                Ok(mut res) => {
                    apply_preflight_to_profile(&mut cfg, &mut res);
                    if let Ok(updated) = self.store.update(&cfg) {
                        cfg = updated;
                    }
                    preflight_res = Some(res);
                }
                Err(e) => {
                    if cfg.network_and_proxy.ip_preflight.block_on_proxy_error {
                        return Err((format!("Launch blocked (proxy preflight failed): {}", e), None));
                    }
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
        let chromium_bin = self
            .resolve_chromium_path()
            .map_err(|e| (e.to_string(), None))?;
        let engine_kind = chromium_dl::classify_browser_engine(&chromium_bin);

        let ud_dir = self
            .store
            .resolve_user_data_dir(&cfg)
            .map_err(|e| (e.to_string(), None))?;
        std::fs::create_dir_all(&ud_dir).map_err(|e| (e.to_string(), None))?;

        let ext_dirs = if engine_kind == chromium_dl::BrowserEngineKind::StandardChromium {
            self.ext_mgr
                .prepare_profile_extensions(&cfg)
                .map_err(|e| (format!("Prepare extensions failed: {}", e), None))?
        } else {
            // C++ 指纹内核（fingerprint-chromium）与官方 Chrome 均不加载扩展，杜绝任何 --load-extension 痕迹
            Vec::new()
        };

        let runtime_fp_path = self
            .store
            .write_runtime_fingerprint_config(&cfg)
            .map_err(|e| (e.to_string(), None))?;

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

        // 7.5 将目标语言写入 Default/Preferences（确保未打补丁的原生 Chromium 也立即生效 Accept-Language / navigator.languages）
        let _ = launcher::sync_chromium_preferences_locale(&ud_dir, &cfg);

        // 8. 跨平台子进程组拉起（通过环境变量与 Local State 同步语言，绝不追加位置参数防止误开 URL）
        let mut cmd = Command::new(&chromium_bin);
        cmd.args(&plan.args);
        self.adapter.apply_locale_launch_args(
            &mut cmd,
            &cfg.network_and_proxy.locale_and_timezone.intl_locale,
        );
        self.adapter
            .apply_timezone_env(&mut cmd, &cfg.network_and_proxy.locale_and_timezone.timezone);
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
                handle,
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
        let _ = sess.handle.terminate(Duration::from_secs(3));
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
            let _ = sess.handle.terminate(Duration::from_secs(2));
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
