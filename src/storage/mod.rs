pub mod backup;
pub mod cookies;

use crate::config::{generate_hex_seed, generate_profile_id, ProfileConfig};
use anyhow::{anyhow, Context, Result};
use chrono::Local;
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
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
        let mut dir = self.profile_dir(&cfg.profile_id)?;
        let expected = format!("profiles/{}/user_data", cfg.profile_id);
        let rel = &cfg.storage.user_data_dir_rel;
        if !rel.is_empty() && rel != &expected {
            // Older editors sometimes assigned a fresh ID only to the data path.
            // Keep a unique orphan accessible, but never share another profile's data.
            let legacy_id = rel.strip_prefix("profiles/")
                .and_then(|v| v.strip_suffix("/user_data"))
                .ok_or_else(|| anyhow!("Unsafe browser data directory: {rel}"))?;
            dir = self.profile_dir(legacy_id)?;
            if dir.join("profile_config.json").exists() || !dir.join("user_data").is_dir() {
                return Err(anyhow!("Missing or occupied browser data directory: {rel}"));
            }
            let saved = self.load_locked(&cfg.profile_id)?;
            if saved.storage.user_data_dir_rel != *rel {
                return Err(anyhow!("Cannot assign a different profile's browser data"));
            }
            for entry in fs::read_dir(self.profiles_root())? {
                let id = entry?.file_name().to_string_lossy().to_string();
                if id != cfg.profile_id && self.load_locked(&id).is_ok_and(|other| {
                    other.storage.user_data_dir_rel.eq_ignore_ascii_case(rel)
                }) {
                    return Err(anyhow!("Browser data directory shared with {id}: {rel}"));
                }
            }
        }
        let data = dir.join("user_data");
        for path in [self.profiles_root(), dir, data.clone()] {
            if path.is_symlink() {
                return Err(anyhow!("Profile storage cannot be a symbolic link: {:?}", path));
            }
        }
        Ok(data)
    }

    pub fn create(&self, cfg: &ProfileConfig) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.write().unwrap();
        let p_dir = self.profile_dir(&cfg.profile_id)?;
        let cfg_path = p_dir.join("profile_config.json");
        if cfg_path.exists() || p_dir.join("user_data").exists() {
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
        if parsed.profile_id != profile_id {
            return Err(StoreError::InvalidId(parsed.profile_id));
        }
        Ok(parsed)
    }

    pub fn update(&self, cfg: &ProfileConfig) -> Result<ProfileConfig, StoreError> {
        let _guard = self.mu.write().unwrap();
        let existing = self.load_locked(&cfg.profile_id)?;
        let mut next = cfg.clone();
        if next.browser_mode != existing.browser_mode {
            return Err(StoreError::Other(anyhow!("Browser mode is fixed at creation. Create a new profile to use another mode.")));
        }
        next.kernel_version = next.kernel_version.trim().to_string();
        // 防降级保护：若环境已存在浏览数据（user_data/Default），禁止把绑定的内核大版本降级，避免高版本 Cookie/WebData 数据库损坏
        if !existing.kernel_version.is_empty()
            && !next.kernel_version.is_empty()
            && next.kernel_version != existing.kernel_version
        {
            let existing_ud = self
                .resolve_user_data_dir(&existing)
                .map_err(StoreError::Other)?;
            if existing_ud.join("Default").is_dir() {
                if let (Some(old_maj), Some(new_maj)) = (
                    crate::runtime::chromium_dl::parse_major_version(&existing.kernel_version),
                    crate::runtime::chromium_dl::parse_major_version(&next.kernel_version),
                ) {
                    if new_maj < old_maj {
                        return Err(StoreError::Other(anyhow!(
                            "Cannot downgrade kernel from Chrome {} to Chrome {} on an existing profile (Chromium profile DB is forward-only). Create a new profile instead.",
                            old_maj,
                            new_maj
                        )));
                    }
                }
            }
        }
        // Editing or regenerating a profile must never switch its cookie store.
        next.storage.user_data_dir_rel = existing.storage.user_data_dir_rel;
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
        sanitized.network_and_proxy.proxy.ssh_private_key_path.clear();
        sanitized.network_and_proxy.proxy.username.clear();
        sanitized.network_and_proxy.proxy.password.clear();
        let path = p_dir.join("runtime_fingerprint.json");
        write_json_atomic(&path, &sanitized)?;
        Ok(path)
    }
}

pub(crate) fn write_json_atomic<T: serde::Serialize>(path: &Path, val: &T) -> Result<()> {
    let raw = serde_json::to_string_pretty(val)?;
    use std::io::Write;
    let tmp = path.with_extension(format!("{}.tmp", generate_hex_seed()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let result = writeln!(file, "{raw}").and_then(|_| {
        drop(file);
        fs::rename(&tmp, path)
    });
    if let Err(e) = result {
        let _ = fs::remove_file(tmp);
        return Err(e.into());
    }
    Ok(())
}
