use crate::platform::{PlatformAdapter, ProcessHandle};
use anyhow::{anyhow, Result};
use std::env;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

pub struct DarwinAdapter;

impl PlatformAdapter for DarwinAdapter {
    fn os_name(&self) -> &'static str {
        "macos"
    }

    fn arch_name(&self) -> &'static str {
        match env::consts::ARCH {
            "aarch64" => "arm64",
            "x86_64" => "amd64",
            other => other,
        }
    }

    fn data_dir(&self) -> Result<PathBuf> {
        if let Ok(custom) = env::var("KUROMASK_DATA_DIR") {
            if !custom.trim().is_empty() {
                return Ok(PathBuf::from(custom.trim()));
            }
        }
        let home = env::var("HOME").map_err(|_| anyhow!("cannot resolve HOME directory"))?;
        Ok(PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("KuroMask"))
    }

    fn detect_chromium(&self, data_dir: &Path) -> Result<PathBuf> {
        if let Ok(custom) = env::var("KUROMASK_CHROMIUM_PATH") {
            let p = PathBuf::from(custom.trim());
            if is_executable(&p) {
                return Ok(p);
            }
        }
        if let Some(fp) = crate::runtime::chromium_dl::expected_installed_fp_chromium(data_dir) {
            if is_executable(&fp) {
                return Ok(fp);
            }
        }
        let home = env::var("HOME").unwrap_or_default();
        let candidates = vec![
            data_dir.join("chromium/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
            data_dir.join("chromium/chrome-mac-x64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
            data_dir.join("chromium/Chromium.app/Contents/MacOS/Chromium"),
            data_dir.join("chromium/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
            PathBuf::from("/Applications/Chromium.app/Contents/MacOS/Chromium"),
            PathBuf::from("/Applications/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"),
            PathBuf::from(&home).join("Applications/Chromium.app/Contents/MacOS/Chromium"),
            PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            PathBuf::from("/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary"),
            PathBuf::from(&home).join("Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
        ];
        for c in candidates {
            if is_executable(&c) {
                return Ok(c);
            }
        }
        Err(anyhow!(
            "No macOS Chromium/Chrome binary found. Set chromium_path in Settings or KUROMASK_CHROMIUM_PATH."
        ))
    }

    fn host_cjk_fallback_fonts(&self) -> Vec<String> {
        vec!["PingFang SC".to_string(), "Hiragino Sans GB".to_string()]
    }

    fn gui_cjk_font_paths(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from("/System/Library/Fonts/Hiragino Sans GB.ttc"),
            PathBuf::from("/System/Library/Fonts/STHeiti Medium.ttc"),
            PathBuf::from("/System/Library/Fonts/STHeiti Light.ttc"),
            PathBuf::from("/System/Library/Fonts/Supplemental/Arial Unicode.ttf"),
            PathBuf::from("/System/Library/Fonts/PingFang.ttc"),
        ]
    }

    fn configure_process_group(&self, cmd: &mut Command) {
        cmd.process_group(0);
    }

    fn attach_process_handle(&self, child: &Child) -> Result<Box<dyn ProcessHandle>> {
        Ok(Box::new(PosixHandle { pid: child.id() }))
    }

    fn apply_timezone_env(&self, cmd: &mut Command, tz: &str) {
        if !tz.trim().is_empty() {
            cmd.env("TZ", tz.trim());
        }
    }

    /// macOS 下通过 LANG / LC_ALL / LANGUAGE 环境变量传递语言（配合 --lang 与 Local State intl.app_locale），
    /// 严禁传入 `-AppleLanguages (en-US)` 命令行参数，否则 Chromium 会把 `(en-US)` 解析为启动 URL 打开 `http://(en-us)/`。
    fn apply_locale_launch_args(&self, cmd: &mut Command, locale: &str) {
        let loc = locale.trim();
        if loc.is_empty() {
            return;
        }
        let posix_loc = format!("{}.UTF-8", loc.replace('-', "_"));
        cmd.env("LANG", &posix_loc);
        cmd.env("LC_ALL", &posix_loc);
        cmd.env("LANGUAGE", loc);
    }
}

struct PosixHandle {
    pid: u32,
}

impl ProcessHandle for PosixHandle {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn terminate(&self, graceful_timeout: Duration) -> Result<()> {
        let main_pid = self.pid as libc::pid_t;
        let pgid = -main_pid;
        // 先仅向主浏览器进程发送 SIGTERM，让 Chromium 优雅把当前打开的所有标签页与会话刷盘至 Default/Sessions
        unsafe {
            libc::kill(main_pid, libc::SIGTERM);
        }
        let deadline = Instant::now() + graceful_timeout;
        while Instant::now() < deadline {
            let main_alive = unsafe { libc::kill(main_pid, 0) == 0 };
            if !main_alive {
                // 主进程已优雅退出，再确保进程组无残留
                let group_alive = unsafe { libc::kill(pgid, 0) == 0 };
                if !group_alive {
                    return Ok(());
                }
            }
            thread::sleep(Duration::from_millis(80));
        }
        unsafe {
            libc::kill(pgid, libc::SIGKILL);
        }
        Ok(())
    }
}

fn is_executable(path: &Path) -> bool {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m.permissions().mode() & 0o111 != 0,
        _ => false,
    }
}
