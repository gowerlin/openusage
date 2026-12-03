---
schema_version: 1
schema_kind: bug
id: BUG-017
title: Copilot cannot read the gh token on Windows
status: CLOSED
severity: Medium
created_at: "2026-10-15T17:20:06+08:00"
updated_at: "2026-12-03T16:44:01+08:00"
closed_at: "2026-12-03T16:44:01+08:00"
closed_reason: "fixed; verified by user install of v0.6.33 (A-2, D132)"
related_workorder: T0073
target_version: "after 0.6.31"
affects_files:
  - plugins/copilot/plugin.js
  - src-tauri/src/plugin_engine/host_api.rs
depends_on: []
---

# BUG-017 Copilot Cannot Read The gh Token On Windows

## 問題描述（T0061 Runtime PARTIAL）

Copilot plugin 依序找 editor `apps.json`/`hosts.json` → gh `hosts.yml` → keychain。fork 的 `ctx.host.keychain`（`host_api.rs` `inject_keychain`）只支援 macOS；gh 在 Windows 預設把 token 存在 **Windows Credential Manager**（target `gh:github.com:<user>`），`%LOCALAPPDATA%\github-copilot\` 現為 `auth.db`。結果 Windows 上 Copilot 只顯示 `Not logged in. Run gh auth login first.`，除非手動提供 `pluginDataDir/auth.json`。既有限制，非 T0061 造成。

## 使用者決策（D102）

v0.6.31 發行後另開單：研究上游 / gh 在 Windows 的 token 來源，評估新增「只讀、限定 target（例如 `gh:github.com:*`）」的 Windows Credential Manager host API。安全面設計需先研究再實作。

## 驗收條件

- [x] Windows 已 `gh auth login` 的使用者，Copilot 可取得 token 並顯示用量。（T0073 release exe 實機）
- [x] 只讀、限定 target；不得列舉或讀取其他程式憑證；token 不進 log（redaction）。（白名單、無 CredEnumerate、log 掃描 0）
- [x] 讀不到時明確提示。（`Not logged in…`，既有測試）

## 回報區

### 修復狀態
OPEN（v0.6.31 後，D102）
FIXING（2026-12-03，D118）：併入 T0073（BMad-Guide HANDOVER 的 Windows keychain CredReadW），只讀白名單含 gh target。
FIXED（2026-12-03，D120）：T0073 commit `37648682`；白名單 target `gh:github.com:`（gh 目前帳號，依 cli/cli `config.go`）。release exe 實機：copilot `token loaded from gh CLI keychain`、顯示 Chat／Completions。待發行後使用者安裝實測再 CLOSED。已知不涵蓋：gh 新的 refreshable credential（只有 per-user 一格）→ 照「找不到」處理。
CLOSED（2026-12-03，D132）：使用者安裝 `v0.6.33` 實測 Copilot 顯示用量（A-2：完成）。
