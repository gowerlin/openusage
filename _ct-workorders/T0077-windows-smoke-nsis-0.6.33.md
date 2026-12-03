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
tower_question: open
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

### 待塔台決策

#### Q-1：實機 smoke 要停使用者常駐的 OpenUsage（pid 21032，0.6.32）並控制滑鼠／鍵盤約 30 分鐘，可以嗎？
- **提問時間**：2026-12-03T15:37:05+08:00
- **背景**：NSIS 建置中（HEAD `ce4d591d`，含 T0073／T0075／T0076）。agy 權杖 `token.expiry` = 16:05:31（現在有效）。回歸項目（點外收起、tray 右鍵、Token 戰情室、i18n）要真實滑鼠；面板讀值與截圖要 UIA。
- **選項**：
  - A. 可以：備份 `settings.json`（SHA256 `44D59E22…`）→ 暫時移出 `plugins.disabled` 的 copilot、`logLevel=info` → 停常駐 app → 跑 7-Zip 解出的 exe → 先做回歸（約 15:50–16:05）→ **16:06 權杖過期後**再做 Antigravity（正好實機驗記憶體換新，並比對 expiry 未寫回）→ 停測試 exe → 還原 `settings.json`（SHA 比對）→ 以安裝目錄為 cwd 重啟常駐 app。期間會暫時最小化擋住桌面的視窗並還原；不改 registry、不跑 installer、不動剪貼簿。
  - B. 只停 app、不控滑鼠：Antigravity／Copilot／BUG-020／`mock` 404／單一執行個體用 :6736＋UIA 做；點外收起、tray 右鍵、Token 戰情室記「未驗」→ PARTIAL。
  - C. 都不行：只交 NSIS＋解出檢查 → PARTIAL。
  - 其他。
- **建議**：A。理由：工單要求的回歸大半需要滑鼠；排在 16:06 後可把「換新未實機」變成實機驗證。
- **影響**：A 全部 gate 可跑；B／C 部分 gate 未驗。
- **是否阻塞**：阻塞實機 smoke；NSIS 建置與解出檢查不阻塞。

### 完成狀態

### 產出摘要

### 互動紀錄

### 遭遇問題

### 回報時間
