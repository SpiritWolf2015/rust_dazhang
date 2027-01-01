# Spec Delta

## ADDED Requirements

### Requirement: 建筑放置命令面与施工进度权威态（ai-build-placement-authority / R4.1 / ADR 0005）

系统 SHALL 为 AI 建造提供带坐标的建筑放置命令面并维护建造占位 / 施工进度权威态；放置命令 MUST 经 `validate_gameplay_command` 同一校验门，按 ADR 0005 以新增 `GameplayBuild` message 与 oneof tag 65 只追加表达，旧版 MUST 以 `VersionMismatch` 显式拒绝、无兼容垫片。新增权威字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、恢复与 `first_difference()`；建筑未完工 MUST NOT 生产单位。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R1.4` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 放置命令与协议联动

- **WHEN** AI 决策器按选址结果发出建筑放置命令并跨版本提交
- **THEN** 坐标 MUST 落在放置判据允许的位置、生产者能力 / 费用 / 人口 MUST 校验；`GameplayBuild` 的 tag 65 与 payload 双向穷尽映射 / `hash_gameplay_command` kind code 43 MUST 一致、既有 tag 4–13 / 33–64 与 `reserved 14 to 32` MUST 全保留且 `GameplayTrain` MUST NOT 扩字段（只追加 tag），旧版本 MUST 以 `VersionMismatch` 显式拒绝（`R12.2` / `R4.1` / ADR 0005 §3）

#### Scenario: 施工进度四处同步与未完工不产兵

- **WHEN** 建筑处于施工中，对局做状态哈希 / 快照往返 / `first_difference()` 诊断并尝试从该建筑训练单位
- **THEN** 占位与施工进度 MUST 同时进哈希 / 快照 / 恢复 / 独立诊断名；未完工 MUST 拒单，施工完成后才允许生产；三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、旧版拒绝

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意把施工进度字段从状态哈希或快照编码中移除，或让旧版 payload 静默接纳 tag 65
- **THEN** 形态①反例元断言 / A-B 对照 MUST 在缺陷态失败、修复态通过，证明四处同步与旧版拒绝不可绕过（`CODEBUDDY.md §5`）
