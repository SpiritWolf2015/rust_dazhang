# Spec Delta

## ADDED Requirements

### Requirement: 累积有序采集切片与维修优先调度（ai-worker-assignment / R1.5 / R3.3）

系统 SHALL 以累积有序的金 / 木采集切片与维修 crew 优先占名额调度工人；切片 MUST 按调用顺序累积、维修占用名额 MUST 在切片填充前结算，工人选择 MUST 按稳定 `PlayerId` / `EntityId` 序、MUST NOT 用 `producers.first()` 一类形状表选人。新增工人调度结果如进入权威态 MUST 四处同步，数值 `[待核]` 按 ADR 0004 运行时注入；金矿 / 树木 MUST NOT 响应 `Move`（`R1.4`）。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R1.5` / `R3.3` / `R3.2` / `R1.4` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 切片累积与维修优先

- **WHEN** 同一冻结开局下推进到采集 / 维修 pass 并同时存在受损建筑
- **THEN** 维修 crew MUST 先占名额、金 / 木切片 MUST 按序累积且工人分配在两个同源实例逐帧一致（`R1.5` / `R3.3` / ADR 0002）

#### Scenario: 稳定调度与不可移动实体

- **WHEN** 追加新工人或调整切片，并对含建筑 / 资源点的选中集合下达移动指令
- **THEN** 分配 MUST 按稳定 `EntityId` 序、不因字典哈希序漂移；只为可移动单位生成 `Move`（`R1.4`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `producers.first()` 形状表选人或被打乱的切片顺序重新接回调度
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明累积有序切片与稳定序不可被形状表替代（`CODEBUDDY.md §5`）
