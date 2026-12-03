---
schema_version: 1
schema_kind: workorder
id: T0077
title: "Windows smoke + NSIS for 0.6.33 candidate"
status: IN_PROGRESS
priority: High
type: verification
plan_id: PLAN-008
bug_id: null
created_at: "2026-12-03T15:30:58+08:00"
updated_at: "2026-12-03T15:36:27+08:00"
started_at: "2026-12-03T15:36:27+08:00"
agent: default
intervention_type: fire-and-forget
worker_question_timeout: 30
depends_on:
  - T0076
affects_files:
  - _ct-workorders/assets/T0077/
---

# T0077 Windows Smoke + NSIS For 0.6.33

## 任務指令

1. 打 NSIS（版號仍 0.6.32 屬預期），7-Zip 解出測試（不執行 installer）。做法同 T0070。
2. **Antigravity（T0073／T0075）**：agy 登入時面板顯示 plan 與 4 條 summary 線（Session／Weekly／Claude／Claude Weekly），log 無 403、無權杖。
   權杖只有 1 小時：先讀 `gemini:antigravity` 的 `token.expiry`（只讀這欄）。**已過期時正好驗外掛的記憶體換新**（面板仍有資料、認證項目 expiry 不變＝未寫回）；未過期就記「換新未實機」並沿用 T0075 的替代驗證，不得偽造。
3. **BUG-017（T0073）**：copilot 讀 gh 登入顯示用量。
4. **BUG-020（T0076）**：`logLevel=info` 時 antigravity 那段 log 不含 project ID 原值（`cloudaicompanionProject` 若出現應為遮蔽值）。
5. 回歸精簡（各 1 次）：claude、codex 顯示不變；BUG-004 單一執行個體；BUG-007 無工作列按鈕；BUG-008/013 點外收起；BUG-012 `mock` 404；BUG-019 tray 右鍵只出選單；Token 戰情室按鈕仍可啟動；i18n 繁中（含新的「Claude 每週」）。
6. 截圖存 `_ct-workorders/assets/T0077/`（只截面板 region，背景塗掉；無 token／email／帳號 ID／project ID，D081）。FAIL 不修，回報 PARTIAL／FAILED。

## 環境與限制

- 環境：VsDevCmd x64＋`LIBCLANG_PATH`＋`CI=false`（`set "CI=false"`，T0075 遭遇問題 1）。
- 不改 registry；不覆蓋已安裝的 `%LOCALAPPDATA%/OpenUsage/openusage.exe`；不執行 installer。
- 🔴 要停使用者常駐 OpenUsage、或要控制滑鼠前，**先問塔台**（不沿用 T0073／T0075 的同意）；停了就以安裝目錄為 cwd 重啟並以 SHA 確認還原 `settings.json`。
- 權杖、refresh token、email、project ID 原值不印、不寫檔／log／回報。不呼叫會改帳號狀態的端點。
- `gh` 一律加 `-R gowerlin/openusage`。不 push、不發行。

## 收尾

- Commit：回報區＋截圖，`docs: windows smoke for 0.6.33 (T0077)`。不 push。

## 回報區

> 以下由 Worker 填寫。

### 完成狀態

### 產出摘要

### 互動紀錄

### 遭遇問題

### 回報時間
