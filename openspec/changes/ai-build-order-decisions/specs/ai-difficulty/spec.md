## ADDED Requirements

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
