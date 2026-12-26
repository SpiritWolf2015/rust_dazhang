# Tasks

> 1.0 技能全量实现六个 change 的 C1。用户 2026-12-26 拍板「不升级 JASS VM、技能走 code 分派」与「按 C1→C6 连续实施」；本 change 只做定义层真值通道，不消费语义码、不改行为分派。编译 / 测试 / 格式化一律在 Debian13 VM（`/srv/rust_dazhang`）执行，Windows 本机会话只做只读查询与轻量文档编辑。

## 1. 内容层多等级真值派生

- [x] 1.1 在 `crates/w3-content/src/definitions.rs` 新增 `AbilityLevelRow`，由 `AbilityData` 的 `levels` 列钳制等级数，逐等级读 `DataA1..DataI{N}` / `Cost{N}` / `Cool{N}` / `Cast{N}` / `Dur{N}` / `HeroDur{N}` / `Area{N}` / `Rng{N}` 与 `targs{N}` / `UnitID{N}` / `BuffID{N}` / `EfctID{N}`；定点列沿用既有 `de_fixed_raw` / `de_i64` 口径，缺列显式 0 / 空。验证：`cargo test -p w3-content --lib` 通过、无 warning。
- [x] 1.2 把 `level_data` 挂进内容层 `AbilityDef` 与 `FrozenDefinitions`，并给 `DefinitionKind` 补错误定位标签；`level_data` 按既有 `compute_content_hash()` 口径决定是否编码（只追加、缺表逐字节不变）。验证：`cargo test -p w3-content` 全绿。
- [x] 1.3 补内容层回归：多等级落位与顺序、等级上界钳制、缺列回落、字符串列不进仓库内容（含元断言防恒真）、缺任一必需源表返回空集。验证：`crates/w3-content/src/definitions_tests.rs` 新增 ≥5 项通过。
- [x] 1.4 形态①反向验证（改坏验红）：调换等级列顺序 / 把 `levels` 由 3 改成 1，断言派生等级数或首级数值必变化并加元断言，恢复后 1.3 全绿。验证：缺陷态 `assert_ne!` 通过、恢复后全绿，命令输出登记在 `decision-memo.md`。

## 2. app 注入与内核定义层

- [x] 2.1 在 `crates/w3-core/src/gameplay.rs` 给 `AbilityDef` 增加 `semantic_code: DefId` 与 `levels: Vec<AbilityLevelDef>`（`AbilityLevelDef` 为定宽整数 + 派生键结构），并在 `compute_defs_hash()` 中**只在非空时追加编码段**；既有 `hash_effects` 与合成夹具字节链不变。验证：`cargo test -p w3-core --lib` 通过、`cargo fmt --all -- --check` 通过。
- [x] 2.2 在 `crates/w3-app/src/inject.rs` 的 `freeze_definitions` 把 `level_data` 转成内核等级真值、`definition_id("code:<code>")` 派生语义码、字符串列 FNV 派生稳定键；FNV 碰撞沿用 `InjectError::Definition(DuplicateId)` 显式拒绝；不写死任何 code 字面量 / 技能名 / 数值常量。验证：`cargo test -p w3-app` 全绿、无 warning。
- [x] 2.3 同步 `crates/w3-client/src/melee/defs.rs` 合成夹具的 `AbilityDef` 构造（新字段取中性默认值），保持 `FOUR_RACE_ABILITY_CATALOG_LEN == w3_core::ABILITY_CATALOG_LEN` 断言不退化。验证：`cargo test -p w3-client` 通过。
- [x] 2.4 补 `crates/w3-app/tests/ability_catalog_injection.rs` 回归：注入态 `defs_hash` 内容敏感性（含 `first_difference()` 诊断名与元断言）、缺表回落逐字节不变、`MatchConfig.content_hash` 一致、语义码与别名键分段不碰撞。验证：新增 ≥4 项通过。
- [x] 2.5 在 `crates/w3-app/examples/inject_export.rs` 增加**聚合计数**输出（等级行数 / 非空语义码数，不打印条目 / 名称 / 数值）。验证：`cargo run -p w3-app --example inject_export -- local_data/maps/echoisles local_data/tables` 输出计数与本机导出表行数一致、无明文条目。
- [x] 2.6 Debian13 VM 全量验收：`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/check_code_budget.py`；复核 `cargo run -p w3-core --example golden_hash` 与既有 `0x04767bcef9797bc6` 逐字节一致、三版本号仍 24。验证：VM 全绿、golden hash 未重取。

## 3. 文档与规格同步

- [x] 3.1 在 `decision-memo.md` 的「## 规则文档同步」小节给出「是否需同步 `WC3-MELEE-RULES.md`」结论，并按 §14 第 5 条就地更新附录「规则 → 实现覆盖对照」R6 技能独立行末列与 §15 变更记录：如实登记「C1 定义层真值通道已接线、语义码不消费、行为原语真值与真窗口人工验收仍未承接」，不把代码接线 / CPU 回归冒充规则已完整实现。验证：`openspec validate --specs`、`python tools/scripts/check_encoding.py` 通过，无「已完整实现 / 已人工验收」过度声称。
- [x] 3.2 同步 `docs/decisions/0002-determinism.md` 复核记录（零新增权威运行态字段、不 bump 依据、golden hash 复核、VM 验收结论）与 `docs/roadmap/1.0-gameplay-milestones.md` §8（追加 C1 行）。验证：文档与代码现状一致。
- [x] 3.3 归档前核对资产与法律边界：`git ls-files` 无导出数据 / 四字符 rawcode / MPQ 派生数值入库，`local_data/` 产物 gitignored。验证：`python tools/scripts/verify_all.py` 资产扫描口径通过（CI 双平台与真窗口人工验收归人工或 VM、不标通过）。

## Workflow follow-up

- 归档时把 `specs/ability-system/spec.md` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
