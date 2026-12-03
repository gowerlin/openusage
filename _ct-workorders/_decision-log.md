# Decision Log

> D000～D116 記在 `_tower-state.md` § 📝 本 Session 決策日誌（建立本檔前的紀錄，不搬移）。本檔從 D117 起。

## 索引

| ID | 日期 | 決策 | 相關工單 |
|----|------|------|---------|
| D134 | 2026-12-03 | U-8：A 現在 push 4 個塔台收尾 commit | — |
| D133 | 2026-12-03 | U-7：A 照 BAT（D176）做公開 repo 去識別化，不改寫歷史 | — |
| D132 | 2026-12-03 | A-2 完成：v0.6.33 安裝實測通過，BUG-017／BUG-020 CLOSED | BUG-017、BUG-020 |
| D131 | 2026-12-03 | 接受 T0078，v0.6.33 發行複驗通過，PLAN-008 DONE | T0078 |
| D130 | 2026-12-03 | 接受 T0077 smoke 全 PASS，派發 T0078 發行 v0.6.33 | T0077、T0078 |
| D129 | 2026-12-03 | U-6：同意 T0077 停常駐 app 並控滑鼠約 30 分鐘 | T0077 |
| D128 | 2026-12-03 | 接受 T0076，BUG-020 FIXED，派發 T0077 | T0076、T0077 |
| D127 | 2026-12-03 | 修 BUG-020 並發行 v0.6.33：PLAN-008（T0076→T0077→T0078） | T0076、T0077、T0078 |
| D126 | 2026-12-03 | 接受 T0075 DONE，HANDOVER 目標達成；登記 BUG-020 | T0075 |
| D125 | 2026-12-03 | U-5：同意 T0075 暫停常駐 OpenUsage 做實機 smoke | T0075 |
| D124 | 2026-12-03 | U-4：T0075 除 UA 修正外，403 訊息、權杖換新、QuotaSummary 一起做 | T0075 |
| D123 | 2026-12-03 | 接受 T0074：根因是 agy UA 被判 UNSUPPORTED_CLIENT，開實作單 T0075 | T0074、T0075 |
| D122 | 2026-12-03 | A-1 完成：使用者已開 agy 更新權杖 | T0074 |
| D121 | 2026-12-03 | U-3：T0074 實驗權杖過期，使用者自己開 agy 更新，不用 refresh token | T0074 |
| D120 | 2026-12-03 | T0073 PARTIAL 收尾為 DONE、BUG-017 FIXED，Antigravity quota 403 開研究單 T0074 | T0073、T0074 |
| D119 | 2026-12-03 | U-2：同意 T0073 暫停常駐 OpenUsage 做實機 smoke | T0073 |
| D118 | 2026-12-03 | U-1：T0073 Windows 認證管理員讀取採只讀白名單（gemini:antigravity＋gh），併解 BUG-017 | T0073 |
| D117 | 2026-12-03 | 受理 BMad-Guide HANDOVER（Windows keychain CredReadW），建 DELEGATE 工單 T0073 | T0073 |

---

## 詳細紀錄（倒序）

### D134 2026-12-03 — U-8：現在 push 4 個塔台收尾 commit

- **背景**：本機 main 領先 origin 4 個 commit（`53569d9b`、`e93cb464`、`55f57754`、`238a5d56`，只含 `_ct-workorders/`）。依 BAT D176 的方式掃描新增行＋commit 訊息：家目錄路徑、帳號名、email、金鑰、內網位址皆 0；`BMad-Guide` 1 筆（公開 repo，依規則保留）。
- **選項**：
  - [A] 現在 push（推薦）
  - [B] 等去識別清理做完再一起 push
  - [放棄] 先不 push
- **決定**：使用者回「U-8：A」（19:32，文字回覆；原生選單被中斷）。
- **影響**：`git push origin main` `5496fd68..238a5d56`，exit 0；未推 tag、未 force。
- **相關工單**：—

### D133 2026-12-03 — U-7：照 BAT（D176）做公開 repo 去識別化

- **背景**：使用者問 push 到 GitHub 的塔台資料是否也去識別化，參考 BAT。BAT 塔台回覆其規則（D176／T0676）：遮家目錄路徑、帳號名、個人 email、客戶／外部專案名、金鑰；保留 session／terminal／workspace／提問 id 與公開 GitHub repo 名；真名與檢查樣式只放 `.private/`（`.gitignore` 擋）；push 前掃描要推的新增行與 commit 訊息；不改寫歷史，一次把目前追蹤檔改成代稱。openusage 掃描：家目錄路徑 27 筆／11 檔（含 `_archive/`、本狀態檔）、帳號名單獨出現 1 筆、email 片段 1 筆；金鑰命中都只是掃描說明裡的前綴字樣；無內網位址、無客戶專案名；`BMad-Guide` 是公開 repo。
- **選項**：
  - [A] 照 BAT 做：規則＋`.private/` 檢查樣式＋push 前掃描；一次改目前追蹤檔；不改寫歷史（推薦）
  - [B] 只防新內容，目前的檔不改
  - [C] 照 A 再改寫 git 歷史（force push，commit SHA 引用失效）
  - [放棄] 先不處理
- **決定**：使用者回「U-7：A」（19:32，文字回覆；原生選單被中斷）。
- **影響**：塔台直接處理（純文字、非產品邏輯）：新增 `_ct-workorders/_local-rules.md` 去識別規則、本機 `.private/deid-patterns.md`、`.gitignore` 加 `/.private/`、目前追蹤檔改代稱。舊 commit 仍看得到原內容（使用者知情接受，同 BAT D176）。取代 D081「帳號名出現在路徑不視為新增外洩」的判斷。
- **相關工單**：—

### D132 2026-12-03 — A-2 完成：v0.6.33 安裝實測通過，BUG-017／BUG-020 CLOSED

- **背景**：D131 後新增 A-2，請使用者安裝 `v0.6.33`，實測 Antigravity（agy 登入）與 Copilot（gh 登入）面板有資料。
- **選項**：
  - [A] 完成
  - [B] 失敗（附說明）／略過
- **決定**：使用者回「A-2：完成」（16:44）。
- **影響**：BUG-017、BUG-020 由 FIXED 改 CLOSED（修正已進交付版 `v0.6.33` 且使用者實測，R-G003）；熱區 BUG 全部 CLOSED。
- **相關工單**：BUG-017、BUG-020、PLAN-008

### D131 2026-12-03 — 接受 T0078，v0.6.33 發行，PLAN-008 DONE

- **背景**：T0078 回 DONE：bump `5496fd68`、annotated tag `v0.6.33`、`git push origin main`（`3ba3f197..5496fd68`）與單一 tag；Publish run `47064405104` success、無 Node 20 annotation；繁中發行說明 body 與 API 一致；push 前隱私掃描 PASS。
- **選項**：
  - [A] 塔台獨立複驗後接受，PLAN-008 DONE，安裝實測交使用者
  - [B] 發現不符時退回
- **決定**：選 A。塔台 `gh -R gowerlin/openusage` 複驗：release 非 draft／非 pre、Latest、3 assets、目標 `5496fd68`；線上 `latest.json` 0.6.33、兩個 Windows 平台網址指向 fork；fork tag 18 → 20 行，只多 `v0.6.33`（與 `^{}`）。
- **影響**：PLAN-008 DONE；A-2（安裝實測）；BUG-017／BUG-020 實測後 CLOSED。本機 T0078 收尾 commit 與塔台 commit 未 push。
- **相關工單**：T0078、PLAN-008

### D130 2026-12-03 — 接受 T0077 smoke 全 PASS，派發 T0078

- **背景**：T0077 回 DONE（`636ef49e`）。NSIS 解出 smoke：Antigravity（Google AI Pro、4 線）、權杖 16:05 過期後記憶體換新實機成功且未寫回、BUG-017 copilot、BUG-020（log 無 project ID，雜湊比對 0 命中）、回歸 10 項（claude／codex／BUG-004／007／008/013／012／019／Token 戰情室／i18n）全 PASS。觀察：`access_token` 遮蔽後的 log 少收尾引號，無權杖字元。
- **選項**：
  - [A] 接受 DONE，觀察 1 不開單，依 D127 派發 T0078
  - [B] 先開單修觀察 1 再發行
- **決定**：選 A。觀察 1 是 log 外觀、無外洩，不值得延後發行；塔台目視截圖無個資。
- **影響**：T0078 派發（push main＋單一 tag `v0.6.33`）。
- **相關工單**：T0077、T0078

### D129 2026-12-03 — U-6：同意 T0077 停常駐 app 並控滑鼠約 30 分鐘

- **背景**：T0077 Q-1（BAT 通道）：smoke 回歸（點外收起、tray 右鍵、Token 戰情室、i18n）需真實滑鼠，要停使用者常駐 OpenUsage 並控制滑鼠鍵盤約 30 分鐘；Antigravity 排在 16:06 agy 權杖過期後，可實機驗記憶體換新。
- **選項**：
  - [A] 可以：停 app＋控滑鼠（推薦）
  - [B] 只停 app、不控滑鼠：滑鼠項目未驗，PARTIAL
  - [C] 都不行：只交 NSIS＋解出檢查，PARTIAL
  - [放棄] 停下等新方向
- **決定**：使用者選 A（選單被中斷後以文字回「U-6：A」）。BAT `--answer` exit 0（`--choice 1`）。
- **影響**：T0077 全部 gate 可跑；使用者約 15:50～16:20 不要動滑鼠；最小化的視窗測完還原。
- **相關工單**：T0077

### D128 2026-12-03 — 接受 T0076，BUG-020 FIXED，派發 T0077

- **背景**：T0076 回 DONE（`540e8afe`，只改 `host_api.rs` +62 行）。`redact_body` 清單加 `cloudaicompanionProject`（字串）；物件形狀用限定 regex 遮 `id`（不把 `id` 放全域清單，避免誤遮 `currentTier.id`）；補 3 個測試。改動前實跑 2 failed、改動後 cargo 176 passed、fmt PASS。
- **選項**：
  - [A] 接受 DONE，依 D127 串接派發 T0077
  - [B] Renew（無缺口，不需要）
- **決定**：選 A。
- **影響**：BUG-020 FIXED（待 v0.6.33 安裝實測 CLOSED）；T0077 派發。
- **相關工單**：T0076、T0077、BUG-020

### D127 2026-12-03 — 修 BUG-020 並發行 v0.6.33（PLAN-008）

- **背景**：使用者：「修 BUG-020，然後發行新版」。待發行內容：T0073（host CredReadW、BUG-017）、T0075（Antigravity agy 路徑）、BUG-020。本機 main 領先 origin 15 個 commit、不落後；`v0.6.33` 不存在。
- **選項**：
  - [A] 沿用「修完 → smoke → 發行」串接：T0076 → T0077 → T0078，版號 0.6.33
  - [B] 修完直接發行，不跑 smoke
- **決定**：選 A（照 PLAN-005～007 的做法）。授權：push main、建立並 push 單一 tag `v0.6.33`、GitHub release；禁止 `--tags`／`--follow-tags`／`--mirror`、force、移動或刪除既有 tag。FAIL 停下問使用者。T0077 停常駐 app 仍要再問使用者。
- **影響**：PLAN-008 IN_PROGRESS；BUG-020 FIXING（T0076）。
- **相關工單**：T0076、T0077、T0078

### D126 2026-12-03 — 接受 T0075，HANDOVER 目標達成，登記 BUG-020

- **背景**：T0075 回 DONE（`c6a9761a`）。UA、A（403 reason）、B（記憶體 refresh）、C（QuotaSummary）全做；vitest 1271、build PASS；Windows release exe 實機 antigravity 200，plan Google AI Pro，4 條線（Session 5h、Weekly 7d、Claude 5h、Claude Weekly 7d）；B 以記憶體 refresh 實測替代（OAuth client 常數與上游 Swift 相同）；copilot／claude／codex 回歸不變。Worker 稽核發現 host `redact_body` 未遮 `cloudaicompanionProject`（既有）。
- **選項**：
  - [A] 接受 DONE；既有 redaction 缺口登記 BUG；外掛錯誤 i18n、Argon Weekly 不開單
  - [B] Renew T0075 一併修 host redaction（超出本單「不改 host」）
- **決定**：選 A（yolo 塔台自主）。T0075 範圍內全 PASS；host 改動另開單較乾淨。i18n 屬跨外掛功能、Argon 無回應證據，依 AGENTS.md 不預做。
- **影響**：T0075 DONE；BUG-020 OPEN（Low）；通知 BMad-Guide 把 HANDOVER 改 RESOLVED（顯示依 U-4 為 summary 線，不是原交接三條線）。發行與安裝實測另行決定。
- **相關工單**：T0075、BUG-020

### D125 2026-12-03 — U-5：同意 T0075 暫停常駐 OpenUsage 做實機 smoke

- **背景**：T0075 Q-1（BAT 通道）：實機 smoke 需停使用者常駐 OpenUsage（佔 :6736 與 single-instance）；程序同 T0073（D119）。工單規定不沿用 T0073 的同意，塔台升級給使用者。
- **選項**：
  - [A] 可以，照 Worker 列的程序（推薦）
  - [B] 不行，實機 gate 記未驗，T0075 以 PARTIAL 收
  - [放棄] 停下等新方向
- **決定**：使用者選 A（U-5：A）。BAT `--answer` exit 0（`--choice 1`），不寫工單答覆行；要求 agy 權杖 16:05 前完成實機。
- **影響**：T0075 可完成實機 gate；常駐 app 短暫中斷。
- **相關工單**：T0075

### D124 2026-12-03 — U-4：T0075 範圍含 403 訊息、權杖換新、QuotaSummary

- **背景**：T0074 根因確定（agy UA）。UA 修正必做；Worker 另列三項殘留：403 被當登入失敗、agy 權杖 1 小時且外掛無 refresh、額度只用 `retrieveUserQuota`（上游已改 summary）。
- **選項**（可複選）：
  - [A] 403 訊息分辨（推薦）
  - [B] agy 權杖過期時在記憶體用 refresh token 換新，不回寫
  - [C] 額度改用 `retrieveUserQuotaSummary`（5h＋weekly）
- **決定**：使用者選 A、B、C（U-4：A、B、C）。塔台加界線：A 在外掛端做、不改 host；B 只用 repo／上游公開的 OAuth client 常數，不得從二進位擷取 secret，做不到就 B 回 PARTIAL；C 對照上游 Swift mapper，LS／資料庫路徑不動。
- **影響**：建 T0075 並派發；Antigravity 顯示由原交接「Gemini Pro／Flash／Claude 三條線」改為 summary 額度線，需告知 BMad-Guide 塔台；實機停常駐 app 需重新取得同意。
- **相關工單**：T0075

### D123 2026-12-03 — 接受 T0074：agy UA 是 403 根因，開 T0075

- **背景**：T0074 研究（`ef44e288`）。12 次實驗：同權杖下 UA `agy` → `loadCodeAssist` 只回 `allowedTiers`＋`UNSUPPORTED_CLIENT`、`retrieveUserQuota` 403；UA `antigravity/hub/2.24.0 (aidev_client; os_type=windows; arch=amd64)` → body `{}` 也 200，有 tier、project、buckets。metadata 與 project 不是關鍵。上游 Swift commit `9e6d3623`／`e1ffa571` 同樣改法。帳號 `paidTier` Google AI Pro。
- **選項**：
  - [A] 接受 DONE，開小實作單只改 agy 路徑 UA＋測試＋實機
  - [B] Renew 再研究（例：逐段拆 UA）
- **決定**：選 A（yolo 塔台自主）。證據足夠且與上游一致；逐段拆 UA 無必要。殘留三項（403 誤顯示成登入、權杖 1 小時無 refresh、額度改 QuotaSummary）是範圍選擇，交使用者 U-4。
- **影響**：T0074 DONE；建 T0075（範圍依 U-4）。
- **相關工單**：T0074、T0075

### D122 2026-12-03 — A-1 完成：使用者已開 agy 更新權杖

- **背景**：D121 後新增 A-1，請使用者開一下 agy，讓 `gemini:antigravity` 的權杖更新，T0074 才能繼續實驗。
- **選項**：
  - [A] 完成
  - [B] 失敗（附說明）／略過
- **決定**：使用者回「A-1：完成」（15:06）。
- **影響**：A-1 移除；T0074 Worker 依 D121 讀到新 expiry 後跑剩下實驗（≤11 次）。
- **相關工單**：T0074

### D121 2026-12-03 — U-3：T0074 實驗權杖過期，使用者開 agy 更新

- **背景**：T0074 Q-1（BAT 通道）：`gemini:antigravity` 的權杖效期 1 小時，14:54 過期；第 1 次實驗（`loadCodeAssist`）回 401，已用 1／12 次。本機沒有 agy 行程，權杖不會自己更新。
- **選項**：
  - [A] 使用者開一下 agy 讓它更新認證項目，Worker 1 小時內跑完剩下實驗（推薦）
  - [B] Worker 用 refresh token 向 Google OAuth 換新權杖（只在記憶體；超出本單範圍）
  - [C] 不再實驗，以原始碼證據結案，根因標推論
  - [放棄] 停下等新方向
- **決定**：使用者選 A（U-3：A）。Worker 只讀 `token.expiry`，每 30 秒檢查、最多等 20 分鐘；等不到照 C 結案。不得使用 refresh token。BAT `--answer` exit 0。
- **影響**：新增 A-1（使用者開 agy）。設計提醒：外掛沒有 refresh 路徑，日後 Antigravity 面板只在 agy 最近 1 小時內執行過時有資料，實作單要把這點寫進文件或另行決定。
- **相關工單**：T0074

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
