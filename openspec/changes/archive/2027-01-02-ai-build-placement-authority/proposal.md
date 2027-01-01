# Proposal

## Why

用户 2027-01-01 明确批评「AI 就做了 1%」并要求按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 的真实玩法行为、沿用「新建总 change、多个子 change、做完归档」的历史模式；本 change 是伞 change `ai-behavior-full-completion-milestone` 的第 2 项子 change（`ai-build-placement-authority`），承接总纲 `tasks.md` §2 与 `design.md`「子 change 序列的参考矩阵映射」。实证缺口：`Train` 无费用 / 人口 / 生产者能力校验、`build_placement_check` 默认关闭、`tier_requirements` 实跑为空恒 true，实跑每 4 帧刷 5 个随机 rawcode 实体堆在生产者坐标（EI 日志 1360 条 `model fallback`，team-lead 转交结论、非可复核落盘日志）；`crates/w3-net/src/proto/w3net.proto:355-360` 的 `GameplayTrain` 仅 3 字段 + `reserved 4 to 8`，且 `GameplayCommandKind::Train` 在 `crates/` 有 87 处构造点（`grep -rn "GameplayCommandKind::Train" crates/ | wc -l` 命令输出锚），扩字段会让全 workspace 编译失败；lead 2027-01-01 实施期方案对齐修订拍板：命令面改为新增 `GameplayBuild` message 与 `GameplayCommand.oneof` tag 65。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1`，1.0 范围 `S1`；`docs/references/WC3-MELEE-RULES.md` 为唯一权威，不做范围 N1–N6 不得纳入。阶段：P0–P6 已全部实施并归档（`CODEBUDDY.md §1`），属其后的 1.0 玩法真实行为收口、沿用既有 M6 之后的地基、不新增里程碑编号；相关 ADR 0001（资产与法律）/ 0002（确定性）/ 0004（数值真值运行时读本机合法导出表）/ 0005（命令面只追加 tag、旧版拒绝）。对确定性契约的影响：新增建筑放置命令面与建造占位 / 施工进度权威态，MUST 四处同步并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝与反向验证改坏验红。 对资产合规的影响：数值真值一律运行时读本机合法导出表、不冻结编译期常量、不入库，`openwar3`（MIT）只用 Rust 重写等价逻辑、不复制 TypeScript 源文件，`W3AndroidEngine`（AGPLv3）只借鉴语义且优先级更低。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。

## What Changes

- 建筑放置命令面（新变体，lead 2027-01-01 实施期方案对齐修订拍板）：新增 `GameplayCommandKind::Build { worker: EntityId, unit_def: DefId, cell_x: i32, cell_y: i32 }`（`hash_gameplay_command` kind code 43，现有最大 42）与 `crates/w3-net/src/proto/w3net.proto` 的 `message GameplayBuild { uint64 worker = 1; uint32 unit_def = 2; int32 cell_x = 3; int32 cell_y = 4; reserved 5 to 8; }`，`GameplayCommand.oneof` 只追加 `GameplayBuild build = 65;`（现有 tag 4–13 / 33–64 与 `reserved 14 to 32` 一字不动，`GameplayTrain` 与 87 处 `Train` 构造点零改动）；联动 `hash_gameplay_command`（`gameplay.rs:2253`）/ `validate_gameplay_entities`（`:2575`）/ `apply_gameplay`（`sim_match_world.rs:511`）/ `payload.rs:361,365,689` 双向穷尽映射 / `packet.rs:148` `PROTOCOL_VERSION` 30→31 与 `VersionMismatch`；ADR 0005 §3 只追加、旧版明确拒绝、无兼容垫片。
- 建造占位 / 施工进度权威态：选定工人、选址与施工进度 MUST 进 FNV-1a 状态哈希、快照、恢复与 `first_difference()`；建筑未完工不得产兵（`R4.1`）。
- **不做什么**：不注入联机 `CommandBatch`、不改 `R12.7` JASS 形态、不用形状表或 `model fallback` 计数冒充建造完成。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以 1 条 ADDED requirement 与 3 个 `#### Scenario:` 登记本子 change 的系统行为；不改既有 requirement 语义。

## Impact

- - 命令面 / 协议：新增 `GameplayBuild` message 与 `GameplayCommand.oneof` tag 65（只追加 tag、既有 tag 4–13 / 33–64 与 `reserved 14 to 32` 保留）、`hash_gameplay_command` kind code 43、`PROTOCOL_VERSION` 30→31、旧版 `VersionMismatch` 明确拒绝、无兼容垫片；`GameplayTrain` 与 87 处 `Train` 构造点零改动；AI 决策仍不进联机帧流（`R12.2` / §0.3 T5）。
- - 权威态：首批 30→31 后其余批次按实施时权威值递增，不重复 30→31。
- 确定性 / 版本代价：新变体 kind code 43 MUST 与 `hash_gameplay_command` / `payload.rs` 双向穷尽映射同源；新增权威状态字段 MUST 四处同步（FNV-1a 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / 恢复 / `AiState::first_difference()`）并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝、反向验证改坏验红与重跑 `tests/determinism.rs`；未新增字段按「内核零改动不 bump」口径。
- 本批只成文，不写 Rust / docs / 工具脚本、不提交、不归档、不执行远端同步；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。
