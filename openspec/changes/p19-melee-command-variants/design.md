# Design — 三命令变体：巡逻 / 保持位置 / 攻击移动

## Context

`w3-core` 的模拟命令只有 `CommandKind`（7 变体：`Noop` / `Spawn` / `Move` / `Stop` / `Attack` / `SetObstacle` / `RemoveObstacle`，走 `CommandQueue::freeze_frame` 按稳定四元组排序、`RtsMatch::apply` 分发）与 `GameplayCommandKind`（42 变体，走独立玩法命令队列、`apply_gameplay` 分发）两层。单位订单状态机是 `sim_match.rs::Order`（私有，4 变体 `Idle` / `Stop` / `Move` / `Attack`），经 `hash_order` → `hash_unit` 进 FNV-1a 状态哈希，经 `order_record` / `order_from_record` ↔ `snapshot.rs::OrderRecord` 进快照，`first_difference()` 以 `units` 整块比较覆盖。

R13.6:316 明确把 `P` / `H` / `A` 攻击移动定性为「`w3-core` 现有 `CommandKind` 无对应变体」的新增命令变体，且要求「新增权威状态 / 命令面 MUST 同步状态哈希、快照与 `first_difference()`、跑 `determinism`」；`command_hotkeys.rs:179` 的 `command_kind_tag` 穷尽守卫就是为「`CommandKind` 新增 Patrol / Hold / AttackMove 变体」准备的编译期标记。主 `unit-orders/spec.md` 的「键盘 A」Scenario、`command-hotkeys` 主 spec、`WC3-MELEE-RULES.md` §13.7 现状补记均把这三命令登记为「后续独立 change 承接」。

约束：ADR 0002（Q47.16 整数数学、30 Hz 整数帧、稳定 EntityId 顺序、FNV-1a 显式小端、命令四元组排序、快照四处同步、`SimVersionMismatch` 拒绝）、ADR 0005（proto 字段只追加 / 不复用 / 不改名、`reserved` 保留、canonical、版本解码前拒绝）、ADR 0001 / 0004（零资产、`[待核]` 数值不冻结进权威定义）、R1.4 / R13.6（分层可移动性过滤、非白名单）。三版本号提案时 11、本 change 全套 bump 到 12；golden hash 提案时 `0x93ee017f91eea9e9`（v11 实现），按 v12 实跑重取后同值（原因见 `golden_hash.rs` 沿革记录）。

## Goals / Non-Goals

**Goals:**
- 三命令作为 `CommandKind` 变体真实落地：真实订单状态机、真实结算效果（保持位置钉原地 / 攻击移动遇敌交战并恢复行军 / 巡逻两点往返）、真实哈希 + 快照四处同步。
- 键盘 `P` / `H` / `A` 点地面接入经典入口，复用 R1.4 过滤，表现层只读派生。
- W3N1 线格式只追加、canonical 不破、旧 v11 明确拒绝；三版本号 11→12 全套、golden hash 如实重取。
- 正向 CPU 回归 + `CODEBUDDY.md §5` 形态①「改坏验红」反向验证；`determinism` 全绿。

**Non-Goals:**
- 不实现 grid 布局 / `CustomKeys.txt` / 界面键（R13.1 / R13.5 仍 `[待核 / 待拍板]`）。
- 不引入 JASS VM / 自定义地图 / 战役（ADR 0003 N1–N6）。
- 不冻结任何原版索敌半径 / 警戒范围 / 巡逻速度等真值（编译期合成原创整数 `[待核]`，ADR 0001 / 0004）。
- 不做跨版本快照迁移 / 兼容降级（旧 v11 明确拒绝，ADR 0002 §7）。
- 不改 `GameplayCommandKind` / `GameplayCommand.oneof`（三命令属模拟命令层，不复用玩法命令面）。
- 不触碰 AI 玩家 lockstep（`p10-ai-player-lockstep`）既有行为，只保持其回归全绿。

## Decisions

### D1 三命令归入 `CommandKind` 而非 `GameplayCommandKind`（ADR 0002 §3 / R13.6）

**决策**：新增 `HoldPosition` / `Patrol` / `AttackMove` 到 `CommandKind`，与 `Move` / `Stop` / `Attack` 共用 `CommandQueue`、`freeze_frame` 四元组排序、`RtsMatch::apply` 分发与 `is_actionable` / `is_movable_entity` 校验。

**理由**：R13.6:316 明确点名「`CommandKind` 无对应变体」；三条命令是单位移动 / 订单语义，与既有 `Move` / `Attack` 同层，进同一帧命令流才能保证 lockstep 排序与回放一致（R12.2 / R12.4）。`GameplayCommandKind` 是经济 / 施法 / 道具等玩法面，语义与队列都不同。

**备选**：① 复用 `GameplayCommandKind` 新增 3 变体（tag 65–67）—— 否，语义错层、玩法命令队列与移动积分耦合会破坏既有 `apply_gameplay` 的单一职责，且规则文档点名 `CommandKind`；② 复用 `Move { append }` 参数编码三语义 —— 否，`S` / `H` MUST NOT 合并（R13.2:280），且参数重载会让线格式语义歧义、违反 ADR 0005「不改名 / 不改语义」；③ 只加表现层键位不落内核 —— 否，用户明确否决「结构接线 / 合成占位」，三命令 MUST 有真实结算。

**确定性影响**：命令进入 `hash_command`（pending_commands 快照）与 `freeze_frame` 排序，新增显式小端分支、编码顺序固定；不引入浮点 / 墙钟 / HashMap 迭代顺序（ADR 0002 §1-4 / §6）。

### D2 内部 `Order` 扩展 4 变体（含交战态）并四处同步（ADR 0002 §6-8 / `CODEBUDDY.md §5`）

**决策**：`Order` 新增 `HoldPosition`、`AttackMove { x, y, group }`、`AttackMoveEngaged { x, y, group, target }`、`Patrol { x, y, anchor_x, anchor_y, group, leg }` 4 变体；`OrderRecord` 同构新增 4 变体；`hash_order` / `order_record` / `order_from_record` / `hash_command` 全部追加显式小端分支，以稳定 tag（既有 0–3 / 0–6 一字不动、新分支只追加 4–7 / 7–9）区分变体，不引入 `Option` 存在标记。`SNAPSHOT_VERSION` / `SIM_VERSION` 11→12。

**理由**：订单是权威运行态，新增变体 MUST 同步进 FNV-1a 状态哈希、快照、`first_difference()`（`units` 整块比较已覆盖）、`restore_snapshot()`（ADR 0002 §6-8）。`AttackMoveEngaged` 把原行军目标与交战目标一并编码进订单本身，遇敌交战后恢复行军无需新增 `UnitState` 字段，避免第五处同步；`leg` / `anchor` 是巡逻往返必需的最小权威状态（不能用表现层状态或墙钟替代）。

**备选**：① 把三语义压进 `Order::Move` 加一个 `mode` 字段 —— 否，改变既有 `Move` 编码会破坏 golden hash 基线兼容性且 `OrderRecord` 仍要扩展；② 用 `WorldGameplayState` 顶层容器另存 —— 否，订单与 `UnitState` 生命周期强绑定，拆到顶层会引入双写不一致；③ 新增 `UnitState.resume: Option<Order>` 权威槽存恢复目标 —— 否，会新增权威字段造成哈希 / 快照 / 差异 / 恢复之外的第五处同步，编进订单本身即可；④ 不 bump 快照版本 —— 否，`OrderRecord` 枚举形状变化 MUST 由 `SNAPSHOT_VERSION` 守卫（ADR 0002 §7，历次 p13 / p18 体例）。

**确定性影响**：`hash_order` 每变体以稳定 tag 开头、字段按固定顺序 `write_i64` / `write_u32` / `write_u8`；巡逻 `leg` 翻转只在 `finish_order` 的到达事件处按稳定 `EntityId` 顺序发生，无随机源；golden hash 按 v12 如实重取（实跑与 v11 同值，原因见 `golden_hash.rs` 沿革记录）、不声称免跑。

### D3 三命令结算语义落在既有帧阶段，新增一个确定性索敌帧阶段（R13.2 / ADR 0002 §2-3）

**决策**：
- `HoldPosition` → `stop_unit` 同构清路径但置 `Order::HoldPosition`（不置 `Order::Stop`），不参与 `advance_motions` 阶段 B 的移动积分；自动索敌阶段对射程内敌方单位汇入本帧 `attacks`（复用 `resolve_attacks`），位置不变。
- `AttackMove` → `assign_order` 设 `Order::AttackMove { x, y, group }` 并寻路；新增帧阶段 `resolve_command_engagements` 在 `advance_motions` 之后、`resolve_attacks` 之前（`step()` 阶段 5a），按稳定 `EntityId` 顺序遍历 `Order::AttackMove` / `Order::AttackMoveEngaged` / `Order::Patrol` / `Order::HoldPosition` 单位、用编译期合成原创整数警戒半径 `[待核]` 找最近敌方存活单位（纯 `i128` 平方距离、无 `f64`）；命中则转入 `Order::AttackMoveEngaged { x, y, group, target }`（自带原行军目标，不新增 `UnitState.resume` 槽）、清路径停下交战；目标不再存活时在同一索敌帧阶段转回 `Order::AttackMove { x, y, group }` 并 `assign_order` 重新寻路。
- `Patrol` → `Order::Patrol` 带 `anchor`（下达时当前位置）与 `leg`（当前目标端）；`finish_order` 到达时若订单为 `Patrol` 则翻转 `leg`、重设 `goal` / 路径到另一端、MUST NOT 置 `Idle`；同帧仍发一次性 `Arrived` 事件；往返途中对警戒范围内敌人汇入本帧 `attacks`，订单保持不变。

**理由**：复用既有 `assign_order` / `finish_order` / `resolve_attacks` / `run_ai` 框架（与野怪 leash AI 同构，D3 先例），最小化新帧阶段；`run_ai` 只作用于 `Order::Idle`，天然不会覆盖三新订单，保持位置「不追击」语义自然成立。索敌阶段是 `step()` 的固定帧阶段、稳定顺序、零墙钟 / 零浮点，符合 ADR 0002 §2-3。订单切换是权威状态变更，经 `hash_order` 进哈希、`order_record` 进快照，MUST NOT 由表现层反写。

**备选**：① 把索敌塞进 `run_ai` —— 否，`run_ai` 是「空闲单位采集」且受 `SetAi` 开关控制，玩家命令 MUST 独立于 AI 开关；② 用表现层索敌反写 —— 否，违反唯一状态所有者（ADR 0002）；③ 用 `UnitState.resume` 槽或顶层 `WorldGameplayState` 另存恢复目标 —— 否，新增独立权威字段会造成第五处同步 / 双写不一致，编进 `Order::AttackMoveEngaged` 即可。

**确定性影响**：新增帧阶段序号固定（5a），索敌按 `BTreeMap` 稳定键序遍历、命中判据纯整数、交战态转回行军在同一索敌帧阶段完成；`[待核]` 半径是编译期常量、不进 `defs_hash` / `content_hash`，不冒充原版。

### D4 proto 只在 `Command.oneof` 追加 tag 17–19，`PROTOCOL_VERSION` 11→12（ADR 0005 §3）

**决策**：`Command.oneof` 现有 tag 4–10 + `reserved 11 to 16`；新增变体 MUST 跳过 `reserved` 段用 17 / 18 / 19（字段编号只追加、不复用、不改名），新增 3 个 message 字段只追加 + 尾部 `reserved`。`to_pb_kind` / `from_pb_kind` 双向穷尽映射扩展；`PROTOCOL_VERSION` 11→12；`Packet::decode` / relay 在解码 payload 之前拒绝 v11。`GameplayCommand.oneof` 一字不动、tag 65 仍未使用。

**理由**：`Command` 的 `reserved 11 to 16` 是显式保留段，复用会破坏 canonical 与旧版本语义；跳过保留段只追加是 ADR 0005 §3 与 P9 / P11 / P18 历次体例。schema 变更 MUST 同步 bump 版本号并在解码前拒绝（ADR 0005 §3）。

**备选**：① 复用 tag 11–13 —— 否，违反 `reserved`；② 把三命令塞进 `GameplayCommand.oneof`（tag 65–67）—— 否，与 D1 冲突；③ 只 bump `PROTOCOL_VERSION`、保留旧 v11 兼容解码 —— 否，静默降级会让新命令字段被当 unknown field 丢弃后进入权威命令流，造成 desync。

**确定性影响**：canonical 字段按编号升序、默认值省略、int64 负数补码 varint；新增变体编码顺序固定、unknown field 不回显；版本拒绝发生在 payload 解码之前，权威状态零变化。

### D5 `w3-client` 输入翻译：解除穷尽守卫、A 点地面升级为 attack-move（R13.1 / R13.2 / R13.6）

**决策**：`AimState` 增 `Patrol`；`CardCommand` 增 `PatrolAim` / `HoldPosition`；`AttackAim` 的定点改为：`AimState::Attack` 点敌方单位 → 既有 `Attack`，点地面 → `AttackMove`；`H` → `HoldPosition`；命令卡定义表新增 3 格（4×3 内），键位字母为合成原创编译期定义表 `[待核]`。`command_kind_tag` 穷尽守卫扩展为 10 变体；`stop_attack_are_existing_variants_no_hold_or_attack_move` 改为三命令正向断言。全部走 `InputState::apply` 唯一命令生成处 + `effective_movability` 分层过滤（R1.4 / R13.6）。

**理由**：`AimState` / 命令卡 / 键位是表现层只读派生（R13.6:317 / ADR 0002 §5）；旧「`A` 点地面不生成任何命令」断言是 R13.2:279 `[待核]` 顺延期的守门，本 change 承接后 MUST 改写而非保留。

**备选**：① 保留 `A` 点地面空命令、另设 `A`+修饰键做 attack-move —— 否，经典基线就是 `A` 点地面（R13.2:271）；② 新键位直接硬编码在 `app.rs` —— 否，违反命令卡定义层数据驱动（R1.2 / R13.1）；③ 守卫直接删掉 —— 否，穷尽守卫有价值，应扩展为 10 变体继续防漏映射。

**确定性影响**：表现层零权威状态；输入翻译纯只读派生、产出的命令仍按四元组排序进权威队列；`crates/w3-core/` 的哈希变化只来自 D2 / D3 / D4，按 v12 golden hash 重取。

### D6 版本号 / golden hash / 反向验证（ADR 0002 §6-7 / `CODEBUDDY.md §5`）

**决策**：三版本号 11→12 全套；`golden_hash.rs` 按 v12 实现连跑两次实跑重取 `final_hash` 与整份文本 sha256（实跑与 v11 同值、如实登记原因、旧记录作历史沿革保留而非标失效）、不声称免跑、不声称双平台比对已完成；新增正向 CPU 回归（三命令结算 / 四处同步 / canonical / 回放 / 旧 v11 拒绝）+ 形态①反向验证（`hash_order` 漏编 / `order_record` 漏写 / `restore_snapshot` 漏恢复 / 不可移动实体误生成 / 旧 v11 未拒绝 各构造退化态并加元断言防退化）。

**理由**：`CODEBUDDY.md §5` 硬性要求涉及 `w3-core` 权威状态 / 哈希 / 快照 / 命令排序的回归 MUST 证明缺陷态会失败；历次 p13 / p18 体例一致。

**备选**：只跑全绿 —— 否，不构成验证（`CODEBUDDY.md §5`）；A-B 对照改坏生产代码 —— 允许但本 change 优先用「测试内构造反例 + 元断言」形态①，避免污染生产代码。

**确定性影响**：元断言在正确态为真、退化态为假，证明接线有判别力；golden hash 只作人工比对留档、不作自动断言。

## 参考项目对照

按 `docs/references/UPSTREAM.md` 矩阵，本 change 命中 T1（确定性内核 / 命令排序）、T3（移动寻路 / 订单状态机）、T5（网络传输 / 线格式）。只读语义对照、零代码复制（ADR 0001）：

| 参考项目 | 路径 / 锚 | 借鉴 | 明确不借鉴 | 许可证理由 |
|---|---|---|---|---|
| `WarsmashModEngine` | `core/.../behaviors/CBehaviorAttackMove.java`、`CBehaviorPatrol.java`（WC3 模拟器） | 只借「attack-move / patrol 是独立 behavior/订单、遇敌交战、两点往返」的**语义分层**；文档已登记 `CBehaviorAttackMove.java:37,41` 硬编码 `distance <= 16f` 带 `TODO`、明确不得借鉴 | 不复制 Java 代码、不引入 `distance <= 16f` 等原版常量 / 浮点数 / 行为实现；索敌半径用本项目编译期合成原创整数 `[待核]` | AGPLv3，仅 JASS / 玩法 / 格式语义参考；与 GPLv3 组合有条件，未经 ADR 0001 复核不引入代码 |
| `ConcordRTS` | 通用 RTS 引擎架构 / 确定性内核与表现层分离（矩阵 T7） | 只借「命令是冻结输入、订单状态机与表现层分离」的架构原则 | RA2/YR 专属格式 / 规则 / 数值 / 玩法 MUST NOT 作 WC3 事实来源（WC3 仍以 `WC3-MELEE-RULES.md` 为唯一权威） | GPL-3.0-only，只读参考、不引入依赖 |
| `vera20k` | 确定性内核 / 命令帧 | 只借「命令按稳定排序执行」的既有共识（本项目 ADR 0002 已固化） | 不借其把 fog / 表现态写进状态哈希的做法（R10.5 / ADR 0002 明确对照差异） | GPLv3 |
| `godot_warcraft3` | 运行时读本机导出数据 | 只借「运行时读玩家本机数据、不入库」的运行前提（本项目已有 `w3-content` 注入路径） | 本 change 不涉及导出数据 / 资产；不复制 SLK 解析代码 | MIT |
| `rts_kernel_cs` | 确定性内核与表现层分离 | 只借「派生缓存不进快照、恢复后重建」语义 | 不复制其 .NET 实现 | MIT |

**参考缺口（如实登记、不臆造）**：三命令的索敌半径 / 警戒范围 / 巡逻速度等具体数值一律 `[待核]` 编译期合成原创整数，不以任何参考项目数值或本机导出数据冒充原版；`WarsmashModEngine` 的 attack-move 实现带 TODO 与硬编码浮点常量，明确列入防误用清单、`MUST NOT` 借鉴。规则事实来源为 `WC3-MELEE-RULES.md` R13.2 / R13.6 / R1.4（用户拍板口径）。本轮按用户 2026-11-29「砍流程」拍板，不单独跑 `reference-researcher` 一轮报告，本表为 design 内联对照（矩阵 T1 / T3 / T5 命中登记）。

## Risks / Trade-offs

- **`Order` 枚举扩展使 `first_difference()` 只返回 `"units"` 粗粒度诊断**：既有实现就是整块比较 `UnitState`，本 change 沿用（不新增独立诊断名），反向验证用「漏编 `hash_order` → 两实例哈希分叉」证明判别力；这是既有体例、非本期倒退。
- **不新增 `UnitState.resume` 权威槽、改用 `Order::AttackMoveEngaged` 自带恢复目标**：遇敌交战后恢复行军仍必需，但把原行军目标编进订单本身可避免第五处同步；代价是 `Order` / `OrderRecord` 多一个变体与 `SNAPSHOT_VERSION` bump，golden hash 按 v12 如实重取（实跑同值，见 `golden_hash.rs` 沿革记录）。
- **`Command.oneof` 首次追加 tag（17–19）**：既有 canonical 回归 / schema 文本断言都会感知，MUST 全仓同步；风险由 `decode_commands` 往返 + unknown field 不回显回归覆盖。
- **全仓约 47 文件 / 122 处版本号 11 消费者**：MUST 用字节级脚本清扫并跑 `check_encoding.py`（历史教训：Windows `write_text` 会把 LF 转 CRLF、破坏四件套指纹）；清扫后 `cargo test --workspace` + `verify_all.py` 兜底。
- **本机 wgpu 原生崩溃为已登记环境波动**（`real_map_e2e.rs` GPU 测试），本轮若复现按已知限制如实登记、不放宽门禁、不冒充通过；CPU 回归与 `determinism` 是本次验收硬线。
- **`[待核]` 数值不冻结**：索敌 / 警戒半径为编译期合成原创整数，结算真实生效但数值不冒充原版（ADR 0001 / 0004 / §14 第 2 条）；不静默改 `WC3-MELEE-RULES.md` 规则条文，只按 §14 第 5 条同步实现状态。
- **归档未在本轮**：本地中文 commit 后由人工 push → CI 双平台 `verify_all.py` → `/opsx:archive`；golden hash v12 双平台逐字节比对 / 真窗口人工清单一律「待人工 / 待 VM」、不标通过。

## Migration Plan

1. `w3-core`：`command.rs` / `snapshot.rs` / `sim_match.rs` / `lib.rs` 一次性落地（D1 / D2 / D3 / D6），随即 `cargo test -p w3-core --test determinism`。
2. `w3-net` / `w3-relay`：proto + 双向映射 + 版本号 + 拒绝（D4），`cargo test -p w3-net -p w3-relay`。
3. `w3-client` / `w3-render`：输入翻译 + 命令卡 + 守门测试解除 + 全仓版本号清扫（D5）。
4. 文档：规则文档 §14 / §15、ADR 0002 / 0005、`CODEBUDDY.md` / `config.yaml` / `CONTRIBUTING.md`。
5. golden hash v12 重取 + 正向 / 反向回归 + 全量门禁（`cargo fmt --all -- --check` / `cargo test --workspace` / `verify_all.py` / `check_encoding.py` / `check_source_conventions.py` / `openspec validate`）。
6. 本地中文 commit；人工 push / CI / archive 归人工。
