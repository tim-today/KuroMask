use anyhow::{anyhow, Context, Result};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const RECOMMENDED_CFT_VERSION: &str = "134.0.6998.165";
pub const FP_CHROMIUM_VER_MAC_X64: &str = "152.0.7977.82";
pub const FP_CHROMIUM_VER_STANDARD: &str = "148.0.7778.215";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserEngineKind {
    /// 开源 C++ 补丁指纹内核（adryfish / pocchian fingerprint-chromium）：
    /// 零 --load-extension、零 JS 注入，所有指纹在 Blink/Skia/ANGLE/Audio C++ 层原生隔离。
    FingerprintChromium,
    /// 官方签名 Google Chrome（原生零注入纯净隔离模式）。
    BrandedGoogleChrome,
    /// Chrome for Testing / 普通 Chromium（通过 Proxy 隐身 MV3 扩展层仿真）。
    StandardChromium,
}

impl BrowserEngineKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            BrowserEngineKind::FingerprintChromium => "fingerprint_chromium",
            BrowserEngineKind::BrandedGoogleChrome => "branded_chrome",
            BrowserEngineKind::StandardChromium => "standard_chromium",
        }
    }
}

pub fn recommended_fp_chromium_version() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        FP_CHROMIUM_VER_MAC_X64
    } else {
        FP_CHROMIUM_VER_STANDARD
    }
}

/// 识别目标浏览器可执行文件所属内核类型。
pub fn classify_browser_engine(path: &Path) -> BrowserEngineKind {
    if is_fingerprint_chromium(path) {
        BrowserEngineKind::FingerprintChromium
    } else if is_branded_google_chrome(path) {
        BrowserEngineKind::BrandedGoogleChrome
    } else {
        BrowserEngineKind::StandardChromium
    }
}

/// 判断是否为 C++ 指纹内核（fingerprint-chromium / ungoogled-chromium 带指纹补丁目录或标记文件）。
pub fn is_fingerprint_chromium(path: &Path) -> bool {
    let s = path.to_string_lossy().to_ascii_lowercase();
    if s.contains("fingerprint-chromium") || s.contains("fingerprint_chromium") {
        return true;
    }
    // 检查上级目录是否存在 KuroMask 安装写入的标记文件 `.kuromask-fp-chromium`
    let mut cur = path.parent();
    for _ in 0..5 {
        if let Some(dir) = cur {
            if dir.join(".kuromask-fp-chromium").is_file() {
                return true;
            }
            cur = dir.parent();
        } else {
            break;
        }
    }
    false
}

/// 判断浏览器路径是否为官方品牌版 Google Chrome。
pub fn is_branded_google_chrome(path: &Path) -> bool {
    if is_fingerprint_chromium(path) {
        return false;
    }
    let s = path.to_string_lossy().to_ascii_lowercase();
    if s.contains("chrome for testing")
        || s.contains("chromium")
        || s.contains("chrome-mac")
        || s.contains("chrome-win")
        || s.contains("chrome-linux")
    {
        return false;
    }
    s.contains("google chrome")
        || s.contains("google\\chrome\\application\\chrome.exe")
        || s.contains("google/chrome")
}

/// 探测本机已安装的官方签名 Google Chrome。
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

/// 探测已通过 KuroMask 安装到 `<data_dir>/fingerprint-chromium/` 的 C++ 指纹内核可执行文件。
pub fn expected_installed_fp_chromium(data_dir: &Path) -> Option<PathBuf> {
    let root = data_dir.join("fingerprint-chromium");
    if !root.is_dir() {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        let p = root
            .join("Chromium.app")
            .join("Contents")
            .join("MacOS")
            .join("Chromium");
        if p.is_file() {
            return Some(p);
        }
    }
    #[cfg(target_os = "windows")]
    {
        let direct = root.join("chrome.exe");
        if direct.is_file() {
            return Some(direct);
        }
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let cand = ent.path().join("chrome.exe");
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let direct = root.join("chrome");
        if direct.is_file() {
            return Some(direct);
        }
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let cand = ent.path().join("chrome");
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

/// 一键下载并安装 C++ 指纹内核（fingerprint-chromium），支持 macOS (arm64/x64)、Windows (x64)、Linux (x64)，
/// 自动尝试 GitHub 直连与国内高速镜像回退。
pub async fn download_and_install_fp_chromium(data_dir: &Path) -> Result<PathBuf> {
    if let Some(existing) = expected_installed_fp_chromium(data_dir) {
        return Ok(existing);
    }

    let (asset_name, direct_url): (&str, String) = if cfg!(target_os = "macos") {
        if cfg!(target_arch = "x86_64") {
            let name = "ungoogled-chromium_152.0.7977.82-1.1_x86_64-macos-adhoc-tellsfix.dmg";
            (
                name,
                format!(
                    "https://github.com/pocchian/fingerprint-chromium-macos-x86_64/releases/download/v{}/{}",
                    FP_CHROMIUM_VER_MAC_X64, name
                ),
            )
        } else {
            let name = "ungoogled-chromium_148.0.7778.215-1.1_macos.dmg";
            (
                name,
                format!(
                    "https://github.com/adryfish/fingerprint-chromium/releases/download/{}/{}",
                    FP_CHROMIUM_VER_STANDARD, name
                ),
            )
        }
    } else if cfg!(target_os = "windows") {
        let name = "ungoogled-chromium_148.0.7778.215-1.1_windows_x64.zip";
        (
            name,
            format!(
                "https://github.com/adryfish/fingerprint-chromium/releases/download/{}/{}",
                FP_CHROMIUM_VER_STANDARD, name
            ),
        )
    } else if cfg!(target_os = "linux") {
        let name = "ungoogled-chromium-148.0.7778.215-1-x86_64_linux.tar.xz";
        (
            name,
            format!(
                "https://github.com/adryfish/fingerprint-chromium/releases/download/{}/{}",
                FP_CHROMIUM_VER_STANDARD, name
            ),
        )
    } else {
        return Err(anyhow!("Unsupported OS for automatic fingerprint-chromium download"));
    };

    let urls = [
        format!("https://ghfast.top/{}", direct_url),
        direct_url.clone(),
        format!("https://gh-proxy.com/{}", direct_url),
    ];

    let target_root = data_dir.join("fingerprint-chromium");
    fs::create_dir_all(&target_root)?;
    let dl_path = target_root.join(asset_name);

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .user_agent("KuroMask/1.2")
        .build()?;

    let mut downloaded = false;
    let mut errs = Vec::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(mut resp) if resp.status().is_success() => {
                let mut file = File::create(&dl_path)
                    .with_context(|| format!("create {:?}", dl_path))?;
                let mut ok = true;
                let mut total_bytes: u64 = 0;
                while let Some(chunk) = resp.chunk().await.transpose() {
                    match chunk {
                        Ok(bytes) => {
                            total_bytes += bytes.len() as u64;
                            if let Err(e) = file.write_all(&bytes) {
                                errs.push(format!("write error: {}", e));
                                ok = false;
                                break;
                            }
                        }
                        Err(e) => {
                            errs.push(format!("{}: {}", url, e));
                            ok = false;
                            break;
                        }
                    }
                }
                // 防止镜像返回 HTML 错误页被误判为成功（真实包体均 > 50MB）
                if ok && total_bytes > 50 * 1024 * 1024 {
                    downloaded = true;
                    break;
                } else if ok {
                    errs.push(format!("{}: unexpected small download ({} bytes)", url, total_bytes));
                }
            }
            Ok(resp) => errs.push(format!("{}: HTTP {}", url, resp.status())),
            Err(e) => errs.push(format!("{}: {}", url, e)),
        }
    }

    if !downloaded {
        let _ = fs::remove_file(&dl_path);
        return Err(anyhow!(
            "Failed to download fingerprint-chromium: {}",
            errs.join("; ")
        ));
    }

    let extract_res = install_downloaded_fp_archive(&dl_path, &target_root);
    let _ = fs::remove_file(&dl_path);
    extract_res?;

    let _ = fs::write(
        target_root.join(".kuromask-fp-chromium"),
        recommended_fp_chromium_version(),
    );

    expected_installed_fp_chromium(data_dir).ok_or_else(|| {
        anyhow!(
            "fingerprint-chromium extracted to {:?} but executable not found",
            target_root
        )
    })
}

fn install_downloaded_fp_archive(archive_path: &Path, target_root: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let mnt = target_root.join(".dmg_mnt");
        let _ = fs::remove_dir_all(&mnt);
        fs::create_dir_all(&mnt)?;

        let attach = Command::new("hdiutil")
            .args([
                "attach",
                "-nobrowse",
                "-readonly",
                "-mountpoint",
                &mnt.to_string_lossy(),
                &archive_path.to_string_lossy(),
            ])
            .output()
            .context("run hdiutil attach")?;
        if !attach.status.success() {
            let _ = fs::remove_dir_all(&mnt);
            return Err(anyhow!(
                "hdiutil attach failed: {}",
                String::from_utf8_lossy(&attach.stderr)
            ));
        }

        let copy_res = (|| -> Result<()> {
            let mut app_src = mnt.join("Chromium.app");
            if !app_src.is_dir() {
                if let Ok(rd) = fs::read_dir(&mnt) {
                    for ent in rd.flatten() {
                        if ent.path().extension().and_then(|s| s.to_str()) == Some("app") {
                            app_src = ent.path();
                            break;
                        }
                    }
                }
            }
            if !app_src.is_dir() {
                return Err(anyhow!("Chromium.app not found inside mounted DMG"));
            }
            let app_dst = target_root.join("Chromium.app");
            let _ = fs::remove_dir_all(&app_dst);
            let ditto = Command::new("ditto")
                .arg(&app_src)
                .arg(&app_dst)
                .output()
                .context("copy Chromium.app with ditto")?;
            if !ditto.status.success() {
                return Err(anyhow!(
                    "ditto failed: {}",
                    String::from_utf8_lossy(&ditto.stderr)
                ));
            }
            let _ = Command::new("xattr").args(["-cr"]).arg(&app_dst).status();
            Ok(())
        })();

        let _ = Command::new("hdiutil")
            .args(["detach", "-force", &mnt.to_string_lossy()])
            .status();
        let _ = fs::remove_dir_all(&mnt);
        copy_res
    }
    #[cfg(target_os = "windows")]
    {
        extract_zip_generic(archive_path, target_root)
    }
    #[cfg(target_os = "linux")]
    {
        let st = Command::new("tar")
            .args([
                "-xJf",
                &archive_path.to_string_lossy(),
                "-C",
                &target_root.to_string_lossy(),
            ])
            .status()
            .context("extract fingerprint-chromium tar.xz")?;
        if !st.success() {
            return Err(anyhow!("tar -xJf failed with status {}", st));
        }
        Ok(())
    }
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
        .user_agent("KuroMask/1.2")
        .build()?;

    let mut downloaded = false;
    let mut errs = Vec::new();
    for url in &urls {
        match client.get(url).send().await {
            Ok(mut resp) if resp.status().is_success() => {
                let mut file = File::create(&zip_path)
                    .with_context(|| format!("create {:?}", zip_path))?;
                let mut ok = true;
                while let Some(chunk) = resp.chunk().await.transpose() {
                    match chunk {
                        Ok(bytes) => {
                            if let Err(e) = file.write_all(&bytes) {
                                errs.push(format!("write error: {}", e));
                                ok = false;
                                break;
                            }
                        }
                        Err(e) => {
                            errs.push(format!("{}: {}", url, e));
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
            "Failed to download Chrome for Testing: {}",
            errs.join("; ")
        ));
    }

    extract_archive(&zip_path, &target_root)?;
    let _ = fs::remove_file(&zip_path);

    let bin = expected_installed_binary(data_dir).ok_or_else(|| {
        anyhow!(
            "Chrome for Testing extracted to {:?} but executable not found",
            target_root
        )
    })?;

    #[cfg(target_os = "macos")]
    {
        if let Some(app_bundle) = bin
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            let _ = Command::new("xattr").args(["-cr"]).arg(app_bundle).status();
        }
    }

    Ok(bin)
}

fn extract_archive(zip_path: &Path, dest: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let st = Command::new("ditto")
            .args(["-xk"])
            .arg(zip_path)
            .arg(dest)
            .status()
            .context("run macOS ditto -xk")?;
        if !st.success() {
            return Err(anyhow!("ditto extraction failed with status {}", st));
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        extract_zip_generic(zip_path, dest)
    }
}

#[cfg(not(target_os = "macos"))]
fn extract_zip_generic(zip_path: &Path, dest: &Path) -> Result<()> {
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out = File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Some(mode) = entry.unix_mode() {
                    let _ = fs::set_permissions(&out_path, fs::Permissions::from_mode(mode));
                }
            }
        }
    }
    Ok(())
}
