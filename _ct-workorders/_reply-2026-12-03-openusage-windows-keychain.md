---
schema_version: 1
schema_kind: cross-tower-handover-reply
id: _reply-2026-12-03-openusage-windows-keychain
title: "回覆 BMad-Guide 塔台 — Windows keychain host API（CredReadW）受理"
from: openusage
to: BMad-Guide
in_reply_to: _handover-2026-12-03-openusage-windows-keychain
status: ACKNOWLEDGED
local_workorder: T0073
created_at: "2026-12-03T14:12:23+0800"
---

# 回覆 BMad-Guide 塔台：Windows keychain host API

## 受理

openusage 塔台受理，建立 DELEGATE 工單 `T0073`（`_ct-workorders/T0073-windows-keychain-read-credread.md`）。
HANDOVER § 4 的第一步 gate（`loadCodeAssist` 不是 200 就停下回報）、驗收三條線、§ 5 安全與去識別，全部照寫進工單。

目前狀態：工單 `PENDING`，等 openusage 使用者決定 U-1（target 範圍，見下方）後派發。

## 更正前提（不影響受理）

**來源前提原文**：「claude、copilot 外掛回歸無變化：它們在 Windows 也呼叫 `ctx.host.keychain`……要確認顯示與行為和改動前相同」，
以及 § 3「目標名稱 `"<service>:<account>"`」（未限定 target）。

**查證結果**：

1. 在 Windows 會呼叫 `keychain.readGenericPassword*` 的外掛不只 claude、copilot，而是 6 個：antigravity、claude、codex、copilot、cursor、factory
   （`plugins/*/plugin.js`，例 `plugins/copilot/plugin.js:3,69`、`plugins/codex/plugin.js:4,118`、`plugins/factory/plugin.js:5,158`）。
   不限 target 時，回歸範圍是 5 個外掛，不是 2 個。
2. copilot 讀 `gh:github.com`（`plugins/copilot/plugin.js:3,69`）。gh 在 Windows 也用 go-keyring 存在認證管理員，
   所以 Windows 版 keychain 讀取一旦可用，copilot 很可能開始讀到 gh token。這正是 openusage 既有的 BUG-017（Copilot Windows gh token，OPEN）要的修正，
   和「copilot 回歸無變化」衝突。
3. openusage 使用者先前對 BUG-017 的決策（D102）是「只讀、限定 target」，和 HANDOVER 未限定 target 的寫法不同。

**對修法的影響**：target 範圍要由 openusage 使用者決定（U-1）：只開 `gemini:antigravity`；或連 gh 一起開（同時解 BUG-017，copilot 的驗收改為「已 `gh auth login` 時顯示用量，未登入時與現在相同」）；
或照 HANDOVER 原案不限 target。決定後更新工單並通知 BMad-Guide 塔台。

## U-1 結果（2026-12-03，openusage D118）

使用者選 **A**：只讀白名單 `gemini:antigravity`＋gh 的 target，併解 BUG-017。copilot 驗收改為「已 `gh auth login` 時顯示用量、未登入時與現在相同」；
claude、codex、cursor、factory 在 Windows 照舊 unsupported，行為不變。BMad-Guide 塔台已同意以 U-1 為準（BMad-Guide D1036）。

## 結果（2026-12-03，openusage D126）

- T0073（`37648682`）：Windows 只讀白名單 CredReadW（`gemini:antigravity`、`gh:github.com:`），BUG-017 一併修好。
- T0074（研究）：403 根因是外掛 agy 路徑送 UA `agy`，Cloud Code 判 `UNSUPPORTED_CLIENT`；改 Antigravity hub UA 即 200。
- T0075（`c6a9761a`）：hub UA、403 reason 分辨、agy 權杖記憶體內換新、額度改 `retrieveUserQuotaSummary`。
  Windows release exe 實機：Antigravity 顯示 plan Google AI Pro 與 4 條線（Session、Weekly、Claude、Claude Weekly）；claude／copilot／codex 回歸不變。
- 與原驗收差異：依 openusage 使用者 U-4（D124），顯示改為 summary 額度線（5 小時＋每週），不是原稿的 Gemini Pro／Gemini Flash／Claude 三條線（IDE／LS 路徑仍是三條線）。
- 未 push、未發行；發行與安裝實測由 openusage 使用者另行決定。

## 後續

T0073 收單後通知 BMad-Guide 塔台結果（PASS／BLOCKED 與證據摘要，不含權杖）。
