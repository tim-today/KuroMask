#[cfg_attr(not(any(target_os = "macos", target_os = "windows", target_os = "linux")), allow(unused_imports))]
use anyhow::{anyhow, Context, Result};
use ring::digest::{Context as Sha256Ctx, SHA256};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::Write;
#[cfg(any(target_os = "windows", target_os = "linux"))]
use std::path::PathBuf;
use std::path::Path;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

const REPO_URL: &str = "https://github.com/tim-today/KuroMask";
const RELEASES_URL: &str = "https://github.com/tim-today/KuroMask/releases";
const LATEST_JSON_URL: &str =
    "https://github.com/tim-today/KuroMask/releases/latest/download/latest.json";
const GH_LATEST_API_URL: &str =
    "https://api.github.com/repos/tim-today/KuroMask/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub hot_update_supported: bool,
    pub release_url: String,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub repo_url: String,
    pub asset_name: String,
    pub download_url: String,
    pub sha256: String,
    pub asset_size: u64,
    pub checked: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateProgress {
    pub active: bool,
    pub stage: String, // idle | downloading | verifying | extracting | restarting | done | error
    pub percent: f64,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub eta_sec: u64,
    pub source: String,
    pub error: String,
    pub target_version: String,
}

fn check_cache() -> &'static RwLock<Option<(Instant, UpdateCheckInfo)>> {
    static CACHE: OnceLock<RwLock<Option<(Instant, UpdateCheckInfo)>>> = OnceLock::new();
    CACHE.get_or_init(|| RwLock::new(None))
}

fn progress_state() -> &'static RwLock<UpdateProgress> {
    static PROGRESS: OnceLock<RwLock<UpdateProgress>> = OnceLock::new();
    PROGRESS.get_or_init(|| RwLock::new(UpdateProgress::default()))
}

pub fn current_update_progress() -> UpdateProgress {
    progress_state().read().unwrap().clone()
}

fn set_progress(mut f: impl FnMut(&mut UpdateProgress)) {
    let mut g = progress_state().write().unwrap();
    f(&mut g);
}

/// 比较语义化版本号（如 "v1.4.3" vs "1.4.2"），若 latest > current 返回 true。
pub fn is_newer_semver(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        let core = s
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()
            .unwrap_or("");
        core.split('.')
            .filter_map(|p| p.parse::<u64>().ok())
            .collect()
    };
    let a = parse(latest);
    let b = parse(current);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let len = a.len().max(b.len());
    for i in 0..len {
        let va = *a.get(i).unwrap_or(&0);
        let vb = *b.get(i).unwrap_or(&0);
        if va != vb {
            return va > vb;
        }
    }
    false
}

pub fn platform_target_key() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "darwin-aarch64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "darwin-x86_64"
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "windows-x86_64"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x86_64"
    } else if cfg!(target_os = "android") {
        "android-universal"
    } else {
        "unknown"
    }
}

pub fn is_desktop_hot_update_supported() -> bool {
    cfg!(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux"
    ))
}

fn expected_asset_suffix(tag: &str) -> String {
    match platform_target_key() {
        "darwin-aarch64" => format!("KuroMask-{tag}-macos-arm64.zip"),
        "darwin-x86_64" => format!("KuroMask-{tag}-macos-x64.zip"),
        "windows-x86_64" => format!("KuroMask-{tag}-windows-x64.zip"),
        "linux-x86_64" => format!("KuroMask-{tag}-linux-x64.tar.gz"),
        "android-universal" => format!("KuroMask-{tag}-android-universal.apk"),
        _ => String::new(),
    }
}

fn build_http_client(timeout_sec: u64) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(timeout_sec))
        .user_agent(format!("KuroMask/{}", env!("CARGO_PKG_VERSION")))
        .build()?)
}

/// 检查最新版本（优先拉取 cockpit-tools 风格的 latest.json 清单，失败时回退 GitHub Releases API）。
pub async fn check_latest_update(force: bool) -> UpdateCheckInfo {
    let current = env!("CARGO_PKG_VERSION").to_string();
    if !force {
        if let Some((ts, cached)) = check_cache().read().unwrap().as_ref() {
            if ts.elapsed() < Duration::from_secs(1800) {
                return cached.clone();
            }
        }
    }

    let mut info = UpdateCheckInfo {
        current_version: current.clone(),
        latest_version: current.clone(),
        has_update: false,
        hot_update_supported: is_desktop_hot_update_supported(),
        release_url: RELEASES_URL.to_string(),
        release_name: String::new(),
        release_notes: String::new(),
        published_at: String::new(),
        repo_url: REPO_URL.to_string(),
        asset_name: String::new(),
        download_url: String::new(),
        sha256: String::new(),
        asset_size: 0,
        checked: false,
    };

    let Ok(client) = build_http_client(8) else {
        return info;
    };

    // 1. 优先尝试 latest.json（支持镜像加速直连回退）
    let manifest_urls = [
        LATEST_JSON_URL.to_string(),
        format!("https://ghfast.top/{LATEST_JSON_URL}"),
    ];
    for url in manifest_urls {
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>().await {
                    let ver = val
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .trim_start_matches(['v', 'V'])
                        .to_string();
                    if !ver.is_empty() {
                        let tag = val
                            .get("tag")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| format!("v{ver}"));
                        info.latest_version = ver.clone();
                        info.has_update = is_newer_semver(&ver, &current);
                        info.release_url = format!("{REPO_URL}/releases/tag/{tag}");
                        info.release_name = format!("KuroMask {tag}");
                        info.release_notes = val
                            .get("notes")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        info.published_at = val
                            .get("pub_date")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .chars()
                            .take(10)
                            .collect();
                        if let Some(plat) = val
                            .get("platforms")
                            .and_then(|p| p.get(platform_target_key()))
                        {
                            info.asset_name = plat
                                .get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            info.download_url = plat
                                .get("url")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            info.sha256 = plat
                                .get("sha256")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            info.asset_size =
                                plat.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                        }
                        info.checked = true;
                        break;
                    }
                }
            }
        }
    }

    // 2. 若 latest.json 不存在（如历史版本）或需要补充 Release Notes，回退 GitHub Releases API
    if !info.checked {
        if let Ok(resp) = client
            .get(GH_LATEST_API_URL)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>().await {
                    let tag = val
                        .get("tag_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    let clean = tag.trim_start_matches(['v', 'V']).to_string();
                    if !clean.is_empty() {
                        info.latest_version = clean.clone();
                        info.has_update = is_newer_semver(&clean, &current);
                        info.release_url = val
                            .get("html_url")
                            .and_then(|v| v.as_str())
                            .filter(|u| u.starts_with("https://github.com/"))
                            .unwrap_or(RELEASES_URL)
                            .to_string();
                        info.release_name = val
                            .get("name")
                            .and_then(|v| v.as_str())
                            .unwrap_or(tag)
                            .to_string();
                        info.release_notes = val
                            .get("body")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        info.published_at = val
                            .get("published_at")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .chars()
                            .take(10)
                            .collect();

                        let want_asset = expected_asset_suffix(tag);
                        if !want_asset.is_empty() {
                            if let Some(assets) = val.get("assets").and_then(|a| a.as_array()) {
                                for a in assets {
                                    let name =
                                        a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                                    if name == want_asset {
                                        info.asset_name = name.to_string();
                                        info.download_url = a
                                            .get("browser_download_url")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .to_string();
                                        info.asset_size =
                                            a.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                                        break;
                                    }
                                }
                            }
                        }
                        info.checked = true;
                    }
                }
            }
        }
    }

    if info.checked {
        *check_cache().write().unwrap() = Some((Instant::now(), info.clone()));
    }
    info
}

/// 下载并执行桌面端热更新（下载 -> SHA-256 校验 -> 解压 -> 生成自替换重启脚本）。
pub async fn download_and_install_hot_update(data_dir: &Path) -> Result<UpdateCheckInfo> {
    if !is_desktop_hot_update_supported() {
        return Err(anyhow!(
            "Hot self-update is only supported on desktop platforms"
        ));
    }
    if current_update_progress().active {
        return Err(anyhow!("An update installation is already in progress"));
    }

    let info = check_latest_update(true).await;
    if !info.checked {
        return Err(anyhow!("Failed to reach GitHub release metadata"));
    }
    if !info.has_update {
        return Err(anyhow!(
            "Already running the latest version (v{})",
            info.current_version
        ));
    }
    if info.download_url.trim().is_empty() {
        return Err(anyhow!(
            "No release package found for current platform ({})",
            platform_target_key()
        ));
    }

    set_progress(|p| {
        *p = UpdateProgress {
            active: true,
            stage: "downloading".into(),
            percent: 0.0,
            downloaded_bytes: 0,
            total_bytes: info.asset_size,
            speed_bps: 0,
            eta_sec: 0,
            source: String::new(),
            error: String::new(),
            target_version: info.latest_version.clone(),
        };
    });

    let stage_dir = data_dir.join("self_update");
    let _ = fs::remove_dir_all(&stage_dir);
    fs::create_dir_all(&stage_dir)?;
    let archive_name = if info.asset_name.is_empty() {
        "kuromask_update.pkg".to_string()
    } else {
        info.asset_name.clone()
    };
    let archive_path = stage_dir.join(&archive_name);

    let res = run_hot_update_pipeline(&info, &stage_dir, &archive_path).await;
    if let Err(ref e) = res {
        let msg = e.to_string();
        set_progress(|p| {
            p.active = false;
            p.stage = "error".into();
            p.error = msg.clone();
        });
    }
    res.map(|_| info)
}

async fn run_hot_update_pipeline(
    info: &UpdateCheckInfo,
    stage_dir: &Path,
    archive_path: &Path,
) -> Result<()> {
    let client = build_http_client(300)?;
    let candidates = [
        ("ghfast.top mirror", format!("https://ghfast.top/{}", info.download_url)),
        ("GitHub Releases", info.download_url.clone()),
    ];

    let mut downloaded_ok = false;
    let mut last_err = String::new();
    for (label, url) in candidates {
        set_progress(|p| {
            p.source = label.to_string();
            p.downloaded_bytes = 0;
            p.percent = 0.0;
        });
        match stream_download(&client, &url, archive_path, info.asset_size).await {
            Ok(()) => {
                downloaded_ok = true;
                break;
            }
            Err(e) => {
                last_err = format!("{label}: {e}");
            }
        }
    }
    if !downloaded_ok {
        return Err(anyhow!("Download failed: {last_err}"));
    }

    // SHA-256 校验（若 latest.json 提供了 sha256）
    if !info.sha256.trim().is_empty() {
        set_progress(|p| {
            p.stage = "verifying".into();
            p.percent = 92.0;
        });
        let actual = compute_file_sha256(archive_path)?;
        if !actual.eq_ignore_ascii_case(info.sha256.trim()) {
            return Err(anyhow!(
                "SHA-256 mismatch: expected {}, got {}",
                info.sha256,
                actual
            ));
        }
    }

    set_progress(|p| {
        p.stage = "extracting".into();
        p.percent = 96.0;
    });

    let stage_owned = stage_dir.to_path_buf();
    let archive_owned = archive_path.to_path_buf();
    tokio::task::spawn_blocking(move || spawn_platform_replacer(&archive_owned, &stage_owned))
        .await
        .map_err(|e| anyhow!("Replacer task join error: {e}"))??;

    set_progress(|p| {
        p.active = false;
        p.stage = "restarting".into();
        p.percent = 100.0;
    });

    // 短暂延迟让 HTTP 响应返回前端，随后退出当前进程交由热替换脚本拉起新版
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(650)).await;
        std::process::exit(0);
    });

    Ok(())
}

async fn stream_download(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_size: u64,
) -> Result<()> {
    let mut resp = client.get(url).send().await?;
    if !resp.status().is_success() {
        return Err(anyhow!("HTTP {}", resp.status()));
    }
    let total = resp.content_length().unwrap_or(expected_size);
    let mut file = fs::File::create(dest)?;
    let started = Instant::now();
    let mut downloaded: u64 = 0;

    while let Some(chunk) = resp.chunk().await? {
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;
        let elapsed = started.elapsed().as_secs_f64().max(0.05);
        let speed = (downloaded as f64 / elapsed) as u64;
        let pct = if total > 0 {
            ((downloaded as f64 / total as f64) * 90.0).min(90.0)
        } else {
            50.0
        };
        let eta = if total > downloaded && speed > 0 {
            (total - downloaded) / speed
        } else {
            0
        };
        set_progress(|p| {
            p.downloaded_bytes = downloaded;
            p.total_bytes = total;
            p.speed_bps = speed;
            p.percent = pct;
            p.eta_sec = eta;
        });
    }
    file.flush()?;
    if downloaded < 1024 {
        return Err(anyhow!("Downloaded file too small ({downloaded} bytes)"));
    }
    Ok(())
}

fn compute_file_sha256(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    let mut ctx = Sha256Ctx::new(&SHA256);
    ctx.update(&bytes);
    Ok(hex::encode(ctx.finish().as_ref()))
}

#[cfg(target_os = "macos")]
fn spawn_platform_replacer(archive_path: &Path, stage_dir: &Path) -> Result<()> {
    let extract_dir = stage_dir.join("extracted");
    fs::create_dir_all(&extract_dir)?;
    let status = std::process::Command::new("ditto")
        .args([
            "-xk",
            &archive_path.to_string_lossy(),
            &extract_dir.to_string_lossy(),
        ])
        .status()
        .context("run ditto -xk")?;
    if !status.success() {
        return Err(anyhow!("Failed to extract macOS update zip"));
    }
    let new_app = extract_dir.join("KuroMask.app");
    if !new_app.is_dir() {
        return Err(anyhow!("KuroMask.app not found in extracted archive"));
    }

    let exe = std::env::current_exe().context("resolve current_exe")?;
    // 若当前在 *.app/Contents/MacOS/kuromask 中运行，则替换该 .app；否则退化替换单二进制
    let maybe_app = exe
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("app"))
        .map(|p| p.to_path_buf());

    let pid = std::process::id();
    let script_path = stage_dir.join("apply_update.sh");

    let script = if let Some(target_app) = maybe_app {
        format!(
            r#"#!/bin/sh
set -e
PID={pid}
while kill -0 "$PID" 2>/dev/null; do sleep 0.2; done
SRC="{src}"
DST="{dst}"
BAK="{dst}.bak"
rm -rf "$BAK"
if [ -d "$DST" ]; then mv "$DST" "$BAK"; fi
if ditto "$SRC" "$DST"; then
  rm -rf "$BAK"
  xattr -cr "$DST" 2>/dev/null || true
  open -n "$DST"
else
  if [ -d "$BAK" ]; then mv "$BAK" "$DST"; fi
fi
"#,
            src = new_app.display(),
            dst = target_app.display()
        )
    } else {
        let new_bin = new_app.join("Contents").join("MacOS").join("kuromask");
        format!(
            r#"#!/bin/sh
set -e
PID={pid}
while kill -0 "$PID" 2>/dev/null; do sleep 0.2; done
cp -f "{src}" "{dst}"
chmod +x "{dst}"
nohup "{dst}" >/dev/null 2>&1 &
"#,
            src = new_bin.display(),
            dst = exe.display()
        )
    };

    fs::write(&script_path, script)?;
    std::process::Command::new("chmod")
        .args(["+x", &script_path.to_string_lossy()])
        .status()?;
    std::process::Command::new("sh")
        .arg(&script_path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .context("spawn macOS update script")?;
    Ok(())
}

#[cfg(target_os = "windows")]
fn spawn_platform_replacer(archive_path: &Path, stage_dir: &Path) -> Result<()> {
    let extract_dir = stage_dir.join("extracted");
    fs::create_dir_all(&extract_dir)?;
    let file = fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    archive.extract(&extract_dir)?;

    let mut new_exe: Option<PathBuf> = None;
    for entry in walkdir::WalkDir::new(&extract_dir).into_iter().flatten() {
        if entry.file_type().is_file()
            && entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case("KuroMask.exe")
        {
            new_exe = Some(entry.path().to_path_buf());
            break;
        }
    }
    let new_exe = new_exe.ok_or_else(|| anyhow!("KuroMask.exe not found in update zip"))?;
    let cur_exe = std::env::current_exe().context("resolve current_exe")?;
    let pid = std::process::id();
    let bat_path = stage_dir.join("apply_update.bat");

    let bat = format!(
        "@echo off\r\n\
:waitloop\r\n\
tasklist /FI \"PID eq {pid}\" 2>NUL | find /I \"{pid}\" >NUL\r\n\
if \"%ERRORLEVEL%\"==\"0\" (\r\n\
  timeout /t 1 /nobreak >NUL\r\n\
  goto waitloop\r\n\
)\r\n\
copy /Y \"{src}\" \"{dst}\"\r\n\
start \"\" \"{dst}\"\r\n",
        pid = pid,
        src = new_exe.display(),
        dst = cur_exe.display()
    );
    fs::write(&bat_path, bat)?;
    std::process::Command::new("cmd")
        .args(["/C", "start", "", "/B", &bat_path.to_string_lossy()])
        .spawn()
        .context("spawn Windows updater script")?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn spawn_platform_replacer(archive_path: &Path, stage_dir: &Path) -> Result<()> {
    let extract_dir = stage_dir.join("extracted");
    fs::create_dir_all(&extract_dir)?;
    let status = std::process::Command::new("tar")
        .args([
            "-xzf",
            &archive_path.to_string_lossy(),
            "-C",
            &extract_dir.to_string_lossy(),
        ])
        .status()
        .context("run tar -xzf")?;
    if !status.success() {
        return Err(anyhow!("Failed to extract Linux update archive"));
    }
    let mut new_bin: Option<PathBuf> = None;
    for entry in walkdir::WalkDir::new(&extract_dir).into_iter().flatten() {
        if entry.file_type().is_file() && entry.file_name().to_string_lossy() == "kuromask" {
            new_bin = Some(entry.path().to_path_buf());
            break;
        }
    }
    let new_bin = new_bin.ok_or_else(|| anyhow!("kuromask binary not found in update archive"))?;
    let cur_exe = std::env::current_exe().context("resolve current_exe")?;
    let pid = std::process::id();
    let script_path = stage_dir.join("apply_update.sh");

    let script = format!(
        r#"#!/bin/sh
set -e
PID={pid}
while kill -0 "$PID" 2>/dev/null; do sleep 0.2; done
cp -f "{src}" "{dst}.new"
chmod +x "{dst}.new"
mv -f "{dst}.new" "{dst}"
nohup "{dst}" >/dev/null 2>&1 &
"#,
        pid = pid,
        src = new_bin.display(),
        dst = cur_exe.display()
    );
    fs::write(&script_path, script)?;
    std::process::Command::new("chmod")
        .args(["+x", &script_path.to_string_lossy()])
        .status()?;
    std::process::Command::new("sh")
        .arg(&script_path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .context("spawn Linux update script")?;
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn spawn_platform_replacer(_archive_path: &Path, _stage_dir: &Path) -> Result<()> {
    Err(anyhow!("Hot update not supported on this platform"))
}
