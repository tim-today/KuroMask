use crate::config::*;
use crate::fingerprint::GenerateOptions;
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// 真实 Chrome Stable 正式发布构建池（131~134），兼顾多环境版本防关联与内核特性一致。
const CHROME_STABLE_BUILDS: &[(&str, &str)] = &[
    ("131", "131.0.6778.85"),
    ("131", "131.0.6778.108"),
    ("131", "131.0.6778.139"),
    ("131", "131.0.6778.140"),
    ("131", "131.0.6778.204"),
    ("131", "131.0.6778.264"),
    ("132", "132.0.6834.83"),
    ("132", "132.0.6834.110"),
    ("132", "132.0.6834.159"),
    ("132", "132.0.6834.196"),
    ("133", "133.0.6943.53"),
    ("133", "133.0.6943.98"),
    ("133", "133.0.6943.126"),
    ("133", "133.0.6943.141"),
    ("134", "134.0.6998.35"),
    ("134", "134.0.6998.88"),
    ("134", "134.0.6998.117"),
    ("134", "134.0.6998.165"),
];

/// 按 Chromium 官方 GREASE 算法与真实 Chrome Stable 版本，为每个新建/克隆环境生成差异化且严格自洽的浏览器版本、Brands 排列与 OS 补丁版本。
pub fn diversify_browser_identity(cfg: &mut ProfileConfig) {
    let mut rng = rand::thread_rng();
    let (major, full_ver) = CHROME_STABLE_BUILDS[rng.gen_range(0..CHROME_STABLE_BUILDS.len())];

    let (grease_brand, grease_ver, order_idx): (&str, &str, usize) = match major {
        "131" => {
            if rng.gen_bool(0.5) {
                ("Not_A Brand", "24", 0)
            } else {
                ("Not?A_Brand", "99", 1)
            }
        }
        "132" => ("Not A(Brand", "8", 2),
        "133" => ("Not(A:Brand", "99", 3),
        _ => ("Not:A-Brand", "24", 4),
    };
    let grease_full = format!("{}.0.0.0", grease_ver);

    let mk = |b: &str, v: &str| BrandVersion {
        brand: b.to_string(),
        version: v.to_string(),
    };

    let (brands, full_list) = match order_idx {
        0 => (
            vec![mk("Google Chrome", major), mk("Chromium", major), mk(grease_brand, grease_ver)],
            vec![mk("Google Chrome", full_ver), mk("Chromium", full_ver), mk(grease_brand, &grease_full)],
        ),
        1 => (
            vec![mk("Chromium", major), mk("Google Chrome", major), mk(grease_brand, grease_ver)],
            vec![mk("Chromium", full_ver), mk("Google Chrome", full_ver), mk(grease_brand, &grease_full)],
        ),
        2 => (
            vec![mk(grease_brand, grease_ver), mk("Chromium", major), mk("Google Chrome", major)],
            vec![mk(grease_brand, &grease_full), mk("Chromium", full_ver), mk("Google Chrome", full_ver)],
        ),
        3 => (
            vec![mk(grease_brand, grease_ver), mk("Google Chrome", major), mk("Chromium", major)],
            vec![mk(grease_brand, &grease_full), mk("Google Chrome", full_ver), mk("Chromium", full_ver)],
        ),
        _ => (
            vec![mk("Chromium", major), mk(grease_brand, grease_ver), mk("Google Chrome", major)],
            vec![mk("Chromium", full_ver), mk(grease_brand, &grease_full), mk("Google Chrome", full_ver)],
        ),
    };

    cfg.os_and_ua.browser_version = full_ver.to_string();
    cfg.os_and_ua.client_hints.brands = brands;
    cfg.os_and_ua.client_hints.full_version_list = full_list;

    if let Some(pos) = cfg.os_and_ua.user_agent.find("Chrome/") {
        let rest = &cfg.os_and_ua.user_agent[pos + 7..];
        if let Some(sp) = rest.find(' ') {
            cfg.os_and_ua.user_agent = format!(
                "{}Chrome/{}.0.0.0{}",
                &cfg.os_and_ua.user_agent[..pos],
                major,
                &rest[sp..]
            );
        }
    }

    match cfg.os_and_ua.target_os.to_ascii_lowercase().as_str() {
        "macos" => {
            const MAC_VERS: &[&str] = &["14.5.0", "14.6.1", "14.7.2", "15.1.0", "15.2.0", "15.3.1"];
            let v = MAC_VERS[rng.gen_range(0..MAC_VERS.len())];
            cfg.os_and_ua.os_version = v.to_string();
            cfg.os_and_ua.client_hints.platform_version = v.to_string();
        }
        "windows" if cfg.os_and_ua.client_hints.platform_version.starts_with("15")
            || cfg.os_and_ua.client_hints.platform_version.starts_with("14")
            || cfg.os_and_ua.client_hints.platform_version.starts_with("13") =>
        {
            const WIN11_VERS: &[&str] = &["13.0.0", "14.0.0", "15.0.0"];
            let v = WIN11_VERS[rng.gen_range(0..WIN11_VERS.len())];
            cfg.os_and_ua.os_version = v.to_string();
            cfg.os_and_ua.client_hints.platform_version = v.to_string();
        }
        _ => {}
    }
}

const DEFAULT_PRESETS_JSON: &str = include_str!("default_presets.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevicePreset {
    pub preset_id: String,
    pub label: String,
    pub commonness_score: f64,
    pub os_and_ua: OSAndUAConfig,
    pub hardware: HardwareConfig,
    pub screen: ScreenConfig,
    pub graphics: GraphicsConfig,
    pub audio: AudioConfig,
    pub fonts: FontsConfig,
}

pub struct PresetPoolProvider {
    presets: Vec<DevicePreset>,
}

impl PresetPoolProvider {
    pub fn new(custom_dir: Option<&Path>) -> Result<Self> {
        let mut presets: Vec<DevicePreset> =
            serde_json::from_str(DEFAULT_PRESETS_JSON).context("parse embedded default presets")?;

        if let Some(dir) = custom_dir {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) != Some("json") {
                        continue;
                    }
                    if let Ok(raw) = fs::read_to_string(&path) {
                        if let Ok(extra) = serde_json::from_str::<Vec<DevicePreset>>(&raw) {
                            for item in extra {
                                if let Some(pos) =
                                    presets.iter().position(|p| p.preset_id == item.preset_id)
                                {
                                    presets[pos] = item;
                                } else {
                                    presets.push(item);
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(Self { presets })
    }

    pub fn list(&self) -> Vec<DevicePreset> {
        self.presets.clone()
    }

    pub fn generate(&self, opts: &GenerateOptions) -> Result<ProfileConfig> {
        let chosen = if !opts.preset_id.is_empty() {
            self.presets
                .iter()
                .find(|p| p.preset_id == opts.preset_id)
                .ok_or_else(|| anyhow!("preset {:?} not found", opts.preset_id))?
        } else if !opts.target_os.is_empty() {
            self.presets
                .iter()
                .find(|p| p.os_and_ua.target_os.eq_ignore_ascii_case(&opts.target_os))
                .or_else(|| self.presets.first())
                .ok_or_else(|| anyhow!("preset pool is empty"))?
        } else {
            self.presets
                .first()
                .ok_or_else(|| anyhow!("preset pool is empty"))?
        };

        let profile_id = generate_profile_id("km");
        let seed = generate_hex_seed();
        let now = Local::now().to_rfc3339();
        let name = if opts.name.trim().is_empty() {
            chosen.label.clone()
        } else {
            opts.name.trim().to_string()
        };
        let group = if opts.group.trim().is_empty() {
            "default".to_string()
        } else {
            opts.group.trim().to_string()
        };

        let mut fonts = chosen.fonts.clone();
        fonts.host_cjk_fallback_policy = HostCJKFallbackCfg {
            enabled: true,
            detected_host_os: opts.host_os.clone(),
            preserved_cjk_fonts: opts.host_cjk_fonts.clone(),
        };

        let mut overrides = BTreeMap::new();
        overrides.insert("target_lang".to_string(), serde_json::json!("zh-CN"));
        overrides.insert("auto_translate".to_string(), serde_json::json!(false));
        overrides.insert("shortcut".to_string(), serde_json::json!("Alt+T"));

        let mut cfg = ProfileConfig {
            schema_version: CURRENT_SCHEMA_VERSION.to_string(),
            profile_id: profile_id.clone(),
            name,
            group,
            tags: opts.tags.clone(),
            notes: opts.notes.clone(),
            created_at: now.clone(),
            updated_at: now,
            fingerprint_seed: seed,
            farbling_scope: "seed_plus_etld1".to_string(),
            fingerprint_source: FingerprintSource {
                mode: "preset_pool".to_string(),
                preset_id: chosen.preset_id.clone(),
                generator_version: "preset-pool-v1.0".to_string(),
                commonness_score: chosen.commonness_score,
                consistency_checked_at: String::new(),
            },
            os_and_ua: chosen.os_and_ua.clone(),
            hardware: chosen.hardware.clone(),
            screen: chosen.screen.clone(),
            graphics: chosen.graphics.clone(),
            audio: chosen.audio.clone(),
            fonts,
            network_and_proxy: NetworkProxyCfg {
                proxy: ProxyConfig {
                    enabled: false,
                    protocol: "direct".to_string(),
                    host: String::new(),
                    port: 0,
                    username: String::new(),
                    password: String::new(),
                    ssh_private_key_path: String::new(),
                    local_bridge_enabled: true,
                    tls_mitm_forbidden: true,
                    remote_dns: true,
                },
                ip_preflight: IPPreflightConfig {
                    enabled: true,
                    block_on_proxy_error: true,
                    block_on_mismatch: true,
                    probe_endpoints: Vec::new(),
                    last_exit_ip: String::new(),
                    last_country_code: String::new(),
                    last_region: String::new(),
                    last_city: String::new(),
                    last_isp: String::new(),
                    last_checked_at: String::new(),
                },
                locale_and_timezone: LocaleTimezoneConfig {
                    auto_align_with_exit_ip: true,
                    timezone: "America/Los_Angeles".to_string(),
                    timezone_enforcement: "env_and_icu_flag".to_string(),
                    accept_language: "en-US,en;q=0.9".to_string(),
                    languages: vec!["en-US".to_string(), "en".to_string()],
                    intl_locale: "en-US".to_string(),
                },
                geolocation: GeolocationConfig {
                    mode: "auto_from_ip".to_string(),
                    latitude: 34.0522,
                    longitude: -118.2437,
                    accuracy: 150.0,
                },
                webrtc: WebRTCConfig {
                    policy: "disable_non_proxied_udp".to_string(),
                    replace_ice_candidate_ip: true,
                    spoofed_public_ip: String::new(),
                    spoofed_local_ip: String::new(),
                },
            },
            extension_preset: ExtensionPreset {
                builtin_translate: BuiltinTranslateConfig {
                    enabled: true,
                    extension_id: "kuromask-builtin-translate".to_string(),
                    name: "KuroMask Built-in Translator".to_string(),
                    bundle_rel_path: "extensions/builtin-translate".to_string(),
                    profile_override_settings: Some(overrides),
                },
                extra_extensions: Vec::new(),
                anti_detection: ExtAntiDetectionConfig {
                    suppress_dev_mode_banner: true,
                    block_web_extension_resource_probe: true,
                    probe_block_allowlist_origins: Vec::new(),
                },
            },
            automation: AutomationConfig {
                enabled: false,
                engine: "patchright".to_string(),
                cdp_bind_host: "127.0.0.1".to_string(),
                cdp_port: 0,
                engine_options: Some(EngineOptionsCfg {
                    python_bin: "python3".to_string(),
                    launch_timeout_sec: 30,
                    headless: false,
                }),
            },
            storage: StorageConfig {
                user_data_dir_rel: format!("profiles/{}/user_data", profile_id),
                persist_cookies: true,
                persist_passwords: true,
                clean_locks_on_start: true,
            },
        };
        diversify_browser_identity(&mut cfg);
        cfg.ensure_defaults(&opts.host_os, &opts.host_cjk_fonts)?;
        Ok(cfg)
    }
}
