# Proposal

## Why

用户 2027-01-01 明确批评「AI 就做了 1%」并要求按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 的真实玩法行为、沿用「新建总 change、多个子 change、做完归档」的历史模式；本 change 是伞 change `ai-behavior-full-completion-milestone` 的第 1 项子 change（`ai-truth-definitions`），承接总纲 `tasks.md` §2 与 `design.md`「子 change 序列的参考矩阵映射」。实证缺口（正式参考对照报告要点 3）：`crates/w3-content/src/definitions.rs:212-239` 已有 `build_time` / `gold_cost` / `lumber_cost` / `food_used` / `food_made` 导出列且进 `content_hash()`（`:2338-2345`），`UpgradeDef` 内容层也有 `gold_cost_base`（`:466-490`）；缺的是内核 `crates/w3-core/src/gameplay.rs:333-341` 的 `UnitDef` 仅 7 字段、`:385-389` 的 `UpgradeDef` 仅 3 字段与 `crates/w3-app/src/inject.rs:382-390,449-459` 未接线、`:469-534` builder 链无 `with_hero_revive` / `with_town_hall_upgrade`。故本项是「接线已有导出列」而非新增导出器。 业务规则 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1`，1.0 范围 `S1`；`docs/references/WC3-MELEE-RULES.md` 为唯一权威，不做范围 N1–N6 不得纳入。阶段：P0–P6 已全部实施并归档（`CODEBUDDY.md §1`），属其后的 1.0 玩法真实行为收口、沿用既有 M6 之后的地基、不新增里程碑编号；相关 ADR 0001（资产与法律）/ 0002（确定性）/ 0004（数值真值运行时读本机合法导出表）/ 0005（命令面只追加 tag、旧版拒绝）。对确定性契约的影响：冻结定义层真值进 `defs_hash` / `content_hash` 快照头部、各端构造同一 `FrozenDefinitions`，`run_ai` 读同一输入；`w3-content` 原始 `f64` 坐标不进快照与哈希，不新增权威运行态字段、不 bump 三版本号。 对资产合规的影响：数值真值一律运行时读本机合法导出表、不冻结编译期常量、不入库，`openwar3`（MIT）只用 Rust 重写等价逻辑、不复制 TypeScript 源文件，`W3AndroidEngine`（AGPLv3）只借鉴语义且优先级更低。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。

## What Changes

- 接线 `w3-content` 已有导出列到内核 `UnitDef`（造价 / 生产表 / 食物 / 建造时间）与 `CoreUpgradeDef`（造价前置），经 `w3-app::inject` 冻结进 `defs_hash` / `content_hash`；`FrozenDefinitions` 的 `altar_defs` / `hero_defs` / `town_hall_defs` / `tier_requirements` 槽位已存在且已进 `compute_defs_hash`（`gameplay.rs:435-439,606-625`），本项只补真实注入、不新增槽位。
- 数值真值按 ADR 0004 运行时读本机合法导出表、不冻结编译期玩法常量、不入库；缺表 / 无真值列的合成夹具逐字节不变（ADR 0001 零资产）。
- **不做什么**：不新增导出器、不改 `WC3-MELEE-RULES.md` 条文、不改 `R12.7` 已拍板 JASS 决策形态、不以一条「全绿」回归冒充真实 AI 行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以 1 条 ADDED requirement 与 3 个 `#### Scenario:` 登记本子 change 的系统行为；不改既有 requirement 语义。

## Impact

- - 定义层：`w3-content` 导出列 → `w3-app::inject` → `FrozenDefinitions` 同源核对；`defs_hash` / `content_hash` 随真值注入变化，各端 `run_ai` 可读同一冻结定义。
- 确定性 / 版本代价：新增权威状态字段 MUST 四处同步（FNV-1a 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / 恢复 / `AiState::first_difference()`）并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝、反向验证改坏验红与重跑 `tests/determinism.rs`；未新增字段按「内核零改动不 bump」口径。
- 本批只成文，不写 Rust / docs / 工具脚本、不提交、不归档、不执行远端同步；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。
