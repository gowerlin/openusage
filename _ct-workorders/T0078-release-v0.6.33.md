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

### 產出摘要

### 遭遇問題

### 回報時間
