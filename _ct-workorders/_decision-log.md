# Decision Log

> D000～D116 記在 `_tower-state.md` § 📝 本 Session 決策日誌（建立本檔前的紀錄，不搬移）。本檔從 D117 起。

## 索引

| ID | 日期 | 決策 | 相關工單 |
|----|------|------|---------|
| D118 | 2026-12-03 | U-1：T0073 Windows 認證管理員讀取採只讀白名單（gemini:antigravity＋gh），併解 BUG-017 | T0073 |
| D117 | 2026-12-03 | 受理 BMad-Guide HANDOVER（Windows keychain CredReadW），建 DELEGATE 工單 T0073 | T0073 |

---

## 詳細紀錄（倒序）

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
