---
schema_version: 1
schema_kind: workorder
id: T0078
title: "Bump version and publish GitHub release v0.6.33"
status: IN_PROGRESS
priority: High
type: release
plan_id: PLAN-008
bug_id: null
created_at: "2026-12-03T15:30:58+08:00"
updated_at: "2026-12-03T16:10:32+08:00"
started_at: "2026-12-03T16:10:32+08:00"
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on:
  - T0077
affects_files:
  - package.json
  - src-tauri/Cargo.toml
  - src-tauri/Cargo.lock
  - src-tauri/tauri.conf.json
---

# T0078 Bump Version And Publish GitHub Release v0.6.33

## 背景

PLAN-008 最後一步，流程同 T0063／T0071（含 push 前隱私掃描、只推單一 tag、Node 24 workflow）。

## 授權範圍（D127：使用者「修 BUG-020，然後發行新版」）

- ✅ 版號 `0.6.32` → `0.6.33`；`git push origin main`；建立並 push **單一** tag `v0.6.33`
- ❌ 嚴禁 `git push --tags`／`--follow-tags`／`--mirror`；不得 force-push、移動／刪除既有 tag 或 release

## 前置條件（不符即 BLOCKED）

- T0076、T0077 `DONE`（smoke 全 PASS）；`git status` 乾淨；main 只 ahead 不 behind；`v0.6.33` tag 本機與遠端皆不存在。

## 任務指令

同 T0063 步驟 1–6（版號 → 0.6.33）。push 前隱私掃描另加：本版新增的工單（T0073–T0077）與截圖不含權杖、refresh token、email、project ID、帳號 ID。

發行重點說明（繁中）：
- **Windows 的 Antigravity 額度**：agy 登入後，面板顯示 5 小時與每週額度（Gemini、Claude 各一組）與方案；權杖過期時自動在記憶體換新（不寫回認證管理員）。訂閱不足等原因不再誤顯示成「請登入」。
- **Windows 的 Copilot**：讀 gh CLI 登入（Windows 認證管理員）即可顯示用量（BUG-017）。
- **隱私**：log 遮蔽補上 Google project ID（BUG-020）。
- 已知限制：Windows 的 Antigravity 只支援 agy 登入（IDE 路徑在 Windows 仍不支援）；認證管理員只讀 agy 與 gh 兩組項目。

## 驗證 Gate

- PASS：Publish run 成功且無 Node 20 annotation；release／assets／`latest.json` 0.6.33（指向 fork）／Latest；fork 無非預期 tag；release body = API body

## 收尾

- 收尾 commit 只在本機，不再 push（塔台處理）。

## 回報區

> 以下由 Worker 填寫。

### 完成狀態

（push 前段落寫於 2026-12-03T16:11:37+08:00，含在 bump commit 內；完成狀態於收尾時補上）

### Landing check

- 結果：WARN（只有 C-0）。
- C-0：frontmatter `repo` = absent → WARN「repo identity unavailable」；`basename(REPO_ROOT)` = `openusage`。
- C-1：PASS（`D:/ForgejoGit/@GitHub_Clone/openusage/_ct-workorders/T0078-release-v0.6.33.md`）。
- C-3：PASS（4 個 `affects_files` 皆存在）。C-2：無 `branch` 欄位（HEAD = `main`）。
- `BAT_WORKSPACE_ID` = `a5743bd7-b7ce-4bfe-a43b-39b28b78a3cb`（僅記錄）；`CT_MODE=yolo`、`CT_INTERACTIVE=0`；`CT_HOME` 未設（非 worktree）。

### 前置條件

| 項目 | 結果 |
|---|---|
| T0073–T0077 | 全部 `status: DONE`；T0077 回報 NSIS、Antigravity（含權杖過期實機換新）、BUG-017、BUG-020、回歸 10 項全 PASS |
| `git status` | 開工時乾淨 |
| `git fetch origin` 後 | `origin/main..HEAD` = 24、`HEAD..origin/main` = 0（只 ahead）；`origin/main` = `3ba3f197` |
| `v0.6.33` tag | 本機 `git tag -l` 與 `git ls-remote --tags origin v0.6.33` 皆空 |
| push URL | `https://github.com/gowerlin/openusage.git` |
| push 前遠端 tag | `git ls-remote --tags origin` 18 行（存 scratchpad 供事後比對） |

### 步驟 1：版號 + README

- `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` → `0.6.33`；`cargo update -p openusage --offline` → `Cargo.lock` `openusage v0.6.32 -> v0.6.33`（只動這一行）。
- README plugin 清單：`plugins/` 18 個 provider（排除 `mock`）全部有 `docs/providers/<id>.md` 連結 → PASS。

### 步驟 2：Push 前隱私掃描（D081）

PASS。範圍：`git diff origin/main` 新增行（含工作區、排除 `*.png`／lock，2313 行）。
- Token（`sk-`、`ghp_`、`gho_`、`github_pat_`、JWT `eyJ…`、`xox?-`、`AKIA`、private key）：0 筆。Google access token（`ya29.` 後接字元）：0 筆；refresh token（`1//` 後接字元）：0 筆。
- 帳號 ID（`org-…`、10 位以上純數字）：0 筆。
- Email：1 筆，為測試假資料 `user@example.com`（`plugins/antigravity/plugin.test.js`）。
- Project ID：`cloudaicompanionProject` 只出現在測試假值 `fake-project-000123`／`fake-project-000456`（`host_api.rs`）與工單內的鍵名說明；T0073–T0077 只記鍵名、列舉值（`free-tier`、`g1-pro-tier`、`standard-tier`、`UNSUPPORTED_CLIENT`）與「有／無」，無原值。
- UUID 命中：`BAT_WORKSPACE_ID`（本機終端工作區 ID）與 T0073–T0077／`_tower-state.md` 的 Claude Code session id；皆非帳號、非秘密（CT 規則允許寫入；先例同 T0054／T0063）。
- 路徑：`C:\Users\…`、`/Users/…`、`/home/…` 實際路徑 0 筆（T0073 只有 `C:\Users\` 這個檢查樣式字串）；`AppData` 0 筆。`gower` 命中：repo 名 `gowerlin` 3 筆；本機路徑 `D:/ForgejoGit/@Gower_Labs/BMad-Guide/…` 2 筆（T0073、T0074 的來源引用，資料夾名，非帳號／權杖／email，見〈遭遇問題〉）。
- 截圖：push 範圍新 PNG 2 張（`_ct-workorders/assets/T0077/antigravity.png`、`copilot.png`）逐張目視：只截面板、背景透明，只有方案名（Google AI Pro／Individual）與百分比、重置倒數，無權杖、email、帳號 ID、project ID。

### 步驟 3：驗證

| Gate | 結果 | 證據 |
|---|---|---|
| `cargo fmt --check` | PASS | exit 0 |
| `bun run test --run` | PASS | 70 files／1271 tests passed |
| `bun run build` | PASS | exit 0（只有 chunk > 500 kB 既有警告與 node `DEP0205` 提示） |
| `cargo test --locked` | PASS | VsDevCmd x64（`Visual Studio\18\Enterprise`）＋`LIBCLANG_PATH`＋`CI=false`：`176 passed; 0 failed` |

### 產出摘要

### 遭遇問題

### 回報時間
