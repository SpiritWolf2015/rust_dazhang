# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.9 指定本子 change 承接**三档确定性回归**。前六类子 change 各自在既有 `run_ai` 接缝内接入建造 / 经济 / 波次 / 施法 / 特权 / 四族策略决策，但尚无一个统一回归把「三档 × 双实例逐帧哈希、快照往返、`first_difference()`、golden hash、决策源唯一与不入联机帧流、形态①反例元断言」收成一条验收线；`CODEBUDDY.md §5` 与 ADR 0002 要求任何改动 `crates/w3-core/` 的实现必须通过 `cargo test -p w3-core --test determinism`，且新增 / 修改回归 MUST 证明缺陷态验红。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致，回放数据 MUST 含冻结定义哈希 / 内容哈希 / 命令序列 / 帧号），可加 `R10.5`（迷雾为按玩家视角分槽的权威状态、进哈希 / 快照 / `first_difference()` / 恢复）与 `R1.1`（实体分类），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（`SimFixed` Q47.16 整数数学、整数帧 30 Hz、命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `tests/determinism.rs` 与同模块外置 `*_tests.rs` 回归内新增三档 AI 闭环回归层：双实例逐帧状态哈希比对（同一冻结定义构造两个 `RtsMatch`、推进到覆盖全部决策 pass 的帧）、快照往返（帧提交后完整状态经 `SNAPSHOT_VERSION` 29 快照与恢复逐字节一致）、`first_difference()` 差异诊断（注入 / 未注入与三档间差异有独立诊断名）、golden hash（未注入态与既有基线一致、注入态如实改变内容身份）、决策源唯一与不入联机帧流（`CommandBatch` / 回放字节与基线逐字节一致）、形态①反例元断言（让旧实现必失败、新实现必通过）。
- 回归 MUST 覆盖 `R12.2` 命令稳定排序、`R12.4` 回放逐帧重放、`R12.7` 决策各端重算、`R10.5` 迷雾权威分槽进哈希 / 快照 / `first_difference()` / 恢复；未注入态 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变。
- 回归只作只读验收，MUST NOT 改变 `run_ai` 决策语义、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**。若前序子 change 实施期确需新增权威字段并 bump 29→30，本回归 MUST 按 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、golden hash 重取与反向验证改坏验红一并复核。
- 跨平台确定性边界如实登记：Windows 与 Debian 12 x86_64 / rustc 1.99.1 已过离线 golden hash 逐字节比对（ADR 0002 复核记录），本项目三档回归在 Debian13 VM 执行并回传结论；macOS、其它 CPU 架构（ARM64 等）与其它 rustc 版本仍属待验证项，CPU 回归不冒充全平台达成、不代签人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「三档 AI 决策的确定性回归与决策源唯一性验收」requirement，与既有两条及同批子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/tests/determinism.rs` 与同模块外置 `*_tests.rs`（遵循 `CODEBUDDY.md §2` 代码规模预算与 `*_tests.rs` 命名），不写游戏资产 / 真实导出 JSON。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test -p w3-core --lib`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：本批只加回归、不改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合；未注入态 golden hash 不变。
