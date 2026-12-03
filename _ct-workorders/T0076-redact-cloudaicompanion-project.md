---
schema_version: 1
schema_kind: workorder
id: T0076
title: "Redact cloudaicompanionProject in host log body (BUG-020)"
status: IN_PROGRESS
priority: Medium
type: bugfix
plan_id: PLAN-008
bug_id: BUG-020
created_at: "2026-12-03T15:30:58+08:00"
started_at: "2026-12-03T15:33:00+08:00"
updated_at: "2026-12-03T15:33:00+08:00"
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on: []
affects_files:
  - src-tauri/src/plugin_engine/host_api.rs
---

# T0076 Redact cloudaicompanionProject In Host Log Body (BUG-020)

## 背景

T0075 redaction 稽核發現（既有）：`loadCodeAssist` 回應的 `cloudaicompanionProject`（Google Cloud project ID）不在 `host_api.rs` `redact_body`（約 388 行）的鍵清單。
host 只記回應前 500 字，目前 log 沒出現，但回應變長或欄位順序不同時可能露出。`redact_body` 對 `access_token`／`refresh_token` 鍵也沒有專門測試。

## 任務指令

1. `redact_body` 加上 `cloudaicompanionProject`：值是字串時遮蔽；是物件時（`{ "id": "…", "name": "…" }` 這類形狀）至少遮蔽 `id`。照既有清單的寫法，不新造機制。
   查 T0074／T0075 回報區與 `plugins/antigravity/plugin.js` 確認實際形狀（只看鍵名，不需真實值）。
2. 補 Rust 測試：`cloudaicompanionProject`（字串與物件兩種）、`access_token`、`refresh_token`、`id_token` 鍵被遮蔽。
3. 其他 redaction 測試不退步。
4. 不改外掛、不改其他模組。`host_api.rs` 已超過 400 行：只加清單項目與測試，不重構。

## 驗證 Gate

- PASS：`cargo fmt --check`、`cargo test --locked`（VsDevCmd x64＋`LIBCLANG_PATH`，見專案記憶）
- PASS：新測試對改動前的程式會失敗（說明或實跑證明）

## 限制

- 不 push、不發行。測試資料用假值，不用真實 project ID 或權杖。

## 收尾

- 產品 commit：`fix(host): redact cloudaicompanionProject in log bodies (T0076, BUG-020)`；回報區另 commit。不 push。

## 回報區

> 以下由 Worker 填寫。

### 完成狀態

### 產出摘要

### 遭遇問題

### 回報時間
