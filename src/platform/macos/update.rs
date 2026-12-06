//! macOS 自我更新：解壓 `.app` zip、原子替換目前執行中的 `AIBar.app` 並重新啟動。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// GitHub Release 資產檔名結尾
pub const ASSET_SUFFIX: &str = "-macos-arm64.zip";

const BACKUP_NAME: &str = ".AIBar.app.old";
const STAGING_PREFIX: &str = ".AIBar.update-";

/// 只有從 `.app` bundle 執行時才支援一鍵替換更新（`cargo run` 開發模式改開下載頁）
pub fn can_self_update() -> bool {
    super::bundle::is_app() && current_app_bundle().is_some()
}

/// 由目前執行檔（`.../AIBar.app/Contents/MacOS/aibar`）推回 `.app` 根目錄
fn current_app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let app = exe.parent()?.parent()?.parent()?;
    if app.extension().and_then(|e| e.to_str()) == Some("app") {
        Some(app.to_path_buf())
    } else {
        None
    }
}

/// 啟動時清除上次更新遺留的舊版備份與暫存目錄
pub fn cleanup_after_update() {
    let Some(app) = current_app_bundle() else { return };
    let Some(parent) = app.parent() else { return };
    let backup = parent.join(BACKUP_NAME);
    if backup.exists() {
        let _ = fs::remove_dir_all(&backup);
    }
    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str()
                && name.starts_with(STAGING_PREFIX)
            {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}

/// 解壓已通過 SHA256 驗證的 zip，替換目前的 `AIBar.app` 並啟動新版
pub fn apply_and_restart(downloaded_zip: &Path) -> Result<(), String> {
    let app_path = current_app_bundle().ok_or_else(|| "找不到目前的 AIBar.app 位置".to_string())?;
    let parent = app_path
        .parent()
        .ok_or_else(|| "無法取得 AIBar.app 所在資料夾".to_string())?;

    // 暫存目錄建在同一層資料夾，確保後續 rename 為同檔案系統的原子操作
    let staging = parent.join(format!("{STAGING_PREFIX}{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| format!("無法建立暫存資料夾：{e}"))?;

    let result = extract_and_swap(downloaded_zip, &staging, parent, &app_path);
    let _ = fs::remove_dir_all(&staging);
    result
}

fn extract_and_swap(downloaded_zip: &Path, staging: &Path, parent: &Path, app_path: &Path) -> Result<(), String> {
    let status = Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .arg(downloaded_zip)
        .arg(staging)
        .status()
        .map_err(|e| format!("無法執行 ditto 解壓：{e}"))?;
    if !status.success() {
        return Err("解壓更新檔失敗".into());
    }

    let new_app = staging.join("AIBar.app");
    if !new_app.join("Contents/MacOS/aibar").is_file() {
        return Err("更新檔內找不到有效的 AIBar.app".into());
    }

    // 清除可能帶有的隔離屬性（檔案沒有該屬性時會回傳非 0，忽略即可）
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine"])
        .arg(&new_app)
        .status();

    let verify = Command::new("/usr/bin/codesign")
        .args(["--verify", "--strict"])
        .arg(&new_app)
        .status()
        .map_err(|e| format!("無法驗證更新檔簽章：{e}"))?;
    if !verify.success() {
        return Err("更新檔簽章驗證失敗".into());
    }

    let backup = parent.join(BACKUP_NAME);
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|e| format!("無法清除舊備份：{e}"))?;
    }

    fs::rename(app_path, &backup).map_err(|e| format!("無法備份舊版 App（請確認資料夾有寫入權限）：{e}"))?;
    if let Err(e) = fs::rename(&new_app, app_path) {
        // 還原舊版避免留下空殼
        let _ = fs::rename(&backup, app_path);
        return Err(format!("無法套用新版 App：{e}"));
    }

    // 釋放單一執行個體鎖，讓新啟動的 App 能立刻取得鎖
    super::system::release_single_instance();

    Command::new("/usr/bin/open")
        .arg("-n")
        .arg(app_path)
        .spawn()
        .map_err(|e| format!("已更新但無法自動重啟，請手動開啟 AIBar：{e}"))?;
    Ok(())
}
