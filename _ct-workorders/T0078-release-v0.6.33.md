---
schema_version: 1
schema_kind: workorder
id: T0078
title: "Bump version and publish GitHub release v0.6.33"
status: DONE
priority: High
type: release
plan_id: PLAN-008
bug_id: null
created_at: "2026-12-03T15:30:58+08:00"
updated_at: "2026-12-03T16:24:47+08:00"
started_at: "2026-12-03T16:10:32+08:00"
completed_at: "2026-12-03T16:24:47+08:00"
commit: 5496fd688d1b3624ad18d78f5e35af3b13cf4149
session_ids:
  - "b42f29c7-d8b5-4b4c-97ae-0e79bda6a734"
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

- **狀態**：DONE —— v0.6.33 已發行，驗證 Gate 全 PASS。「Landing check」到「步驟 3」寫於 push 前（2026-12-03T16:11:37+08:00），含在 bump commit 內；「步驟 4」之後寫於 2026-12-03T16:24:14+08:00。
- **session_id**：b42f29c7-d8b5-4b4c-97ae-0e79bda6a734

| 項目 | 值 |
|---|---|
| bump commit | `5496fd688d1b3624ad18d78f5e35af3b13cf4149`（`chore: bump version to 0.6.33`，版本四檔＋本工單） |
| tag | `v0.6.33`（annotated，tag object `1eb3a59762b2f326a96b75c134446750e1c76bf1` → `5496fd68`） |
| Publish run | `47064405104` success（job `144107589324`，08:12:12Z–08:23:31Z，11m19s） |
| Release | https://github.com/gowerlin/openusage/releases/tag/v0.6.33 |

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

### 步驟 4：commit／push／tag

- 精準 `git add` 版本四檔＋本工單 → `git commit` `5496fd68`（開工後工作區沒有其他改動）。
- Commit message 依 T0063 步驟 4 格式 `chore: bump version to 0.6.33`（同 T0054／T0063／T0071 先例，未加工單 id；開工 commit `a1066994` 有工單 id）。
- `git push origin main`：`3ba3f197..5496fd68  main -> main`（fast-forward，含 T0073–T0077、塔台 commit 與開工 commit）。
- `git tag -a v0.6.33 -m v0.6.33 5496fd68`；`git push origin v0.6.33`：`* [new tag] v0.6.33 -> v0.6.33`。**沒有**用 `--tags`／`--follow-tags`／`--mirror`、沒有 force-push、沒有動既有 tag／release。

### 步驟 5：Publish workflow

- `gh run list -R gowerlin/openusage --workflow publish.yml` → run `47064405104`（`v0.6.33`，push）。
- `gh run watch -R gowerlin/openusage 47064405104 --exit-status` → exit 0；`actions/checkout@v7`、`Set up MSVC developer environment`、`Bundle plugins`、`Verify bundled plugins`、`Validate release tag`、`Validate app version matches tag`、`tauri-apps/tauri-action@v0.6.2`、`Verify updater assets uploaded` 全 ✓。
- **Node 20 annotation：無**。`gh api repos/gowerlin/openusage/check-runs/144107589324/annotations` → `[]`；完整 log（2062 行）grep `node.js 20|node20|deprecat` → 2 筆，皆為 crate 名稱 `proc-macro-hack v0.5.20+deprecated`（Downloaded／Compiling），與 Node 無關。
- `swatinem/rust-cache`：`No cache found.`（未命中，所以 11m19s；v0.6.32 命中時 3m54s）。

### 步驟 6：release 驗證

| 項目 | 結果 |
|---|---|
| draft／prerelease | `false`／`false`；publishedAt `2026-12-03T08:22:37Z`；target `5496fd68` |
| assets（3） | `OpenUsage_0.6.33_x64-setup.exe`（5472987 bytes）、`.sig`（420）、`latest.json`（1276） |
| `latest.json` | `"version": "0.6.33"`；`windows-x86_64` 與 `windows-x86_64-nsis` 的 `url` = `https://github.com/gowerlin/openusage/releases/download/v0.6.33/OpenUsage_0.6.33_x64-setup.exe`，都有 signature |
| updater endpoint | `releases/latest/download/latest.json` → `"version": "0.6.33"`，URL 同上 |
| Latest | `gh release list -R gowerlin/openusage`：`v0.6.33 Latest`；`v0.6.32`、`v0.6.31`、`v0.6.31-pre.1`（Pre-release）、`v0.6.30`、`v0.6.29`、`v0.6.27`、`v0.6.26`、`v0.6.25`、`v0.6.25-pre.1`、`v0.6.24` 不變 |
| fork tag 比對 | `git ls-remote --tags origin` push 前（18 行）後 `diff`：只多 `refs/tags/v0.6.33`（`1eb3a597`）、`refs/tags/v0.6.33^{}`（`5496fd68`） |

### 步驟 7：發行說明

- 開工前 release body 為空（tauri-action 預設）。`gh release edit v0.6.33 -R gowerlin/openusage --notes-file <scratchpad>/release-notes-v0.6.33.md`。
- `gh release view --json body` == 檔案（`true`）；`https://api.github.com/repos/gowerlin/openusage/releases/tags/v0.6.33` body == 檔案（`true`，1196 字元，正規化 CRLF），`draft=false`、`prerelease=false`；edit 後仍為 Latest。
- 內容依據：工單〈發行重點說明〉；T0073（CredReadW 讀 `gemini:antigravity`、`gh:github.com:`）、T0075（hub UA、403 reason、記憶體換新、summary 兩池）、T0076（BUG-020）、T0077 實機結果；README 與 `docs/providers/antigravity.md`、`copilot.md` 的 diff。

發行說明全文：

```markdown
本版重點：Windows 上可以看到 Antigravity 額度，Copilot 也能直接讀 gh CLI 的登入（PLAN-008）。

### Windows 新功能
- **Antigravity 額度**：用 agy 登入後，面板顯示 5 小時與每週額度（Gemini、Claude 各一組）與方案（例如 Google AI Pro）（T0073、T0075，[3764868](https://github.com/gowerlin/openusage/commit/376486827d5686a717958827c5c815fa6407e9d4)、[c6a9761](https://github.com/gowerlin/openusage/commit/c6a9761ab29807480181686c603c28fabdf1d813)）
  - 權杖過期時自動在記憶體換新，不寫回 Windows 認證管理員；換新失敗才顯示登入訊息
  - 訂閱不足等原因（403）會顯示明確的說明，不再誤顯示成「請登入」
- **Copilot 用量**：讀 gh CLI 的登入（`gh auth login`，存在 Windows 認證管理員）即可顯示用量，不再顯示「Not logged in」（BUG-017 / T0073，[3764868](https://github.com/gowerlin/openusage/commit/376486827d5686a717958827c5c815fa6407e9d4)）

### 隱私
- 外掛請求的 log 遮蔽補上 Google project ID（`cloudaicompanionProject`），並補上 OAuth 權杖欄位的遮蔽測試（BUG-020 / T0076，[540e8af](https://github.com/gowerlin/openusage/commit/540e8afe8649df867e7b6cea82573993a35de271)）

### 文件
- README 與 Antigravity、Copilot 的 provider 文件補上 Windows 說明（T0073、T0075）

### 已知限制
- Windows 的 Antigravity 只支援 agy 登入；Antigravity IDE 的登入路徑在 Windows 仍不支援
- 只讀 Windows 認證管理員中 agy 與 gh 兩組項目，其他 provider 的認證管理員項目不讀取

**Full Changelog**: [v0.6.32...v0.6.33](https://github.com/gowerlin/openusage/compare/v0.6.32...v0.6.33)
```

### 驗證 Gate

| Gate | 結果 | 證據 |
|---|---|---|
| Publish run 成功且無 Node 20 annotation | PASS | run `47064405104` success；check-run annotations 0 則；log 無 Node 20（`deprecat` 2 筆為 crate 名稱） |
| release／assets／`latest.json` 0.6.33（指向 fork）／Latest | PASS | 非 draft／非 pre；3 assets；version `0.6.33`、URL 指向 `gowerlin/openusage`；`v0.6.33 Latest` |
| fork 無非預期 tag | PASS | tag diff 只多 `v0.6.33` |
| release body = API body | PASS | gh 與 API body 都等於發行說明檔 |

### 產出摘要

- 版號 `0.6.32` → `0.6.33`（四檔），bump commit `5496fd68` 已 push 到 `origin/main`；單一 tag `v0.6.33` 已 push。
- GitHub release v0.6.33（Latest）：NSIS installer、`.sig`、`latest.json`（updater 指向 fork），繁中發行說明已套用。

### 遭遇問題

- 阻塞：無。偏離：無（commit message 依 T0063 指定格式，未加工單 id）。
- 觀察 1：push 範圍內 T0073、T0074 的來源引用含本機路徑 `D:/ForgejoGit/@Gower_Labs/BMad-Guide/…`（資料夾名，不是權杖、email、帳號 ID 或 project ID，不在本單掃描條件內），已隨 main push。若塔台認為資料夾名也應遮蔽，需另開單處理（本單無權改歷史）。
- 觀察 2：rust-cache 未命中，publish 11m19s（前版 3m54s）；不影響結果。
- 沒有停使用者的 OpenUsage、沒有執行 installer、沒有改 registry、沒有碰剪貼簿、沒有控制滑鼠、沒有新截圖。
- 收尾 commit（本段＋metadata）只在本機，**沒有 push**（塔台處理）。
- 後續：BUG-017、BUG-020 已隨 v0.6.33 發行，是否由 `FIXED` 轉 `CLOSED` 由塔台決定。

### 互動紀錄

- 無（全程未向使用者或塔台提問；無塔台補充段落）。

### 回報時間

- 2026-12-03T16:24:14+08:00
