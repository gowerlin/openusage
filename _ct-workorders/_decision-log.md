# Decision Log

> D000～D116 記在 `_tower-state.md` § 📝 本 Session 決策日誌（建立本檔前的紀錄，不搬移）。本檔從 D117 起。

## 索引

| ID | 日期 | 決策 | 相關工單 |
|----|------|------|---------|
| D120 | 2026-12-03 | T0073 PARTIAL 收尾為 DONE、BUG-017 FIXED，Antigravity quota 403 開研究單 T0074 | T0073、T0074 |
| D119 | 2026-12-03 | U-2：同意 T0073 暫停常駐 OpenUsage 做實機 smoke | T0073 |
| D118 | 2026-12-03 | U-1：T0073 Windows 認證管理員讀取採只讀白名單（gemini:antigravity＋gh），併解 BUG-017 | T0073 |
| D117 | 2026-12-03 | 受理 BMad-Guide HANDOVER（Windows keychain CredReadW），建 DELEGATE 工單 T0073 | T0073 |

---

## 詳細紀錄（倒序）

### D120 2026-12-03 — T0073 收單：host 部分 DONE，Antigravity quota 403 轉研究單 T0074

- **背景**：T0073 回 PARTIAL（`37648682`）。host 白名單讀取、BUG-017（copilot 實機顯示用量）、四外掛回歸、log 無權杖、單元測試與建置全 PASS；第 1 步 `loadCodeAssist` 200。唯一 FAIL：Antigravity 三條線——`loadCodeAssist` 回應無 `currentTier`／project、`ineligibleTiers` 有 `UNSUPPORTED_CLIENT`，外掛不帶 project 呼叫 `retrieveUserQuota` 得 403 `SUBSCRIPTION_REQUIRED`。
- **選項**：
  - [A] T0073 收尾為 DONE（host 範圍完成），三條線另開研究單查外掛請求 vs. 帳號狀態
  - [B] Renew T0073 直接改外掛（根因未明，可能猜改）
  - [C] 維持 PARTIAL、停下問使用者
- **決定**：選 A（yolo 塔台自主）。理由：FAIL 在外掛協定，不在 T0073 的 host 範圍；根因未明先研究，避免猜改；R-G003 要求裁示後當下收尾。研究單限只讀、≤12 次只記狀態碼的請求、禁止 onboard 等會改帳號狀態的端點。
- **影響**：T0073 DONE；BUG-017 FIXED（待發行後安裝實測 CLOSED）；新增 T0074；BMad-Guide HANDOVER 維持 ACKNOWLEDGED，三條線完成後再通知 RESOLVED。
- **相關工單**：T0073、T0074、BUG-017

### D119 2026-12-03 — U-2：同意 T0073 暫停常駐 OpenUsage 做實機 smoke

- **背景**：T0073 Worker 提問 Q-1（BAT 通道）：實機 smoke 需停使用者常駐 OpenUsage（佔 :6736 與 single-instance）約 1～2 分鐘。第 1 步 `loadCodeAssist` gate 已 PASS，程式與單元測試完成，gh 已登入可一併驗 BUG-017。工單規定停使用者 app 前要先問，塔台升級給使用者。
- **選項**：
  - [A] 可以：停常駐 app → `%TEMP%` 跑 release exe（附 resources/）→ :6736 API 取 6 個外掛結果（不控滑鼠）→ settings.json 備份還原 → 以安裝目錄為 cwd 重啟（推薦）
  - [B] 不行：實機 gate 記未驗，T0073 以 PARTIAL 收
  - [放棄] 停下等新方向
- **決定**：使用者選 A（U-2：A）。BAT `--answer` exit 0（`--choice 1`），不寫工單答覆行。
- **影響**：T0073 可完成實機 gate（三條線、BUG-017、回歸、log）；常駐 app 短暫中斷。
- **相關工單**：T0073

### D118 2026-12-03 — U-1：T0073 target 範圍採只讀白名單 agy＋gh

- **背景**：BMad-Guide HANDOVER 要求 Windows 版 `keychain.readGenericPassword`（CredReadW），未限定 target，且驗收寫「copilot 回歸無變化」。塔台查證 6 個外掛呼叫此 API；copilot 讀 `gh:github.com`，開放後會讀到 gh token（＝BUG-017 的修正）；D102 使用者要求「只讀、限定 target」。
- **選項**：
  - [A] 只讀白名單 `gemini:antigravity`＋gh 的 target，併解 BUG-017，其他外掛在 Windows 照舊 unsupported（推薦）
  - [B] 白名單只有 `gemini:antigravity`，copilot 不變，BUG-017 另開
  - [C] 不限 target（交接原案），5 個外掛都要回歸
  - [放棄] 停下等新方向
- **決定**：使用者選 A（U-1：A）。理由：符合 D102 限定 target；同一個 API 一次解掉 BUG-017；claude／codex／cursor／factory 行為不變，回歸範圍最小。
- **影響**：T0073 加 `bug_id: BUG-017`，copilot 驗收改為「已 `gh auth login` 時顯示用量、未登入時與現在相同」；BUG-017 → FIXING；BMad-Guide 塔台已同意以 U-1 為準。
- **相關工單**：T0073、BUG-017

### D117 2026-12-03 — 受理 BMad-Guide HANDOVER，建 T0073

- **背景**：BMad-Guide 塔台 HANDOVER `_handover-2026-12-03-openusage-windows-keychain`：Windows 上 Antigravity 面板讀不到 agy 憑證；使用者在 BMad-Guide 端選方案 B（CredReadW）。
- **選項**：
  - [A] 受理，建 DELEGATE 工單，前提更正寫進回覆稿
  - [B] 不受理（DECLINED）
- **決定**：選 A。回覆稿 ACKNOWLEDGED，`local_workorder: T0073`；更正前提：呼叫外掛有 6 個、copilot 與 BUG-017 的衝突、D102 限定 target。target 範圍交使用者（U-1）。
- **影響**：新增 T0073、`_reply-2026-12-03-openusage-windows-keychain.md`；BMad-Guide D1036 已接受更正。
- **相關工單**：T0073
