# melee-playable-closure Specification

## Purpose

定义 FNV 单路径可玩 Melee 对局入口的装配闭环契约：唯一可玩窗口 SHALL 接上帧冻结 AI 对手脚本、按真实摆放派生敌方主城与 AI 布局、注入表现层只读的实体定义关联，并以 CPU 回归证明「采集→建造→训练→战斗→AI 对手→摧毁敌方主城→胜负结算」一局可打完且逐帧哈希一致；守住 ADR 0001 零资产与 ADR 0002 确定性边界。

## Requirements

### Requirement: 可玩入口接上帧冻结 AI 对手与胜负检测

系统 SHALL 让 FNV 单路径可玩对局入口经 AI 驱动装配（而非通用步进客户端）启动：AI 席位由当前对局 `FrozenDefinitions` 派生的帧冻结外部命令脚本驱动，带固定 `ExecuteFrame` / `PlayerId` / `Sequence`；敌方主城 `EntityId` MUST 由装配层按真实摆放派生、MUST NOT 硬编码合成开局 ID；敌方主城被摧毁后 SHALL 经既有 `resolve_victory` 产生唯一胜负结果（R11.1 / R11.4 / R12.7 / ADR 0002 §3 §4）。

#### Scenario: FNV 入口由 AI 驱动装配并产生胜负（R11.1 / R12.7 / ADR 0002）

- **WHEN** 以本机导出地图与 SLK 表装配一局 FNV 对局、经可玩入口接上帧冻结 AI 脚本并推进整数逻辑帧至敌方主城被摧毁
- **THEN** AI 命令目标 `DefId` 全部落在当前对局 `FrozenDefinitions` 键集合内；AI 席位按整数帧周期产生采集 / 训练 / 研发 / 施法行为；`resolve_victory` 产生唯一胜者与结算帧、`victory.resolved == true`、只结算一次且按稳定顺序；双实例逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（R12.4 / ADR 0002）

#### Scenario: 入口未接 AI 脚本时闭环不成立（形态①反向验证，CODEBUDDY.md §5）

- **WHEN** 构造缺陷态把可玩入口回退为通用步进客户端、不提交 AI 外部命令脚本，经同一装配与推进路径注入同一判据
- **THEN** 判据「AI 席位有帧冻结命令且敌方主城被摧毁后产生唯一胜负」在缺陷态必失败、正式装配态必通过；元断言证明缺陷态确无 AI 命令 / 无胜负结算、判据非恒真

#### Scenario: 内核零改动与确定性契约（ADR 0002 / R10.5 / R12.4）

- **WHEN** 可玩入口装配并推进闭环
- **THEN** `w3-core` / `w3-app` 注入链路 / `w3-net` / `w3-relay` 零 diff；三版本号 24 与 golden hash `0x04767bcef9797bc6` 不变；不新增权威状态 / 命令面 / proto tag，无新字段需进状态哈希 / 快照 / `first_difference()`；命令排序键不变（R12.4 / ADR 0005）

### Requirement: AI 布局与实体定义关联由真实摆放派生

系统 SHALL 在装配层按已解析地图的单位摆放（`type_id` FourCC 分类 + `owner` 席位 + 冻结坐标）派生 `AiLayout`（AI 主城 / AI 农民 / AI 金矿 / 本地主城）与敌方主城 `EntityId`，并在提交出生命令后用只读实体视图读回精确 `EntityId`（按 `.value()` 投影为 `u64`）建立 `u64 → DefId` 关联（与既有 `ClientApp::with_entity_defs` 的 `BTreeMap<u64, DefId>` 签名一致）；缺必需摆放（无 AI 主城 / 无 AI 农民 / 无金矿）MUST 显式报错、MUST NOT 静默回退合成默认（R1.4 / R10.5 / R12.7 / ADR 0001 / 0004）。

#### Scenario: 按 FourCC 与 owner 派生布局且 EntityId 精确（R1.4 / R10.5）

- **WHEN** 一局真实地图摆放含金矿 / 双方主城 / 双方农民，装配层派生 `AiLayout` 与 `entity_defs`
- **THEN** 派生结果只按 `UnitPlacement.type_id` / `owner` / 冻结坐标与提交后 `read_view()` 的 `EntityView.id` / `owner` / `x` / `y` 关联，不硬编码 12 个合成开局 ID；`entity_defs` 注入表现层供命令卡 / HUD 按分类派生、MUST NOT 进权威状态 / 哈希 / 快照；金矿 / 主城等建筑 MUST NOT 出现在 `Move` 命令选中结果（R1.4）

#### Scenario: 缺必需摆放显式失败（ADR 0004 / 显式失败不静默降级）

- **WHEN** 装配层对缺少 AI 主城或 AI 农民或金矿的地图摆放派生 `AiLayout`
- **THEN** 返回明确错误、不产生半初始化对局；元断言证明「完整摆放派生成功」的正式态通过，判据非恒真

#### Scenario: 反向验证·硬编码合成段 ID 被拒绝（CODEBUDDY.md §5 形态①）

- **WHEN** 构造缺陷态把敌方主城 / AI 农民改用合成整数段常量 ID，经同一生产装配路径注入同一判据
- **THEN** 判据「布局实体是对局真实摆放读回的 `EntityId`」在缺陷态必失败、正式态必通过；元断言证明缺陷态 ID 不在对局实体集合内、判据非恒真

### Requirement: 一局闭环 CPU 回归与真窗口人工边界

系统 SHALL 提供零资产、CI 可复现的 CPU 回归，证明 FNV 单路径可玩入口能推进「开局布置 → 采集 → 建造 / 训练 → AI 对手行动 → 摧毁敌方主城 → 胜负结算」闭环且确定性一致；导出数据只经运行时本机路径读取、MUST NOT 入库；真窗口人工观察与「打完一局 1v1 Melee」人工验收 MUST NOT 由 CPU 回归或离屏截图冒充（R1.4 / R11.1 / R12.4 / ADR 0001 / 0002）。M7 收口 SHALL 把本条的真窗口人工边界并入统一「真窗口 8.x 待人工」清单，由人工逐项给结论；完整一局 1v1 Melee 的人工验收结论 MUST NOT 由本条 CPU 回归或本地开发夹具窗口闭环顶替，未标通过一律如实登记（S1 / S2 / R12.4 / §14 第 5 条 / 里程碑 `:57,:71-73`）。

#### Scenario: 零资产 fixture 推进一局闭环（R11.1 / R12.4）

- **WHEN** 以合成 fixture（FNV-1a 32 生成定义键 + 真实结构摆放，不读本机资产）装配可玩入口并推进整数逻辑帧
- **THEN** 闭环各阶段经既有命令面产生权威状态变化、双实例逐帧哈希一致、`first_difference()` 为 `None`；胜负结算唯一；`w3-core` determinism 35 passed 与 golden hash `0x04767bcef9797bc6` 不变（ADR 0002 §8）

#### Scenario: 人工验收边界如实标注（WC3-MELEE-RULES.md §14 第 5 条）

- **WHEN** CPU 回归与全量门禁全绿
- **THEN** 真窗口按 B/T / 完整 HUD / 动态模型呈现 / 「打完一局 1v1 Melee」的人工观察仍登记「未执行 / 待人工、不标通过」；不把「CPU 回归全绿」写成「真窗口验收通过」；不把本地开发夹具窗口闭环冒充 1.0 联机对战（S1）验收达成

#### Scenario: M7 完整一局人工验收归统一清单（S1 / S2 / R12.4 / §14 第 5 条）

- **WHEN** 收尾核对 `decision-memo.md` 人工清单与 `WC3-MELEE-RULES.md` §15 变更记录 / 附录覆盖对照 R12（`:412`）行末列
- **THEN** 「打完一局 1v1 Melee」与同机双窗 / 真人对 AI / 跨机 LAN / 像素视觉对齐 / 双平台 golden hash 比对 / CI 双平台并列为七类人工逐项给结论项，未标通过的一律如实登记「未执行 / 待人工 / 待 VM」、不以 CPU 回归或离屏截图代签，人工结论由人拍板后才升级；C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7）不静默纳入（R12.5 已于 2026-11-30 拍板纳入 1.0、不在 C 类清单内，见 `WC3-MELEE-RULES.md:390,472`）、N1 / N3 / N4 不静默放开（S1 / S2 / R12.4 / §14 第 2 条 / §14 第 5 条 / `CODEBUDDY.md §10`）
