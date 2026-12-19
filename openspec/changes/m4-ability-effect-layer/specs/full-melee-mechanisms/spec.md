# Spec Delta

## MODIFIED Requirements

### Requirement: R5.3 攻击类型 × 护甲类型克制倍率矩阵（R5.3）

系统 SHALL 以「攻击类型 × 护甲类型」二维矩阵结算伤害克制（R5.3 / `WC3-MELEE-RULES.md:157`），并 SHALL 把矩阵查表接到 M4 效果组合结算的伤害 / 目标过滤环节，与空中 / 溅射判据按稳定 `EntityId` 顺序消费（R5.3 / R5.4 / R5.6 / S3）。矩阵倍率一律 `[待核]` + 合成占位、由运行时玩家本机合法数据表注入、MUST NOT 冻结原版真值或据参考项目硬编码值臆造、MUST NOT 入库（`WC3-MELEE-RULES.md:353,374-391` / ADR 0001 / ADR 0004 / §14）；`SimFixed` 整数运算、MUST NOT 引入 `f64`（ADR 0002 / ADR 0004）。R5.5 高地加成 1.0 是否纳入仍属待拍板项，MUST NOT 静默纳入（§14 第 2 条）。

#### Scenario: 二维矩阵查表且数值占位（R5.3 / ADR 0002）

- **WHEN** 在干净环境（不含 `config.toml` 与导出目录）构造冻结定义、以不同攻击 / 护甲类型组合提交伤害结算
- **THEN** 伤害按二维查表确定产出、逐帧哈希一致；每个倍率为编译期合成整数常量、`[待核]` 标注齐全、不含 MPQ 派生数据 / 原版字段名 / rawcode / 具体数值；`Grep` 无原版具体倍率（R5.3 / ADR 0002 / ADR 0004）

#### Scenario: 效果组合消费 R5 真值（R5.3 / R5.4 / R5.6 / S3）

- **WHEN** 在效果组合序列中提交含不同攻击 / 护甲码、空中单位与溅射目标的结算帧，并与另一实例交错逐帧推进
- **THEN** 克制倍率 / 空中 / 溅射按稳定 `EntityId` 序消费、双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`；真值运行时读本机合法导出表、不入库，R5.5 高地加成不静默纳入（R5 / R6 / ADR 0002 / ADR 0004 / §14；验证：R5 消费 CPU 回归 + 反向验证 + `cargo test -p w3-core --test determinism` 全绿）
