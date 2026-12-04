# Spec Delta

## ADDED Requirements

### Requirement: FNV 空间装配下 AI 外部命令源确定性且目标落在对局定义空间

本地开发夹具 `AiScript` / `MeleeDriver` 在 FNV 空间装配的对局中 SHALL 继续以「开局一次性入队、带固定 `ExecuteFrame` / `PlayerId` / `Sequence`」的方式产出确定性外部命令；训练 / 施法 / 研发目标 `DefId` MUST 落在当前对局 `FrozenDefinitions` 的 FNV 键集合内，MUST NOT 使用 `melee::defs::*` 合成整数段常量、`decision-memo.md` C11 的 B 组该类常量 MUST 清零（A 组白名单见 `design.md` D2 / `decision-memo.md` C11）。AI 席位与真人席位对称、AI 命令 MUST NOT 覆盖仍有效的玩家命令、完整重放 MUST NOT 双重注入内部 AI 命令（`WC3-MELEE-RULES.md` R12.7 / R12.2 / R12.4 / R11.4、ADR 0002 §3 §4 / ADR 0005）。

#### Scenario: FNV 对局 AI 命令逐帧确定性

- **WHEN** 用相同种子与同一份导出表装配两台 FNV 空间对局并推进若干逻辑帧
- **THEN** 两台逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`；AI 命令目标全部命中当前对局定义，未命中者显式拒绝入队而非静默丢弃（R12.4 / R12.7 / ADR 0002 §6）

#### Scenario: 敌方主城摧毁后胜负结算

- **WHEN** FNV 空间对局中敌方主城消失
- **THEN** `MeleeDriver` 按当前冻结帧号提交既有 `Leave`、由既有 `resolve_victory` 产生唯一胜负结果，逐帧检测 MUST NOT 因刷新率 / 卡顿粒度不同而改变提交帧（R11.1 / R12.4 / `ai-player-lockstep` 既有 Requirement）

#### Scenario: 反向验证

- **WHEN** 把 AI 脚本目标改回合成整数段 `DefId`、或让命令提交时机依赖墙钟粒度（缺陷态）
- **THEN** 「目标命中对局定义」与「双实例哈希一致」的反例断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R12.4）
