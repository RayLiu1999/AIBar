<div align="center">

<img src="docs/assets/icon.svg" width="96" height="96" alt="AIBar Icon" />

# AIBar

**常駐 Windows 系統匣與 macOS 選單列的 AI 訂閱用量儀表板**

不用開網頁、不用敲指令，看一眼就知道 Claude、Codex、Antigravity 等服務的額度還剩多少、何時重置，以及照目前速度能不能撐到重置。

<p>
  <strong>繁體中文</strong> · <a href="README.en.md">English</a>
</p>

<p>
  <a href="https://github.com/RayLiu1999/AIBar/actions/workflows/ci.yml"><img src="https://github.com/RayLiu1999/AIBar/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/RayLiu1999/AIBar/releases/latest"><img src="https://img.shields.io/github/v/release/RayLiu1999/AIBar?color=4CB5C1" alt="Latest Release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-26303B" alt="Platform: Windows & macOS" />
  <a href="LICENSE"><img src="https://img.shields.io/github/license/RayLiu1999/AIBar?color=7BC88A" alt="MIT License" /></a>
</p>

<p>
  <a href="#核心特色">核心特色</a> ·
  <a href="#介面預覽">介面預覽</a> ·
  <a href="#支援的服務">支援的服務</a> ·
  <a href="#安裝">安裝</a> ·
  <a href="#資料與隱私">資料與隱私</a>
</p>

<br />

<img src="docs/assets/overview.png" width="820" alt="AIBar 總覽並排模式（深色主題）" />

</div>

---

## 核心特色

- **一眼掌握剩餘額度**：系統匣／選單列直接顯示焦點服務的剩餘百分比，外框顏色代表對應服務；剩不到 30% 底色轉黃、不到 10% 轉紅，滑鼠懸停即可瀏覽各家摘要。
- **時間比例刻度與耗盡預測**：每條進度條皆標示「依時間比例此刻應剩位置」，自動推算「比預期少用 18% · 可撐到重置」或「約 1 時 12 分後用完」。
- **免輸密碼、唯讀安全**：直接借用各 CLI 已登入的本機憑證，唯讀不寫、絕不自行換發 Token；OpenRouter API Key 以 Windows DPAPI 或 macOS Keychain 加密保存。
- **極致輕量、原生流暢**：以 Rust + Slint 打造，Windows 為單一執行檔（約 8 MB），免安裝任何 Runtime；視窗隱藏時僅佔約 30 MB 記憶體，閒置 CPU 為 0%。
- **靈活版面與原生體驗**：支援總覽「清單／並排」切換、自動跟隨系統深色／淺色模式、80% 與 95% 額度警示通知，以及經 SHA256 驗證的程式內一鍵更新。

> 靈感來自 macOS 的 [CodexBar](https://github.com/steipete/CodexBar)，專注於最核心的額度監看體驗並同時提供原生 Windows 與 macOS 支援。

---

## 介面預覽

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/detail.png" alt="單一服務詳細頁" />
      <br />
      <sub><strong>單一服務詳細頁</strong>：絕對重置時間、保留重置明細、來源與一鍵開啟官方用量頁</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/overview-light.png" alt="淺色主題與清單模式" />
      <br />
      <sub><strong>淺色主題與清單模式</strong>：自動跟隨系統深色／淺色外觀，窄版清單精巧好讀</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="docs/assets/settings.png" width="660" alt="設定與 Provider 管理" />
      <br />
      <sub><strong>設定與服務管理</strong>：自訂服務排序與開關、管理多組 OpenRouter API Key、額度通知與自動更新</sub>
    </td>
  </tr>
</table>

---

## 支援的服務

| 服務 | 顯示的額度 | 資料來源 |
| --- | --- | --- |
| **Claude**（訂閱） | 5 小時、每週（含指定模型），與保留重置次數及到期時間 | Claude Code 登入憑證 `~/.claude/.credentials.json`（macOS 為 Keychain） |
| **Codex**（訂閱） | 5 小時、每週，與保留重置次數及到期時間 | Codex CLI 登入憑證 `~/.codex/auth.json` |
| **Antigravity** | 各模型組的 5 小時、每週 | 執行中的 Antigravity App（本機 language server，不連外網）；App 未開時改用已登入的 `agy` CLI |
| **Command Code** | 5 小時、每週、每月，與本期花費 | Command Code CLI 登入憑證 `~/.commandcode/auth.json` |
| **OpenRouter** | 每把 key 的花費與上限、帳戶儲值餘額；支援多組命名 | 設定視窗貼上的 API key（Windows 以 DPAPI 加密，macOS 存於 Keychain） |

> 只要對應的 CLI 登入過一次，首次啟動就會自動啟用該服務。Token 過期時 AIBar **不會**自行換發（避免把你的 CLI 登出），只會提示你在終端機執行一次對應的 CLI。

---

## 安裝

### Windows（Windows 10 / 11 x64）

1. 前往 [GitHub Releases](https://github.com/RayLiu1999/AIBar/releases/latest) 下載 `AIBar-<版本>-windows-x64.exe`（或內含 README、LICENSE 的 zip），可用隨附的 `SHA256SUMS.txt` 核對雜湊值。
2. 放到固定資料夾（例如 `%LOCALAPPDATA%\Programs\AIBar\`）直接執行，不需安裝任何 Runtime。
3. 首次執行時若 Windows SmartScreen 提示「Windows 已保護您的電腦」（因無程式碼簽章），點選「其他資訊」→「仍要執行」即可。
4. 於設定中開啟「開機時自動啟動」即可常駐；日後有新版本時可在程式內直接點「立即更新」。

> 提示：托盤圖示預設可能收在工作列的「`^`」溢位區中，拖曳到工作列即可常駐顯示。

<details>
<summary>從原始碼建置（Windows）</summary>

1. 安裝 [Rust](https://rustup.rs/)（stable，目標 `x86_64-pc-windows-msvc`）。
2. 安裝 Visual Studio Build Tools（或 Visual Studio），勾選「使用 C++ 的桌面開發」（內含 Windows SDK）。
3. 建置：

   ```powershell
   git clone https://github.com/RayLiu1999/AIBar.git
   cd AIBar
   cargo build --release
   ```

4. 成品位於 `target\release\aibar.exe`，後續步驟同上方安裝第 2–4 點。

</details>

### macOS（macOS 13+，Apple Silicon）

1. 前往 [GitHub Releases](https://github.com/RayLiu1999/AIBar/releases/latest) 下載 `AIBar-<版本>-macos-arm64.zip`（ad-hoc 簽章）。
2. 解壓縮後將 `AIBar.app` 移至 `~/Applications` 或 `/Applications` 並啟動。從 `AIBar.app` 執行時完整支援開機自啟、系統通知與程式內一鍵更新。

**macOS 版細節：**
- 選單列圖示旁直接顯示剩餘百分比；點擊彈出無邊框面板，點外面、按 `Esc` 或再點圖示即可收起。
- Claude 憑證透過系統 `security` 指令唯讀取得 Keychain；若授權視窗點選拒絕，AIBar 不會反覆彈出，按「立即刷新」才會重試。
- Antigravity 目前透過 `agy` CLI 支援。

<details>
<summary>從原始碼建置（macOS）</summary>

需要 [Rust](https://rustup.rs/)、Xcode Command Line Tools 與 [just](https://just.systems/)：

```sh
git clone https://github.com/RayLiu1999/AIBar.git
cd AIBar
just install-macos   # 打包並安裝到 ~/Applications
```

若有簽章憑證可設定 `AIBAR_SIGN_IDENTITY`（例如 `"Apple Development"`），重新建置後系統仍會識別為同一個 App；未設定時採 ad-hoc 簽章。

</details>

---

## 使用方式

| 項目 | 說明 |
| --- | --- |
| **托盤／選單列圖示** | 顯示「焦點服務」最緊繃額度的剩餘百分比。停在「總覽」時焦點為排序第一的服務；切到單一服務頁籤時托盤會跟隨該服務。剩餘 `< 30%` 轉黃、`< 10%` 轉紅、資料過舊轉灰、出錯時右下角加黃點。 |
| **主視窗操作** | 左鍵點擊托盤圖示開關主視窗（可拖曳縮放並記住位置；按 `X` 或 `Esc` 隱藏回托盤）；右鍵開啟選單（立即刷新、設定、關於、結束）。 |
| **總覽排列切換** | 總覽右上角可切換「清單」（直向排列）或「並排」（橫向多欄，視窗自動加寬，一眼看完所有服務）。 |
| **額度通知** | 任一額度已用超過 80% 與 95% 時各發一則系統通知，重置後才會再次通知。 |
| **自動更新** | 啟動後與每日背景檢查 GitHub Releases；有新版時於頂部顯示提示列（亦可至「設定 → 關於」手動檢查），點擊「立即更新」會自動驗證 SHA256 並替換重啟。 |

> **刷新頻率**：背景每 10 分鐘自動更新；開啟視窗時若資料超過 5 分鐘會自動刷新，也隨時支援手動刷新。因 Claude 用量端點以帳號計算限流（同帳號的 CodexBar 或 `/usage` 亦計入），故不建議更頻繁輪詢。

---

## 資料與隱私

- **只讀不寫**：僅讀取 CLI 現有憑證，絕不修改；Token 僅駐留於記憶體，不寫入磁碟或日誌。
- **零遙測**：沒有任何分析或錯誤回報。網路請求僅連向各服務官方網域與 GitHub Releases（檢查更新）；Antigravity 僅連本機 `127.0.0.1`。
- **本機儲存位置**：Windows 為 `%APPDATA%\AiBar\`，macOS 為 `~/Library/Application Support/AIBar/`（macOS 的 OpenRouter API Key 存於 Keychain，無 `secrets.bin`）。

<details>
<summary>查看本機寫入的檔案清單</summary>

| 檔案 | 內容 |
| --- | --- |
| `config.json` | 啟用與排序、顯示方式、視窗位置等偏好設定 |
| `snapshots.json` | 各服務最後一次取得的用量快照（不含 Token 與 Email，帳號僅存雜湊） |
| `secrets.bin` | OpenRouter API Key，以 Windows DPAPI 加密，僅同一 Windows 使用者可解密 |
| `notified.json` | 已發送過的通知紀錄，避免重複提醒 |
| `aibar.log` | 執行日誌（只記狀態碼與耗時，不記 Token 或回應內容），超過 1 MB 自動輪替 |

</details>

---

## 疑難排解

| 狀況 | 處理方式 |
| --- | --- |
| **Claude 顯示「限流中」** | 端點以帳號限流，時間到會自動重試。若同時在其他裝置執行 CodexBar 等工具，可拉長刷新間隔 |
| **顯示「Token 已過期」** | 在終端機執行一次對應的 CLI（`claude`、`codex`），下一次刷新即自動恢復 |
| **Antigravity 顯示「未執行」** | 開啟 Antigravity App，或安裝並登入 `agy` CLI 後即會自動更新；這不算錯誤 |
| **沒有收到通知** | 執行 `aibar.exe --notify-test` 發送測試通知，並確認系統通知設定中未關閉 AIBar |
| **數字與官方頁面不同** | 執行 `aibar.exe --probe claude`（或其他服務 ID）檢視端點回應結構（字串值會自動遮蔽） |

---

## 開發

- **技術棧**：Rust + [Slint](https://slint.dev/)（UI 與系統托盤）、`ureq`（HTTP）、`windows` crate（Win32／WinRT）、`objc2`（AppKit）。平台 API 集中於 `src/platform/`，各服務端點細節集中於 `src/providers/<服務>.rs`。
- **專案文件**：規格書 [`docs/spec.md`](docs/spec.md) · 名詞定義 [`CONTEXT.md`](CONTEXT.md) · 架構決策 [`docs/adr/`](docs/adr/)。
- **驗證指令**：本機執行 `just check`（涵蓋 `cargo fmt --check`、`cargo clippy --all-targets --locked -- -D warnings` 與 `cargo test --locked`）。
- **發布流程**：更新 `Cargo.toml` 的 `version` 並 commit 後，推送對應版本標籤（例如 `git tag -a v0.2.0 -m "v0.2.0"`、`git push origin v0.2.0`），Release workflow 會自動建置並附上各平台安裝檔與檢查碼。

---

## 注意事項與授權

除 OpenRouter 外，AIBar 使用的皆為各服務**非公開**的用量端點，可能隨時改版或不被官方支援，請以低頻率、個人用途使用。本專案與 Anthropic、OpenAI、Google、Command Code、OpenRouter 皆無關聯。

本專案以 [MIT License](LICENSE) 授權。UI 採用 Slint 的 Royalty-free 授權，並依其條款於設定視窗的「關於」頁顯示 Slint 標示。
