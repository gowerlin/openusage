# openusage 本地規則

## 公開 repo 去識別化（D133，2026-12-03）

`gowerlin/openusage` 是公開 repo，`_ct-workorders/` 會一起 push。做法參考 BAT 塔台 D176／T0676。

### 範圍

- **要遮**（改成代稱）：
  - 使用者家目錄路徑（`C:\Users\<帳號>`、`/c/Users/…`、`/mnt/c/Users/…`、`home/<帳號>`）→ `<使用者資料夾>`
  - Windows 帳號名單獨出現、個人 email
  - 客戶與外部（非公開）專案名稱 → 「專案A／B／C」，依序往下編；外部測試者名字 → 「外部測試者A」
  - 內網位址、主機名
  - 金鑰與權杖：一律不寫（`BAT_REMOTE_TOKEN` 只記「已設定」）
- **保留**：
  - session id、BAT terminal／workspace／提問 id（隨機值，不含個資）
  - 公開的 GitHub 帳號與 repo 名稱
- 測試與範例路徑用 `C:\Users\demo`、`/Users/tester`。

### 真名與檢查樣式

- 真名對照與 `git grep` 檢查樣式只放本機 `.private/deid-patterns.md`（`.gitignore` 擋 `/.private/`）。
- 公開檔、工單、commit 訊息只寫「依 `.private/` 的檢查樣式」，**不列真名**。
- 新出現的真名加到該檔〈檢查樣式（追加）〉。

### 時機

- 塔台收工、或使用者要求 push 時：
  - 對 `git diff origin/main..main` 的新增行與 `git log --format=%B origin/main..main` 逐條掃描。
  - 每條期望 0 筆；有命中先改成代稱再 push。
- 發行工單的「push 前隱私掃描」也照這份樣式。
- Worker 寫工單回報時不寫家目錄路徑與帳號名，改用 `<使用者資料夾>` 或 `%USERPROFILE%`、`%APPDATA%`、`%LOCALAPPDATA%`。

### 已 push 的舊紀錄

- 不改寫 git 歷史（改寫會讓工單、決策引用的 commit SHA 失效）。
- D133 已一次把當時追蹤的檔改成代稱，之後只防新內容。
- 舊 commit 仍看得到原內容，使用者知情接受。
