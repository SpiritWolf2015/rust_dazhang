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
- **规则文档同步结论** → 规格门预置「倾向无需同步」，以 `tasks.md` 2.3 收尾复核为准；若判需同步须按 §14 第 2 条回到人拍板、注明日期与依据。
- **真窗口人工验收 / 打完一局验收** → 一律「未执行 / 待人工」，CPU 回归与离屏截图 MUST NOT 冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- **push / CI 双平台 / 归档** → 归人工，不标通过（`CODEBUDDY.md §4`）。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C8 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门批准由用户拍板、AI 未 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 归一化 4 处 + CPU 回归 + 1 项新增形态①反向验证（含元断言防恒真）+ 既有 `command_card_fnv_tests.rs` 的 R1.4 反向验证回归全绿 + 门禁 + 本地中文提交完成，`critic` 代码门 `blocker = 0`；`grep -n "InputAction::Train\|InputAction::Build" crates/w3-client/src/app.rs` 无命中，A 组组合夹具全绿（不冒充 A 组被删除）。
5. 不把「CPU 回归全绿」写成「真窗口验收通过」；不把「design 引用 `R-x.y`」冒充「规则已实现」；不把「A 组夹具保留」冒充「两路径并存」。

## 规则文档同步

- 结论（**规格门预置，以 `tasks.md` 2.3 收尾复核为准**）：倾向**无需同步** `docs/references/WC3-MELEE-RULES.md`。依据：本 change 是装配层输入映射归一（4 处物理键 / HUD 兼容动作改走既有 `Hotkey` 链），不改任何 `R-x.y` 规则的机制语义 / 状态标记 / 编号，不改 §13.7 现状补记（该节已把 `B`→`Build`、`T`→`Train` 登记为「开发夹具期自定义键位」差距并写明「由后续独立 change 承接」，本 change 正是承接、如需补记按 §14 第 2 条回到人拍板）、不新增 / 重排 S / `R-x.y` 编号、不改 §15 变更记录、不改参考项目数量（仍五个）；四件套 `design.md` 引用 `R13.x` / `R1.4` / `R10.5` / `R12.4` 只作**需求依据**（`CODEBUDDY.md §9` / 附录三态判定），MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- 预置结论若为收尾复核推翻（判需同步）：**仅在 R13 覆盖行末列与 §15 变更记录追加「B/T 归一实现状态」**，MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号；真窗口 8.x 人工清单保持「未执行 / 待人工」、不标通过；按 `WC3-MELEE-RULES.md` §14 第 2 条回到人拍板、注明日期与依据、不静默改规则。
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
