# Proposal — m6-jass-vm-ai

## Why

M1「真值与定义层拓扑」、M2「订单 / 行为状态机」、M3「四族完整化 + 迷雾权威化」、M4「能力 / 效果层全量」、M5「世界内容」均已归档，1.0 里程碑 M6 的三个前置（依赖 M3、M4、M5）已就绪。按 `docs/roadmap/1.0-gameplay-milestones.md:56` M6 行，本 change 承接**完整 JASS VM + 触发器 + AI 六类行为**：1.0 范围 S1（含真人 VS AI 敌人玩家）、业务规则 `docs/references/WC3-MELEE-RULES.md` 的 R12.7 / R12.2 / R7.6，并以 §0.3 T5 已拍板口径、ADR 0002 确定性硬门禁、ADR 0001 零资产边界为约束。

现状是「AI 只有空闲单位采集语义、JASS VM / 触发器只留契约声明」：`crates/w3-core/src/sim_match_world.rs:1405` 的 `run_ai` 每帧只对目标席空闲单位下发 `Gather`，`AiState`（`crates/w3-core/src/gameplay.rs:1695`）只有目标 / 决策日程 / 周期 / 待处理任务四个权威字段；主 spec `ai-player-lockstep` 的「完整 JASS VM + 触发器作为 AI 决策器内部形态（2026-12-18 用户拍板 / R12.7 / §0.3 T5 / S1）」明确写「实施由 M6 批次承接，本条不冒充已实现」（`openspec/specs/ai-player-lockstep/spec.md:145`）。2026-12-18 用户经 `AskUserQuestion` 拍板「完整 JASS VM + 触发器」纳入 1.0（ADR 0003 第七次修订 `docs/decisions/0003-scope.md:180`），§0.2 N5 已同步收敛、R12.7 已补口径、`docs/roadmap/1.0-gameplay-milestones.md:56` 已把 M6 扩为「JASS VM + 触发器 + 六类行为」，但实现尚未发生。

## What Changes

- **完整 JASS VM + 触发器运行时**：脚本（`common.j` / `Blizzard.j` / 地图 JASS / melee AI 脚本）运行时读玩家本机合法客户端导出、不入库；解析 / 执行落在 30 Hz 整数帧与 `SimFixed` Q47.16 整数域，触发器事件 / 条件 / 动作与原生函数子集按稳定 `EntityId` / 稳定触发序确定性地进入既有帧阶段，MUST NOT 引入墙钟 / 浮点权威态 / 第二大状态所有者 / `HashMap` 迭代顺序（ADR 0002）。脚本身份与注入内容由 `defs_hash` / `content_hash` 同源校验，零资产、不复制 AGPLv3 代码、不引入 Java / LibGDX / Netty 依赖（ADR 0001 路径 A / ADR 0004）。
- **AI 六类行为以 JASS 脚本决策覆盖**：在既有 `run_ai` / `AiState.pending_tasks` 接缝上把建造 / 训练 / 进攻 / 战斗 / 清野 / 结算六类行为改为 JASS 脚本决策，各端确定性重算、决策 MUST NOT 进联机 `CommandBatch`（§0.3 T5 已拍板口径不变）；AI 命令仍经与玩家同源的 `validate_gameplay_command` 校验入口、内部命令不写回队列、不注入重放（R12.7 / R12.2 / ADR 0005）。
- **确定性契约全套**：如实施期确需新增权威状态字段（VM 执行游标 / 触发器登记 / 决策队列等），MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，按 ADR 0002 §6-8 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取、`cargo test -p w3-core --test determinism` 全绿与反向验证（改坏验红）；不新增帧阶段外的第二套随机流、不改 `w3net.proto` message / oneof / tag 之外的扩范围、不扩展 `WorldView` / `EntityView`。
- **范围边界不扩**：N3 自定义地图 / N4 剧情战役仍属 1.0 不做，JASS VM 能力不等于开放自定义地图形态（边界重评如实登记为待拍板）；R7.6 道具效果继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 直接执行任意 JASS 技能；不重建 M1 第六块已删的 4 张自定义结构表（16→12 张必需表契约不变）。M7 联机 / 回放 / 操作层收口与 1.0 人工验收不在本 change 范围（里程碑 `:57`）。
- **验收**：真人 VS AI 打完一局 1v1 Melee、JASS 脚本决策各端重放哈希一致、脚本 / 资产零入库（里程碑 `:56`）；CPU 判据 + 形态①元断言 / 形态② A-B 对照、`cargo test --workspace`、`cargo fmt --all -- --check` 全绿。

## Capabilities

### New Capabilities

- `jass-vm-triggers`: 完整 JASS VM + 触发器运行时——本机合法导出脚本的运行时读取与内容身份、整数帧确定性解释执行、触发器事件 / 条件 / 动作与原生函数子集、零资产与 ADR 0002 契约边界。
- `ai-jass-decisions`: JASS 脚本驱动的 AI 六类行为——在 `run_ai` / `AiState.pending_tasks` 接缝上覆盖建造 / 训练 / 进攻 / 战斗 / 清野 / 结算，各端重算、决策不进联机命令帧流。

### Modified Capabilities

- `ai-player-lockstep`: 把「完整 JASS VM + 触发器作为 AI 决策器内部形态」的承接声明收口为 M6 实际契约（补 VM 执行 / 触发器确定性 / 六类行为判据），并就地订正「范围边界与后续承接」中「AI 全量行为登记为后续 change / 已知限制」的过时口径；§0.3 T5 已拍板三口径不变。

## Impact

- 代码：`crates/w3-core/src/`（JASS VM / 触发器运行时与权威态、`run_ai` 接缝、`compute_state_hash()` / `snapshot.rs` / `state_hash.rs` / `sim_match_frame.rs` 帧阶段）；`crates/w3-content` / `w3-app` 运行时注入本机合法导出脚本与内容身份；`crates/w3-client` / `w3-render` 只读消费、MUST NOT 反写模拟状态。
- 验收：真人 VS AI 一局 1v1 Melee 闭环 CPU 判据、JASS 决策各端重放逐帧哈希 / 快照一致、形态① / ②反向验证、`determinism` 与 `cargo test --workspace` 全绿、旧版本明确拒绝（若触发版本 bump）、`cargo fmt --all -- --check`；`python tools/scripts/verify_all.py` 门禁与 CI 双平台由人工 / VM 执行，真窗口 8.x 人工清单一律「待人工 / 待 VM」、不标通过。
- 资产 / 法律：脚本留玩家本机、不入库（ADR 0001 路径 A / ADR 0004）；`WarsmashModEngine`（AGPLv3）只读语义参考、不复制代码；五个参考项目只读（`docs/references/UPSTREAM.md` 矩阵 T3 / T4 / T7）。
- 确定性：新增权威字段与三版本号 bump 属 ADR 0002 契约变更，MUST 走全套复核；跨平台确定性 macOS / ARM64 / 其它 rustc 版本仍属待验证项，不声称全平台达成。
