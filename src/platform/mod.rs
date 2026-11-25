//! 平台功能的唯一入口：依作業系統轉出同名函式，其餘模組不直接呼叫系統 API。

/// 從作業系統的憑證儲存讀取的結果
#[cfg_attr(windows, allow(dead_code))] // Windows 只會回報 Missing
pub enum SecretRead {
    Found(Vec<u8>),
    /// 項目不存在
    Missing,
    /// 使用者拒絕、儲存已鎖定或逾時
    Denied,
}

/// 托盤（選單列）選單的動作
pub struct TrayActions {
    pub refresh: Box<dyn Fn()>,
    pub settings: Box<dyn Fn()>,
    pub about: Box<dyn Fn()>,
    pub quit: Box<dyn Fn()>,
}

/// 總覽並排時，視窗加寬到每欄這麼寬（邏輯像素；需大於 main_window.slint 的 column-min-width）
const COLUMN_W: f32 = 340.0;
/// 總覽左右內距與欄距（需與 main_window.slint 一致），以及捲軸預留的寬度
const OVERVIEW_PADDING: f32 = 14.0;
const COLUMN_GAP: f32 = 12.0;
const SCROLLBAR_W: f32 = 16.0;

/// 總覽並排 `columns` 欄所需的視窗寬度（邏輯像素）
fn columns_width(columns: usize) -> f32 {
    let n = columns.max(1) as f32;
    2.0 * OVERVIEW_PADDING + n * COLUMN_W + (n - 1.0) * COLUMN_GAP + SCROLLBAR_W
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
pub use self::macos::*;
#[cfg(windows)]
pub use self::windows::*;
