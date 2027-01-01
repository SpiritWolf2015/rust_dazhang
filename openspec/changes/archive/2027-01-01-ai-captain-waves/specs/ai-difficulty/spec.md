## ADDED Requirements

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
