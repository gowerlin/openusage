---
schema_version: 1
schema_kind: workorder
id: T0075
title: "Antigravity agy path: hub User-Agent, 403 reason, token refresh, quota summary"
status: IN_PROGRESS
priority: High
type: bugfix
bug_id: null
created_at: "2026-12-03T15:09:54+08:00"
updated_at: "2026-12-03T15:19:30+08:00"
started_at: "2026-12-03T15:11:17+08:00"
tower_question: open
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

### 產出摘要

### 互動紀錄

### 遭遇問題

### 回報時間
