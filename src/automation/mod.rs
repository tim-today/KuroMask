use crate::config::ProfileConfig;
use crate::runtime::SessionStatus;
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RunRequest {
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub engine: String,
    #[serde(default)]
    pub timeout_sec: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunResult {
    pub ok: bool,
    pub engine: String,
    pub profile_id: String,
    pub action: String,
    pub cdp_endpoint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineInfo {
    pub name: String,
    pub script_path: String,
    pub available: bool,
    pub install_cmd: String,
}

pub struct AutomationController {
    base_dir: Option<PathBuf>,
}

impl AutomationController {
    pub fn new(base_dir: Option<PathBuf>) -> Self {
        Self { base_dir }
    }

    pub fn list_engines(&self) -> Vec<EngineInfo> {
        let defs = [
            ("patchright", "run_patchright.py", "patchright"),
            ("nodriver", "run_nodriver.py", "nodriver"),
            ("zendriver", "run_zendriver.py", "zendriver"),
        ];
        defs.iter()
            .map(|(name, script, pkg)| {
                let p = self.locate_runner(script);
                EngineInfo {
                    name: (*name).to_string(),
                    script_path: p
                        .as_ref()
                        .map(|pb| pb.display().to_string())
                        .unwrap_or_default(),
                    available: p.is_some(),
                    install_cmd: format!(
                        "pip install -i https://pypi.tuna.tsinghua.edu.cn/simple {}",
                        pkg
                    ),
                }
            })
            .collect()
    }

    pub async fn run(
        &self,
        cfg: &ProfileConfig,
        status: &SessionStatus,
        req: &RunRequest,
    ) -> Result<RunResult> {
        if !cfg.automation.enabled {
            return Err(anyhow!(
                "Profile is in pure manual mode (automation.enabled=false); automation call rejected"
            ));
        }
        let cdp_port = status.cdp_port.unwrap_or(0);
        if !status.running || cdp_port == 0 {
            return Err(anyhow!(
                "Profile is not running or has no local 127.0.0.1 CDP port exposed"
            ));
        }

        let engine = if req.engine.trim().is_empty() {
            cfg.automation.engine.trim().to_ascii_lowercase()
        } else {
            req.engine.trim().to_ascii_lowercase()
        };
        let script_name = match engine.as_str() {
            "patchright" => "run_patchright.py",
            "nodriver" => "run_nodriver.py",
            "zendriver" => "run_zendriver.py",
            other => {
                return Err(anyhow!(
                    "unsupported automation engine {:?} (choose patchright / nodriver / zendriver)",
                    other
                ));
            }
        };
        let script_path = self
            .locate_runner(script_name)
            .ok_or_else(|| anyhow!("automation runner script {} not found", script_name))?;

        let action = if req.action.trim().is_empty() {
            "probe_stealth"
        } else {
            req.action.trim()
        };

        let timeout_sec = if req.timeout_sec > 0 {
            req.timeout_sec
        } else {
            cfg.automation
                .engine_options
                .as_ref()
                .map(|o| o.launch_timeout_sec)
                .filter(|&v| v > 0)
                .unwrap_or(30)
        };

        let default_py = if cfg!(target_os = "windows") {
            "python"
        } else {
            "python3"
        };
        let python_bin = cfg
            .automation
            .engine_options
            .as_ref()
            .map(|o| o.python_bin.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| env::var("KUROMASK_PYTHON").ok())
            .unwrap_or_else(|| default_py.to_string());

        let cdp_url = format!("http://127.0.0.1:{}", cdp_port);
        let mut cmd = Command::new(&python_bin);
        cmd.arg(&script_path)
            .arg("--profile-id")
            .arg(&cfg.profile_id)
            .arg("--cdp-host")
            .arg("127.0.0.1")
            .arg("--cdp-port")
            .arg(cdp_port.to_string())
            .arg("--cdp-url")
            .arg(&cdp_url)
            .arg("--action")
            .arg(action);
        if !req.url.trim().is_empty() {
            cmd.arg("--url").arg(req.url.trim());
        }

        let output = tokio::time::timeout(Duration::from_secs(timeout_sec), cmd.output())
            .await
            .map_err(|_| anyhow!("{} timed out after {}s", engine, timeout_sec))??;

        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let fallback = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let detail = if !err_msg.is_empty() {
                err_msg
            } else if !fallback.is_empty() {
                fallback
            } else {
                format!("exit code {:?}", output.status.code())
            };
            return Ok(RunResult {
                ok: false,
                engine,
                profile_id: cfg.profile_id.clone(),
                action: action.to_string(),
                cdp_endpoint: cdp_url,
                data: None,
                error: detail,
            });
        }

        let data: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            serde_json::json!({
                "raw_stdout": String::from_utf8_lossy(&output.stdout).trim()
            })
        });

        Ok(RunResult {
            ok: true,
            engine,
            profile_id: cfg.profile_id.clone(),
            action: action.to_string(),
            cdp_endpoint: cdp_url,
            data: Some(data),
            error: String::new(),
        })
    }

    fn locate_runner(&self, filename: &str) -> Option<PathBuf> {
        let mut candidates = Vec::new();
        if let Some(base) = &self.base_dir {
            candidates.push(base.join("providers/python/automation_runners").join(filename));
            candidates.push(base.join("automation_runners").join(filename));
        }
        if let Ok(cwd) = env::current_dir() {
            candidates.push(cwd.join("providers/python/automation_runners").join(filename));
        }
        if let Ok(exe) = env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("providers/python/automation_runners").join(filename));
                candidates.push(dir.join("../providers/python/automation_runners").join(filename));
                // macOS .app bundle: KuroMask.app/Contents/Resources/providers/python/automation_runners/
                candidates.push(
                    dir.join("../Resources/providers/python/automation_runners")
                        .join(filename),
                );
            }
        }
        candidates.into_iter().find(|p: &PathBuf| Path::new(p).is_file())
    }
}
