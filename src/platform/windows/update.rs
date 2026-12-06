//! Windows 自我更新：將執行中的 exe 改名為 `.old`、放入新版 exe 並重新啟動。

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// GitHub Release 資產檔名結尾
pub const ASSET_SUFFIX: &str = "-windows-x64.exe";

/// Windows 單一執行檔永遠支援一鍵替換更新
pub fn can_self_update() -> bool {
    true
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os: OsString = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

/// 啟動時清除上次更新留下的 `.old` 備份檔
pub fn cleanup_after_update() {
    let Ok(exe) = std::env::current_exe() else { return };
    let old = append_suffix(&exe, ".old");
    if old.exists() {
        let _ = fs::remove_file(&old);
    }
}

/// 套用已通過 SHA256 驗證的新版 exe 並重新啟動
pub fn apply_and_restart(downloaded_exe: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("無法取得目前執行檔路徑：{e}"))?;
    let new_path = append_suffix(&exe, ".new");
    let old_path = append_suffix(&exe, ".old");

    // 先複製到同資料夾，避免暫存目錄在不同磁碟機造成 rename 失敗
    let _ = fs::remove_file(&new_path);
    fs::copy(downloaded_exe, &new_path).map_err(|e| format!("無法寫入更新檔（請確認資料夾有寫入權限）：{e}"))?;

    if old_path.exists() {
        let _ = fs::remove_file(&old_path);
    }

    // Windows 允許正在執行的 exe 被改名，但不允許覆寫
    if let Err(e) = fs::rename(&exe, &old_path) {
        let _ = fs::remove_file(&new_path);
        return Err(format!("無法備份舊版執行檔：{e}"));
    }
    if let Err(e) = fs::rename(&new_path, &exe) {
        let _ = fs::rename(&old_path, &exe);
        let _ = fs::remove_file(&new_path);
        return Err(format!("無法套用新版執行檔：{e}"));
    }

    // 釋放單一執行個體鎖，讓新行程立即接手
    super::system::release_single_instance();

    Command::new(&exe)
        .spawn()
        .map_err(|e| format!("已更新但無法自動重啟，請手動開啟 AIBar：{e}"))?;
    Ok(())
}
