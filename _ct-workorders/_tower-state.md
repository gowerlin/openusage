---
schema_kind: tower-state
summary_version: 1
bat_contract: 2
ct_version: "6.5.2"
inbox_features: ["recommended", "dismiss", "multi", "menu"]
updated_at: "2026-12-03T19:33:48+0800"
session: "2026-12-03 19:29 塔台 session（CT v6.5.2）"
next_ids:
  workorder: "T0079"
  decision: "D135"
  bug: "BUG-021"
  plan: "PLAN-009"
  user: "U-9"
  action: "A-3"
todo:
  - "去識別化（D133）已完成；之後每次 push 前依 .private 的檢查樣式掃描"
  - "*archive：T0032–T0072 與已結 BUG／PLAN 已滿 7 天"
  - "觀察：ubuntu-latest 遷移 Ubuntu 26 對 CI 的影響"
---
# 塔台狀態快照 _tower-state.md

## 🌅 起手式（Quick Recovery）
> 最後更新：2026-12-03 14:10 (UTC+8)

### 立即待辦
1. Release：`v0.6.32` 已發行（Publish run `38729631935` success，tag `v0.6.32` → `ef9da8e2`，Latest，無 Node 20 annotation）；assets / `latest.json`（0.6.32，指向 fork）/ 繁中發行說明由塔台獨立複驗；fork tag 只多 `v0.6.32`。
2. BUG-001 ~ BUG-016、BUG-018、BUG-019：使用者安裝測試皆驗收通過，全部 CLOSED。
3. PLAN-001 / PLAN-002 / PLAN-003：全部 DONE；Windows release、i18n 繁中、macaron themes 都已完成驗收。
4. 工單 T0001-T0037：全部 DONE。
5. PLAN-004 DONE（同步上游 tauri-legacy + Windows 修正 BUG-006–012）。待辦：使用者決定 BUG-006–012 於 `v0.6.30` 發行後與 BUG-013–015 一併安裝實測再 CLOSED；BUG-013–015 由 PLAN-005 處理；v0.7.x 移植候選待使用者逐項開單；README 缺 Perplexity / Synthetic（既有，小單候選）。
6. PLAN-005 DONE（v0.6.30），BUG-006–015 CLOSED。
7. PLAN-006 DONE（v0.6.31）。待使用者安裝實測 BUG-016 / BUG-018。
8. PLAN-007 DONE（v0.6.32），使用者實測通過；BUG-016/018/019 CLOSED。**本 session 收工（D116）**。
9. 下次開工待辦：BUG-017（Copilot Windows gh token，需先研究 Credential Manager host API）；`ubuntu-latest` 10/19 遷移 Ubuntu 26（觀察）；`*archive`（T0032 起完成滿 7 天後，約 2026-10-22）。
10. ✅ 2026-12-03：T0040、T0062 依 R-G003 補〈塔台收尾補記〉，PARTIAL → DONE（剩餘已由 T0042–T0044、T0067／T0068 完成）。
11. ✅ 2026-12-03 BMad-Guide HANDOVER（Windows Antigravity）完成：T0073（`37648682`，host CredReadW＋BUG-017）→ T0074（根因 agy UA）→ T0075（`c6a9761a`，UA＋403＋refresh＋summary）；已通知對方 RESOLVED（D126）。未發行、未 push。
12. ✅ PLAN-008 DONE：`v0.6.33` 已發行（run `47064405104`，Latest，D131）；使用者安裝實測通過（A-2），BUG-017／BUG-020 CLOSED（D132）。BUG 全部結案。
13. ✅ 2026-12-03：公開 repo 去識別化（D133，規則見 `_local-rules.md`）；之後每次 push 前依 `.private/` 的檢查樣式掃描。

### 近期完成摘要
- 2026-05-23：Control Tower v5.0.1 首次啟動，建立 `_ct-workorders/` 與本狀態快照。
- 2026-05-23：啟用 PLAN 追蹤並建立 `PLAN-001-windows-port.md`。
- 2026-05-23：PLAN-001 轉為 PLANNED，建立研究工單 `T0001-research-windows-porting.md`。
- 2026-05-23：使用者要求 YOLO 自動拍單，project config 設定 `auto-session: yolo`。
- 2026-05-23：T0001 回報 PARTIAL；Windows porting 建議採 MVP 路徑，先修 build/run/package baseline。
- 2026-05-23：接受 T0001 的 PARTIAL 作為可決策結論，建立 T0002 Windows Rust build baseline。
- 2026-05-23：T0002 首次 BAT terminal 未成功啟動工作，已重新派發。
- 2026-05-23：T0002 完成；Windows `cargo check` baseline 在 VS x64 dev env + `LIBCLANG_PATH` 下通過。
- 2026-05-23：接受 T0002 DONE，建立 T0003 Windows host API MVP。
- 2026-05-24：T0003 完成；Windows host API 對 keychain / ls.discover / sqlite 改為 explicit unsupported / fail loud，驗證通過。
- 2026-05-24：接受 T0003 DONE，建立 T0004 Windows provider path audit。
- 2026-05-24：T0004 完成；Cursor/Windsurf/Perplexity Windows explicit unsupported，Kiro/Gemini 補 Windows path，驗證通過。
- 2026-05-24：接受 T0004 DONE，建立 T0005 Windows packaging / release workflow。
- 2026-05-24：T0005 PARTIAL；Windows NSIS packaging 通過，updater `.sig/latest.json` 待 signing secret / tag release 驗證。
- 2026-05-24：接受 T0005 PARTIAL 的可決策結論，建立 T0006 Windows docs/UI polish。
- 2026-05-24：T0006 完成；建立 T0007 release verification / closeout gate。
- 2026-05-24：T0007 完成；source/local package 可接受，但 public Windows release 仍 BLOCKED，建立 T0008 signed release verification。
- 2026-05-24：T0008 回報 BLOCKED；使用者授權 C 完整 release flow，建立 T0009 fork release flow。
- 2026-05-24：T0009 回報 BLOCKED；fork repo 缺 Tauri signing secrets，且 macOS matrix 也缺 Apple/macOS secrets。
- 2026-05-24：使用者決定改 Windows-only release workflow 並將 updater endpoint 改到 `gowerlin/openusage`，建立 T0010。
- 2026-05-24：T0010 DONE；release workflow 改 Windows-only，updater endpoint 指向 fork；T0009 Renew 仍需 Tauri signing secrets。
- 2026-05-24：使用者回報 Tauri signing secrets 已設定；Renew T0009 重跑 release flow。
- 2026-05-24：使用者回報 Renew T0009 未成功派發；已重新開 BAT terminal 派發 T0009。
- 2026-05-24：T0009 Renew #1 PARTIAL；release preflight 通過、branch/tag 已推送，但 publish workflow 因 `tauri-apps/tauri-action@v1` 不存在而失敗。Branch 已修正為 `@v0.6.2`；下一步需決策 force retag `v0.6.24` 或 bump version。
- 2026-05-24：使用者選 `1` / Option A；Renew T0009 #2，授權 force-update `v0.6.24` 到 `5237715` 並重跑 release verification。
- 2026-05-24：T0009 Renew #2 已派發到 BAT terminal `dd943f217ce44b6e5c6dc62874f1ab06`。
- 2026-05-24：T0009 Renew #2 BLOCKED；tag `v0.6.24` 已指向 `5237715`，但 Actions run `26339904804` 在 updater signing 因 signing secret/password 不匹配或 key 格式錯誤失敗。
- 2026-05-24：使用者要求產生新 Tauri updater key pair 並更新 `tauri.conf.json` updater `pubkey`；Renew T0009 #3。
- 2026-05-24：T0009 Renew #3 已派發到 BAT terminal `8453269e29e12621dc963ebb0941d413`。
- 2026-05-24：T0009 DONE；key rotation、secret update、pubkey commit、tag update、Actions run `26340728709`、release artifact verification 全部通過。
- 2026-05-24：PLAN-001 DONE；Windows public release `v0.6.24` 包含 NSIS setup、`.sig`、`latest.json` Windows entries，artifact URLs 指向 `gowerlin/openusage`。
- 2026-05-24：T0001/T0005/T0008 歷史 PARTIAL/BLOCKED 已做塔台收斂標記為 DONE，dashboard 工單計數可回到全綠。
- 2026-05-24：`.github/workflows/publish.yml` 已將 `uploadUpdaterJson` 改為 `includeUpdaterJson`，移除 Tauri action 非阻塞 warning。
- 2026-05-24：啟用 BUG tracking；建立 BUG-001 與 T0011，處理面板視窗拖曳與位置記憶。
- 2026-05-24：T0011 已派發到 BAT terminal `6d1a48a13c0ef7e465dd3383fa57a92a`。
- 2026-05-24：建立 PLAN-002 i18n support；使用者選擇全 App UI、預設 `en`、內建 `zh-TW`、完整搬移可見 UI 字串，只建 PLAN 不派工單。
- 2026-05-24：T0011 DONE / BUG-001 FIXED；Worker commit `b354778a0fca22c1899a1f9aa17d7dd79bbf018a`，驗證包含 `bun run test --run`、`bun run build`、`cargo fmt --check`、`cargo test`。
- 2026-05-24：建立 BUG-002 與 T0013，處理 Windows 背景 shell / child process 顯示終端視窗問題；已派發到 BAT terminal `8c5bff6fcf9a83db5cd83cf89a5337e0`。
- 2026-05-24：使用者要求開始實作 PLAN-002；PLAN-002 轉為 IN_PROGRESS，建立並派發 T0012 i18n architecture / string inventory research 工單到 BAT terminal `bc1e45aa6dcaa64069c45be205033653`。
- 2026-05-24：T0012 DONE；commit `638754f443b3630da40d33343c657f252b8604cd`；研究建議採本地 typed dictionary，不新增 dependency。已建立並派發 T0014 i18n foundation 工單到 BAT terminal `95918651a3518df58c8ab43daa2540fd`。
- 2026-05-24：T0014 DONE；commit `d95afa6968f5bf3e4bacc788e7cecf636be53b00`；i18n foundation、language persistence、Settings selector、tests/build 通過。已建立並派發 T0015 visible UI string migration 工單到 BAT terminal `d2a41b824dee714f8b67c5c95b2f4ce6`。
- 2026-05-24：T0013 DONE / BUG-002 FIXED；commit `67d5cbc8422a757df314498b29d96d03918affde`；Windows background command helper 使用 `CREATE_NO_WINDOW`，Rust tests/build 通過，packaged visual smoke 未執行。
- 2026-05-24：T0015 DONE；commit `dce07dd1cc7a51c804baee940440c38c9c229a45`；主要可見 UI 字串搬移到 typed i18n resources，provider raw matching semantics 保留，tests/build 通過。
- 2026-05-24：接受 T0015 DONE，建立並派發 T0016 i18n verification closeout 到 BAT terminal `81eadd3470453f59758c7c0c5b52f800`。
- 2026-05-24：T0016 PARTIAL；commit `fc527f76ebf4faf5df2f8b357897af416073fc12`；source/test/build、i18n resource、provider semantics、browser immediate language switch 通過，但純 browser 缺 Tauri internals，無法驗證 reload/app restart persistence。
- 2026-05-24：接受 T0016 PARTIAL，建立並派發 T0017 i18n Tauri runtime persistence smoke 到 BAT terminal `c7f45b4e70a938941de68d1ce2d85b0a`。
- 2026-05-24：建立 PLAN-003 Add macaron pastel theme presets；三個預設主題為粉紅、粉綠、粉藍馬卡龍色系；暫不派工單。
- 2026-05-24：使用者要求 PLAN-002 完成後自動 YOLO 進行 PLAN-003；已預建 T0018，待 PLAN-002 DONE 後直接派發。
- 2026-05-24：T0017 DONE；commit `5652730d1c062ede94a659917274324ef14dbfbb`；Tauri runtime language persistence smoke 通過，PLAN-002 收斂為 DONE。
- 2026-05-24：依 D035 自動 YOLO 進行 PLAN-003；T0018 theme architecture / token inventory 已派發到 BAT terminal `7b14c686b9ebf9dfcc454c0e086d9e1e`。
- 2026-05-24：T0018 DONE；commit `1520616c1e44714591a83abe7acc9989cbc1ff24`；研究建議採方案 A 延伸既有 `ThemeMode`，新增三個 light-only macaron root classes，不新增 theme editor。
- 2026-05-24：接受 T0018 DONE，建立並派發 T0019 Implement macaron theme presets 到 BAT terminal `c3a3ba572226ccaaff3ccd5aab7d6bb5`。
- 2026-05-24：T0019 DONE；commit `a9dc8fb82eafb2b40a4887c105d0dba82406425c`；三個 macaron theme presets、Settings selector、i18n labels、focused tests/build 已完成，visual screenshots 留給 T0020。
- 2026-05-24：接受 T0019 DONE，建立並派發 T0020 Theme visual verification closeout 到 BAT terminal `384e603eb27165270d62dc82d269c9ae`。
- 2026-05-24：T0020 PARTIAL；commit `8fb84e04c31bfc12ab245a00372868a4f9c13628`；browser visual smoke / screenshots 通過，compact theme selector overlap 已修復，但 Tauri runtime theme persistence 未驗證。
- 2026-05-24：接受 T0020 PARTIAL，建立並派發 T0021 Theme Tauri runtime persistence smoke 到 BAT terminal `79264ba994057240b1e0bf4a5b3f22c7`。
- 2026-05-24：T0021 DONE；Tauri runtime guard 通過，`macaron-pink` / `macaron-green` / `macaron-blue` reload persistence 通過，PLAN-003 收斂為 DONE。
- 2026-05-24：使用者回報安裝測試 i18n 繁體中文全部正常；T0016 由 PARTIAL 收斂為 DONE。
- 2026-05-24：使用者回報安裝測試 Theme 切換全部正常；T0020 由 PARTIAL 收斂為 DONE。
- 2026-05-24：使用者回報 BUG-001 安裝版驗收失敗：拖曳區無法拖曳、透明 padding 仍攔截滑鼠事件。
- 2026-05-24：T0022 DONE / BUG-001 轉 VERIFY；補 `core:window:allow-start-dragging`、Tauri drag region、Windows hit-test mask；source/tests/local NSIS package PASS，等待使用者安裝版滑鼠實機驗收。
- 2026-05-24：使用者補充 BUG-001 實際缺口為 native 不規則去背視窗；T0022 升級為 Windows `SetWindowRgn` panel/arrow region mask 並關閉 native undecorated shadow，local NSIS package PASS。
- 2026-05-24：建立 BUG-003 / T0023；System Tray icon 改用 desktop icon set 的 `icons/32x32.png` 並關閉 template mode，local NSIS package PASS，等待使用者安裝版視覺驗收。
- 2026-05-24：使用者回報 BUG-003 新安裝版啟動瞬間有青綠色 desktop icon，隨後變黑；T0024 修正 Windows 前端不再覆寫 Rust 初始 desktop tray icon，local NSIS package PASS。
- 2026-05-24：使用者確認 BUG-003 System Tray icon 正確，BUG-003 CLOSED；BUG-001 不規則透明視窗遮罩有效，但某些狀態會出現 Windows native title bar / controls。
- 2026-05-24：T0025 DONE；Windows panel 在 init/show、`SetWindowRgn` 前、cursor passthrough 切換後都強制清除 native title bar / frame style bits，local NSIS package PASS。
- 2026-05-24：T0025 安裝版驗收 FAIL，使用者截圖顯示完整 native title bar 仍會出現；T0026 改為可見期間 mask thread 每 33ms 檢查並清除 async 寫回的 title / frame style bits，local NSIS package PASS。
- 2026-05-24：T0026 安裝版驗收 FAIL，使用者補充 native title bar 似乎在 Active / Focus 後、離開 focus 時出現；T0027 停用 DWM non-client rendering / paint，local NSIS package PASS。
- 2026-05-24：T0027 安裝版驗收 FAIL，使用者回報仍一樣；T0028 新增 Windows-only `panel-window-trace.log`，記錄 focus/blur、HWND style/exstyle、DWM attribute、window/client/frame bounds 與 region / cursor passthrough 狀態，local NSIS package PASS。
- 2026-05-24：T0028 trace 回收；實際 trace path 為 `<使用者資料夾>\AppData\Roaming\com.sunstory.openusage\logs\panel-window-trace.log`，root cause 為 Tauri / Tao state transition 寫回 `WS_CAPTION` / frame bits；T0029 在 show/focus/hide/window event 後同步 enforce chrome，local NSIS package PASS。
- 2026-05-24：T0029 安裝版仍在面板 deactive 後顯示 native title bar；T0030 trace 追到 `set_ignore_cursor_events(...)` 是 style 回寫來源之一，已移除 cursor-ignore toggle 並改用精準 `SetWindowRgn` region，local NSIS package PASS。
- 2026-05-24：T0030 安裝版仍有其他 native title bar 出現途徑；T0031 改採 Windows native subclass，於 message 層攔截 standard frame calculation / activation / paint / style changing，local NSIS package PASS。
- 2026-05-24：使用者回報 T0031 安裝版「解決了」；BUG-001 CLOSED。
- 2026-05-24：使用者回報 BUG-002 / BUG-003 也都驗收通過；BUG-002 CLOSED、BUG-003 維持 CLOSED。
- 2026-05-24：修正正式 release 流程，將版本 bump 到 `0.6.25`，清理錯誤 `0.6.25` / 舊 `v0.6.25` tag，重建 `v0.6.25`；Publish run `26360375391` 成功，release assets 與 `latest.json` 驗證通過。
- 2026-12-03 14:10：塔台開工（CT v6.5.2），塔台 session `eeb872fe-7bc8-4e18-b08d-3eeb989d978f`；狀態檔補上契約 v2 frontmatter，環境快照超過 7 天重掃。
- 2026-12-03 19:29：塔台開工（CT v6.5.2，Fast Path），塔台 session `6655843e-e279-4ade-b43a-41bd6966f1f7`；BAT 分頁宣告 exit 0、契約 v2、hooks ok。

### 快速連結
- Bug Tracker → [_bug-tracker.md]
- Backlog → [_backlog.md]
- Decision Log → [_decision-log.md]
- Learnings → [_learnings.md]

---

## 📦 基本資訊

| 欄位 | 內容 |
|------|------|
| **專案** | openusage |
| **目前里程碑** | 未設定 |
| **塔台版本** | Control Tower v6.5.2 |

---

## 🔢 編號追蹤

| 類型 | 最大編號 |
|------|---------|
| 工單 | T0078 |
| BUG | BUG-020 |
| PLAN | PLAN-008 |
| 決策 | D132 |
| 待你決定（最大編號） | U-6 |
| 待你執行（最大編號） | A-2 |

只記用過的最大編號；未決清單只在 frontmatter（〈契約 v2 欄位〉）

---

## 📊 進度快照

| Story | 工單 | 狀態 | 卡點 | 下一步 |
|-------|------|------|------|--------|
| Project baseline | - | 🚫 DROPPED | 無 | D061 決定不建立 |
| Windows version port | PLAN-001 | ✅ DONE | 無 | 可選 CI warning cleanup |
| Windows porting research | T0001 | ✅ DONE | 歷史 `libclang` blocker 已由後續工單解除 | 無 |
| Windows Rust build baseline | T0002 | ✅ DONE | 無 | 建議 T0003 |
| Windows host API MVP | T0003 | ✅ DONE | 無 | 建議 T0004 |
| Windows provider path audit | T0004 | ✅ DONE | 無 | 建議 T0005 |
| Windows packaging release workflow | T0005 | ✅ DONE | release artifacts 已由 T0009 驗證 | 無 |
| Windows docs UI polish | T0006 | ✅ DONE | 無 | 已衍生 T0007 |
| Windows release verification closeout | T0007 | ✅ DONE | release gate 已由 T0009 通過 | 無 |
| Signed Windows release verification | T0008 | ✅ DONE | release gate 已由 T0009 通過 | 無 |
| Fork release flow | T0009 | ✅ DONE | 無 | release `v0.6.24` / `v0.6.25` verified |
| Windows-only release config | T0010 | ✅ DONE | 無 | 已納入 T0009 release |
| Panel draggable position persistence | BUG-001 / T0011 / T0022 / T0025 / T0026 / T0027 / T0028 / T0029 / T0030 / T0031 | ✅ CLOSED | 無 | 使用者安裝測試確認 T0031 解決 native title bar / deactive 問題 |
| System tray icon | BUG-003 / T0023 / T0024 | ✅ CLOSED | 無 | 使用者安裝測試確認 tray icon 正確 |
| i18n support with Traditional Chinese locale | PLAN-002 / T0016 / T0017 | ✅ DONE | 無 | runtime persistence + user install test verified |
| Macaron theme presets | PLAN-003 / T0020 / T0021 | ✅ DONE | 無 | visual smoke + runtime persistence + user install test verified |
| Background shell window visibility | BUG-002 / T0013 | ✅ CLOSED | 無 | 使用者安裝測試確認背景 shell 不再顯示終端視窗 |
| Single app instance | BUG-004 / T0032 | ✅ CLOSED | 無 | 使用者安裝 `v0.6.26` 實測通過 |
| About / Help links to fork | BUG-005 / T0035 | ✅ CLOSED | 無 | 使用者 `v0.6.27` 實測通過 |
| In-app changelog source | BUG-005 / T0034 | ✅ CLOSED | 無 | 使用者 `v0.6.27` 實測通過 |
| Upstream sync research | PLAN-004 / T0037 | ✅ DONE | 無 | 方案 A 已核准 |
| Merge tauri-legacy + i18n | PLAN-004 / T0038 | ✅ DONE | 無 | 本機 main，未 push |
| Devin Windows behavior | PLAN-004 / T0039 | ✅ DONE | 無 | 本機 main，未 push |
| Windows smoke + NSIS 0.6.29 | PLAN-004 / T0040 | ✅ DONE | 無 | 剩餘由 T0042–T0044 完成（R-G003 收尾 2026-12-03） |
| ccusage runner Windows | BUG-006 / T0042 | ✅ DONE | 無 | BUG-006 FIXED |
| Panel taskbar + blur hide | BUG-007/008 / T0043 | ✅ DONE | 無 | BUG-007/008 FIXED |
| Windows path redaction | BUG-009 / T0045 | ✅ DONE | 無 | BUG-009 FIXED（剩餘併 T0046） |
| ccusage Windows robustness | BUG-010 / T0046 | ✅ DONE | 無 | BUG-010 FIXED；BUG-009 剩餘完成 |
| no_runner hint + tooltip + devin docs | BUG-011 / T0047 | ✅ DONE | 無 | BUG-011 FIXED（文案改短併 T0048） |
| Split panel_blur.rs + 提示文案改短 | T0048 | ✅ DONE | 無 | panel.rs 401 行 |
| cwd plugins debug-only | BUG-012 / T0049 | ✅ DONE | 無 | BUG-012 FIXED |
| Windows re-smoke 0.6.29 | PLAN-004 / T0044 | ✅ DONE | 無 | 26 項 PASS |
| Release v0.6.29 | PLAN-004 / T0041 | ✅ DONE | 無 | run `38695730149`；Latest |
| Metric value truncation | BUG-014 / T0050 | ✅ DONE | 無 | BUG-014 FIXED |
| Panel within work area | BUG-015 / T0051 | ✅ DONE | 無 | BUG-015 FIXED |
| Blur on WM_NCACTIVATE(0) | BUG-013 / T0052 | ✅ DONE | 無 | BUG-013 FIXED |
| Windows smoke 0.6.30 | PLAN-005 / T0053 | ✅ DONE | 無 | 全 PASS |
| Release v0.6.30 | PLAN-005 / T0054 | ✅ DONE | 無 | run `38703798990`；Latest |
| Panel refit after drag | BUG-016 / T0055 | ✅ DONE | 無 | BUG-016 FIXED |
| README + CI Node 24 | T0056 | ✅ DONE | 無 | CI 由 T0064 pre-release 驗證 |
| Port: Codex link | T0057 | ✅ DONE | 無 | 上游 `1c371767` |
| Port: Grok weekly | T0058 | ✅ DONE | legacy billing 可能 throw | T0065 補完 |
| Port: Claude resets + Fable | T0059 | ✅ DONE | 無 | 實機 Max 20x 驗證 |
| Port: OpenCode Go API | T0060 | ✅ DONE | 未實機（無憑證） | 上游 `064819bf` |
| Port: Copilot AI Credits | T0061 | ✅ DONE | 無 | Windows token → BUG-017 |
| Grok credits single path | T0065 | ✅ DONE | 未實機（無憑證） | 上游 `5fcb4312`/`37f9a219` |
| i18n + docs（Claude/Copilot/Grok/README） | T0066 | ✅ DONE | 無 | 實機「可用 1 次」 |
| Windows smoke 0.6.31 | PLAN-006 / T0062 | ✅ DONE | 無 | 剩餘由 T0067/T0068 完成（R-G003 收尾 2026-12-03） |
| Refit on drag end + trace redact | BUG-016/018 / T0067 | ✅ DONE | 無 | BUG-016/018 FIXED |
| Windows re-smoke 0.6.31 | PLAN-006 / T0068 | ✅ DONE | 無 | BUG-016 矩陣全 PASS |
| CI 驗證 pre-release | PLAN-006 / T0064 | ✅ DONE | 無 | `v0.6.31-pre.1` pre-release |
| Release v0.6.31 | PLAN-006 / T0063 | ✅ DONE | 無 | run `38722259099`；Latest |
| Copilot Windows gh token | BUG-017 / T0073 | ✅ CLOSED | 無 | v0.6.33 使用者實測（D132） |
| Token 戰情室按鈕 | PLAN-007 / T0069 | ✅ DONE | 無 | `@latest` 已套用 |
| Tray left-click only | BUG-019 / T0072 | ✅ DONE | 無 | BUG-019 FIXED |
| Windows smoke 0.6.32 | PLAN-007 / T0070 | ✅ DONE | 無 | 全 PASS |
| Release v0.6.32 | PLAN-007 / T0071 | ✅ DONE | 無 | run `38729631935`；Latest |
| Windows keychain CredReadW（BMad-Guide HANDOVER） | T0073 | ✅ DONE | 三條線 FAIL（quota 403，屬外掛協定） | `37648682`；剩餘由 T0074 接手（D120） |
| Antigravity quota 403 研究 | T0074 | ✅ DONE | 無 | 根因 agy UA → UNSUPPORTED_CLIENT（D123） |
| Antigravity agy UA＋403＋refresh＋summary | T0075 | ✅ DONE | 無 | `c6a9761a`；實機 4 條 summary 線（D126） |
| Host redaction 補 project ID | BUG-020 / T0076 | ✅ CLOSED | 無 | `540e8afe`；v0.6.33 使用者實測（D132） |
| Windows smoke 0.6.33 | PLAN-008 / T0077 | ✅ DONE | 無 | `636ef49e`；全 PASS，換新實機驗到（D130） |
| Release v0.6.33 | PLAN-008 / T0078 | ✅ DONE | 無 | run `47064405104`；Latest（D131） |
| Release v0.6.27 | T0036 | ✅ DONE | 無 | run `38679801301`；release verified |
| Release v0.6.26 | T0033 | ✅ DONE | 無 | run `38675818087`；release verified |

---

## 📝 本 Session 決策日誌
- D000：首次啟動塔台；尚未建立正式決策紀錄。
- D001：使用者要求建立新分支並實作 Windows 版本移植；先登記為 High priority architecture PLAN。
- D002：PLAN-001 先走研究型工單 T0001；研究完成後再決定分支與實作拆單。
- D003：啟用 YOLO auto-session，使用 BAT 派發 T0001 research worker。
- D004：接受 T0001 的 PARTIAL 作為可決策研究結論；推薦方案 A，建立 T0002。
- D005：使用者回報 T0002 未派發成功；移除 `--no-interactive` 後重新 BAT 派發 T0002。
- D006：接受 T0002 DONE，依回報建立 T0003；範圍限 Windows host API MVP，provider path audit 留給 T0004。
- D007：T0003 完成 Windows host API MVP；Windows 缺能力時採 explicit unsupported / fail loud，provider path parity 留給 T0004。
- D008：接受 T0003 DONE，建立 T0004；範圍限 provider path/support audit，release workflow 留給 T0005。
- D009：接受 T0004 DONE，建立 T0005；範圍限 Windows packaging / release workflow，docs/UI polish 留給 T0006。
- D010：T0005 Windows bundle target 選 NSIS `-setup.exe`，installer 使用 current-user 安裝；updater artifact 需 GitHub signing secret 驗證。
- D011：接受 T0005 PARTIAL，允許後續 docs/UI polish；T0006 不得宣稱 Windows public release ready。
- D012：接受 T0006 DONE，建立 T0007 release verification / closeout gate；禁止 push/tag/release/commit。
- D013：接受 T0007 DONE；PLAN-001 可視為 source-complete/local package PASS，但 public release BLOCKED，建立 T0008 signed release verification。
- D014：T0008 回報 BLOCKED；使用者選 C 授權完整 release flow，建立 T0009，允許 push/tag/release action 但需 preflight 與 secrets gate。
- D015：T0009 preflight BLOCKED；`gowerlin/openusage` actions secrets 為 0，需先補 signing secrets 或改 Windows-only release workflow。
- D016：使用者選 C；建立 T0010，範圍為 Windows-only release workflow + updater endpoint 改 `gowerlin/openusage`，不 push/tag/release。
- D017：接受 T0010 DONE；release config blocker 已解除，T0009 仍需 Tauri signing secrets 後才能 Renew。
- D018：使用者回報 signing secrets 已設定；Renew T0009，允許重跑完整 release flow 與 artifact verification。
- D019：T0009 Renew #1 建立並推送 `v0.6.24`，但 Actions 因 invalid `tauri-apps/tauri-action@v1` 失敗；修正 commit `5237715` 已推 branch，不自動 force-move tag，需塔台/使用者決策。
- D020：使用者選 `1` / Option A；Renew T0009 #2，明確授權只針對 `v0.6.24` force-update 到 `5237715`，再重跑 publish workflow 與 Windows artifacts verification。
- D021：T0009 Renew #2 retag 成功且 workflow source 正確，但 updater signing 失敗；判定為 GitHub Actions secret 內容/密碼問題，需使用者手動修正 secret，不改程式碼、不再移動 tag。
- D022：使用者要求產生新 Tauri updater key pair 並同步更新 `tauri.conf.json` updater `pubkey`；Renew T0009 #3 允許 key rotation、secret update、pubkey commit、必要時 force-update `v0.6.24` 到新 commit 後重跑 release verification。
- D023：接受 T0009 DONE；GitHub Actions run `26340728709` success，release `v0.6.24` 的 Windows NSIS setup、`.sig`、`latest.json` Windows platform entries 與 artifact URLs 驗證通過，PLAN-001 關閉為 DONE。
- D024：收斂 dashboard 歷史狀態；T0001/T0005/T0008 改為 DONE，原回報區保留當時 PARTIAL/BLOCKED 證據。
- D025：使用者回報面板視窗需支援拖曳並記住位置；啟用 BUG tracking，建立 BUG-001 與 T0011，立即派修復工單。
- D026：使用者要求 i18n 並預設加入繁體中文；選項確定為全 App UI、預設 `en`、內建 `zh-TW` 可切換、先研究架構、完整搬移可見 UI 字串，且只建立 PLAN 不派工單。
- D027：接受 T0011 完成回報；BUG-001 標記 FIXED，T0011 收斂為 DONE，驗證由 Worker 回報與 source commit `b354778a0fca22c1899a1f9aa17d7dd79bbf018a` 支撐。
- D028：使用者回報背景 shell 會顯示終端視窗；建立 BUG-002 與 T0013，範圍限定 Windows 背景 shell / child process 隱藏視窗，保留 stdout/stderr 與互動 terminal 行為。
- D029：使用者要求開始實作 PLAN-002；依既定策略先派 T0012 research / string inventory，並將後續實作編號調整為 T0014/T0015/T0016，避免與 BUG-002 的 T0013 衝突。
- D030：接受 T0012 DONE；依研究結論選擇本地 typed dictionary、不新增 i18n dependency，建立 T0014 Implement i18n foundation。
- D031：接受 T0014 DONE；i18n foundation 驗證通過，建立 T0015 visible UI string migration，要求保留 provider raw matching values 不翻譯。
- D032：接受 T0015 DONE；主要 UI 字串搬移與 tests/build 通過，建立 T0016 i18n verification closeout，要求 final verification 後再收斂 PLAN-002。
- D033：接受 T0016 PARTIAL；source/test/build 與 browser immediate language switch 已驗證，但 reload/app restart persistence 需 Tauri runtime，建立 T0017 專注驗證該缺口。
- D034：建立 PLAN-003；新增粉紅、粉綠、粉藍三個馬卡龍預設主題，先建計畫不派工單，預設不改現有預設 theme。
- D035：使用者授權 PLAN-002 完成後自動 YOLO 進行 PLAN-003；已預建 T0018，待 PLAN-002 DONE 後直接派發，不需二次確認。
- D036：接受 T0017 DONE；PLAN-002 的 i18n runtime persistence gate 已通過，PLAN-002 關閉為 DONE，並依 D035 自動派發 PLAN-003 / T0018。
- D037：接受 T0018 DONE；PLAN-003 採方案 A 延伸既有 `ThemeMode`，先實作 light-only `macaron-pink` / `macaron-green` / `macaron-blue`，視覺 screenshots closeout 留給 T0020。
- D038：接受 T0019 DONE；macaron theme presets source implementation 已完成，PLAN-003 剩餘 screenshots / visual smoke gate，建立並派發 T0020 做 closeout。
- D039：接受 T0020 PARTIAL；browser visual smoke / screenshots 與 compact selector fix 已完成，剩餘 Tauri runtime reload/app restart persistence，建立並派發 T0021 做 final closeout。
- D040：接受 T0021 DONE；Tauri runtime guard 與三個 macaron themes reload persistence 全部通過，PLAN-003 正式收斂為 DONE。
- D041：使用者完成安裝測試並確認 i18n 繁體中文與 Theme 切換全部正常；T0016 / T0020 由 PARTIAL closeout 收斂為 DONE，不另開新工單。
- D042：使用者回報 BUG-001 安裝版驗收未過；建立 T0022 做補救修復，BUG-001 轉 VERIFY，最後 gate 以使用者新安裝包滑鼠實測為準。
- D043：使用者釐清 BUG-001 需要 native 不規則去背視窗，且另回報 System Tray icon 空白；T0022 採 Windows `SetWindowRgn` region mask，BUG-003/T0023 改 tray icon 使用 desktop icon set，兩者最後 gate 以新安裝包實測為準。
- D044：使用者實測確認 BUG-003 初始 desktop tray icon 會被前端動態 tray icon 覆寫成黑色；T0024 決定 Windows 保留 Rust 初始 desktop icon，前端只在非 Windows 維持動態 menubar icon。
- D045：使用者確認 BUG-003 已修正，並確認 BUG-001 irregular mask 有效；剩餘 native title bar leak 以 T0025 修正，Windows HWND style 在 cursor passthrough 切換後也強制清除 title / frame bits。
- D046：T0025 安裝版仍出現完整 native title bar，判定一次性 HWND style enforcement 會被 Tauri / Tao async window-state 晚一步覆蓋；T0026 改為可見期間持續檢查，只有 style bits 回來時才刷新 HWND。
- D047：T0026 安裝版仍在 focus/blur 後出現 native title bar，判定為 Windows `WM_NCACTIVATE` / DWM non-client paint 路徑；T0027 停用 DWM non-client rendering / paint，保留既有 style bit pruning。
- D048：T0027 安裝版仍失敗；停止追加修補假設，T0028 改加 Windows panel detail trace，讓下一輪根據 runtime evidence 判斷是否需要 native message hook / focus policy / window architecture 調整。
- D049：T0028 trace 顯示根因不是 DWM paint，而是 Tauri / Tao hidden/show/focus/resize state transition 會寫回 decorated style bits；T0029 改為在 show/focus/hide/window event 後同步 enforce chrome，避免等待 33ms loop。
- D050：T0029 安裝版仍在 deactive 後出現 native title bar；trace 顯示 `set_ignore_cursor_events(...)` passthrough toggle 會回寫 decorated style bits。T0030 移除該 API，透明 padding 改由精準 `SetWindowRgn` 不規則視窗 region 處理。
- D051：T0030 安裝版仍有其他 native title bar 出現途徑；依 Microsoft Win32 文件，根層修法改為安裝 native subclass，攔截 `WM_NCCALCSIZE`、`WM_NCACTIVATE`、`WM_NCPAINT`、`WM_STYLECHANGING`，不再只在 Tauri event 後補 prune。
- D052：使用者安裝測試確認 T0031 解決 BUG-001 native title bar / deactive 問題；BUG-001 CLOSED。
- D053：使用者回報 BUG-002 / BUG-003 也都驗收通過；BUG-002 由 FIXED 收斂為 CLOSED，BUG-003 維持 CLOSED 並更新驗收時間。
- D054：正式 release `0.6.25` 必須從 `main` 的版本 bump commit 發出；清理錯誤 `0.6.25` / 舊 `v0.6.25` tag 後，重建 `v0.6.25` 指向 `f8e31e9`，Publish run `26360375391` 已成功並驗證 updater assets。
- D055：使用者要求禁止多個執行個體；建立 BUG-004 / T0032，採 `tauri-plugin-single-instance` 全平台，第二次啟動結束新 instance 並以既有 `show_panel` 叫出面板。
- D056：使用者授權 T0032 完成後改版號並 GitHub 發行；預建 T0033（`0.6.25`→`0.6.26`，push main + 新 tag `v0.6.26`，禁止 force / 移動既有 tag），並須以 `gh release edit` 寫入繁中發行重點說明（本版重點：single-instance）。T0032 DONE 後自動派發，派發前塔台先 `*sync` 並 commit 塔台私有檔。
- D057：接受 T0032 DONE（`2717631`）；接受依賴鎖 `~2.4.5` 的偏離（避免 tauri 2.12 連帶升級）；BUG-004 FIXED，macOS/Linux runtime 未驗；依 D056 派發 T0033。
- D058：接受 T0033 DONE；`v0.6.26` 發行經塔台以 `gh -R gowerlin/openusage` 獨立複驗。教訓：本機 `gh` 預設 repo 為上游 `robinebers/openusage`，release 相關指令一律加 `-R gowerlin/openusage`（塔台先前誤把上游 `v0.6.25` notes 當成 fork 格式）。
- D059：使用者安裝 `v0.6.26` 實測確認 single-instance 正常；BUG-004 CLOSED。
- D060：執行 `*archive`（archive_days 預設 7）；T0001–T0031、BUG-001~003、PLAN-001~003 共 37 張 `git mv` 到 `_archive/`。進度快照中的歷史列視為紀錄而非活躍引用，不套用豁免；T0032/T0033/BUG-004 未滿 7 天保留熱區。
- D061：不建立專案基線工單（`project-context.md` / `sprint-status.yaml`）。理由：`AGENTS.md` + `docs/` 已涵蓋專案 context；專案未採 BMad sprint/story 流程，塔台工單 + BUG/PLAN 追蹤足夠；AGENTS.md 要求不過度工程。重啟條件：Worker 反覆重新探索同一批專案背景時，再開小工單只產 `project-context.md`。
- D062：使用者要求補 `latest.json` 更新說明；塔台查證 App updater 不顯示 `notes`，App changelog 實際讀上游 `robinebers/openusage` releases（上游有同名 tag，顯示錯誤內容）。使用者選擇改 changelog 來源指向 fork、不補 `latest.json`、完成後先不發版；建立 BUG-005 / T0034。塔台更正先前「notes 空導致 App 看不到說明」的錯誤判斷。
- D063：使用者截圖要求 About dialog 與 side-nav Help 也改指向 fork；署名採「原作者 Robin Ebers + 維護者 gowerlin」，移除上游維護者，LICENSE 不改。建立 T0035（depends_on T0034，避免兩個 Worker 同時 commit），T0034 DONE 後自動派發。
- D064：接受 T0034 DONE（`a6c52aa`）；新增 `GITHUB_REPO` 常數、dialog 測試改 `importOriginal` 的偏差可接受；browser 實測未跑，留給發行後 final gate。BUG-005 轉 FIXING，依 D063 派發 T0035（可沿用 `GITHUB_REPO` 常數）。
- D065：接受 T0035 DONE（`353c412`）；接受修改 `src/App.test.tsx` 2 行文案斷言的範圍外偏差（`about.builtBy` 文案變更直接導致）。塔台檢視 after-zh-TW 截圖符合 D063。BUG-005 FIXED，final gate 待下次發行。
- D066：使用者授權推上 GitHub 並發行 `v0.6.27`；建立 T0036（同 T0033 流程，`gh` 一律 `-R gowerlin/openusage`，繁中發行重點說明，並驗證 GitHub API `releases/tags/v0.6.27` body = App changelog 來源）。發行後請使用者 App 內實測 BUG-005。
- D067：使用者要求同步上游 `v0.7.14`。塔台預查：上游 `main`/`v0.7.x` 為 native Swift（macOS only）重寫、與 fork 無共同祖先，無法 merge；Tauri 凍結線 `tauri-legacy`（`v0.6.28`）merge-base `f415ddd`，試合併 17 衝突。使用者選「兩者都研究」、退休通知橫幅不帶進 fork。建立 PLAN-004 + 研究工單 T0037（唯讀：merge-tree / 暫時 worktree，不動主工作區），與 T0036 無 affects_files 重疊，並行派發。
- D068：接受 T0036 DONE；`v0.6.27` 經塔台以 `-R gowerlin/openusage` 獨立複驗（release / assets / `latest.json` / Publish run / GitHub API body）。BUG-005 待使用者 App 內實測。
- D069：使用者安裝 `v0.6.27` 實測確認 changelog / About / Help 皆指向 fork；BUG-005 CLOSED。
- D070：接受 T0037 DONE（`ec2d6491`）。結論：`tauri-legacy` 可 merge，17 衝突皆小 hunk，暫存 worktree 試合併全綠（cargo test 137 / vitest 1156）。使用者於 T0037 互動決定保留 Gemini、版號 `0.6.29`。PLAN-004 預查清單漏列 `src/lib/settings.test.ts`（塔台疏漏，已由報告更正）。重要風險：保留 Gemini 需手動還原 3 個被靜默刪除的檔；`AGENTS.md`/`CLAUDE.md` 需 `--ours`；本機有上游 `v0.6.28`/`v0.7.*` tag，`git push --tags` 會外洩並可能污染 fork Latest release。
- D071：使用者同意方案 A、全程串接到發行、v0.7.x 移植延到 v0.6.29 發行後逐項開單。塔台已設 `remote.upstream.tagOpt --no-tags`，並經使用者同意刪除本機 63 個上游專屬 tag（`v0.6.28` + 62 個 `v0.7.*`；未動遠端）。另有 36 個舊上游 tag（`v0.0.1`–`v0.6.23` 等，多在共用歷史）未在授權範圍，保留；T0041 明令禁止 `git push --tags`。建立 T0038–T0041，直接在本機 `main` 操作，T0041 才 push。
- D072：接受 T0038 DONE；塔台抽查版號 0.6.29、merge 第二 parent `0a08306d`、AGENTS/CLAUDE 無 diff、Gemini 保留、Windsurf 移除、無 retirement 殘留、無 release-tauri、updater/changelog 指向 fork。接受偏差：`settings.test.ts` 改逐 hunk 解（保留上游非衝突測試）、`cargo fmt` 套到 4 個上游未格式化檔、`use-tray-icon.ts` 傳 language。遺留：語言切換後 tray tooltip 需等下次更新才換語言（低）。依 D071 派發 T0039。
- D073：接受 T0039 DONE（`21899655`）。方案 A：依官方 Devin docs，Windows 讀 `%APPDATA%/devin/credentials.toml`、跳過 sqlite，無憑證時顯示明確提示；redaction 稽核補 1 測試。未 runtime 驗證（本機無 Devin 憑證）。後續候選（不阻塞 PLAN-004）：`host_api.rs` 路徑 redaction 只遮 Unix `/Users/...`，Windows `C:/Users/...` 形式未遮（隱私，建議 v0.6.29 後開 BUG）；`docs/providers/devin.md` 補 Windows 路徑。依 D071 派發 T0040。
- D074：T0040 PARTIAL：NSIS PASS、smoke 16/17 PASS；Usage Trend 在 Windows 不渲染（`ccusage_runner_candidates` 只列 Unix 名稱，v0.6.27 起既有）。依串接規則停下詢問；使用者決定先修再發，並一併修 T0040 觀察到的面板工作列按鈕與失焦不收起。建立 BUG-006/T0042、BUG-007+008/T0043、T0044 re-smoke，T0041 改 depends_on T0044。T0040 Worker 曾暫改 HKCU WebView2 policy 並停止 / 重啟使用者 0.6.27（皆已還原，遺留空的 `HKCU:/Software/Policies/Microsoft/Edge` key）；後續工單明令禁止改 registry。
- D075：接受 T0042 DONE（`1a439dcc`）；BUG-006 FIXED。Windows 實機 Usage Trend 顯示、bun.exe 與 .cmd 路徑皆無 console。接受偏差：同檔 1 行 rustfmt 漂移修正。後續候選：(1) Windows timeout 時只殺 `cmd.exe`，`.cmd` 底下 node 孫程序不會被殺（需 Job Object / `taskkill /T`）；(2) `no_runner` 時 plugin 靜默省略 token 行（違反 fail loud 精神，低）；(3) yarn classic `yarn.cmd` 被判可用但 dlx 必失敗（既有，低）。依 D074 派發 T0043。
- D076：接受 T0043 DONE（`05973976`）；BUG-007/008 FIXED。接受偏差：Worker 暫時覆蓋已安裝 exe 測 tray（已還原，hash 一致），後續工單禁止。使用者要求「記下來的小問題也排單再出 0.6.29」：建立 BUG-009/T0045（Windows 路徑 redaction）、BUG-010/T0046（ccusage 孫程序 / yarn classic / dead code）、BUG-011/T0047（no_runner 提示 + tray tooltip 語言 + devin docs）、T0048（panel_blur.rs 拆檔）；T0044 / T0041 改 depends_on 這四張。不排單：前景鎖導致不自動收起（未重現，記為已知限制）、設定頁高度被工作列遮住（T0040 觀察，使用者未列入）。
- D077：接受 T0045 DONE（`2f357ac0`）；BUG-009 FIXED（host_api 共用 `redact_paths()`，實機 host_api log 無使用者名稱）。Worker 發現剩餘外洩：`config.rs:62` 直接 log 路徑、含空白使用者名稱只遮一半 → 依使用者「小問題也排單再出版」原則併入 T0046（同為 Rust、範圍小），不另開單。
- D078：接受 T0046 DONE（`61698e68`）；BUG-010 FIXED、BUG-009 剩餘完成。方案 Job Object（引 Microsoft 文件）。接受偏差：程式無 availability cache → 改重用 `--version` 輸出；`config.rs:53` 一併改。Worker 觀察：正式版從含 `plugins/` 的 cwd 啟動會載入該目錄 plugin，塔台查證 `find_dev_plugins_dir()` 未限 debug build → 開 BUG-012（Medium，安全）/ T0049 插在 T0048 後；T0044 補 BUG-010/012 檢查與「安裝版以安裝目錄為 cwd 重啟」規則。
- D079：接受 T0047 DONE（`96fc3ad8`）；BUG-011 FIXED。接受偏差：改 `provider-card-metric-line.tsx` 讓 text value 可翻譯（獨立 `DISPLAY_VALUE_KEYS`，不誤翻 plan 名）、新增 `use-tray-icon.test.ts`。Worker 觀察提示被截斷 → 塔台定案短文案 `Needs Node.js or Bun` / `需要 Node.js 或 Bun`，以獨立 commit 併入 T0048。tray tooltip 語言更新僅單元測試（Windows 本就不更新 tooltip）。
- D080：接受 T0048 DONE；純搬移（119+/118-），`panel_hit_test.rs` 未動，cargo test 149 不減；文案改短後 browser dev 量測不截斷（en 餘裕約 3px，T0044 實機 WebView2 再確認）。依 D076 派發 T0049。
- D081：使用者決定截圖含用量金額可公開，只要無 API token / 個資。塔台逐張檢視未推送截圖（T0040 ×5、T0042、T0047 ×2、T0048）：無 token、email、帳號 ID、完整使用者路徑；工單文字掃描無 token / email。Windows 使用者名稱出現在 9 個工單路徑中（其中 7 個 5 月起已公開，且與 git author 名稱相同），不視為新增外洩（D133 起改為去識別）。T0041 加入 push 前隱私掃描步驟。
- D082：接受 T0049 DONE（`1f9dd835`）；BUG-012 FIXED。接受偏差：`settings.json` 被改寫是 0.6.29 windsurf 退役遷移（非 cwd），已還原 SHA 一致；`bun tauri dev` 只測試層覆蓋。BUG 全部非 Open（Fixed 7 / Closed 2）。依 D076 派發 T0044 re-smoke。
- D083：接受 T0044 DONE（`73337e38`）：installer 內容（7-Zip 解出，未執行安裝避免寫 HKCU）smoke 26 項全 PASS。Worker 4 項觀察（blur 一次漏收不可重現、數值截斷、Settings 超出工作區、新 exe tray 在溢位區）皆非退步；使用者決定現在發 v0.6.29，①②③ 登記 BUG-013/014/015 排 v0.6.30，④ 為 Windows 行為不修。T0044 副作用：剪貼簿內容被 sentinel 覆蓋（不可還原）；使用者同意 Worker 控制滑鼠。派發 T0041。
- D084：接受 T0041 DONE；塔台以 `-R gowerlin/openusage` 獨立複驗 release（非 draft / 非 pre、3 assets、`latest.json` 0.6.29 指向 fork、Latest = v0.6.29、run success @ `5a93b5a1`、fork tag 只多 v0.6.29，無上游 tag 外洩）。push 前隱私掃描 PASS（email / 帳號 ID 僅上游既有 redaction 測試資料）。PLAN-004 → DONE。後續：README 補 Perplexity / Synthetic（既有缺口）；publish.yml Node 20 deprecated 警告（actions/checkout@v4、ilammy/msvc-dev-cmd@v1）可擇期升級。
- D085：使用者要求處理待辦 1（push）與 2（v0.6.30）。塔台已 push `5a93b5a1..e9ad43c4`（僅 `_ct-workorders/`，無 tag）。建立 PLAN-005 + T0050–T0054，串接到發行 v0.6.30（沿用使用者先前「修完 → 發行」模式；版號 0.6.30 依既有遞增）。BUG-015 塔台預查：`use-panel.ts:228` 高度上限用整個螢幕高度，未扣工作列與面板 top。T0052 涉及 BUG-001 subclass，不得改 `WM_NCACTIVATE` return 行為。
- D086：使用者決定 BUG-006–012 的安裝實測延到 `v0.6.30` 發行後，與 BUG-013–015 一起確認。
- D087：接受 T0050 DONE（`439a9d81`）；BUG-014 FIXED（只改 value 上限 45%→70%，label 原本即先讓位）。寬度以 browser dev 量測，實機留給 T0053。派發 T0051。
- D088：接受 T0051 DONE（`6b1ed40b`）；BUG-015 FIXED。接受偏差：改 `affects_files` 外的 `panel_position.rs`（y=216 根因寫入點）；前端 workArea 上限 macOS 共用（僅壓到 Dock 時生效，同屬此 bug，macOS 未實測）；Tauri 無拖曳結束事件改為「非程式 Moved 都存」。T0051 以預寫位置代替拖曳 → T0053 補真實拖曳驗證。不排單：低位置切高頁面改「上移再長高」（建議項，使用者未要求）。派發 T0052。
- D089：接受 T0052 DONE（`585a34d1`）；BUG-013 FIXED（實機 23 次「只有 NCACTIVATE(0)」皆收起；BUG-001 不退步）。Worker 回報「使用者已同意控制滑鼠」但回報區無互動紀錄 → 向使用者確認。Worker 暫時最小化使用者 BAT / Chrome（已還原）、測後輸入法變英文模式（未還原，告知使用者）。不排單：`panel lost focus` 升 info（建議項）、`panel_hit_test.rs` 903 行超過 400（BUG-001 高風險區，不在此時拆）。派發 T0053。
- D090：接受 T0053 DONE（`c6642617`）：installer 內容 smoke，BUG-013/014/015 新增項與 11 項回歸全 PASS；BUG-015 以真實拖曳驗證；互動紀錄確認使用者同意控制滑鼠。觀察 1（拖到偏下後首頁暫時超出螢幕）非 FAIL → 登記 BUG-016（v0.6.31 候選），依串接規則派發 T0054。
- D091：接受 T0054 DONE；塔台獨立複驗 `v0.6.30`（非 draft / 非 pre、3 assets、`latest.json` 0.6.30 指向 fork、Latest、run success @ `49754c2f`、fork tag 只多 v0.6.30）。PLAN-005 → DONE。下一步：使用者安裝實測 BUG-006–015。
- D092：使用者回報「v0.6.30 通過」→ BUG-006 ~ BUG-015 全部 CLOSED。
- D093：使用者要求剩餘四項（BUG-016、v0.7.x 移植、README、publish.yml）繼續開單處理。建立 PLAN-006 + T0055–T0063，串接到發行 v0.6.31（沿用「修完再發」）。v0.7.x 移植依 T0037 §7「移植」項，每個 provider 一張；上游 Swift 版只能 `git show upstream/main:`，不得 merge；無憑證的 provider 不可偽造 runtime 驗證。T0056 不升級 tauri-action（T0009 前車之鑑）。
- D094：接受 T0055 DONE（`5ec8935b`）；BUG-016 FIXED。實機真實拖曳（互動紀錄有使用者同意）。接受偏差：非程式移動判斷放 Rust 端以 event 通知前端。派發 T0056。
- D095：接受 T0056 DONE（`b3788b08`）：README 加 Perplexity（Windows 不支援）/ Synthetic；`checkout@v4`→`@v7`；`ilammy/msvc-dev-cmd@v1`（最新仍 node20）改 inline pwsh VsDevCmd step（actionlint + 本機模擬 PASS）。風險：inline step 未在 GitHub runner 實跑，若 T0063 推 tag 後才失敗會卡在已推 tag。`pre-release.yml`（workflow_dispatch，Windows NSIS）仍用 `checkout@v4` + ilammy，T0056 未涵蓋。向使用者詢問 CI 驗證方式；T0057 與 CI 無關，先派發。
- D096：使用者選「先跑 pre-release 驗證」。新增 T0064（T0062 後、T0063 前）：`pre-release.yml` 同步 action 升級、push main、`gh workflow run` 產生 `v0.6.31-pre.1` pre-release，驗證 inline MSVC step、無 Node 20 annotation、Latest 與正式 `latest.json` 不受影響。失敗即 BLOCKED，不重試。T0063 depends_on 加 T0064。
- D097：接受 T0057 DONE（`dd69e501`）：Codex `Usage dashboard` 連結改 `chatgpt.com/settings/usage`（上游 `1c371767`），保留 fork label；release exe 實機 UIA 驗證。派發 T0058。
- D098：接受 T0058 DONE（`81c37218`）：Grok Weekly（上游 `d94b5fbb`/`5fcb4312`，credits endpoint），weekly 失敗只省略；未實機（無憑證）。Worker 指出 legacy `/v1/billing` 缺 `monthlyLimit` 時會 throw、Weekly 不在 overview → 塔台判定屬移植未完成，建立 T0065（credits 為主、billing 選用、overview line），排 T0061 後；T0062 depends_on 加 T0065。不排單：Grok local spend tiles、412 team header warning（上游有，未在 §7 移植清單）。派發 T0059。
- D099：接受 T0059 DONE（`7da18a17`）：Claude Rate Limit Resets（上游 `00189454`/`60a379b9`，`cedar_ember`，每小時一次）+ Fable weekly（`4b068d52`/`1e753acd`）；實機 Max 20x：Fable 0%、Resets `1 available`。接受偏差：改 `plugin.json`（overview Fable / detail Resets line）、User-Agent 改 `claude-cli/2.1.294 (external, cli)`（同上游，實機 200）、grants 快取不分帳號（單一登入）。缺口：`N available` 未翻譯、`docs/providers/claude.md` 未更新 → 建立 T0066（T0065 後）。派發 T0060。
- D100：接受 T0060 DONE（`da2e4a10`）：OpenCode Go 改官方 `GET opencode.ai/zen/go/v1/usage`（上游 `064819bf`/`062fb5ec`），移除 sqlite 估算 → Windows 可用；錯誤改 fail loud。未實機（無憑證），endpoint 401 形狀與上游一致。接受偏差：同步改 `docs/providers/opencode-go.md`、README。候選不排單：OpenCode 2 `credential` table 讀 key（需 Windows sqlite）、`OPENCODE_DATA_DIR`/`XDG_DATA_HOME`（需擴 host env）。派發 T0061。
- D101：接受 T0061 DONE（`fcf07389`）：Copilot AI Credits / Extra Usage / Chat·Completions（`quota_snapshots`）/ org-managed seat 個人 credits + Org Credits/Spend（上游 `c6e4cb95`、`8b567aee` 等）；redaction 補 GitHub org slug（`redact_github_org_paths`、`organization` key），cargo 155。真實 API harness：舊版 free 帳號誤判 Premium 100%，新版正確。Runtime PARTIAL：Windows `keychain` host API macOS-only，gh token 在 Credential Manager → plugin 讀不到（既有限制）。Copilot docs 併入 T0066；Windows token 來源需新增 host API 讀 Credential Manager → 詢問使用者。派發 T0065。
- D102：使用者決定 Copilot Windows gh token（Credential Manager）於 v0.6.31 發行後另開單 → 登記 BUG-017（Medium）；T0063 發行說明已知問題列 BUG-017。
- D103：接受 T0065 DONE（`1f2a2812`）：Grok credits 為主、legacy billing 選用（缺 `monthlyLimit` 不 throw）、兩者皆失敗明確錯誤、team 412 訊息、overview Weekly line（primaryOrder 1）；新測試對舊碼 11 FAIL 證明抓到原 bug；未實機（無憑證）。Grok docs / README 併入 T0066。派發 T0066。
- D104：接受 T0066 DONE（`d50245c3`）：`N available` → `可用 N 次`（Claude / Codex 實機）、Claude / Copilot（含 BUG-017 Windows 段）/ Grok docs、README 三列更新。不排單：`docs/local-http-api.md` 的 `rateLimitResets` key（fork 無對應表）。T0062 補 Claude Fable / resets、Grok、Copilot Windows 檢查項後派發。
- D105：T0062 PARTIAL（`ee08bc26`）：NSIS 與移植項 / 13 項回歸全 PASS，但 BUG-016 放開前停頓 ≥150ms 時失效，且先拖低再拖回停頓放開會**截短可見面板**（T0055 引入的回歸）。依串接規則停下詢問；使用者選「先修再發」並一併修 trace log 使用者名稱。重開 BUG-016（FIXING），新增 BUG-018；建立 T0067（subclass 觀察 `WM_ENTERSIZEMOVE`/`WM_EXITSIZEMOVE`，拖曳中零 setSize、放開後 refit；不改既有 return）與 T0068（BUG-016 完整矩陣 + 受影響回歸）；T0064 改 depends_on T0068。觀察 2（Codex 無 Fable）為塔台工單用詞錯誤，不需處理。
- D106：接受 T0067 DONE（`4331f8de`）：subclass 只新增觀察 `WM_ENTERSIZEMOVE`/`WM_EXITSIZEMOVE`（引 MS 文件，照常 DefSubclassProc），前端拖曳中零 setSize、drag-ended 後 40ms refit；`trace_ready` 遮蔽。實機 BUG-016 矩陣全 PASS（heldH 不變、放開後約 60ms B=1356、拖回恢復），BUG-015 不退步，trace `has_chrome_bits=true` 0。BUG-016、BUG-018 FIXED。接受偏差：基準高度改「同位置拖曳前高度」、另加 `drag-started` 事件。派發 T0068。
- D107：接受 T0068 DONE（`11b1b878`）：NSIS PASS；BUG-016 矩陣 5 情境全 PASS（含 T0062 兩個 FAIL 情境）、BUG-018 PASS、T0067 影響回歸 7 項與抽查 4 項全 PASS。觀察：放開瞬間約 60ms 仍為舊高度（設計內，非 FAIL）。依 D096 派發 T0064（push main + pre-release workflow）。
- D108：接受 T0064 DONE：`pre-release.yml` 同步 Node 24 升級並 push（`49754c2f..5f03a38d`）；run `38719945226` success，inline MSVC step 正常、無 Node 20 annotation；`v0.6.31-pre.1` 為 pre-release，Latest 仍 v0.6.30、正式 `latest.json` 0.6.30；fork tag 只多 `v0.6.31-pre.1`。觀察：`ubuntu-latest` 10/19 遷移 Ubuntu 26（notice）。使用者另提新功能（Token 戰情室按鈕），決定 v0.6.31 先發、功能放 v0.6.32（PLAN-007）。派發 T0063。
- D109：使用者要求側邊欄 ❓ 上方加按鈕啟動 TokenUsageInsights（Token 戰情室）看板：不顯示終端、不佔工作列、關閉 OpenUsage 時結束背景程式。決策：已安裝 cmd 優先否則 `npx --yes token-usage-insights`、不自動跑遠端安裝腳本；未執行 → 啟動 + 等 3003 + 開瀏覽器，已執行 → 開瀏覽器；只結束自己啟動的（Job Object 保底）；放 v0.6.32。建立 PLAN-007 + T0069（實作）/ T0070（smoke）/ T0071（發行），T0069 depends_on T0063。
- D110：接受 T0063 DONE；塔台獨立複驗 `v0.6.31`（非 draft / 非 pre、3 assets、`latest.json` 0.6.31 指向 fork、Latest、run success @ `4937e11c`、fork tag 只多 v0.6.31；Publish 無 Node 20 annotation）。PLAN-006 → DONE；PLAN-007 → IN_PROGRESS，派發 T0069。
- D111：使用者同意 npx 改用 `token-usage-insights@latest`（避免 npx 快取舊版）；已安裝版保留內建自動更新（不加 `--no-auto-update`），並驗證自我更新重啟後仍在 Job Object 內。T0069 執行中 → 以「塔台補充」追加；T0070 smoke 檢查 `@latest`，未套用即 FAIL。
- D112：接受 T0069 DONE（`2de48d7b`）：Token 戰情室按鈕（`token_dashboard.rs`，`@latest`，CREATE_NO_WINDOW + Job Object，3003 已在跑不納管，Exit / ExitRequested 清理），實機 A–E 全 PASS；已安裝版自我更新經上游原始碼分析仍在 Job 內（未實機），並修正「外層 cmd 結束誤判看板結束」。接受偏差：無 toast 函式庫改用面板內 destructive Alert、spawn 固定 `PORT=3003` / `HOST=127.0.0.1` / cwd=home（repo 內 npx EOVERRIDE）、stdio 丟棄、`host_api.rs` 只改可見性。Worker 發現 tray 右鍵也 toggle 面板 → 使用者決定併進 v0.6.32：登記 BUG-019、建立 T0072（T0070 前），T0070 加 BUG-019 與「tray 選單 Quit 清理」實機驗證。
- D113：T0072 回 PARTIAL——修正成功（關著時右鍵只出選單 3/3、Copy Log Path / Quit 可用、BUG-008 連點 PASS、cargo 168），但塔台驗收條件「開著時右鍵面板不變」與 BUG-008/013 失焦收起設計衝突（塔台用詞錯誤）。使用者確認接受 → T0072 收斂 DONE、BUG-019 FIXED；T0070 對應條件已更正。派發 T0070。
- D114：接受 T0070 DONE（`43bcd216`）：NSIS 內容 smoke；Token 戰情室 8 項（`@latest`、tray 選單 Quit 自動清理、強殺 Job 保底、外部已開不關、無 npx 提示、無 console / 工作列）、BUG-019、9 項回歸全 PASS。已安裝版 TokenUsageInsights 路徑仍未實機（無安裝腳本版）。自動化技巧（tray 選單用 `MN_GETHMENU` + 鍵盤、7-Zip 解 installer 等）存入專案記憶。派發 T0071。
- D115：接受 T0071 DONE；塔台獨立複驗 `v0.6.32`（非 draft / 非 pre、3 assets、`latest.json` 0.6.32 指向 fork、Latest、fork tag 只多 v0.6.32、發行說明繁中含 Token 戰情室 / BUG-019 / 已知 BUG-017）。PLAN-007 → DONE。
- D116：使用者回報「v0.6.32 通過」→ BUG-016、BUG-018、BUG-019 CLOSED；使用者宣布收工。剩餘：BUG-017（OPEN）。
- D117：受理 BMad-Guide 塔台 HANDOVER `_handover-2026-12-03-openusage-windows-keychain`（使用者在 BMad-Guide 端選方案 B：Windows `readGenericPassword` 用 `CredReadW`），建 DELEGATE 工單 T0073，回覆稿 ACKNOWLEDGED。更正前提：呼叫 keychain 讀取的外掛有 6 個（非 claude／copilot 兩個）；copilot 讀 `gh:github.com`，開放後可能順解 BUG-017，與「copilot 回歸無變化」衝突；D102 要求限定 target。target 範圍交使用者決定（U-1），未決前不派發。
- D118：U-1：A → T0073 採只讀白名單（`gemini:antigravity`＋gh 的 target），併解 BUG-017（FIXING）；其他外掛 Windows 照舊 unsupported。自 D117 起詳細紀錄寫在 `_decision-log.md`。
- D119：[提問] T0073 Q-1（BAT 通道 `q-ce111808-…`）升級給使用者 U-2 → 使用者選 A：同意暫停常駐 OpenUsage 做實機 smoke（不控滑鼠、:6736 API、設定備份還原、重啟）。`--answer` exit 0。
- D120：T0073 回 PARTIAL（`37648682`）：host 白名單讀取、BUG-017、回歸、log PASS；Antigravity 三條線 FAIL（`retrieveUserQuota` 403 `SUBSCRIPTION_REQUIRED`，`loadCodeAssist` 無 tier／project、`UNSUPPORTED_CLIENT`）。判定屬外掛協定，不在 host 範圍 → T0073 收尾補記改 DONE、BUG-017 FIXED，開研究單 T0074（只讀＋≤12 次只記狀態碼的請求，禁止 onboard 等寫入端點）並 yolo 派發。
- D121：[提問] T0074 Q-1（BAT `q-ce111808-acb2…`）：agy 權杖 1 小時效期已過（第 1 次實驗 401）→ 升級 U-3，使用者選 A：自己開 agy 更新權杖（A-1）；Worker 只讀 expiry 等待（每 30 秒、最多 20 分鐘），不得用 refresh token。`--answer` exit 0。設計提醒：外掛無 refresh，面板只在 agy 最近 1 小時內執行過才有資料。
- D122：A-1：完成（2026-12-03 15:06）——使用者已開過 agy 更新權杖；T0074 Worker 依 D121 讀 expiry 後續跑實驗。
- D123：接受 T0074 DONE（`ef44e288`，只改工單檔）。根因 A：agy 路徑 UA `agy` 被 Cloud Code 判 `UNSUPPORTED_CLIENT` → `retrieveUserQuota` 403；hub UA 下 `{}` 即 200（E3／E11），帳號 Google AI Pro。實驗 12／12、無秘密外流。實作單 T0075 必做 UA 修正；殘留三項（403 訊息、權杖 refresh、QuotaSummary）交使用者 U-4。
- D124：U-4：A、B、C → T0075 範圍＝UA 修正＋403 reason 分辨（外掛端，不改 host `isAuthStatus`）＋agy 權杖記憶體 refresh（只用 repo／上游公開的 client 常數，不得擷取 agy.exe 內的 secret；不行就 B PARTIAL）＋agy 路徑改 `retrieveUserQuotaSummary`（對照上游 mapper）。顯示由原交接「三條線」改為 summary 額度線，收單時告知 BMad-Guide。
- D125：[提問] T0075 Q-1（BAT `q-ce111808-92b5…`）升級 U-5 → 使用者選 A：同意暫停常駐 OpenUsage 做實機 smoke（程序同 D119）。`--answer` exit 0。
- D126：接受 T0075 DONE（`c6a9761a`，7 檔皆在 affects_files，未動 `src-tauri/`）。實機 :6736 antigravity 200、plan Google AI Pro、4 條 summary 線（Session／Weekly／Claude／Claude Weekly），log 無 403／權杖；B 以記憶體 refresh 實測替代驗證（client 常數與上游 Swift 相同，未擷取二進位）；回歸 copilot／claude／codex 不變；設定 SHA 還原、常駐 app 重啟。BMad-Guide HANDOVER 目標達成（顯示依 U-4 為 summary 線）→ 通知對方 RESOLVED。T0075 redaction 稽核的既有缺口登記 BUG-020（Low）；外掛錯誤訊息 i18n、Argon Weekly 不開單（前者跨外掛功能、後者無實際回應證據）。
- D127：使用者「修 BUG-020，然後發行新版」→ PLAN-008 v0.6.33：T0076（BUG-020）→ T0077（Windows smoke＋NSIS）→ T0078（0.6.32→0.6.33、push main、單一 tag、繁中說明）。沿用「修完 → smoke → 發行」串接，FAIL 停下問使用者；授權範圍同 D066／D109（禁止 `--tags`、force、動既有 tag）。T0077 停常駐 app 仍要再問使用者。
- D128：接受 T0076 DONE（`540e8afe`，只改 `host_api.rs`）：`cloudaicompanionProject` 字串／物件都遮、`currentTier.id` 不誤遮、補 OAuth token 鍵測試；新測試對舊碼實跑 2 failed；cargo 176 passed。BUG-020 FIXED。依 D127 派發 T0077。
- D129：[提問] T0077 Q-1（BAT `q-ce111808-f800…`）升級 U-6 → 使用者（選單中斷後以文字回覆）選 A：同意停常駐 app＋控滑鼠鍵盤約 30 分鐘，Antigravity 排在 16:06 權杖過期後實機驗換新。`--answer` exit 0。
- D130：接受 T0077 DONE（`636ef49e`，無產品 commit）：NSIS（0.6.32 版號，SHA `37FF86F6…`）解出 smoke；Antigravity 4 線＋權杖過期後記憶體換新**實機**（expiry 未寫回）、BUG-017、BUG-020（project ID 雜湊比對 0 命中）、回歸 10 項全 PASS；設定 SHA 還原、常駐 app 重啟、安裝 exe 雜湊不變。塔台目視 2 張截圖無個資。觀察 1：log 中 `access_token` 遮蔽後少收尾引號（無權杖字元外洩）→ 外觀問題，不開單、不擋發行。依 D127 派發 T0078。
- D131：接受 T0078 DONE；塔台以 `gh -R gowerlin/openusage` 獨立複驗 `v0.6.33`（非 draft／非 pre、Latest、3 assets、`latest.json` 0.6.33 指向 fork、run `47064405104` success @ `5496fd68`、fork tag 只多 `v0.6.33`；push 前隱私掃描 PASS）。PLAN-008 DONE；新增 A-2（使用者安裝實測）。T0078 收尾 commit 與塔台 commit 未 push。
- D132：A-2：完成——使用者安裝 `v0.6.33` 實測 Antigravity 與 Copilot 通過 → BUG-017、BUG-020 CLOSED。熱區 BUG 全部 CLOSED。
- D133：U-7：A → 照 BAT（D176）做公開 repo 去識別化：`_local-rules.md` 規則、本機 `.private/deid-patterns.md`（`.gitignore` 擋）、push 前掃描；目前追蹤的 11 檔改代稱（家目錄路徑 27 處＋帳號名、email 片段各 1）；不改寫歷史。
- D134：U-8：A → push `5496fd68..238a5d56`（4 個塔台收尾 commit，掃描全 0）。

---

## ⏳ 待處理事項
- BUG-001：CLOSED；使用者安裝測試確認 T0031 解決 native title bar / deactive 問題。
- BUG-002：CLOSED；使用者安裝測試確認背景 shell 不再顯示終端視窗。
- BUG-003：CLOSED；使用者安裝測試確認 System Tray icon 正確。
- PLAN-003：DONE；T0021 Tauri runtime macaron theme persistence 已通過；T0020 使用者安裝測試已驗收。
- PLAN-002：DONE；T0017 Tauri runtime language persistence 已通過；T0016 使用者安裝測試已驗收。
- BUG-004：CLOSED；使用者安裝 `v0.6.26` 實測通過。
- BUG-005：CLOSED；使用者 `v0.6.27` 實測通過。about-dialog / side-nav 由 T0035 處理。
- 無 Windows release 阻塞待辦。
- 後續小問題已排單（D076）：T0045–T0048。
- PLAN / BUG 追蹤已啟用；EXP 追蹤尚未啟用。

---

## 🔍 環境快照
> 最後掃描：2026-12-03 14:10 (UTC+8)

| 偵測項 | 狀態 | 備註 |
|--------|------|------|
| BMad-Method | ❌ | 未偵測到 `_bmad/` |
| ECC 學習 | 🚫 退場 | v6 起 ECC Level 1 退場；`~/.claude/homunculus/` 已不存在 |
| bmad-guide skill | ✅ | 可用（methodology `auto` → bmad adapter） |
| mem0 | 🚫 不啟用 | 依 R-G004，本專案 local rules 無例外紀錄 |
| 終端環境 | ✅ BAT | PowerShell 可見 BAT env |
| BAT 終端 | ✅ 可派發 | `BAT_SESSION=1`、PORT／TOKEN（已設定）／TERMINAL_ID／WORKSPACE_ID 齊全；無 `BAT_TOWER_TERMINAL_ID`；helper `BAT_HELPER_DIR` = `C:\Program Files\BetterAgentTerminal\resources\scripts` |
| ct-exec | ✅ | 已安裝 |
| ct-done | ✅ | 已安裝 |
| ct-status | ✅ | 已安裝 |
| ct-evolve | ✅ | 已安裝 |
| ct-insights | ✅ | 已安裝 |
| ct-fieldguide | ✅ | 已安裝 |
| ct-help | ✅ | 已安裝 |
| _archive/ | ✅ | 2026-10-15 歸檔 37 張；熱區 T0032–T0072（41 張）、BUG-004～019、PLAN-004～007，皆已滿 7 天可歸檔 |
| _playbooks/ | 📋 | 未建立 |
| _decision-log | 🆕 | 未建立（決策在本檔 § 決策日誌）；v6.5.2 起回答 U-n／A-n 時自動建立 |
| 跨專案參照 | 📋 | 無關聯 |
| BUG/PLAN 追蹤 | ✅ | 熱區 BUG 16、PLAN 4；未結僅 BUG-017（OPEN） |
| 實驗追蹤 | 📋 | 未啟用（v6 預設開啟，但無 EXP 單） |
| 設定來源 | project | `_ct-workorders/_tower-config.yaml`；global config 不存在 |
| 能力等級 | Level 1 | Core；ECC 退場、mem0 不啟用 |
