use crate::storage::{write_json_atomic, Store, StoreError};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CookieEntry {
    pub domain: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<f64>,
    #[serde(default)]
    pub host_only: bool,
    #[serde(default)]
    pub http_only: bool,
    pub name: String,
    #[serde(default = "default_path")]
    pub path: String,
    #[serde(default = "default_samesite")]
    pub same_site: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub session: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_id: Option<String>,
    pub value: String,
}

fn default_path() -> String {
    "/".to_string()
}
fn default_samesite() -> String {
    "unspecified".to_string()
}

pub fn parse_cookie_editor_json(raw: &str) -> Result<Vec<CookieEntry>> {
    let mut cookies: Vec<CookieEntry> =
        serde_json::from_str(raw).context("parse Cookie-Editor JSON")?;
    for c in &mut cookies {
        if c.path.is_empty() {
            c.path = "/".to_string();
        }
        if c.same_site.is_empty() {
            c.same_site = "unspecified".to_string();
        }
    }
    Ok(cookies)
}

pub fn format_cookie_editor_json(cookies: &[CookieEntry]) -> Result<String> {
    Ok(serde_json::to_string_pretty(cookies)?)
}

pub fn parse_netscape_cookies(raw: &str) -> Result<Vec<CookieEntry>> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let mut trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut http_only = false;
        if let Some(rest) = trimmed.strip_prefix("#HttpOnly_") {
            http_only = true;
            trimmed = rest;
        } else if trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.len() < 7 {
            continue;
        }
        let domain = parts[0].trim().to_string();
        let include_sub = parts[1].trim().eq_ignore_ascii_case("TRUE");
        let path = if parts[2].trim().is_empty() {
            "/".to_string()
        } else {
            parts[2].trim().to_string()
        };
        let secure = parts[3].trim().eq_ignore_ascii_case("TRUE");
        let exp: f64 = parts[4].trim().parse().unwrap_or(0.0);
        let name = parts[5].to_string();
        let value = parts[6].to_string();

        out.push(CookieEntry {
            domain,
            expiration_date: if exp > 0.0 { Some(exp) } else { None },
            host_only: !include_sub,
            http_only,
            name,
            path,
            same_site: "unspecified".to_string(),
            secure,
            session: exp == 0.0,
            store_id: None,
            value,
        });
    }
    Ok(out)
}

pub fn format_netscape_cookies(cookies: &[CookieEntry]) -> String {
    let mut out = String::from("# Netscape HTTP Cookie File\n# Exported by KuroMask\n\n");
    for c in cookies {
        let prefix = if c.http_only { "#HttpOnly_" } else { "" };
        let sub = if c.host_only { "FALSE" } else { "TRUE" };
        let sec = if c.secure { "TRUE" } else { "FALSE" };
        let path = if c.path.is_empty() { "/" } else { &c.path };
        let exp = if c.session {
            0i64
        } else {
            c.expiration_date.unwrap_or(0.0) as i64
        };
        out.push_str(&format!(
            "{}{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            prefix, c.domain, sub, path, sec, exp, c.name, c.value
        ));
    }
    out
}

impl Store {
    pub fn load_profile_cookies(&self, profile_id: &str) -> Result<Vec<CookieEntry>, StoreError> {
        let _ = self.get(profile_id)?;
        let vault = self.profile_dir(profile_id)?.join("cookies_vault.json");
        if !vault.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(&vault).map_err(|e| StoreError::Other(e.into()))?;
        let parsed: Vec<CookieEntry> =
            serde_json::from_str(&raw).map_err(|e| StoreError::Other(e.into()))?;
        Ok(parsed)
    }

    pub fn save_profile_cookies(
        &self,
        profile_id: &str,
        incoming: Vec<CookieEntry>,
        replace: bool,
    ) -> Result<usize, StoreError> {
        let _ = self.get(profile_id)?;
        let vault = self.profile_dir(profile_id)?.join("cookies_vault.json");
        let mut merged = if replace || !vault.exists() {
            Vec::new()
        } else {
            self.load_profile_cookies(profile_id).unwrap_or_default()
        };

        let mut idx_map: HashMap<String, usize> = merged
            .iter()
            .enumerate()
            .map(|(i, c)| (cookie_key(c), i))
            .collect();
        for c in incoming {
            let k = cookie_key(&c);
            if let Some(&idx) = idx_map.get(&k) {
                merged[idx] = c;
            } else {
                idx_map.insert(k, merged.len());
                merged.push(c);
            }
        }

        write_json_atomic(&vault, &merged).map_err(StoreError::Other)?;
        Ok(merged.len())
    }
}

fn cookie_key(c: &CookieEntry) -> String {
    format!("{}|{}|{}", c.domain.to_ascii_lowercase(), c.path, c.name)
}
