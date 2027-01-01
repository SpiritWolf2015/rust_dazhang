# Spec Delta

## ADDED Requirements

### Requirement: 英雄祭坛与兵营训练链（ai-hero-and-training / R4.2 / R6.3）

系统 SHALL 让 AI 在祭坛 / 兵营完工后按定义层真值出英雄、学习技能点、训练步兵与远程兵并在英雄阵亡后于祭坛复活；`Train` MUST 校验费用 / 人口 / 生产者能力 / tier 前置，建筑未完工 MUST 拒单，训练目标 `DefId` MUST 落在 `FrozenDefinitions` 的 FNV 键集合内。复活参数与造价 `[待核]` 按 ADR 0004 运行时注入，不得用形状表或合成常量替代。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 完工后出英雄与步兵

- **WHEN** 祭坛 / 兵营施工完成且经济与人口满足定义层前置
- **THEN** MUST 经 `enqueue_production` → `production` 队列 → `complete_production` 生成对应真实 `DefId` 实体，费用 / 食物 / 人口按运行时真值结算，技能点按稳定序学习（`R4.1` / `R4.2` / `R3.2`）

#### Scenario: 英雄阵亡与复活

- **WHEN** 英雄阵亡且祭坛可用、复活资源满足运行时真值
- **THEN** MUST 走 `ReviveHero` 既有接缝且费用 / 时间按 ADR 0004 真值结算，英雄阵亡不直接判负（`R6.3`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 让未完工建筑接受 `Train`，或把 `Train` 目标换成 `select_def` 合成 / 随机 `DefId`
- **THEN** 形态①反例元断言 MUST 在缺陷态失败、修复态通过，证明真实训练链与前置校验不可绕过（`CODEBUDDY.md §5`）
