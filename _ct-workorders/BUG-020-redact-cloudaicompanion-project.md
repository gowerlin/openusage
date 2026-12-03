---
schema_version: 1
schema_kind: bug
id: BUG-020
title: Host log redaction misses cloudaicompanionProject (Google project ID)
status: CLOSED
severity: Low
created_at: "2026-12-03T15:24:41+08:00"
updated_at: "2026-12-03T16:44:01+08:00"
closed_at: "2026-12-03T16:44:01+08:00"
closed_reason: "fixed in v0.6.33 (T0076); log check PASS in T0077 smoke; user install verified (A-2, D132)"
related_workorder: T0076
target_version: "0.6.33"
affects_files:
  - src-tauri/src/plugin_engine/host_api.rs
depends_on: []
---

# BUG-020 Host Log Redaction Misses cloudaicompanionProject

## 問題描述（T0075 redaction 稽核發現，既有）

`loadCodeAssist` 回應的 `cloudaicompanionProject`（Google Cloud project ID）不在 `host_api.rs` `redact_body` 的鍵清單。
host 只記回應前 500 字，T0075 實機 log 沒出現該鍵；但回應變長或欄位順序不同時可能露出。
另：`redact_body` 對 `access_token`／`refresh_token` 鍵沒有專門的 Rust 測試（目前靠 JWT、api key 規則間接涵蓋）。

非 T0075 造成（T0075 未改 host）。

## 驗收條件

- [x] `redact_body` 遮蔽 `cloudaicompanionProject`（含巢狀物件形式），補 Rust 測試。
- [x] 補 `access_token`／`refresh_token` 鍵的遮蔽測試。
- [x] 其他外掛的 redaction 測試不退步（`cargo test`）。

## 回報區

### 修復狀態
OPEN（2026-12-03，D126）
FIXING（2026-12-03，D127）：T0076，排入 PLAN-008（v0.6.33）。
FIXED（2026-12-03，D128）：T0076 commit `540e8afe`；字串與物件形狀都遮，`currentTier.id` 不誤遮；補 OAuth token 鍵測試；cargo 176 passed。待 v0.6.33 安裝實測 → CLOSED。
CLOSED（2026-12-03，D132）：已進 `v0.6.33` 交付版；T0077 log 檢查 PASS（project ID 雜湊比對 0 命中）；使用者安裝實測完成（A-2）。
