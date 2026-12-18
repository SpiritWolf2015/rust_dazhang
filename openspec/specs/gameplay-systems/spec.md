# gameplay-systems Specification

## Purpose
本规范定义第一版玩法闭环的确定性规则：技能与效果由统一结算服务处理（伤害、治疗、Buff 与属性修正收敛到唯一所有者），费用提交事务与效果执行链分离；单位/技能/物品/升级定义在开局冻结，内容哈希进入快照头部并拒绝不匹配的恢复；玩家与玩家 AI 经同一命令校验入口，重放只注入外部命令、不重复注入内部 AI 命令；胜负判定与玩家离开、House 销毁、清理由唯一所有者在既定帧阶段按稳定顺序完成。玩法闭环在 `w3-core` 内以定点整数与稳定顺序实现，新增权威状态同步进入状态哈希与快照，保持 ADR 0002 确定性契约。

## Requirements

### Requirement: Frozen content definitions

对局开始前 SHALL 校验并冻结单位/技能/物品/升级定义；内容哈希 MUST 进入快照头部；内容不匹配 MUST 被拒绝恢复；对局中 MUST NOT 热更新定义。

> 相关 ADR：ADR 0002（内容哈希进入快照头部、定义冻结不热更新）；ADR 0001（定义源自玩家本机导出数据，资产不入库）；ADR 0004（冻结坐标 / 浮点拒绝边界）。

#### Scenario: 内容变更

- **WHEN** 用不同内容哈希的定义恢复快照
- **THEN** 明确拒绝，不产生半初始化的对局

### Requirement: Shared effect settlement

生命/法力、伤害、治疗、Buff、属性修正与目标过滤 SHALL 由统一结算服务处理；技能、物品、攻击 MUST NOT 各自绕过结算改血；费用提交事务与效果执行链 MUST 分离。该分离 MUST 覆盖 P8.5a 复活 / P8.5b 主城升级的 gold / lumber 扣费提交与队列效果执行、P8.5c 野怪击杀收益结算与掉落随机码消费，以及本 change P8.5d 的**商店购买扣费提交与入包 / 库存递减效果执行**、**售卖回购价入账**、**使用道具的 `EffectDef` 效果链**：购买 MUST 为「距离 / 库存 / 黄金 / 背包空位校验 → 扣费 → 建实例 → 入六格背包 → 库存递减」事务，满包 / 资源不足 / 库存售罄 / 使用失败 MUST 事务性退款或恢复登记、MUST NOT 重复扣费或半入包或误扣次数（R7.3 / R7.4 / R7.5 / R7.6 / R9.3）。本 change P8.5d 按推荐方向 A（待规格门 Q1 拍板）把该统一结算服务明确覆盖拾取 / 购买 / 使用 / 丢弃 / 移交 / 售卖 / 商店库存刷新 / 回城传送结算与确定性随机码消费（复用 P8.5c `rng_state` / `rng_draws` / `next_rng_seq` 事件驱动流 + 显式消费序列，R8.6）；这些事实 MUST NOT 由表现层反写 `HeroState.xp` / `PlayerEconomy.gold` / 六格背包 / 商店库存（ADR 0002 §5 / R9.3）。P8.5c 的野怪 / 营地 / 掉落 / 地面物品 / 物品实例权威状态、本 change P8.5d 的六格背包 / 实例 owner 与 slot / 商店库存 / 回城传送 / 消费序列 MUST 同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照与 `first_difference()`，遗漏 MUST 被确定性验收反例断言拦截；`SNAPSHOT_VERSION` 按 Q4 推荐（待规格门拍板）bump 6→7（连同 `SIM_VERSION`、快照头部、单测硬断言、golden hash 基线、ADR 0002 复核记录同步更新，旧 v6 快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝）。既有 Purpose 正文不改写。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。

#### Scenario: 目标死亡后的后续效果

- **WHEN** 一组效果中先造成伤害使目标死亡，后续效果再施加眩晕
- **THEN** 后续效果返回 `NoEffect`，已提交的效果不回滚、不重复扣费（主 `openspec/specs/gameplay-systems/spec.md:23-26` / R11.2）；道具使用效果同样只经既有 `EffectDef` 组合、失败不扣 `charges`（R7.6 / R7.5）

#### Scenario: 复活费用提交与取消退款事务分离

- **WHEN** 提交祭坛复活命令冻结扣费、随后取消队列或队列因祭坛被毁 / 对局失败中止，并对比商店购买满包 / 黄金不足 / 库存售罄的失败路径
- **THEN** 扣费提交与队列效果执行链 / 入包效果执行链分离：`gold / lumber` 精确回退、死亡登记或商店库存恢复、不生成半复活 / 半入包实体、使用失败不误扣 `charges`（R6.3 / R3.1 / R7.3 / R7.5 / R9.3），逐帧 `compute_state_hash()` 与相同脚本基线一致（R12.4 / ADR 0002 §6-8）

#### Scenario: 复活新增权威状态遗漏进哈希被拦截

- **WHEN** 新增死亡登记 / 复活队列 / 费用字段，或 P8.5b tier / P8.5c 野怪 / 营地 / 地面物品 / 物品实例 / 确定性随机码消费序列，或 P8.5d 六格背包 / 实例 owner 与 slot / 充能冷却 / 商店库存与刷新 / 回城传送（施法帧 / 目标 / 中断）/ 消费序列，未加入状态哈希或由 `SNAPSHOT_VERSION` 定义的快照
- **THEN** `cargo test -p w3-core --test determinism` 对应反例断言失败，阻止合并；tier 与 P8.5c / P8.5d 全部新增权威状态 MUST 完整进 FNV-1a 状态哈希 / 快照 / `first_difference()`，`SNAPSHOT_VERSION` 按 Q4 推荐 bump 6→7（历史标题「复活」字面保留作身份键、不代表只覆盖复活，详见本 requirement 下 `>` 身份键说明）（R8.6 / R7.5 / R9.3 / R12.4 / ADR 0002 §8 / `CODEBUDDY.md §5` / 主 `openspec/specs/gameplay-systems/spec.md:4` / Q9）

### Requirement: Deterministic AI command source

玩家与玩家 AI SHALL 经相同命令校验入口；内部 AI 命令在完整重放中 MUST NOT 被再次注入；单位自动索敌 MUST NOT 覆盖仍有效的玩家命令。联机形态下 AI 席位 SHALL 由 `w3-core` 既有 `run_ai` 唯一决策、各端确定性重算，AI 决策状态（`AiState`）为权威状态并进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 8）定义的快照与 `first_difference()`；`run_ai` 内部命令 MUST NOT 写回命令队列、MUST NOT 注入重放；联机 `CommandBatch` 只承载真人玩家命令（R12.7 / R12.2 / §0.3 T5 / ADR 0002 §3 / §4 / §6-8）。

> 身份键说明（随归档并入主 spec）：历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 requirement 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与本 change `design.md` Context 末「MODIFIED delta 的身份键说明」）。本 change 只修订本条 Requirement，`gameplay-systems` 其余 3 条 Requirement 不变。

#### Scenario: 重放不双重执行

- **WHEN** 重放只注入外部真人玩家命令并在各端重新运行确定性 `run_ai`（AI 席位启用）、捕获 v8 快照后恢复续跑
- **THEN** 逐帧状态哈希与原始联机对局一致、`first_difference()` 为 `None`、`run_ai` 内部 `Gather` 命令不写回命令队列、不在重放中二次注入、AI 决策按 `next_decision_frame` 整数帧周期续算不重复（`sim_match.rs:3231-3261` / `gameplay.rs:2028-2031` / R12.4 / R12.7 / ADR 0002 §3 / §4 / §6-8）

#### Scenario: 联机各端 AI 决策状态一致（R12.7 / ADR 0002 §5）

- **WHEN** 两个联机端点以相同开局冻结定义构造 `RtsMatch`、各端 `run_ai` 对空闲单位发 `Gather` 并由 `SetAi{enabled:true}` 启用
- **THEN** 两端 `AiState`（`enabled` / `next_decision_frame` / `decision_period` / `pending_tasks`）逐帧一致、进状态哈希与 v8 快照、无墙钟 / `f64` / `HashMap` 迭代顺序 / 独立随机流、无本地静默 `submit_gameplay_command`（R12.7 / R12.2 / ADR 0002 §3-§8 / C3 / C4）

### Requirement: Victory and cleanup

胜负判定 SHALL 在既定帧阶段完成；玩家离开、House 销毁与清理 MUST 通过唯一所有者，不产生竞争状态。

> 相关 ADR：ADR 0002（既定帧阶段与稳定顺序结算；唯一所有者避免竞争状态，保持逐帧哈希一致）。

#### Scenario: 同帧胜负

- **WHEN** 同一帧内多个胜负条件同时满足
- **THEN** 按稳定顺序只产生一次结算与一组事件

### Requirement: 玩法层唯一状态所有者与实体字段分层

`w3-core` SHALL 以唯一状态所有者集中持有全部权威集合与帧计数 / 定时器 / 随机源 / handle 索引，实体字段按「widget（标识 / 位置 / 生命）→ unit（类型 / 朝向 / 法力 / 防御·回复 / 能力列表 / 订单队列 / 当前行为 / 冷却 / 死亡帧 / buff 表）→ player（种族 / 起点 / gold / lumber / foodCap / 科技 / 英雄 / handicap）」分层（R1.1 / R3.1）。**任何新增权威状态字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12；实测 `crates/w3-core/src/snapshot.rs:159` 为 19，属存量口径差、以实测为准）定义的帧后完整快照与 `first_difference()`**，并跑 `cargo test -p w3-core --test determinism`（ADR 0002 §5 / R12.4）。

#### Scenario: 唯一所有者与分层字段的逐帧哈希一致

- **WHEN** 以相同冻结定义与相同开局命令构造两局并推进若干整数逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和一致、`first_difference()` 为 `None`；权威集合只由唯一所有者持有，表现层与数据注入层 MUST NOT 反写，`w3-core` 零上层依赖（R1.1 / R3.1 / R12.4 / ADR 0002 §5）

#### Scenario: 新增权威状态遗漏进哈希或快照被拦截

- **WHEN** 分层新增任一权威状态字段却未加入状态哈希或由 `SNAPSHOT_VERSION` 定义的完整快照
- **THEN** `cargo test -p w3-core --test determinism` 对应反例断言失败、阻止合并；补齐后全绿，**golden hash 是否变化据实登记、不得声称不变**（R12.4 / `CODEBUDDY.md §5`）

#### Scenario: 单一 owner 与零资产零许可证变更

- **WHEN** 核对本 change 的改动文件清单与 `git status --short`
- **THEN** 仅 `crates/w3-core/` 玩法层模块（`sim-owner` 单一 owner）与本轮 `spec-steward` 的 `openspec/` 四件套；`w3-net` / `w3-relay` / `w3-content` / `w3-app` / CI / 工具脚本 / `docs/references/UPSTREAM.md` 零改动，仓库无任何 MPQ 派生数据 / 真实导出 JSON 入库，不引入 Java / LibGDX 依赖、不改 GPLv3-only 许可证（R12.2 / ADR 0001）

### Requirement: 冻结定义查表组织与 R1 可移动性

系统 SHALL 以构造注入的冻结定义建立「单位 / 技能 / 物品 / 升级 / 玩家」分层查表，对局中 MUST NOT 热更新定义；实体可移动性 MUST 由**定义层数据**（`UnitDef` 种族 / 建筑类别 / 可移动性字段）判定，MUST NOT 用名称白名单或 `f32` / `f64` 判定。**金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 出现在 `Move` 命令的 Scenario 中**；框选含建筑时 MUST 只为可移动单位生成 `Move`，落点按稳定 `EntityId` 顺序且与「只含可移动单位」的落点逐条相同（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）。

#### Scenario: 混合选中集合的可移动性过滤

- **WHEN** 一个「农民 + 主城 + 金矿 + 中立建筑」混合选中集合对地面右键或按 `M`，并经重组后的查表与订单骨架分发
- **THEN** 只为农民生成 `Move`；主城 / 金矿 / 中立建筑 MUST NOT 生成 `Move`、MUST NOT 改变位置；过滤后集合与「只含可移动单位」的落点逐条相同、按稳定 `EntityId` 顺序；`cargo test -p w3-core --test determinism` 与 `unit-orders` 相关回归全绿（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）

#### Scenario: 定义层数据驱动与待核数值不冻结

- **WHEN** 复核查表分类来源、`abilityBehaviors/*.json` 按种族分组不对称与 `CUnitAttack` 的 `float` 数值字段
- **THEN** 分类由定义层数据驱动、不用名称白名单；`[待核]` 数值（含 R5.3 克制矩阵数值）MUST NOT 冻结进权威定义；规则与本机导出数据不符时先标 `[待核]` 回到人拍板、不静默改规则（R1.2 / R5.1 / R5.2 / `WC3-MELEE-RULES.md §14`）

### Requirement: 订单与行为状态机骨架的确定性帧相位

系统 SHALL 在既有 30 Hz 整数帧内以「订单归属校验 → 目标 → 行为 begin / update → 帧计数递增」提供订单 / 行为骨架；命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，MUST NOT 引入 delta / 墙钟 / 渲染帧率 / `f32` 或 `f64` 权威状态；AI 席位仍由既有 `run_ai` 唯一决策、各端确定性重算、MUST NOT 注入联机命令帧；胜负只结算一次、按稳定顺序（R1.3 / R11.4 / R12.2 / R12.7 / ADR 0002 §3-§8）。

#### Scenario: 订单骨架不改命令排序与帧相位

- **WHEN** 经重组后的订单 / 行为骨架处理同一批到期命令并推进若干整数逻辑帧
- **THEN** 排序键与帧相位不变、无 delta / 墙钟 / 渲染帧率、`run_ai` 内部命令不写回命令队列；逐帧状态哈希与相同脚本基线一致、`cargo test -p w3-core --test determinism` 全绿（R12.2 / R12.7 / R11.4 / ADR 0002 §3 / §5）

#### Scenario: 骨架范围收口与后续独立 change

- **WHEN** 复核技能数据驱动、触发器 / JASS 接缝、寻路范围枚举、Melee 初始化动作表与中立实体 / 玩家 / 胜负完整枚举
- **THEN** 一律登记为后续独立 change / 已知限制，本 change 不一次吞下、不臆造语义、不修订 ADR 0002；参考缺口回到人拍板（R9.1 / `UPSTREAM.md:122` / `WC3-MELEE-RULES.md §14`）

### Requirement: 玩法层组织的反向验证与验收边界

涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照的新增或修改回归 MUST 证明缺陷态失败、修复态通过（`CODEBUDDY.md §5` 形态① / ②）；`cargo test -p w3-core --test determinism` MUST 重跑；真窗口人工清单一律「待人工 / 不标通过」，CI MUST NOT 声称已验证真实画面或跨平台确定性新验证（R12.4 / R13.6）。

#### Scenario: 改坏验红

- **WHEN** 在测试内把订单队列 / 权威集合退化为 `HashMap` 迭代顺序、引入 delta 帧推进、旁路归属校验，或令新增权威状态遗漏进状态哈希 / 快照
- **THEN** 对应判据在缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留档，无法构造缺陷态时在 `design.md` 登记理由与替代证据（R12.4 / `CODEBUDDY.md §5`）

#### Scenario: 全量门禁与真窗口人工清单待人工

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-gameplay-architecture --strict` 与 `python tools/scripts/verify_all.py --fingerprint rewrite-gameplay-architecture`
- **THEN** 门禁除 `status: pending` 的预期 fail-closed 信号外全绿、四件套指纹如实记录不回填；真窗口人工清单逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归或 CI 全绿覆盖人工验收（R12.4 / `CODEBUDDY.md §9`）
