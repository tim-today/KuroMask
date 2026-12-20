use crate::platform::{PlatformAdapter, ProcessHandle};
use anyhow::{anyhow, Result};
use std::env;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

pub struct LinuxAdapter;

impl PlatformAdapter for LinuxAdapter {
    fn os_name(&self) -> &'static str {
        "linux"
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
        if let Ok(xdg) = env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return Ok(PathBuf::from(xdg).join("KuroMask"));
            }
        }
        let home = env::var("HOME").map_err(|_| anyhow!("cannot resolve HOME directory"))?;
        Ok(PathBuf::from(home).join(".local/share/KuroMask"))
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
        for bundled in [
            data_dir.join("chromium/chrome-linux64/chrome"),
            data_dir.join("chromium/chrome"),
        ] {
            if is_executable(&bundled) {
                return Ok(bundled);
            }
        }
        for bin in [
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
        ] {
            let p = PathBuf::from(bin);
            if is_executable(&p) {
                return Ok(p);
            }
        }
        Err(anyhow!("No Linux chromium/google-chrome found."))
    }

    fn host_cjk_fallback_fonts(&self) -> Vec<String> {
        vec![
            "Noto Sans CJK SC".to_string(),
            "WenQuanYi Micro Hei".to_string(),
        ]
    }

    fn gui_cjk_font_paths(&self) -> Vec<PathBuf> {
        vec![
            PathBuf::from("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
            PathBuf::from("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"),
            PathBuf::from("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc"),
        ]
    }

    fn configure_process_group(&self, cmd: &mut Command) {
        cmd.process_group(0);
    }

    fn attach_process_handle(&self, child: &Child) -> Result<Box<dyn ProcessHandle>> {
        Ok(Box::new(LinuxHandle { pid: child.id() }))
    }

    fn apply_timezone_env(&self, cmd: &mut Command, tz: &str) {
        if !tz.trim().is_empty() {
            cmd.env("TZ", tz.trim());
        }
    }

    fn apply_locale_launch_args(&self, cmd: &mut Command, locale: &str) {
        let loc = locale.trim();
        if loc.is_empty() {
            return;
        }
        let posix_loc = format!("{}.UTF-8", loc.replace('-', "_"));
        cmd.env("LANGUAGE", loc);
        cmd.env("LANG", &posix_loc);
    }
}

struct LinuxHandle {
    pid: u32,
}

impl ProcessHandle for LinuxHandle {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn terminate(&self, graceful_timeout: Duration) -> Result<()> {
        let main_pid = self.pid as libc::pid_t;
        let pgid = -main_pid;
        unsafe {
            libc::kill(main_pid, libc::SIGTERM);
        }
        let deadline = Instant::now() + graceful_timeout;
        while Instant::now() < deadline {
            let main_alive = unsafe { libc::kill(main_pid, 0) == 0 };
            if !main_alive {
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
