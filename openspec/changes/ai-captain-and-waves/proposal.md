# Proposal

## Why

用户 2027-01-01 明确批评「AI 就做了 1%」并要求按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 的真实玩法行为、沿用「新建总 change、多个子 change、做完归档」的历史模式；本 change 是伞 change `ai-behavior-full-completion-milestone` 的第 8 项子 change（`ai-captain-and-waves`），承接总纲 `tasks.md` §2 与 `design.md`「子 change 序列的参考矩阵映射」。实证缺口：`crates/w3-core/src/ai_decision_pass.rs:149-189` 的 `push_wave` 是 `SpawnWave` 计数器、`ai_captain_rules.rs` 只存中性形状；用户批评「AI 啥也没干…军队出动」缺位。`openspec/specs/ai-player-lockstep` 已有内部接缝 `assign_move` / `chase_target` / `order_attack` 与 `AiState.targets` v30 多目标。 业务规则 `R12.7` / `R12.2` / `R1.4` / `R10.5` / `S1`，1.0 范围 `S1`；`docs/references/WC3-MELEE-RULES.md` 为唯一权威，不做范围 N1–N6 不得纳入。阶段：P0–P6 已全部实施并归档（`CODEBUDDY.md §1`），属其后的 1.0 玩法真实行为收口、沿用既有 M6 之后的地基、不新增里程碑编号；相关 ADR 0001（资产与法律）/ 0002（确定性）/ 0004（数值真值运行时读本机合法导出表）/ 0005（命令面只追加 tag、旧版拒绝）。对确定性契约的影响：新增编组 / 进攻 / 撤退权威态 MUST 四处同步并按实施时权威值递增一次 bump 三版本号、golden hash 重取、旧版拒绝、反向验红；决策不进 `CommandBatch`、不新增第二决策源 / 随机流。 对资产合规的影响：数值真值一律运行时读本机合法导出表、不冻结编译期常量、不入库，`openwar3`（MIT）只用 Rust 重写等价逻辑、不复制 TypeScript 源文件，`W3AndroidEngine`（AGPLv3）只借鉴语义且优先级更低。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。

## What Changes

- captain 四态机 + 六级 `pickTarget` ladder + 编组 / 进攻 / 撤退权威态，复用 `assign_move` / `chase_target` / `order_attack` 内部接缝，替换 `SpawnWave` 计数器。
- `openwar3` 的 `ATTACK_PERIOD=1` 浮点秒 / 波次秒数 MUST 换算整数帧；`bypassFog` 只作基于 `R10.5` 权威迷雾分槽的只读知识门、不反写权威态。
- **不做什么**：不改 `R12.7` JASS 形态、不注入联机 `CommandBatch`、不让建筑 / 资源点响应 `Move`。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以 1 条 ADDED requirement 与 3 个 `#### Scenario:` 登记本子 change 的系统行为；不改既有 requirement 语义。

## Impact

- - 权威态：编组 / 进攻 / 撤退进哈希 / 快照 / 恢复 / `first_difference()`；三版本号按当时权威值递增、golden hash 重取。
- 确定性 / 版本代价：新增权威状态字段 MUST 四处同步（FNV-1a 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / 恢复 / `AiState::first_difference()`）并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝、反向验证改坏验红与重跑 `tests/determinism.rs`；未新增字段按「内核零改动不 bump」口径。
- 本批只成文，不写 Rust / docs / 工具脚本、不提交、不归档、不执行远端同步；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。
