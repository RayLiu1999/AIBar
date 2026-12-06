//! 應用程式自動更新：檢查 GitHub Releases、驗證 SHA256 並交由平台模組替換重啟。

use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use sha2::{Digest, Sha256};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::platform;

/// GitHub Releases 最新正式版端點
const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/RayLiu1999/AIBar/releases/latest";
/// 下載網址必須屬於此專案的 GitHub Releases
const ALLOWED_DOWNLOAD_PREFIX: &str = "https://github.com/RayLiu1999/AIBar/releases/download/";
/// 預設 Releases 網頁
pub const RELEASES_PAGE_URL: &str = "https://github.com/RayLiu1999/AIBar/releases/latest";
/// 啟動後延遲檢查，避免影響啟動速度與初次用量抓取
const STARTUP_DELAY: Duration = Duration::from_secs(10);
/// 背景定期檢查間隔
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 3600);
/// API 查詢逾時
const API_TIMEOUT: Duration = Duration::from_secs(15);
/// 更新檔下載逾時
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(120);
/// 單一更新檔大小上限（100 MB），避免異常回應寫滿磁碟
const MAX_DOWNLOAD_BYTES: u64 = 100 * 1024 * 1024;

/// 可更新的新版本資訊
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// 不含 `v` 前綴的版本號，例如 `"0.2.1"`
    pub version: String,
    pub html_url: String,
    /// 本平台對應的更新檔（若該版本尚未提供本平台附件則為 None）
    pub asset: Option<ReleaseAsset>,
    pub checksums_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
}

impl ReleaseInfo {
    /// 是否能在本機直接一鍵下載並替換重啟
    pub fn can_install(&self) -> bool {
        platform::update::can_self_update() && self.asset.is_some() && self.checksums_url.is_some()
    }
}

/// 更新器的目前狀態，供主視窗橫幅與設定「關於」頁面顯示
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    /// 尚未檢查（或啟動靜默檢查失敗時維持安靜）
    Idle,
    /// 正在向 GitHub 查詢最新版本
    Checking,
    /// 已是最新版本
    UpToDate,
    /// 發現新版本
    Available(ReleaseInfo),
    /// 正在下載、驗證或套用更新
    Installing { version: String },
    /// 檢查或更新失敗；若是更新失敗仍保留新版本資訊供重試或手動下載
    Error {
        message: String,
        available: Option<ReleaseInfo>,
    },
}

enum Command {
    CheckNow,
    Install,
}

/// 更新排程控制器（輕量背景執行緒，不依賴 async runtime）
pub struct Updater {
    tx: Sender<Command>,
}

impl Updater {
    pub fn check_now(&self) {
        let _ = self.tx.send(Command::CheckNow);
    }

    pub fn install(&self) {
        let _ = self.tx.send(Command::Install);
    }
}

/// 啟動更新背景執行緒：開機 10 秒後與之後每 24 小時靜默檢查，也接受手動檢查與安裝指令。
/// `on_change` 在狀態變更時呼叫；`on_restart` 在新版本啟動後呼叫，讓 UI 結束舊行程。
pub fn spawn<F, R>(on_change: F, on_restart: R) -> Updater
where
    F: Fn(UpdateState) + Send + 'static,
    R: Fn() + Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut next_auto = Instant::now() + STARTUP_DELAY;
        let mut current_release: Option<ReleaseInfo> = None;

        loop {
            let wait = next_auto.saturating_duration_since(Instant::now());
            match rx.recv_timeout(wait) {
                Ok(Command::CheckNow) => {
                    on_change(UpdateState::Checking);
                    match fetch_latest(env!("CARGO_PKG_VERSION"), platform::update::ASSET_SUFFIX) {
                        Ok(Some(info)) => {
                            log!("[更新] 發現新版本 v{}", info.version);
                            current_release = Some(info.clone());
                            on_change(UpdateState::Available(info));
                        }
                        Ok(None) => {
                            log!("[更新] 目前已是最新版本");
                            current_release = None;
                            on_change(UpdateState::UpToDate);
                        }
                        Err(msg) => {
                            log!("[更新] 檢查失敗：{msg}");
                            on_change(UpdateState::Error {
                                message: msg,
                                available: current_release.clone(),
                            });
                        }
                    }
                    next_auto = Instant::now() + CHECK_INTERVAL;
                }
                Ok(Command::Install) => {
                    let Some(info) = current_release.clone() else {
                        continue;
                    };
                    on_change(UpdateState::Installing {
                        version: info.version.clone(),
                    });
                    match download_and_install(&info) {
                        Ok(()) => {
                            log!("[更新] 已套用 v{} 並啟動新版，結束舊行程", info.version);
                            on_restart();
                            break;
                        }
                        Err(msg) => {
                            log!("[更新] 安裝失敗：{msg}");
                            on_change(UpdateState::Error {
                                message: msg,
                                available: Some(info),
                            });
                        }
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    // 背景自動檢查：失敗時保持安靜，不干擾使用者
                    match fetch_latest(env!("CARGO_PKG_VERSION"), platform::update::ASSET_SUFFIX) {
                        Ok(Some(info)) => {
                            log!("[更新] 背景偵測到新版本 v{}", info.version);
                            current_release = Some(info.clone());
                            on_change(UpdateState::Available(info));
                        }
                        Ok(None) => {
                            current_release = None;
                        }
                        Err(msg) => {
                            log!("[更新] 背景檢查失敗：{msg}");
                        }
                    }
                    next_auto = Instant::now() + CHECK_INTERVAL;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });
    Updater { tx }
}

fn build_agent(timeout: Duration) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .user_agent(concat!("AIBar/", env!("CARGO_PKG_VERSION")))
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

/// 查詢 GitHub 最新正式版；若版本高於 `current_version` 則回傳 `Some(ReleaseInfo)`
fn fetch_latest(current_version: &str, asset_suffix: &str) -> Result<Option<ReleaseInfo>, String> {
    let agent = build_agent(API_TIMEOUT);
    let mut resp = agent
        .get(LATEST_RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| "無法連線至 GitHub，請稍後再試".to_string())?;
    let status = resp.status().as_u16();
    if status == 403 || status == 429 {
        return Err("GitHub API 請求次數已達上限，請稍後再試".into());
    }
    if !(200..=299).contains(&status) {
        return Err(format!("GitHub 回傳錯誤（HTTP {status}）"));
    }
    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|_| "無法讀取 GitHub 回應".to_string())?;
    let json: Value = serde_json::from_str(&body).map_err(|_| "無法解析版本資訊".to_string())?;
    parse_release(&json, current_version, asset_suffix)
}

/// 下載檢查碼與本平台更新檔，驗證 SHA256 後交給平台模組替換重啟
fn download_and_install(info: &ReleaseInfo) -> Result<(), String> {
    let asset = info
        .asset
        .as_ref()
        .ok_or_else(|| "此版本尚未提供本平台的安裝檔，請前往 Releases 頁面查看".to_string())?;
    let checksums_url = info
        .checksums_url
        .as_deref()
        .ok_or_else(|| "此版本缺少 SHA256SUMS.txt，無法驗證完整性".to_string())?;

    if !is_allowed_download_url(&asset.download_url) || !is_allowed_download_url(checksums_url) {
        return Err("更新檔網址不在允許的來源範圍內".into());
    }

    let agent = build_agent(DOWNLOAD_TIMEOUT);

    // 1. 下載並解析 SHA256SUMS.txt
    let mut sum_resp = agent
        .get(checksums_url)
        .call()
        .map_err(|_| "無法下載 SHA256 檢查碼".to_string())?;
    if !(200..=299).contains(&sum_resp.status().as_u16()) {
        return Err(format!("下載檢查碼失敗（HTTP {}）", sum_resp.status().as_u16()));
    }
    let sum_text = sum_resp
        .body_mut()
        .read_to_string()
        .map_err(|_| "無法讀取檢查碼內容".to_string())?;
    let expected_hash =
        find_checksum(&sum_text, &asset.name).ok_or_else(|| format!("檢查碼中找不到 {}", asset.name))?;

    // 2. 串流下載更新檔到暫存路徑並同步計算 SHA256
    let temp_path = temp_download_path(&asset.name);
    let _ = std::fs::remove_file(&temp_path);

    let download_result = (|| -> Result<String, String> {
        let mut resp = agent
            .get(&asset.download_url)
            .call()
            .map_err(|_| "無法下載更新檔，請檢查網路連線".to_string())?;
        let status = resp.status().as_u16();
        if !(200..=299).contains(&status) {
            return Err(format!("下載更新檔失敗（HTTP {status}）"));
        }

        let mut file = File::create(&temp_path).map_err(|e| format!("無法建立暫存檔：{e}"))?;
        let mut reader = resp.body_mut().as_reader();
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 64 * 1024];
        let mut total: u64 = 0;

        loop {
            let n = reader.read(&mut buf).map_err(|e| format!("下載中斷：{e}"))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > MAX_DOWNLOAD_BYTES {
                return Err("更新檔大小超出安全上限".into());
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n]).map_err(|e| format!("寫入暫存檔失敗：{e}"))?;
        }
        file.flush().map_err(|e| format!("寫入暫存檔失敗：{e}"))?;
        Ok(hex_lower(&hasher.finalize()))
    })();

    let actual_hash = match download_result {
        Ok(h) => h,
        Err(e) => {
            let _ = std::fs::remove_file(&temp_path);
            return Err(e);
        }
    };

    if actual_hash != expected_hash {
        let _ = std::fs::remove_file(&temp_path);
        return Err("更新檔 SHA256 檢查碼不符，已取消更新".into());
    }

    // 3. 交由平台模組替換並啟動新版本
    let apply = platform::update::apply_and_restart(&temp_path);
    let _ = std::fs::remove_file(&temp_path);
    apply
}

fn temp_download_path(asset_name: &str) -> PathBuf {
    let safe_name: String = asset_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    std::env::temp_dir().join(format!("aibar-update-{}-{safe_name}", std::process::id()))
}

fn is_allowed_download_url(url: &str) -> bool {
    url.starts_with(ALLOWED_DOWNLOAD_PREFIX)
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// 解析標準 `MAJOR.MINOR.PATCH`（可帶 `v` 前綴）；含預發行標記（如 `-rc.1`）不視為正式版
pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let s = raw.trim().strip_prefix('v').unwrap_or(raw.trim());
    if s.contains('-') || s.contains('+') {
        return None;
    }
    let mut parts = s.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// `latest` 是否嚴格高於 `current`
pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

/// 解析 `SHA256SUMS.txt`，找出指定檔名對應的 64 位小寫 hex 雜湊
fn find_checksum(text: &str, file_name: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == file_name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// 解析 GitHub `/releases/latest` 回應
fn parse_release(json: &Value, current_version: &str, asset_suffix: &str) -> Result<Option<ReleaseInfo>, String> {
    if json["draft"].as_bool() == Some(true) || json["prerelease"].as_bool() == Some(true) {
        return Ok(None);
    }
    let tag = json["tag_name"]
        .as_str()
        .ok_or_else(|| "回應缺少版本標籤".to_string())?;
    if !is_newer(current_version, tag) {
        return Ok(None);
    }

    let version = tag.trim().strip_prefix('v').unwrap_or(tag.trim()).to_string();
    let html_url = json["html_url"]
        .as_str()
        .filter(|u| u.starts_with("https://github.com/"))
        .unwrap_or(RELEASES_PAGE_URL)
        .to_string();

    let mut asset = None;
    let mut checksums_url = None;
    if let Some(assets) = json["assets"].as_array() {
        for a in assets {
            let Some(name) = a["name"].as_str() else { continue };
            let Some(url) = a["browser_download_url"].as_str() else {
                continue;
            };
            if !is_allowed_download_url(url) {
                continue;
            }
            if name == "SHA256SUMS.txt" {
                checksums_url = Some(url.to_string());
            } else if name.starts_with("AIBar-") && name.ends_with(asset_suffix) {
                asset = Some(ReleaseAsset {
                    name: name.to_string(),
                    download_url: url.to_string(),
                });
            }
        }
    }

    Ok(Some(ReleaseInfo {
        version,
        html_url,
        asset,
        checksums_url,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 版本比較() {
        assert!(is_newer("0.2.0", "v0.2.1"));
        assert!(is_newer("0.2.0", "0.10.0"));
        assert!(is_newer("0.2.9", "v1.0.0"));
        assert!(!is_newer("0.2.0", "v0.2.0"));
        assert!(!is_newer("0.2.1", "v0.2.0"));
        assert!(!is_newer("0.2.0", "v0.3.0-rc.1"));
        assert!(!is_newer("0.2.0", "invalid"));
    }

    #[test]
    fn 解析檢查碼() {
        let hash = "a".repeat(64);
        let upper = "B".repeat(64);
        let text = format!("{hash}  AIBar-v0.2.1-windows-x64.exe\r\n{upper} *AIBar-v0.2.1-macos-arm64.zip\n");
        assert_eq!(find_checksum(&text, "AIBar-v0.2.1-windows-x64.exe"), Some(hash));
        assert_eq!(
            find_checksum(&text, "AIBar-v0.2.1-macos-arm64.zip"),
            Some("b".repeat(64))
        );
        assert_eq!(find_checksum(&text, "other.zip"), None);
    }

    #[test]
    fn 解析發布資訊() {
        let body = json!({
            "tag_name": "v0.2.1",
            "html_url": "https://github.com/RayLiu1999/AIBar/releases/tag/v0.2.1",
            "draft": false,
            "prerelease": false,
            "assets": [
                {
                    "name": "AIBar-v0.2.1-windows-x64.exe",
                    "browser_download_url": "https://github.com/RayLiu1999/AIBar/releases/download/v0.2.1/AIBar-v0.2.1-windows-x64.exe"
                },
                {
                    "name": "AIBar-v0.2.1-macos-arm64.zip",
                    "browser_download_url": "https://github.com/RayLiu1999/AIBar/releases/download/v0.2.1/AIBar-v0.2.1-macos-arm64.zip"
                },
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://github.com/RayLiu1999/AIBar/releases/download/v0.2.1/SHA256SUMS.txt"
                }
            ]
        });
        let info = parse_release(&body, "0.2.0", "-macos-arm64.zip").unwrap().unwrap();
        assert_eq!(info.version, "0.2.1");
        assert_eq!(info.asset.unwrap().name, "AIBar-v0.2.1-macos-arm64.zip");
        assert!(info.checksums_url.is_some());

        // 同版本不提示更新
        assert!(parse_release(&body, "0.2.1", "-macos-arm64.zip").unwrap().is_none());
    }

    #[test]
    fn 拒絕非預期下載來源() {
        let body = json!({
            "tag_name": "v0.2.1",
            "html_url": "https://github.com/RayLiu1999/AIBar/releases/tag/v0.2.1",
            "assets": [
                {
                    "name": "AIBar-v0.2.1-windows-x64.exe",
                    "browser_download_url": "https://evil.example.com/aibar.exe"
                }
            ]
        });
        let info = parse_release(&body, "0.2.0", "-windows-x64.exe").unwrap().unwrap();
        assert!(info.asset.is_none());
    }
}
