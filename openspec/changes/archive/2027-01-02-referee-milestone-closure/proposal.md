# Proposal

## Why

总纲 `tasks.md` §2.10 / §3 与 `proposal.md` 归档条件要求汇总验收十个子 change、三类文档同步收口并归档伞 change。`CODEBUDDY.md §9`「规则文档同步」/「源码分析同步」/ 开发操作手册机械门禁与 `verify_all.py::rule_doc_sync_check()` / `analysis_doc_sync_check()` 要求逐批结论齐全；`WC3-MELEE-RULES.md` §14 第 5 条要求只追加实现状态、不改条文正文。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」；固定提交 `f66d2830` / `305ea3a75` / `18b7a70` / `99a61a06`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- 按总纲归档条件汇总验收十个子 change：归档状态、主 specs 合并、总纲 tasks 全勾、双 AI CPU 回归 / `determinism` / `cargo fmt --all -- --check` / 三个知识库门禁 / `verify_all.py` 全绿、决策源唯一与形态①反例元断言结论齐全。
- 收口期 MUST 完成三类文档同步：`WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/**`、`docs/analysis/**` 与 `docs/INDEX.md` 逐文件登记；就地更新、编号不重排。
- 人工清单如实标注：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」，附录覆盖判定升级属人工拍板、未升级如实登记，AI 不代签。
- 只合并 delta specs 与文档结论：不改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、不新增权威运行态字段、不再 bump 三版本号；全部达标后才归档伞 change。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「裁判观战里程碑汇总验收与三类文档同步收口」requirement；不改既有 requirement 语义。

## Impact

- 只改 `openspec/changes/referee-milestone-closure/` 四件套 / `decision-memo.md`、总纲进度勾选与三类文档同步结论；不改 Rust 源码、不改主 specs 正文（由各子 change 归档时合并）、不改 CI / 权限配置。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：收口不触碰 ADR 0002 契约：不新增权威运行态字段、不进 FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）、不新增随机流、不改 30 Hz 整数帧 / 稳定命令排序；资产合规遵守 ADR 0001 零资产边界；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
