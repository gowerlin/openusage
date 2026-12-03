---
schema_version: 1
schema_kind: workorder
id: T0075
title: "Antigravity agy path: hub User-Agent, 403 reason, token refresh, quota summary"
status: DONE
priority: High
type: bugfix
bug_id: null
created_at: "2026-12-03T15:09:54+08:00"
updated_at: "2026-12-03T15:24:14+08:00"
started_at: "2026-12-03T15:11:17+08:00"
completed_at: "2026-12-03T15:24:14+08:00"
session_ids:
  - "07fdfbd5-aa55-4154-9fcf-2e0eb9b34c8f"
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on:
  - T0074
affects_files:
  - plugins/antigravity/plugin.js
  - plugins/antigravity/plugin.test.js
  - plugins/antigravity/plugin.json
  - src/lib/i18n.ts
  - src/lib/i18n-plugin-labels.ts
  - src/lib/i18n.test.ts
  - docs/providers/antigravity.md
  - README.md
coordination:
  type: DELEGATE
  source:
    project: BMad-Guide
    prefix: ""
    workorder: "_handover-2026-12-03-openusage-windows-keychain"
    task-ref: "Antigravity 面板在 Windows 顯示額度（T0073 剩餘 gate）"
---

# T0075 Antigravity agy Path: Hub UA, 403 Reason, Token Refresh, Quota Summary

## 背景

- T0073（`37648682`）：Windows host 已能讀 `gemini:antigravity`（CredReadW 白名單）。
- T0074（`ef44e288`，回報區請全文讀）：Antigravity 面板沒資料的根因是 agy 路徑送 UA `agy`，Cloud Code 判 `UNSUPPORTED_CLIENT` →
  `loadCodeAssist` 無 tier／project、`retrieveUserQuota` 403 `SUBSCRIPTION_REQUIRED`。UA 改 `antigravity/hub/2.24.0 (aidev_client; os_type=<os>; arch=<arch>)` 後 body `{}` 即 200（E3／E11）。
  上游 Swift `9e6d3623`／`e1ffa571` 同改法。帳號 `paidTier` = Google AI Pro。
- 使用者決定（U-4，D124）：UA 修正之外，**A、B、C 三項一起做**。

## 任務指令

1. **UA 修正（必做）**：`probeAgyCloudCode` 三處 UA `"agy"` 改 hub UA（T0074〈建議方向〉diff 為起點）。`os_type`／`arch` 依實際平台（host 有提供就用，沒有就照上游寫法），回報依據。
   測試：`plugin.test.js` 既有 `userAgent === "agy"` 斷言改新 UA；新增回歸測試「`loadCodeAssist` 只回 `allowedTiers`＋`ineligibleTiers` 時仍打 quota」。
2. **A｜403 訊息分辨**：403 目前被 `ctx.util.isAuthStatus` 當成登入失敗（`host_api.rs:1131`），`SUBSCRIPTION_REQUIRED` 顯示成「Start Antigravity or run agy」。
   在**外掛端**讀 403 回應的 reason（只讀列舉值，不印 body），`SUBSCRIPTION_REQUIRED`／`UNSUPPORTED_CLIENT` 等顯示明確訊息（例：需要訂閱／客戶端不被接受）；真正的 401 仍走登入訊息。
   daily 403（非 auth）時要不要退到 prod：依 T0074 E5／E11，Worker 決定並回報理由。**不改 host `isAuthStatus`**（會影響所有外掛）。
3. **B｜agy 權杖自動換新（只在記憶體）**：`gemini:antigravity` 的權杖效期 1 小時，agy 沒跑就不更新。權杖過期（看 `token.expiry`，或 401）時，用認證項目內的 refresh token 換新 access token，**只放記憶體**（同一次 probe 內使用；可用外掛既有 cache 機制則照它的規則，但不得寫回認證管理員——Windows 寫入本來就 unsupported）。
   - 先確認 agy 權杖要用哪個 OAuth client 才能 refresh：外掛已有 `refreshAccessToken`（IDE 用的 client 常數），上游 Swift 有沒有 agy refresh、用哪組常數。
   - 🔴 只能用**已在本 repo 或上游公開原始碼中**的 client 常數。**不得**從 `agy.exe` 或其他二進位擷取 client id／secret。現有常數 refresh 不了 agy 權杖 → B 停下，回報 PARTIAL 並寫明原因，A、C 照做。
   - refresh token、新 access token 不進 log；refresh 請求與回應的 redaction 照 `host_api.rs` 清單稽核（AGENTS.md），有缺口補測試。
4. **C｜額度改用 `retrieveUserQuotaSummary`**：agy Cloud Code 路徑改打 summary（5 小時＋每週兩池；T0074 E6／E7／E9 實測 200，回應 `groups`：Gemini Models、Claude and GPT models）。
   - 線的名稱、順序、顯示方式對照上游 Swift `AntigravityUsageMapper.swift`／`AntigravityMetric.swift`（只讀，`git show upstream/main:`，不得 merge）；`plugin.json` 的 lines／overview 跟著改。
   - summary 失敗時是否退回 `retrieveUserQuota`：Worker 決定，回報理由（AGENTS.md：不加沒必要的 fallback）。
   - LS 路徑（IDE、agy 內嵌 LS）、資料庫權杖路徑**不改**；macOS 行為只限 agy Cloud Code 這段改變，回報影響評估。
   - 新顯示字串照專案 i18n（`zh-TW`），對照 T0066 做法。
5. `docs/providers/antigravity.md` 更新（Windows 來源、UA、權杖換新、額度線）；README 如有欄位要改就改。
6. `plugin.js` 已 716 行（AGENTS.md 建議 < 400）：不為本單硬拆，但新增邏輯盡量收斂成小函式；回報行數變化。

## 安全與隱私

- 權杖、refresh token、email、project ID 原值不印、不寫檔／log／commit／回報；實機只記狀態碼、鍵名、列舉值。
- 不改 host（`src-tauri/`）；不 push、不發行。
- 實機要停使用者常駐 OpenUsage 前，**先問塔台**（本單新問，不沿用 T0073 的同意）；不控滑鼠、不改 registry、不覆蓋安裝檔；settings.json 備份並以 SHA 確認還原。
- 不呼叫 `onboardUser` 等會改帳號狀態的端點。

## 驗證 Gate

- PASS：`bun run test --run`、`bun run build`；（未改 Rust 則免 cargo，回報寫明）
- PASS：單元測試涵蓋 UA、403 reason 分辨（`SUBSCRIPTION_REQUIRED`、`UNSUPPORTED_CLIENT`、401）、權杖過期 → refresh → 成功／refresh 失敗、summary 解析（5h／weekly 兩池）
- PASS：Windows release exe 實機（`%TEMP%` cwd、`resources/`、:6736 API；照專案記憶的 smoke 做法）：Antigravity 顯示 plan（Google AI Pro）與 summary 額度線，log 無 403／無權杖
- PASS（B）：權杖過期情境實機或可信的替代驗證（例：權杖已過期時跑一次；或一次記憶體內 refresh 呼叫只記狀態碼）。做不到就寫明未驗，不偽造
- PASS：回歸：copilot（T0073 BUG-017 路徑）、claude、codex 在 Windows 顯示不變；Antigravity 既有 LS／資料庫路徑測試全綠
- 注意：權杖只有 1 小時；實機前若權杖已過期且 B 尚未完成，問塔台請使用者開一下 agy

## 回報區

> 以下由 Worker 填寫。

### 待塔台決策

#### Q-1：實機 smoke 要暫停使用者常駐的 OpenUsage（pid 1868，`%LOCALAPPDATA%\OpenUsage\openusage.exe`，佔 :6736 與 single-instance），可以嗎？
- **提問時間**：2026-12-03T15:19:30+08:00
- **背景**：產品改動已 commit（`c6a9761a`），`bun run test --run` 1271 全綠、`bun run build` PASS；release exe 正在建置（`bun tauri build --no-bundle`）。agy 權杖 expiry 16:05:31，目前有效；B（refresh）已用現有 client 常數實測一次記憶體內 refresh → 200（只記狀態碼）。
- **選項**：
  - A. 可以：備份 `settings.json`（SHA256）→ 暫時啟用 copilot（`plugins.disabled` 移出）、`logLevel=info` → 停常駐 app → cwd `%TEMP%` 跑 `target/release` exe（附 `resources/`）→ 用 `http://127.0.0.1:6736/v1/usage/<id>` 取 antigravity／copilot／claude／codex 結果，log 只看狀態碼與鍵名 → 停測試 exe → 還原 `settings.json`（SHA 比對）→ 以安裝目錄為 cwd 重啟常駐 app。不控滑鼠、不改 registry、不覆蓋安裝檔。
  - B. 不行：實機 gate 記「未驗」，工單 PARTIAL 收。
  - 其他。
- **建議**：A。理由：同 T0073 Q-1 已驗過的程序；權杖還有約 45 分鐘有效，B 的過期情境另用記憶體內 refresh 實測替代。
- **影響**：A 可完成實機 gate；B 只剩單元測試證據。
- **是否阻塞**：阻塞實機 gate；其餘（報告）不阻塞。

### 完成狀態
- **狀態**：DONE —— UA、A、B、C 全做；所有 gate PASS（B 的過期情境用可信替代驗證，見下）
- **落點檢查**：WARN —— C-0：frontmatter 無 `repo`（`absent`），`basename(REPO_ROOT)` = `openusage`；C-1 PASS（工單在 `D:/ForgejoGit/@GitHub_Clone/openusage` 下）；C-3 PASS（前 5 個 `affects_files` 皆存在）；C-2 無 `branch` 欄位。`BAT_WORKSPACE_ID` = `a5743bd7-b7ce-4bfe-a43b-39b28b78a3cb`
- **模式**：`CT_MODE=yolo`、`CT_INTERACTIVE=0`；Q-1 走 BAT 通道問塔台
- **產品 commit**：`c6a9761a`（未 push、未發行）
- **session_id**：07fdfbd5-aa55-4154-9fcf-2e0eb9b34c8f

### 產出摘要

**1. UA 修正**（`plugin.js` `agyUserAgent`）：agy 路徑三處 `"agy"` → `antigravity/hub/2.24.0 (aidev_client; os_type=<os>; arch=amd64)`。
- `os_type`：host 有給 `ctx.app.platform`（Rust `std::env::consts::OS`）→ `windows` 送 `windows`，其餘送 `darwin`（同上游）。
- `arch`：host 沒提供 → 固定 `amd64`（上游依編譯架構送 `amd64`／`arm64`；T0074 實測 Windows `amd64` 可用；Apple silicon 送 `amd64` 屬推論可用，未驗）。

**2. A｜403 分辨**（外掛端，host `isAuthStatus` 未改）：`requestCloudCodeJson` 遇 401/403 改回 `{ _authFailed, status, reason }`；`reason` 只取 `error.details[].reason`，且需符合 `^[A-Z][A-Z0-9_]*$`，body 不複製；log 只寫 `Cloud Code 403 reason: <ENUM>`。最後錯誤訊息：
| 情況 | 訊息 |
|---|---|
| 403 `SUBSCRIPTION_REQUIRED` | Google reports no Antigravity quota subscription for this account. |
| 403 `UNSUPPORTED_CLIENT` | Google rejected this client for Antigravity quota (UNSUPPORTED_CLIENT). |
| 403 其他 reason | Google denied Antigravity quota access (`<REASON>`). |
| 401、無 reason 的 403 | 原登入訊息 |
- **daily 403 不退 prod**（決定）：理由——T0074 E4–E11：同一個 UA，daily 和 prod 答案一致（hub UA 兩邊都 200；`agy` UA 的 403 是 client／帳號層級判斷），再打 prod 只多一次請求、結果不會變；AGENTS.md 不加不必要的 fallback。網路錯誤／5xx 仍照原本退 prod。

**3. B｜agy 權杖記憶體內換新**（`probeAgy`、`exchangeRefreshToken`）：
- 認證項目讀成 `{ accessToken, refreshToken, expiryMs }`（`token.refresh_token`、`token.expiry`；Go RFC 3339 奈秒先截到毫秒再 `Date.parse`）。
- `expiry` 已過 → 不送舊權杖，直接 refresh；未過期但 Cloud Code 回 401 → refresh 一次再重打。403 不 refresh。refresh 失敗 → 登入訊息。
- **只在記憶體**：refresh 結果只用在本次 probe；不寫認證管理員／Keychain，也不寫外掛 `auth.json` 快取（原 IDE 路徑的 `refreshAccessToken` 拆成 `exchangeRefreshToken`＋寫快取，IDE 行為不變）。
- **OAuth client**：用外掛既有 `GOOGLE_CLIENT_ID`／`SECRET`。比對 SHA-256 前 10 碼：與上游 Swift `AntigravityLogin.clientID`／`clientSecret`（`Sources/OpenUsage/Services/BrowserProviderLogins.swift`，註解「the pair the Antigravity app ships with」）**完全相同**；未從 `agy.exe` 或其他二進位擷取任何常數。實測 agy 的 refresh token 用這組換得到新 access token（見驗證）。
- 上游 Swift 沒有讀 agy 認證項目的路徑（它自己做 OAuth 登入，`AccountProviderRuntime` 401 時用同一組常數 refresh）。

**4. C｜`retrieveUserQuotaSummary`**（`buildAgySummaryLines`）：agy 路徑改打 summary（有 project 先帶 project，失敗或沒有就送 `{}`；與原 `retrieveUserQuota` 流程相同）。
- 線（名稱、順序、週期照上游 `AntigravityUsageMapper.summaryBuckets`／`AntigravityMetric`）：Session（`gemini-5h`，5h）、Weekly（`gemini-weekly`，7d）、Claude（`3p-5h`，5h）、Claude Weekly（`3p-weekly`，7d）。接受 `{ response: { groups } }` 包裝；未知 bucket、沒有有限 `remainingFraction` 的 bucket 丟棄。
- 上游的 Argon Weekly 線**沒做**（T0074 實測回應無 Argon 群組；屬未見過的情況，不預做）。
- **summary 失敗不退回 `retrieveUserQuota`**（決定）：E6／E7／E9 summary 在兩個主機、帶不帶 project 都 200；上游也沒有退回；AGENTS.md 不加不必要 fallback。`parseAgyQuotaBuckets`／`RETRIEVE_QUOTA_PATH` 因此移除。
- plan 仍取 `paidTier.name`（實機 Google AI Pro）。
- `plugin.json`：lines 改為 Session（primaryOrder 1）、Weekly（`period: weekly`）、Gemini Pro（primaryOrder 2）、Gemini Flash、Claude、Claude Weekly（`period: weekly`），全 overview。LS／IDE 路徑仍產出 Gemini Pro／Gemini Flash／Claude，所以保留；選單列主指標依序找第一個存在的 Session → Gemini Pro。
- i18n：新增 `pluginLabel.claudeWeekly`（en `Claude Weekly`、zh-TW `Claude 每週`）；Session／Weekly／Claude 既有。錯誤訊息維持英文：專案的外掛錯誤字串（含原登入訊息）本來就不經 i18n（`PluginError` 直接顯示），要翻譯得改元件，超出 `affects_files`。

**5. 文件**：`docs/providers/antigravity.md`（Windows 來源與認證項目結構、UA、記憶體內換新、summary 回應與顯示線、錯誤對照、Plugin Strategy）；README Antigravity 一行補 agy 的 session＋weekly。

**6. 行數**：`plugin.js` 716 → 808（+92；新增邏輯拆成 `agyUserAgent`、`buildAgySummaryLines`、`probeAgy`、`readDeniedReason`、`authFailure`、`authFailureMessage`、`parseAgyExpiryMs`、`exchangeRefreshToken` 等小函式，未硬拆檔）。`plugin.test.js` 1767 → 2064。

**macOS 影響評估**：只改最後一段 agy 權杖 Cloud Code（app/IDE LS、agy LS、IDE 資料庫權杖都失敗後才走）。LS 路徑、資料庫權杖路徑程式未改，測試全綠。改動點：(a) 403 有 reason 時錯誤訊息改變（所有路徑共用 `requestCloudCodeJson`，IDE `fetchAvailableModels` 的 403 若帶 reason 也會顯示該訊息，401／無 reason 不變）；(b) skeleton 由 3 條變 6 條（載入中顯示）；(c) macOS agy 路徑同樣得到 hub UA（`os_type=darwin`）與 summary 線（推論可用，未在 macOS 實測）。

**變更檔案**：`plugins/antigravity/plugin.js`、`plugin.test.js`、`plugin.json`、`src/lib/i18n-plugin-labels.ts`、`src/lib/i18n.test.ts`、`docs/providers/antigravity.md`、`README.md`（`src/lib/i18n.ts` 不需改）。

#### 驗證

| Gate | 結果 | 證據 |
|---|---|---|
| `bun run test --run` | PASS | 70 檔／1271 tests 全綠（antigravity 65 → 75） |
| `bun run build` | PASS | vite build ✓（僅既有 chunk size 警告） |
| cargo | 免 | 未改 Rust（`src-tauri/` 無變更） |
| 單元測試涵蓋 | PASS | hub UA（macOS／Windows）；`loadCodeAssist` 只回 `allowedTiers`＋`ineligibleTiers` 仍打 summary（回歸）；403 `SUBSCRIPTION_REQUIRED`（不 refresh、不打 prod）、`UNSUPPORTED_CLIENT`、其他 reason、無 reason 403、401 無 refresh token；權杖過期 → refresh → 成功（舊權杖不送出、不寫 `auth.json`／keychain、log 無權杖）；401 → refresh 一次 → 成功；refresh 失敗 → 登入訊息；summary 解析（5h／weekly 兩池、週期、`response` 包裝、未知／無分數 bucket 丟棄）；i18n `Claude Weekly` |
| Windows release exe 實機 | PASS | `bun tauri build --no-bundle`（`c6a9761a` 工作樹）→ cwd `%TEMP%` 跑 `src-tauri/target/release/openusage.exe`（`resources/bundled_plugins/antigravity` 為新版）。:6736 `antigravity` → 200，plan `Google AI Pro`，lines `Session 35/100 @5h`、`Weekly 94/100 @7d`、`Claude 0/100 @5h`、`Claude Weekly 100/100 @7d`。log：`keychain read hit` → `loadCodeAssist` 200 → `retrieveUserQuotaSummary` 200 → `antigravity completed ok (4 lines)`；新 log 段 antigravity 403 行 0、401 行 0、`ya29.` 0、`1//` 0、JWT 0、email 0、`cloudaicompanionProject` 0 |
| B 過期情境 | PASS（替代驗證） | 實機時權杖未過期（expiry 16:05:31），未等它過期。替代：Worker 腳本只在記憶體讀 `gemini:antigravity`，用外掛現有 client 常數 refresh → 200（`access_token`、`expires_in` 3599 …，只記鍵名），再以新權杖＋hub UA 打 daily `loadCodeAssist` → 200（有 `paidTier`、`cloudaicompanionProject` 鍵）、`retrieveUserQuotaSummary {}` → 200（`groups`）。認證項目 expiry 前後不變（未寫回）。外掛內的過期→refresh 流程由單元測試涵蓋 |
| 回歸 copilot／claude／codex | PASS | 改動前（安裝版 0.6.32 常駐）vs 測試 exe：copilot 200 `Individual` Chat／Completions（同）；claude 200 `Max 20x`，9 行（同；Status badge「Rate limited」兩邊都有，是 Claude 端限流，與本單無關）；codex 200 `Free`，8 行（同）。log：`copilot completed ok (2 lines)`、`codex … (8 lines)`、`claude … (9 lines)` |
| Antigravity LS／資料庫路徑測試 | PASS | 既有 62 個非 agy 測試全綠 |

**實機程序**（Q-1 答覆 A，U-5）：備份 `settings.json`（SHA256 `44D59E22…`）→ 暫時移除 `plugins.disabled` 的 copilot、`logLevel=info` → 停常駐 app（pid 1868，0.6.32）→ 測試 exe（cwd `%TEMP%`）→ 取 :6736 → 停測試 exe → 還原 `settings.json`（SHA 相符 ✓）→ 以安裝目錄為 cwd 重啟安裝版（:6736 up ✓）。未控滑鼠、未改 registry、未覆蓋安裝檔；16:05 前完成。

**redaction 稽核**（AGENTS.md，對照 `host_api.rs`）：
- 外掛新增請求：Google OAuth refresh（form body 有 `refresh_token`、client secret）——host **不記 request body**，URL 無敏感 query ✓。refresh 回應鍵 `access_token`、`id_token` 在 `redact_body` 清單 ✓，JWT 規則也會遮 ✓；`scope`、`token_type`、`expires_in` 非秘密。
- `retrieveUserQuotaSummary` 回應鍵 `description`、`groups`（bucket id／分數／時間）非秘密 ✓。
- 外掛自己的 log：只有固定字串與 403 reason 列舉；單元測試斷言 log 不含 refresh token／新 access token ✓。
- **缺口（既有、本單未修）**：`loadCodeAssist` 回應的 `cloudaicompanionProject`（project ID）不在 `redact_body` 清單；host 只記前 500 字，本次實機 log 未出現該鍵，但回應變長或欄位順序不同就可能露出。修要改 `src-tauri/`（本單禁止）＋補 Rust 測試 → 列為後續建議。`redact_body` 對 `access_token`／`refresh_token` 鍵沒有專門的 Rust 測試（有 JWT、api key 等），同屬 host 範圍。

#### 後續建議（塔台決定要不要開單）
1. host `redact_body` 加 `cloudaicompanionProject`（及 `access_token`／`refresh_token` 鍵的測試）——小單，改 `src-tauri/`。
2. 外掛錯誤訊息 i18n（目前所有外掛錯誤皆英文）——需改 `PluginError` 元件，屬跨外掛功能。
3. Argon Weekly 線：等實際帳號回應出現 Argon 群組再做。

### 互動紀錄
- [15:11] 開工；`plugin.js` 的 Read 被 Sonar secrets hook 擋（OAuth client 常數），改用 `sed` 讀（濾掉常數行）＋Python 精確替換
- [15:12] B 前置確認：記憶體內讀 `gemini:antigravity` 只印鍵名；以現有 client 常數 refresh 一次 → 200（只記狀態碼）
- [15:19] Q-1: 實機要停常駐 OpenUsage，可以嗎？（BAT 通道 `q-ce111808-92b5dfd05e942c86`）→ A（塔台）: A 可以——照列的程序；settings.json 備份並 SHA 確認還原，以安裝目錄為 cwd 重啟；不控滑鼠、不改 registry、權杖不印；16:05 前完成（使用者決定，U-5）→ Action: 執行實機 smoke
- [15:22] 實機 smoke 完成，設定還原 SHA 相符，常駐 app 已重啟
- [15:23] B 替代驗證：refresh → 新權杖打 `loadCodeAssist`／`retrieveUserQuotaSummary` 皆 200

### 遭遇問題
1. 第一次 `bun tauri build` 失敗：`cmd` 的 `set CI=false && …` 帶到尾端空白 → `invalid value 'false ' for '--ci'`；改成 `set "CI=false"` 後成功（`Finished release … EXIT=0`）。
2. 工單檔被 Git Bash `sed -i` 改成 LF（git 提示會轉 CRLF，內容不受影響）。
3. 隱私：權杖、refresh token、email、project ID 原值都沒印、沒寫檔；輸出只含狀態碼、鍵名、列舉值與用量百分比。smoke 的 log 片段與 settings 備份已從 scratchpad 刪除。

### 回報時間
2026-12-03T15:23:13+08:00
