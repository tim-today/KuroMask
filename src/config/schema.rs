use anyhow::Result;
use chrono::Local;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CURRENT_SCHEMA_VERSION: &str = "1.0.0";

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BrowserMode {
    /// 默认首选：继承全局内核（默认 C++ 指纹内核 fingerprint-chromium，多环境独立指纹真防关联）。
    /// 兼容历史配置中残留的 `chrome_for_testing`，自动平滑回退到默认模式。
    #[default]
    #[serde(alias = "chrome_for_testing")]
    Inherit,
    /// 原生官方 Google Chrome（无指纹差异，仅隔离 Cookie / 存储 / IP）。
    SystemChrome,
}

impl BrowserMode {
    pub fn is_native(self) -> bool {
        self != Self::Inherit
    }
}

/// 严格对应 schemas/profile_config.schema.json。
/// 用于多指纹、多 Profile 强隔离环境管理及 Chromium C++ 补丁协议 (--fingerprint-config)。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileConfig {
    #[serde(default)]
    pub browser_mode: BrowserMode,
    /// 可选：绑定的 C++ 指纹内核版本（"" 跟随全局默认，"auto" 创建时按已安装版本自动轮换，或具体版本号如 "148.0.7778.215"）。
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kernel_version: String,
    pub schema_version: String,
    pub profile_id: String,
    pub name: String,
    #[serde(default = "default_group")]
    pub group: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub created_at: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub updated_at: String,
    pub fingerprint_seed: String,
    #[serde(default = "default_farbling_scope")]
    pub farbling_scope: String,
    pub fingerprint_source: FingerprintSource,
    pub os_and_ua: OSAndUAConfig,
    pub hardware: HardwareConfig,
    pub screen: ScreenConfig,
    pub graphics: GraphicsConfig,
    pub audio: AudioConfig,
    pub fonts: FontsConfig,
    pub network_and_proxy: NetworkProxyCfg,
    pub extension_preset: ExtensionPreset,
    pub automation: AutomationConfig,
    pub storage: StorageConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FingerprintSource {
    pub mode: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub preset_id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub generator_version: String,
    pub commonness_score: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub consistency_checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OSAndUAConfig {
    pub target_os: String,
    pub os_version: String,
    pub arch: String,
    pub bitness: String,
    pub browser_version: String,
    pub user_agent: String,
    pub navigator_platform: String,
    pub client_hints: ClientHintsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandVersion {
    pub brand: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientHintsConfig {
    pub brands: Vec<BrandVersion>,
    pub full_version_list: Vec<BrandVersion>,
    pub mobile: bool,
    #[serde(default)]
    pub model: String,
    pub platform: String,
    pub platform_version: String,
    pub architecture: String,
    pub bitness: String,
    pub wow64: bool,
    #[serde(default = "default_form_factors")]
    pub form_factors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareConfig {
    pub hardware_concurrency: u32,
    pub device_memory: f64,
    pub max_touch_points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenConfig {
    pub width: u32,
    pub height: u32,
    pub avail_width: u32,
    pub avail_height: u32,
    pub avail_left: u32,
    pub avail_top: u32,
    pub color_depth: u32,
    pub pixel_depth: u32,
    pub device_scale_factor: f64,
    pub initial_window_width: u32,
    pub initial_window_height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    pub canvas: CanvasConfig,
    pub webgl: WebGLConfig,
    pub webgpu: WebGPUConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanvasConfig {
    pub mode: String,
    pub lsb_noise_amplitude: u32,
    pub sync_workers: bool,
    pub sync_iframes: bool,
    pub apis: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebGLConfig {
    pub mode: String,
    pub unmasked_vendor: String,
    pub unmasked_renderer: String,
    pub version: String,
    pub shading_language_version: String,
    pub extensions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_texture_size: Option<u32>,
    pub read_pixels_farbling: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter_overrides: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebGPUConfig {
    pub enabled: bool,
    pub vendor: String,
    pub architecture: String,
    #[serde(default)]
    pub device: String,
    #[serde(default)]
    pub description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub limits_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub mode: String,
    pub sample_rate: u32,
    pub channel_count: u32,
    pub noise_epsilon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontsConfig {
    pub mode: String,
    pub target_os_font_pack: String,
    pub allowed_fonts: Vec<String>,
    #[serde(default)]
    pub host_cjk_fallback_policy: HostCJKFallbackCfg,
    pub text_metrics_subpixel_jitter: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostCJKFallbackCfg {
    pub enabled: bool,
    pub detected_host_os: String,
    pub preserved_cjk_fonts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkProxyCfg {
    pub proxy: ProxyConfig,
    pub ip_preflight: IPPreflightConfig,
    pub locale_and_timezone: LocaleTimezoneConfig,
    pub geolocation: GeolocationConfig,
    pub webrtc: WebRTCConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub enabled: bool,
    pub protocol: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub username: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub password: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ssh_private_key_path: String,
    /// SHA-256 of the HTTPS proxy leaf certificate (DER), obtained out of band.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub tls_cert_sha256: String,
    #[serde(default = "default_true")]
    pub local_bridge_enabled: bool,
    #[serde(default = "default_true")]
    pub tls_mitm_forbidden: bool,
    #[serde(default = "default_true")]
    pub remote_dns: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IPPreflightConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub block_on_proxy_error: bool,
    #[serde(default = "default_true")]
    pub block_on_mismatch: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probe_endpoints: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_exit_ip: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_country_code: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_region: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_city: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_isp: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub last_checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleTimezoneConfig {
    #[serde(default = "default_true")]
    pub auto_align_with_exit_ip: bool,
    pub timezone: String,
    #[serde(default = "default_tz_enforcement")]
    pub timezone_enforcement: String,
    pub accept_language: String,
    pub languages: Vec<String>,
    pub intl_locale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeolocationConfig {
    pub mode: String,
    #[serde(default)]
    pub latitude: f64,
    #[serde(default)]
    pub longitude: f64,
    #[serde(default)]
    pub accuracy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebRTCConfig {
    pub policy: String,
    pub replace_ice_candidate_ip: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spoofed_public_ip: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spoofed_local_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionPreset {
    pub builtin_translate: BuiltinTranslateConfig,
    #[serde(default)]
    pub extra_extensions: Vec<ExtraExtensionConfig>,
    pub anti_detection: ExtAntiDetectionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinTranslateConfig {
    pub enabled: bool,
    pub extension_id: String,
    pub name: String,
    pub bundle_rel_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_override_settings: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraExtensionConfig {
    pub extension_id: String,
    pub name: String,
    pub path: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtAntiDetectionConfig {
    #[serde(default = "default_true")]
    pub suppress_dev_mode_banner: bool,
    #[serde(default = "default_true")]
    pub block_web_extension_resource_probe: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probe_block_allowlist_origins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_engine")]
    pub engine: String,
    #[serde(default = "default_cdp_host")]
    pub cdp_bind_host: String,
    #[serde(default)]
    pub cdp_port: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_options: Option<EngineOptionsCfg>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineOptionsCfg {
    #[serde(default = "default_python")]
    pub python_bin: String,
    #[serde(default = "default_timeout")]
    pub launch_timeout_sec: u64,
    #[serde(default)]
    pub headless: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub user_data_dir_rel: String,
    #[serde(default = "default_true")]
    pub persist_cookies: bool,
    #[serde(default = "default_true")]
    pub persist_passwords: bool,
    #[serde(default = "default_true")]
    pub clean_locks_on_start: bool,
}

fn default_group() -> String {
    "default".to_string()
}
fn default_farbling_scope() -> String {
    "seed_plus_etld1".to_string()
}
fn default_form_factors() -> Vec<String> {
    vec!["Desktop".to_string()]
}
fn default_true() -> bool {
    true
}
fn default_tz_enforcement() -> String {
    "env_and_icu_flag".to_string()
}
fn default_engine() -> String {
    "patchright".to_string()
}
fn default_cdp_host() -> String {
    "127.0.0.1".to_string()
}
fn default_python() -> String {
    if cfg!(target_os = "windows") {
        "python".to_string()
    } else {
        "python3".to_string()
    }
}
fn default_timeout() -> u64 {
    30
}

pub fn generate_hex_seed() -> String {
    let mut buf = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut buf);
    hex::encode(buf)
}

pub fn generate_profile_id(prefix: &str) -> String {
    let p = if prefix.is_empty() { "km" } else { prefix };
    let mut buf = [0u8; 6];
    rand::thread_rng().fill_bytes(&mut buf);
    format!("{}_{}", p, hex::encode(buf))
}

impl ProfileConfig {
    pub fn ensure_defaults(&mut self, host_os: &str, host_cjk: &[String]) -> Result<()> {
        let now = Local::now().to_rfc3339();
        if self.schema_version.is_empty() {
            self.schema_version = CURRENT_SCHEMA_VERSION.to_string();
        }
        if self.profile_id.is_empty() {
            self.profile_id = generate_profile_id("km");
        }
        if self.group.is_empty() {
            self.group = "default".to_string();
        }
        if self.created_at.is_empty() {
            self.created_at = now.clone();
        }
        self.updated_at = now;
        if self.fingerprint_seed.is_empty() {
            self.fingerprint_seed = generate_hex_seed();
        }
        if self.farbling_scope.is_empty() {
            self.farbling_scope = "seed_plus_etld1".to_string();
        }
        if self.fonts.host_cjk_fallback_policy.detected_host_os.is_empty() {
            self.fonts.host_cjk_fallback_policy.detected_host_os = host_os.to_string();
        }
        if self.fonts.host_cjk_fallback_policy.preserved_cjk_fonts.is_empty()
            && !host_cjk.is_empty()
        {
            self.fonts.host_cjk_fallback_policy.enabled = true;
            self.fonts.host_cjk_fallback_policy.preserved_cjk_fonts = host_cjk.to_vec();
        }
        self.network_and_proxy.proxy.tls_mitm_forbidden = true;
        if self.network_and_proxy.proxy.protocol.is_empty() {
            self.network_and_proxy.proxy.protocol = "direct".to_string();
        }
        if self
            .network_and_proxy
            .locale_and_timezone
            .timezone_enforcement
            .is_empty()
        {
            self.network_and_proxy
                .locale_and_timezone
                .timezone_enforcement = "env_and_icu_flag".to_string();
        }
        if self.network_and_proxy.webrtc.policy.is_empty() {
            self.network_and_proxy.webrtc.policy = "disable_non_proxied_udp".to_string();
        }
        if self.extension_preset.builtin_translate.extension_id.is_empty() {
            let mut overrides = BTreeMap::new();
            overrides.insert("target_lang".to_string(), serde_json::json!("zh-CN"));
            overrides.insert("auto_translate".to_string(), serde_json::json!(false));
            overrides.insert("shortcut".to_string(), serde_json::json!("Alt+T"));
            self.extension_preset.builtin_translate = BuiltinTranslateConfig {
                enabled: true,
                extension_id: "kuromask-builtin-translate".to_string(),
                name: "KuroMask Built-in Translator".to_string(),
                bundle_rel_path: "extensions/builtin-translate".to_string(),
                profile_override_settings: Some(overrides),
            };
        }
        if self.automation.cdp_bind_host.is_empty() {
            self.automation.cdp_bind_host = "127.0.0.1".to_string();
        }
        if self.automation.engine.is_empty() {
            self.automation.engine = "patchright".to_string();
        }
        if self.storage.user_data_dir_rel.is_empty() {
            self.storage.user_data_dir_rel = format!("profiles/{}/user_data", self.profile_id);
        }
        Ok(())
    }
}
