## Why

`p20-fnv-melee-rewrite` / `p21-keybt-fnv-normalization` 已把 FNV 单路径可玩对局的装配接缝全部铺好（`create_real_match`、`MeleeDriver::from_real_match`、`AiScript::from_definitions`、`CommandCatalog::from_definitions`、命令卡 / HUD / 键位归一），但**唯一 Melee 可玩入口 `crates/w3-client/examples/melee.rs:91` 仍用 `FixedStepClient::from_match`**，从未消费这些接缝：AI 对手缺位、敌方主城身份未派生、`entity_defs` 与动态实体模型绑定仍缺，`fnv-melee-assembly` / `melee-match` 主 spec 已声明的「真实导出对局可打完一局」契约（含 AI 帧冻结注入 → 摧毁敌方主城 → 胜负结算）在实现上不成立。用户验收线是「能打完一局 1v1 Melee」（采集→建造→训练→战斗→AI 对手→胜负结算，`WC3-MELEE-RULES.md` §0.1 S1 / R11.1 / R12.7），且用户 2026-12-04 拍板「继续朝 1.0 版本迭代开发」时选定「可玩入口闭环接线」。本 change 把已声明契约真正落到可玩入口实现，属 1.0 范围 S1 的联机对战前置能力（本地开发夹具窗口），落在 P7「打完一局」验收线。

## What Changes

- **可玩入口改接 `MeleeDriver::from_real_match`**：`melee.rs` 不再用通用 `FixedStepClient::from_match`，改为 `MeleeDriver::from_real_match(inner, enemy_hall, ai_commands)`，使敌方主城逐帧存活检测 → `Leave` → 既有 `resolve_victory` 胜负结算生效（R11.1 / R11.4 / R12.7）。
- **接 `AiScript::from_definitions` 帧冻结 AI 脚本**：从当前对局 `FrozenDefinitions` 按分类登记 + 稳定序派生 8 类目标（`AiScriptTargets::from_definitions`），产出开局一次性入队、带固定 `ExecuteFrame`/`PlayerId`/`Sequence` 的 `Gather`/`Train`/`Research`/`Cast`/`SetAi{false}`/`Leave` 外部命令脚本（`ADR 0002 §3` / R12.7），目标 `DefId` 全部落在同一 FNV 键集合内。
- **装配层从真实摆放派生 `AiLayout` / `enemy_hall` / `entity_defs`**：按 `UnitPlacement.type_id`（FourCC）/`owner`/`position` 分类 + 提交 `Spawn` 后用 `read_view()` 读回精确 `EntityId` 关联，MUST NOT 硬编码合成开局 ID；`AiLayout` 含 `ai_hall`/`ai_peasants`/`ai_mine`/`local_hall`；`entity_defs`（`EntityId → DefId`）注入 `ClientApp`，供命令卡 / HUD 按分类派生（R10.5 表现层只读、不进权威状态 / 哈希 / 快照）。
- **补动态实体模型绑定**：真实摆放的运行时实体按 `type_id` 关联 `real_map.entity_models` 键，缺键沿用既有 `default` 程序化几何回退（不冒充完成）。
- **CPU 回归证明一局闭环**：零资产合成 fixture（FNV-1a 32 生成定义键 + 真实结构摆放）驱动「开局布置 → 采集 → 建造 / 训练 → AI 对手行动 → 摧毁敌方主城 → 胜负结算」；含双实例逐帧哈希一致、`first_difference() = None`、形态①改坏验红（`CODEBUDDY.md §5`）。
- **零内核改动**：`w3-core` / `w3-app` 注入链路 / `w3-net` / `w3-relay` 零 diff；三版本号 17、golden hash `0xdefcd1bb1abd39b1` 不变；不新增权威状态 / 命令面 / proto tag；导出数据只经运行时本机路径读取、不入库（ADR 0001 / 0002 / 0004）。
- **边界如实登记**：本 change 只做**本地开发夹具窗口**的 AI 接线，MUST NOT 把 `AiScript` 外部命令送进联机 `CommandBatch`、不做「双模式可切换」、不冒充 1.0 联机对战（S1）验收达成；真窗口 / 打完一局人工验收归人工（`WC3-MELEE-RULES.md` §0.3 T5 / R12.7、`ai-player-lockstep` 主 spec）。

## Capabilities

### New Capabilities

- `melee-playable-closure`: 定义 FNV 单路径可玩对局入口的装配闭环契约——可玩窗口 SHALL 接上帧冻结 AI 对手脚本、按真实摆放派生敌方主城与 AI 布局、注入 `entity_defs` / 动态模型绑定，并以 CPU 回归证明一局（采集→建造→训练→战斗→AI→摧毁敌方主城→胜负结算）可打完且确定性一致。

### Modified Capabilities

- `fnv-melee-assembly`: 其「真实导出对局可打完一局」Requirement 已声明契约但实现缺位，本 change 补「可玩入口接线」的 Scenario（AI 布局 / `entity_defs` 由真实摆放派生、入口改接 `MeleeDriver`），不改既有 Requirement 语义。
- `melee-match`: 「FNV 空间装配的一局 Melee 对战可装配并打完」补「唯一可玩入口实际接上 AI 脚本与胜负检测」的 Scenario，不改既有 Requirement 语义。
- `playable-window-entry`: 补「可玩入口经 `MeleeDriver` 装配而非通用 `FixedStepClient`、不改权威状态」的 Scenario，不改既有 Requirement 语义。

## Impact

- 代码：`crates/w3-client/examples/melee.rs`（入口装配）、`crates/w3-client/src/melee/`（新增装配层布局派生模块 + 其 `*_tests.rs` CPU 回归）；`w3-core` / `w3-app` / `w3-content` / `w3-net` / `w3-relay` / `w3-render` 零改动。
- 行为：本地可玩窗口由「能开窗、无 AI 对手」变为「有帧冻结 AI 对手、可推进到摧毁主城结算」；A 组 `playable.rs` 冒烟夹具、`tests/**` 集成夹具保持既有产出不变。
- 确定性 / 状态所有权：AI 命令经既有帧冻结入队（稳定排序键不变）、`w3-core` 零 diff、不新增权威状态 / 命令面 / proto tag；`entity_defs` / 模型绑定为表现层只读派生、不进状态哈希 / 快照 / `first_difference()`（ADR 0002 §5 / R10.5）。
- 资产 / 法律：不读取、不入库任何暴雪资产或 MPQ 派生数据（ADR 0001）；不新增依赖、`Cargo.lock` / `NOTICE.md` 不变；参考项目只读、不复制代码。
- 路线图阶段：P0–P6 归档后的 1.0 收口 change；不改变 1.0 范围 S1–S6、不做 N1–N6；联机侧 AI 注入架构（§0.3 T5 / R12.7 口径差）不在本 change 内裁决。
- 关联 ADR：0001（零资产）、0002（确定性 / 只读表现层 / 命令排序）、0004（冻结输入边界）、0005（lockstep 命令帧，本 change 不触碰）。
