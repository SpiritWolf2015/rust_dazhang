# Design — m5-world-content

## Context

M1–M4 已归档，当前无 active change。世界内容的地基已在仓库内：`crates/w3-core/src/item_shop.rs` / `creep.rs` / `faction_neutral.rs` 与 `sim_match_items_faction.rs` / `sim_match_world.rs` 承载冻结定义层（货架 / 回城卷轴 / 掉落表 / 中立建筑实例）与权威运行态（`ItemInstanceState` / `CreepCampState` / `NeutralBuildingState`，后者含 8 类中立建筑交互结果）；两份主 spec `item-shop-town-portal`（13 requirements）/ `creep-camps`（12 requirements）已规定拾取 / 购买 / 售卖 / 使用 / 丢弃移交 / 回城、营地 / leash / 击杀收益 / 掉落 / 随机码消费与四处同步契约。

M1 第六块按用户 2026-12-18 拍板删除了 4 张自定义结构表并如实登记了 172 个 R8 回归覆盖清空的代价，真值注入与回归待 M6 完整 JASS VM + 触发器承接（`WC3-MELEE-RULES.md:502`）。附录覆盖对照 R9 行仍为「部分落地」（`:409`）。本 change 的地基决策因此是「在既有权威容器与分层查表上收口真值通道与中立建筑余项」，而不是新建第二套运行时或恢复已删表。架构原则以 SRP / OCP / DIP / CARP 与 ADR 0002 分层边界为准：表现层只读消费、`w3-core` 唯一状态所有者、参考项目只读不复制代码。

## Goals / Non-Goals

**Goals:**

- 把 R9 表 8 类中立建筑余项接到既有 `NeutralBuildingState` 与 `NeutralBuildingKind` 数据驱动查表，形成可交互闭环（R9.1 / R9.3）。
- 把 R7.3 / R7.4 / R8.2 本机已核真值经运行时导出与既有 `DefinitionTables` 分层查表接到商店 / 售卖 / 清野 / 掉落链（R7 / R8）。
- 拾取 / 购买 / 清野 / 中立交互闭环与确定性掉落有 CPU 判据与反向验证（形态① / ②），`determinism` 全绿。
- 新增权威字段时按 ADR 0002 §6-8 走全套四处同步、版本号 24→25、golden hash 重取与旧版本拒绝。

**Non-Goals:**

- 重建 `CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml` 或恢复其注入通路（M1 拍板）。
- 完整 JASS VM / 触发器与 AI 六类行为（M6）、联机 / 回放 / 操作层收口与 1.0 人工验收（M7）。
- 冻结 R8.2 颜色阈值 / R8.5 归巢半径等本机未编码数值、或静默纳入 R5.5 / R3.5 / R11.3 / R12.5 等待拍板项（§14 第 2 条）。
- proto / 命令变体 / 帧阶段 / `WorldView` / `EntityView` 扩范围（ADR 0002 §2-3 / ADR 0005 §3）。

## Decisions

### D1 真值走运行时本机合法导出数据 + 既有 `DefinitionTables` 分层查表，不重建 4 张已删表

R7.3 地精商店 11 项固定清单与逐步解锁、R7.4 `PawnItemRate=0.50` / `PawnItemRange=300`、R8.2 野怪等级与 `ChooseRandomItemEx` 掉落梯度均为本机已核真值（`WC3-MELEE-RULES.md:181-182,191,536-537`，`[已核]`），由 `w3-content` / `w3-app` 运行时注入、经既有 `FrozenDefinitions` 分层查表消费；数值 MUST NOT 冻结进编译期常量 / 权威定义 / 仓库（ADR 0001 路径 A / ADR 0004 / §14）。R8.2 绿 / 黄 / 红颜色阈值、R8.5 归巢半径、R7.3 时间解锁具体时刻本机数据未编码，保持合成中性 `[待核]`、不臆造（`[待核]`，由人工用本机导出数据核对消除）。

- 备选 A（被否）：恢复 4 张自定义结构表与 172 个旧回归以跑通 R8 —— 与 2026-12-18 用户「彻底按 Warsmash 方案」拍板冲突（`WC3-MELEE-RULES.md:502`），且 `StandardObjectData` + `UnitMetaData` + 地图对象覆盖本身无此类表。
- 备选 B（被否）：把已核真值复制进 `FrozenDefinitions` 常量 —— 违反 ADR 0001 / 0004 与 §14，且会让 `compute_defs_hash` 把真值冻结进快照头部。
- ADR 0002 关联 / 跨平台确定性：注入内容身份由 `defs_hash` / `content_hash` 校验（ADR 0004），缺源表时中性回落保证既有行为逐字节不变；`SimFixed` Q47.16 整数数学、30 Hz 整数帧、稳定 `EntityId` 序不变，不新增 `f64` / 墙钟 / `HashMap` 迭代顺序，故不引入新的跨平台确定性风险，macOS / ARM64 / 其它 rustc 仍属待验证项。
- 架构原则：SRP（内容层只读解析 / 内核唯一状态所有者）、DIP（内核依赖注入定义而非本机路径）、CARP（复用既有查表而非新组合层）。

### D2 中立建筑余项复用 `NeutralBuildingState` 与 `NeutralBuildingKind` 查表，数据驱动分发

按 R9.1 参考锚（`WC3-MELEE-RULES.md:371`，`CAbilityNeutralBuilding.java:52-61,126-140,158,191-201`）的 `activationRadius` / `interactionType` / 专门交互 order 口径，8 类余项按 `def_id` 查表得到类别，交互结果登记进既有 `registered` / `spawned` / `restored` / `trades` / `transfers` / `interactions` / `facts`；对点地面 / 无目标拒单，中立建筑 MUST NOT 响应 `Move`（R1 / R1.4 / R9.1，`[已核]` R9 建筑与功能、`[取舍]` 项目命令面）。交互走既有黄金 / 木材结算命令面（R9.3 / R13.6）。

- 备选 A（被否）：按建筑名字 / 市场 ID 特判每类服务 —— 违反参考锚「不用市场 ID 特判」的数据驱动口径与 OCP / DIP。
- 备选 B（被否）：新增第二套中立交互权威容器 —— 会造成字段重复四处同步风险与状态所有权分裂（ADR 0002 §5）。
- ADR 0002 关联 / 跨平台确定性：全落 `BTreeMap` 稳定键序、`hash()` 与 `first_difference()` 字段顺序一致；新增权威字段 MUST 四处同步，按稳定 `EntityId` 顺序遍历、无独立随机源；跨平台风险与既有权威态同量级，不声称全平台达成。
- 架构原则：OCP（新类别注册为扩展）、SRP（交互结算单一所有者）、LoD（表现层只消费 owned 投影）。

### D3 掉落 / 刷新 / 时间解锁复用既有整数 LCG 消费序列，形成四条闭环

拾取 / 购买 / 清野 / 中立交互闭环的随机性统一走 P8.5c match-owned 整数 LCG + `seed` 随快照 + `rng_state` / `rng_draws` / `next_rng_seq` 事件驱动消费序列，与地图掉落等级梯度查表组合；死亡 / 刷新事件幂等、同 seed 可复现（R8.6 / R7.3 / R12.4 / ADR 0002 §4，`[取舍]` 项目随机流契约、`[已核]` 掉落梯度锚）。道具效果继续走 `EffectDef` 组合（R7.6，`[取舍]`）。

- 备选 A（被否）：为市场刷新 / 时间解锁新增独立专用随机流 —— 引入第二套随机源与消费序列分歧风险，历史 Q6 待拍板项按 D3 收口为复用。
- 备选 B（被否）：借本 change 落 JASS VM 执行 `ChooseRandomItemEx` —— 超 M5 范围、归 M6，且违反 R7.6 专门边界与 ADR 0003。
- ADR 0002 关联 / 跨平台确定性：消费序列 / 随机流状态进 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照与 `first_difference()`；整数 LCG 无 `f64` / 墙钟 / 表现层随机源，快照恢复后从 N+1 继续不重复消费；反向验证（改坏验红）证明内容身份敏感性。
- 架构原则：SRP（随机流单一所有者）、CARP（复用既有消费序列）、ISP（不扩展表现层接口）。

### D4 MODIFIED 合并收口历史口径，新增权威字段才触发 ADR 0002 全套

`item-shop-town-portal` / `creep-camps` 的 4 个 MODIFIED requirement 携带原有场景并追加 M5 场景，归档时合并进主 specs、就地订正与权威态冲突的措辞，不追溯改写归档件（M3 / M4 归档先例，`[取舍]`）。仅当实施期确需新增权威字段时才 bump 三版本号 24→25、旧版本明确拒绝、golden hash 两次实跑重取；不新增帧阶段 / 命令排序键 / `CommandKind` 变体、不改 `w3net.proto`（ADR 0002 §2-3、§6-8 / ADR 0005 §3）。

- 备选 A（被否）：无条件 bump 版本号与重取 golden hash —— 无哈希布局变化时违反 M1 第八块「内核零改动不 bump」先例（里程碑 `:8` 进度登记）。
- 备选 B（被否）：实施期自行放宽四件套或跳过规格门 —— `verify_all.py` 指纹失配即触发规格解锁重审（`CODEBUDDY.md §9`）。
- ADR 0002 关联 / 跨平台确定性：若触发 bump，golden hash 按新实现连跑两次实跑重取、`diff` 无差异、复核记录写入 `docs/decisions/0002-determinism.md`；双平台逐字节比对与 macOS / ARM64 仍「待人工 / 待 VM」、不标通过。
- 架构原则：LSP（既有快照 / 命令契约不被破坏）、OCP（版本拒绝为显式契约而非静默迁移）。

## 参考项目对照

按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」，本 change 命中 T3（Warsmash 玩法 / 格式语义）、T4（abilitybuilder / abilities 结构语义）、T5（godot_warcraft3 / openwar3 运行时数据读取工程实践）；逐条复用既有已核锚，不臆造、不堆免责套话：

| 参考项目 / 路径 | 借鉴了什么 | 明确不借鉴什么（含许可证理由） | 可核验锚 |
|---|---|---|---|
| `WarsmashModEngine`（AGPLv3）`CAbilityNeutralBuilding.java` / `CUnit.java` / `CUnitType.java` | 中立建筑 `activationRadius` / `interactionType` 数据表注入、`neutralinteract` order、对点地面 / 无目标拒单、不用市场 ID 特判的数据驱动口径 | 不复制 AGPLv3 代码 / 不引入 Java / LibGDX 依赖；AGPLv3 与 GPLv3 组合有条件、未经 ADR 0001 复核不得引入其代码；只锚机制不锚数值 | `WC3-MELEE-RULES.md:371`；`docs/roadmap/1.0-gameplay-milestones.md:55`（`CAbilityNeutralBuilding.java:22`、`CAbilityShopPurhaseItem.java:13`、`@S/CItem.java:17`、`@S/CUnitClassification.java:25`） |
| `WarsmashModEngine`（AGPLv3）`StandardObjectData.java` / `UnitMetaData` / `War3ObjectDataChangeset` | 运行时读本机合法导出表 + 地图对象覆盖的拓扑（M1 已按此方案删除 4 张自定义结构表） | 不重建被删的 4 张表、不复制 Warsmash 对象合并实现；真值注入与回归的完整承接归 M6 | `WC3-MELEE-RULES.md:502`；`docs/references/UPSTREAM.md` 矩阵 T4 |
| `WarsmashModEngine`（AGPLv3）地图 JASS `ChooseRandomItemEx(ITEM_TYPE_*, level)` | 掉落等级梯度的分层语义（只读语义参考） | 不执行 JASS 脚本 / 不引入 JASS VM（归 M6）；`resources/Scripts/` 仅作语义参考、不作 WC3 事实来源、不复制 AGPLv3 代码 | `WC3-MELEE-RULES.md:191,536`；里程碑 `:56` |
| `godot_warcraft3`（MIT）/ `openwar3`（MIT） | 运行时读玩家本机合法导出数据、产物不入库的交付工程实践（矩阵 T5 / T7） | 不借鉴其 README / docs 自述实测结论冒充本项目已验证事实；WC3 玩法 / JASS / 格式 / 数值仍以 `WC3-MELEE-RULES.md` 与矩阵 T3 / T4 / T5 为准 | `docs/references/UPSTREAM.md`；`feedback_speed_and_no_false_blockers.md` 口径（五参考项目通行做法）；`WC3-MELEE-RULES.md §0.1` |

**参考缺口（如实登记、回到人拍板，不臆造）**：R8.2 绿 / 黄 / 红颜色阈值、R8.5 归巢半径 / 触发阈值、R7.3 时间解锁具体时刻在本机导出数据中无编码字段，五个参考项目也没有可合法入库的原版真值载体；按 §14 第 2 条保持合成中性 `[待核]`，由人工用本机合法导出数据核对消除，不拿参考项目硬编码值臆造。本 change 未产出新的考古对照报告、无新上游 token 结论需要回写 `docs/porting/**`。

## Risks / Trade-offs

- **M1 代价承接**：172 个 R8 回归覆盖清空后，本 change 的 CPU 判据是「重建最小必要回归」而非恢复旧测试套件；完整真值注入与回归仍归 M6，闭环验收线只到「拾取 / 购买 / 清野 / 中立交互闭环、确定性掉落」（里程碑 `:55`）。
- **真值与零资产张力**：运行时注入真值改变 `defs_hash` / `content_hash` 属 ADR 0004 内容身份校验范畴，不进仓库；缺源表中性回落保证既有行为逐字节不变，但注入真值下的完整回归须待本机导出数据可用时由人工 / VM 执行。
- **ADR 0002 全套成本**：若新增权威字段，三版本号 24→25 与 golden hash 重取会牵动全仓版本断言与包版本字节断言（M3 / M4 先例），反向验证（形态① / ②）不可省。
- **人工验收边界**：真窗口 8.x 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」，CPU 回归与离屏截图不代签。

## Migration Plan

- 无需跨版本迁移：旧 v24 及更早快照 / 回放 / 网络包在触发版本 bump 时按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供垫片（ADR 0002 §7-8 / ADR 0005 §3）。
- 归档时把三份 delta spec（新增 `world-content-closure` + `item-shop-town-portal` / `creep-camps` 的 MODIFIED）合并进主 specs 并就地收口历史口径；本地提交由 AI 完成，`git push` / CI 双平台 / 真窗口人工验收由人工执行。

## Open Questions

- 无。范围、方案与真值口径已由里程碑 `:55`、M1 第六块拍板（`WC3-MELEE-RULES.md:502`）、R7 / R8 / R9 已核锚与 ADR 0001–0005 站稳；剩余 `[待核]` 均属制度性真值核对与人工验收两类，不构成需要在成文期拍板的方案分歧。
