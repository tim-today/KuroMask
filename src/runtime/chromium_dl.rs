use anyhow::{anyhow, Context, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const RECOMMENDED_CFT_VERSION: &str = "134.0.6998.165";

/// 判断浏览器路径是否为官方品牌版 Google Chrome（Chrome 137+ 在品牌版中移除了 --load-extension 支持，
/// 必须使用 Chrome for Testing / Chromium 才能加载 MV3 深度指纹仿真扩展）。
pub fn is_branded_google_chrome(path: &Path) -> bool {
    let s = path.to_string_lossy().to_ascii_lowercase();
    if s.contains("chrome for testing")
        || s.contains("chromium")
        || s.contains("chrome-mac")
        || s.contains("chrome-win")
        || s.contains("chrome-linux")
    {
        return false;
    }
    s.contains("google chrome") || s.contains("google\\chrome\\application\\chrome.exe") || s.contains("google/chrome")
}

/// 探测本机已安装的官方签名 Google Chrome（用于原生零注入隔离模式，通过 Google 账号登录风控）。
pub fn detect_system_branded_chrome() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Google Chrome Beta.app/Contents/MacOS/Google Chrome Beta",
    ];
    #[cfg(target_os = "windows")]
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    #[cfg(target_os = "linux")]
    let candidates = [
        "/usr/bin/google-chrome-stable",
        "/usr/bin/google-chrome",
        "/opt/google/chrome/chrome",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn cft_platform_key() -> Result<&'static str> {
    if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            Ok("mac-arm64")
        } else {
            Ok("mac-x64")
        }
    } else if cfg!(target_os = "windows") {
        Ok("win64")
    } else if cfg!(target_os = "linux") {
        Ok("linux64")
    } else {
        Err(anyhow!("Unsupported OS for automatic Chrome for Testing download"))
    }
}

pub fn expected_installed_binary(data_dir: &Path) -> Option<PathBuf> {
    let root = data_dir.join("chromium");
    let plat = cft_platform_key().ok()?;
    let candidate = if cfg!(target_os = "macos") {
        root.join(format!("chrome-{}", plat))
            .join("Google Chrome for Testing.app")
            .join("Contents")
            .join("MacOS")
            .join("Google Chrome for Testing")
    } else if cfg!(target_os = "windows") {
        root.join(format!("chrome-{}", plat)).join("chrome.exe")
    } else {
        root.join(format!("chrome-{}", plat)).join("chrome")
    };
    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

/// 一键下载并解压官方 Chrome for Testing（优先走国内 npmmirror 高速镜像，自动回退 Google 官方源），
/// 安装到 `<data_dir>/chromium/` 目录中并返回可执行文件路径。
pub async fn download_and_install_chromium(data_dir: &Path) -> Result<PathBuf> {
    if let Some(existing) = expected_installed_binary(data_dir) {
        return Ok(existing);
    }

    let plat = cft_platform_key()?;
    let urls = [
        format!(
            "https://registry.npmmirror.com/-/binary/chrome-for-testing/{ver}/{plat}/chrome-{plat}.zip",
            ver = RECOMMENDED_CFT_VERSION,
            plat = plat
        ),
        format!(
            "https://storage.googleapis.com/chrome-for-testing-public/{ver}/{plat}/chrome-{plat}.zip",
            ver = RECOMMENDED_CFT_VERSION,
            plat = plat
        ),
    ];

    let target_root = data_dir.join("chromium");
    fs::create_dir_all(&target_root)?;
    let zip_path = target_root.join(format!("chrome-{}.zip", plat));

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .user_agent("KuroMask/1.0")
        .build()?;

    let mut downloaded = false;
    let mut errs = Vec::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(mut resp) if resp.status().is_success() => {
                let mut file = File::create(&zip_path)
                    .with_context(|| format!("create {:?}", zip_path))?;
                let mut ok = true;
                while let Some(chunk_res) = resp.chunk().await.transpose() {
                    match chunk_res {
                        Ok(chunk) => {
                            if let Err(e) = file.write_all(&chunk) {
                                errs.push(format!("{}: write error: {}", url, e));
                                ok = false;
                                break;
                            }
                        }
                        Err(e) => {
                            errs.push(format!("{}: stream error: {}", url, e));
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    downloaded = true;
                    break;
                }
            }
            Ok(resp) => errs.push(format!("{}: HTTP {}", url, resp.status())),
            Err(e) => errs.push(format!("{}: {}", url, e)),
        }
    }

    if !downloaded {
        let _ = fs::remove_file(&zip_path);
        return Err(anyhow!(
            "Failed to download Chrome for Testing {}: {}",
            RECOMMENDED_CFT_VERSION,
            errs.join("; ")
        ));
    }

    let target_root_clone = target_root.clone();
    let zip_path_clone = zip_path.clone();
    tokio::task::spawn_blocking(move || extract_cft_zip(&zip_path_clone, &target_root_clone))
        .await
        .map_err(|e| anyhow!("extract task join error: {}", e))??;

    let _ = fs::remove_file(&zip_path);

    if cfg!(target_os = "macos") {
        let _ = Command::new("xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&target_root)
            .output();
    }

    expected_installed_binary(data_dir).ok_or_else(|| {
        anyhow!(
            "Chrome for Testing extracted into {:?}, but executable binary was not found",
            target_root
        )
    })
}

fn extract_cft_zip(zip_path: &Path, dest_dir: &Path) -> Result<()> {
    // macOS .app bundle 内含大量 Framework 符号链接，优先使用系统 unzip 完整保留符号链接与可执行权限
    #[cfg(unix)]
    {
        let status = Command::new("unzip")
            .arg("-oq")
            .arg(zip_path)
            .arg("-d")
            .arg(dest_dir)
            .status()
            .context("run system unzip")?;
        if !status.success() {
            return Err(anyhow!("unzip exited with status {}", status));
        }
        return Ok(());
    }

    #[cfg(windows)]
    {
        let f = File::open(zip_path)?;
        let mut archive = zip::ZipArchive::new(f)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
                continue;
            };
            let out_path = dest_dir.join(rel);
            if entry.is_dir() {
                fs::create_dir_all(&out_path)?;
            } else {
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out_file = File::create(&out_path)?;
                std::io::copy(&mut entry, &mut out_file)?;
            }
        }
        Ok(())
    }
}
