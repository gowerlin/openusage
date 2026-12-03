---
schema_version: 1
schema_kind: workorder
id: T0074
title: "Research: Antigravity retrieveUserQuota 403 on Windows (agy token)"
status: IN_PROGRESS
priority: High
type: research
bug_id: null
created_at: "2026-12-03T14:50:50+08:00"
started_at: "2026-12-03T14:52:24+08:00"
updated_at: "2026-12-03T14:52:24+08:00"
agent: default
intervention_type: context-dependent
worker_question_timeout: 30
renew_count: 0
depends_on:
  - T0073
affects_files: []
coordination:
  type: DELEGATE
  source:
    project: BMad-Guide
    prefix: ""
    workorder: "_handover-2026-12-03-openusage-windows-keychain"
    task-ref: "Antigravity 面板三條線（T0073 剩餘 gate）"
---

# T0074 Research: Antigravity retrieveUserQuota 403 On Windows

## 元資料
- **類型**：research（只讀；產出結論與建議，不改產品碼）
- **互動模式**：yolo → 有問題問塔台（BAT 通道），不問使用者
- **affects_files**：無寫入（只寫本工單回報區；實驗腳本放 Worker scratchpad，收尾刪除）

## 研究目標

T0073 已讓 Windows host 讀到 agy 權杖（`gemini:antigravity`），`loadCodeAssist` 回 200，但 Antigravity 面板仍無資料：
外掛接著呼叫 `retrieveUserQuota` 得到 **403 `PERMISSION_DENIED`／`SUBSCRIPTION_REQUIRED`**。
要釐清：**是外掛送的請求不對（可修），還是這個帳號本身沒有可查的額度（不可修）**；可修的話，最小改法是什麼。

## 已知資訊（T0073 回報區〈遭遇問題〉1）

- `loadCodeAssist` 回應沒有 `currentTier`／`paidTier`／`cloudaicompanionProject`；只有 `allowedTiers`（`standard-tier`，`userDefinedCloudaicompanionProject: true`）
  與 `ineligibleTiers`（`reasonCode: UNSUPPORTED_CLIENT`）。
- 外掛送的 `loadCodeAssist` body 是 `{}`；因沒有 project，`retrieveUserQuota` 不帶 project → 403。
- 推測方向：缺 agy 實際送的 client metadata（`ideType`／`platform`／`pluginType` 等）或 project；也可能是帳號狀態。
- 使用者在 BMad-Guide 端已否決「移植上游 0.8.0（方案 C）」與「Windows `ls.discover`（方案 D）」；本單只研究外掛請求，不做這兩案。

## 調查範圍

1. `plugins/antigravity/plugin.js`：agy 路徑的 `loadCodeAssist`／`retrieveUserQuota` 請求（endpoint、header、body）。
2. 上游 Swift 版（只讀，`git show upstream/main:<path>`，不得 merge）：
   `Sources/OpenUsage/Providers/Antigravity/AntigravityUsageClient.swift`、`AntigravityProvider.swift`、`AntigravityAuthStore.swift`——它們送什麼 body／metadata、project 從哪來。
3. BMad-Guide T0621 回報區（只讀）：`D:/ForgejoGit/@Gower_Labs/BMad-Guide/_ct-workorders/T0621-research-openusage-antigravity-windows.md`（agy 實測、被否決方案）。
4. 公開資料：Google `gemini-cli`（開源）的 Code Assist client（`loadCodeAssist` 的 `metadata`：`ideType`、`platform`、`pluginType`、`duetProject`；onboarding／project 流程），引用來源。
5. 本機 agy（只讀）：安裝目錄的設定檔、可讀的 JS／字串，找它送的 client metadata 與 project 來源；不改 agy 任何檔案、不改 agy 設定。

## 研究指引

- **可以做有限的實驗**：用 `CredReadW` 讀 `gemini:antigravity`（只在記憶體），對 `loadCodeAssist`／`retrieveUserQuota` 換 body（加 metadata、帶 project）各試一次，
  **合計 ≤ 12 次請求**。只記 HTTP 狀態碼、回應的鍵名與 `reasonCode`／`status` 這類非秘密列舉值；不記權杖、email、project ID 原值（寫成「有／無」或遮罩）。
- 🔴 **不得呼叫會改變帳號狀態的 API**（例 `onboardUser`、任何 setCodeAssist／建立 project 的寫入端點）。需要才能驗證時停下問塔台。
- 不改 `plugins/`、`src-tauri/`；不 commit 產品碼。只 commit 本工單檔。
- 結論分清「事實（有證據、引用位置）」與「推論」。

## 互動規則

- yolo：問題走 BAT 通道問塔台（`worker_question_timeout: 30`），不問使用者。
- 實機要停使用者常駐 OpenUsage 時先問塔台（本單預期不需要）。

## 預期產出（寫在回報區）

- 根因判定：A 請求不對（附正確 body／metadata／project 來源與實驗狀態碼）／B 帳號沒有額度可查（附證據）／C 無法判定（缺什麼）。
- A 的話：`plugin.js` 最小改法（片段或 diff 草稿，放回報區，不改檔），以及對 macOS 既有路徑的影響評估。
- 建議下一步：實作工單的範圍與驗收。

## 安全與隱私

- 權杖、email、project ID 原值不印、不寫檔、不進 log／commit／回報。
- 不 push、不發行、不送外部（除上述 ≤12 次 Cloud Code 請求）。

## 回報區

> 以下由 Worker 填寫。

### 完成狀態

### 互動紀錄

### 調查結論

### 建議方向

### 建議下一步

### 遭遇問題

### 回報時間
