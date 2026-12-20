pub mod backup;
pub mod cookies;

use crate::config::{generate_hex_seed, generate_profile_id, ProfileConfig};
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{OnceLock, RwLock};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("profile not found: {0}")]
    NotFound(String),
    #[error("profile already exists: {0}")]
    AlreadyExists(String),
    #[error("invalid profile id: {0}")]
    InvalidId(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

#[derive(Debug, Default, Clone)]
pub struct ListFilter {
    pub group: String,
    pub tag: String,
    pub query: String,
}

pub struct Store {
    mu: RwLock<()>,
    data_dir: PathBuf,
}

fn profile_id_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-zA-Z0-9_-]{8,64}$").unwrap())
}

impl Store {
    pub fn new(data_dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(data_dir.join("profiles"))
            .with_context(|| format!("create profiles dir in {:?}", data_dir))?;
        Ok(Self {
            mu: RwLock::new(()),
            data_dir,
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn profiles_root(&self) -> PathBuf {
        self.data_dir.join("profiles")
    }

    pub fn profile_dir(&self, profile_id: &str) -> Result<PathBuf, StoreError> {
        if !profile_id_re().is_match(profile_id) {
            return Err(StoreError::InvalidId(profile_id.to_string()));
        }
        Ok(self.profiles_root().join(profile_id))
    }

    pub fn resolve_user_data_dir(&self, cfg: &ProfileConfig) -> Result<PathBuf> {
        let rel = if cfg.storage.user_data_dir_rel.is_empty() {
            format!("profiles/{}/user_data", cfg.profile_id)
        } else {
            cfg.storage.user_data_dir_rel.clone()
        };
        let rel_path = Path::new(&rel);
        if rel_path.is_absolute()
            || rel_path
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(anyhow!("unsafe user_data_dir_rel {:?}", rel));
        }
        Ok(self.data_dir.join(rel_path))
    }

    pub fn create(&self, cfg: &ProfileConfig) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.write().unwrap();
        let p_dir = self.profile_dir(&cfg.profile_id)?;
        let cfg_path = p_dir.join("profile_config.json");
        if cfg_path.exists() {
            return Err(StoreError::AlreadyExists(cfg.profile_id.clone()));
        }

        let mut next = cfg.clone();
        let now = Local::now().to_rfc3339();
        if next.created_at.is_empty() {
            next.created_at = now.clone();
        }
        next.updated_at = now;

        let ud = self
            .resolve_user_data_dir(&next)
            .map_err(StoreError::Other)?;
        fs::create_dir_all(&p_dir).map_err(|e| StoreError::Other(e.into()))?;
        fs::create_dir_all(&ud).map_err(|e| StoreError::Other(e.into()))?;
        write_json_atomic(&cfg_path, &next).map_err(StoreError::Other)?;
        Ok(next)
    }

    pub fn get(&self, profile_id: &str) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.read().unwrap();
        self.load_locked(profile_id)
    }

    fn load_locked(&self, profile_id: &str) -> Result<ProfileConfig, StoreError> {
        let p_dir = self.profile_dir(profile_id)?;
        let cfg_path = p_dir.join("profile_config.json");
        if !cfg_path.exists() {
            return Err(StoreError::NotFound(profile_id.to_string()));
        }
        let raw = fs::read_to_string(&cfg_path).map_err(|e| StoreError::Other(e.into()))?;
        let parsed: ProfileConfig =
            serde_json::from_str(&raw).map_err(|e| StoreError::Other(e.into()))?;
        Ok(parsed)
    }

    pub fn update(&self, cfg: &ProfileConfig) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.write().unwrap();
        let existing = self.load_locked(&cfg.profile_id)?;
        let mut next = cfg.clone();
        if next.created_at.is_empty() {
            next.created_at = existing.created_at;
        }
        next.updated_at = Local::now().to_rfc3339();

        let ud = self
            .resolve_user_data_dir(&next)
            .map_err(StoreError::Other)?;
        fs::create_dir_all(&ud).map_err(|e| StoreError::Other(e.into()))?;
        let p_dir = self.profile_dir(&next.profile_id)?;
        write_json_atomic(&p_dir.join("profile_config.json"), &next).map_err(StoreError::Other)?;
        Ok(next)
    }

    pub fn delete(&self, profile_id: &str) -> Result<(), StoreError> {
        let _guard = self.mu.write().unwrap();
        let p_dir = self.profile_dir(profile_id)?;
        if !p_dir.exists() {
            return Err(StoreError::NotFound(profile_id.to_string()));
        }
        fs::remove_dir_all(&p_dir).map_err(|e| StoreError::Other(e.into()))?;
        Ok(())
    }

    pub fn list(&self, filter: &ListFilter) -> Result<Vec<ProfileConfig>> {
        let _guard = self.mu.read().unwrap();
        let mut out = Vec::new();
        let q = filter.query.trim().to_ascii_lowercase();
        for entry in fs::read_dir(self.profiles_root())? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let Ok(cfg) = self.load_locked(&name) else {
                continue;
            };
            if !filter.group.is_empty() && cfg.group != filter.group {
                continue;
            }
            if !filter.tag.is_empty() && !cfg.tags.iter().any(|t| t == &filter.tag) {
                continue;
            }
            if !q.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    cfg.profile_id,
                    cfg.name,
                    cfg.group,
                    cfg.notes,
                    cfg.tags.join(" ")
                )
                .to_ascii_lowercase();
                if !hay.contains(&q) {
                    continue;
                }
            }
            out.push(cfg);
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(out)
    }

    /// 克隆环境：强制重新生成 profile_id 与确定性 fingerprint_seed，并隔离 user_data 目录。
    pub fn clone_profile(
        &self,
        src_id: &str,
        new_name: Option<&str>,
    ) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.write().unwrap();
        let src = self.load_locked(src_id)?;
        let mut cloned = src.clone();
        let new_id = generate_profile_id("km");
        let now = Local::now().to_rfc3339();

        cloned.profile_id = new_id.clone();
        cloned.name = match new_name.map(str::trim).filter(|s| !s.is_empty()) {
            Some(n) => n.to_string(),
            None => format!("{} (Clone)", src.name),
        };
        cloned.fingerprint_seed = generate_hex_seed();
        crate::fingerprint::preset_pool::diversify_browser_identity(&mut cloned);
        cloned.created_at = now.clone();
        cloned.updated_at = now;
        cloned.storage.user_data_dir_rel = format!("profiles/{}/user_data", new_id);

        let p_dir = self.profile_dir(&new_id)?;
        let ud = self
            .resolve_user_data_dir(&cloned)
            .map_err(StoreError::Other)?;
        fs::create_dir_all(&p_dir).map_err(|e| StoreError::Other(e.into()))?;
        fs::create_dir_all(&ud).map_err(|e| StoreError::Other(e.into()))?;
        write_json_atomic(&p_dir.join("profile_config.json"), &cloned)
            .map_err(StoreError::Other)?;
        Ok(cloned)
    }

    /// 返回现有全部 Profile 的 seed(lower) -> profile_id 映射，用于 R08 全局唯一性查重。
    pub fn all_seeds(&self, exclude_profile_id: &str) -> Result<HashMap<String, String>> {
        let _guard = self.mu.read().unwrap();
        let mut seeds = HashMap::new();
        for entry in fs::read_dir(self.profiles_root())? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if name == exclude_profile_id {
                continue;
            }
            if let Ok(cfg) = self.load_locked(&name) {
                if !cfg.fingerprint_seed.is_empty() {
                    seeds.insert(cfg.fingerprint_seed.to_ascii_lowercase(), cfg.profile_id);
                }
            }
        }
        Ok(seeds)
    }

    /// 写入供 Chromium --fingerprint-config 读取的运行期快照（自动擦除上游代理账密）。
    pub fn write_runtime_fingerprint_config(&self, cfg: &ProfileConfig) -> Result<PathBuf> {
        let p_dir = self
            .profile_dir(&cfg.profile_id)
            .map_err(|e| anyhow!("{}", e))?;
        let mut sanitized = cfg.clone();
        sanitized.network_and_proxy.proxy.username.clear();
        sanitized.network_and_proxy.proxy.password.clear();
        let path = p_dir.join("runtime_fingerprint.json");
        write_json_atomic(&path, &sanitized)?;
        Ok(path)
    }
}

pub(crate) fn write_json_atomic<T: serde::Serialize>(path: &Path, val: &T) -> Result<()> {
    let raw = serde_json::to_string_pretty(val)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, format!("{}\n", raw))?;
    fs::rename(&tmp, path)?;
    Ok(())
}
