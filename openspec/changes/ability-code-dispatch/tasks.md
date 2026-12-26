# Tasks

> 1.0 技能全量六棒的 C3。用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」；本 change 只接通语义码 → 行为组合分派，不实现分域具名技能规则。编译 / 测试 / 格式化一律在 Debian13 VM（`/srv/rust_dazhang`）执行。

## 1. 内容层结构特征派生

- [x] 1.1 在 `crates/w3-content/src/definitions.rs` 新增 `AbilityBehaviorRow` 与 `parse_ability_behaviors`，由 `ability_levels` 首级真值行按结构特征派生行为组合位掩码；`FrozenDefinitions.ability_behaviors` 不进内容层 `content_hash`。验证：`cargo test -p w3-content --lib` 通过、无 warning。
- [x] 1.2 在 `crates/w3-content/src/lib.rs` 导出 `AbilityBehaviorRow`；`from_slk_tables` 装配新字段。验证：`cargo test -p w3-content` 全绿。
- [x] 1.3 补内容层回归：各位由对应列独立触发、缺列中性、按 `alias` 升序 / keep-first、`ability_behaviors` 不进内容哈希（含元断言）；形态①反向验证（剔除某列后位掩码必变化）。验证：`definitions_tests.rs` 新增 ≥4 项通过。

## 2. app 注入与内核分派

- [x] 2.1 在 `crates/w3-core/src/gameplay.rs` 给 `FrozenDefinitions` 增加定义层段 `ability_behaviors: BTreeMap<DefId, u64>` 与 `with_ability_behaviors` / 读取入口，`compute_defs_hash()` 只在非空时追加编码段；常量 `ABILITY_BEHAVIOR_BITS` 固定位表（位 → `EffectKind`，合成原创结构码）。验证：`cargo check -p w3-core` 通过。
- [x] 2.2 在 `crates/w3-app/src/inject.rs` 把 `definition_id("code:<code>")` 语义码与位掩码组成注册表注入；缺表 / 空表不注入、既有字节链不变。验证：`cargo test -p w3-app` 全绿。
- [x] 2.3 在 `crates/w3-core/src/gameplay.rs` 的 `resolve_effects()` 按语义码查表并按位序追加 `EffectDef` 原语；不改既有效果链其它分支。验证：`cargo check --workspace` 通过。
- [x] 2.4 补分派回归：位表往返与唯一性、`resolve_effects` 追加原语、注入态 `defs_hash` 内容敏感性（含 `first_difference` 诊断名与元断言）、双实例逐帧哈希 / 快照一致；形态①反向验证（注册表缺失 / 位漏接的缺陷态必被检出）。验证：新增专项 ≥4 项通过，命令输出登记 `decision-memo.md`。
- [x] 2.5 Debian13 VM 全量验收：`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check`、`check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py`；复核 golden hash 与 C2 记录 `0xaf2ac97d2437a5dc` 逐字节一致（合成定义路径不注入注册表）。验证：VM 全绿、三版本号仍 24。

## 3. 文档与规格同步

- [x] 3.1 在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，并按 §14 第 5 条就地更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录：如实登记「C3 语义码分派已接线、分域具名技能与真窗口人工验收仍未承接」，实现状态仍「部分落地」、不升级。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 3.2 同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8（追加 C3 行）。验证：文档与代码现状一致。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值入库。验证：`python tools/scripts/verify_all.py` 资产扫描口径通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 `specs/ability-system/spec.md` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
