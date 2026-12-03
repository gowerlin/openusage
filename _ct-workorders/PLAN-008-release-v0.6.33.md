---
schema_version: 1
schema_kind: plan
id: PLAN-008
title: v0.6.33 - Windows Antigravity quota, Copilot gh token, log redaction
status: DONE
priority: High
plan_type: release
created_at: "2026-12-03T15:30:58+08:00"
updated_at: "2026-12-03T16:25:16+08:00"
completed_at: "2026-12-03T16:25:16+08:00"
affects_files: []
depends_on:
  - PLAN-007
---

# PLAN-008 v0.6.33 Windows Antigravity Quota, Copilot gh Token, Log Redaction

## 目標（使用者 2026-12-03：「修 BUG-020，然後發行新版」，D127）

發行 `v0.6.33`，內容：
- Windows：Antigravity 面板經 agy 登入顯示額度（T0073 host CredReadW、T0075 hub UA／403 reason／記憶體 refresh／QuotaSummary；BMad-Guide HANDOVER）
- BUG-017：Windows Copilot 讀 gh 登入（T0073）
- BUG-020：host log 遮蔽補 `cloudaicompanionProject`（T0076）

## 工單（串接：前一張 DONE 才派下一張；FAIL 停下問使用者）

| 工單 | 內容 | depends_on |
|---|---|---|
| T0076 | BUG-020 host `redact_body` 補 project ID＋測試 | — |
| T0077 | Windows smoke＋NSIS（0.6.33 候選） | T0076 |
| T0078 | 版號 0.6.32 → 0.6.33、push main、單一 tag、發行、繁中說明 | T0077 |

## 授權範圍

- ✅ `git push origin main`；建立並 push 單一 tag `v0.6.33`；GitHub release（`gh -R gowerlin/openusage`）
- ❌ `git push --tags`／`--follow-tags`／`--mirror`、force-push、移動或刪除既有 tag／release

## 驗收

- Publish run 成功；release `v0.6.33` 為 Latest；`latest.json` 0.6.33 指向 fork
- 使用者安裝 `v0.6.33` 實測 Antigravity、Copilot 後，BUG-017／BUG-020 CLOSED

## 結果（2026-12-03，D131）

- T0076 `540e8afe`、T0077 smoke 全 PASS、T0078 bump `5496fd68`＋tag `v0.6.33`；Publish run `47064405104` success。
- 塔台以 `gh -R gowerlin/openusage` 獨立複驗：非 draft／非 pre、Latest、3 assets、`latest.json` 0.6.33 指向 fork、fork tag 只多 `v0.6.33`。
- 待使用者安裝實測（A-2）→ BUG-017／BUG-020 CLOSED。
