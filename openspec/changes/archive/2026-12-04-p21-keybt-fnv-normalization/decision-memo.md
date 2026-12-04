# 决策纪要 — `p21-keybt-fnv-normalization`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。
> 本纪要不在四件套指纹集合内（`tools/verify_all.py:175-195`），改它不触发 `CODEBUDDY.md §8` 规格解锁。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **p20 代码门 `critic` residual R1 是本 change 的触发点**：`app.rs:923`/`:932`（`KeyT`/`KeyB`）与 `:769-770`（HUD 兼容 `CommandAction::Train/Build`）直连 `InputAction::Train/Build` → `input.rs:824`/`:843` 产 `unit_def: DEFAULT_UNIT_DEF=1` / `COMPAT_BUILD_UNIT_DEF=4` 合成段 `Train`，绕过注入 catalog；批次 C/D 的 FNV 回归只测 `Hotkey('b')`，未测 `KeyB`/`KeyT`。**如实限定（收尾代码门 R1）**：`app.rs:764` 优先取 `interaction.command_hotkey`、且 `hud.rs:1457-1458` 成对写入 `command_hotkey` 与 `command_action`，故 HUD 兼容回退两臂当前生产不可达；真窗口活的旁路仅物理键 `KeyT`/`KeyB`，归一 4 处为防御性覆盖，不据「4 处」声称 4 条都在运行时产合成段 `Train` | `openspec/changes/p20-fnv-melee-rewrite/decision-memo.md` 收尾 5.3 台账 R1；`crates/w3-client/src/app.rs:923,932,769-770`；`crates/w3-client/src/input.rs:824,843`；p20 收尾提交 `3bfad58` |
| C2 | **用户明确拍板「另起 change 归一化 KeyB/KeyT」**：p20 规格已锁定（`status: approved` + 指纹 `ea3fcf56…`），不得在原 change 内改行为、不得 self-approve | 用户 2026-12-04 会话指令「已推送。另起 change归一化 KeyB/KeyT」（**仓库外证据 / 人工拍板项**）；`openspec/changes/p20-fnv-melee-rewrite/decision-memo.md`「## 规格门」；`tools/verify_all.py::spec_gate_check()` |
| C3 | **既有 `KeyM` 已示范归一形态**：`KeyM` → `InputAction::Hotkey('m')` → `InputState::apply` 的 `Hotkey` 分支 → `key_actions` → `apply_card_command`；本 change 无需新增键位 / 命令面 | `crates/w3-client/src/app.rs:969-971`；`crates/w3-client/src/input.rs:866-874`；`crates/w3-client/src/input.rs:1085-1123` |
| C4 | **键表已含 `b`/`t` 绑定**：`Worker` 卡 `'b'`=`OpenBuildMenu`、`Producer` 卡 `'t'`=`OpenTrainMenu`、子卡第二键 `CardCommand::TrainUnit { unit_def }`（目标由 `table_target` / FNV 目录派生）；`Main` 卡无 `b`/`t` 绑定时 `Hotkey` 分支显式返回空命令 | `crates/w3-client/src/melee/command_card.rs:279,296,325-385,388-408`；`crates/w3-client/src/input.rs:869-873` |
| C5 | **A 组夹具直接调用 `InputAction::Train/Build`，且断言只匹配 `Train { .. }` 形状、不锁具体 `unit_def`**：枚举变体与 `input.rs` 两分支 MUST 保留（p20 C11 A 组零退化） | `crates/w3-client/tests/interaction.rs:437,472,516,814`；`crates/w3-client/tests/melee_loop.rs:373-384`；`crates/w3-client/src/input.rs:334-352,824,843`；`openspec/changes/p20-fnv-melee-rewrite/decision-memo.md:22`（p20 C11） |
| C6 | **规则基线**：R13.2 明确 `B`=「建造（打开建造子菜单，见 R13.3）」；R13.3「两级 chords 是需求，不是可选便利」；R13.6「键盘与命令卡点击走同一输入翻译与命令生成处」；§13.7:324 已把 `B`→`Build`、`T`→`Train` 登记为「开发夹具期自定义键位」差距并写明「键位对齐与 R13.6 回归由后续独立 change 承接」 | `docs/references/WC3-MELEE-RULES.md:259-263,274,284-289,312-318,320-324` |
| C7 | **确定性基线**：`w3-core` 零改动、三版本号 17 / golden hash `0xdefcd1bb1abd39b1`、determinism 31 passed；纯表现层输入映射不进权威状态 / 哈希 / 快照 | `crates/w3-core/src/snapshot.rs:138-139`；`crates/w3-net/src/packet.rs:85`；`cargo run -p w3-core --example golden_hash` 输出；p20 收尾 `3bfad58` 门禁记录；ADR 0002 / R10.5 / R12.4 |
| C8 | **参考矩阵仅命中 T5**：`reference-researcher` 2026-12-04 只读核实（五项目本机均可读）：T5 `godot_warcraft3`（MIT）给「热键表归一 / 两级建造子菜单 / 数值读 Def」结构；T1/T2/T3/T4/T6/T7 不命中（T5 禁引 `ConcordRTS`）；参考缺口「FNV 空间下快捷键目标取键」五项目无直接答案 | `docs/references/UPSTREAM.md:100-122,109,110,114,118-121`；`reference-researcher` 会话报告（2026-12-04）；`design.md`「## 参考项目对照」 |

## 拍板决策（含被否备选与理由）

- **P1 采 D1「四个映射点归一为 `InputAction::Hotkey('b')`/`Hotkey('t')`」**，不动 `input.rs` 的 `Hotkey` / `apply_card_command` 既有实现。锚：C1 / C3 / C4 / C6。被否：① 保留 `InputAction::Train/Build` 但把 `unit_def` 改由 `self.catalog` 查表（否决：仍是第二条真值源、缺类别须静默回退违反「显式失败不静默降级」硬红线 `openspec/config.yaml:45`、放置态语义易分叉）；② 在 `Train/Build` 分支内转发 `apply_card_command`（否决：动作枚举与卡命令耦合、A 组 `Train {..}` 形状变化、未解决绕过 `key_actions` 的结构问题）；③ 删除 `KeyB`/`KeyT` 物理绑定只留点击（否决：丢键盘入口、§13.7 要求键位对齐由后续 change 承接、R13.2 把 `B` 列为需求基线键）。
- **P2 采 D2「`InputAction::Train/Build` 变体与 `input.rs` 两分支一字不改、仅作 A 组夹具」**。锚：C5 / p20 C11。被否：删除两变体并改写 A 组 5 处测试（否决：破坏 A 组集成夹具、违反 `CODEBUDDY.md §5` / ADR 0002 §8，且生产链路已不产生它们、无收益）。
- **P3 采 D3「行为变化经规格门由人拍板」**：归一后 `Main` 卡按 B/T 显式空命令、`Worker`/`Producer` 卡走两级 chords，废除旧「直接产一个合成段 `Train`」。锚：C4 / C6。被否：保持旧行为只把 `unit_def` 换成 FNV 键（否决：与 R13.2 / R13.3 冲突，§13.7:324 已把该行为登记为待纠正差距）。**注意：本项是方案推荐，不是「用户已确认」**——B/T 行为变化的可接受性仍待规格门人拍板（见待确认项）。

## 被否方向台账

- **V1 双真值源并存（物理键直连动作 + 动作内查 catalog）** → P1 被否①；「汇入同一输入翻译链」是 R13.6 硬要求，并存会重演 p20 R1 的旁路。若前提变化（如 `InputAction` 被彻底废弃）MUST 整体重估、不沿用旧否决。
- **V2 删除 `InputAction::Train/Build` 枚举变体** → P2 被否；p20 C11 A 组白名单（`openspec/changes/p20-fnv-melee-rewrite/decision-memo.md:22`）与 A 组 5 处集成夹具为前提。
- **V3 用「按 B/T 直接产 `Train`、仅换 FNV `unit_def`」代替两级 chords** → P3 被否；R13.2 / R13.3 / §13.7:324 为前提，若用户拍板不接受行为变化则整体重估、不静默改规则（§14 第 2 条）。
- **V4 沿用「1.0 砍流程加速」口径跳过规格门直接开工** → 用户明确「另起 change」、且会话记忆 `feedback_speed_scope.md` 要求非 1.0 目标迭代不得外推砍流程；本 change 走完整 OpenSpec 流程（proposal → specs → design → tasks + 决策纪要 + 参考对照 + 规格门 + 代码门）。
- **V5 D4 只做集成测试、不做改坏验红** → D4 被否备选（`design.md:50`）；`CODEBUDDY.md §5` 要求涉及命令目标 / 确定性输入链的回归 MUST 证明缺陷态失败、修复后通过，D4 属门禁必做而非待拍板方案空间，故不单列 P 项、在此台账补登映射对称。若前提变化（回归不涉及命令链）MUST 整体重估。

## 待确认项（如实标注，不冒充已拍板）

- **规格门批准记录** → **已确认（2026-12-04）**：用户经 `AskUserQuestion` 拍板「批准规格门」，「## 规格门」已回填 `status: approved` + 指纹 `e6ec9aaa…` + `approved_by` + `date`；AI 未 self-approve、未拿沉默当授权（`CODEBUDDY.md §8` / §9）。规格已锁定，可按 `tasks.md` 开工。
- **D3 行为变化的可接受性** → **已确认（2026-12-04）**：用户经 `AskUserQuestion` 拍板「接受两级 chords」——`Main` 卡按 B/T 不产命令、`Worker`/`Producer` 卡走 R13.3 两级 chords，废除旧「按 B/T 直接产一个合成段 `Train`」。四件套按 D3 既定口径实施，不要求再回查规格门（§8 锁定后正文未改动）。
- **参考缺口 D1 取键策略的人工确认** → **已确认（2026-12-04，随规格门批准一并拍板）**：五个参考项目无「FNV 空间下物理键归一 / 消除合成段旁路」直接答案；本 change 复用 p20 既有 `CommandCatalog::from_definitions`、不臆造新策略（C8 / `design.md` 参考缺口）。
- **规则文档同步结论** → **已确认（2026-12-04，`tasks.md` 2.3 收尾复核）**：无需同步 `WC3-MELEE-RULES.md`，详见「## 规则文档同步」终态结论与依据（`git diff` 为空）；替代分支（判需同步须按 §14 第 2 条回到人拍板、注明日期与依据）未触发。
- **真窗口人工验收 / 打完一局验收** → 一律「未执行 / 待人工」，CPU 回归与离屏截图 MUST NOT 冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- **push / CI 双平台 / 归档** → 归人工，不标通过（`CODEBUDDY.md §4`）。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C8 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门批准由用户拍板、AI 未 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 归一化 4 处 + CPU 回归 + 1 项新增形态①反向验证（含元断言防恒真）+ 既有 `command_card_fnv_tests.rs` 的 R1.4 反向验证回归全绿 + 门禁 + 本地中文提交完成，`critic` 代码门 `blocker = 0`；`grep -n "InputAction::Train\|InputAction::Build" crates/w3-client/src/app.rs` 无命中，A 组组合夹具全绿（不冒充 A 组被删除）。
5. 不把「CPU 回归全绿」写成「真窗口验收通过」；不把「design 引用 `R-x.y`」冒充「规则已实现」；不把「A 组夹具保留」冒充「两路径并存」。

## 规则文档同步

- **收尾复核结论（`tasks.md` 2.3，2026-12-04 本机实跑）：确认无需同步** `docs/references/WC3-MELEE-RULES.md`，规格门预置的「倾向无需同步」结论成立，未被推翻。依据：本 change 是装配层输入映射归一（4 处物理键 / HUD 兼容动作改走既有 `Hotkey` 链），不改任何 `R-x.y` 规则的机制语义 / 状态标记 / 编号；`git diff -- docs/references/WC3-MELEE-RULES.md` 实测为空；§13.7:322 已写明「键位对齐与 R13.6 回归由后续独立 change 承接」、:324 已把 `B`→`Build`、`T`→`Train` 登记为「开发夹具期自定义键位」差距、:327 现状补记已如实登记 p9 承接命令卡 / 两级 chords / R1.4 回归，本 change 正是该承接链路的装配层收口，不需再补记；不新增 / 重排 S / `R-x.y` 编号、不改 §15 变更记录、不改附录覆盖对照、不改参考项目数量（仍五个）。四件套 `design.md` 引用 `R13.x` / `R1.4` / `R10.5` / `R12.4` 只作**需求依据**（`CODEBUDDY.md §9` / 附录三态判定），MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口 8.x 人工清单保持「未执行 / 待人工」、不标通过。
- 规格门预置的替代分支（收尾复核若推翻、判需同步）：**仅在 R13 覆盖行末列与 §15 变更记录追加「B/T 归一实现状态」**，MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号；按 `WC3-MELEE-RULES.md` §14 第 2 条回到人拍板、注明日期与依据、不静默改规则。本分支**未触发**（收尾复核确认无需同步）。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 含 `R\d+` 的玩法 change 校验本小节存在且非空；本 change 已按 C6 引用规则编号，`status` 拍板后为 `approved`，本小节保持非空。语义真实性由 `critic` 清单第 13 项复核，机械门禁只校验结构、不冒充语义验证。

## 成文修订台账（第一轮 critic 复核，2026-12-04）

> 小节命名约束：本标题 MUST NOT 以 `规格门` / `规则文档同步` / `承重约束` / `拍板决策` / `待确认项` / `省略说明` 任一门禁前缀开头——`tools/verify_all.py:135-140` 的 `memo_section_body()` 按 `startswith(prefix)` 返回**首个**匹配小节，以 `规格门` 开头的附加小节会遮蔽规范「## 规格门」小节、使 `spec_gate_check()` 把 `status` 读成 `None`（第二轮 `critic` B1 实测）。规范「## 规格门」小节须保持为文件内首个 `规格门` 前缀小节。

只读 `critic` 第一轮规格门报告结论 `blocker = 2`、`residual = 6`；未发现确定性契约 / 状态所有权 / 资产许可证 / 编码 / git 边界 / `w3-core` 零改动 / R1.4 可移动性 / 参考矩阵 / 规则文档同步语义真实性方面的 blocker。两 blocker 均为成文期文档一致性缺陷，按 §8 在回填 `approved` 前同步修订四件套与纪要（纪要不在指纹集合、改它不触发解锁）：

- **blocker 1（裸 C10/C11 悬空引用）**：本 change 承重约束仅 C1–C8，C10/C11 实为 p20 纪要 `:21`/`:22`，本 change 内无定义。处置：四件套内所有 C10/C11 补 `p20` 限定与 `openspec/changes/p20-fnv-melee-rewrite/decision-memo.md:21/:22` 锚；`design.md:30`、`decision-memo.md` P1 被否① 的「缺定义显式报错」改用真实依据「显式失败不静默降级」硬红线 `openspec/config.yaml:45`（p20 C10 同源）；`spec.md:19` 归档后会进主 spec 的裸 `C11` 直接删去、改标 `R13.6 / R13.2`（顺带补 R5① 的规则编号）；`proposal.md:12`、`design.md:9/34/36/56`、`tasks.md:7`、`decision-memo.md` C5/P2/V2 全部限定。
- **blocker 2（ADDED Requirement 计数 1 条 vs 3 条）**：`spec.md` 实测 3 条 `### Requirement:` / 7 个 `#### Scenario:`，主 spec `command-hotkeys` 现 12 条、p20 delta 1 条。处置：`design.md` Migration Plan 改「3 条」并写清 12 → 13（p20）→ 16（p21）；`tasks.md` 2.5 / follow-up 同步写「复核 3 条 ADDED Requirements 已并列追加」。
- **residual R1（4 个映射点叙述夸大 / 仅静态 grep）**：`decision-memo.md` C1、`tasks.md` 1.1 如实登记「`app.rs:764` 优先取 `interaction.command_hotkey`、`hud.rs:1457-1458` 成对写入，HUD 兼容回退两臂当前生产不可达，归一 4 处为防御性覆盖、真窗口活的旁路仅物理键 `KeyT`/`KeyB`」；`tasks.md` 1.1 补正向单测断言 4 处确产 `Hotkey('t')`/`Hotkey('b')`。
- **residual R2（停止条件「两类」形态①）**：`decision-memo.md` 停止条件 4 改「1 项新增形态①反向验证（含元断言防恒真）+ 既有 `command_card_fnv_tests.rs` 的 R1.4 反向验证回归全绿」，与 `tasks.md` 1.3 / `spec.md:33` / `design.md` D4 的单数口径一致。
- **residual R3（D3 Main 卡空命令缺专属断言）**：`tasks.md` 1.2 补 `Main` 卡 `Hotkey('b')`/`Hotkey('t')` 返回空命令、不静默降级、不产 `Train` 的断言，锁住 D3 不回退。
- **residual R5**：① `spec.md:19`/`:33` 两个 Scenario 标题补 `R13.6 / R13.2`、`R13.1 / R13.3`；② 「A 组夹具零退化」/「内核零改动」Scenario 归属为成文期选型、critic 明确不按 blocker 处理，如实登记为已知 residual、不重排 Requirement 结构（避免牵动归档后主 spec 形状）；③ `design.md` D4 被否备选补 `decision-memo.md` V5 台账，注明 D4 属 `CODEBUDDY.md §5` 门禁必做、非待拍板方案空间。
- **residual R6（ConcordRTS 锚行号）**：`design.md:68` 的 `README.md:3` 改 `ConcordRTS/README.md:30` 并补策略锚 `UPSTREAM.md:112`（T7「README 自述不得当本项目已验证事实」）；结论实质不变（不取证 / 不作已验证事实 / GPL-3.0-only 同族 / T5 禁引）。
- **residual R4（版本号文本滞后）如实登记、不在本 change 修订**：`spec.md:41` 写 `SNAPSHOT_VERSION`（当前 17）与代码 `snapshot.rs:138-139` / ADR 0003:174 一致、四件套内部一致；`config.yaml:13`/`:59` 与 `CODEBUDDY.md §5` 仍写「当前 12」是**非本 change 引入的存量滞后**，已由 p20 纪要 `:54` 登记「交后续独立 change 订正」，本 change 不改、不冒充已订正、不计入 p21 指纹。

修订只动 `proposal.md` / `design.md` / `specs/command-hotkeys/spec.md` / `tasks.md` 四份成文文档与 `decision-memo.md`，未 apply 任何实现代码。

**第二轮 `critic` 规格门复审（只复审改过的部分，§9 最多两轮已用满）结论**：两个原 blocker **均已消除**（Q1 全目录 C10/C11 命中皆带 p20 限定、`specs/**` + `proposal.md` 无裸引用；Q2 `design.md:78` / `tasks.md:18,23` 的 3 条 / 12→13→16 与 `spec.md` 实测一致）；Q3 新锚全部真实可打开（`config.yaml:45`、p20 纪要 `:21/:22`、`UPSTREAM.md:112/114`；`ConcordRTS/README.md:30` 本机可只读打开、R6 锚成立）；Q4 各 residual 处置如实、未修成新不一致；Q5 除下述 B1 外无新 blocker；Q6 `validate --strict` valid / 编码 650 files OK / 指纹 `e6ec9aaa…` 逐字一致 / memo 不在指纹哈希集合。**但复审发现本轮新引入 1 个 blocker B1**：本小节初稿标题「## 规格门第一轮 critic 复核与成文修订（2026-12-04）」以 `规格门` 开头且排在规范「## 规格门」小节之前，`tools/verify_all.py:135-140` 的 `memo_section_body()` 按 `startswith(prefix)` 返回**首个**匹配，会把 `spec_gate_check()` 读到的 `status` 变成 `None`，导致人拍板回填 `approved` + 指纹后门禁永久恒红、`rule_doc_sync_check()` 被静默跳过（fail-open 弱化）。

- **B1 修复（memo-only，指纹不变）**：小节标题改为「## 成文修订台账（第一轮 critic 复核，2026-12-04）」、不以任何门禁前缀开头，并在小节首加命名约束说明；规范「## 规格门」恢复为文件内首个 `规格门` 前缀小节。按 §9 两轮上限**不再开第三轮完整 `critic`**，由本机机械验证 + 反事实留痕替代，交规格门拍板人复核。
- **B1 修复验证（2026-12-04 本机实跑）**：全量 `python tools/verify_all.py` 唯一 `[fail]` 回到 `p21-keybt-fnv-normalization: invalid spec gate status 'pending'`（fail-closed 预期，不再是 `status None`），`Totals: 42 passed, 0 failed (42 items)`；`python tools/verify_all.py --fingerprint p21-keybt-fnv-normalization` = `e6ec9aaac0b8e3f7a5124350f46bf6b0e6b7926a3d53c6d1ab90296c8b832bc1`（memo-only 改动不改指纹）；`python tools/check_encoding.py` = 650 files OK。
- **反事实验证（临时副本，不碰仓库文件、不 self-approve）**：在 `tempfile.TemporaryDirectory()` 复制本 change、把副本 `decision-memo.md` 的 `- status: pending` 字节级替换为 `- status: approved` + `- fingerprint: e6ec9aaa…` + `approved_by` / `date`，将 `va.CHANGES_DIR` 指向副本后调 `va.spec_gate_check()` → 读到 `gate status = approved`、`fpr matches = True`、打印 `[check] spec gate OK`、返回 `True`；副本销毁后仓库 `## 规格门` 小节仍为 `status: pending`、`git diff` 无污染。证明 B1 修复后人工批准能真正让门禁转绿。

第二轮复审结论：**两原 blocker 消除、B1 已修复并经反事实验证，可交人拍板批准规格门**；确定性契约 / 状态所有权 / 资产许可证 / 编码 / git 边界 / `w3-core` 零改动 / R1.4 / 参考矩阵第 12 项 / 规则符合性第 13 项 / `status: pending` 如实性 / AI 未 self-approve 均无 blocker。

## 规格门

- status: approved
- fingerprint: e6ec9aaac0b8e3f7a5124350f46bf6b0e6b7926a3d53c6d1ab90296c8b832bc1
- approved_by: 用户（2026-12-04 会话，经 `AskUserQuestion` 拍板「批准规格门」并一并确认「接受两级 chords」D3 行为变化）
- date: 2026-12-04
- reason: 四件套成文 + `reference-researcher` 参考对照报告完成；两轮 `critic` 规格门复审已完成（第一轮 `blocker = 2` / `residual = 6` 全部按 §8 同步修订，第二轮只复审改过的部分、确认两原 blocker 消除；第二轮新引入的 B1 小节标题遮蔽已修复并经全量门禁 + 临时副本反事实验证，详见「## 成文修订台账」）。按 §9 两轮上限不再开第三轮完整 `critic`。用户 2026-12-04 拍板批准规格门、接受 D3 行为变化、确认参考缺口取键策略；此后**规格锁定**，四件套正文若再改动须按 §8 同步回查其余三份、重算指纹并重走规格门。批准由用户作出，AI 未 self-approve、未拿沉默当授权。

## 实施与证据（2026-12-04，本机实测登记）

规格门批准后按 `tasks.md` 组 1 → 组 2 顺序 apply，未改动任何四件套正文（指纹 `e6ec9aaa…` 全程锁定不变），`w3-core` / `w3-net` / `w3-relay` / `w3-content` / `w3-render` 零 diff。

- **1.1 四处映射归一**：`crates/w3-client/src/app.rs` 的 `KeyT`（`:926`）→ `InputAction::Hotkey('t')`、`KeyB`（`:935`）→ `Hotkey('b')`、HUD 兼容回退 `CommandAction::Build`（`:771`）→ `Hotkey('b')`、`Train`（`:772`）→ `Hotkey('t')`；`InputAction::Train/Build` 枚举变体与 `input.rs:824/843` 两分支**一字不改**（A 组夹具白名单）。判据：`grep "InputAction::Train\|InputAction::Build" crates/w3-client/src/app.rs` 无命中、`cargo check -p w3-client --lib` exit 0。如实登记：`app.rs:764` 优先取 `interaction.command_hotkey`、`hud.rs:1457-1458` 成对写入，HUD 兼容回退两臂当前生产不可达，归一 4 处为防御性覆盖。
- **1.2 / 1.3 / 1.4 新增 `crates/w3-client/src/keybt_fnv_tests.rs`**（挂 `app.rs` 末尾 `#[cfg(test)] #[path]`，A 组内联合成零资产 fixture、FNV-1a 32 生成 12 键 / 5 建筑 + 7 可移动 / 注入 `is_worker`）：7 个回归全绿、零 warning。① 源码级正向断言「4 处确产 `Hotkey('t')`/`('b')`」+ 元断言 `KeyM` 形态不退化；② `Hotkey('b')` 开建造子卡、第二键 / 放置态 / 定点 `Train` 目标全部命中 `FrozenDefinitions`、`trained_def_ids()` 非空且为键子集；③ `Hotkey('t')` 开训练子卡、产可移动目标命中定义；④ D3 专属断言 `Main` 卡键表无 `b`/`t`、`Hotkey('b')`/`('t')` 空命令、不降级、不产 `Train` / 放置；⑤ 双实例一致；⑥ 形态①反向验证：缺陷态直连 `InputAction::Build`（产 `unit_def: 4` 合成段常量）真经 `InputState::apply` → 判据「目标命中当前对局定义」必失败、正式归一态必通过，元断言证明 `4` 不在 FNV 键集、判据非恒真；⑦ R1.4：`b`/`t` 链路命令面不含 `Move`、键盘 `M` 仍只为可移动单位生成 `Move`（建筑 `HALL` 不生成）。
- **改坏验红（A-B 对照，`CODEBUDDY.md §5`）**：临时把 `app.rs` 的 `KeyT` 字节级回退为 `self.report_input(InputAction::Train)`，跑 `app_four_mapping_points_normalized_to_hotkeys` → `FAILED`（`reason=key_t_produces_hotkey_t`, left=0），`defect_exit=101`；随后从备份字节级恢复，`grep` 只剩归一形态、无 `InputAction::Train`，`git diff` 为空、代码未被污染。证明源码级正向断言真能失败、非恒真。
- **2.1 A 组组合夹具零退化**：`interaction` / `melee_loop` / `melee_loop_stages` / `command_hotkeys` / `p8_hud_presentation` / `fog_of_war_hud` 全绿（`fixtures_exit=0`）；`cargo test -p w3-client --lib` 138 passed 零 warning；`--lib fnv_` 31 passed（含既有 `command_card_fnv_tests.rs` 反向验证）。
- **2.2 全量门禁**：`cargo fmt --all` / `--check` exit 0；`cargo test --workspace` exit 0；`cargo test -p w3-core --test determinism` 31 passed；`cargo run -p w3-core --example golden_hash` → `final_hash=0xdefcd1bb1abd39b1`（不变）；`check_encoding.py` 651 files OK；`check_source_conventions.py` 251 files OK；`check_code_budget.py` `over_limit_files=0 / functions=0 / ratchet_entries=0`（新增最大文件 `keybt_fnv_tests.rs` 在阈值内）；`verify_all.py --fingerprint` = `e6ec9aaa…` 与规格门记录一致；全量 `verify_all.py` `Verification OK` / `verify_exit=0` / `spec gate OK` / `rule doc sync OK`。>500 字 requirement 类 WARNING 为存量主 specs、如实标注不冒充无告警。全程 `CARGO_BUILD_JOBS=1` 串行链接、未触发 Windows MSVC `LNK1102` 内存波动、不冒充默认并行即全绿。
- **2.3 规则文档同步收尾**：确认无需同步 `WC3-MELEE-RULES.md`（见「## 规则文档同步」，`git diff` 为空、§13.7:322/:324/:327 现状补记已承接）。
- **已知边界 / residual 如实登记**：真窗口按 B/T 的人工观察与「打完一局 1v1 Melee」验收归人工、不标通过；`melee` example 的 `AiScript::from_definitions` / `MeleeDriver::from_real_match` / 精确 `EntityId → DefId` 关联 / 动态实体模型绑定仍沿用 p20 第一批边界、不冒充闭环完成；`config.yaml:13/:59` 与 `CODEBUDDY.md §5` 的 `SNAPSHOT_VERSION`「当前 12」为存量滞后、非本 change 引入、不订正；R5② 两个 Scenario 归属为成文期选型、不重排 Requirement 结构。跨平台确定性不因本 change 声称达成。

## 代码门与收尾（2.4 / 2.5，2026-12-04 本机实测登记）

只读 `critic` 代码门（全清单 1–13 项）独立复跑关键命令与证据锚，结论 **`blocker = 0`**：确定性契约（`w3-core` / `w3-net` / `w3-relay` / `w3-content` / `w3-render` / `w3-app` 零 diff、三版本号 17、golden hash 不变、排序键不变）、状态所有权 / 架构（复用既有 `Hotkey` 链、`app.rs` 生产链路零 `InputAction::Train/Build`、A 组夹具不构成第二条可玩路径）、编码与语言（fmt / encoding / conventions 全绿、新测试注释中文 / 断言英文 `reason=`）、资产法律（无 MPQ 派生资产、`local_data/` gitignored、T5 仅 `godot_warcraft3` MIT 只读）、Git 边界（仅本地改动、中文提交描述）、门禁（`Verification OK` / `spec gate OK` / `rule doc sync OK`）、四件套一致性（`e6ec9aaa…` 锁定未解锁、`decision-memo.md` 与 `tasks.md` 复选框改动不触发 §8）、参考对照第 12 项、规则符合性第 13 项（R1 可移动性不退化、规则同步语义真实、`git diff -- WC3-MELEE-RULES.md` 为空）、整体调用路径（四处归一在真窗口活的物理键旁路生效、两臂不冲突）、测试可失败性（7 个断言、形态①元断言判别力）均无 blocker。

`critic` 7 条 residual 逐条如实处置：

- **R1（2.5 本地提交待办）** → 本报告后执行本地中文提交、复跑 `git status` / `check_commit_messages.py`，即本小节收尾动作，非缺陷。
- **R2（源码级正向断言为字符串断言、无 winit 行为级测试）** → 如实登记：`include_str!("app.rs")` 的 `contains/matches` 只证明生产源码四处映射形态，MUST NOT 冒充「winit 事件运行时真实产出 `Hotkey`」；已由「4 个一行映射 + 负向断言 + A-B 改坏验红 + 其余 6 测试走真实 `InputState::apply`」多层兜底，且 HUD 兼容回退两臂当前生产不可达（C1 / tasks 1.1 已披露）。另如实声明：A-B 改坏验红由主 agent 实跑并留档，`critic` 因只读约束**未重放**、仅静态验证失败机制（count→0 必红）并独立确认恢复态无 `InputAction::Train` 残留污染。后续若重构按键层，补 `ClientApp` 键盘事件→`InputAction` 行为级夹具（属后续独立 change、不扩本 change 范围）。
- **R3（待确认项规则同步措辞时态）** → 已修：本纪要「## 待确认项」该条由「规格门预置、以 2.3 为准」改为「已确认（2026-12-04 收尾复核）无需同步，详见『## 规则文档同步』」，与终态结论一致；纯 memo 改动不触发 §8 解锁。
- **R4（§13.7 历史差距文本被 p21 事实超越）** → 如实登记为历史快照：`:322` 已声明「历史 bullet 保留、不改写」；「确认无需同步」语义真实（§14 第 5 条 / `config.yaml rules.tasks` 允许「无需同步则写明依据」、纪要 `:53` 逐项写明）。**本 change 不改规则文档**（四件套已锁定、改条文须人拍板）；归档阶段是否追加一条 §13.7「现状补记（p21 装配层收口，CPU 回归、真窗口待人工）」由人拍板。
- **R5（C 表证据锚行号漂移）** → 如实登记：C 表锚钉在规格门提交 `207b014` 状态（成文时正确），四处归一 + 2 行注释使当前行号为 `:926/:935/:771/:772`，「## 实施与证据」已用当前行号；后续可加 `@207b014` commit 限定避免跨版本误读。不冒充锚失配。
- **R6（已知边界）** → 与上「已知边界 / residual」段一致：真窗口 / 打完一局 / push / CI / 归档全部「未执行 / 待人工、不标通过」、`melee` example 接线沿用 p20 第一批边界、存量版本滞后不订正、跨平台确定性不声称达成。
- **R7（`>500 字 requirement` WARNING）** → 存量主 specs、本 change 的 `specs/command-hotkeys/spec.md` 未触发，`Totals: 42 passed, 0 failed` / `Verification OK`；交后续 spec 治理 change、不在本 change 处理。

**结论**：代码门 `blocker = 0`，确定性 / 所有权 / 架构 / 资产 / 编码 / 门禁 / 规则 / 集成一致性全清单通过；上述 7 条为 residual、如实登记不冒充已解决。2.5 本地中文提交后，push / CI 双平台 / Ubuntu 实机 / 真窗口人工观察 / 打完一局验收 / `openspec archive p21-keybt-fnv-normalization -y` 仍归人工，不标通过。
