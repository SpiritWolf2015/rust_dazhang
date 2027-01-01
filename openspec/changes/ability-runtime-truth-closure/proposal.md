## Why

用户 2027-01-01 明确质疑「B 类倍率 / `ACbc` 数值真值仍 `[待核]`，你这不是还没有完整技能吗？为什么停下来了呢」，并要求不能以「宿主机无 cargo」为门禁借口。按 `CODEBUDDY.md §3`「能自查先自查」与 ADR 0004「真值运行时读玩家本机合法导出表、不冻结进编译期常量」核对：`[待核]` 的消除方式**不是**把数值冻结进编译期常量，而是核实运行时注入链路并用本机合法导出数据端到端核对。Debian13 VM 上有 `local_data/tables/Misc/MechanismValues.yaml`（R5.3 7×8 攻防倍率真值）、`local_data/tables/Units/AbilityData.yaml`（`alias: ACbc` → `code: ANbf`、`race: creeps` 等真值列），`inject_export` 端到端给出 `ability_catalog=799 ability_levels=978 ability_semantic_codes=799 content_hash/defs_hash/state_hash`；`crates/w3-core/src/melee_mechanisms.rs:797` 的 `MeleeMechanismsConstants.damage_matrix` 与 `crates/w3-content/src/definitions.rs:1426` 的 `parse_mechanisms` 证明真值由导出表注入并进内容身份。依据 1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R5.3` / `R6` / `R12.2` / `R12.4`；引用 ADR 0001 / 0002 / 0004。

## What Changes

- 新增 `crates/w3-app/tests/ability_runtime_truth.rs`：四个内联合成 fixture 回归，断言缺表逐字节回落 7×8 中性 100、真值注入覆盖默认并改变 `content_hash`、`code_id("ACbc")` 由单一语义表精确分派、形态①反例元断言；不读真实导出数据、不打印真值、不冻结数值进编译期常量。
- 用 Debian13 VM 的本机合法导出表端到端核对（`inject_export`），并在 VM Linux 下跑完整 `python3 tools/scripts/verify_all.py` → `Verification OK`（含 `cargo fmt` / `cargo test`），不再以宿主机无 cargo 为借口。
- 按 §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 同步三类文档结论，把「B 类倍率 / `ACbc` 数值真值」从 `[待核]` 升为 `[已核]`（运行时注入形态 + VM 端到端证据），并如实登记上游编译期默认字面量不作本项目真值来源这一 `[取舍]`。
- 不改 `R-x.y` 条文正文、S1–S6 / N1–N6 范围、参考项目数量、归档历史件（按先例零改）、不新增权威运行态字段、不 bump 三版本号。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：新增「技能数值真值运行时注入与 ACbc 分派键核对」「反向验证、VM 完整门禁与三类文档同步诚实边界」两条 requirement 与可执行 Scenario。

## Impact

- 代码：`crates/w3-app/tests/ability_runtime_truth.rs` 新增；`crates/w3-core/src/` 与 `crates/w3-content/src/` 零改动。
- 文档：`WC3-MELEE-RULES.md`、`docs/porting/00-索引.md`、`docs/analysis/core/02-技能链与语义注册表.md`。
- 门禁：Debian13 VM 完整 `verify_all.py` → `Verification OK`；宿主机编码 / 源码约定 / 代码预算 / 三个知识库门禁与 `verify_all.py` 的 Python 部分。
- 确定性：不触碰 ADR 0002 契约；真值进内容身份（`content_hash`），不进权威运行态 / 状态哈希 / 快照。
