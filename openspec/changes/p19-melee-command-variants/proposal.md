# 三命令变体：巡逻 / 保持位置 / 攻击移动

## Why

`docs/references/WC3-MELEE-RULES.md` R13.2 / R13.6 把 `P` 巡逻、`H` 保持位置、`A` 攻击移动定义为**新增命令变体**（「`w3-core` 现有 `CommandKind` 无对应变体」），并明确标注「MUST 由后续独立 change 承接」（R13.6 范围限定段）、「attack-move 的点地面途中交战语义 `[待核]`，由后续 change 定义其命令表达与可执行验证」（R13.2）、附录「规则 → 实现覆盖对照」R13 行与 §13.7「现状补记」也一致登记为「由后续独立 change 承接」。`crates/w3-client/tests/command_hotkeys.rs` 的 `command_kind_tag` 穷尽匹配守卫与 `stop_attack_are_existing_variants_no_hold_or_attack_move` 守门测试，是刻意留给该 change 解除的编译期标记。

1.0 全量范围 S1 / S3 / S4 的经典操作基线要求这三条命令真实落地；此前它们只以「已知限制 / 后续 change」挂账，键盘 `A` 点地面不生成任何命令、`H` 被误映射为 `Stop`，与规则基线不符。用户 2026-11-29 明确拍板「开启三命令变体正式变更」，把它们从待办转为在飞 change。

本 change 不是「结构接线 + 合成占位」：三条命令都 MUST 产生**真实、可观测、确定性**的结算效果（R13.2 `S` 与 `H` MUST NOT 合并；attack-move 途中遇敌交战；巡逻两点往返），并附 `CODEBUDDY.md §5` 形态①「改坏验红」反向验证。

## What Changes

- **`w3-core::CommandKind` 新增 3 个模拟命令变体**：`HoldPosition { entity }`、`Patrol { entity, x, y, group, append }`、`AttackMove { entity, x, y, group, append }`。与既有 `Move` / `Stop` / `Attack` 同属模拟命令队列，按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序执行（ADR 0002 §3）。
- **内部 `Order` 订单状态机扩展 4 变体（含交战态）**：`HoldPosition`（钉原地、不追击、原地反击射程内敌人）、`AttackMove { x, y, group }`（向目标点行军，途中遇敌自动交战）、`AttackMoveEngaged { x, y, group, target }`（交战态，自带原行军目标与目标，目标消失后恢复行军，避免新增 `UnitState` 权威槽）、`Patrol { x, y, anchor_x, anchor_y, group, leg }`（当前位置与目标点两点往返）。权威运行态 MUST 四处同步进 FNV-1a 状态哈希（`hash_command` / `hash_order`）、快照（`OrderRecord`）、`first_difference()` 与 `restore_snapshot()`（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
- **复用 R1.4 / R13.6 分层可移动性过滤**：金矿 / 树木 / 主城 / 建筑 / 资源点 / 已登记中立建筑 MUST NOT 响应三条新命令、MUST NOT 改变位置；判据沿用 `is_actionable` + `is_movable_entity`（数据驱动 `speed == 0`，非名字 / 段位白名单，R1.2）。
- **W3N1 线格式**：`Command.oneof` 只追加 tag 17 / 18 / 19（跳过 `reserved 11 to 16`，字段编号只追加不复用不改名）、新增 3 个 message；`to_pb_kind` / `from_pb_kind` 双向穷尽映射、canonical 字节一致、unknown field 不回显（ADR 0005 §3）。
- **版本号 11→12 全套**：`SNAPSHOT_VERSION` / `SIM_VERSION`（快照 `OrderRecord` 新增变体）/ `PROTOCOL_VERSION`（proto schema 变更）同步 bump；旧 v11 快照 / 回放 / 包 / relay 明确拒绝、不静默降级；golden hash 按当前实现如实重取；全仓版本号消费者清扫。
- **`w3-client` 经典键位**：`P` 巡逻瞄准、`H` 保持位置、`A` 点地面升级为 attack-move（点敌方单位仍走既有 `Attack`）；`AimState` / `CardCommand` / 命令卡定义表 / `InputState::apply` 输入翻译同步，全部为表现层只读派生、不进权威状态（R13.1 / R13.6 / ADR 0002）。
- **解除守门测试**：`command_kind_tag` 穷尽守卫扩展为 10 变体、`stop_attack_are_existing_variants_no_hold_or_attack_move` 改为三命令正向断言；`unit-orders` 主 spec 中「不出现 attack-move 点地面途中交战语义（后续 change 承接）」的顺延措辞由本 change 承接。
- **规则文档同步**：按 §14 第 5 条更新 R13.2 / R13.6 / R13.7 现状与附录「规则 → 实现覆盖对照」R13 行、§15 变更记录；ADR 0002 / 0005 追加 v12 复核记录；`CODEBUDDY.md` / `openspec/config.yaml` / `CONTRIBUTING.md` 当前版本号 11→12。

## Capabilities

### New Capabilities

（无；三命令归入既有 capability，避免与主 spec 契约分裂。）

### Modified Capabilities

- `unit-orders`: 追加三条模拟命令变体与其订单状态机、确定性哈希 / 快照四处同步、R1.4 过滤、可观测结算语义（R13.2 / R13.6 / R1.4）。
- `command-hotkeys`: 经典 `P` / `H` / `A` 点地面的输入翻译与命令卡映射，键盘路径复用 R1.4 分层过滤（R13.1 / R13.2 / R13.6）。
- `gameplay-command-wire`: `Command.oneof` 追加 tag 17–19、双向穷尽映射、canonical 约束、`PROTOCOL_VERSION` 12 与旧 v11 拒绝（ADR 0005 §3）。

## Impact

- `crates/w3-core/`：`command.rs`（3 变体 + submit 校验）、`snapshot.rs`（`OrderRecord` 4 变体 + 三版本号 bump）、`sim_match.rs`（`Order` 4 变体含交战态、`hash_command` / `hash_order` / `order_record` / `order_from_record`、`apply` 分发、移动积分阶段、到达翻转、`resolve_command_engagements` 自动索敌帧阶段 5a）、`lib.rs`（导出）。
- `crates/w3-net/`：`proto/w3net.proto`（3 tag + 3 message + 修订注释）、`payload.rs`（双向映射 + canonical 回归）、`packet.rs`（`PROTOCOL_VERSION` 12 + 旧 v11 拒绝）。
- `crates/w3-relay/`：`lib.rs` 版本守卫、旧 v11 携带新变体的 Input 包显式 Reject。
- `crates/w3-client/`、`crates/w3-render/`：输入翻译、命令卡、守门测试、全仓版本号消费者清扫（约 47 文件 / 122 处）。
- `crates/w3-core/examples/golden_hash.rs`：按 v12 实现连跑两次如实重取基线（实跑与 v11 同值、如实登记原因、旧记录作历史沿革保留、不冒充免跑）。
- 文档：`WC3-MELEE-RULES.md`、`docs/decisions/0002-determinism.md`、`0005-protobuf-payload.md`、`CODEBUDDY.md`、`openspec/config.yaml`、主 specs（归档 sync 阶段合并）。
- 回放 / 录像：新增命令变体进 `ResyncReplay` 帧批后 MUST 逐帧哈希一致（R12.4）；旧 v11 回放明确拒绝、不提供跨版本迁移。
- 无新增依赖、无资产入库（ADR 0001 / 0004）；AI 玩家 lockstep（`p10-ai-player-lockstep`）既有正向 / 反向回归 MUST 保持全绿。
