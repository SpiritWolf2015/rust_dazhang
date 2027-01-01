# Proposal

## Why

用户 2027-01-01 明确批评「AI 就做了 1%」并要求按 `openwar3` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 的真实玩法行为、沿用「新建总 change、多个子 change、做完归档」的历史模式；本 change 是伞 change `ai-behavior-full-completion-milestone` 的第 11 项子 change（`ai-behavior-milestone-closure`），承接总纲 `tasks.md` §2 与 `design.md`「子 change 序列的参考矩阵映射」。总纲 `tasks.md` §3 规定：11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、三类文档同步结论齐全、人工清单由人工 / VM 给结论后才归档总 change；本项收口三类文档同步、主 specs 合并核对与归档条件。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1`，1.0 范围 `S1`；`docs/references/WC3-MELEE-RULES.md` 为唯一权威，不做范围 N1–N6 不得纳入。阶段：P0–P6 已全部实施并归档（`CODEBUDDY.md §1`），属其后的 1.0 玩法真实行为收口、沿用既有 M6 之后的地基、不新增里程碑编号；相关 ADR 0001（资产与法律）/ 0002（确定性）/ 0004（数值真值运行时读本机合法导出表）/ 0005（命令面只追加 tag、旧版拒绝）。对确定性契约的影响：收口只核对证据与合并 delta specs，不改权威状态 / 哈希 / 快照；双平台 golden hash 逐字节比对与真窗口 `8.x` 仍待人工 / VM。 对资产合规的影响：数值真值一律运行时读本机合法导出表、不冻结编译期常量、不入库，`openwar3`（MIT）只用 Rust 重写等价逻辑、不复制 TypeScript 源文件，`W3AndroidEngine`（AGPLv3）只借鉴语义且优先级更低。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。

## What Changes

- 汇总三类文档同步结论（规则 / 移植 / 源码分析）、主 specs 合并核对、11 项归档状态与人工清单，按归档条件收口本总 change。
- 收口期 MUST 由 `port-doc-syncer` / `analysis-doc-syncer` 按 token / `F:` owner 映射完成推导层回写，`WC3-MELEE-RULES.md` §15 / 附录覆盖对照按 §14 第 5 条同步。
- **不做什么**：不提前归档、不代签人工验收、不改 `R12.7` 已拍板 JASS 形态、不以 CPU 回归冒充已人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以 1 条 ADDED requirement 与 3 个 `#### Scenario:` 登记本子 change 的系统行为；不改既有 requirement 语义。

## Impact

- - 主 specs：11 个子 change 的 ADDED requirements 合并进 `openspec/specs/ai-player-lockstep/spec.md` 后由 `openspec archive` 收口。
- 确定性 / 版本代价：新增权威状态字段 MUST 四处同步（FNV-1a 哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / 恢复 / `AiState::first_difference()`）并按实施时权威值递增一次（首批 30→31）三版本号全套、golden hash 重取、旧版拒绝、反向验证改坏验红与重跑 `tests/determinism.rs`；未新增字段按「内核零改动不 bump」口径。
- 本批只成文，不写 Rust / docs / 工具脚本、不提交、不归档、不执行远端同步；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。
