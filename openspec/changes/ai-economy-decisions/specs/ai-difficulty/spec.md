## ADDED Requirements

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
