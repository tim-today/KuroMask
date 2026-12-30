pub mod locks;

#[cfg(target_os = "macos")]
mod darwin;
#[cfg(any(target_os = "linux", target_os = "android"))]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// 跨平台子进程组控制句柄（macOS/Linux 进程组，Windows Win32 JobObject）。
pub trait ProcessHandle: Send + Sync {
    fn pid(&self) -> u32;
    fn terminate(&self, graceful_timeout: Duration) -> Result<()>;
}

/// 跨平台适配抽象层：屏蔽 macOS (x86_64/arm64)、Windows (x86_64) 与 Linux 差异。
pub trait PlatformAdapter: Send + Sync {
    fn os_name(&self) -> &'static str;
    fn arch_name(&self) -> &'static str;
    fn data_dir(&self) -> Result<PathBuf>;
    fn detect_chromium(&self, data_dir: &Path) -> Result<PathBuf>;
    fn host_cjk_fallback_fonts(&self) -> Vec<String>;
    fn gui_cjk_font_paths(&self) -> Vec<PathBuf>;
    fn configure_process_group(&self, cmd: &mut Command);
    fn attach_process_handle(&self, child: &std::process::Child) -> Result<Box<dyn ProcessHandle>>;
    fn apply_timezone_env(&self, cmd: &mut Command, tz: &str);
    fn apply_locale_launch_args(&self, cmd: &mut Command, locale: &str);
}

pub fn new_adapter() -> Box<dyn PlatformAdapter> {
    #[cfg(target_os = "macos")]
    {
        Box::new(darwin::DarwinAdapter)
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsAdapter)
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        Box::new(linux::LinuxAdapter)
    }
}
