pub mod external_provider;
pub mod preset_pool;
pub mod validator;

use crate::config::ProfileConfig;
use anyhow::{anyhow, Result};
use external_provider::{ExternalProvider, ExternalProviderConfig};
use preset_pool::{DevicePreset, PresetPoolProvider};
use serde::Serialize;
use std::env;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default)]
pub struct GenerateOptions {
    pub name: String,
    pub group: String,
    pub tags: Vec<String>,
    pub notes: String,
    pub preset_id: String,
    pub target_os: String,
    pub host_os: String,
    pub host_cjk_fonts: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProviderInfo {
    pub name: String,
    pub kind: String,
    pub available: bool,
    pub description: String,
}

/// 统一指纹提供器注册表：Preset Pool + BrowserForge + fpgen。
pub struct Registry {
    presets: PresetPoolProvider,
    browserforge: ExternalProvider,
    fpgen: ExternalProvider,
}

impl Registry {
    pub fn new(custom_presets_dir: Option<&Path>, base_dir: Option<&Path>) -> Result<Self> {
        let presets = PresetPoolProvider::new(custom_presets_dir)?;
        let default_py = if cfg!(target_os = "windows") {
            "python"
        } else {
            "python3"
        };
        let python_bin = env::var("KUROMASK_PYTHON").unwrap_or_else(|_| default_py.to_string());

        let browserforge = ExternalProvider::new(ExternalProviderConfig {
            name: "browserforge".to_string(),
            python_bin: python_bin.clone(),
            script_path: locate_worker_script(base_dir, "browserforge_worker.py"),
            api_url: env::var("KUROMASK_BROWSERFORGE_API").ok().filter(|s| !s.is_empty()),
            timeout_sec: 15,
            allow_joint_fallback: true,
        });

        let fpgen = ExternalProvider::new(ExternalProviderConfig {
            name: "fpgen".to_string(),
            python_bin,
            script_path: locate_worker_script(base_dir, "fpgen_worker.py"),
            api_url: env::var("KUROMASK_FPGEN_API").ok().filter(|s| !s.is_empty()),
            timeout_sec: 15,
            allow_joint_fallback: true,
        });

        Ok(Self {
            presets,
            browserforge,
            fpgen,
        })
    }

    pub fn list_presets(&self) -> Vec<DevicePreset> {
        self.presets.list()
    }

    pub fn list_providers(&self) -> Vec<ProviderInfo> {
        vec![
            ProviderInfo {
                name: "preset_pool".to_string(),
                kind: "preset".to_string(),
                available: true,
                description: "Real device collected preset pool (recommended)".to_string(),
            },
            ProviderInfo {
                name: "browserforge".to_string(),
                kind: "probabilistic".to_string(),
                available: self.browserforge.available(),
                description: "BrowserForge joint-distribution generator (subprocess / local API)".to_string(),
            },
            ProviderInfo {
                name: "fpgen".to_string(),
                kind: "probabilistic".to_string(),
                available: self.fpgen.available(),
                description: "fpgen probabilistic fingerprint generator adapter".to_string(),
            },
        ]
    }

    pub async fn generate(&self, mode: &str, opts: &GenerateOptions) -> Result<ProfileConfig> {
        match mode.trim().to_ascii_lowercase().as_str() {
            "" | "preset_pool" => self.presets.generate(opts),
            "browserforge" => self.browserforge.generate(opts).await,
            "fpgen" => self.fpgen.generate(opts).await,
            other => Err(anyhow!(
                "unknown fingerprint provider {:?} (supported: preset_pool, browserforge, fpgen)",
                other
            )),
        }
    }
}

pub(crate) fn locate_worker_script(base_dir: Option<&Path>, filename: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(base) = base_dir {
        candidates.push(base.join("providers/python").join(filename));
        candidates.push(base.join(filename));
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join("providers/python").join(filename));
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("providers/python").join(filename));
            candidates.push(dir.join("../providers/python").join(filename));
            // macOS .app bundle: KuroMask.app/Contents/MacOS/kuromask -> ../Resources/providers/python/
            candidates.push(dir.join("../Resources/providers/python").join(filename));
        }
    }
    candidates.into_iter().find(|p| p.is_file())
}
