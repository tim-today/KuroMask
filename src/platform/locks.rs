use anyhow::Result;
use std::fs;
use std::path::Path;

const CHROMIUM_LOCK_FILES: &[&str] = &[
    "SingletonLock",
    "SingletonSocket",
    "SingletonCookie",
    "DevToolsActivePort",
];

/// 启动前清理占用同一 `user_data_dir` 的孤立残留 Chromium 进程（macOS 关窗不退出进程或重启 KuroMask 后极易残留旧代理端口进程）。
/// 仅匹配精确的 `--user-data-dir=<exact_path>`，绝不误杀其他环境或用户自用浏览器。
pub fn cleanup_orphan_chromium_for_user_data_dir(user_data_dir: &Path) -> Vec<u32> {
    #[cfg(unix)]
    {
        cleanup_orphan_chromium_unix(user_data_dir)
    }
    #[cfg(not(unix))]
    {
        let _ = user_data_dir;
        Vec::new()
    }
}

#[cfg(unix)]
fn cleanup_orphan_chromium_unix(user_data_dir: &Path) -> Vec<u32> {
    use std::collections::BTreeSet;
    use std::process::Command;
    use std::time::{Duration, Instant};

    let ud_str = user_data_dir.to_string_lossy().to_string();
    if ud_str.trim().is_empty() {
        return Vec::new();
    }
    let ud_flag = format!("--user-data-dir={}", ud_str);
    let self_pid = std::process::id();
    let mut main_pids = BTreeSet::new();
    let mut helper_pids = BTreeSet::new();

    // 1. 优先解析 SingletonLock 符号链接（格式通常为 "<hostname>-<pid>"）
    let lock_path = user_data_dir.join("SingletonLock");
    if let Ok(link_target) = fs::read_link(&lock_path) {
        if let Some(s) = link_target.to_str() {
            if let Some((_, pid_str)) = s.rsplit_once('-') {
                if let Ok(pid) = pid_str.parse::<u32>() {
                    if pid != self_pid && pid > 1 && is_matching_chromium_pid(pid, &ud_flag) {
                        main_pids.insert(pid);
                    }
                }
            }
        }
    }

    // 2. 补充扫描精确匹配 --user-data-dir=<path> 的残留浏览器主进程 / 子进程
    if let Ok(out) = Command::new("ps").args(["-ax", "-o", "pid=,command="]).output() {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((pid_part, cmd_part)) = trimmed.split_once(char::is_whitespace) else {
                continue;
            };
            let Ok(pid) = pid_part.trim().parse::<u32>() else {
                continue;
            };
            if pid == self_pid || pid <= 1 {
                continue;
            }
            let cmd = cmd_part.trim();
            if !cmd.contains(&ud_flag) {
                continue;
            }
            let lower = cmd.to_ascii_lowercase();
            if !lower.contains("chrom") {
                continue;
            }
            if cmd.contains("--type=") {
                helper_pids.insert(pid);
            } else {
                main_pids.insert(pid);
            }
        }
    }

    let targets: Vec<u32> = if !main_pids.is_empty() {
        main_pids.into_iter().collect()
    } else {
        helper_pids.into_iter().collect()
    };

    if targets.is_empty() {
        return Vec::new();
    }

    // 温和发送 SIGTERM，让 Chromium 落盘已打开标签页会话后退出
    for &pid in &targets {
        unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGTERM);
        }
    }

    let deadline = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < deadline {
        let any_alive = targets
            .iter()
            .any(|&pid| unsafe { libc::kill(pid as libc::pid_t, 0) == 0 });
        if !any_alive {
            break;
        }
        std::thread::sleep(Duration::from_millis(80));
    }

    // 仍未退出则强制 SIGKILL
    for &pid in &targets {
        unsafe {
            if libc::kill(pid as libc::pid_t, 0) == 0 {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }

    targets
}

#[cfg(unix)]
fn is_matching_chromium_pid(pid: u32, ud_flag: &str) -> bool {
    let Ok(out) = std::process::Command::new("ps")
        .args(["-p", &pid.to_string(), "-o", "command="])
        .output()
    else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let cmd = String::from_utf8_lossy(&out.stdout);
    cmd.contains(ud_flag) && cmd.to_ascii_lowercase().contains("chrom")
}

/// 清理异常退出后残留的 Chromium 单例锁文件（支持悬空符号链接）。
pub fn clean_chromium_locks(user_data_dir: &Path) -> Result<Vec<String>> {
    let mut removed = Vec::new();
    for name in CHROMIUM_LOCK_FILES {
        let target = user_data_dir.join(name);
        if fs::symlink_metadata(&target).is_ok() {
            if fs::remove_file(&target).is_ok() {
                removed.push((*name).to_string());
            }
        }
    }
    Ok(removed)
}
