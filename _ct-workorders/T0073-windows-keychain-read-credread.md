---
schema_version: 1
schema_kind: workorder
id: T0073
title: "Windows keychain read via CredReadW (Antigravity panel)"
status: IN_PROGRESS
priority: High
type: feature
bug_id: BUG-017
created_at: "2026-12-03T14:12:23+08:00"
updated_at: "2026-12-03T14:15:52+08:00"
started_at: "2026-12-03T14:15:52+08:00"
tower_question: open
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on: []
affects_files:
  - src-tauri/src/plugin_engine/host_api.rs
  - src-tauri/src/plugin_engine/
  - src-tauri/Cargo.toml
  - src-tauri/Cargo.lock
  - plugins/antigravity/
  - plugins/copilot/
  - docs/providers/antigravity.md
  - docs/providers/copilot.md
  - README.md
coordination:
  type: DELEGATE
  source:
    project: BMad-Guide
    prefix: ""
    workorder: "_handover-2026-12-03-openusage-windows-keychain"
    task-ref: "Windows 版 ctx.host.keychain.readGenericPassword（CredReadW）"
---

# T0073 Windows Keychain Read Via CredReadW

## 跨專案協調
- **協調類型**：DELEGATE
- **來源**：BMad-Guide 塔台 HANDOVER `D:/ForgejoGit/@Gower_Labs/BMad-Guide/_ct-workorders/_handover-2026-12-03-openusage-windows-keychain.md`（唯讀，不得修改來源 repo）
- **研究依據**：同目錄 `T0621-research-openusage-antigravity-windows.md` 回報區
- **本 repo 回覆稿**：`_ct-workorders/_reply-2026-12-03-openusage-windows-keychain.md`

## 背景

OpenUsage 0.6.32（Windows）Antigravity 面板一直顯示「Start Antigravity or run `agy` and try again.」。
外掛 `plugins/antigravity/plugin.js` 的四條路在 Windows 都被 host 擋：`ls.discover`（`host_api.rs` 約 1411-1421）、
sqlite（約 2996-3072）、keychain（約 2704-2723，`inject_keychain` 非 macOS 丟例外）。
agy 的憑證在 Windows 認證管理員：泛用認證，目標名稱 `gemini:antigravity`（go-keyring 在 Windows 的命名 `service:account`）。
外掛呼叫 `ctx.host.keychain.readGenericPassword("gemini", "antigravity")`，並已處理 `go-keyring-base64:` 前綴與 JSON 權杖格式。

同一個 host API 也是 BUG-017（Copilot 在 Windows 讀不到 gh token）的缺口；D102 使用者決策：「只讀、限定 target」。

呼叫 `keychain.readGenericPassword*` 的外掛（塔台 grep）：antigravity（2 參數）、claude（`readGenericPasswordForCurrentUser` / `readGenericPassword`）、
codex、copilot（`OpenUsage-copilot`、`gh:github.com`）、cursor、factory。寫入 / 刪除 API：claude、codex、copilot、cursor、factory 有呼叫。

## Target 範圍（U-1：A，D118）

- **只讀＋白名單**。Windows 只對下列 target 走 `CredReadW`；不在白名單的 service 在 Windows 維持現在的行為（丟 unsupported 例外，外掛照舊 fallback），
  所以 claude、codex、cursor、factory 在 Windows 的行為**不變**。
  1. agy：`readGenericPassword("gemini", "antigravity")` → target `gemini:antigravity`。
  2. gh（BUG-017）：copilot 的 `readGenericPassword("gh:github.com")`。gh 在 Windows 經 go-keyring 存成 `gh:github.com:<user>`，預設帳號通常是 `gh:github.com:`（空 user）——
     **查 gh CLI 原始碼 / go-keyring 確認實際 target**（回報引用），只讀確認過的固定 target；不得用萬用字元或 `CredEnumerate`。
     多帳號時只讀 gh 的「目前帳號」那一筆所對應的 target（依 gh 原始碼的作法），找不到就照「找不到」處理。
- 白名單寫成 Rust 常數（service／account → target），附測試：白名單內可讀、白名單外仍 unsupported。
- copilot 自己的快取 `OpenUsage-copilot` **不在**白名單（讀寫都維持 unsupported）；確認 copilot 在「gh token 讀成功、快取寫入丟例外」時仍正常顯示，必要時外掛 try/catch。

## 任務指令

1. 🔴 **第一步先驗證（gate）**：在 Windows 用 `CredReadW` 讀 `gemini:antigravity`（只在記憶體），照外掛的 agy 路徑打 Cloud Code `/v1internal:loadCodeAssist`（User-Agent `agy`，endpoint / body 照 `plugins/antigravity/plugin.js`）。
   只記 HTTP 狀態碼。**不是 200 → 停下，回報 BLOCKED**（寫狀態碼與錯誤類型，不寫內容），不繼續實作。理由：外掛對 agy 權杖沒有 refresh 路徑。
2. 實作 Windows 版 `ctx.host.keychain.readGenericPassword(service, account?)`（與 `readGenericPasswordForCurrentUser`，若語意相同）：
   `CredReadW`、`CRED_TYPE_GENERIC`；有 `account` 時目標 `"<service>:<account>"`；回傳 blob 的 UTF-8 文字（必要時處理 UTF-16）。
   目標名稱規則與 Target 範圍以上一段為準；查 Microsoft `CredReadW` / `CREDENTIALW` 文件與 go-keyring Windows 命名，回報引用。
3. 找不到項目（`ERROR_NOT_FOUND`）時的行為與 macOS 一致（外掛照原本 fallback），對照 macOS 分支的實際回傳 / 例外寫法。
4. 寫入 / 刪除類 API 不在範圍：Windows 維持現狀（unsupported）。確認讀取變成可用後，呼叫寫入的外掛不會因「讀成功、寫丟例外」而改變流程（必要時外掛端 try/catch，回報）。
5. 不用 `CredEnumerate`、不列舉其他程式的憑證；權杖不進 log（確認 `host_api.rs` redaction 對新路徑有效，補測試）。
6. 依 AGENTS.md：Windows 專屬程式碼可拆新檔（`host_api.rs` 已超過 400 行，不再加大）；新增依賴先查現有 `windows` / `windows-sys` crate 是否已有 `Win32_Security_Credentials` feature。
7. 單元測試：Windows 測試用假認證項目（例 target `OpenUsage Test:t0073`），測完刪除；**不動**真實的 `gemini:antigravity`、gh 項目。
8. 更新 `docs/providers/antigravity.md`（Windows 來源）、`docs/providers/copilot.md`（BUG-017 Windows 段改為已支援 gh 認證管理員）、README 支援表（如有 Windows 欄）。
9. AGENTS.md「Before Creating Pull Request」：audit 新路徑的 redaction（`host_api.rs` redaction 清單），有缺口補測試。

## 安全與隱私（照 HANDOVER § 5）

- 權杖、認證內容不印、不寫入檔案或 log、不進 commit 與回報；驗證只記狀態碼。
- 測試用假認證項目，測完刪除；不修改、不刪除真實認證項目。
- 不 push、不建 tag、不發行、不送任何東西到外部服務（push / release 由使用者另外決定）。唯一例外：任務指令第 1 步與實機驗收時，外掛本來就會打的 provider API。
- 實機測試要控制滑鼠或停止使用者正在執行的 OpenUsage 前，先問塔台；不改 registry、不覆蓋已安裝的 exe。

## 驗證 Gate

- PASS：`cargo fmt --check`、`cargo test --locked`、`bun run test --run`、`bun run build`
- PASS：第 1 步 `loadCodeAssist` 回 200（只記狀態碼）
- PASS：實機（release exe + `resources/`，cwd `%TEMP%`，照專案記憶的 Windows smoke 做法）：Antigravity 面板出現三條線（Gemini Pro／Gemini Flash／Claude）
- PASS：BUG-017：本機已 `gh auth login` 時 copilot 顯示用量；把 gh target 換成不存在的名稱（單元測試／假項目）時顯示與改動前相同（`Not logged in…`）。實機沒有 gh 登入就寫明未驗，不偽造
- PASS：回歸：claude、codex、cursor、factory 外掛在 Windows 的顯示與行為與改動前相同（白名單外仍 unsupported）
- PASS：log（切 `info`）沒有權杖或使用者路徑

## 回報區

> 以下由 Worker 填寫。

### 待塔台決策

#### Q-1：實機 smoke 要暫停使用者正在執行的 OpenUsage（pid 23864，佔 :6736 與 single-instance），可以嗎？
- 提問時間：2026-12-03T14:25:38+0800
- 選項：[A] 可以：停掉常駐 app → 以 cwd `%TEMP%` 跑 `target/release` exe（附 `resources/`）→ 用 `http://127.0.0.1:6736/v1/usage/<id>` 取 antigravity／copilot／claude／codex／cursor／factory 結果（不控滑鼠）→ 先備份 settings.json（SHA256）、測後還原，並以安裝目錄為 cwd 重啟常駐 app / [B] 不行：實機 gate 記「未驗」，工單以 PARTIAL 收（程式、單元測試、第 1 步 gate 已 PASS） / [C] 其他
- Worker 建議：[A]，因為不需控滑鼠、只走本機 API，影響僅是常駐 app 停 1～2 分鐘；gh 已以 keyring 登入，BUG-017 也能一併實機驗
- 影響範圍：驗證 Gate「實機」「BUG-017」「回歸」「log」四項
- 阻塞：是（實機 gate 起要等答覆；release exe 先在背景建置）

### 完成狀態

### 產出摘要

### 互動紀錄

### 遭遇問題

### 回報時間
