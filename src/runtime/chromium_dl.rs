use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

pub const RECOMMENDED_CFT_VERSION: &str = "134.0.6998.165";
pub const FP_CHROMIUM_VER_MAC_X64: &str = "152.0.7977.82";
pub const FP_CHROMIUM_VER_STANDARD: &str = "148.0.7778.215";

#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub active: bool,
    pub kind: String,
    pub version: String,
    /// "idle" | "connecting" | "downloading" | "extracting" | "done" | "error"
    pub stage: String,
    pub source: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f64,
    pub speed_bps: u64,
    pub eta_secs: Option<u64>,
    pub message: String,
    pub result_path: String,
}

impl Default for DownloadProgress {
    fn default() -> Self {
        Self {
            active: false,
            kind: String::new(),
            version: String::new(),
            stage: "idle".to_string(),
            source: String::new(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 0.0,
            speed_bps: 0,
            eta_secs: None,
            message: String::new(),
            result_path: String::new(),
        }
    }
}

fn progress_store() -> &'static RwLock<DownloadProgress> {
    static STORE: OnceLock<RwLock<DownloadProgress>> = OnceLock::new();
    STORE.get_or_init(|| RwLock::new(DownloadProgress::default()))
}

pub fn current_download_progress() -> DownloadProgress {
    progress_store().read().unwrap().clone()
}

fn update_progress<F: FnOnce(&mut DownloadProgress)>(f: F) {
    let mut guard = progress_store().write().unwrap();
    f(&mut guard);
}

struct DownloadSessionGuard {
    finished: bool,
}

impl DownloadSessionGuard {
    fn acquire(kind: &str, version: &str) -> Result<Self> {
        let mut guard = progress_store().write().unwrap();
        if guard.active {
            return Err(anyhow!(
                "Another browser kernel download is already in progress ({})",
                guard.kind
            ));
        }
        *guard = DownloadProgress {
            active: true,
            kind: kind.to_string(),
            version: version.to_string(),
            stage: "connecting".to_string(),
            source: String::new(),
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 0.0,
            speed_bps: 0,
            eta_secs: None,
            message: String::new(),
            result_path: String::new(),
        };
        Ok(Self { finished: false })
    }

    fn mark_done(&mut self, path: &Path) {
        self.finished = true;
        update_progress(|p| {
            p.active = false;
            p.stage = "done".to_string();
            p.percent = 100.0;
            p.speed_bps = 0;
            p.eta_secs = Some(0);
            p.result_path = path.display().to_string();
            p.message.clear();
        });
    }

    fn mark_error(&mut self, err: &str) {
        self.finished = true;
        update_progress(|p| {
            p.active = false;
            p.stage = "error".to_string();
            p.speed_bps = 0;
            p.eta_secs = None;
            p.message = err.to_string();
        });
    }
}

impl Drop for DownloadSessionGuard {
    fn drop(&mut self) {
        if !self.finished {
            update_progress(|p| {
                p.active = false;
                if p.stage != "done" && p.stage != "error" {
                    p.stage = "error".to_string();
                    p.message = "Download interrupted".to_string();
                }
            });
        }
    }
}

async fn download_from_mirrors(
    client: &reqwest::Client,
    sources: &[(&str, String)],
    dest_path: &Path,
    min_valid_bytes: u64,
) -> Result<()> {
    let mut errs = Vec::new();
    for (label, url) in sources {
        update_progress(|p| {
            p.stage = "connecting".to_string();
            p.source = (*label).to_string();
            p.downloaded_bytes = 0;
            p.total_bytes = 0;
            p.percent = 0.0;
            p.speed_bps = 0;
            p.eta_secs = None;
            p.message.clear();
        });

        match client.get(url).send().await {
            Ok(mut resp) if resp.status().is_success() => {
                let content_len = resp.content_length().unwrap_or(0);
                // 若服务器明确返回了 Content-Length 且小于最小合法包体（如镜像返回 HTML 错误页），立即跳过
                if content_len > 0 && content_len < min_valid_bytes {
                    errs.push(format!(
                        "{}: unexpected small response ({} bytes)",
                        label, content_len
                    ));
                    continue;
                }

                let mut file = File::create(dest_path)
                    .with_context(|| format!("create {:?}", dest_path))?;
                let started_at = Instant::now();
                let mut last_tick = started_at;
                let mut last_tick_bytes: u64 = 0;
                let mut downloaded: u64 = 0;
                let mut ok = true;

                update_progress(|p| {
                    p.stage = "downloading".to_string();
                    p.total_bytes = content_len;
                    p.downloaded_bytes = 0;
                    p.percent = 0.0;
                });

                while let Some(chunk) = resp.chunk().await.transpose() {
                    match chunk {
                        Ok(bytes) => {
                            downloaded += bytes.len() as u64;
                            if let Err(e) = file.write_all(&bytes) {
                                errs.push(format!("write error: {}", e));
                                ok = false;
                                break;
                            }
                            let now = Instant::now();
                            let dt = now.duration_since(last_tick);
                            if dt >= Duration::from_millis(180) {
                                let delta_bytes = downloaded.saturating_sub(last_tick_bytes);
                                let inst_bps =
                                    ((delta_bytes as f64) / dt.as_secs_f64().max(0.001)) as u64;
                                let avg_bps = ((downloaded as f64)
                                    / now.duration_since(started_at).as_secs_f64().max(0.001))
                                    as u64;
                                let smooth_bps = (inst_bps * 6 + avg_bps * 4) / 10;
                                // 下载阶段占总进度的 0% ~ 92%，留 8% 给解压/安装阶段
                                let pct = if content_len > 0 {
                                    ((downloaded as f64 / content_len as f64) * 92.0).min(92.0)
                                } else {
                                    0.0
                                };
                                let eta = if content_len > downloaded && smooth_bps > 0 {
                                    Some((content_len - downloaded) / smooth_bps)
                                } else {
                                    None
                                };
                                update_progress(|p| {
                                    p.downloaded_bytes = downloaded;
                                    p.total_bytes = content_len;
                                    p.percent = pct;
                                    p.speed_bps = smooth_bps;
                                    p.eta_secs = eta;
                                });
                                last_tick = now;
                                last_tick_bytes = downloaded;
                            }
                        }
                        Err(e) => {
                            errs.push(format!("{}: {}", label, e));
                            ok = false;
                            break;
                        }
                    }
                }

                if ok && downloaded >= min_valid_bytes {
                    let _ = file.flush();
                    update_progress(|p| {
                        p.downloaded_bytes = downloaded;
                        if p.total_bytes == 0 {
                            p.total_bytes = downloaded;
                        }
                        p.percent = 92.0;
                        p.eta_secs = Some(0);
                    });
                    return Ok(());
                } else if ok {
                    errs.push(format!(
                        "{}: unexpected small download ({} bytes)",
                        label, downloaded
                    ));
                }
            }
            Ok(resp) => errs.push(format!("{}: HTTP {}", label, resp.status())),
            Err(e) => errs.push(format!("{}: {}", label, e)),
        }
    }

    let _ = fs::remove_file(dest_path);
    Err(anyhow!("{}", errs.join("; ")))
}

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
/// 自动尝试 GitHub 直连与国内高速镜像回退，并实时更新下载与解压进度。
pub async fn download_and_install_fp_chromium(data_dir: &Path) -> Result<PathBuf> {
    if let Some(existing) = expected_installed_fp_chromium(data_dir) {
        return Ok(existing);
    }

    let ver = recommended_fp_chromium_version();
    let mut session = DownloadSessionGuard::acquire("fingerprint_chromium", ver)?;

    let res: Result<PathBuf> = async {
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
            return Err(anyhow!(
                "Unsupported OS for automatic fingerprint-chromium download"
            ));
        };

        let sources = [
            ("ghfast.top Mirror", format!("https://ghfast.top/{}", direct_url)),
            ("GitHub Official", direct_url.clone()),
            ("gh-proxy.com Mirror", format!("https://gh-proxy.com/{}", direct_url)),
        ];

        let target_root = data_dir.join("fingerprint-chromium");
        fs::create_dir_all(&target_root)?;
        let dl_path = target_root.join(asset_name);

        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(600))
            .user_agent("KuroMask/1.2")
            .build()?;

        download_from_mirrors(&client, &sources, &dl_path, 50 * 1024 * 1024)
            .await
            .map_err(|e| anyhow!("Failed to download fingerprint-chromium: {}", e))?;

        update_progress(|p| {
            p.stage = "extracting".to_string();
            p.percent = 95.0;
            p.speed_bps = 0;
            p.eta_secs = None;
        });

        let dl_path_bg = dl_path.clone();
        let target_root_bg = target_root.clone();
        let extract_res = tokio::task::spawn_blocking(move || {
            let res = install_downloaded_fp_archive(&dl_path_bg, &target_root_bg);
            let _ = fs::remove_file(&dl_path_bg);
            res
        })
        .await
        .map_err(|e| anyhow!("extract task panicked: {}", e))?;
        extract_res?;

        let _ = fs::write(target_root.join(".kuromask-fp-chromium"), ver);

        expected_installed_fp_chromium(data_dir).ok_or_else(|| {
            anyhow!(
                "fingerprint-chromium extracted to {:?} but executable not found",
                target_root
            )
        })
    }
    .await;

    match res {
        Ok(bin) => {
            session.mark_done(&bin);
            Ok(bin)
        }
        Err(e) => {
            session.mark_error(&e.to_string());
            Err(e)
        }
    }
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
/// 安装到 `<data_dir>/chromium/` 目录中并返回可执行文件路径，并实时更新进度。
pub async fn download_and_install_chromium(data_dir: &Path) -> Result<PathBuf> {
    if let Some(existing) = expected_installed_binary(data_dir) {
        return Ok(existing);
    }

    let mut session = DownloadSessionGuard::acquire("cft", RECOMMENDED_CFT_VERSION)?;

    let res: Result<PathBuf> = async {
        let plat = cft_platform_key()?;
        let sources = [
            (
                "npmmirror Mirror",
                format!(
                    "https://registry.npmmirror.com/-/binary/chrome-for-testing/{ver}/{plat}/chrome-{plat}.zip",
                    ver = RECOMMENDED_CFT_VERSION,
                    plat = plat
                ),
            ),
            (
                "Google Official",
                format!(
                    "https://storage.googleapis.com/chrome-for-testing-public/{ver}/{plat}/chrome-{plat}.zip",
                    ver = RECOMMENDED_CFT_VERSION,
                    plat = plat
                ),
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

        download_from_mirrors(&client, &sources, &zip_path, 50 * 1024 * 1024)
            .await
            .map_err(|e| anyhow!("Failed to download Chrome for Testing: {}", e))?;

        update_progress(|p| {
            p.stage = "extracting".to_string();
            p.percent = 95.0;
            p.speed_bps = 0;
            p.eta_secs = None;
        });

        let zip_bg = zip_path.clone();
        let root_bg = target_root.clone();
        let extract_res = tokio::task::spawn_blocking(move || {
            let res = extract_archive(&zip_bg, &root_bg);
            let _ = fs::remove_file(&zip_bg);
            res
        })
        .await
        .map_err(|e| anyhow!("extract task panicked: {}", e))?;
        extract_res?;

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
    .await;

    match res {
        Ok(bin) => {
            session.mark_done(&bin);
            Ok(bin)
        }
        Err(e) => {
            session.mark_error(&e.to_string());
            Err(e)
        }
    }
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
