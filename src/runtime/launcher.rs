use crate::config::ProfileConfig;
use crate::runtime::chromium_dl::BrowserEngineKind;
use anyhow::{anyhow, Result};
use serde_json::{Map, Value};
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub args: Vec<String>,
    pub cdp_port: u16,
}

/// 将 16 进制确定性 `fingerprint_seed` 稳定映射为正有符号 31 位整数（1..=2_147_483_647），
/// 供 `fingerprint-chromium` C++ 内核使用。
/// 注意：上游 C++ 源码在 `GetChromiumVersion()` / `GetPlatformVersion()` 中使用有符号 `base::StringToInt(..., &seed)`，
/// 若超过 `i32::MAX`（2,147,483,647）会解析失败退化为 `seed = 0`，因此必须掩码 `& 0x7FFF_FFFF`。
pub fn derive_u32_seed(seed_str: &str) -> u32 {
    let cleaned = seed_str.trim();
    if cleaned.len() >= 8 {
        if let Ok(v) = u32::from_str_radix(&cleaned[..8], 16) {
            let clamped = v & 0x7FFF_FFFF;
            return if clamped == 0 { 1 } else { clamped };
        }
    }
    // FNV-1a 32-bit fallback
    let mut h: u32 = 2166136261;
    for b in cleaned.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    let clamped = h & 0x7FFF_FFFF;
    if clamped == 0 { 1 } else { clamped }
}

/// 按 Profile 配置构建 Chromium 启动参数（兼容旧调用签名，默认 StandardChromium）。
/// 硬约束：automation.enabled=false 时严禁出现任何调试端口或自动化标志。
pub fn build_launch_plan(
    cfg: &ProfileConfig,
    user_data_dir: &Path,
    runtime_fp_path: &Path,
    proxy_bridge_addr: Option<&str>,
    extension_dirs: &[PathBuf],
) -> Result<LaunchPlan> {
    build_launch_plan_for_engine(
        cfg,
        user_data_dir,
        runtime_fp_path,
        proxy_bridge_addr,
        extension_dirs,
        BrowserEngineKind::StandardChromium,
    )
}

pub fn build_launch_plan_for_binary(
    cfg: &ProfileConfig,
    user_data_dir: &Path,
    runtime_fp_path: &Path,
    proxy_bridge_addr: Option<&str>,
    extension_dirs: &[PathBuf],
    is_branded_chrome: bool,
) -> Result<LaunchPlan> {
    let kind = if is_branded_chrome {
        BrowserEngineKind::BrandedGoogleChrome
    } else {
        BrowserEngineKind::StandardChromium
    };
    build_launch_plan_for_engine(
        cfg,
        user_data_dir,
        runtime_fp_path,
        proxy_bridge_addr,
        extension_dirs,
        kind,
    )
}

/// 按目标浏览器内核类型构建最优启动参数：
/// - `FingerprintChromium`（开源 C++ 指纹内核）：**零 `--load-extension` / 零 JS 注入 / 零自动化标志**，
///   所有指纹（Canvas/WebGL/Audio/硬件/OS/Brand/时区）通过 C++ 原生命令行标志驱动。
/// - `BrandedGoogleChrome`（官方签名 Google Chrome）：原生纯净隔离模式，零扩展零自动化标志。
/// - `StandardChromium`（Chrome for Testing / 普通 Chromium）：加载 Proxy 隐身 MV3 扩展层。
pub fn build_launch_plan_for_engine(
    cfg: &ProfileConfig,
    user_data_dir: &Path,
    _runtime_fp_path: &Path,
    proxy_bridge_addr: Option<&str>,
    extension_dirs: &[PathBuf],
    engine_kind: BrowserEngineKind,
) -> Result<LaunchPlan> {
    let native = cfg.browser_mode.is_native();
    if native && engine_kind == BrowserEngineKind::FingerprintChromium {
        return Err(anyhow!("Native mode requires an unmodified Chrome installation"));
    }
    let is_branded_chrome = engine_kind == BrowserEngineKind::BrandedGoogleChrome;
    let is_fp_chromium = engine_kind == BrowserEngineKind::FingerprintChromium;

    let mut args = vec![
        format!("--user-data-dir={}", user_data_dir.display()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ];

    if !native && engine_kind == BrowserEngineKind::StandardChromium {
        args.push("--disable-infobars".to_string());
        args.push("--disable-blink-features=AutomationControlled".to_string());
        args.push("--password-store=basic".to_string());
    }

    // 若已存在历史会话目录，强制恢复上次关闭前的全部标签页（即使上次通过 Stop 或 macOS 关窗退出也无缝恢复且不弹崩溃气泡）
    if user_data_dir.join("Default").join("Sessions").is_dir() {
        args.push("--restore-last-session".to_string());
    }

    if is_fp_chromium {
        // C++ 内核级指纹隔离标志（零 JS 原型篡改、零 --load-extension）：
        // 1. seed 严格落在 1..=i32::MAX，确保 C++ base::StringToInt 与 StringToUint 100% 一致；
        // 2. macOS 下按 seed 从「真实在售 Apple Silicon 机型表 (GPU型号, 真实核心数)」成套派生
        //    --fingerprint-gpu-model / --fingerprint-hardware-concurrency / --fingerprint-platform-version，
        //    彻底杜绝 C++ 默认 seed%15 抽到 "8核 M3 Max / 8核 A18 Pro / macOS 27.0.0" 等矛盾组合触发 PixelScan Masking detected；
        // 3. --fingerprint-device-memory 严格遵守 W3C Chrome 上限（<= 8 GB），避免返回 16/32 违反规范；
        // 4. 使用 --fingerprint-brand=Chrome 且不篡改大版本号（零 Version Lie）。
        let seed_u32 = derive_u32_seed(&cfg.fingerprint_seed);
        args.push(format!("--fingerprint={}", seed_u32));

        let plat = cfg.os_and_ua.target_os.trim().to_ascii_lowercase();
        let is_intel_mac_host = cfg!(all(target_os = "macos", target_arch = "x86_64"));

        // Intel x86_64 macOS 宿主机运行 macOS 环境时的关键防检测策略：
        // 上游 fingerprint-chromium 传入 --fingerprint-platform=macos 会把 WebGL 厂商/渲染篡改为 "Apple M1..M5" 且把架构改为 "arm"，
        // 但底层 WebGL Report（60+ 项硬件极限、缺少 ASTC 扩展、WebGPU adapter）仍是真实 Intel/AMD 显卡，会被 BrowserScan 立即标红！
        // 因此在 Intel Mac 上保留原生 x86 架构与原生 GPU 厂商/渲染（--disable-spoofing=gpu），
        // 同时继续通过 --fingerprint=<seed> 对 Canvas / WebGL readPixels / Audio / CPU 核数 / 补丁版本做独立 C++ 隔离。
        if plat == "macos" && is_intel_mac_host {
            args.push("--fingerprint-brand=Chrome".to_string());
            args.push("--disable-spoofing=gpu".to_string());
            const INTEL_MAC_CORES: &[u32] = &[4, 6, 8, 12, 16];
            let cores = INTEL_MAC_CORES[(seed_u32 as usize) % INTEL_MAC_CORES.len()];
            args.push(format!("--fingerprint-hardware-concurrency={}", cores));
            args.push("--fingerprint-device-memory=8".to_string());
        } else {
            if matches!(plat.as_str(), "macos" | "windows" | "linux") {
                args.push(format!("--fingerprint-platform={}", plat));
            }
            args.push("--fingerprint-brand=Chrome".to_string());

            if plat == "macos" {
                // Apple Silicon 真机：真实 Apple M 芯片与 CPU 核数强绑定表（均符合现实量产规格，零畸形搭配）
                const REAL_MAC_PROFILES: &[(&str, u32)] = &[
                    ("M1", 8),
                    ("M2", 8),
                    ("M3", 8),
                    ("M4", 10),
                    ("M2 Pro", 10),
                    ("M3 Pro", 11),
                    ("M3 Pro", 12),
                    ("M4 Pro", 12),
                    ("M4 Pro", 14),
                ];
                // 排除未发布/极罕见的 27.0.0，仅使用与 Chromium 148~152 同期真实的 macOS 稳定版本
                const REAL_MAC_VERSIONS: &[&str] = &[
                    "15.7.9", "15.8.0", "26.5.1", "26.5.2", "26.6.0", "26.6.1", "26.6.2",
                ];
                let (gpu_model, cores) =
                    REAL_MAC_PROFILES[(seed_u32 as usize) % REAL_MAC_PROFILES.len()];
                let mac_ver =
                    REAL_MAC_VERSIONS[((seed_u32 as usize) / 7) % REAL_MAC_VERSIONS.len()];
                args.push(format!("--fingerprint-gpu-model={}", gpu_model));
                args.push(format!("--fingerprint-hardware-concurrency={}", cores));
                args.push(format!("--fingerprint-platform-version={}", mac_ver));
                // W3C Device Memory 规范在真实 Chrome 中最高上报 8 GB
                args.push("--fingerprint-device-memory=8".to_string());
            } else {
                if cfg.hardware.hardware_concurrency > 0 {
                    args.push(format!(
                        "--fingerprint-hardware-concurrency={}",
                        cfg.hardware.hardware_concurrency
                    ));
                }
                if cfg.hardware.device_memory >= 1.0 {
                    let raw = cfg.hardware.device_memory.round() as u32;
                    let mem = match raw {
                        0..=2 => 2,
                        3..=4 => 4,
                        _ => 8,
                    };
                    args.push(format!("--fingerprint-device-memory={}", mem));
                }
            }
        }
    } else if !native && engine_kind == BrowserEngineKind::StandardChromium {
        let ua = cfg.os_and_ua.user_agent.trim();
        if !ua.is_empty() {
            args.push(format!("--user-agent={}", ua));
        }
        if cfg.screen.device_scale_factor > 0.0 {
            args.push(format!(
                "--force-device-scale-factor={}",
                cfg.screen.device_scale_factor
            ));
        }
    }

    if !native {
        let tz = cfg.network_and_proxy.locale_and_timezone.timezone.trim();
        let tz_safe = cfg.network_and_proxy.proxy.enabled
            || !cfg.network_and_proxy.locale_and_timezone.auto_align_with_exit_ip
            || !cfg.network_and_proxy.ip_preflight.last_exit_ip.is_empty();
        // 官方 Chrome 不识别自定义 --timezone（仅靠 TZ 环境变量），仅对 C++ 指纹内核与标准 Chromium 传入 --timezone
        if !tz.is_empty() && tz_safe && !is_branded_chrome {
            args.push(format!("--timezone={}", tz));
        }
        let locale = cfg.network_and_proxy.locale_and_timezone.intl_locale.trim();
        if !locale.is_empty() {
            args.push(format!("--lang={}", locale));
        }
        // 注意：不在官方 Chrome 或 C++ 指纹内核上传入非标准的 --accept-lang，语言优先级已通过 Default/Preferences 同步
        if engine_kind == BrowserEngineKind::StandardChromium {
            let accept_lang = cfg
                .network_and_proxy
                .locale_and_timezone
                .accept_language
                .trim();
            if !accept_lang.is_empty() {
                args.push(format!("--accept-lang={}", accept_lang));
            }
        }
        if cfg.screen.initial_window_width > 0 && cfg.screen.initial_window_height > 0 {
            args.push(format!(
                "--window-size={},{}",
                cfg.screen.initial_window_width, cfg.screen.initial_window_height
            ));
        }
    }

    if cfg.network_and_proxy.proxy.enabled {
        if let Some(addr) = proxy_bridge_addr {
            // 统一使用本地 HTTP CONNECT 桥（--proxy-server=http://127.0.0.1:<port>）：
            // 1. Chromium 对 HTTP 代理天然走远端域名解析（CONNECT host:443），零本地 DNS 泄露；
            // 2. 无需 --host-resolver-rules，彻底消除官方 Chrome 顶部“不受支持的命令行标记”警告栏与 DNS/DoH 兼容问题。
            args.push(format!("--proxy-server=http://{}", addr));
        } else {
            let px = &cfg.network_and_proxy.proxy;
            args.push(format!("--proxy-server={}://{}:{}", px.protocol, px.host, px.port));
            if cfg.network_and_proxy.proxy.remote_dns
                && px.protocol.eq_ignore_ascii_case("socks5")
                && !is_branded_chrome
                && !is_fp_chromium
            {
                args.push("--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1".to_string());
            }
        }
    }

    // 仅在启用代理时强制限制非代理 UDP，避免直连模式下 WebRTC 行为异常
    let webrtc_pol = cfg.network_and_proxy.webrtc.policy.trim();
    if cfg.network_and_proxy.proxy.enabled && !webrtc_pol.is_empty() {
        if is_fp_chromium && webrtc_pol == "disable_non_proxied_udp" {
            args.push("--disable-non-proxied-udp".to_string());
        }
        args.push(format!("--force-webrtc-ip-handling-policy={}", webrtc_pol));
    }

    if !native && engine_kind == BrowserEngineKind::StandardChromium && !extension_dirs.is_empty() {
        let joined = extension_dirs
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(",");
        args.push(format!("--disable-extensions-except={}", joined));
        args.push(format!("--load-extension={}", joined));
    }

    let mut cdp_port = 0u16;
    if cfg.automation.enabled {
        let port = if cfg.automation.cdp_port > 0 {
            cfg.automation.cdp_port
        } else {
            allocate_loopback_port()?
        };
        cdp_port = port;
        args.push("--remote-debugging-address=127.0.0.1".to_string());
        args.push(format!("--remote-debugging-port={}", port));
    } else {
        for a in &args {
            let l = a.to_ascii_lowercase();
            if l.starts_with("--remote-debugging") || l.starts_with("--enable-automation") {
                return Err(anyhow!(
                    "purity violation: unexpected automation flag {:?} when automation.enabled=false",
                    a
                ));
            }
        }
    }

    Ok(LaunchPlan { args, cdp_port })
}

fn allocate_loopback_port() -> Result<u16> {
    let ln = TcpListener::bind("127.0.0.1:0")?;
    Ok(ln.local_addr()?.port())
}

/// 启动前将目标语言与标签页自动恢复策略写入 `<user_data_dir>/Default/Preferences`（安全增量合并，不破坏现有书签/扩展），
/// 确保原生 Chromium 既对齐 HTTP Accept-Language / navigator.languages，又在下次启动时自动恢复上次关闭前的全部标签页。
pub fn sync_chromium_preferences_locale(user_data_dir: &Path, cfg: &ProfileConfig) -> Result<()> {
    let default_dir = user_data_dir.join("Default");
    fs::create_dir_all(&default_dir)?;
    let prefs_path = default_dir.join("Preferences");

    let mut root: Map<String, Value> = if prefs_path.is_file() {
        fs::read_to_string(&prefs_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    } else {
        Map::new()
    };

    // 1. 启用“继续浏览上次打开的标签页”(restore_on_startup = 1)；不覆写 exit_type 以免阻止 --restore-last-session 恢复异常退出会话
    let session_obj = root
        .entry("session".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Some(m) = session_obj.as_object_mut() {
        m.insert("restore_on_startup".to_string(), Value::Number(1.into()));
    }

    // 2. 同步浏览器默认语言与 Accept-Language
    let lt = &cfg.network_and_proxy.locale_and_timezone;
    let lang_list = if !lt.languages.is_empty() {
        lt.languages.join(",")
    } else if !lt.intl_locale.trim().is_empty() {
        lt.intl_locale.trim().to_string()
    } else {
        String::new()
    };
    if !lang_list.is_empty() {
        let intl_obj = root
            .entry("intl".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(m) = intl_obj.as_object_mut() {
            m.insert("accept_languages".to_string(), Value::String(lang_list.clone()));
            m.insert("selected_languages".to_string(), Value::String(lang_list));
        }
    }

    let tmp = prefs_path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&Value::Object(root))?)?;
    fs::rename(&tmp, &prefs_path)?;

    // 3. 增量写入 <user_data_dir>/Local State 的 intl.app_locale（避免使用 -AppleLanguages 导致 Chromium 打开 http://(en-us)/）
    let app_locale = lt.intl_locale.trim();
    if !app_locale.is_empty() {
        let local_state_path = user_data_dir.join("Local State");
        let mut ls_root: Map<String, Value> = if local_state_path.is_file() {
            fs::read_to_string(&local_state_path)
                .ok()
                .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
                .and_then(|v| v.as_object().cloned())
                .unwrap_or_default()
        } else {
            Map::new()
        };
        let intl_ls = ls_root
            .entry("intl".to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(m) = intl_ls.as_object_mut() {
            m.insert("app_locale".to_string(), Value::String(app_locale.to_string()));
        }
        let ls_tmp = local_state_path.with_extension("tmp");
        fs::write(&ls_tmp, serde_json::to_string_pretty(&Value::Object(ls_root))?)?;
        fs::rename(&ls_tmp, &local_state_path)?;
    }
    Ok(())
}
