---
status: 在写
owner: sim-owner
crates: crates/w3-core/
updated: 2027-01-01
---

# 17 AI 难度日程与 run_ai 接缝

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；权威契约见 [ADR 0002](../../decisions/0002-determinism.md)，冻结输入语义见 [16-AI难度语义与冻结定义注入.md](16-AI难度语义与冻结定义注入.md)，决策编排细目见 [18-AI形状表与决策编排.md](18-AI形状表与决策编排.md)。

## 1. 背景

三档难度不新增权威运行态字段，而是把差异折进既有 `AiState` 的决策日程形状。本篇回答「周期怎样由冻结语义列整数派生、`set_ai` / `run_ai` 在哪几处只读消费、`run_ai` 的完整执行顺序是什么」，覆盖 `ai_difficulty_schedule.rs` / `sim_match_world.rs` / `sim_match.rs` / `gameplay.rs`；v30 多目标编排外置后的唯一编排点见 [20-多目标AI权威态与稳定席位序编排.md](20-多目标AI权威态与稳定席位序编排.md)（`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/sim_match_world.rs:1557`；`crates/w3-core/src/ai_multi_target_pass.rs:22`）。

## 2. 结论

`[已核]` `ai_difficulty_schedule.rs` 是日程派生的唯一纯函数入口：以既有 `NEUTRAL_PERIOD = 10` 整数帧为中性基准，`injected_decision_period` 只经 `difficulty_rule` 取冻结语义列，用「难度码相对 `MELEE_NORMAL` 的整数偏移 × 该档 `max_upgrade_rank` 两倍」作步长并 `.max(1)`，得到 Newbie 12 / Normal 10 / Insane 4 的严格递减稳定序；`period_for` 对 `None` 与未登记档回落中性 10 帧（`crates/w3-core/src/ai_difficulty_schedule.rs:10`；`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/ai_difficulty_schedule.rs:28`）。

`[已核]` `set_ai` 与帧内日程派生的只读消费点：`set_ai` 先过 `is_playable_ai_target` 合法目标校验，开启时用 `period_for(self.defs.ai_difficulty())` 写 `AiState.decision_period` 与 `next_decision_frame`；v30 起 `run_ai` 只转调外置编排 `run_ai_targets`，后者在目标重校验与共享日程推进处用 `injected_decision_period` 派生同一对既有字段，`None` 态仍走原有 `decision_period.max(1)` 分支，单目标形态逐字节不变（`crates/w3-core/src/sim_match_world.rs:260`；`crates/w3-core/src/sim_match_world.rs:268`；`crates/w3-core/src/sim_match_world.rs:1557`；`crates/w3-core/src/ai_multi_target_pass.rs:29`；`crates/w3-core/src/ai_multi_target_pass.rs:32`；`crates/w3-core/src/ai_multi_target_pass.rs:40`）。

`[已核]` v30 的完整顺序为「`run_ai` → `run_ai_targets`（取 `AiState.targets` 稳定席位序快照 → `is_playable_ai_target` 重新校验与 `next_decision_frame` 判定 → 共享日程只推进一次）→ 逐目标 `run_ai_decision_chain`（注入脚本时 `run_jass_ai` 并 return → 注入态 `decision_pass::run_decision_pass` 并 return → 中性 `Gather` 回落，稳定 `EntityId` 序、`validate_gameplay_command` + `apply_gameplay` 同一门 → `run_ai_casting`）」；施法接缝在注入态由 `run_decision_pass` 末尾复用、在中性态由决策链末尾直接调用，脚本分支 return 前不调用；任一步都不写回命令队列、不注入重放、不新增第二套随机流、不改帧阶段（`crates/w3-core/src/sim_match_world.rs:1557`；`crates/w3-core/src/ai_multi_target_pass.rs:23`；`crates/w3-core/src/ai_multi_target_pass.rs:29`；`crates/w3-core/src/ai_multi_target_pass.rs:43`；`crates/w3-core/src/sim_match_world.rs:1565`；`crates/w3-core/src/sim_match_world.rs:1569`；`crates/w3-core/src/sim_match_world.rs:1578`；`crates/w3-core/src/sim_match_world.rs:1593`；`crates/w3-core/src/sim_match_world.rs:1604`；`crates/w3-core/src/ai_decision_pass.rs:351`）。

`[取舍]` 注入脚本分支优先于决策编排分支、决策编排分支优先于中性回落：三者共用既有共享日程与同源校验接缝，缺源脚本且未注入难度时整条新增路径不存在，故 `None` 态逐帧行为不受难度变量影响；v30 的 golden hash 重取来自目标编码段改形而非三档分支，两条结论不互相冒充（`crates/w3-core/src/sim_match_world.rs:1569`；`crates/w3-core/src/sim_match_world.rs:1578`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:221`；`crates/w3-core/examples/golden_hash.rs:1017`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `ai_difficulty_schedule` | `injected_decision_period` / `period_for` 整数派生 | `crates/w3-core/src/ai_difficulty_schedule.rs:19` |
| `sim_match` | `#[path]` 同模块外置 `difficulty_schedule` / `decision_pass` / `multi_target_pass` | `crates/w3-core/src/sim_match.rs:906` |
| `sim_match_world` | `set_ai` / `run_ai` / `run_ai_decision_chain` / `run_jass_ai` 接缝 | `crates/w3-core/src/sim_match_world.rs:1565` |
| `sim_match_ai_casting` | 施法单一接缝（由 `run_ai` 与决策 pass 复用） | `crates/w3-core/src/sim_match_ai_casting.rs:39` |
| `gameplay` | `AiState` 四字段权威运行态（v30 有序目标集合） | `crates/w3-core/src/gameplay.rs:1854` |
| `ai_difficulty_injection_tests` | 三档日程形状 / 中性不变 / 反例元断言 | `crates/w3-core/src/ai_difficulty_injection_tests.rs:315` |

`[已核]` `AiState` 仍是四字段，第一项由 v18 的 `Option<PlayerId>` 改形为 v30 的 `BTreeSet<PlayerId>`「零 / 一 / 两个有序目标」，决策日程 / 周期 / 待处理状态由全部目标共享一份；注释要求四处同步：`WorldGameplayState::hash`（显式长度 + 稳定席位序码）、帧提交后快照（整体 clone）、恢复（整体 clone）与 `AiState::first_difference()`（`ai_targets` 独立诊断名）；日程派生只改既有 `decision_period` / `next_decision_frame` 的值，不扩字段（`crates/w3-core/src/gameplay.rs:1851`；`crates/w3-core/src/gameplay.rs:1854`；`crates/w3-core/src/gameplay.rs:1856`；`crates/w3-core/src/gameplay.rs:1876`；`crates/w3-core/src/gameplay.rs:2572`；`crates/w3-core/src/sim_match_state.rs:581`；`crates/w3-core/src/sim_match_state.rs:797`）。

`[已核]` `sim_match.rs` 用 `#[path]` 把 `ai_difficulty_schedule.rs` / `ai_decision_pass.rs` / `ai_multi_target_pass.rs` 挂成同模块私有子模块，故 `super::difficulty_schedule::*`、`super::decision_pass::*`、`super::multi_target_pass::*` 可访问 `RtsMatch` 私有项而不需改 `pub` 边界（`crates/w3-core/src/sim_match.rs:897`；`crates/w3-core/src/sim_match.rs:901`；`crates/w3-core/src/sim_match.rs:906`；`crates/w3-core/src/ai_decision_pass.rs:25`；`crates/w3-core/src/ai_multi_target_pass.rs:14`）。

## 4. 调用链

`[已核]` 帧链为「`step()` 帧阶段 → `run_ai(frame)` → `run_ai_targets` 目标重校验与共享日程一次推进 → 冻结难度只读派生日程 → 逐目标 `run_ai_decision_chain`（脚本分支 / 决策编排分支 / 中性回落）→ 同一 `validate_gameplay_command` + `apply_gameplay` 门 → `run_ai_casting`」；`AiState.pending_tasks` 承接 JASS 执行游标，恢复后从 N+1 继续（`crates/w3-core/src/sim_match_world.rs:1557`；`crates/w3-core/src/ai_multi_target_pass.rs:29`；`crates/w3-core/src/sim_match_world.rs:1565`；`crates/w3-core/src/sim_match_world.rs:1677`；`crates/w3-core/src/sim_match_frame.rs:3`；`crates/w3-core/src/sim_match_state.rs:797`）。

来源锚：`crates/w3-core/src/sim_match_world.rs:1557`、`crates/w3-core/src/ai_difficulty_schedule.rs:19`

```mermaid
sequenceDiagram
    participant FRAME as step 帧阶段
    participant RUNAI as run_ai
    participant TARGETS as run_ai_targets
    participant SCHED as difficulty_schedule
    participant CHAIN as run_ai_decision_chain
    participant JASS as run_jass_ai
    participant PASS as run_decision_pass
    participant GATE as validate_gameplay_command
    participant APPLY as apply_gameplay
    participant CAST as run_ai_casting
    FRAME->>RUNAI: frame
    RUNAI->>TARGETS: 唯一编排点
    TARGETS->>SCHED: injected_decision_period
    SCHED-->>TARGETS: 共享日程只推进一次
    loop AiState.targets 稳定席位序
        TARGETS->>CHAIN: frame 与 target
        alt jass_scripts 非空
            CHAIN->>JASS: 触发器事件 条件 动作
            JASS->>GATE: 内部命令
        else 注入态无脚本
            CHAIN->>PASS: 六张形状表稳定序
            PASS->>GATE: 内部命令
            PASS->>CAST: 编排末尾施法单一接缝
        else 未注入态
            CHAIN->>GATE: 中性 Gather 回落
            CHAIN->>CAST: 链末尾施法单一接缝
        end
    end
    GATE->>APPLY: 校验通过的命令
    APPLY-->>FRAME: 权威状态变更 不入队
```

上图节点对应 `crates/w3-core/src/sim_match_world.rs:1557` 的 `run_ai` 入口、`crates/w3-core/src/ai_difficulty_schedule.rs:19` 的周期派生与 `crates/w3-core/src/sim_match_world.rs:1565` 的逐目标决策链，逐锚说明见下表。

| 图节点 / 边 | 语义 | 锚 |
|---|---|---|
| `RUNAI` → `TARGETS` | 唯一转调外置编排 | `crates/w3-core/src/sim_match_world.rs:1558` |
| `TARGETS` → `SCHED` | 目标重校验后只读派生日程 | `crates/w3-core/src/ai_multi_target_pass.rs:29` |
| `SCHED` → `TARGETS` | 严格递减三档周期 | `crates/w3-core/src/ai_difficulty_schedule.rs:24` |
| `loop AiState.targets` | 稳定席位序逐目标调用 | `crates/w3-core/src/ai_multi_target_pass.rs:43` |
| `alt jass_scripts 非空` | 脚本分支优先并 return | `crates/w3-core/src/sim_match_world.rs:1571` |
| `alt 注入态无脚本` | 决策编排分支并 return | `crates/w3-core/src/ai_decision_pass.rs:351` |
| `alt 未注入态` | 中性 `Gather` 回落 | `crates/w3-core/src/sim_match_world.rs:1593` |
| `GATE` → `APPLY` | 同源校验与执行、不入队 | `crates/w3-core/src/sim_match_world.rs:1605` |
| `PASS` → `CAST` / `CHAIN` → `CAST` | 施法单一接缝两处复用 | `crates/w3-core/src/ai_decision_pass.rs:364` |

来源锚：`crates/w3-core/src/sim_match_world.rs:260`、`crates/w3-core/src/gameplay.rs:1854`

```mermaid
flowchart TD
    SETAI[set_ai 唯一执行入口] --> CHECK[is_playable_ai_target 校验]
    CHECK --> PERIOD[period_for 首帧周期]
    PERIOD --> TARGET[AiState.targets 按席 insert]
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

上图节点对应 `crates/w3-core/src/sim_match_world.rs:260` 的 `set_ai`、`crates/w3-core/src/gameplay.rs:1854` 的 `AiState` 与 `crates/w3-core/src/sim_match_state.rs:586` 的整体 clone，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `SETAI` / `CHECK` | 按席 insert 或 remove、错席不动其它目标 | `crates/w3-core/src/sim_match_world.rs:260` |
| `PERIOD` | 注入态首帧周期派生 | `crates/w3-core/src/ai_difficulty_schedule.rs:28` |
| `DP` / `NDF` | 既有两字段的值被改写（全目标共享） | `crates/w3-core/src/sim_match_world.rs:268` |
| `HASH` / `DIFF` | 四处同步中的两处（v30 目标段编码） | `crates/w3-core/src/gameplay.rs:2572` |
| `SNAP` / `RESTORE` | 四处同步中的另两处 | `crates/w3-core/src/sim_match_state.rs:586` |

## 5. 算法语义

`[已核]` 周期派生全整数、无墙钟、无第二套随机流：`base = 10`、`offset = MELEE_NORMAL - rule.code`、`step = rule.max_upgrade_rank * 2`，`Some((base + offset * step).max(1) as u32)`；`difficulty_rule` 未登记档返回 `None`，`period_for` 用 `and_then` + `unwrap_or(NEUTRAL_PERIOD)` 保持既有日程、不静默回落默认难度行（`crates/w3-core/src/ai_difficulty_schedule.rs:19`；`crates/w3-core/src/ai_difficulty_schedule.rs:24`；`crates/w3-core/src/ai_difficulty_schedule.rs:28`；`crates/w3-core/src/ai_difficulty_rules.rs:114`）。

`[已核]` `set_ai` 关闭分支只对当前席生效、错席不改其它目标 / 日程 / 待处理状态；`run_ai_targets` 在编排时取 owned 目标快照并按 `is_playable_ai_target` 重新核对存活与归属，不用旧全局扫描；`run_jass_ai` 与决策编排都通过 `GameplayCommand::new(frame, target, 0, kind)` 构造 `arrival() == 0` 的内部命令，经同源校验门直接 `apply_gameplay`、不入队（`crates/w3-core/src/sim_match_world.rs:256`；`crates/w3-core/src/sim_match_world.rs:272`；`crates/w3-core/src/ai_multi_target_pass.rs:23`；`crates/w3-core/src/ai_multi_target_pass.rs:27`；`crates/w3-core/src/sim_match_world.rs:1594`；`crates/w3-core/src/sim_match_world.rs:1695`）。

`[取舍]` 三档周期形状由 `max_upgrade_rank` 语义列兼任步长来源，是「差异只由查表列体现、不写散落 if 链」约束的折中：它复用语义表已有整数列而非新增难度专属常量表，`period_shape_is_stable` / `neutral_schedule_is_unchanged` 判据配合缺陷态「同周期 / 错序 / 中性周期被改写」元断言防退化（`crates/w3-core/src/ai_difficulty_schedule.rs:14`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:111`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:119`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:409`）。

## 6. 局限与已知缺口

`[待核]` 12 / 10 / 4 帧周期与首波延迟等数值是合成中性形状，真值需本机合法导出表与原版客户端核对：由 `asset-pipeline` 用导出表与客户端对局回放取真值，`sim-owner` 按 ADR 0004 改为运行时注入后复跑 `three_tier_schedule_shape_is_stable` 消项；不把形状写成玩法真值（`crates/w3-core/src/ai_difficulty_schedule.rs:16`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:315`）。

`[待核]` 真窗口三档对局人工清单与 CI 双平台验证归人工 / VM：由程序员在 Windows 与 Linux VM 真窗口核对三档决策节奏并保留输出，AI 不代签；夹具层仅证明日程稳定序与中性态逐字节不变，v30 目标编码段改形已另按 `0xe9778c94635978a1` 重取 golden hash，不沿用 v29 基线（`crates/w3-core/src/ai_difficulty_injection_tests.rs:221`；`crates/w3-core/src/ai_difficulty_injection_tests.rs:369`；`crates/w3-core/examples/golden_hash.rs:1021`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 中性 10 帧基准 | `crates/w3-core/src/ai_difficulty_schedule.rs:10` |
| `injected_decision_period` | `crates/w3-core/src/ai_difficulty_schedule.rs:19` |
| `period_for` | `crates/w3-core/src/ai_difficulty_schedule.rs:28` |
| `#[path]` 子模块挂载（含 `multi_target_pass`） | `crates/w3-core/src/sim_match.rs:906` |
| `set_ai` 只读消费 | `crates/w3-core/src/sim_match_world.rs:260` |
| `run_ai` 唯一转调 | `crates/w3-core/src/sim_match_world.rs:1557` |
| 多目标编排与共享日程一次推进 | `crates/w3-core/src/ai_multi_target_pass.rs:22` |
| 逐目标决策链 | `crates/w3-core/src/sim_match_world.rs:1565` |
| 决策编排分支 | `crates/w3-core/src/sim_match_world.rs:1578` |
| 中性 `Gather` 回落 | `crates/w3-core/src/sim_match_world.rs:1593` |
| `run_jass_ai` 与 `run_ai_casting` | `crates/w3-core/src/sim_match_world.rs:1677`；`crates/w3-core/src/sim_match_world.rs:1608` |
| `AiState` 四字段（v30 有序目标集合） | `crates/w3-core/src/gameplay.rs:1854` |
| 三档日程稳定序夹具 | `crates/w3-core/src/ai_difficulty_injection_tests.rs:315` |
