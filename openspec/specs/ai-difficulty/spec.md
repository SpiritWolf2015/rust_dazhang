# ai-difficulty Specification

## Purpose

TBD - created by archiving change ai-difficulty-semantics. Update Purpose after archive.

## Requirements

### Requirement: 三档难度确定性语义表与精确查表

系统 SHALL 以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/ids.ts:383-385`（`MELEE_NEWBIE=1` / `MELEE_NORMAL=2` / `MELEE_INSANE=3`）、`:402`（`INSANE_HARVEST_FACTOR=2`）、`docs/melee-ai.md:221-266`（The difficulty spread）、`src/ai/aiPlayer.ts:352`（`bypassFog`）、`:726`（`setBuildUpgr` easy 只研 1 级）与 `src/ai/index.ts:37-40,366-369`（newbie 波延迟 / 波间隔 / 扩张耐心）为只读对照，在 `w3-core` 提供三档枚举 `AiDifficulty`、`DIFFICULTY_RULES` 静态表与 `difficulty_rule()` / `script_guard()` / `engine_privilege()` 精确查表判据；MUST 按难度码稳定序、无重复，未知难度码 MUST NOT 命中，MUST 把「Easy 全在脚本守卫、Insane 全在引擎特权、Normal 是两者皆无」表达为可查询语义而非散落 if；MUST NOT 复制 TypeScript 源文件、不新增权威运行态字段、不进状态哈希 / 快照、不 bump 三版本号、不冻结数值真值（ADR 0004，倍率 / 波次帧 / 耐心次数为 `[待核]` 合成中性形状）。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004；`docs/references/UPSTREAM.md`「参考优先级」。

#### Scenario: 稳定序与精确查表

- **WHEN** 回归遍历 `DIFFICULTY_RULES` 并按难度码调用 `difficulty_rule()` / `difficulty_code()` 查表
- **THEN** 三档 MUST 恰各一条、按难度码稳定升序、无重复，未知难度码 MUST 返回 `None`，三档码 MUST 与上游常量数值一致

#### Scenario: 脚本守卫与引擎特权分账

- **WHEN** 对三档分别调用 `script_guard()` 与 `engine_privilege()`
- **THEN** `Newbie` MUST 仅命中脚本守卫、`Insane` MUST 仅命中引擎特权、`Normal` MUST 两者皆不命中，且 newbie 升级上限 / 首波延迟 / 波间隔 / 扩张耐心与 insane 采集倍率分子分别可由查表读出

#### Scenario: 形态①反例元断言

- **WHEN** 故意构造缺表 / 重复 / 错序 / 越权回落 / 伪造难度码的缺陷态
- **THEN** 对应回归 MUST 验红，修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立

### Requirement: 三档难度的冻结定义注入与决策器只读消费

系统 SHALL 在 `w3-core::FrozenDefinitions` 提供 `with_ai_difficulty()` 纯新增构造路径与 `ai_difficulty()` 只读 getter，把三档难度（复用 `ai_difficulty_rules::AiDifficulty`）作为**冻结输入**注入；非空时 MUST 经 `compute_defs_hash` 追加独立编码段进 `defs_hash` / `content_hash` 快照头，空段 MUST 与既有构造逐字节不变（沿用 `with_jass_scripts` / `with_ability_behaviors` 先例，ADR 0004）。`run_ai` MUST 从 `defs` 只读消费难度，在注入态按 `difficulty_rule(code)` 的稳定形状派生 `AiState` 既有日程字段（`decision_period` / `next_decision_frame`，复用四处同步），未注入态 MUST 逐字节不变；MUST NOT 新增权威运行态字段、不 bump 三版本号、不改 `w3-net` 协议 / `MeleeConfig`、不把难度决策命令注入联机 `CommandBatch`、不新增第二套随机流。业务规则 `R12.7` / `R12.2` / `R12.4`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`docs/references/UPSTREAM.md`「参考优先级」；`openwar3/src/ai/index.ts:138,145`、`openwar3/src/game/rts.ts:1401,1465` 落席时传入难度的冻结输入形状作只读对照。

#### Scenario: 冻结输入内容与两端同源

- **WHEN** 用 `with_ai_difficulty()` 分别注入三档并计算 `defs_hash`
- **THEN** 三档 hash MUST 两两不同、与未注入态不同，同档重复注入 MUST 逐字节一致；两端以同一冻结定义构造 `RtsMatch` MUST 同源

#### Scenario: 未注入中性回落逐字节不变

- **WHEN** 不调用 builder 构造 `FrozenDefinitions` 并推进 `run_ai`
- **THEN** `defs_hash` / `content_hash` / golden hash 与既有基线一致，日程仍为 `SetAi` 的 `decision_period=10`，中性 `Gather` 回落逐字节不变

#### Scenario: 三档日程形状与形态①反例

- **WHEN** 注入三档后推进到决策帧并刻意构造「注入未进哈希 / 日程不稳定序 / 未注入态被改写」缺陷态
- **THEN** 三档日程形状 MUST 按难度码稳定序、无重复且可被 `first_difference()` 诊断；缺陷态回归 MUST 验红、修复态通过（`CODEBUDDY.md §5` 形态①）

### Requirement: 建造训练升级决策的 build array 与难度守卫

系统 SHALL 在 `w3-core` 既有 `run_ai` 各端重算接缝内提供建造 / 训练 / 升级决策层，以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/aiPlayer.ts:641-727,860,1372-1394`、`src/ai/scriptAi.ts:948-964`、`src/ai/index.ts:248-266`、`src/ai/human.ts:40-57,76-144` 为只读对照：build array MUST 按稳定序登记 `SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 三类 row 且无重复；决策 pass MUST 按「维修 → 采集切分 → 填 build array → 按 row 次序消费 → 技能点」稳定顺序执行，产出的建造 / 训练 / 升级命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态，`R1.1` 分类下金矿 / 树木 / 主基地等不可移动实体 MUST NOT 出现在 `Move` 命令中。三档差异 MUST 只经 `ai_difficulty_rules.rs` 的 `script_guard()` / `difficulty_rule()` 精确查表表达：`Newbie` 只研 1 级升级与塔、不放二三级生产与第二英雄，`Normal` / `Insane` 走同一建造顺序；`[待核]` 数量 / 等级 / 阈值 MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: build array 稳定序与三类 row 分派

- **WHEN** 以注入难度态构造两个同源 `RtsMatch` 并推进到建造决策帧，遍历 build array 与三类 row 分派结果
- **THEN** 两端 build array MUST 按稳定 `EntityId` / row 序逐字节一致、无重复，三类 row MUST 各自命中且仅经既有命令门产出命令，`defs_hash` / 状态哈希与逐帧 checksum 一致且可被 `first_difference()` 诊断（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: newbie 脚本守卫与未注入中性回落

- **WHEN** 分别注入 `Newbie` / `Normal` / `Insane` 与不注入难度，推进到升级 / 生产 / 第二英雄决策帧
- **THEN** `Newbie` MUST 仅命中 1 级升级与塔、二三级生产与第二英雄 MUST 被 `script_guard()` 拒绝，`Normal` / `Insane` MUST 走同一建造顺序；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变；`[待核]` 阈值缺失时显式失败不静默回落默认档（ADR 0004）

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「AI 决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「newbie 越权回落」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 采集维修扩张决策与 INSANE 收益的 DEPOSIT 端一次性入账

系统 SHALL 在 `w3-core` 既有 `run_ai` 各端重算接缝内提供采集 / 维修 / 扩张决策层，以 `openwar3` 固定提交 `f66d2830` 的 `docs/melee-ai.md:100-179`、`src/ai/aiPlayer.ts:1873-1889,2250`、`src/ai/index.ts:335-370`、`src/sim/world.ts:29876-29899` 为只读对照：harvest slices MUST 累积有序且按声明次序分配、已在正确岗位的单位 MUST NOT 被重复下令；`SetPeonsRepair` MUST 对三档无条件生效且先于采集切分执行，维修 crew MUST 先占用名额再分配余下工人；采集 / 维修 / 扩张命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态，`R1.1` 分类下金矿 / 树木 / 建筑等不可移动实体 MUST NOT 出现在 `Move` 命令中，`R9.3` 交互 MUST 走既有命令面与资源结算。INSANE 双倍采集收益 MUST 只在 DEPOSIT 入账乘一次，且仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2` 维护费 / 税收结算；MUST NOT 改 pickup 端携带量、矿点枯竭时程或资源点权威状态；倍率 `[待核]` MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R3.2` / `R1.1` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: harvest slices 累积有序与 SetPeonsRepair 全难度

- **WHEN** 分别注入三档难度并推进到经济决策帧，按声明次序给出多个 gold / lumber 切片与维修请求
- **THEN** 切片 MUST 累积且按声明优先级分配、已在正确岗位的单位 MUST NOT 被重复下令；三档 MUST 全部执行 `SetPeonsRepair` 且 crew 先占名额，两端决策结果与逐帧状态哈希 MUST 逐字节一致（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: INSANE 收益只在 DEPOSIT 乘一次且穿维护费税收

- **WHEN** 注入 INSANE 倍率并让 worker 完成一次携带 → DEPOSIT 结算，同时刻意比较倍率作用于 pickup 端、乘两次或绕过 `upkeepShare` / `afterTax` 的缺陷态
- **THEN** 入账 MUST 恰乘一次倍率且仍按 `R3.2` 维护费 / 税收折减，pickup 携带量、矿点枯竭时程与资源点权威状态 MUST 与基线一致；缺陷态回归 MUST 验红、修复态通过；未注入态 golden hash 与中性 `Gather` 回落逐字节不变（ADR 0004）

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「采集 / 维修 / 扩张决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「倍率冻结进编译期常量」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: captain 进攻波次与英雄复活计价的六级目标阶梯

系统 SHALL 在 `w3-core` 既有 `run_ai` 各端重算接缝内提供 captain / 进攻波次 / 英雄与复活决策层，以 `openwar3` 固定提交 `f66d2830` 的 `docs/melee-ai.md:64-98,189-205`、`src/ai/index.ts:37-40,272-404`、`src/ai/aiPlayer.ts:2402-2419` 为只读对照：单个 captain 编组的 `pickTarget` MUST 按六级稳定阶梯（城镇受威胁不出击 → `needs_exp` 清扩张 → 拒敌扩张（`IsTowered` / `expSeen` 耐心） → 有攻城且白天或有空军则打主基地 → 等级窗口内野怪营地 → 次要营地 → 兜底敌方主基地）求值且无重复；编队门槛、撤退 / 复原与波次周期 MUST 换算成整数帧并落在既有决策日程内；死去的英雄 MUST 作为 build row 按**复活价**而非基地价计价、复活进行中的队列 MUST 计入 census，避免重复请求与错误预留资源（`R9.3` 走既有命令面与资源结算）；英雄池洗牌 MUST 只读既有 match-owned 主 LCG 当前值、不推进，MUST NOT 新增第二套随机流。三档差异 MUST 只经 `ai_difficulty_rules.rs` 的 `script_guard()` / `difficulty_rule()` 精确查表表达：`Newbie` 首波延迟 / 波间隔 / 扩张耐心由查表读出，`Normal` / `Insane` 无该守卫；`[待核]` 秒数 / 次数 / 等级 / 复活系数 MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量。编组 / 进攻 / 复活命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门，`R1.1` 分类下金矿 / 树木 / 主基地等不可移动实体 MUST NOT 出现在 `Move` 命令中；系统 MUST 沿用形态①「冻结定义只读分派」，MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R1.1` / `R9.3` / `R3.2`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 六级目标阶梯与编队波次整数帧

- **WHEN** 以注入难度态构造两个同源 `RtsMatch` 并推进到进攻决策帧，按六级阶梯与编队门槛遍历 `pickTarget` 结果
- **THEN** 阶梯 MUST 按稳定次序求值、无重复、两端逐字节一致，周期 MUST 为 30 Hz 整数帧且落在既有决策日程内，编组 / 进攻命令 MUST 只经既有命令门产生，`first_difference()` 可诊断（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: newbie 首波守卫与英雄复活计价

- **WHEN** 分别注入 `Newbie` / `Normal` / `Insane` 与不注入难度，推进到首波帧，并让一名英雄阵亡后进入复活队列
- **THEN** `Newbie` MUST 命中首波延迟与波间隔的查表形状、`Normal` / `Insane` MUST 无该守卫；英雄 row MUST 按复活价预留资源且复活中队列计入 census、不重复请求；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变，`[待核]` 数值缺失时显式失败不静默回落默认档（ADR 0004 / `R9.3`）

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「captain 决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「英雄池洗牌推进主 LCG」「注入未进 `defs_hash`」「复活按基地价计价」「newbie 越权回落」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 施法决策分层与不作弊可用性门

系统 SHALL 复用并扩展 `w3-core` 既有 `run_ai_casting` / `sim_match_ai_casting.rs` 接缝，以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/casting.ts:45,226,497-524,605-623`、`docs/melee-ai.md:268-334` 为只读对照提供施法决策分层：施法决策 MUST 有与建造 / 进攻 pass 分离的独立时钟并换算成 30 Hz 整数帧周期；每个 pass MUST 按稳定 `EntityId` 序构造友方池 `own` 与敌方池 `foes`、`seenFoes` 一类可见性过滤 MUST 只读消费 `R10.5` 按玩家视角分槽的**权威迷雾状态**、MUST NOT 反写 `RtsMatch` / 另立第二套网格 / 在此处引入 `bypassFog` 门；`CAST_RULES` 一类规则表 MUST 可精确查表、未知 code 显式失败不静默回落；决策顺序 MUST 稳定（`armAutocasts` → `tickDefend` → `tryCast`）且命令卡序稳定。可用性 MUST 由既有技能 / 命令校验门（`castUseError` 一类）回答魔力、冷却、升级前置、Targets Allowed、目标阵营与「是否有尸体」，AI MUST NOT 比玩家的点击更宽松，非法目标 / 冷却中 / 魔力不足 / 未达升级前置 MUST 被拒绝；施法命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态（`R9.3`），`R1.1` 分类下不可移动实体 MUST NOT 出现在 `Move` 命令中。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；`[待核]` 周期 / 阈值 / 目标评分 MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R9.3` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 独立 pass 时钟与友敌池稳定序

- **WHEN** 以注入难度态构造两个同源 `RtsMatch` 并推进多个施法 pass，遍历 `own` / `foes` / 命令卡序与规则表查表结果
- **THEN** 施法 pass MUST 与建造 / 进攻 pass 分离且为 30 Hz 整数帧周期，友敌池与命令卡序 MUST 按稳定 `EntityId` 序逐字节一致、无重复，未知 code MUST 显式失败；两端逐帧状态哈希一致且可被 `first_difference()` 诊断（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 不作弊可用性门与迷雾权威分槽只读消费

- **WHEN** 构造魔力不足 / 冷却中 / 未达升级前置 / 非法目标 / 无尸体，以及隐身未被反隐揭示的目标
- **THEN** 可用性门 MUST 全部拒绝且 AI MUST NOT 比玩家点击更宽松；可见性过滤 MUST 只读消费 `R10.5` 权威迷雾分槽、不反写权威态 / 不另立第二套网格；迷雾权威态仍进 FNV-1a 哈希、`SNAPSHOT_VERSION` 快照、恢复与 `first_difference()`；未注入态 golden hash 与中性 `Gather` 回落逐字节不变

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「施法决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「绕过 `castUseError` 可用性门」「反写迷雾权威态或另立网格」「注入未进 `defs_hash`」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: INSANE 引擎特权与基于权威迷雾分槽的只读知识门

系统 SHALL 在 `w3-core` 既有 `run_ai` 各端重算接缝内提供 INSANE 引擎特权层，以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/aiPlayer.ts:331-352,376-425`、`src/game/rts.ts:1465-1480`、`src/sim/world.ts:5376-5386,29876-29879`、`docs/melee-ai.md:246-263`、`docs/computer-plus.md:160-175` 为只读对照：特权 MUST 只经 `ai_difficulty_rules.rs` 的 `engine_privilege()` / `difficulty_rule()` 精确查表命中 `Insane`，`Newbie` / `Normal` 与未注入态 MUST 完全不享有；`bypassFog` MUST 只作**基于 `R10.5` 按玩家视角分槽的权威迷雾状态的只读知识门**，只作用于「地图从未承诺的敌方扩张是否可见 / 该扩张是否有塔」两问，敌方主基地、野怪营地、己方城镇属地图已知数据 MUST NOT 受该门控；迷雾 / 视野网格 MUST 仍为 `w3-core` 权威状态并进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、`first_difference()` 与恢复，特权 MUST NOT 反写 `RtsMatch` / 另立第二套网格 / 改写迷雾权威态，表现层只读消费。DEPOSIT 端双倍采集收益 MUST 只在入账乘一次且仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2` 维护费 / 税收结算，MUST NOT 改 pickup 端携带量、矿点枯竭时程或资源点权威状态；倍率 `[待核]` MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量，`R9.3` 交互 MUST 走既有命令面与资源结算。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R3.2` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: engine_privilege 三档分账与 bypassFog 只读知识门

- **WHEN** 分别注入 `Newbie` / `Normal` / `Insane` 与不注入难度，查询 `engine_privilege()` 并构造「地图承诺的敌方主基地 / 野怪营地 / 己方城镇」与「地图未承诺的敌方扩张是否有塔」两类知识问题
- **THEN** 仅 `Insane` MUST 命中引擎特权、其余三态 MUST 完全不享有；知识门 MUST 只放宽后一类两问、地图已知数据 MUST 不受门控；迷雾权威态 MUST 仍进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复且特权不改写它，两端逐帧状态哈希逐字节一致（`R12.2` / `R12.4` / `R12.7` / `R10.5`）

#### Scenario: DEPOSIT 端乘一次且穿维护费税收

- **WHEN** 注入 `Insane` 倍率并让 worker 完成一次携带 → DEPOSIT 结算，同时刻意比较倍率作用于 pickup 端、乘两次、绕过 `upkeepShare` / `afterTax` 或改写矿点枯竭时程的缺陷态
- **THEN** 入账 MUST 恰乘一次倍率且仍按 `R3.2` 维护费 / 税收折减，pickup 携带量 / 矿点枯竭时程 / 资源点权威状态 MUST 与基线一致；缺陷态回归 MUST 验红、修复态通过；未注入态 golden hash 与中性 `Gather` 回落逐字节不变，`[待核]` 倍率缺失时显式失败不静默回落默认档（ADR 0004 / `R9.3`）

#### Scenario: 形态①反例元断言（不作弊边界与不入帧流）

- **WHEN** 故意构造「反写迷雾权威态或另立第二套网格」「地图已知数据被门控」「`Newbie` / `Normal` 越权享有特权」「倍率冻结进编译期常量」「特权决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 四族 AI 经典策略表与按族稳定分派

系统 SHALL 在 `w3-core` 既有 `run_ai` 各端重算接缝内提供四族 AI 策略表，以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/human.ts:22,40,57,133-134,352-373`、`src/ai/orc.ts:19,37,56,161-162,362-382`、`src/ai/elf.ts:29,56,72,178-179,367-404`、`src/ai/undead.ts:29,54,73,146-147,336-396`、`src/ai/index.ts:6-9,67-87`、`docs/melee-ai.md:16-25` 与伞 change 总纲 K12 为**经典四族策略层语义主参考**：四族表 MUST 按稳定族码序登记 `human` / `orc` / `elf` / `undead` 且无重复，未知族 MUST 显式失败不静默回落；按族精确查表分派 MUST 覆盖建造行（`buildSequence`）、英雄池（`heroes`）、技能数组（`setSkills`）、采集切分（`peonAssignment`）与进攻条件（`attackFlags` / `firstWaveReady` / `openingDone`），策略行 MUST 由既有 `ai-build-order-decisions` 的 build array 消费、MUST NOT 另立第二套建造决策源；暗夜脚本名 MUST 对应 `elf.ai` 而非 `nightelf.ai` 一类拼写。Computer+ `src/ai/plus/{profile,plan,power,races}.ts` 与 `docs/computer-plus.md` MUST 只作工程手法对照，其原创数值 MUST NOT 当经典四族 / 经典三档语义主参考或 WC3 数值真值；`[待核]` 建造数量 / 等级 / 阈值 MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量。策略行产出的命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态（`R9.3`），`R1.1` 分类下金矿 / 树木 / 主基地等不可移动实体 MUST NOT 出现在 `Move` 命令中。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R1.1` / `R9.3` / `R3.2`，1.0 范围 `S1` / `S3`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 四族表稳定序与精确查表

- **WHEN** 回归遍历四族策略表并按族码调用精确查表，检查建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件五组形状
- **THEN** 四族 MUST 恰各一条、按稳定族码序、无重复，未知族 MUST 显式失败；暗夜脚本名 MUST 为 `elf.ai`；两端以同一冻结定义构造 `RtsMatch` MUST 同源且逐帧状态哈希一致（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 按族分派与 Computer+ 只作对照

- **WHEN** 分别以四族注入难度态推进决策帧，并刻意构造「把 `PlusProfile` 数值当经典三档真值」「以 `src/ai/plus/` 当四族主参考」「未知族静默回落默认族」缺陷态
- **THEN** 各族 MUST 命中本族策略行且经既有 build array 消费、不产生第二套建造决策源；缺陷态回归 MUST 验红、修复态通过；`[待核]` 数值缺失时显式失败不静默回落默认档；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变（ADR 0004）

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「策略决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）

### Requirement: 三档 AI 决策的确定性回归与决策源唯一性验收

系统 SHALL 在 `w3-core` 既有 `tests/determinism.rs` 与同模块外置 `*_tests.rs` 提供三档 AI 闭环确定性回归层：以同一冻结定义构造两个 `RtsMatch` 并推进到覆盖建造 / 经济 / 波次 / 施法 / 特权 / 四族策略全部决策 pass 的帧，逐帧 FNV-1a 状态哈希 MUST 两端一致；帧提交后完整状态经由 `SNAPSHOT_VERSION` 定义的快照（当前 29）与恢复 MUST 逐字节一致；三档间与注入 / 未注入态差异 MUST 可被 `first_difference()` 独立诊断名定位；未注入态 golden hash 与 `defs_hash` / `content_hash` MUST 与既有基线一致、注入态 MUST 如实改变内容身份并同源核对；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致，即 AI 决策 MUST NOT 作为独立命令注入帧流或回放（`R12.2` / `R12.4` / `R12.7`）。回归 MUST 覆盖命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 序、整数帧 30 Hz 与 `R10.5` 迷雾权威分槽进状态哈希 / 快照 / `first_difference()` / 恢复；未注入态中性 `Gather` 回落 MUST 逐字节不变。回归 MUST 含形态①反例元断言：故意构造决策进帧流 / 第二套 AI 决策源或随机流 / 注入未进 `defs_hash` / 快照漏字段 / 日程不稳定序 / 未注入态被改写缺陷态时 MUST 验红、修复态 MUST 通过（`CODEBUDDY.md §5` 反向验证）。回归只作只读验收，MUST NOT 改变 `run_ai` 决策语义、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；若前序子 change 实施期新增权威字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红。跨平台边界如实登记：Windows 与 Debian 12 x86_64 / rustc 1.99.1 已过离线 golden hash 逐字节比对，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、CPU 回归不冒充全平台达成。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 双实例逐帧哈希、快照往返与 first_difference

- **WHEN** 以三档分别注入同一冻结定义构造双实例并推进覆盖全部决策 pass 的帧，随后做帧提交后快照 → 恢复往返，并刻意制造一处不一致
- **THEN** 双实例逐帧 FNV-1a 状态哈希 MUST 一致、快照往返 MUST 逐字节一致，`defs_hash` / `content_hash` 与 golden hash 口径符合预期；`first_difference()` MUST 给出独立诊断名定位差异，逐帧 checksum 与回放哈希一致（`R12.2` / `R12.4` / `R12.7` / `R10.5`）

#### Scenario: 决策源唯一与不入联机帧流、未注入态逐字节不变

- **WHEN** 对比注入 / 未注入态的联机 `CommandBatch`、回放字节与 `run_ai` 决策结果，并核对 `AiState` 权威字段集合
- **THEN** `CommandBatch` / 回放字节 MUST 与基线逐字节一致、不存在第二套 AI 决策源或随机流；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变；本批不新增权威运行态字段、不 bump 三版本号（ADR 0002 / ADR 0005）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 故意构造「决策进帧流」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「快照漏字段」「日程不稳定序」「未注入态被改写」缺陷态并保留命令输出
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立（测试内构造反例并加元断言防退化）；macOS / ARM64 / 其它 rustc 版本与国际平台 golden hash 比对一律「待人工 / 待 VM」，AI 不代签
