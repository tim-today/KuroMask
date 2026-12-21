use crate::config::{ProfileConfig, ProxyConfig};
use crate::proxy::ProxyBridge;
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use serde::Serialize;
use serde_json::Value;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize)]
pub struct PreflightResult {
    pub ok: bool,
    pub exit_ip: String,
    pub country_code: String,
    pub region: String,
    pub city: String,
    pub isp: String,
    pub timezone: String,
    pub latitude: f64,
    pub longitude: f64,
    pub accept_language: String,
    pub languages: Vec<String>,
    pub intl_locale: String,
    pub endpoint_used: String,
    pub latency_ms: u128,
    pub aligned: bool,
    pub checked_at: String,
}

/// 通过零 MITM 本地桥路由出口 IP / 地理 / 时区探测（兼容带账密 SOCKS5 / HTTP / HTTPS）。
pub async fn run_preflight(
    px: &ProxyConfig,
    endpoints: &[String],
    timeout_sec: u64,
) -> Result<PreflightResult> {
    let fallback_eps = vec![
        "https://ipinfo.io/json".to_string(),
        "http://ip-api.com/json/?fields=status,message,countryCode,regionName,city,lat,lon,timezone,isp,query".to_string(),
        "https://ipwho.is/".to_string(),
        "https://ifconfig.co/json".to_string(),
        "https://api.ip.sb/geoip".to_string(),
    ];
    let mut eps: Vec<String> = if endpoints.is_empty() {
        fallback_eps.clone()
    } else {
        let mut merged = endpoints.to_vec();
        // 先验证用户配置的端点，失败后再尝试内置快速端点。
        for f in [
            "https://ipinfo.io/json",
            "http://ip-api.com/json/?fields=status,message,countryCode,regionName,city,lat,lon,timezone,isp,query",
            "https://ipwho.is/",
            "https://ifconfig.co/json",
        ] {
            if !endpoints.iter().any(|e| e == f) {
                merged.push(f.to_string());
            }
        }
        merged
    };
    eps.dedup();

    let mut temp_bridge: Option<ProxyBridge> = None;
    let per_req_timeout = timeout_sec.clamp(4, 8);
    let mut builder = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(per_req_timeout.min(5)))
        .timeout(Duration::from_secs(per_req_timeout))
        .user_agent("curl/8.7.1");

    if px.enabled && !px.protocol.eq_ignore_ascii_case("direct") {
        if px.protocol.eq_ignore_ascii_case("https") {
            tokio::time::timeout(
                Duration::from_secs(timeout_sec.max(5)),
                crate::proxy::bridge::connect_upstream_https_stream(px),
            ).await.context("HTTPS proxy TLS handshake timed out")??;
        }
        let bridge = ProxyBridge::start(px.clone()).await?;
        let socks_url = format!("socks5h://{}", bridge.addr_string());
        builder = builder.proxy(reqwest::Proxy::all(&socks_url)?);
        temp_bridge = Some(bridge);
    }
    // 直连模式不调用 .no_proxy()，与 Chromium 默认行为一致：自动沿用系统代理或 TUN，
    // 确保探测到的出口 IP / 时区与浏览器实际访问 PixelScan 等检测站完全一致。

    let client = builder.build()?;
    let mut errs = Vec::new();

    for ep in &eps {
        let start = Instant::now();
        match client.get(ep).header("Accept", "application/json").send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(body) = resp.text().await {
                    match parse_geoip_response(&body) {
                        Ok(mut res) => {
                            res.ok = true;
                            res.endpoint_used = ep.clone();
                            res.latency_ms = start.elapsed().as_millis();
                            res.checked_at = Local::now().to_rfc3339();
                            let (al, langs, intl) = country_locale_defaults(&res.country_code);
                            res.accept_language = al;
                            res.languages = langs;
                            res.intl_locale = intl;
                            drop(temp_bridge);
                            return Ok(res);
                        }
                        Err(e) => errs.push(format!("{}: parse: {}", ep, e)),
                    }
                }
            }
            Ok(resp) => errs.push(format!("{}: HTTP {}", ep, resp.status())),
            Err(e) => errs.push(format!("{}: {}", ep, e)),
        }
    }

    drop(temp_bridge);
    Err(anyhow!(
        "Exit IP preflight failed across all probe endpoints: {}",
        errs.join("; ")
    ))
}

pub fn apply_preflight_to_profile(cfg: &mut ProfileConfig, res: &mut PreflightResult) {
    cfg.network_and_proxy.ip_preflight.last_exit_ip = res.exit_ip.clone();
    cfg.network_and_proxy.ip_preflight.last_country_code = res.country_code.clone();
    cfg.network_and_proxy.ip_preflight.last_region = res.region.clone();
    cfg.network_and_proxy.ip_preflight.last_city = res.city.clone();
    cfg.network_and_proxy.ip_preflight.last_isp = res.isp.clone();
    cfg.network_and_proxy.ip_preflight.last_checked_at = res.checked_at.clone();

    if cfg
        .network_and_proxy
        .locale_and_timezone
        .auto_align_with_exit_ip
    {
        if !res.timezone.is_empty() {
            cfg.network_and_proxy.locale_and_timezone.timezone = res.timezone.clone();
        }
        if !res.accept_language.is_empty() {
            cfg.network_and_proxy.locale_and_timezone.accept_language =
                res.accept_language.clone();
        }
        if !res.languages.is_empty() {
            cfg.network_and_proxy.locale_and_timezone.languages = res.languages.clone();
        }
        if !res.intl_locale.is_empty() {
            cfg.network_and_proxy.locale_and_timezone.intl_locale = res.intl_locale.clone();
        }
        res.aligned = true;
    }

    if cfg.network_and_proxy.geolocation.mode != "manual"
        && (res.latitude != 0.0 || res.longitude != 0.0)
    {
        cfg.network_and_proxy.geolocation.latitude = res.latitude;
        cfg.network_and_proxy.geolocation.longitude = res.longitude;
        if cfg.network_and_proxy.geolocation.accuracy <= 0.0 {
            cfg.network_and_proxy.geolocation.accuracy = 150.0;
        }
    }

    if cfg.network_and_proxy.webrtc.replace_ice_candidate_ip && !res.exit_ip.is_empty() {
        cfg.network_and_proxy.webrtc.spoofed_public_ip = res.exit_ip.clone();
    }
}

fn parse_geoip_response(raw: &str) -> Result<PreflightResult> {
    let val: Value = serde_json::from_str(raw)?;
    if val
        .get("status")
        .and_then(Value::as_str)
        .map(|s| s.eq_ignore_ascii_case("fail"))
        .unwrap_or(false)
    {
        return Err(anyhow!(
            "geoip error: {}",
            val.get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
        ));
    }

    let exit_ip = first_str(&val, &["ip", "query"]);
    if exit_ip.is_empty() {
        return Err(anyhow!("missing exit ip"));
    }
    let (lat, lon) = if let Some(loc) = val.get("loc").and_then(Value::as_str) {
        if let Some((a, b)) = loc.split_once(',') {
            (
                a.trim().parse::<f64>().unwrap_or(0.0),
                b.trim().parse::<f64>().unwrap_or(0.0),
            )
        } else {
            (0.0, 0.0)
        }
    } else {
        (
            first_f64(&val, &["latitude", "lat"]),
            first_f64(&val, &["longitude", "lon"]),
        )
    };

    let tz = {
        let direct = first_str(&val, &["timezone", "time_zone"]);
        if !direct.is_empty() {
            direct
        } else {
            val.get("timezone")
                .and_then(|o| o.get("id"))
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        }
    };
    let isp = {
        let direct = first_str(&val, &["isp", "org", "organization", "asn_org"]);
        if !direct.is_empty() {
            direct
        } else {
            val.get("connection")
                .and_then(|c| c.get("isp").or_else(|| c.get("org")))
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        }
    };

    Ok(PreflightResult {
        ok: true,
        exit_ip,
        country_code: first_str(&val, &["country_code", "country_iso", "countryCode", "country"])
            .to_ascii_uppercase(),
        region: first_str(&val, &["region", "region_name", "regionName"]),
        city: first_str(&val, &["city"]),
        isp,
        timezone: tz,
        latitude: lat,
        longitude: lon,
        accept_language: String::new(),
        languages: Vec::new(),
        intl_locale: String::new(),
        endpoint_used: String::new(),
        latency_ms: 0,
        aligned: false,
        checked_at: String::new(),
    })
}

fn first_str(v: &Value, keys: &[&str]) -> String {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(Value::as_str) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    String::new()
}

fn first_f64(v: &Value, keys: &[&str]) -> f64 {
    for k in keys {
        if let Some(f) = v.get(*k).and_then(Value::as_f64) {
            return f;
        }
        if let Some(s) = v.get(*k).and_then(Value::as_str) {
            if let Ok(f) = s.trim().parse::<f64>() {
                return f;
            }
        }
    }
    0.0
}

fn country_locale_defaults(cc: &str) -> (String, Vec<String>, String) {
    let (al, langs, intl) = match cc.trim().to_ascii_uppercase().as_str() {
        "US" => ("en-US,en;q=0.9", vec!["en-US", "en"], "en-US"),
        "GB" | "UK" => ("en-GB,en;q=0.9", vec!["en-GB", "en"], "en-GB"),
        "CA" => ("en-CA,en;q=0.9", vec!["en-CA", "en"], "en-CA"),
        "AU" => ("en-AU,en;q=0.9", vec!["en-AU", "en"], "en-AU"),
        "JP" => (
            "ja-JP,ja;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["ja-JP", "ja", "en-US", "en"],
            "ja-JP",
        ),
        "KR" => (
            "ko-KR,ko;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["ko-KR", "ko", "en-US", "en"],
            "ko-KR",
        ),
        "DE" => (
            "de-DE,de;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["de-DE", "de", "en-US", "en"],
            "de-DE",
        ),
        "FR" => (
            "fr-FR,fr;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["fr-FR", "fr", "en-US", "en"],
            "fr-FR",
        ),
        "SG" => (
            "en-SG,en;q=0.9,zh-CN;q=0.8,zh;q=0.7",
            vec!["en-SG", "en", "zh-CN", "zh"],
            "en-SG",
        ),
        "HK" => (
            "zh-HK,zh;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["zh-HK", "zh", "en-US", "en"],
            "zh-HK",
        ),
        "TW" => (
            "zh-TW,zh;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["zh-TW", "zh", "en-US", "en"],
            "zh-TW",
        ),
        "CN" => (
            "zh-CN,zh;q=0.9,en-US;q=0.8,en;q=0.7",
            vec!["zh-CN", "zh", "en-US", "en"],
            "zh-CN",
        ),
        _ => ("en-US,en;q=0.9", vec!["en-US", "en"], "en-US"),
    };
    (
        al.to_string(),
        langs.into_iter().map(String::from).collect(),
        intl.to_string(),
    )
}
