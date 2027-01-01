---
status: 在写
owner: sim-owner
crates: crates/w3-core/
updated: 2027-01-01
---

# 17 AI 难度日程与 run_ai 接缝

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；权威契约见 [ADR 0002](../../decisions/0002-determinism.md)，冻结输入语义见 [16-AI难度语义与冻结定义注入.md](16-AI难度语义与冻结定义注入.md)，决策编排细目见 [18-AI形状表与决策编排.md](18-AI形状表与决策编排.md)。

## 1. 背景

三档难度不新增权威运行态字段，而是把差异折进既有 `AiState` 的决策日程形状。本篇回答「周期怎样由冻结语义列整数派生、`set_ai` / `run_ai` 在哪几处只读消费、`run_ai` 的完整执行顺序是什么」，覆盖 `ai_difficulty_schedule.rs` / `sim_match_world.rs` / `sim_match.rs` / `gameplay.rs`（`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/sim_match_world.rs:1542`）。

## 2. 结论

`[已核]` `ai_difficulty_schedule.rs` 是日程派生的唯一纯函数入口：以既有 `NEUTRAL_PERIOD = 10` 整数帧为中性基准，`injected_decision_period` 只经 `difficulty_rule` 取冻结语义列，用「难度码相对 `MELEE_NORMAL` 的整数偏移 × 该档 `max_upgrade_rank` 两倍」作步长并 `.max(1)`，得到 Newbie 12 / Normal 10 / Insane 4 的严格递减稳定序；`period_for` 对 `None` 与未登记档回落中性 10 帧（`crates/w3-core/src/ai_difficulty_schedule.rs:10`；`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/ai_difficulty_schedule.rs:28`）。

`[已核]` `set_ai` 与 `run_ai` 是只读消费点：`set_ai` 先过 `is_playable_ai_target` 合法目标校验，开启时用 `period_for(self.defs.ai_difficulty())` 写 `AiState.decision_period` 与 `next_decision_frame`；`run_ai` 在目标校验与日程推进处用 `injected_decision_period` 派生同一对既有字段，`None` 态仍走原有 `decision_period.max(1)` 分支，逐字节不变（`crates/w3-core/src/sim_match_world.rs:257`；`crates/w3-core/src/sim_match_world.rs:265`；`crates/w3-core/src/sim_match_world.rs:1542`；`crates/w3-core/src/sim_match_world.rs:1557`；`crates/w3-core/src/sim_match_world.rs:1564`）。

`[已核]` `run_ai` 完整顺序为「取 `AiState.target` → 合法目标与 `next_decision_frame` 校验 → 日程派生 → 注入脚本时 `run_jass_ai` 并 return → 注入态 `ai_decision_pass::run_decision_pass` 并 return → 中性 `Gather` 回落（稳定 `EntityId` 序、`validate_gameplay_command` + `apply_gameplay` 同一门）→ `run_ai_casting`」；施法接缝在注入态由 `run_decision_pass` 末尾复用、在中性态由 `run_ai` 末尾直接调用，脚本分支 return 前不调用；任一步都不写回命令队列、不注入重放、不新增第二套随机流、不改帧阶段（`crates/w3-core/src/sim_match_world.rs:1543`；`crates/w3-core/src/sim_match_world.rs:1572`；`crates/w3-core/src/sim_match_world.rs:1574`；`crates/w3-core/src/sim_match_world.rs:1581`；`crates/w3-core/src/sim_match_world.rs:1585`；`crates/w3-core/src/sim_match_world.rs:1607`；`crates/w3-core/src/sim_match_world.rs:1611`；`crates/w3-core/src/ai_decision_pass.rs:331`）。

`[取舍]` 注入脚本分支优先于决策编排分支、决策编排分支优先于中性回落：三者共用 `run_ai` 已有日程与同源校验接缝，缺源脚本且未注入难度时整条新增路径不存在，故 `None` 态逐帧行为与 golden hash 不变（`crates/w3-core/src/sim_match_world.rs:1569`；`crates/w3-core/src/sim_match_world.rs:1578`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:221`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `ai_difficulty_schedule` | `injected_decision_period` / `period_for` 整数派生 | `crates/w3-core/src/ai_difficulty_schedule.rs:19` |
| `sim_match` | `#[path]` 同模块外置 `difficulty_schedule` / `decision_pass` | `crates/w3-core/src/sim_match.rs:897` |
| `sim_match_world` | `set_ai` / `run_ai` / `run_jass_ai` 唯一接缝 | `crates/w3-core/src/sim_match_world.rs:257` |
| `sim_match_ai_casting` | 施法单一接缝（由 `run_ai` 与决策 pass 复用） | `crates/w3-core/src/sim_match_ai_casting.rs:39` |
| `gameplay` | `AiState` 四字段权威运行态 | `crates/w3-core/src/gameplay.rs:1829` |
| `ai_difficulty_injection_tests` | 三档日程形状 / 中性不变 / 反例元断言 | `crates/w3-core/src/ai_difficulty_injection_tests.rs:315` |

`[已核]` `AiState` 仍是「零或一个目标 + 决策日程 + 周期 + 待处理状态」四字段，注释要求四处同步：`WorldGameplayState::hash`、帧提交后快照（整体 clone）、恢复（整体 clone）与 `AiState::first_difference()`；日程派生只改既有 `decision_period` / `next_decision_frame` 的值，不扩字段（`crates/w3-core/src/gameplay.rs:1824`；`crates/w3-core/src/gameplay.rs:1843`；`crates/w3-core/src/gameplay.rs:2787`；`crates/w3-core/src/sim_match_state.rs:577`；`crates/w3-core/src/sim_match_state.rs:790`）。

`[已核]` `sim_match.rs` 用 `#[path]` 把 `ai_difficulty_schedule.rs` / `ai_decision_pass.rs` 挂成同模块私有子模块，故 `super::difficulty_schedule::*`、`super::decision_pass::*` 可访问 `RtsMatch` 私有项而不需改 `pub` 边界（`crates/w3-core/src/sim_match.rs:897`；`crates/w3-core/src/sim_match.rs:901`；`crates/w3-core/src/ai_decision_pass.rs:18`）。

## 4. 调用链

`[已核]` 帧链为「`step()` 帧阶段 → `run_ai(frame)` → 目标 / 日程校验 → 冻结难度只读派生日程 → 脚本分支 / 决策编排分支 / 中性回落 → 同一 `validate_gameplay_command` + `apply_gameplay` 门 → `run_ai_casting`」；`AiState.pending_tasks` 承接 JASS 执行游标，恢复后从 N+1 继续（`crates/w3-core/src/sim_match_world.rs:1542`；`crates/w3-core/src/sim_match_world.rs:1680`；`crates/w3-core/src/sim_match_frame.rs:3`；`crates/w3-core/src/sim_match_state.rs:792`）。

来源锚：`crates/w3-core/src/sim_match_world.rs:1542`、`crates/w3-core/src/ai_difficulty_schedule.rs:19`

```mermaid
sequenceDiagram
    participant FRAME as step 帧阶段
    participant RUNAI as run_ai
    participant SCHED as difficulty_schedule
    participant JASS as run_jass_ai
    participant PASS as run_decision_pass
    participant GATE as validate_gameplay_command
    participant APPLY as apply_gameplay
    participant CAST as run_ai_casting
    FRAME->>RUNAI: frame 与 AiState.target
    RUNAI->>SCHED: injected_decision_period
    SCHED-->>RUNAI: decision_period 与 next_decision_frame
    alt jass_scripts 非空
        RUNAI->>JASS: 触发器事件 条件 动作
        JASS->>GATE: 内部命令
    else 注入态无脚本
        RUNAI->>PASS: 六张形状表稳定序
        PASS->>GATE: 内部命令
        PASS->>CAST: 编排末尾施法单一接缝
    else 未注入态
        RUNAI->>GATE: 中性 Gather 回落
        RUNAI->>CAST: 帧末尾施法单一接缝
    end
    GATE->>APPLY: 校验通过的命令
    APPLY-->>FRAME: 权威状态变更 不入队
```

上图节点对应 `crates/w3-core/src/sim_match_world.rs:1542` 的 `run_ai` 入口、`crates/w3-core/src/ai_difficulty_schedule.rs:19` 的周期派生与 `crates/w3-core/src/sim_match_world.rs:1581` 的编排分支，逐锚说明见下表。

| 图节点 / 边 | 语义 | 锚 |
|---|---|---|
| `RUNAI` → `SCHED` | 目标校验后只读派生日程 | `crates/w3-core/src/sim_match_world.rs:1557` |
| `SCHED` → `RUNAI` | 严格递减三档周期 | `crates/w3-core/src/ai_difficulty_schedule.rs:24` |
| `alt jass_scripts 非空` | 脚本分支优先并 return | `crates/w3-core/src/sim_match_world.rs:1574` |
| `alt 注入态无脚本` | 决策编排分支并 return | `crates/w3-core/src/ai_decision_pass.rs:318` |
| `alt 未注入态` | 中性 `Gather` 回落 | `crates/w3-core/src/sim_match_world.rs:1601` |
| `GATE` → `APPLY` | 同源校验与执行、不入队 | `crates/w3-core/src/sim_match_world.rs:1607` |
| `PASS` → `CAST` / `RUNAI` → `CAST` | 施法单一接缝两处复用 | `crates/w3-core/src/ai_decision_pass.rs:331` |

来源锚：`crates/w3-core/src/sim_match_world.rs:257`、`crates/w3-core/src/gameplay.rs:1829`

```mermaid
flowchart TD
    SETAI[set_ai 唯一执行入口] --> CHECK[is_playable_ai_target 校验]
    CHECK --> PERIOD[period_for 首帧周期]
    PERIOD --> TARGET[AiState.target]
    PERIOD --> DP[AiState.decision_period]
    PERIOD --> NDF[AiState.next_decision_frame]
    TARGET --> HASH[WorldGameplayState.hash]
    DP --> HASH
    NDF --> HASH
    DP --> DIFF[AiState.first_difference]
    NDF --> DIFF
    HASH --> SNAP[帧提交后 Snapshot.gameplay]
    SNAP --> RESTORE[restore_snapshot 整体恢复]
```

上图节点对应 `crates/w3-core/src/sim_match_world.rs:257` 的 `set_ai`、`crates/w3-core/src/gameplay.rs:1829` 的 `AiState` 与 `crates/w3-core/src/sim_match_state.rs:581` 的整体 clone，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `SETAI` / `CHECK` | 零或一个合法目标 | `crates/w3-core/src/sim_match_world.rs:258` |
| `PERIOD` | 注入态首帧周期派生 | `crates/w3-core/src/ai_difficulty_schedule.rs:28` |
| `DP` / `NDF` | 既有两字段的值被改写 | `crates/w3-core/src/sim_match_world.rs:266` |
| `HASH` / `DIFF` | 四处同步中的两处 | `crates/w3-core/src/gameplay.rs:2853` |
| `SNAP` / `RESTORE` | 四处同步中的另两处 | `crates/w3-core/src/sim_match_state.rs:790` |

## 5. 算法语义

`[已核]` 周期派生全整数、无墙钟、无第二套随机流：`base = 10`、`offset = MELEE_NORMAL - rule.code`、`step = rule.max_upgrade_rank * 2`，`Some((base + offset * step).max(1) as u32)`；`difficulty_rule` 未登记档返回 `None`，`period_for` 用 `and_then` + `unwrap_or(NEUTRAL_PERIOD)` 保持既有日程、不静默回落默认难度行（`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/ai_difficulty_schedule.rs:24`；`crates/w3-core/src/ai_difficulty_schedule.rs:28`；`crates/w3-core/src/ai_difficulty_rules.rs:114`）。

`[已核]` `set_ai` 关闭分支只对当前目标生效、错席不改现目标 / 日程 / 待处理状态；`run_ai` 的日程推进在执行时重新核对已建立的合法目标，不用旧全局扫描，且 `run_jass_ai` 与决策编排都通过 `GameplayCommand::new(frame, target, 0, kind)` 构造 `arrival() == 0` 的内部命令（`crates/w3-core/src/sim_match_world.rs:254`；`crates/w3-core/src/sim_match_world.rs:268`；`crates/w3-core/src/sim_match_world.rs:1546`；`crates/w3-core/src/sim_match_world.rs:1698`）。

`[取舍]` 三档周期形状由 `max_upgrade_rank` 语义列兼任步长来源，是「差异只由查表列体现、不写散落 if 链」约束的折中：它复用语义表已有整数列而非新增难度专属常量表，`period_shape_is_stable` / `neutral_schedule_is_unchanged` 判据配合缺陷态「同周期 / 错序 / 中性周期被改写」元断言防退化（`crates/w3-core/src/ai_difficulty_schedule.rs:14`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:111`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:119`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:409`）。

## 6. 局限与已知缺口

`[待核]` 12 / 10 / 4 帧周期与首波延迟等数值是合成中性形状，真值需本机合法导出表与原版客户端核对：由 `asset-pipeline` 用导出表与客户端对局回放取真值，`sim-owner` 按 ADR 0004 改为运行时注入后复跑 `three_tier_schedule_shape_is_stable` 消项；不把形状写成玩法真值（`crates/w3-core/src/ai_difficulty_schedule.rs:16`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:315`）。

`[待核]` 真窗口三档对局人工清单与 CI 双平台验证归人工 / VM：由程序员在 Windows 与 Linux VM 真窗口核对三档决策节奏并保留输出，AI 不代签；夹具层仅证明日程稳定序与中性态逐字节不变（`crates/w3-core/src/ai_difficulty_injection_tests.rs:221`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:369`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 中性 10 帧基准 | `crates/w3-core/src/ai_difficulty_schedule.rs:10` |
| `injected_decision_period` | `crates/w3-core/src/ai_difficulty_schedule.rs:19` |
| `period_for` | `crates/w3-core/src/ai_difficulty_schedule.rs:28` |
| `#[path]` 子模块挂载 | `crates/w3-core/src/sim_match.rs:897` |
| `set_ai` 只读消费 | `crates/w3-core/src/sim_match_world.rs:257` |
| `run_ai` 完整顺序 | `crates/w3-core/src/sim_match_world.rs:1542` |
| 日程推进分支 | `crates/w3-core/src/sim_match_world.rs:1557` |
| 决策编排分支 | `crates/w3-core/src/sim_match_world.rs:1581` |
| 中性 `Gather` 回落 | `crates/w3-core/src/sim_match_world.rs:1596` |
| `run_jass_ai` 与 `run_ai_casting` | `crates/w3-core/src/sim_match_world.rs:1680` |
| `AiState` 四字段 | `crates/w3-core/src/gameplay.rs:1829` |
| 三档日程稳定序夹具 | `crates/w3-core/src/ai_difficulty_injection_tests.rs:315` |
