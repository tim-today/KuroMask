use crate::config::{generate_hex_seed, generate_profile_id, ProfileConfig};
use crate::storage::{profile_id_re, write_json_atomic, Store};
use anyhow::{anyhow, Context, Result};
use chrono::Local;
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

impl Store {
    /// 将指定 Profile 配置与独立 user_data 目录打包导出为 ZIP 字节（跳过锁文件与大缓存）。
    pub fn export_zip_bytes(&self, profile_id: &str) -> Result<Vec<u8>> {
        let cfg = self.get(profile_id).map_err(|e| anyhow!("{}", e))?;
        let p_dir = self.profile_dir(profile_id).map_err(|e| anyhow!("{}", e))?;
        let ud_dir = self.resolve_user_data_dir(&cfg)?;

        let mut buf = Cursor::new(Vec::new());
        {
            let mut zw = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            let cfg_json = serde_json::to_string_pretty(&cfg)?;
            zw.start_file("profile_config.json", opts)?;
            zw.write_all(cfg_json.as_bytes())?;

            let vault = p_dir.join("cookies_vault.json");
            if vault.is_file() {
                zw.start_file("cookies_vault.json", opts)?;
                let mut f = File::open(&vault)?;
                std::io::copy(&mut f, &mut zw)?;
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
                    let zip_name = format!("user_data/{}", rel.to_string_lossy().replace('\\', "/"));
                    zw.start_file(zip_name, opts)?;
                    let mut f = File::open(entry.path())?;
                    std::io::copy(&mut f, &mut zw)?;
                }
            }
            zw.finish()?;
        }

        Ok(buf.into_inner())
    }

    /// 从 ZIP 备份安全导入 Profile（防 Zip-Slip；ID/Seed 冲突或指定时自动重分配隔离）。
    pub fn import_zip_bytes(
        &self,
        bytes: &[u8],
        regenerate_seed: bool,
    ) -> Result<ProfileConfig> {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).context("open zip archive")?;

        let mut cfg: ProfileConfig = {
            let f = archive
                .by_name("profile_config.json")
                .context("zip archive missing profile_config.json")?;
            let mut raw = String::new();
            f.take(2 * 1024 * 1024).read_to_string(&mut raw)?;
            serde_json::from_str(&raw).context("invalid profile_config.json in zip")?
        };

        let existing_seeds = self.all_seeds("")?;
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
            let name = f.name().to_string();
            if name == "profile_config.json" {
                continue;
            }
            let rel = Path::new(&name);
            if rel.is_absolute()
                || rel.components().any(|c| matches!(c, Component::ParentDir))
            {
                return Err(anyhow!("zip-slip blocked for entry {:?}", name));
            }
            if name != "cookies_vault.json" && !name.starts_with("user_data/") {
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
