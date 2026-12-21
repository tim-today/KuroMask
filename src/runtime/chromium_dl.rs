use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{OnceLock, RwLock};
use std::time::{Duration, Instant};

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

/// 识别目标浏览器可执行文件所属内核类型（结合 `<data_dir>/fingerprint-chromium/custom_kernels.json` 识别自定义登记的 C++ 内核）。
pub fn classify_browser_engine_with_data_dir(data_dir: &Path, path: &Path) -> BrowserEngineKind {
    if is_fingerprint_chromium(path) {
        return BrowserEngineKind::FingerprintChromium;
    }
    let target = path.to_string_lossy();
    if load_custom_kernels(data_dir)
        .iter()
        .any(|c| c.path == target)
    {
        return BrowserEngineKind::FingerprintChromium;
    }
    if is_branded_google_chrome(path) {
        BrowserEngineKind::BrandedGoogleChrome
    } else {
        BrowserEngineKind::StandardChromium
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

#[derive(Debug, Clone)]
pub struct FpKernelCatalogEntry {
    pub version: &'static str,
    pub label: &'static str,
    pub recommended: bool,
    pub asset_name: &'static str,
    pub direct_url: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FpKernelInfo {
    pub version: String,
    pub major: u32,
    pub label: String,
    pub recommended: bool,
    pub installed: bool,
    pub custom: bool,
    pub downloadable: bool,
    pub executable_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CustomKernelEntry {
    version: String,
    #[serde(default)]
    label: String,
    path: String,
}

pub fn parse_major_version(ver: &str) -> Option<u32> {
    let trimmed = ver.trim().trim_start_matches(['v', 'V']);
    let head = trimmed.split('.').next()?;
    head.parse::<u32>().ok().filter(|&v| v > 0)
}

/// 返回当前宿主机平台与架构下经验证可用的多版本 C++ 指纹内核（fingerprint-chromium）官方发布清单。
pub fn fp_chromium_catalog() -> Vec<FpKernelCatalogEntry> {
    if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        vec![FpKernelCatalogEntry {
            version: "152.0.7977.82",
            label: "Chromium 152 (macOS Intel x64 · TellsFix)",
            recommended: true,
            asset_name: "ungoogled-chromium_152.0.7977.82-1.1_x86_64-macos-adhoc-tellsfix.dmg",
            direct_url: "https://github.com/pocchian/fingerprint-chromium-macos-x86_64/releases/download/v152.0.7977.82/ungoogled-chromium_152.0.7977.82-1.1_x86_64-macos-adhoc-tellsfix.dmg",
        }]
    } else if cfg!(target_os = "macos") {
        vec![
            FpKernelCatalogEntry {
                version: "148.0.7778.215",
                label: "Chromium 148 (macOS Apple Silicon)",
                recommended: true,
                asset_name: "ungoogled-chromium_148.0.7778.215-1.1_macos.dmg",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/148.0.7778.215/ungoogled-chromium_148.0.7778.215-1.1_macos.dmg",
            },
            FpKernelCatalogEntry {
                version: "142.0.7444.175",
                label: "Chromium 142 (macOS Apple Silicon)",
                recommended: false,
                asset_name: "ungoogled-chromium_142.0.7444.175-1.1_macos.dmg",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/142.0.7444.175/ungoogled-chromium_142.0.7444.175-1.1_macos.dmg",
            },
            FpKernelCatalogEntry {
                version: "139.0.7258.154",
                label: "Chromium 139 (macOS Apple Silicon)",
                recommended: false,
                asset_name: "ungoogled-chromium_139.0.7258.154-1.1_macos.dmg",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/139.0.7258.154/ungoogled-chromium_139.0.7258.154-1.1_macos.dmg",
            },
            FpKernelCatalogEntry {
                version: "136.0.7103.113",
                label: "Chromium 136 (macOS Apple Silicon)",
                recommended: false,
                asset_name: "ungoogled-chromium_136.0.7103.113-1.1_macos.dmg",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/136.0.7103.113/ungoogled-chromium_136.0.7103.113-1.1_macos.dmg",
            },
        ]
    } else if cfg!(target_os = "windows") {
        vec![
            FpKernelCatalogEntry {
                version: "150.0.7871.186",
                label: "Chromium 150 (Windows x64)",
                recommended: false,
                asset_name: "ungoogled-chromium_150.0.7871.186-1.1_windows_x64.zip",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/150.0.7871.186/ungoogled-chromium_150.0.7871.186-1.1_windows_x64.zip",
            },
            FpKernelCatalogEntry {
                version: "148.0.7778.215",
                label: "Chromium 148 (Windows x64)",
                recommended: true,
                asset_name: "ungoogled-chromium_148.0.7778.215-1.1_windows_x64.zip",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/148.0.7778.215/ungoogled-chromium_148.0.7778.215-1.1_windows_x64.zip",
            },
            FpKernelCatalogEntry {
                version: "144.0.7559.132",
                label: "Chromium 144 (Windows x64)",
                recommended: false,
                asset_name: "ungoogled-chromium_144.0.7559.132-1.1_windows_x64.zip",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/144.0.7559.132/ungoogled-chromium_144.0.7559.132-1.1_windows_x64.zip",
            },
            FpKernelCatalogEntry {
                version: "142.0.7444.175",
                label: "Chromium 142 (Windows x64)",
                recommended: false,
                asset_name: "ungoogled-chromium_142.0.7444.175-1.1_windows_x64.zip",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/142.0.7444.175/ungoogled-chromium_142.0.7444.175-1.1_windows_x64.zip",
            },
            FpKernelCatalogEntry {
                version: "139.0.7258.154",
                label: "Chromium 139 (Windows x64)",
                recommended: false,
                asset_name: "ungoogled-chromium_139.0.7258.154-1.1_windows_x64.zip",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/139.0.7258.154/ungoogled-chromium_139.0.7258.154-1.1_windows_x64.zip",
            },
        ]
    } else if cfg!(target_os = "linux") {
        vec![
            FpKernelCatalogEntry {
                version: "150.0.7871.186",
                label: "Chromium 150 (Linux x64)",
                recommended: false,
                asset_name: "ungoogled-chromium-150.0.7871.186-1-x86_64_linux.tar.xz",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/150.0.7871.186/ungoogled-chromium-150.0.7871.186-1-x86_64_linux.tar.xz",
            },
            FpKernelCatalogEntry {
                version: "148.0.7778.215",
                label: "Chromium 148 (Linux x64)",
                recommended: true,
                asset_name: "ungoogled-chromium-148.0.7778.215-1-x86_64_linux.tar.xz",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/148.0.7778.215/ungoogled-chromium-148.0.7778.215-1-x86_64_linux.tar.xz",
            },
            FpKernelCatalogEntry {
                version: "144.0.7559.132",
                label: "Chromium 144 (Linux x64)",
                recommended: false,
                asset_name: "ungoogled-chromium-144.0.7559.132-1-x86_64_linux.tar.xz",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/144.0.7559.132/ungoogled-chromium-144.0.7559.132-1-x86_64_linux.tar.xz",
            },
            FpKernelCatalogEntry {
                version: "142.0.7444.175",
                label: "Chromium 142 (Linux x64)",
                recommended: false,
                asset_name: "ungoogled-chromium-142.0.7444.175-1-x86_64_linux.tar.xz",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/142.0.7444.175/ungoogled-chromium-142.0.7444.175-1-x86_64_linux.tar.xz",
            },
            FpKernelCatalogEntry {
                version: "139.0.7258.154",
                label: "Chromium 139 (Linux x64)",
                recommended: false,
                asset_name: "ungoogled-chromium-139.0.7258.154-1-x86_64_linux.tar.xz",
                direct_url: "https://github.com/adryfish/fingerprint-chromium/releases/download/139.0.7258.154/ungoogled-chromium-139.0.7258.154-1-x86_64_linux.tar.xz",
            },
        ]
    } else {
        Vec::new()
    }
}

fn find_fp_binary_in_dir(dir: &Path) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        let p = dir
            .join("Chromium.app")
            .join("Contents")
            .join("MacOS")
            .join("Chromium");
        if p.is_file() {
            return Some(p);
        }
        if let Ok(rd) = fs::read_dir(dir) {
            for ent in rd.flatten() {
                let path = ent.path();
                if path.extension().and_then(|s| s.to_str()) == Some("app") {
                    let cand = path.join("Contents").join("MacOS").join("Chromium");
                    if cand.is_file() {
                        return Some(cand);
                    }
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let direct = dir.join("chrome.exe");
        if direct.is_file() {
            return Some(direct);
        }
        if let Ok(rd) = fs::read_dir(dir) {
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
        let direct = dir.join("chrome");
        if direct.is_file() {
            return Some(direct);
        }
        if let Ok(rd) = fs::read_dir(dir) {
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

fn custom_kernels_file(data_dir: &Path) -> PathBuf {
    data_dir.join("fingerprint-chromium").join("custom_kernels.json")
}

fn load_custom_kernels(data_dir: &Path) -> Vec<CustomKernelEntry> {
    let p = custom_kernels_file(data_dir);
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<CustomKernelEntry>>(&s).ok())
        .unwrap_or_default()
}

fn save_custom_kernels(data_dir: &Path, items: &[CustomKernelEntry]) -> Result<()> {
    let p = custom_kernels_file(data_dir);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(p, serde_json::to_string_pretty(items)?)?;
    Ok(())
}

/// 列出当前平台所有内置可下载版本 + 本地已安装版本（兼容旧版单目录与新版多版本目录）+ 自定义本地版本。
pub fn list_fp_kernels(data_dir: &Path) -> Vec<FpKernelInfo> {
    let mut map: BTreeMap<String, FpKernelInfo> = BTreeMap::new();

    // 1. 载入当前平台内置可下载版本清单
    for entry in fp_chromium_catalog() {
        map.insert(
            entry.version.to_string(),
            FpKernelInfo {
                version: entry.version.to_string(),
                major: parse_major_version(entry.version).unwrap_or(0),
                label: entry.label.to_string(),
                recommended: entry.recommended,
                installed: false,
                custom: false,
                downloadable: true,
                executable_path: String::new(),
            },
        );
    }

    let root = data_dir.join("fingerprint-chromium");

    // 2. 扫描多版本目录 `<data_dir>/fingerprint-chromium/versions/<version>/`
    let versions_dir = root.join("versions");
    if let Ok(rd) = fs::read_dir(&versions_dir) {
        for ent in rd.flatten() {
            let dir = ent.path();
            if !dir.is_dir() {
                continue;
            }
            if let Some(bin) = find_fp_binary_in_dir(&dir) {
                let marker_ver = fs::read_to_string(dir.join(".kuromask-fp-chromium"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                let ver = marker_ver.unwrap_or_else(|| {
                    dir.file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("unknown")
                        .to_string()
                });
                let major = parse_major_version(&ver).unwrap_or(0);
                let item = map.entry(ver.clone()).or_insert_with(|| FpKernelInfo {
                    version: ver.clone(),
                    major,
                    label: format!("Chromium {}", if major > 0 { major.to_string() } else { ver.clone() }),
                    recommended: ver == recommended_fp_chromium_version(),
                    installed: false,
                    custom: false,
                    downloadable: false,
                    executable_path: String::new(),
                });
                item.installed = true;
                item.executable_path = bin.display().to_string();
            }
        }
    }

    // 3. 向后兼容老版单目录安装 `<data_dir>/fingerprint-chromium/Chromium.app`
    if let Some(legacy_bin) = find_fp_binary_in_dir(&root) {
        let ver = fs::read_to_string(root.join(".kuromask-fp-chromium"))
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| recommended_fp_chromium_version().to_string());
        let major = parse_major_version(&ver).unwrap_or(0);
        let item = map.entry(ver.clone()).or_insert_with(|| FpKernelInfo {
            version: ver.clone(),
            major,
            label: format!("Chromium {}", if major > 0 { major.to_string() } else { ver.clone() }),
            recommended: ver == recommended_fp_chromium_version(),
            installed: false,
            custom: false,
            downloadable: false,
            executable_path: String::new(),
        });
        if !item.installed {
            item.installed = true;
            item.executable_path = legacy_bin.display().to_string();
        }
    }

    // 4. 载入用户注册的自定义本地版本
    for custom in load_custom_kernels(data_dir) {
        let bin = PathBuf::from(&custom.path);
        if !bin.is_file() {
            continue;
        }
        let ver = custom.version.trim().to_string();
        if ver.is_empty() {
            continue;
        }
        let major = parse_major_version(&ver).unwrap_or(0);
        let label = if custom.label.trim().is_empty() {
            format!("Custom Chromium {}", if major > 0 { major.to_string() } else { ver.clone() })
        } else {
            custom.label.clone()
        };
        map.insert(
            ver.clone(),
            FpKernelInfo {
                version: ver,
                major,
                label,
                recommended: false,
                installed: true,
                custom: true,
                downloadable: false,
                executable_path: bin.display().to_string(),
            },
        );
    }

    // 按主版本倒序、版本号倒序排列（最新在最上面）
    let mut list: Vec<FpKernelInfo> = map.into_values().collect();
    list.sort_by(|a, b| b.major.cmp(&a.major).then_with(|| b.version.cmp(&a.version)));
    list
}

/// 按精确版本号（如 `"148.0.7778.215"`）或主版本号（如 `"148"`）解析已安装的 C++ 指纹内核可执行文件。
pub fn resolve_fp_kernel_by_version(data_dir: &Path, version: &str) -> Option<PathBuf> {
    let want = version.trim().trim_start_matches(['v', 'V']);
    if want.is_empty() {
        return None;
    }
    let kernels = list_fp_kernels(data_dir);
    // 1. 精确匹配
    if let Some(k) = kernels
        .iter()
        .find(|k| k.installed && k.version.eq_ignore_ascii_case(want))
    {
        return Some(PathBuf::from(&k.executable_path));
    }
    // 2. 主版本号匹配（如 "148" 匹配 "148.0.7778.215"）
    if let Some(want_major) = parse_major_version(want) {
        if let Some(k) = kernels
            .iter()
            .find(|k| k.installed && k.major == want_major)
        {
            return Some(PathBuf::from(&k.executable_path));
        }
    }
    None
}

/// 根据二进制路径反查其已登记的内核版本号。
pub fn detect_kernel_version_for_path(data_dir: &Path, path: &Path) -> Option<String> {
    let target = path.to_string_lossy();
    for k in list_fp_kernels(data_dir) {
        if k.installed && k.executable_path == target {
            return Some(k.version);
        }
    }
    // 回退读取同级或上级 .kuromask-fp-chromium 标记
    let mut cur = path.parent();
    for _ in 0..5 {
        if let Some(dir) = cur {
            let m = dir.join(".kuromask-fp-chromium");
            if let Ok(s) = fs::read_to_string(&m) {
                let v = s.trim().to_string();
                if !v.is_empty() {
                    return Some(v);
                }
            }
            cur = dir.parent();
        } else {
            break;
        }
    }
    None
}

/// 探测已通过 KuroMask 安装的首选 C++ 指纹内核可执行文件（优先推荐版，其次已安装的最新版）。
pub fn expected_installed_fp_chromium(data_dir: &Path) -> Option<PathBuf> {
    let kernels = list_fp_kernels(data_dir);
    if let Some(rec) = kernels.iter().find(|k| k.installed && k.recommended) {
        return Some(PathBuf::from(&rec.executable_path));
    }
    if let Some(first) = kernels.iter().find(|k| k.installed) {
        return Some(PathBuf::from(&first.executable_path));
    }
    None
}

/// 一键下载并安装默认推荐版 C++ 指纹内核。
pub async fn download_and_install_fp_chromium(data_dir: &Path) -> Result<PathBuf> {
    let info = download_and_install_fp_chromium_version(data_dir, None).await?;
    Ok(PathBuf::from(info.executable_path))
}

/// 一键下载并安装指定版本的 C++ 指纹内核（`version = None` 则安装当前平台推荐版），
/// 安装到 `<data_dir>/fingerprint-chromium/versions/<version>/`，并实时更新下载与解压进度。
pub async fn download_and_install_fp_chromium_version(
    data_dir: &Path,
    version: Option<&str>,
) -> Result<FpKernelInfo> {
    let catalog = fp_chromium_catalog();
    let target_entry = match version.map(|s| s.trim()).filter(|s| !s.is_empty()) {
        Some(want) => catalog
            .into_iter()
            .find(|e| {
                e.version.eq_ignore_ascii_case(want)
                    || parse_major_version(e.version) == parse_major_version(want)
            })
            .ok_or_else(|| {
                anyhow!(
                    "C++ Fingerprint Kernel version {:?} is not available for this OS/arch",
                    want
                )
            })?,
        None => catalog
            .into_iter()
            .find(|e| e.recommended)
            .ok_or_else(|| {
                anyhow!("Unsupported OS/arch for automatic fingerprint-chromium download")
            })?,
    };

    // 若该版本已安装（包括兼容老版单目录），直接返回
    if let Some(existing) = list_fp_kernels(data_dir)
        .into_iter()
        .find(|k| k.installed && k.version == target_entry.version)
    {
        return Ok(existing);
    }

    let ver = target_entry.version;
    let mut session = DownloadSessionGuard::acquire("fingerprint_chromium", ver)?;

    let res: Result<PathBuf> = async {
        let direct_url = target_entry.direct_url.to_string();
        let sources = [
            ("ghfast.top Mirror", format!("https://ghfast.top/{}", direct_url)),
            ("GitHub Official", direct_url.clone()),
            ("gh-proxy.com Mirror", format!("https://gh-proxy.com/{}", direct_url)),
        ];

        let target_root = data_dir
            .join("fingerprint-chromium")
            .join("versions")
            .join(ver);
        fs::create_dir_all(&target_root)?;
        let dl_path = target_root.join(target_entry.asset_name);

        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(600))
            .user_agent("KuroMask/1.3")
            .build()?;

        download_from_mirrors(&client, &sources, &dl_path, 50 * 1024 * 1024)
            .await
            .map_err(|e| anyhow!("Failed to download fingerprint-chromium v{}: {}", ver, e))?;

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

        find_fp_binary_in_dir(&target_root).ok_or_else(|| {
            anyhow!(
                "fingerprint-chromium v{} extracted to {:?} but executable not found",
                ver,
                target_root
            )
        })
    }
    .await;

    match res {
        Ok(bin) => {
            session.mark_done(&bin);
            Ok(FpKernelInfo {
                version: ver.to_string(),
                major: parse_major_version(ver).unwrap_or(0),
                label: target_entry.label.to_string(),
                recommended: target_entry.recommended,
                installed: true,
                custom: false,
                downloadable: true,
                executable_path: bin.display().to_string(),
            })
        }
        Err(e) => {
            session.mark_error(&e.to_string());
            Err(e)
        }
    }
}

/// 卸载指定版本的 C++ 指纹内核（同时支持清理新版多版本目录、老版单目录以及自定义内核登记）。
pub fn uninstall_fp_chromium_version(data_dir: &Path, version: &str) -> Result<()> {
    let want = version.trim();
    if want.is_empty() {
        return Err(anyhow!("version is required"));
    }
    let mut removed = false;

    // 1. 移除自定义登记
    let mut customs = load_custom_kernels(data_dir);
    let before = customs.len();
    customs.retain(|c| !c.version.eq_ignore_ascii_case(want));
    if customs.len() != before {
        save_custom_kernels(data_dir, &customs)?;
        removed = true;
    }

    let root = data_dir.join("fingerprint-chromium");
    // 2. 移除新版多版本目录
    let ver_dir = root.join("versions").join(want);
    if ver_dir.is_dir() {
        fs::remove_dir_all(&ver_dir)?;
        removed = true;
    }

    // 3. 若命中老版单目录安装，清理老版目录内的浏览器与标记（保留 versions/ 与 custom_kernels.json）
    let legacy_marker = root.join(".kuromask-fp-chromium");
    if legacy_marker.is_file() {
        let marker_ver = fs::read_to_string(&legacy_marker)
            .unwrap_or_default()
            .trim()
            .to_string();
        if marker_ver.eq_ignore_ascii_case(want) {
            let _ = fs::remove_file(&legacy_marker);
            #[cfg(target_os = "macos")]
            {
                let app = root.join("Chromium.app");
                if app.is_dir() {
                    let _ = fs::remove_dir_all(&app);
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                if let Ok(rd) = fs::read_dir(&root) {
                    for ent in rd.flatten() {
                        let name = ent.file_name();
                        let name_s = name.to_string_lossy();
                        if name_s == "versions" || name_s == "custom_kernels.json" {
                            continue;
                        }
                        let p = ent.path();
                        if p.is_dir() {
                            let _ = fs::remove_dir_all(&p);
                        } else {
                            let _ = fs::remove_file(&p);
                        }
                    }
                }
            }
            removed = true;
        }
    }

    if !removed {
        return Err(anyhow!("Kernel version {:?} is not installed", want));
    }
    Ok(())
}

/// 登记用户本地自定义编译或手动下载的 C++ 指纹内核（如在 macOS Intel 上扩展更多大版本）。
pub fn register_custom_fp_kernel(
    data_dir: &Path,
    version: &str,
    path: &Path,
) -> Result<FpKernelInfo> {
    let ver = version.trim().trim_start_matches(['v', 'V']).to_string();
    if ver.is_empty() || parse_major_version(&ver).is_none() {
        return Err(anyhow!(
            "Invalid kernel version {:?} (expected e.g. 148.0.7778.215 or 148)",
            version
        ));
    }
    if !path.is_file() {
        return Err(anyhow!("Executable not found: {}", path.display()));
    }
    // 尝试在同级写入/保持标记便于分类器识别为 FingerprintChromium（失败则忽略，如只读目录）
    let mut customs = load_custom_kernels(data_dir);
    customs.retain(|c| !c.version.eq_ignore_ascii_case(&ver));
    let major = parse_major_version(&ver).unwrap_or(0);
    let label = format!("Custom Chromium {} ({})", major, ver);
    customs.push(CustomKernelEntry {
        version: ver.clone(),
        label: label.clone(),
        path: path.display().to_string(),
    });
    save_custom_kernels(data_dir, &customs)?;

    Ok(FpKernelInfo {
        version: ver,
        major,
        label,
        recommended: false,
        installed: true,
        custom: true,
        downloadable: false,
        executable_path: path.display().to_string(),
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

#[cfg(target_os = "windows")]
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
        }
    }
    Ok(())
}
