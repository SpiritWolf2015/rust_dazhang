# Spec Delta

## ADDED Requirements

### Requirement: 定义层真值接线与冻结校验（ai-truth-definitions / R4.1 / ADR 0004）

系统 SHALL 把 `w3-content` 已有的 `build_time` / `gold_cost` / `lumber_cost` / `food_used` / `food_made` 与 `gold_cost_base` 导出列经 `w3-app::inject` 冻结进 `FrozenDefinitions`，供 `run_ai` 决策读取；造价 / 食物 / 生产表 / 祭坛 / 主基地 / tier 需求与升级前置 MUST 由本机合法导出表运行时注入、不得冻结成编译期常量或入库。缺表时 MUST 显式降级且既有合成夹具行为逐字节不变。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 真值注入后各端定义同源

- **WHEN** 以同一本机合法导出表构造两次冻结定义并分别驱动 `run_ai` 决策
- **THEN** `defs_hash` / `content_hash` MUST 相等且进快照头部，`UnitDef` 造价 / 食物 / 生产表、`CoreUpgradeDef` 造价前置与 `tier_requirements` MUST 与导出列逐项一致（`R4.1` / `R3.2` / ADR 0004）

#### Scenario: 缺源与资产边界

- **WHEN** 导出表缺列或无真值列，或尝试把导出 JSON / 资产写入仓库
- **THEN** MUST 显式降级且既有中性夹具逐字节不变，不得伪造数值；资产扫描 MUST 拒绝任何 MPQ 派生 JSON / PNG / 音效入库（`WC3-MELEE-RULES.md:380` / ADR 0001）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 把 `gold_cost` 注入从 builder 链刻意移除或改坏 `compute_defs_hash` 的真值编码段
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真值冻结进入定义哈希且未被形状表 / 合成常量替代（`CODEBUDDY.md §5` 反向验证）
