## ADDED Requirements

### Requirement: 三档 AI 决策的确定性回归与决策源唯一性验收

系统 SHALL 在 `w3-core` 既有 `tests/determinism.rs` 与同模块外置 `*_tests.rs` 提供三档 AI 闭环确定性回归层：以同一冻结定义构造两个 `RtsMatch` 并推进到覆盖建造 / 经济 / 波次 / 施法 / 特权 / 四族策略全部决策 pass 的帧，逐帧 FNV-1a 状态哈希 MUST 两端一致；帧提交后完整状态经由 `SNAPSHOT_VERSION` 定义的快照（当前 29）与恢复 MUST 逐字节一致；三档间与注入 / 未注入态差异 MUST 可被 `first_difference()` 独立诊断名定位；未注入态 golden hash 与 `defs_hash` / `content_hash` MUST 与既有基线一致、注入态 MUST 如实改变内容身份并同源核对；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致，即 AI 决策 MUST NOT 作为独立命令注入帧流或回放（`R12.2` / `R12.4` / `R12.7`）。回归 MUST 覆盖命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 序、整数帧 30 Hz 与 `R10.5` 迷雾权威分槽进状态哈希 / 快照 / `first_difference()` / 恢复；未注入态中性 `Gather` 回落 MUST 逐字节不变。回归 MUST 含形态①反例元断言：故意构造决策进帧流 / 第二套 AI 决策源或随机流 / 注入未进 `defs_hash` / 快照漏字段 / 日程不稳定序 / 未注入态被改写缺陷态时 MUST 验红、修复态 MUST 通过（`CODEBUDDY.md §5` 反向验证）。回归只作只读验收，MUST NOT 改变 `run_ai` 决策语义、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；若前序子 change 实施期新增权威字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红。跨平台边界如实登记：Windows 与 Debian 12 x86_64 / rustc 1.99.1 已过离线 golden hash 逐字节比对，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、CPU 回归不冒充全平台达成。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 双实例逐帧哈希、快照往返与 first_difference

- **WHEN** 以三档分别注入同一冻结定义构造双实例并推进覆盖全部决策 pass 的帧，随后做帧提交后快照 → 恢复往返，并刻意制造一处不一致
- **THEN** 双实例逐帧 FNV-1a 状态哈希 MUST 一致、快照往返 MUST 逐字节一致，`defs_hash` / `content_hash` 与 golden hash 口径符合预期；`first_difference()` MUST 给出独立诊断名定位差异，逐帧 checksum 与回放哈希一致（`R12.2` / `R12.4` / `R12.7` / `R10.5`）

#### Scenario: 决策源唯一与不入联机帧流、未注入态逐字节不变

- **WHEN** 对比注入 / 未注入态的联机 `CommandBatch`、回放字节与 `run_ai` 决策结果，并核对 `AiState` 权威字段集合
- **THEN** `CommandBatch` / 回放字节 MUST 与基线逐字节一致、不存在第二套 AI 决策源或随机流；未注入态 `defs_hash` / `content_hash` / golden hash 与中性 `Gather` 回落逐字节不变；本批不新增权威运行态字段、不 bump 三版本号（ADR 0002 / ADR 0005）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 故意构造「决策进帧流」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「快照漏字段」「日程不稳定序」「未注入态被改写」缺陷态并保留命令输出
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立（测试内构造反例并加元断言防退化）；macOS / ARM64 / 其它 rustc 版本与国际平台 golden hash 比对一律「待人工 / 待 VM」，AI 不代签
