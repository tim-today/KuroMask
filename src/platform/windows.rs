use crate::platform::{PlatformAdapter, ProcessHandle};
use anyhow::{anyhow, Result};
use std::env;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, CREATE_NEW_PROCESS_GROUP, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
};

pub struct WindowsAdapter;

impl PlatformAdapter for WindowsAdapter {
    fn os_name(&self) -> &'static str {
        "windows"
    }

    fn arch_name(&self) -> &'static str {
        match env::consts::ARCH {
            "x86_64" => "amd64",
            "aarch64" => "arm64",
            other => other,
        }
    }

    fn data_dir(&self) -> Result<PathBuf> {
        if let Ok(custom) = env::var("KUROMASK_DATA_DIR") {
            if !custom.trim().is_empty() {
                return Ok(PathBuf::from(custom.trim()));
            }
        }
        let appdata = env::var("APPDATA").map_err(|_| anyhow!("cannot resolve APPDATA"))?;
        Ok(PathBuf::from(appdata).join("KuroMask"))
    }

    fn detect_chromium(&self, data_dir: &Path) -> Result<PathBuf> {
        if let Ok(custom) = env::var("KUROMASK_CHROMIUM_PATH") {
            let p = PathBuf::from(custom.trim());
            if p.is_file() {
                return Ok(p);
            }
        }
        if let Some(fp) = crate::runtime::chromium_dl::expected_installed_fp_chromium(data_dir) {
            return Ok(fp);
        }
        let local = env::var("LOCALAPPDATA").unwrap_or_default();
        let pf = env::var("PROGRAMFILES").unwrap_or_default();
        let pf86 = env::var("PROGRAMFILES(X86)").unwrap_or_default();

        let candidates = vec![
            data_dir.join("chromium\\chrome-win64\\chrome.exe"),
            data_dir.join("chromium\\chrome.exe"),
            data_dir.join("chromium\\chromium.exe"),
            PathBuf::from(&local).join("Chromium\\Application\\chrome.exe"),
            PathBuf::from(&pf).join("Chromium\\Application\\chrome.exe"),
            PathBuf::from(&local).join("Google\\Chrome\\Application\\chrome.exe"),
            PathBuf::from(&pf).join("Google\\Chrome\\Application\\chrome.exe"),
            PathBuf::from(&pf86).join("Google\\Chrome\\Application\\chrome.exe"),
        ];
        for c in candidates {
            if c.is_file() {
                return Ok(c);
            }
        }
        Err(anyhow!(
            "No Windows chrome.exe / chromium.exe found. Set chromium_path in Settings or KUROMASK_CHROMIUM_PATH."
        ))
    }

    fn host_cjk_fallback_fonts(&self) -> Vec<String> {
        vec!["Microsoft YaHei".to_string(), "SimSun".to_string()]
    }

    fn gui_cjk_font_paths(&self) -> Vec<PathBuf> {
        let windir = env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".to_string());
        let fonts = PathBuf::from(windir).join("Fonts");
        vec![
            fonts.join("msyh.ttc"),
            fonts.join("meiryo.ttc"),
            fonts.join("simhei.ttf"),
            fonts.join("simsun.ttc"),
        ]
    }

    fn configure_process_group(&self, cmd: &mut Command) {
        cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);
    }

    fn attach_process_handle(&self, child: &Child) -> Result<Box<dyn ProcessHandle>> {
        let pid = child.id();
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return Ok(Box::new(WinJobHandle {
                    pid,
                    job: Mutex::new(0),
                }));
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let ok = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const _,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            if ok == 0 {
                CloseHandle(job);
                return Ok(Box::new(WinJobHandle {
                    pid,
                    job: Mutex::new(0),
                }));
            }
            let proc_handle = OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, pid);
            if !proc_handle.is_null() {
                let assigned = AssignProcessToJobObject(job, proc_handle);
                CloseHandle(proc_handle);
                if assigned != 0 {
                    return Ok(Box::new(WinJobHandle {
                        pid,
                        job: Mutex::new(job as usize),
                    }));
                }
            }
            CloseHandle(job);
            Ok(Box::new(WinJobHandle {
                pid,
                job: Mutex::new(0),
            }))
        }
    }

    /// Windows 下 Chromium 不总是响应 TZ 环境变量，依赖 --timezone ICU 补丁接管。
    fn apply_timezone_env(&self, _cmd: &mut Command, _tz: &str) {}

    /// Windows 下 Chromium 原生响应 --lang 与 Default/Preferences 中的 intl.accept_languages。
    fn apply_locale_launch_args(&self, _cmd: &mut Command, _locale: &str) {}
}

struct WinJobHandle {
    pid: u32,
    job: Mutex<usize>,
}

impl ProcessHandle for WinJobHandle {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn terminate(&self, _graceful_timeout: Duration) -> Result<()> {
        let mut guard = self.job.lock().unwrap();
        if *guard != 0 {
            let handle = *guard as HANDLE;
            unsafe {
                TerminateJobObject(handle, 1);
                CloseHandle(handle);
            }
            *guard = 0;
        }
        Ok(())
    }
}

impl Drop for WinJobHandle {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.job.lock() {
            if *guard != 0 {
                unsafe {
                    CloseHandle(*guard as HANDLE);
                }
                *guard = 0;
            }
        }
    }
}
