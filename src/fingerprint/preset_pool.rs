use crate::config::*;
use crate::fingerprint::GenerateOptions;
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// 真实 Chrome 134 Stable 正式发布构建池：
/// 主版本严格对齐实际运行的 Chromium 134 内核（杜绝高敏 JS/CSS Feature Detection 检测跨大版本 Version Lie），
/// 同时在同主版本真实补丁号间差异化，消除多环境完全一致。
const CHROME_134_STABLE_BUILDS: &[&str] = &[
    "134.0.6998.35",
    "134.0.6998.45",
    "134.0.6998.88",
    "134.0.6998.89",
    "134.0.6998.117",
    "134.0.6998.118",
    "134.0.6998.165",
    "134.0.6998.166",
    "134.0.6998.177",
    "134.0.6998.204",
];

/// 按 Chromium 134 官方 GREASE 算法（seed=134 -> Chromium / Not:A-Brand v24 / Google Chrome）与真实 Chrome 134 补丁构建池，
/// 为每个新建/克隆环境生成与真实内核完全一致且彼此差异化的浏览器版本与 OS 补丁版本。
pub fn diversify_browser_identity(cfg: &mut ProfileConfig) {
    let mut rng = rand::thread_rng();
    let major = "134";
    let full_ver = CHROME_134_STABLE_BUILDS[rng.gen_range(0..CHROME_134_STABLE_BUILDS.len())];
    let grease_brand = "Not:A-Brand";
    let grease_ver = "24";
    let grease_full = "24.0.0.0";

    let mk = |b: &str, v: &str| BrandVersion {
        brand: b.to_string(),
        version: v.to_string(),
    };

    // Chromium 134 官方 GenerateBrandVersionList(seed=134) 精确输出顺序：{Chromium, Not:A-Brand, Google Chrome}
    let brands = vec![
        mk("Chromium", major),
        mk(grease_brand, grease_ver),
        mk("Google Chrome", major),
    ];
    let full_list = vec![
        mk("Chromium", full_ver),
        mk(grease_brand, grease_full),
        mk("Google Chrome", full_ver),
    ];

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
        let mut rng = rand::thread_rng();
        let chosen = if !opts.preset_id.is_empty() {
            self.presets
                .iter()
                .find(|p| p.preset_id == opts.preset_id)
                .ok_or_else(|| anyhow!("preset {:?} not found", opts.preset_id))?
        } else {
            // 默认优先对齐宿主机 OS，避免 macOS 随机出 Windows 预设导致字体集与渲染管线不匹配触发 PixelScan Masking detected
            let desired_os = if !opts.target_os.trim().is_empty() {
                opts.target_os.trim()
            } else {
                opts.host_os.trim()
            };
            let matched: Vec<&DevicePreset> = if !desired_os.is_empty() {
                self.presets
                    .iter()
                    .filter(|p| p.os_and_ua.target_os.eq_ignore_ascii_case(desired_os))
                    .collect()
            } else {
                Vec::new()
            };
            if !matched.is_empty() {
                matched[rng.gen_range(0..matched.len())]
            } else {
                self.presets
                    .get(rng.gen_range(0..self.presets.len().max(1)))
                    .ok_or_else(|| anyhow!("preset pool is empty"))?
            }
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
            browser_mode: Default::default(),
            kernel_version: String::new(),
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
                    tls_cert_sha256: String::new(),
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
