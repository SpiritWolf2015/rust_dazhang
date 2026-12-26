# Proposal — ability-semantics-registry

## Why

用户 2026-12-26 拍板按 `openwar3`（MIT，`README.md:48` 自述零暴雪资产、`.gitignore:6-14` 只排除暴雪资产文件、322 个 rawcode 分派键与 `SPELL_HANDLERS` 入库、数值运行时读本机表）收窄 ADR 0001 零资产定义，并「照抄别人代码的用 rust 实现」；随后指正上一批直接落盘**没有新建 change 按 OpenSpec 流程写代码、没有源码分析知识库文档、subagent 工作流未加 openwar3 token**。本 change 把 2026-12-26 已落盘的第一批技能语义注册表（提交 `a37d3e0`）追溯补成规格记录，并按 `CODEBUDDY.md §8 / §9` 把后续批次纳入 OpenSpec 流程。

## What Changes

- 追溯补规格：`crates/w3-core/src/ability_semantics.rs`（`code_id` 编译期 FNV、`AbilitySemantic`、`ABILITY_SEMANTICS` 157 条、`semantics_by_code` / `semantic_effects`）、`resolve_effects()` 消费 `def.levels` 多等级真值、`SummonUnit` 按 `UnitID` 派生键生成实体、`crates/w3-app/tests/ability_semantics_dispatch.rs` 4 项回归。
- 权威层同步：ADR 0001 2026-12-26 复核记录、`CODEBUDDY.md §6`、`NOTICE.md`、`UPSTREAM.md` T7、规则文档 §0.1 / §15、主 spec `ability-system`、`ability_system.rs` 模块头（提交 `2d907c6`）。
- 工作流补齐：新增 `openwar3-archaeologist` agent 定义、`port-doc-syncer` token 路由、`CODEBUDDY.md §9` 表、`docs/porting/00-索引.md` token 映射（第六类目录 `openwar3/`）、`docs/INDEX.md` 分层与逐文件登记、`tools/scripts/check_porting_docs.py` 的 `CLASSES` / `ARCHAEOLOGY_PREFIXES`；落盘 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`，`reports/00-索引.md` 第 13 条登记。
- 不改确定性契约：零新增权威运行态字段、不改四处同步 / proto / 快照形状 / 三版本号（仍 24）、golden hash `0xaf2ac97d2437a5dc` 不变。
- **后续批次 MUST 按 OpenSpec 流程新建 change**（proposal → specs → design → tasks + decision-memo + 参考对照 + 规格门 + 代码门），不再按「砍流程」口径直接落盘。

## Capabilities

- **New Capabilities**: 无。
- **Modified Capabilities**: `ability-system`（ADDED requirement「技能语义注册表与多等级数值消费」及其 Scenario）。

## Impact

- 代码：仅追溯登记上述已落地文件；本 change 不再新增 Rust 实现。
- 测试：`crates/w3-app/tests/ability_semantics_dispatch.rs` 4 项（code_id 一致性、真实数值消费、召唤单位键、空注入中性）+ 全量 136 组 ok / `determinism` 35 passed。
- 文档：规则文档 §15 / R6 行、ADR 0001 与 0002 复核记录、里程碑 §8、`docs/porting/**` 两篇与索引、`docs/INDEX.md`、`UPSTREAM.md`、`NOTICE.md`、`CODEBUDDY.md §6 / §9`。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，矩阵 T7）按其实现逻辑用 Rust 重写、不复制 TypeScript 源文件、`NOTICE.md` 登记；`WarsmashModEngine`（AGPLv3）仍只读语义参考不复制代码。openwar3 结论不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）。
