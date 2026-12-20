use crate::config::ProfileConfig;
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

/// 按 Profile 配置构建 Chromium 启动参数（兼容旧调用签名，默认非官方品牌 Chrome）。
/// 硬约束：automation.enabled=false 时严禁出现任何调试端口或自动化标志。
pub fn build_launch_plan(
    cfg: &ProfileConfig,
    user_data_dir: &Path,
    runtime_fp_path: &Path,
    proxy_bridge_addr: Option<&str>,
    extension_dirs: &[PathBuf],
) -> Result<LaunchPlan> {
    build_launch_plan_for_binary(
        cfg,
        user_data_dir,
        runtime_fp_path,
        proxy_bridge_addr,
        extension_dirs,
        false,
    )
}

/// 按目标浏览器二进制类型构建启动参数：
/// - `is_branded_chrome = true`（官方签名 Google Chrome）：进入「原生纯净隔离模式」，
///   **零 `--load-extension` / 零 `--disable-infobars` / 零 `--disable-blink-features` / 零 UA 覆写**，
///   仅保留独立 `--user-data-dir`、代理、语言与会话恢复，完美通过 Google 账号等极严风控登录校验。
/// - `is_branded_chrome = false`（Chrome for Testing / Chromium）：加载零痕迹 Proxy 深度指纹扩展。
pub fn build_launch_plan_for_binary(
    cfg: &ProfileConfig,
    user_data_dir: &Path,
    _runtime_fp_path: &Path,
    proxy_bridge_addr: Option<&str>,
    extension_dirs: &[PathBuf],
    is_branded_chrome: bool,
) -> Result<LaunchPlan> {
    let mut args = vec![
        format!("--user-data-dir={}", user_data_dir.display()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ];

    if !is_branded_chrome {
        args.push("--disable-infobars".to_string());
        args.push("--disable-blink-features=AutomationControlled".to_string());
        args.push("--password-store=basic".to_string());
    }

    // 若已存在历史会话目录，强制恢复上次关闭前的全部标签页（即使上次通过 Stop 或 macOS 关窗退出也无缝恢复且不弹崩溃气泡）
    if user_data_dir.join("Default").join("Sessions").is_dir() {
        args.push("--restore-last-session".to_string());
    }

    if !is_branded_chrome {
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

    let tz = cfg.network_and_proxy.locale_and_timezone.timezone.trim();
    if !tz.is_empty() {
        args.push(format!("--timezone={}", tz));
    }
    let locale = cfg.network_and_proxy.locale_and_timezone.intl_locale.trim();
    if !locale.is_empty() {
        args.push(format!("--lang={}", locale));
    }
    let accept_lang = cfg
        .network_and_proxy
        .locale_and_timezone
        .accept_language
        .trim();
    if !accept_lang.is_empty() {
        args.push(format!("--accept-lang={}", accept_lang));
    }
    if cfg.screen.initial_window_width > 0 && cfg.screen.initial_window_height > 0 {
        args.push(format!(
            "--window-size={},{}",
            cfg.screen.initial_window_width, cfg.screen.initial_window_height
        ));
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
            {
                args.push("--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1".to_string());
            }
        }
    }

    let webrtc_pol = cfg.network_and_proxy.webrtc.policy.trim();
    if !webrtc_pol.is_empty() {
        args.push(format!("--force-webrtc-ip-handling-policy={}", webrtc_pol));
    }

    if !is_branded_chrome && !extension_dirs.is_empty() {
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
