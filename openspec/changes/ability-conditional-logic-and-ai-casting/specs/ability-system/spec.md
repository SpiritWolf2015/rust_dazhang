# Spec Delta

## ADDED Requirements

### Requirement: 逐 code 条件逻辑与 `useSpecific` 字段语义

系统 SHALL 把 `Units/AbilityMetaData.slk` 的 `useSpecific` / `notSpecific` / `field` / `data` / `displayName` 字段语义接到定义层内容身份校验，并据此按稳定 code 规则消费逐等级真值，产生半额 / 极性反转 / 多波 / 弹射衰减四类条件效果；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。全部数值 MUST 运行时读玩家本机合法导出表、不冻结进编译期默认常量（ADR 0004），条件结算 MUST 为 30 Hz 整数帧下的 `SimFixed` Q47.16 整数运算、不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

#### Scenario: `useSpecific` 归属判定与数据槽位派生

- **WHEN** 内容层解析 `Units/AbilityMetaData.yaml` 的元数据行，按 `useSpecific` 逗号表（小写、滤空与 `_`）与 `notSpecific` 判定一个四字符字段 ID 是否属于某 base code / alias，并按 `field` 与 `data`（1–9）路由到 `DataA..I` 槽位
- **THEN** `useSpecific` 非空且不含目标技能时该字段不归属、`notSpecific` 命中时不归属、两列皆空时适用全部技能；派生的 `(语义码, 槽位) → displayName` FNV 标签按稳定键序注入 `FrozenDefinitions` 且仅在非空时追加进 `compute_defs_hash()`；缺表 / 解析失败显式上报、合成夹具与既有 `defs_hash` 逐字节不变（ADR 0001 路径 A / ADR 0004，验证见 `tasks.md` 1.1 / 2.1）

#### Scenario: 半额与极性反转按目标分类结算（R6 / R7.6）

- **WHEN** 极性类技能对目标施放，目标侧由既有权威单位的 `owner` 与定义层 `FactionUnitRole.is_undead`（`UnitBalance.type` 分类词派生）得出友方 / 敌对 / 亡灵三态
- **THEN** 友方非亡灵（或反向技能的友方亡灵）得到全额 `Heal`、敌方亡灵（或反向技能的敌方非亡灵）得到 `amount / 2` 的 `Damage`、其余组合不产生该效果；`amount` 取已学等级 `DataA`；半额用整数除法向零截断，退化态（缺极性判定 / 缺亡灵分类 / 缺 MetaData 槽位）回落既有语义效果链、不静默造伤（验证见 `tasks.md` 2.2 / 3.1）

#### Scenario: 多波与弹射衰减按等级真值产出（R6 / R7.6）

- **WHEN** 波次类技能读 `DataA` 波数、`Cast` 波间隔帧与 `DataB` 每波伤害；弹射类技能读 `DataB` 目标数与 `DataC` 衰减（Q47.16 raw）
- **THEN** 效果链按稳定顺序追加逐波 / 逐跳的 `EffectDef`，弹射第 `i` 跳金额为 `base * (1 - decay)^i`（`SimFixed` 定点乘幂、整数截断），MUST NOT 用 `Math.pow` 或浮点；波数 / 跳数按既有代码规模与确定性预算钳位；缺 MetaData 槽位声明时规则不激活、既有字节链逐字节不变（ADR 0002，验证见 `tasks.md` 2.3 / 3.1）

#### Scenario: 确定性契约与不冒充人工验收

- **WHEN** 以同源冻结定义与命令帧流构造两台对局推进含条件效果的施法帧，并核对三版本号 / golden hash / 真窗口清单
- **THEN** 零新增权威运行态字段、不改状态哈希参与字段集合 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复、三版本号仍 24，golden hash 按新实现复核；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（ADR 0002）；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过，CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」（附录三态判定 / §14 第 5 条）
