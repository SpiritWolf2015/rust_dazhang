---
status: 在写
owner: sim-owner
crates: crates/w3-core/
updated: 2027-01-02
---

# 10 JASS VM 与 AI 施法

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；权威契约见 [ADR 0002](../../decisions/0002-determinism.md) 与 `CODEBUDDY.md §5`，1.0 范围见 `WC3-MELEE-RULES.md §0`。

## 1. 背景

1.0 纳入「完整 JASS VM + 触发器」与真人 VS AI 玩家。本篇回答「JASS 解释器如何按整数步预算运行、AI 施法决策如何与玩家共用可用性门」，对应 `jass_vm.rs` / `sim_match_ai_casting.rs` / `sim_match_world.rs`。

## 2. 结论

`[已核]` `jass_vm.rs` 是自研整数 VM：`JASS_SCRIPT_SCHEMA` 版本常量、`JASS_CURSOR_KEY` / `JASS_SEQUENCE_KEY` / `JASS_TASK_KEY_BASE` 划分任务键空间、`JASS_STEP_BUDGET = 16` 限制每帧步数、`JASS_REGISTER_COUNT = 4`，操作码以 `OP_CONST` / `OP_ADD` / `OP_TEST` / `OP_JUMP_IF_FALSE` 等整数常量定义（`crates/w3-core/src/jass_vm.rs:31`；`crates/w3-core/src/jass_vm.rs:34`；`crates/w3-core/src/jass_vm.rs:40`；`crates/w3-core/src/jass_vm.rs:42`；`crates/w3-core/src/jass_vm.rs:46`）。

`[已核]` JASS 侧访问被限定为视图与动作计划：`jass_vm_view` 返回只读 `JassVmView`、`probe_jass_trigger(order)` 返回 `Result<JassActionPlan, JassRejection>`，显式拒绝而非静默降级；`sim_match_ai_casting.rs` 的 `impl RtsMatch` 承载 AI 施法决策；v30 起 `probe_jass_trigger` 的只读投影按稳定席位序取首目标，权威编排仍迭代 `AiState.targets` 全集合（细目见 [20-多目标AI权威态与稳定席位序编排.md](20-多目标AI权威态与稳定席位序编排.md)）（`crates/w3-core/src/sim_match_world.rs:1723`；`crates/w3-core/src/sim_match_world.rs:1731`；`crates/w3-core/src/sim_match_ai_casting.rs:39`）。

`[取舍]` 任务键用独立键基址与稳定键序，避免与命令 / 实体 ID 空间碰撞；VM 步预算钉住每帧工作量，属「整数帧 + 稳定排序」契约在脚本侧的延伸（`crates/w3-core/src/jass_vm.rs:38`；`crates/w3-core/src/jass_vm.rs:40`；`crates/w3-core/src/order_behavior.rs:28`）。

`[已核]` AI 三档批次的施法形状层不新增第二套施法决策源：`ai_casting_rules.rs` 登记 `CAST_PASSES` / `CAST_DECISION_ORDER` / `CAST_COMMAND_CARD_ORDER` 与 `cast_admission` 不作弊可用性门，`ai_decision_pass.rs` 的 `casting_pass_is_legality_first` 只做形状守卫，实际 `Cast` 命令仍由 `run_ai_casting` 单一接缝产出；细目见 [18-AI形状表与决策编排.md](18-AI形状表与决策编排.md)（`crates/w3-core/src/ai_casting_rules.rs:68`；`crates/w3-core/src/ai_casting_rules.rs:144`；`crates/w3-core/src/ai_decision_pass.rs:247`；`crates/w3-core/src/ai_decision_pass.rs:549`；`crates/w3-core/src/sim_match_world.rs:1617`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `jass_vm` | 脚本 schema、键空间、步预算、操作码 | `crates/w3-core/src/jass_vm.rs:31` |
| `sim_match_ai_casting` | AI 施法决策与稳定排序 | `crates/w3-core/src/sim_match_ai_casting.rs:39` |
| `sim_match_world` | JASS 视图与触发器探测 | `crates/w3-core/src/sim_match_world.rs:1723` |
| `ability_conditional` | 条件规则与效果链（AI 与玩家共用） | `crates/w3-core/src/ability_conditional.rs:78` |
| `sim_match_state` | 权威状态只读视图 | `crates/w3-core/src/sim_match_state.rs:195` |
| `ai_casting_rules` | 施法 pass 形状表与 legality gate | `crates/w3-core/src/ai_casting_rules.rs:93` |

`[已核]` AI 与玩家走同一套可用性门与效果链装配，AI 只负责「选谁 / 何时施法」的决策层，不另立模拟状态；决策结果仍按稳定键序提交（`crates/w3-core/src/ability_conditional.rs:201`；`crates/w3-core/src/sim_match_ai_casting.rs:39`）。

## 4. 调用链

`[已核]` 链路为「帧结算 → `probe_jass_trigger` 触发器探测 → `JassActionPlan` 动作计划 → `jass_vm_view` 只读执行 → 命令 / 效果链；AI 另走 `sim_match_ai_casting` 决策 → 同一效果链出口」（`crates/w3-core/src/sim_match_world.rs:1731`；`crates/w3-core/src/ability_conditional.rs:201`；`crates/w3-core/src/sim_match_frame.rs:3`）。

来源锚：`crates/w3-core/src/jass_vm.rs:40`、`crates/w3-core/src/sim_match_world.rs:1723`

```mermaid
flowchart TD
    FRAME[整数帧结算] --> PROBE[probe_jass_trigger 触发器探测]
    PROBE --> PLAN[JassActionPlan 动作计划]
    PLAN --> VM[jass_vm_view 步预算执行]
    VM --> CHAIN[resolve_effects_with_semantics 同一效果链]
    FRAME --> AI[sim_match_ai_casting 决策]
    AI --> CHAIN
    CHAIN --> STATE[权威状态]
    STATE -.只读视图不反写.-> VM
```

上图节点对应 `crates/w3-core/src/sim_match_world.rs:1731` 的触发器探测、`crates/w3-core/src/jass_vm.rs:40` 的步预算与 `crates/w3-core/src/ability_conditional.rs:201` 的效果链出口，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `PROBE` / `PLAN` | 触发器探测与动作计划 | `crates/w3-core/src/sim_match_world.rs:1723` |
| `VM` | 键空间与操作码 | `crates/w3-core/src/jass_vm.rs:46` |
| `AI` | AI 施法决策 | `crates/w3-core/src/sim_match_ai_casting.rs:39` |
| `CHAIN` | 效果链单一出口 | `crates/w3-core/src/ability_conditional.rs:268` |

## 5. 算法语义

`[已核]` `OP_CONST` / `OP_ADD` / `OP_TEST` / `OP_JUMP_IF_FALSE` 把 VM 指令集钉成整数常量，`JASS_TASK_KEY_BASE` 与 `JASS_CURSOR_KEY` / `JASS_SEQUENCE_KEY` 让任务状态可按稳定键序进哈希（`crates/w3-core/src/jass_vm.rs:34`；`crates/w3-core/src/jass_vm.rs:36`；`crates/w3-core/src/jass_vm.rs:38`；`crates/w3-core/src/jass_vm.rs:52`）。

`[取舍]` `JASS_STEP_BUDGET` 与 `SLOT_PLAN_BUDGET` 同属「每帧固定工作量」口径；`JassRejection` 让不支持的脚本动作显式失败，不静默跳过（`crates/w3-core/src/jass_vm.rs:40`；`crates/w3-core/src/order_behavior.rs:28`；`crates/w3-core/src/sim_match_world.rs:1731`）。

## 6. 局限与已知缺口

`[待核]` 完整 JASS VM 与触发器在 1.0 范围内的实现状态以 `WC3-MELEE-RULES.md` §0 与 `openspec/specs/` 为准，本篇只描述源码结构，不冒充「规则已完整实现」（`crates/w3-core/src/jass_vm.rs:31`）。

`[待核]` 真窗口人工清单、CI 双平台验证归人工 / VM、AI 不代签；数值真值仍运行时读本机导出表（`crates/w3-content/src/definitions.rs:1154`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 脚本 schema 与键空间 | `crates/w3-core/src/jass_vm.rs:31` |
| 步预算与寄存器数 | `crates/w3-core/src/jass_vm.rs:40` |
| 操作码常量 | `crates/w3-core/src/jass_vm.rs:46` |
| JASS 只读视图 | `crates/w3-core/src/sim_match_world.rs:1723` |
| 触发器探测 | `crates/w3-core/src/sim_match_world.rs:1731` |
| AI 施法决策 | `crates/w3-core/src/sim_match_ai_casting.rs:39` |
| AI 施法决策分层与友敌池（子 change 2.3） | `crates/w3-core/src/ability_ai_casting_rules.rs:1` |
| AI 三档施法形状与 legality 守卫 | `crates/w3-core/src/ai_casting_rules.rs:93` |
| 决策 pass 复用施法单一接缝 | `crates/w3-core/src/ai_decision_pass.rs:549` |
