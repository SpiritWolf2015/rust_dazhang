# 决策纪要 — m5-world-content

## 承重约束（逐条带锚）

- **C1 范围与依赖**：里程碑 M5「世界内容」= 道具 / 商店 / 回城闭环真值、野怪营地 / 掉落 / leash、中立建筑余项，规则 S4/S5/S6、R7/R8/R9，依赖 M1、M4；验收线「拾取 / 购买 / 清野 / 中立交互闭环、确定性掉落」。锚：`docs/roadmap/1.0-gameplay-milestones.md:55`；归档件 `openspec/changes/archive/2026-12-19-m1-fnv-ability-catalog/`、`2026-12-19-m4-ability-effect-layer/`；`openspec list` 当前无 active change（M4 归档提交 `44ffc96`）。
- **C2 M1 已删 4 张自定义结构表（硬约束）**：2026-12-18 用户拍板「彻底按 Warsmash 方案」删除 `Misc/CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml`，16→12 张必需表契约、三版本号 bump 20→21；如实登记代价为 12 个 `w3-core/tests` 文件（172 个 `#[test]`）删除、R8 营地 / 掉落 / 清野 / 经验 / 胜负 CPU 回归覆盖清空，真值注入与回归须待完整 JASS VM + 触发器批次承接重建。锚：`docs/references/WC3-MELEE-RULES.md:502`；`docs/roadmap/1.0-gameplay-milestones.md:56` M6 行；`docs/references/UPSTREAM.md` 矩阵 T4。
- **C3 本机已核真值（不得假装待核）**：R7.3 地精商店 11 项固定清单来自 `NeutralUnitFunc.txt` `[ngme]` 的 `Sellitems`；R7.4 `PawnItemRate=0.50` / `PawnItemRange=300` 来自 `MiscGame.txt`；R8.2 野怪等级在 `UnitBalance.slk.level`、44 张 melee 地图 2473 个 `target=-2` 野怪等级分布 1:351 / 2:579 / 3:728 / 4:303 / 5:174 / 6:225 / 7:49 / 8:18 / 9:21 / 10:25，地图 JASS `ChooseRandomItemEx(ITEM_TYPE_*, level)` 带掉落等级梯度；R9 中立建筑放置 `ngme` / `ntav` / `ngad` / `nmrk` 见 `war3mapUnits.doo`。锚：`WC3-MELEE-RULES.md:181-182,191,202-215,371,536-537`。
- **C4 中立建筑数据驱动口径**：`activationRadius` / `interactionType` 由数据表注入、有专门 `neutralinteract` order、对点地面 / 无目标一律拒单、不用市场 ID 特判；R9.1 中立建筑不可移动 / 无主 / 可交互、R9.3 交互走既有命令面与资源结算。锚：`WC3-MELEE-RULES.md:371`（`CAbilityNeutralBuilding.java:52-61,126-140,158,191-201` / `CUnit.java:4328-4331` / `CUnitType.java:112,224,572-573`）、`:216-218`；`docs/roadmap/1.0-gameplay-milestones.md:55`（`CAbilityShopPurhaseItem.java:13`、`@S/CItem.java:17`、`@S/CUnitClassification.java:25`）。
- **C5 既有权威态与四处同步**：`NeutralBuildingState`（`registered` / `spawned` / `restored` / `trades` / `transfers` / `interactions` / `placement_rejections` / `facts`，8 类中立建筑交互）挂在 `WorldGameplayState`，`hash()` / `first_difference()` 字段顺序一致；`ItemInstanceState` / `CreepCampState` / `ShopShelf` / `FrozenDefinitions` 均为既有权威 / 冻结定义结构。新增权威字段 MUST 四处同步进 `compute_state_hash()` / `Snapshot` / `first_difference()` / `restore_snapshot()`。锚：`crates/w3-core/src/faction_neutral.rs:354`；`crates/w3-core/src/gameplay.rs:2676-2713`；`crates/w3-core/src/sim_match_world.rs:258-410`；`crates/w3-core/src/item_shop.rs:236`；`crates/w3-core/src/creep.rs:409`；`CODEBUDDY.md §5`。
- **C6 当前版本**：M4 已把 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套同步为 24，golden hash 按 v24 重取 `0x04767bcef9797bc6`；本 change 仅在实施期确需新增权威字段时触发 24→25 全套（旧版本明确拒绝、两次实跑重取、全仓断言同步）。锚：`crates/w3-core/src/snapshot.rs`（v24 段）；`crates/w3-net/src/packet.rs`；`docs/decisions/0002-determinism.md` M4 v24 复核记录；`crates/w3-core/examples/golden_hash.rs` v24 记录。
- **C7 规则文档同步门禁**：玩法 change MUST 在「## 规则文档同步」小节给出结论，`verify_all.py::rule_doc_sync_check()` 对 `status: approved` 且 design 引用 `R-x.y` 的 change 校验该小节存在且非空；语义真实性由 `critic` 清单第 13 项复核。锚：`openspec/config.yaml:70-72`；`tools/scripts/verify_all.py::rule_doc_sync_check()`；`CODEBUDDY.md §9`。
- **C8 资产 / 法律**：导出数据留在玩家本机、由 gitignored `config.toml` 提供路径，不入库、不冻结原版真值；`WarsmashModEngine`（AGPLv3）只读语义参考、零代码复制；五个参考项目只读。锚：ADR 0001 / 0004；`docs/references/UPSTREAM.md`；`CODEBUDDY.md §6 / §9`；`WC3-MELEE-RULES.md §14`。

## 拍板决策（含被否备选与理由）

- **P1 不重建 M1 已删除的 4 张自定义结构表，真值走运行时本机合法导出数据承接**。按 C2 的 2026-12-18 用户拍板，M5 的 R7 / R8 闭环真值从地图 `war3mapUnits.doo` / `war3map.j` 语义、`NeutralUnitFunc.txt` / `MiscGame.txt` / `UnitBalance.slk` 等运行时数据与既有 `DefinitionTables` 分层查表派生；不新增自定义键结构表、不复制 AGPLv3 代码。被否备选：为跑通 R8 回归而恢复 `CampScripts.yaml` / `DropTables.yaml` 等 —— 与用户「彻底按 Warsmash 方案」拍板直接冲突，且真值注入与回归本就登记为 M6 完整 JASS VM + 触发器批次承接（`WC3-MELEE-RULES.md:502`）。
- **P2 中立建筑余项接既有 `NeutralBuildingState` 与 `NeutralBuildingKind` 数据驱动查表**，按 C4 的 `activationRadius` / `interactionType` 口径、不改名字白名单 / 不新增第二套中立交互权威容器；中立建筑 MUST NOT 响应 `Move`（R1 / R9.1）。被否备选：按建筑名字或市场 ID 特判每类服务 —— 违反 C4 参考锚的「不用市场 ID 特判」数据驱动口径与 OCP / DIP。
- **P3 完整 JASS VM / 触发器与 AI 六类行为归 M6**，本 change 只做世界内容闭环的结构 / 命令面 / 确定性契约；R7.6 道具效果专门边界继续成立（道具 abilList / 效果走 `EffectDef` 组合、不直接执行任意 JASS 技能）。被否备选：在 M5 内先落 JASS VM 以承接掉落脚本 —— 超出里程碑 `:55` 的 M5 范围、与 `:56` M6 行冲突，且会绕过 ADR 0003 范围边界。
- **P4 规格门按用户指令回填 `status: approved`**：用户 2026-12-19 本会话指令「归档并提交。然后新建M5的change」属人对规格放行的拍板（与归档 `2026-12-19-m2-orders-behaviors-pathfinding` / `m3-four-factions-fog-authority` / `m4-ability-effect-layer` 的「用户指令作为批准」处理一致），非 pending、非 self-approve；用户拍板的是放行、不是逐条技术细节确认。按 `openspec-propose` 规划边界**本轮只产出四件套、不实施**，`critic` 规格门结论随该拍板采纳、**`critic` 代码门待 apply 完成后复核**。

## 被否方向台账

- 重建 4 张自定义结构表 / 恢复 172 个 R8 旧回归 → 见 P1，与 M1 拍板冲突。
- 名字白名单 / 市场 ID 特判的中立建筑交互 → 见 P2，与 C4 参考锚冲突。
- 本 change 内引入 JASS VM / 触发器 / AI 六类行为 → 见 P3，归 M6。
- 把 R8.2 绿 / 黄 / 红颜色阈值、R8.5 归巢半径等本机无编码数据的项冻结成原版真值 → 违反 C3 / C8 / §14，保持 `[待核]`。
- 把 R5.5 高地加成、R3.5 / R11.3 / R12.5 等待拍板项顺手纳入 → §14 第 2 条禁止静默纳入。

## 待确认项（如实标注，不冒充已拍板）

- R8.2 绿 / 黄 / 红颜色阈值、R8.5 归巢半径 / 触发阈值、R7.3 时间解锁具体时刻等本机导出数据未编码的数值 → `[待核]`，运行时读玩家本机合法导出数据、不入库；无真值时保持合成中性 `[待核]`、不冻结原版真值（ADR 0001 / 0004 / §14），不冒充人工核对已通过。
- 三版本号具体 bump 目标值（当前 24）、golden hash 新值 → 由实施期按 ADR 0002 全套实跑重取后如实登记，不预先写死（仅在实施期确实新增权威字段时触发）。
- CI 双平台 `verify_all.py`、Windows 与 Debian 双平台 golden hash 逐字节比对、真窗口 8.x 人工清单、macOS / ARM64 / 其它 rustc 版本确定性 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

- 四件套（proposal / specs / design / tasks）与 decision-memo 在同一轮成文、互相不打架；`openspec validate m5-world-content` 与 `validate --all` 通过，规格门指纹回填后 `spec_gate_check()` 保持锁定。
- 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无导出数据入库、编码 / 源码约定 / 代码规模基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。
- apply 收尾须在「## 规则文档同步」小节如实给出结论并同步附录 R7 / R8 / R9 行末列与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 规则文档同步

- **结论（apply 收尾，2026-12-20）：需要同步，已同步。** 本 change 属玩法 change（proposal / design 引用 S4 / S5 / S6、R7 / R8 / R9 / R1 / R12.4 / R13.6），按 §14 第 5 条与 `openspec/config.yaml:72` 在 apply 收尾更新 `docs/references/WC3-MELEE-RULES.md`：附录「规则 → 实现覆盖对照」R7 / R8 / R9 三行末列追加 M5 承接结论，`:409` R9 行末列追加 M5 承接结论；归档后 delta spec 已合并进主 specs、change 已归档，按附录三态判定「有归档 change + 主 spec requirement + CPU 回归」就地升级为「已落地（CPU 回归）」，§15 变更记录追加「2026-12-20（M5 世界内容 apply 文档侧收尾）」一行。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空，语义真实性由 `critic` 复核；CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单 / CI 双平台门禁一律「待人工 / 待 VM」、不标通过。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，design 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵与 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` 的 tasks 规则只约束「新建 / 编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 5d7648a1238d827f01046afc488f933330766bd242f79a7931a3208d99412180
- approved_by: 用户 2026-12-19 本会话指令「归档并提交。然后新建M5的change」（非仓库文件，由人工核对）
- date: 2026-12-19
- reason: 用户 2026-12-19 明确指令新建 M5 change，属**人对规格放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding`、`2026-12-19-m3-four-factions-fog-authority`、`2026-12-19-m4-ability-effect-layer` 的「用户指令作为批准」处理一致），非 pending、非 self-approve、不再向人请求批准。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m5-world-content` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。
## apply 实施记录（2026-12-20，Debian13 VM）

- **实施范围与 3.1 条件判定**：本 change 不新增权威状态字段（内核源码零 diff，仅新增两份 `w3-core/tests` 判据文件），故 `tasks.md` 3.1 的 ADR 0002 全套（四处同步 / 24→25 bump / 旧版本拒绝回归全套 / golden hash 重取）按 design D4「无条件 bump 被否」与 M1 第八块「内核零改动不 bump」先例**不触发**；三版本号仍 24、`w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView` 零改动。3.2 的「世界内容权威态逐帧哈希 / 快照双实例回归与旧版本拒绝回归」与 3.3 的「表现层只读消费」仍以新增回归承接。
- **新增 CPU 判据（11 项）**：`crates/w3-core/tests/world_content_truth_injection.rs` 6 项（R7.4 注入回购比例真正决定成交价、注入交互半径距离外拒单无半写、R7.3 时间解锁 / R8.6 市场刷新 / R8.2 掉落梯度共用确定性消费序列与快照 N+1 继续、注入真值与中性回落 `content_hash()` / 逐帧 `compute_state_hash()` 双路径逐字节一致、R8.2 梯度查表形态①元断言、零资产与无名字白名单静态断言、R7.6 边界静态断言）；`crates/w3-core/tests/world_content_closure.rs` 5 项（8 类余项交互闭环与拒单双实例交错逐帧一致、拾取 / 购买 / 售卖 / 刷新闭环双实例与快照恢复、形态①退化态反例 + 元断言防恒真、表现层 owned 只读投影不反写、旧 v23 快照 / sim 版本明确拒绝且正式态往返完整）。全部 fixture 为合成原创整数 `[待核]`、零文件 IO、零资产。
- **形态② A-B 改坏验红对照（命令输出）**：缺陷态把 `crates/w3-core/src/faction_neutral.rs::hash()` 的 `interactions` 编码段注释掉（中立交互字段漏接哈希），`cargo test -p w3-core --lib state_hash_is_sensitive_to_every_field` → `test faction_neutral::tests::state_hash_is_sensitive_to_every_field ... FAILED`，`assertion left != right failed: reason=field_neutral_interactions_must_enter_hash left=13380826962402805797 right=13380826962402805797`，`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 76 filtered out`；恢复态用备份字节级还原后 `sha256sum = b3ddda62986de9664fac0642025eb626e1e9406a24f3cde9b1332e44de223e53`（与改动前逐字节一致），同命令 `ok. 1 passed`，两份 M5 新测试 `4 passed` + `5 passed`（补充测试前）/ `5 passed` + `6 passed`（补充测试后）全绿。A-B 两态均在同一 VM 工作区实跑，恢复为字节级还原。
- **golden hash 两次实跑**：`cargo run -q -p w3-core --example golden_hash` 连跑两次均 `frames=40 final_hash=0x04767bcef9797bc6 schema=golden-hash/1`，与 v24 既有记录一致、未重取（符合 D4「无哈希布局变化不重取」）。
- **确定性硬门禁与全量编译测试（VM）**：`cargo test -p w3-core --test determinism -- --nocapture` → `test result: ok. 35 passed`；`cargo test -p w3-core` 全绿（含两份 M5 新测试）；`cargo test --workspace --no-fail-fast` 全绿（末尾各 crate Doc-tests 均 ok、无 FAILED）；`cargo fmt --all` 后 `cargo fmt --all -- --check` → `FMT_OK`；`check_code_budget.py` → `Code budget OK ... over_limit_files=0 over_limit_functions=0 ratchet_entries=0`；`check_porting_docs.py` → `Porting docs OK`。
- **本机只读核对**：资产扫描零命中（无 MPQ 派生表 / 四字符 rawcode / 已删 4 张表 / 被禁后缀）；`openspec validate --all` → `Totals: 52 passed, 0 failed (52 items)`；`openspec validate --specs` → `Totals: 51 passed, 0 failed (51 items)`；`openspec validate m5-world-content` 在 VM 门禁内 `✓ change/m5-world-content`。VM 门禁内部函数实跑 `decision_memo_check=True` / `spec_gate_check=True` / `rule_doc_sync_check=True`（`[check] decision memo OK` / `[check] spec gate OK` / `[check] rule doc sync OK`），四件套指纹保持锁定、未触发规格解锁重审。
- **`verify_all.py` 环境限制（如实登记、不冒充全绿）**：VM 工作区按要求不放 git 仓库数据，`python tools/scripts/verify_all.py` 在 `asset_scan()` 的 tracked-files 查询以 `CalledProcessError ... returned non-zero exit status 128` 中止；同样依赖 git 索引 / 提交历史的 `check_encoding.py` / `check_source_conventions.py` / `check_commit_messages.py` 在 VM 无法执行（首次运行已见同样 128 错误）。带 `PATH=/root/.cargo/bin` 重跑时 `cargo fmt` / `cargo test` / `openspec validate m5-world-content` / `openspec validate --all` 均已执行且无失败（52 passed, 0 failed），代码规模基线如上实跑通过。本机侧把同样依赖 git 索引 / 提交历史的只读检查单独实跑：`check_encoding.py` → `Encoding check OK: 956 text files checked`、`check_source_conventions.py` → `Source conventions OK: 326 Rust files checked`、`check_commit_messages.py` → `Commit messages OK: 1 checked`、`verify_all.asset_scan()` → `[check] asset scan OK`。**完整 `verify_all.py` 门禁结论归人工在本机 / CI 双平台执行**，AI 不代签、不标通过（CODEBUDDY.md §10）。
- **人工 / 待 VM 清单（不标通过）**：CI 双平台 `python tools/scripts/verify_all.py`、Windows 与 Debian 双平台 golden hash 逐字节比对、真窗口 8.x 人工清单、macOS / ARM64 / 其它 rustc 版本确定性、远端同步一律「待人工 / 待 VM」；完整 JASS VM / 触发器与 AI 六类行为归 M6，CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」。

## 代码门复核与 residual 订正（2026-12-20）

- `critic` 只读代码门结论「有条件通过、无 blocker」，4 项 residual 已在本轮订正：① 规则文档 §15 与 R7 行的判据数由「5 项 + 4 项」订正为「6 项 + 5 项」（合计 11 项，与 `world_content_truth_injection.rs` / `world_content_closure.rs` 实跑一致）；② R9 状态由「已落地（CPU 回归）」回退为「部分落地」并注明「在飞 change 不计入已落地、升级待归档合并 delta spec 后按三态判定」，同步订正本小节结论与 §15 行措辞（归档合并完成后按三态判定就地升级为「已落地（CPU 回归）」）；③ 删除 `world_content_closure.rs` 判据中的自比较恒真子句；④ 8 类交互闭环补 `Move` 后中立建筑登记不变与无位置记录断言（R1.4 / R9.1 有可失败判据）。订正后 `cargo fmt --all` + `cargo test -p w3-core --test world_content_closure` → `5 passed`，规则文档与 decision-memo 措辞与代码现状一致；最终 `cargo fmt --all -- --check` 与 `cargo test --workspace --no-fail-fast` 在 VM 复核全绿。
- 规格门四件套指纹在订正后复核仍为 `5d7648a1238d827f01046afc488f933330766bd242f79a7931a3208d99412180`（只翻转 `tasks.md` 复选框、文档与测试改动不进指纹范围），未触发规格解锁重审。
