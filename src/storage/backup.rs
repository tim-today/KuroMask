use crate::config::{generate_hex_seed, generate_profile_id, ProfileConfig};
use crate::storage::{profile_id_re, write_json_atomic, Store};
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const SKIP_DIRS: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "GrShaderCache",
    "ShaderCache",
    "DawnCache",
    "Crashpad",
    "component_crx_cache",
];

const SKIP_FILES: &[&str] = &[
    "SingletonLock",
    "SingletonSocket",
    "SingletonCookie",
    "DevToolsActivePort",
    "runtime_fingerprint.json",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleManifest {
    format: String,
    exported_at: String,
    count: usize,
    profiles: Vec<BundleEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleEntry {
    prefix: String,
    profile_id: String,
    name: String,
}

impl Store {
    fn write_profile_to_zip<W: Write + std::io::Seek>(
        &self,
        zw: &mut ZipWriter<W>,
        opts: SimpleFileOptions,
        profile_id: &str,
        prefix: &str,
    ) -> Result<ProfileConfig> {
        let cfg = self.get(profile_id).map_err(|e| anyhow!("{}", e))?;
        let p_dir = self.profile_dir(profile_id).map_err(|e| anyhow!("{}", e))?;
        let ud_dir = self.resolve_user_data_dir(&cfg)?;

        let cfg_json = serde_json::to_string_pretty(&cfg)?;
        zw.start_file(format!("{}profile_config.json", prefix), opts)?;
        zw.write_all(cfg_json.as_bytes())?;

        let vault = p_dir.join("cookies_vault.json");
        if vault.is_file() {
            zw.start_file(format!("{}cookies_vault.json", prefix), opts)?;
            let mut f = File::open(&vault)?;
            std::io::copy(&mut f, zw)?;
        }

        if ud_dir.is_dir() {
            for entry in WalkDir::new(&ud_dir)
                .follow_links(false)
                .into_iter()
                .filter_entry(|e| {
                    let name = e.file_name().to_string_lossy();
                    if e.file_type().is_dir() {
                        !SKIP_DIRS.contains(&name.as_ref())
                    } else {
                        !SKIP_FILES.contains(&name.as_ref())
                    }
                })
            {
                let entry = entry?;
                if !entry.file_type().is_file() {
                    continue;
                }
                let rel = entry.path().strip_prefix(&ud_dir)?;
                let zip_name = format!(
                    "{}user_data/{}",
                    prefix,
                    rel.to_string_lossy().replace('\\', "/")
                );
                zw.start_file(zip_name, opts)?;
                let mut f = File::open(entry.path())?;
                std::io::copy(&mut f, zw)?;
            }
        }
        Ok(cfg)
    }

    /// 将指定 Profile 配置与独立 user_data 目录打包导出为 ZIP 字节（跳过锁文件与大缓存，保留登录态/Cookies/标签页会话）。
    pub fn export_zip_bytes(&self, profile_id: &str) -> Result<Vec<u8>> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            self.write_profile_to_zip(&mut zw, opts, profile_id, "")?;
            zw.finish()?;
        }
        Ok(buf.into_inner())
    }

    /// 批量导出多个 Profile 为单个可跨机迁移的 Bundle ZIP（单个时兼容标准单环境 ZIP 格式）。
    pub fn export_bundle_zip_bytes(&self, profile_ids: &[String]) -> Result<Vec<u8>> {
        if profile_ids.is_empty() {
            return Err(anyhow!("no profiles selected for export"));
        }
        if profile_ids.len() == 1 {
            return self.export_zip_bytes(&profile_ids[0]);
        }

        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            let mut entries = Vec::with_capacity(profile_ids.len());

            for (idx, pid) in profile_ids.iter().enumerate() {
                let prefix = format!("profiles/{:02}_{}/", idx + 1, pid);
                let cfg = self.write_profile_to_zip(&mut zw, opts, pid, &prefix)?;
                entries.push(BundleEntry {
                    prefix,
                    profile_id: cfg.profile_id,
                    name: cfg.name,
                });
            }

            let manifest = BundleManifest {
                format: "kuromask_bundle_v1".to_string(),
                exported_at: Local::now().to_rfc3339(),
                count: entries.len(),
                profiles: entries,
            };
            zw.start_file("bundle_manifest.json", opts)?;
            zw.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
            zw.finish()?;
        }
        Ok(buf.into_inner())
    }

    /// 自动识别单环境 ZIP 与多环境 Bundle ZIP 并全部导入（防 Zip-Slip，跨机迁移直接可用）。
    pub fn import_zip_all_bytes(
        &self,
        bytes: &[u8],
        regenerate_seed: bool,
    ) -> Result<Vec<ProfileConfig>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).context("open zip archive")?;

        let manifest: Option<BundleManifest> = match archive.by_name("bundle_manifest.json") {
            Ok(f) => {
                let mut raw = String::new();
                f.take(2 * 1024 * 1024).read_to_string(&mut raw)?;
                Some(serde_json::from_str(&raw).context("invalid bundle_manifest.json in zip")?)
            }
            Err(_) => None,
        };

        let Some(manifest) = manifest else {
            let single = self.import_prefixed_from_archive(&mut archive, "", regenerate_seed)?;
            return Ok(vec![single]);
        };

        if manifest.profiles.is_empty() {
            return Err(anyhow!("bundle zip contains no profiles"));
        }

        let mut imported = Vec::with_capacity(manifest.profiles.len());
        for entry in &manifest.profiles {
            if entry.prefix.is_empty()
                || entry.prefix.starts_with('/')
                || entry.prefix.contains("..")
            {
                return Err(anyhow!("invalid bundle entry prefix {:?}", entry.prefix));
            }
            let p = self.import_prefixed_from_archive(&mut archive, &entry.prefix, regenerate_seed)?;
            imported.push(p);
        }
        Ok(imported)
    }

    /// 从 ZIP 备份安全导入单个 Profile（防 Zip-Slip；ID/Seed 冲突或指定时自动重分配隔离）。
    pub fn import_zip_bytes(
        &self,
        bytes: &[u8],
        regenerate_seed: bool,
    ) -> Result<ProfileConfig> {
        let list = self.import_zip_all_bytes(bytes, regenerate_seed)?;
        list.into_iter()
            .next()
            .ok_or_else(|| anyhow!("zip archive contained no profile"))
    }

    fn import_prefixed_from_archive<R: Read + std::io::Seek>(
        &self,
        archive: &mut ZipArchive<R>,
        prefix: &str,
        regenerate_seed: bool,
    ) -> Result<ProfileConfig> {
        let cfg_entry_name = format!("{}profile_config.json", prefix);
        let mut cfg: ProfileConfig = {
            let f = archive
                .by_name(&cfg_entry_name)
                .with_context(|| format!("zip archive missing {}", cfg_entry_name))?;
            let mut raw = String::new();
            f.take(2 * 1024 * 1024).read_to_string(&mut raw)?;
            serde_json::from_str(&raw).context("invalid profile_config.json in zip")?
        };

        let existing_seeds: HashMap<String, String> = self.all_seeds("")?;
        let id_valid = profile_id_re().is_match(&cfg.profile_id);
        let id_exists = id_valid
            && self
                .profile_dir(&cfg.profile_id)
                .map(|d| d.join("profile_config.json").exists())
                .unwrap_or(false);
        if !id_valid || id_exists {
            cfg.profile_id = generate_profile_id("km");
        }

        let seed_conflict = existing_seeds.contains_key(&cfg.fingerprint_seed.to_ascii_lowercase());
        if regenerate_seed || seed_conflict || cfg.fingerprint_seed.is_empty() {
            cfg.fingerprint_seed = generate_hex_seed();
        }

        let now = Local::now().to_rfc3339();
        if cfg.created_at.is_empty() {
            cfg.created_at = now.clone();
        }
        cfg.updated_at = now;
        cfg.storage.user_data_dir_rel = format!("profiles/{}/user_data", cfg.profile_id);

        let p_dir = self
            .profile_dir(&cfg.profile_id)
            .map_err(|e| anyhow!("{}", e))?;
        let ud_dir = self.resolve_user_data_dir(&cfg)?;
        fs::create_dir_all(&ud_dir)?;

        for i in 0..archive.len() {
            let f = archive.by_index(i)?;
            if f.is_dir() {
                continue;
            }
            let full_name = f.name().to_string();
            let Some(rel_name) = full_name.strip_prefix(prefix) else {
                continue;
            };
            if rel_name == "profile_config.json" || rel_name.is_empty() {
                continue;
            }
            let rel = Path::new(rel_name);
            if rel.is_absolute()
                || rel.components().any(|c| matches!(c, Component::ParentDir))
            {
                return Err(anyhow!("zip-slip blocked for entry {:?}", full_name));
            }
            if rel_name != "cookies_vault.json" && !rel_name.starts_with("user_data/") {
                continue;
            }
            if let Some(base) = rel.file_name().and_then(|s| s.to_str()) {
                if SKIP_FILES.contains(&base) {
                    continue;
                }
            }

            let dest = p_dir.join(rel);
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = File::create(&dest)?;
            std::io::copy(&mut f.take(256 * 1024 * 1024), &mut out)?;
        }

        write_json_atomic(&p_dir.join("profile_config.json"), &cfg)?;
        Ok(cfg)
    }
}
