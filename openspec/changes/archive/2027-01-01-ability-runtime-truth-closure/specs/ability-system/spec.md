## ADDED Requirements

### Requirement: 技能数值真值运行时注入与 ACbc 分派键核对

系统 SHALL 以 ADR 0004 为口径，令 B 类倍率（7×8 攻防倍率等）与 `ACbc` 独立 code 的数值真值由本机合法导出表在运行时注入、MUST NOT 冻结进编译期常量；缺表 MUST 逐字节回落合成中性值且 `content_hash` 不变，注入真值 MUST 覆盖默认并改变内容身份；`code_id("ACbc")` MUST 由单一语义表精确分派。系统 SHALL 提供内联合成 fixture 回归（不读真实导出数据、不打印真值）与形态①反例元断言。业务规则 `R5.3` / `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0001 / 0002 / 0004。

#### Scenario: 缺表中性回落与真值注入

- **WHEN** 回归分别以 `None` 与含 `damage_matrix` 的合成 misc 表调用 `from_slk_tables` → `freeze_definitions`
- **THEN** 缺表 MUST 得 7×8 中性 100 且 `content_hash` 与 `FrozenDefinitions::empty()` 一致；注入 MUST 覆盖默认、改变 `content_hash`，真值来自数据而非编译期常量

#### Scenario: ACbc 分派键

- **WHEN** 回归以 `code_id("ACbc")` 查 `ABILITY_SEMANTICS`
- **THEN** MUST 命中唯一条目且 FNV 派生稳定可复现，不冻结任何等级真值进编译期常量

### Requirement: 反向验证、VM 完整门禁与三类文档同步诚实边界

系统 SHALL 以形态①反例元断言证明漏注入退化态必失败、正式态必通过；MUST 在 Debian13 VM Linux 下跑完整 `python3 tools/scripts/verify_all.py` 并给出 `Verification OK`（含 `cargo fmt` / `cargo test`），MUST NOT 以宿主机无 cargo 作为门禁未跑的借口；SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `openspec/config.yaml` 的 `rules.tasks` 给出三类同步结论并把数值真值 `[待核]` 升为 `[已核]`（运行时注入形态），MUST NOT 预填执行结论、MUST NOT 把上游编译期默认字面量冒充本项目真值来源。真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」、AI 不代签。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 完整门禁与反向验证

- **WHEN** 在 Debian13 VM 执行完整 `verify_all.py` 与本回归
- **THEN** 结果 MUST 为 `Verification OK` 且回归 4 passed / `determinism` 全绿，漏注入反例 MUST 被判据判红

#### Scenario: 待核消除与人工验收不代签

- **WHEN** 收尾核对三类同步小节与规则文档结论
- **THEN** 数值真值 MUST 登记为 `[已核]`（运行时注入 + VM 端到端证据）、上游编译期默认字面量标 `[取舍]`；真窗口 `8.x` 与 CI 双平台 MUST 保持如实标注状态，未标通过的一律不冒充通过
