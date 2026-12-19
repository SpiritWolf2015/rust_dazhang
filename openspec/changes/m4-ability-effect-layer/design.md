# Design — m4-ability-effect-layer

## Context

M1「真值与定义层拓扑」、M2「订单 / 行为状态机与碰撞 / 寻路玩家分槽」、M3「四族完整化 + 迷雾权威化」均已归档，M4 的两个前置就绪（见 `proposal.md` 的 Why）。`w3-core` 已有 `EffectKind` 13 类原语、`EffectDef` 组合单元、`BehaviorCatalog` / `BehaviorKind` 注册表、`AbilitySystemDefinitions` / `AbilitySystemState` 权威运行态、`HeroState` 技能点 / 等级 / 已学技能等级、`FrozenDefinitions` 分层查表与按 `DefId` 的 7×8 克制矩阵查表；这些权威运行态已按 ADR 0002 §6-8 进入四处同步，主 spec `ability-system`（18 requirements）与 `full-melee-mechanisms`（13 requirements）已固化其契约。M4 是把「效果定义 → 行为目录 → 运行态」的分层接成**全量效果组合结算链**、把技能升级链与 R5 真值消费接到既有权威结算，并以四族技能全量 CPU 判据锁定 S3 完成度；不另立帧阶段，30 Hz 整数帧、`SimFixed` Q47.16、稳定 `EntityId` 序与 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序键不变（ADR 0002）。

## Goals / Non-Goals

- Goals：效果组合序列经单一注册表确定性分派；技能点 / 等级 / 学习 / 升级链接到既有权威状态；R5 克制与空中 / 溅射真值消费；四族技能全量 CPU 回归 + 反向验证；`ability-system` / `full-melee-mechanisms` 历史口径由 `## MODIFIED Requirements` 收口。
- Non-Goals：不接通完整 JASS VM / 触发器与 AI 六类行为（归 M6）；不做世界内容余项（归 M5）；不做能力 / 效果层以外的联机 / 回放 / 操作层收口（归 M7）；不做地图编辑器 / 战役 / Mod API / 官方战网（N1–N6 / ADR 0003）；不改 `R-x.y` 规则条文正文；不新增玩家命令变体或扩展 `WorldView` / `EntityView`；R5.5 高地加成等待拍板项不静默纳入。

## Decisions

### D1 效果组合序列经既有 `BehaviorCatalog` 与 `AbilitySystemState` 结算，不另立第二套运行时

依据 R6 / R5 / R7.6 / ADR 0002 §2-3 / `openspec/specs/ability-system/spec.md:33`（OCP 注册表与四处同步）与里程碑 §8 M4 行「`abilitybuilder` + `abilities` 量级语义」（`[已核]` 结构契约）。多 `EffectDef` 组合序列按稳定码序与稳定 `EntityId` 顺序结算，覆盖 buff / 冷却 / zone / 召唤 / 链式 / 被动 proc / 变身 / 光环 / 点目标 / 随机消费；随机只从本帧唯一主 LCG 后继状态派生（ADR 0002 §4）。
备选：① 另立效果 VM / 触发器 —— 否决，与 R7.6 边界冲突且归 M6；② 把行为原语散落成 `if kind == ...` 分支 —— 否决，违反 OCP 与既有注册表口径、critic 架构清单。
ADR 0002 影响：无 `f32` / `f64` / 墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / 独立随机源；若实施期确需新增权威字段，MUST 同时进 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 并 bump 三版本号（当前 23）、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取（M3 v23 全套先例，`[已核]`）；命令排序键与帧阶段不变。分层依赖：`w3-core` MUST NOT 反向依赖 `w3-content` / `render` / `ui` / `net`（DIP），表现层只读消费。

### D2 技能升级链与四族技能全量走运行时导出定义承接 + CPU 判据，数值不冻结

依据 S3 / R6.1 / R6.4 / R2 / R4 与里程碑 §8 M4 行（`[已核]` 结构契约）；M1 已确立按 `DefId` FNV 运行时派生注入 `FrozenDefinitions`（方案 B，`[已核]`），M3 已确立四族分类 / 解锁链经 `DefinitionTables` 分层查表承接（`[已核]`）。升级链（等级阈值 / 6 级大招解锁 / 学习上限 / 冷却递减）接既有 `HeroState` / 技能等级 / 技能点权威状态，四族技能全量判据以合成 / 注入定义构造，双实例逐帧哈希一致。
备选：① 编译期冻结四族技能真值表进仓库 —— 否决，违反 ADR 0001 / ADR 0004 资产边界；② 只做既有两族 —— 否决，S3 要求四族功能做完且 M4 验收线明确四族技能全量 CPU 回归。
ADR 0002 影响：默认中性时既有逐帧结算逐字节不变、不新增帧阶段 / 排序键；数值真值以本机合法导出表为准、运行时注入、不入库、不冻结进权威定义（`[待核]` 数值，ADR 0001 / 0004 / §14；消除方式：本机合法导出表 + 人工 / VM 核对，AI 不代签）。

### D3 R5 真值消费接既有二维查表，等待拍板项不纳入

依据 R5.1–R5.6 / §14 第 2 条 / `openspec/specs/full-melee-mechanisms/spec.md:41`（`[已核]` 7×8 固定行列序）与 `WC3-MELEE-RULES.md` §15 2026-12-18 M1 第一 / 第二块行（`[已核]` 真值投射）。克制矩阵查表、空中 / 溅射判据接到效果组合结算的伤害 / 目标过滤环节，保持 `SimFixed` 整数运算与稳定 `EntityId` 序。
备选：① 把高地加成 / 待拍板数值静默纳入 —— 否决，违反 §14 第 2 条「先标 `[待核]`、由用户拍板后修订」；② 把真值硬编码进权威定义 —— 否决，违反 ADR 0001 / ADR 0004。
ADR 0002 影响：真值变化经既有 `defs_hash` / `content_hash` 内容身份校验进入权威结算，不新增哈希参与字段以外的浮点 / 墙钟输入；R5 消费属既有权威字段的结算接线，若确需新增权威字段按 D1 的 ADR 0002 全套处置。

### D4 历史口径由 MODIFIED 合并收口，不追溯改写归档件

依据 `openspec/specs/full-melee-mechanisms/spec.md:41` / `openspec/specs/ability-system/spec.md:33,133` 与「归档件四件套 / 历史主 spec 文字不追溯改写」先例（M3 `design.md` D3，`[已核]`）。本 change 的 `specs/ability-system/spec.md` / `specs/full-melee-mechanisms/spec.md` 用 `## MODIFIED Requirements` 完整改写与全量效果组合冲突的 3 + 1 个 requirement（标题保留以匹配合并、正文首句明确全量口径），归档合并后主 spec 自相矛盾消除。
备选：① 直接改写历史主 spec 正文 —— 否决，破坏归档件历史沿革；② 只新增 capability 不动旧 spec —— 否决，主 spec 仍留「最小扩展 / 顺延项」口径与全量实现冲突。
ADR 0002 影响：无新增契约，仅规格收口；实现侧仍按 D1 走 ADR 0002 全套。

## 参考项目对照

> 按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」，本 change 命中 T3 / T4 / T5（主），T1 / T7 按「交叉参考注记」仅作边界，T2（M2 已归档）/ T6（线格式不变）仅作边界。`@S` = `core/src/com/etheller/warsmash/viewer5/handlers/w3x/simulation/`、`@U` = `core/src/com/etheller/warsmash/util/`（`docs/roadmap/1.0-gameplay-milestones.md:32`）；锚按固定提交 `f9e0aeed` / `305ea3a75` 只读实开，参考项目一律只读、不复制代码（ADR 0001）。

- **WarsmashModEngine**（AGPLv3，T4 主参考，`[已核]`）：效果组合是 L2 能力 / 战斗层的绝对主体，`@S/abilities/CAbility.java:12`、`@S/data/CAbilityData.java:94`、`@S/abilitybuilder/`（固定提交 608 文件）与 `@S/abilities/`（276 文件）构成「能力定义 → 行为构建 → 效果」分层；`core/assets/abilityBehaviors/` 15 个按种族分组 json 与 `abilityBehaviors/humanHeroActives.json:2-5` 提供行为目录语义；`CUnitData.java:516-517,752` 用 `ABILITIES_NORMAL` / `ABILITIES_HERO` 列表、`CAbilityData.java:340-344` 读 `REQUIRED_LEVEL`（等级需求列）；`@S/combat/attacks/CUnitAttack.java:29-64` 为攻击 / 类型数据入口，`@S/abilities/nightelf/root/CAbilityRoot.java:246,247,262,263` 与 `.../types/impl/CAbilityTypeRootLevelData.java:13,19,25,43` 为状态切换 / level data 佐证。锚：`docs/roadmap/1.0-gameplay-milestones.md:38,54`；`docs/references/WC3-MELEE-RULES.md:362,364,371,503`。借鉴：效果 / 行为 / 运行态分层、`REQUIRED_LEVEL` 等级需求列、行为目录按种族分组、按数据表注入而非硬编码技能名 / 数值。不借鉴：AGPLv3 只借语义、不复制代码、不引入 Java / LibGDX / Netty 依赖；不借 `ByteBuffer` / `float` 坐标、参考项目硬编码倍率与 `[待核]` fallback 猜测值（`WC3-MELEE-RULES.md:353,374-391`）；NAGA / DEMON / CRITTERS 扩展种族不作 1.0 四族。
- **godot_warcraft3**（MIT，T3 / T5 主参考，`[已核]`）：U3 判据与 Melee 初始化动作表结构、批次判据、数值读 Def 不写死。锚：`docs/design/game/FACTION_UNIT_ROSTERS.md:4-5,9,226-230,232-238`；`docs/design/game/ORIGINAL_GAMEPLAY_FRAMEWORK.md:481`；`docs/design/game/ROADMAP.md:12,74-92`（M3 `design.md`「## 参考项目对照」已核锚）。借鉴：四族全量 CPU 判据结构与「数值读 Def」口径。不借鉴：其**原创三族**单位名 / 数值不是经典复刻（`WC3-MELEE-RULES.md:387`）、Godot / GDScript 不复制、派生 JSON / PNG 不入库（ADR 0001；`UPSTREAM.md:55-84`）。
- **vera20k**（GPLv3 + Section 7，T1 边界，`[已核]`）：逐帧全状态哈希 + 回放重算校验；锚 `vera20k/docs/Networking.md:250-253,486,599`（M3 `design.md` 已核锚）。借鉴：各端逐帧哈希 / 快照一致与回放逐帧校验方法。不借鉴：RA2 专属部分与自有 `W3N1` 之外的线格式（ADR 0005）；Section 7 附加条款仅真复制代码时进入（ADR 0001:30，本次不复制）。
- **rts_kernel_cs**（MIT，T2 边界，`[取舍]`）：不采用 `double` 路线与「不承诺跨平台确定性」。锚：`src/Rts.Kernel/SimulationTypes.cs:3`、`README.zh.md:7`、ADR 0002:15,18,78。本 change 不新做移动 / 寻路，效果组合一律 `SimFixed` Q47.16 / 30 Hz 整数帧。
- **openwar3**（MIT，T7 边界，`[待核]`）：仅借回放 / 联机状态校验工程实践；锚 `docs/REFERENCES.md:3-5`、`docs/replays.md:5-15`、`docs/multiplayer.md:1-5`、`UPSTREAM.md:33-36`。其 README / docs 自述与实测结论一律 `[待核]`、不作本项目已验证事实、不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；不复制代码、不引入依赖、不作子模块。
- **参考缺口（如实登记，不臆造）**：① 效果组合序列的字段名 / 四族技能真值清单 / 升级链阈值 / 三版本号 bump 值 / golden hash 属 ADR 0002 / 0004 + R5 / R6 / R7.6 拍板的自有契约，五个参考项目无答案，由本 design 自定；② R5.5 高地加成、R3.5 资源共享、R11.3 认输时限、R12.5 观战断线重连属**待拍板**项，MUST NOT 静默纳入、回到人拍板（§14 第 2 条）；③ 完整 JASS VM / 触发器与 AI 行为原语接通归 M6，本 change 不臆造行为真值；既有 porting 标注的 `[待核]` 项按 `CODEBUDDY.md §3` 保留原有核实状态。

## Risks / Trade-offs

- [Risk] 效果组合若漏进任一处四处同步，会造成联机两端哈希分歧且快照恢复漂移 → Mitigation：ADR 0002 四处同步清单 + `first_difference()` 独立诊断名 + 缺陷态改坏验红（让字段漏进哈希 / 快照必失败）+ 双实例逐帧哈希回归。
- [Risk] `ability-system` / `full-melee-mechanisms` 的 MODIFIED requirement 若只改正文不改场景，归档合并会丢失既有 Scenario → Mitigation：每个 MODIFIED 块携带完整 requirement（含全部场景）改写，`openspec validate` 与归档前比对逐条复核。
- [Risk] 三版本号 bump 与 golden hash 重取若沿用旧值，会让旧快照 / 回放 / 包静默进入新权威流 → Mitigation：旧版本在解码 payload 前明确拒绝、保留 M3 v22→v23 先例回归形态、golden hash 连跑两次实跑重取。
- [Risk] 四族技能条目数值若取合成猜测值，会被误当经典真值 → Mitigation：结构参数保持合成中性 / `[待核]`，数值真值以本机合法导出表为准、不冻结进权威定义（ADR 0001 / 0004）。
- [Trade-off] M4 只落能力 / 效果层全量与四族技能全量判据，不接通完整 JASS VM / 触发器（归 M6）与世界内容余项（归 M5），M4 验收只覆盖「效果组合 + 升级链 + R5 消费」的确定性与回归，不冒充 1.0 玩法完整。

## Migration Plan

按 ADR 0002 全套（仅在实施期确需新增权威字段时触发）：新增权威字段 → 四处同步 → `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 同步 bump（当前 23）→ 旧版本明确拒绝 → golden hash 按新实现连跑两次实跑重取（不沿用旧值）→ `cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿 → `cargo fmt --all -- --check` → `python tools/scripts/verify_all.py`；ADR 0002 复核记录与规则文档 §15 / 附录覆盖对照同步。`ability-system` / `full-melee-mechanisms` 主 spec 的 MODIFIED 收口在归档合并阶段完成。回滚：撤销实现并恢复三版本号，旧快照拒绝逻辑保留。

## Open Questions

无。R5.5 高地加成等待拍板项已按 §14 第 2 条保留状态标记、不纳入本 change（不改变规格、方案与任务分解）；若实施期发现必须新增 `CommandKind` 变体或扩展 `WorldView` / `EntityView`，MUST 回规格门重审，不静默扩范围。
