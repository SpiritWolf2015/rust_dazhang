# Tasks

> 追溯补规格：本 change 的实施已于 2026-12-26 完成并提交 `2d907c6`（权威层）与 `a37d3e0`（第一批实现），下列任务均已完成勾选，仅作为规格与验收记录的对照，不表示待实施工作。后续批次 MUST 按 `CODEBUDDY.md §8 / §9` 新建独立 change。

## 1. 权威层与工作流补齐（已实施）

- [x] 1.1 按 `openwar3` 口径收窄 ADR 0001 零资产定义并同步 `CODEBUDDY.md §6` / `NOTICE.md` / `UPSTREAM.md` T7 / 规则文档 §0.1 与 §15 / 主 spec `ability-system` / `ability_system.rs` 模块头。验证：`openspec validate --all` 59 passed、`check_encoding.py` 通过。
- [x] 1.2 新增 `openwar3-archaeologist` agent 定义、`port-doc-syncer` token 路由、`CODEBUDDY.md §9` 表、`docs/porting/00-索引.md` token 映射、`docs/INDEX.md` 分层与逐文件登记、`tools/scripts/check_porting_docs.py` 的 `CLASSES` / `ARCHAEOLOGY_PREFIXES`。验证：`python tools/scripts/check_porting_docs.py --selftest` 29 例通过。
- [x] 1.3 落盘 `docs/porting/openwar3/00-索引.md` 与 `details/01-技能语义注册表与分派.md`（九段结构、front matter、逐锚）、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`（本项目源码分析 + 十维并列对照 + mermaid 图），同步 `comparison/00-索引.md` 与 `reports/00-索引.md` 第 13 条。验证：`python tools/scripts/check_porting_docs.py` 输出 `files=24 violations=0 selftest=ok`。

## 2. 第一批技能语义实现（已实施）

- [x] 2.1 只读抽取 `openwar3` `SPELL_HANDLERS` 的 157 个 code 动作组合，生成 `crates/w3-core/src/ability_semantics.rs`（`code_id` 编译期 FNV、`AbilitySemantic`、`ABILITY_SEMANTICS`、`semantics_by_code`、`semantic_effects`），MIT 来源与许可证在 `NOTICE.md` 登记。验证：`cargo check --workspace` 通过、无 warning。
- [x] 2.2 `resolve_effects()` 经 `semantic_effects()` 消费 `def.levels` 多等级真值（amount 取 `data[value_slot]`、duration 取等级持续、召唤类携 `UnitID` 派生键），`SummonUnit` 分支按单位定义键生成实体；外置 `semantic_effects()` 守 `check_code_budget.py` 单文件 2000 行阈值。验证：`cargo fmt --all -- --check`、`check_code_budget.py` `over_limit_files=0`。
- [x] 2.3 补 `crates/w3-app/tests/ability_semantics_dispatch.rs` 4 项（code_id 一致性、真实数值消费、召唤单位键、空注入中性）含元断言。验证：4 passed。
- [x] 2.4 Debian13 VM 全量验收：`cargo test --workspace --no-fail-fast` 136 组 ok / 0 failed、`cargo test -p w3-core --test determinism` 35 passed、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py` / 资产扫描 / 规格门 / 规则文档同步；复核 golden hash `0xaf2ac97d2437a5dc` 与三版本号仍 24。验证：VM 全绿。

## 3. 文档与规格同步

- [x] 3.1 规则文档 §15 追加同日拍板行与第一批实施行、附录 R6 / R7 行末列就地更新；ADR 0001 复核记录、ADR 0002 复核记录、里程碑 §8、`docs/porting/reports/00-索引.md` 第 13 条同步。验证：文档与代码现状一致、无「已完整实现 / 已人工验收」过度声称。
- [x] 3.2 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库。验证：`python tools/scripts/verify_all.py` 资产扫描口径通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 `specs/ability-system/spec.md` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
- **后续批次**（216 个 handler code 全量、`AbilityMetaData.slk` 的 `useSpecific` 字段语义、`DataA..I` 槽位细分、动态等级、逐 code 条件逻辑、AI 施法决策）MUST 新建独立 OpenSpec change 并按 `CODEBUDDY.md §9` 串联，不再按「砍流程」口径直接落盘。
