use crate::config::*;
use crate::fingerprint::GenerateOptions;
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct ExternalProviderConfig {
    pub name: String,
    pub python_bin: String,
    pub script_path: Option<PathBuf>,
    pub api_url: Option<String>,
    pub timeout_sec: u64,
    pub allow_joint_fallback: bool,
}

#[derive(Debug, Serialize)]
struct ExternalRequest<'a> {
    target_os: &'a str,
    browser: &'a str,
    locale: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct ExternalPayload {
    #[serde(default)]
    pub generator_version: String,
    #[serde(default)]
    pub commonness_score: f64,
    pub os_and_ua: OSAndUAConfig,
    pub hardware: HardwareConfig,
    pub screen: ScreenConfig,
    pub graphics: GraphicsConfig,
    pub audio: AudioConfig,
    pub fonts: FontsConfig,
}

pub struct ExternalProvider {
    cfg: ExternalProviderConfig,
}

impl ExternalProvider {
    pub fn new(cfg: ExternalProviderConfig) -> Self {
        Self { cfg }
    }

    pub fn available(&self) -> bool {
        if self.cfg.api_url.is_some() {
            return true;
        }
        self.cfg
            .script_path
            .as_ref()
            .map(|p| p.is_file())
            .unwrap_or(false)
    }

    pub async fn generate(&self, opts: &GenerateOptions) -> Result<ProfileConfig> {
        let req = ExternalRequest {
            target_os: &opts.target_os,
            browser: "chrome",
            locale: "en-US",
        };
        let payload = if let Some(url) = &self.cfg.api_url {
            self.call_http(url, &req).await?
        } else {
            self.call_subprocess(&req).await?
        };
        build_profile_from_payload(&self.cfg.name, payload, opts)
    }

    async fn call_http(&self, api_url: &str, req: &ExternalRequest<'_>) -> Result<ExternalPayload> {
        let parsed = reqwest::Url::parse(api_url)
            .with_context(|| format!("invalid {} api url", self.cfg.name))?;
        let host = parsed.host_str().unwrap_or_default();
        if host != "127.0.0.1" && host != "localhost" && host != "::1" {
            return Err(anyhow!(
                "refusing non-loopback fingerprint provider API {:?}",
                api_url
            ));
        }
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(self.cfg.timeout_sec.max(5)))
            .build()?;
        let resp = client.post(api_url).json(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(anyhow!("{} http {}: {}", self.cfg.name, status, text));
        }
        let payload: ExternalPayload =
            serde_json::from_str(&text).context("parse external provider http payload")?;
        Ok(payload)
    }

    async fn call_subprocess(&self, req: &ExternalRequest<'_>) -> Result<ExternalPayload> {
        let script = self
            .cfg
            .script_path
            .as_ref()
            .filter(|p| p.is_file())
            .ok_or_else(|| anyhow!("{} worker script not found", self.cfg.name))?;

        let mut cmd = Command::new(&self.cfg.python_bin);
        cmd.arg(script);
        if self.cfg.allow_joint_fallback {
            cmd.arg("--allow-joint-fallback");
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd
            .spawn()
            .with_context(|| format!("spawn {} worker", self.cfg.name))?;
        if let Some(mut stdin) = child.stdin.take() {
            let input = serde_json::to_vec(req)?;
            stdin.write_all(&input).await?;
            stdin.shutdown().await?;
        }

        let output = tokio::time::timeout(
            Duration::from_secs(self.cfg.timeout_sec.max(5)),
            child.wait_with_output(),
        )
        .await
        .map_err(|_| anyhow!("{} worker timed out", self.cfg.name))??;

        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(anyhow!("{} subprocess failed: {}", self.cfg.name, err_msg));
        }
        let payload: ExternalPayload =
            serde_json::from_slice(&output.stdout).context("parse external worker stdout json")?;
        Ok(payload)
    }
}

fn build_profile_from_payload(
    mode: &str,
    payload: ExternalPayload,
    opts: &GenerateOptions,
) -> Result<ProfileConfig> {
    let profile_id = generate_profile_id("km");
    let seed = generate_hex_seed();
    let now = Local::now().to_rfc3339();
    let name = if opts.name.trim().is_empty() {
        let suffix = &profile_id[profile_id.len().saturating_sub(4)..];
        format!("{}-{}-{}", mode, payload.os_and_ua.target_os, suffix)
    } else {
        opts.name.trim().to_string()
    };
    let group = if opts.group.trim().is_empty() {
        "default".to_string()
    } else {
        opts.group.trim().to_string()
    };

    let mut fonts = payload.fonts;
    fonts.host_cjk_fallback_policy = HostCJKFallbackCfg {
        enabled: true,
        detected_host_os: opts.host_os.clone(),
        preserved_cjk_fonts: opts.host_cjk_fonts.clone(),
    };

    let score = if payload.commonness_score > 0.0 {
        payload.commonness_score
    } else {
        0.78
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
            mode: mode.to_string(),
            preset_id: String::new(),
            generator_version: payload.generator_version,
            commonness_score: score,
            consistency_checked_at: String::new(),
        },
        os_and_ua: payload.os_and_ua,
        hardware: payload.hardware,
        screen: payload.screen,
        graphics: payload.graphics,
        audio: payload.audio,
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
    cfg.ensure_defaults(&opts.host_os, &opts.host_cjk_fonts)?;
    Ok(cfg)
}
