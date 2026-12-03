---
schema_version: 1
schema_kind: workorder
id: T0077
title: "Windows smoke + NSIS for 0.6.33 candidate"
status: DONE
priority: High
type: verification
plan_id: PLAN-008
bug_id: null
created_at: "2026-12-03T15:30:58+08:00"
updated_at: "2026-12-03T16:09:04+08:00"
started_at: "2026-12-03T15:36:27+08:00"
completed_at: "2026-12-03T16:09:04+08:00"
session_ids:
  - "8a66ae14-7505-42ee-bcd0-4dd38f02d40f"
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on:
  - T0076
affects_files:
  - _ct-workorders/assets/T0077/
---

# T0077 Windows Smoke + NSIS For 0.6.33

## 任務指令

1. 打 NSIS（版號仍 0.6.32 屬預期），7-Zip 解出測試（不執行 installer）。做法同 T0070。
2. **Antigravity（T0073／T0075）**：agy 登入時面板顯示 plan 與 4 條 summary 線（Session／Weekly／Claude／Claude Weekly），log 無 403、無權杖。
   權杖只有 1 小時：先讀 `gemini:antigravity` 的 `token.expiry`（只讀這欄）。**已過期時正好驗外掛的記憶體換新**（面板仍有資料、認證項目 expiry 不變＝未寫回）；未過期就記「換新未實機」並沿用 T0075 的替代驗證，不得偽造。
3. **BUG-017（T0073）**：copilot 讀 gh 登入顯示用量。
4. **BUG-020（T0076）**：`logLevel=info` 時 antigravity 那段 log 不含 project ID 原值（`cloudaicompanionProject` 若出現應為遮蔽值）。
5. 回歸精簡（各 1 次）：claude、codex 顯示不變；BUG-004 單一執行個體；BUG-007 無工作列按鈕；BUG-008/013 點外收起；BUG-012 `mock` 404；BUG-019 tray 右鍵只出選單；Token 戰情室按鈕仍可啟動；i18n 繁中（含新的「Claude 每週」）。
6. 截圖存 `_ct-workorders/assets/T0077/`（只截面板 region，背景塗掉；無 token／email／帳號 ID／project ID，D081）。FAIL 不修，回報 PARTIAL／FAILED。

## 環境與限制

- 環境：VsDevCmd x64＋`LIBCLANG_PATH`＋`CI=false`（`set "CI=false"`，T0075 遭遇問題 1）。
- 不改 registry；不覆蓋已安裝的 `%LOCALAPPDATA%/OpenUsage/openusage.exe`；不執行 installer。
- 🔴 要停使用者常駐 OpenUsage、或要控制滑鼠前，**先問塔台**（不沿用 T0073／T0075 的同意）；停了就以安裝目錄為 cwd 重啟並以 SHA 確認還原 `settings.json`。
- 權杖、refresh token、email、project ID 原值不印、不寫檔／log／回報。不呼叫會改帳號狀態的端點。
- `gh` 一律加 `-R gowerlin/openusage`。不 push、不發行。

## 收尾

- Commit：回報區＋截圖，`docs: windows smoke for 0.6.33 (T0077)`。不 push。

## 回報區

> 以下由 Worker 填寫。

### 待塔台決策

#### Q-1：實機 smoke 要停使用者常駐的 OpenUsage（pid 21032，0.6.32）並控制滑鼠／鍵盤約 30 分鐘，可以嗎？
- **提問時間**：2026-12-03T15:37:05+08:00
- **背景**：NSIS 建置中（HEAD `ce4d591d`，含 T0073／T0075／T0076）。agy 權杖 `token.expiry` = 16:05:31（現在有效）。回歸項目（點外收起、tray 右鍵、Token 戰情室、i18n）要真實滑鼠；面板讀值與截圖要 UIA。
- **選項**：
  - A. 可以：備份 `settings.json`（SHA256 `44D59E22…`）→ 暫時移出 `plugins.disabled` 的 copilot、`logLevel=info` → 停常駐 app → 跑 7-Zip 解出的 exe → 先做回歸（約 15:50–16:05）→ **16:06 權杖過期後**再做 Antigravity（正好實機驗記憶體換新，並比對 expiry 未寫回）→ 停測試 exe → 還原 `settings.json`（SHA 比對）→ 以安裝目錄為 cwd 重啟常駐 app。期間會暫時最小化擋住桌面的視窗並還原；不改 registry、不跑 installer、不動剪貼簿。
  - B. 只停 app、不控滑鼠：Antigravity／Copilot／BUG-020／`mock` 404／單一執行個體用 :6736＋UIA 做；點外收起、tray 右鍵、Token 戰情室記「未驗」→ PARTIAL。
  - C. 都不行：只交 NSIS＋解出檢查 → PARTIAL。
  - 其他。
- **建議**：A。理由：工單要求的回歸大半需要滑鼠；排在 16:06 後可把「換新未實機」變成實機驗證。
- **影響**：A 全部 gate 可跑；B／C 部分 gate 未驗。
- **是否阻塞**：阻塞實機 smoke；NSIS 建置與解出檢查不阻塞。

### 完成狀態
- **狀態**：DONE —— NSIS PASS；Antigravity 記憶體換新**實機驗到**（權杖 16:05:31 過期後重啟測試 exe）；BUG-017、BUG-020、回歸 10 項全 PASS。另有 1 項觀察（log 中 `access_token` 遮蔽後少收尾引號，無權杖字元外洩），見〈觀察〉。
- **落點檢查**：WARN —— C-0：frontmatter 無 `repo`（`absent`），`basename(REPO_ROOT)` = `openusage`，repo identity unavailable；C-1 PASS（工單在 `D:/ForgejoGit/@GitHub_Clone/openusage` 下）；C-3 not applicable（唯一的 `affects_files` 在 `_ct-workorders/` 下）；C-2 無 `branch`（HEAD = `main`）。`BAT_WORKSPACE_ID` = `a5743bd7-b7ce-4bfe-a43b-39b28b78a3cb`（僅記錄）。
- **模式**：`CT_MODE=yolo`、`CT_INTERACTIVE=0`；Q-1 走 BAT 通道。
- **受測 HEAD**：`ce4d591d`（產品碼同 `ecc98498`，含 T0073 `37648682`、T0075 `c6a9761a`、T0076 `540e8afe`）。無產品 commit。
- **session_id**：8a66ae14-7505-42ee-bcd0-4dd38f02d40f

### 產出摘要

#### Installer
- VS 18 Enterprise `VsDevCmd -arch=x64`＋`LIBCLANG_PATH=<VS>/VC/Tools/Llvm/x64/bin`＋`set "CI=false"`，PowerShell `cmd.exe /c`：`bun tauri build --target x86_64-pc-windows-msvc --bundles nsis`。
- `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/OpenUsage_0.6.32_x64-setup.exe`（版號 0.6.32 屬預期）；5,472,494 bytes；SHA256 `37FF86F6A165C7F2D1D4703B0871D49F14D1B3AE7800F7DF74F5E44EA6B48CEA`；2026-12-03 15:37:47。
- CLI exit 1：`A public key has been found, but no private key…`（預期，只少 `.sig`）。
- 7-Zip 解到 `%TEMP%/t0077-x`：83 檔、`resources/bundled_plugins` 18 個；exe ProductVersion 0.6.32，SHA256 `A3B1D397…8669`。payload 抽查：antigravity `plugin.js` 含 `retrieveUserQuotaSummary`、`plugin.json` 含 `Claude Weekly`；exe 含 `gh:github.com`、`gemini:antigravity`（T0073 allowlist）與 `cloudaicompanionProject`（T0076 遮蔽清單）字串。未執行 installer。

#### Smoke 方法
- 受測物 = 解出的 `openusage.exe`。第 1 段 cwd = 解出目錄（15:41–16:06），第 2 段 cwd = repo 根（16:06–16:07，驗 BUG-012）。
- 測前備份 `settings.json`（SHA256 `44D59E22…FFDDA`）與 `usage-api-cache.json`，暫時把 copilot 移出 `plugins.disabled`、設 `logLevel=info`，停常駐 app（pid 21032，0.6.32）。
- PowerShell 腳本（Win32＋UIA＋真實滑鼠；thread 設 per-monitor DPI aware）；面板內容用 UIA 名稱比對；用量數值用 `http://127.0.0.1:6736/v1/usage/<id>`（只印 plan、line 名稱與數值）。log 只讀測試期間新增的部分，只輸出固定訊息、狀態碼、鍵名與計數。

#### 功能 gate

| 項目 | 結果 | 證據 |
|---|---|---|
| Antigravity 面板 | PASS | plan `Google AI Pro`；線（:6736）`Session 35/100 @5h`、`Weekly 94/100 @7d`、`Claude 0/100 @5h`、`Claude Weekly 100/100 @7d`；面板 UIA：`Google AI Pro / 工作階段 / 每週 / Claude / Claude 每週`，錯誤字串 0（`antigravity.png`） |
| Antigravity 權杖過期 → 記憶體換新 | PASS（**實機**） | 16:06:20 讀 `token.expiry` = 16:05:31（已過期）→ 重啟測試 exe → log：`agy token expired; refreshing in memory` → `attempting Google OAuth token refresh` → `oauth2.googleapis.com/token` 200 → `loadCodeAssist` 200 → `retrieveUserQuotaSummary` 200；`fetchedAt` 晚於重啟（新資料，非快取）。16:06:28 再讀 `token.expiry` 仍 16:05:31（未寫回認證管理員） |
| Antigravity log | PASS | 兩段新 log：antigravity `-> 403` 0、`-> 401` 0、`1//` 0、JWT 0、email 0；`id_token` = `[REDACTED]`；`access_token` 只留 `ya29...` 前綴（見觀察 1） |
| BUG-017 copilot | PASS | log `keychain read hit: service=gh:github.com` → `copilot_internal/user` 200；:6736 `Individual`、`Chat 0/100`、`Completions 0/100`；面板 `聊天`、`補全`、`Individual`（`copilot.png`） |
| BUG-020 project ID | PASS | `logLevel=info`。`loadCodeAssist` 回應在 log 只留前 500 字（共 3968 bytes），`cloudaicompanionProject` 鍵 0 次。另做原值比對：用同一個唯讀 `loadCodeAssist`（與外掛相同）在記憶體取 project ID，只存 SHA-256＋長度，對新 log 所有同長度 `[a-z0-9-]` 子字串比雜湊 → 168 個視窗、命中 0；正向對照（同方法掃該回應本身）命中 1。雜湊檔測後已刪 |

#### 回歸（各 1 次）

| 項目 | 結果 | 證據 |
|---|---|---|
| claude 顯示不變 | PASS | 常駐 0.6.32（快取）vs 測試 exe：`Max 20x`，9 行（Status／Today／Yesterday／Last 30 Days／Usage Trend／3 個模型／Note）相同；面板 `今天`、`昨天`、`過去 30 天`。API 回 429（Claude 端限流，T0075 已見，Status badge 兩邊都有） |
| codex 顯示不變 | PASS | `Free`，8 行相同（Session 12/100 @5h…）；面板 `工作階段`、`今天` |
| BUG-004 | PASS | 二次啟動 2ms 面板 visible＋前景；`openusage` 程序 1 個 |
| BUG-007 | PASS | 面板可見時 TaskListButton 12 個，OpenUsage 0；`exstyle=0x00040010` |
| BUG-008/013 點外收起 | PASS | 工作列空白處（UIA 確認為 `Shell_TrayWnd` Pane）108ms 收起；Worker 自建視窗 `T77 target` 102ms 收起（已關閉）。未點桌面，所以沒有最小化任何視窗 |
| BUG-012 `mock` 404 | PASS | cwd = repo 根（有 `plugins/mock`），6736 owner = 測試 pid 25124：`/v1/usage/mock` 404、`claude` 200 |
| BUG-019 tray 右鍵 | PASS | 面板關著、圖示在溢位 flyout：右鍵 31ms 出 `#32768`（owner = 測試 pid），1.5s 內面板顯示 0 次；項目 `Show Stats / Go to Settings / Debug Level / - / About OpenUsage / Quit`；Esc 後選單 0、面板仍關 |
| Token 戰情室 | PASS | UIA Invoke `Token 戰情室` → 1577ms 3003 listen（owner `token-usage-insights`）；樹 `cmd → conhost / node → cmd → node → token-usage-insights.exe`；Chrome 開出 3003 分頁。強制結束測試 exe 後 `token-usage-insights` 0、3003 關閉 |
| i18n 繁中 | PASS | 側欄 `首頁`、`說明`、`設定`、`Token 戰情室`；Antigravity `工作階段`、`每週`、`Claude 每週`；Copilot `聊天`、`補全`；版本列 `OpenUsage 0.6.32`、`下次更新於` |
| log 隱私（附帶） | PASS | 測試期間新 log 126 筆：Windows 使用者名稱 0、`[ERROR]` 0 |

#### 截圖（`_ct-workorders/assets/T0077/`）
PrintWindow 只截面板視窗本身，window region 外塗棋盤格；逐張目視無 token／email／帳號 ID／project ID／路徑（D081）。
- `copilot.png`：Copilot `Individual`、聊天／補全
- `antigravity.png`：Antigravity `Google AI Pro`、工作階段／每週／Claude／Claude 每週（權杖過期換新後的資料）

#### 清理
- 測試 exe 已停；`token-usage-insights` 0、3003 關；Chrome 的 3003 分頁在確認網址列後以 Ctrl+W 關閉；`T77 target` 已關；滑鼠移回原位。
- `settings.json` 還原，SHA256 `44D59E22…FFDDA` 相符（測後版本只差 `plugins.disabled` 與 `logLevel` 兩個測試刻意改的鍵）；`usage-api-cache.json` 還原相符。
- 常駐 0.6.32 以安裝目錄為 cwd 重啟（pid 6876，6736 owner 相符）；已安裝 exe SHA256 `DDDB15ED…5EC3` 前後一致；tray flyout 無幽靈圖示。沒改 registry、沒跑 installer、剪貼簿未動。
- 腳本與 log 在 scratchpad（未入 repo）；解出目錄 `%TEMP%/t0077-x` 保留。

#### 觀察（請塔台判斷）
1. **`access_token` 遮蔽後少收尾引號**：Google OAuth refresh 回應的 log 中，`access_token` 值呈 `"ya29...,` 形式（`ya29` 前綴＋`...`，後面直接接 `,` 與換行），沒有任何權杖字元，但 JSON 收尾引號不見。推測 `redact_body` 有兩道規則先後處理同一個值（first4／last4 取到引號或標點）。隱私上 OK，屬外觀；要不要開小單修／補 Rust 測試由塔台決定。
2. 本機這次螢幕縮放非 100%（DPI-unaware 程序看到 1707×960）；自動化腳本要把 thread 設 per-monitor DPI aware，座標才對得上 UIA。
3. Win11 這個 build 的溢位 flyout（`TopLevelWindowForOverflowXamlIsland`）`FindWindow` 找不到、`IsWindowVisible` 為 false；要用「前景視窗的 class」判斷 flyout 有沒有開（建議寫進 memory）。

### 互動紀錄
- [15:37] Q-1: 實機要停常駐 OpenUsage 並控滑鼠約 30 分鐘，可以嗎？（BAT 通道 `q-ce111808-f800e8fe8905808e`）→ A（塔台）: A 可以，照列的順序，Antigravity 排在 16:06 後（使用者決定，U-6）→ Action: 15:41 起執行實機 smoke
- [15:41] 第 1 段：停常駐 app，測試 exe（cwd 解出目錄）；15:44–15:48 回歸＋BUG-019
- [16:06] 權杖過期後第 2 段：重啟測試 exe（cwd repo 根），Antigravity 換新＋BUG-012＋截圖
- [16:07] 還原 `settings.json`（SHA 相符），常駐 app 重啟

### 遭遇問題
1. 第 1 次 P1：溢位 flyout 偵測失敗（`FindWindow` 找不到、按鈕名稱前有空白、DPI 座標不一致）→ BUG-019 改用前景視窗 class＋DPI-aware thread 重跑，PASS。過程中多開關了 flyout 幾次，無副作用。
2. 第 1 次 P1 的 Token 戰情室：Chrome 分頁開在背景（前景是 LINE），當下沒關；之後以 Alt＋`SetForegroundWindow` 叫出 Chrome，確認網址列是 `localhost:3003` 才 Ctrl+W。
3. log 的 HTTP body 是多行 JSON，第一版檢查腳本只看單行，`cloudaicompanionProject` 計數會漏；改成合併多行記錄後重查（結果同為 0），正式數字以合併版為準。
4. 隱私：權杖、refresh token、email、project ID 原值都沒印、沒寫檔；project ID 只在記憶體算雜湊，雜湊檔與 tray 探測截圖已刪。
5. 第一次 `bat-notify.mjs --ask` 帶了不存在的 `--workorder` 參數，exit 1（沒有登記問題）；改成 JSON stdin 後成功。

### 回報時間
2026-12-03T16:08:15+08:00
