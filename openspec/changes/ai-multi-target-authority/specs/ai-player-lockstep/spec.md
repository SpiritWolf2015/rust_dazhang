## MODIFIED Requirements

### Requirement: AI 决策状态为权威状态并进入哈希与快照（ADR 0002 / R12.4）

AI 目标 SHALL 是按稳定 `PlayerId` 序的**多个**非中立 `PlayerId`（由子 change `ai-multi-target-authority` 承接，取代原「零或一个目标」口径），与 `AiState` 生效的决策日程和待处理状态均为模拟权威状态。目标的存在性及其值、日程与待处理状态 MUST 同步覆盖 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（30）定义的快照、快照恢复和 `AiState::first_difference()` 独立诊断名；快照 / 模拟 / 协议版本升为 30，旧版（含 29 与历史 18）显式拒绝（R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 状态哈希与 v8 快照覆盖 AI 决策状态（R12.4 / ADR 0002 §6-8）

- **WHEN** 以冻结开局批的两条 `SetAi{enabled:true}` 开启两个不同目标，推进到非零帧，捕获 v30 快照，恢复新实例后继续
- **THEN** 两目标和待处理状态保持，按 `next_decision_frame` 继续，无重复决策；主随机流仍按每帧一次的既有规则，后续逐帧哈希一致、无首差异

#### Scenario: 新增字段漏进哈希或快照被拦截（ADR 0002 §8 / Q1）

- **WHEN** 构造只改变第二 AI 目标或日程的两状态，再在缺陷路径漏掉新增目标的哈希、快照、恢复或诊断之一（R12.4 / R12.7）
- **THEN** 正式实现哈希 / 字段判据能区分不同状态且恢复正确；覆盖漏项的回归在缺陷态验红，旧快照不能误加载为单 AI 或无 AI

## ADDED Requirements

### Requirement: 多 AI 目标权威态四处同步与三版本号 29→30 全套

系统 SHALL 把 `w3-core::AiState` 由「零或一个 AI 目标」扩为按稳定 `PlayerId` 序的多目标权威运行态；新增权威状态字段 MUST 声明进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30），且 MUST 同时进入 `restore_snapshot()` 恢复与 `AiState::first_difference()` 独立诊断名四处同步。`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` MUST 29→30 全套、旧版本 MUST 显式拒绝，golden hash MUST 按新实现连跑两次实跑重取、反向验证 MUST 改坏验红（`CODEBUDDY.md §5` 形态①）。两 AI 决策 MUST 沿用 `w3-core` 既有 `run_ai` 各端重算接缝与单一 `next_decision_frame` / `decision_period` + 稳定席位序，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 按墙钟补帧或改 `step()` 帧阶段。本 change MUST 以 `## MODIFIED Requirements` 就地收口主 `openspec/specs/ai-player-lockstep/spec.md` 的「零或一个目标」与 v18 版本号措辞。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/game/rts.ts:1215-1255`、`vera20k/docs/Networking.md:120-125`（固定提交 `f66d2830` / `305ea3a75`）作只读对照。

#### Scenario: 多目标四处同步与快照恢复

- **WHEN** 以冻结开局批的两条 `SetAi` 启用两个不同 `player_id` 的目标，推进到非零帧，捕获 v30 快照、恢复新实例后继续
- **THEN** 两目标的存在性与值、日程与待处理状态 MUST 同步覆盖 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30）、`restore_snapshot()` 恢复与 `first_difference()` 独立诊断名；按 `next_decision_frame` 继续、无重复决策、主随机流仍按每帧一次既有规则（`R12.4` / `CODEBUDDY.md §5`）

#### Scenario: 三版本号全套与 golden hash 重取

- **WHEN** 应用版本变更后运行 `cargo test -p w3-core --test determinism -- --nocapture`，并以旧 29 版本快照 / 会话描述符尝试加载
- **THEN** `PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION` MUST 同为 30，旧版本 MUST 显式拒绝、不误加载为单 AI 或无 AI；golden hash MUST 按新实现连跑两次实跑重取且两跑逐字节一致，30 Hz / Q47.16 / 稳定排序 / FNV-1a 不变（ADR 0002 §6-8 / ADR 0005）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「只改第二目标却漏进哈希 / 快照 / 恢复 / 诊断之一」「两目标日程不稳定序」「AI 决策注入联机 `CommandBatch`」「新增第二套随机流」缺陷态
- **THEN** 正式实现 MUST 能区分不同多目标状态且恢复正确；覆盖漏项与决策源退化的回归在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现
