## ADDED Requirements

### Requirement: 协议零真人数 `[Ai, Ai]` 席位表与同源校验

系统 SHALL 让 `w3-net::MeleeConfig::new(0)` 产出稳定序 `[Ai, Ai]` 双 AI 席位表，并以 `ai_targets()` 给出按 `PlayerId` 升序的有序多目标；`digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` MUST 共用同一合法值域校验，零真人数与既有 1|2 真人数形态各自确定性、非法值 MUST 显式失败、MUST NOT 静默降级或新增权威运行态字段。席位表属冻结开局输入，MUST NOT 进入每帧 `compute_state_hash()` 或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）。AI 决策 MUST 落在 `w3-core` 既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；协议值域变化触发的三版本号 29→30 全套 MUST 由子 change `ai-multi-target-authority` 统一处理。业务规则 `R12.7` / `R12.2` / `R12.4` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/docs/Networking.md:113-118`、`openwar3/src/net/lobbySetup.ts:520-559`（固定提交 `305ea3a75` / `f66d2830`）作只读对照。

#### Scenario: 零真人席位表与同源校验

- **WHEN** 以 `MeleeConfig::new(0)` 构造并分别经 `digest_input` / `parse_welcome_melee` / `ReadyClaim::new` / `validate` 往返
- **THEN** `roles` MUST 为 `[Ai, Ai]`、`ai_targets()` MUST 为按 `PlayerId` 升序的两个目标，四条路径摘要一致、既有 1|2 真人数形态逐字节不变；非法 `human_count` 与非同源描述符 MUST 显式失败（`R12.2` / `R12.4`）

#### Scenario: 决策源唯一与帧流只承载真人命令

- **WHEN** 零真人房间开局并推进若干整数帧
- **THEN** 联机 `CommandBatch` / 回放字节 MUST 不含 AI 决策或脚本字节，各端 `run_ai` 重算同一两席、逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`，不出现第二套随机流（`R12.7` / §0.3 T5）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「`ai_targets()` 顺序不稳定」「四路径值域不共用」「零真人数静默降级为 1 真人」「AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），证据可重现，不另建测试模拟代替验红
