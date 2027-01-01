## ADDED Requirements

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
