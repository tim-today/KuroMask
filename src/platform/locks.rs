use anyhow::Result;
use std::fs;
use std::path::Path;

const CHROMIUM_LOCK_FILES: &[&str] = &[
    "SingletonLock",
    "SingletonSocket",
    "SingletonCookie",
    "DevToolsActivePort",
];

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
