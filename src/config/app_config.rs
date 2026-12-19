use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub listen_addr: String,
    pub data_dir: PathBuf,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub chromium_path: String,
    #[serde(default = "default_locale")]
    pub locale: String,
    #[serde(default = "default_timeout_sec")]
    pub preflight_timeout_sec: u64,
    #[serde(default = "default_probe_endpoints")]
    pub probe_endpoints: Vec<String>,
}

fn default_locale() -> String {
    "en-US".to_string()
}

fn default_timeout_sec() -> u64 {
    12
}

pub fn default_probe_endpoints() -> Vec<String> {
    vec![
        "https://ipinfo.io/json".to_string(),
        "https://api.ip.sb/geoip".to_string(),
        "http://ip-api.com/json/?fields=status,message,countryCode,regionName,city,lat,lon,timezone,isp,query".to_string(),
    ]
}

impl AppConfig {
    pub fn default_with_dir(data_dir: PathBuf) -> Self {
        Self {
            listen_addr: "127.0.0.1:17980".to_string(),
            data_dir,
            chromium_path: String::new(),
            locale: default_locale(),
            preflight_timeout_sec: default_timeout_sec(),
            probe_endpoints: default_probe_endpoints(),
        }
    }
}

/// 强制校验控制面监听地址仅限本机回环（127.0.0.1 / ::1 / localhost）。
pub fn validate_loopback_addr(addr: &str) -> Result<()> {
    if let Ok(sock) = addr.parse::<SocketAddr>() {
        if sock.ip().is_loopback() {
            return Ok(());
        }
        return Err(anyhow!(
            "refusing non-loopback listen address {:?}: KuroMask must bind 127.0.0.1",
            addr
        ));
    }
    let Some((host, port_str)) = addr.rsplit_once(':') else {
        return Err(anyhow!("invalid listen address {:?}", addr));
    };
    let _port: u16 = port_str
        .parse()
        .with_context(|| format!("invalid port in {:?}", addr))?;
    if host.eq_ignore_ascii_case("localhost") {
        return Ok(());
    }
    let ip: IpAddr = host
        .trim_matches(|c| c == '[' || c == ']')
        .parse()
        .with_context(|| format!("invalid host in {:?}", addr))?;
    if !ip.is_loopback() {
        return Err(anyhow!(
            "refusing non-loopback listen address {:?}: KuroMask must bind 127.0.0.1",
            addr
        ));
    }
    Ok(())
}

pub fn load_or_init_app_config(data_dir: &Path) -> Result<AppConfig> {
    fs::create_dir_all(data_dir).with_context(|| format!("create data dir {:?}", data_dir))?;
    let cfg_path = data_dir.join("app_config.json");
    if cfg_path.exists() {
        let raw = fs::read_to_string(&cfg_path)?;
        let mut cfg: AppConfig = serde_json::from_str(&raw)?;
        if cfg.data_dir.as_os_str().is_empty() {
            cfg.data_dir = data_dir.to_path_buf();
        }
        if cfg.listen_addr.is_empty() {
            cfg.listen_addr = "127.0.0.1:17980".to_string();
        }
        if cfg.locale.is_empty() {
            cfg.locale = default_locale();
        }
        if cfg.preflight_timeout_sec == 0 {
            cfg.preflight_timeout_sec = default_timeout_sec();
        }
        if cfg.probe_endpoints.is_empty() {
            cfg.probe_endpoints = default_probe_endpoints();
        }
        return Ok(cfg);
    }

    let cfg = AppConfig::default_with_dir(data_dir.to_path_buf());
    save_app_config(&cfg)?;
    Ok(cfg)
}

pub fn save_app_config(cfg: &AppConfig) -> Result<()> {
    fs::create_dir_all(&cfg.data_dir)?;
    let cfg_path = cfg.data_dir.join("app_config.json");
    let raw = serde_json::to_string_pretty(cfg)?;
    fs::write(cfg_path, format!("{}\n", raw))?;
    Ok(())
}
