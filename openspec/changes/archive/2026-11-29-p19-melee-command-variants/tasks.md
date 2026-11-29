# Tasks

## 1. w3-core：三命令变体与订单状态机（D1 / D2 / D3）

- [x] 1.1 `command.rs`：`CommandKind` 新增 `HoldPosition` / `Patrol` / `AttackMove` 三变体（坐标 / group / append 与 `Move` 同构），`CommandQueue::submit` 补 `entity != EntityId::NONE` 校验，补冻结排序单测。
- [x] 1.2 `sim_match.rs`：`Order` 新增 `HoldPosition` / `AttackMove { x, y, group }` / `AttackMoveEngaged { x, y, group, target }` / `Patrol { x, y, anchor_x, anchor_y, group, leg }` 4 变体；恢复目标编进 `AttackMoveEngaged` 本身，不新增 `UnitState.resume` 权威槽（避免第五处同步，见 `decision-memo.md`「实现调整登记」）。
- [x] 1.3 `sim_match.rs`：`hash_command` / `hash_order` 追加新变体显式小端编码分支（既有 tag 一字不动、新分支只追加 7–9 / 4–7、以稳定 tag 区分，不引入 `Option` 存在标记）。
- [x] 1.4 `sim_match.rs`：`order_record` / `order_from_record` 追加 4 变体往返；`snapshot.rs::OrderRecord` 同构新增 4 变体。
- [x] 1.5 `sim_match.rs::apply`：三命令分发复用 `is_actionable` + `is_movable_entity`（R1.4 / R13.6 分层过滤，非白名单），`HoldPosition` 清路径置 `Order::HoldPosition`、`AttackMove` / `Patrol` 复用 `assign_order` 同构寻路。
- [x] 1.6 `sim_match.rs`：新增确定性帧阶段 `resolve_command_engagements`（`step()` 阶段 5a，`advance_motions` 后 / `resolve_attacks` 前），按稳定 `EntityId` 顺序、编译期合成原创整数警戒半径 `[待核]`、纯 `i128` 平方距离索敌；命中转 `Order::AttackMoveEngaged`（自带原行军目标）、清路径停下交战；目标不再存活时在同一阶段转回 `Order::AttackMove` 并 `assign_order` 重新寻路。
- [x] 1.7 `sim_match.rs::finish_order`：订单为 `Patrol` 时翻转 `leg`、重设 `goal` / 路径到另一端、MUST NOT 置 `Order::Idle`；`advance_motions` 阶段 A / B、`replan_all` 对新订单沿用 `Move` 同构处理。
- [x] 1.8 `snapshot.rs`：`SNAPSHOT_VERSION` / `SIM_VERSION` 11→12，模块注释追加 v12 记录（旧 v11 明确拒绝、不提供跨版本迁移）。

## 2. w3-core：确定性回归与反向验证（D6 / `CODEBUDDY.md §5`）

- [x] 2.1 重跑 `cargo test -p w3-core --test determinism` 全绿，新增「三命令双实例逐帧哈希 / 快照一致」用例（落在 `command_variants.rs`）。
- [x] 2.2 新增 `crates/w3-core/tests/command_variants.rs` 正向 CPU 回归：三命令真实结算（保持位置钉住 + 原地反击 / 攻击移动遇敌交战并恢复行军 / 巡逻两点往返）、四处同步（哈希 / 快照 / first_difference / 恢复）、R1.4 不可移动实体过滤、回放逐帧一致。
- [x] 2.3 新增 `crates/w3-core/tests/reverse_validation_command_variants.rs` 形态①反向验证：`hash_order` 漏编 / `order_record` 漏写 / `restore_snapshot` 漏恢复 / 巡逻 `leg` 不翻转 / 敌方实体误生成命令 / 旧 v11 未拒绝 六类退化态，测试内构造反例 + 元断言防退化（缺陷态失败、正式态通过）。

## 3. w3-net / w3-relay：线格式与版本拒绝（D4）

- [x] 3.1 `w3net.proto`：`Command.oneof` 只追加 tag 17 / 18 / 19（跳过 `reserved 11 to 16`）、新增 3 个 message（字段只追加 + 尾部 `reserved`），追加 PROTOCOL_VERSION 12 修订注释；`GameplayCommand.oneof` / 既有 tag / `reserved` 一字不动。
- [x] 3.2 `payload.rs`：`to_pb_kind` / `from_pb_kind` 双向穷尽映射扩展为 10 变体，补三新变体 canonical 往返 + 逐变体单独往返 + unknown field 不回显（既有）回归；订正 v11 沿革测试注释。
- [x] 3.3 `packet.rs`：`PROTOCOL_VERSION` 11→12，补「v11 携带新变体在 payload 解码前被拒」回归；版本守卫断言同步 12。
- [x] 3.4 `w3-relay/src/lib.rs` + tests：版本守卫 11→12，补「v11 携带新命令字段回 `Reject("protocol version mismatch")`、日志为空」回归；`two_clients.rs` / `ai_lockstep_match.rs` 版本号断言清扫。

## 4. w3-client / w3-render：输入翻译与守门解除（D5）

- [x] 4.1 `command_card.rs`：`CardCommand` 新增 `PatrolAim` / `HoldPosition`，命令卡定义表在 4×3 内新增 3 格（`P` / `H` / `A` 点地面），键位为合成原创编译期定义表 `[待核]`。
- [x] 4.2 `input.rs`：`AimState` 新增 `Patrol`；`InputAction::AimPoint` 在 `AimState::Attack` 下点敌方单位 → 既有 `Attack`、点地面 → `AttackMove`；`AimState::Patrol` 点地面 → `Patrol`；`H` → `HoldPosition`。全部经 `InputState::apply` 唯一生成处 + `effective_movability` 分层过滤（R1.4 / R13.6）。
- [x] 4.3 `command_hotkeys.rs`：`command_kind_tag` 穷尽守卫扩展为 10 变体；`stop_attack_are_existing_variants_no_hold_or_attack_move` 改为三命令正向断言；补「`A` 点地面产出 `AttackMove`、`S`/`H` 不合并、不可移动实体过滤」回归。
- [x] 4.4 全仓版本号消费者 11→12 清扫（含 `crates/w3-render/tests/isolation.rs` 等），MUST 用字节级写入（禁 `Path.write_text`，防 LF→CRLF）；跑 `python tools/check_encoding.py` 复核。

## 5. 文档同步（§14 第 5 条 / ADR）

- [x] 5.1 **规则文档同步核对**：本次触及 `WC3-MELEE-RULES.md` R13.2 / R13.6 / R13.7 / R1.4 的实现状态，MUST 更新附录「规则 → 实现覆盖对照」R13 行与 §13.7 现状补记、§15 变更记录；R13.2:279 的 `[待核]` attack-move 顺延措辞按 §14 第 2 条「不静默改规则」只登记实现状态、不改规则条文语义；`[待核]` 数值不冻结、不写具体数值 / 导出字段名 / rawcode。
- [x] 5.2 `docs/decisions/0002-determinism.md` / `0005-protobuf-payload.md` 追加 v12 复核记录（旧 v11 拒绝、golden hash 重取、双平台待 VM / 人工）。
- [x] 5.3 `CODEBUDDY.md` / `openspec/config.yaml` / `CONTRIBUTING.md` 当前版本号 11→12。
- [x] 5.4 `crates/w3-core/examples/golden_hash.rs`：按 v12 实现连跑两次实跑重取 `final_hash` 与整份文本 sha256（两次逐字节一致）；实跑与 v11 同值、如实登记原因、旧记录作历史沿革保留（不称失效、不冒充免跑）、不声称双平台比对完成。

## 6. 收尾：全量门禁与本地提交

- [x] 6.1 `cargo fmt --all` 后 `cargo fmt --all -- --check`；`cargo test --workspace`（本机 wgpu 崩溃若复现按已登记环境波动如实标注、不放宽门禁）。
- [x] 6.2 `python tools/check_encoding.py` / `check_source_conventions.py` / `check_commit_messages.py` / `verify_all.py` / `openspec validate p19-melee-command-variants` / `openspec validate --all` 全绿；零资产扫描无命中。
- [x] 6.3 勾本 tasks 复选框（复选框归一化不影响四件套指纹）；本地中文 commit（push / CI / archive 归人工）。
