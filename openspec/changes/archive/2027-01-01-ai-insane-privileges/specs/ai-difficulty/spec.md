## ADDED Requirements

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
