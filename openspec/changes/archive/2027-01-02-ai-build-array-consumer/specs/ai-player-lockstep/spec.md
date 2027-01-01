# Spec Delta

## ADDED Requirements

### Requirement: 四族有序建造表消费与运行预算决策（ai-build-array-consumer / R12.7 / R4.1）

系统 SHALL 在 `run_decision_pass` 回落中以四族有序建造表、`census` 与运行预算循环替换 `select_def` 形状表分派；首个买不起的行 MUST halt 该 pass、不得越过它消费后续行，`setProduce` MUST 按训练 / 升级 / 放置 / 扩张四分派且每条内部命令经 `validate_gameplay_command` 同一校验门。决策 MUST 按整数帧周期与稳定 `PlayerId` / `EntityId` 序、MUST NOT 新增随机流或第二决策源，数值 `[待核]` 由 ADR 0004 运行时注入。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R3.2` / `R3.3` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 建造表按序与预算消费

- **WHEN** 两个同源对局以同一冻结定义与开局批推进到建造 pass
- **THEN** MUST 按四族建造行顺序消费、运行预算与首个买不起行 halt 一致，逐帧哈希相等、`census` 按单位类型重建、`setProduce` 四分派落点一致（R12.7 / R4.1 / ADR 0002）

#### Scenario: JASS 注入时仍优先脚本决策

- **WHEN** 冻结定义注入 JASS 脚本并同时存在真实建造表回落
- **THEN** `run_ai_decision_chain` MUST 先走 `run_jass_ai`、不双跑 `run_decision_pass`；决策 MUST NOT 进联机 `CommandBatch` / 回放字节（§0.3 T5 / `R12.2`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `select_def` 按 rank 取模的形状表分派或浮点秒周期重新接回决策器
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实建造表消费不可被形状表 / 浮点周期替代（`CODEBUDDY.md §5`）
