pub mod fp_guard;

use crate::config::ProfileConfig;
use anyhow::{anyhow, Result};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MANIFEST_JSON: &str = include_str!("builtin_translate/manifest.json");
const CONTENT_JS: &str = include_str!("builtin_translate/content.js");
const POPUP_HTML: &str = include_str!("builtin_translate/popup.html");
const POPUP_JS: &str = include_str!("builtin_translate/popup.js");

/// 内置翻译扩展与附加扩展管理器：开箱自带、按 Profile 独立配置覆写。
pub struct ExtensionManager {
    data_dir: PathBuf,
}

impl ExtensionManager {
    pub fn new(data_dir: PathBuf) -> Result<Self> {
        let mgr = Self { data_dir };
        mgr.ensure_builtin_extracted()?;
        Ok(mgr)
    }

    pub fn builtin_translate_dir(&self) -> PathBuf {
        self.data_dir.join("extensions").join("builtin-translate")
    }

    pub fn ensure_builtin_extracted(&self) -> Result<()> {
        let root = self.builtin_translate_dir();
        fs::create_dir_all(&root)?;
        fs::write(root.join("manifest.json"), MANIFEST_JSON)?;
        fs::write(root.join("content.js"), CONTENT_JS)?;
        fs::write(root.join("popup.html"), POPUP_HTML)?;
        fs::write(root.join("popup.js"), POPUP_JS)?;
        Ok(())
    }

    pub fn prepare_profile_extensions(&self, cfg: &ProfileConfig) -> Result<Vec<PathBuf>> {
        let mut dirs = Vec::new();
        // 1. 始终挂载 Profile 专属 MV3 深度指纹仿真扩展（HTTP Client Hints + MAIN world + Worker/iframe 穿透）
        let fp_ext = fp_guard::prepare_fp_guard_extension(&self.data_dir, cfg)?;
        dirs.push(fp_ext);

        let bt = &cfg.extension_preset.builtin_translate;
        if bt.enabled {
            let mut src = self.builtin_translate_dir();
            if !bt.bundle_rel_path.is_empty() {
                let candidate = self.data_dir.join(&bt.bundle_rel_path);
                if candidate.is_dir() {
                    src = candidate;
                }
            }
            let dest = self
                .data_dir
                .join("profiles")
                .join(&cfg.profile_id)
                .join("extensions")
                .join("builtin-translate");
            copy_dir_all(&src, &dest)?;
            if let Some(overrides) = &bt.profile_override_settings {
                let raw = serde_json::to_string_pretty(overrides)?;
                fs::write(dest.join("profile_override.json"), raw)?;
            }
            dirs.push(dest);
        }

        for ext in &cfg.extension_preset.extra_extensions {
            if !ext.enabled || ext.path.trim().is_empty() {
                continue;
            }
            let p = Path::new(&ext.path);
            let abs = if p.is_absolute() {
                p.to_path_buf()
            } else {
                self.data_dir.join(p)
            };
            if !abs.is_dir() {
                return Err(anyhow!(
                    "extra extension {:?} directory not found: {:?}",
                    ext.name,
                    abs
                ));
            }
            dirs.push(abs);
        }
        Ok(dirs)
    }
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in WalkDir::new(src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(src)?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target)?;
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p)?;
            }
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
