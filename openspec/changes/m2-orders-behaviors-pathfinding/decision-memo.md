# 决策纪要 — `m2-orders-behaviors-pathfinding`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M2 定义与依赖：从 `OrderPhase` 骨架补 `COrder → CBehavior` 逐帧状态机、订单执行器归属校验、碰撞 / 寻路玩家分槽，依赖 M1 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M2 行；归档 `2026-12-19-m1-fnv-ability-catalog` |
| C2 | 现有骨架只有五相位编译期常量，尚未落逐帧状态迁移 | `crates/w3-core/src/gameplay_architecture.rs:445-469`；`crates/w3-core/src/ability_runtime.rs:31-35` |
| C3 | R1.4 / R13.6 已有「建筑 / 资源点不响应 Move、资格为只读派生」的既有契约与回归 | `openspec/specs/unit-orders/spec.md` 群体 Move 与 M / A 相关 requirement；`openspec/specs/runtime-entity-orders/spec.md` 4 条 requirement |
| C4 | `pathfinding` 主 spec 已有三条契约，新增分槽 requirement 不得破坏之 | `openspec/specs/pathfinding/spec.md:9-34` |
| C5 | Warsmash 订单 / 行为分层与 `worldCollision` 集中持有的既有锚（固定提交 `f9e0aeed`，锚已实测） | `docs/porting/warsmash/details/03-玩法层组织与算法.md:20,33,45,48`；`docs/references/UPSTREAM.md:101` 矩阵 T4 |
| C6 | 新增权威状态字段 MUST 走 ADR 0002 四处同步 + 三版本号 bump + golden hash 重取 + `determinism` 全绿 | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` 复核记录；`openspec/specs/unit-orders/spec.md` v11→v12 先例 |
| C7 | 规格门由人拍板；批准记录（`status: approved` + 四件套指纹）回填后规格锁定，指纹失配由 `verify_all.py::spec_gate_check()` 判定、MUST 重走规格门 | `tools/scripts/verify_all.py:207-252`；`openspec/decision-memo.template.md:14`；本纪要「## 规格门」 |

## 拍板决策（含被否备选与理由）

- **P1 在既有 `OrderPhase` 骨架上扩展状态机**。锚：`crates/w3-core/src/gameplay_architecture.rs:459-465`；`openspec/specs/gameplay-systems/spec.md` 订单 / 行为骨架 requirement。被否：另建独立帧循环 —— 会引入第二处帧推进与竞争状态所有者，违反唯一状态所有者硬红线。
- **P2 碰撞 / 寻路按 `PlayerId` 分槽**。锚：里程碑 M2 行 `@S/CWorldCollision.java:11` / `@S/pathing/CPathfindingProcessor.java:19`；`docs/porting/warsmash/details/03-玩法层组织与算法.md:48`。被否：全局单槽按 `EntityId` 排序 —— 无法表达多玩家同帧交错规划的分槽确定性。
- **P3 归属校验走定义层资格、不用白名单，提交与执行各一次**。锚：`WC3-MELEE-RULES.md` R1.4 / R13.6；`openspec/specs/unit-orders/spec.md`。被否：只在提交时校验 —— 目标帧到来时存活 / 归属可能已变。
- **P4 成文后由用户指令进入 apply**。锚：用户 2026-12-19「然后新建M2的change」成文，同日后续指令「实施m2-orders-behaviors-pathfinding」进入 apply。此前 `status: pending` 的口径在成文时成立，已被该实施指令取代；规格门批准按用户指令回填（见「## 规格门」），不自填 `approved_by` / `fingerprint` 冒充人拍板、不拿沉默当授权。

## 被否方向台账

- **R1 本 change 接通 `CBehavior` 行为原语真值** → 归 M6 完整 JASS VM + 触发器批次（`docs/roadmap/1.0-gameplay-milestones.md` §8 M6 行）；若 M6 范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。

## 待确认项（如实标注，不冒充已拍板）

- 规格门批准与四件套指纹回填 → 已由用户 2026-12-19「实施m2-orders-behaviors-pathfinding」指令拍板并回填（见「## 规格门」），`fingerprint` 取 `python tools/scripts/verify_all.py --fingerprint m2-orders-behaviors-pathfinding` 实跑值。
- 三版本号具体 bump 目标值、golden hash 新值 → 实施期按 ADR 0002 全套实跑重取并如实登记：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 21→22；v22 golden hash `final_hash=0x63c15734f9ba9643`（41 行 / 1371 字节、整份文本 sha256 `129e6a5ea719caf0a07cdec4c8defbc73efd5ff57742289244512f2e91c82290`），连跑两次逐字节一致、不沿用 v21 值 `0x64b716e1af322186`；记录见 `crates/w3-core/examples/golden_hash.rs` 与 `docs/decisions/0002-determinism.md` 复核记录。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为制度性 / 实施期取值，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（design 引用 R1.3 / R1.4 / R5 / R13），apply 收尾已按 `tasks.md` 3.1 同步：附录「规则 → 实现覆盖对照」R1 / R5 / R13 三行末列追加 M2 实现状态，§15 变更记录仅追加「2026-12-19（M2 订单 / 行为状态机与玩家分槽文档侧收尾）」一行。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / §13.7 现状 / 参考项目数量（仍五个）/ 附录三态判定与既有行结构；`rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空。
- 结论真实性：本 change 只落状态机与分槽结构、不接通 `CBehavior` 行为原语真值（归 M6），结构参数与数值仍合成中性 `[待核]`、不冻结原版真值（ADR 0001 / 0004）；真窗口人工验收 / CI 双平台 `verify_all.py` / golden hash 双平台逐字节比对一律「待人工 / 待 VM」、不标通过、不声称全平台确定性达成；CPU 回归与代码接线 MUST NOT 冒充「规则已完整实现 / 已人工验收」（§14 第 5 条 / `critic` 清单第 13 项）。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，复用 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 的既有已核 / 既有标注锚作「## 参考项目对照」依据，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml:90` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 验证记录（apply 收尾）

- **门禁分工**：`cargo build` / `cargo test` / `cargo fmt` / `python tools/scripts/verify_all.py` 一律在 Debian13 VM 内执行（用户 2026-12-15 约束：Windows 本机不跑编译 / 测试 / 格式化 / 全量门禁 / 后台实施代理）；改动用纯 tar 同步回本机提交，`git push` / CI 双平台 / 真窗口人工验收归人工、不标通过（`CODEBUDDY.md §10`）。
- **确定性验收**：`cargo test -p w3-core --test determinism` 34 项全绿；`cargo test -p w3-core --no-fail-fast` 与 `cargo test --workspace --no-fail-fast` 全量通过；新增 `order_behavior_state_machine`（10 项）与 `reverse_validation_order_behavior`（5 项）CPU 回归。`cargo fmt --all` 格式化后由 `cargo fmt --all -- --check` 校验。
- **golden hash v22**：`cargo run -q -p w3-core --example golden_hash` 连跑两次、`diff` 无差异，`frames=40 final_hash=0x63c15734f9ba9643 schema=golden-hash/1`，41 行 / 1371 字节、sha256 `129e6a5ea719caf0a07cdec4c8defbc73efd5ff57742289244512f2e91c82290`；按新实现重取、不沿用 v21 值，记录见 `crates/w3-core/examples/golden_hash.rs` 与 ADR 0002 复核记录。Windows / Debian 双平台逐字节比对与 macOS / ARM64 / 其它 rustc 仍「待人工 / 待 VM」，不声称全平台达成。
- **形态② A-B 对照（`CODEBUDDY.md §5`）**：VM 内 `python3 /tmp/m2_ab.py` 五组独立改坏验红 + 逐字节恢复验绿，完整输出 `/tmp/m2_ab.log`（VM 侧留档），结论 `A-B PASS: 5 groups red in defect state, green after byte-identical restore`：
  1. 去掉执行帧二次校验（判据入口恒通过）→ `determinism::stun_buff_blocks_player_actions` `rc=101 [red]`，恢复 `rc=0 [green]`。
  2. 去掉提交时第一次校验的结论登记 → `submission_check_is_recorded_in_authoritative_state`（`reason=submission_check_not_recorded`）与 `submission_and_execution_frame_both_check_order_ownership`（`reason=submission_check_missing`）`rc=101 [red]`，恢复 `rc=0 [green]`。
  3. 把行为状态机改成不推进相位 → `behavior_phase_advances_once_per_frame_in_stable_entity_order`（`reason=unstable_entity_order`）`rc=101 [red]`，恢复 `rc=0 [green]`。
  4. 让分槽字段漏进快照 → `behavior_and_slot_fields_are_hashed_snapshotted_and_diagnosed` `rc=101 [red]`，恢复 `rc=0 [green]`。
  5. 让分槽字段漏进 FNV-1a 状态哈希 → `missing_hash_field_counterexample_is_detected` 与 `behavior_and_slot_fields_are_hashed_snapshotted_and_diagnosed`（`reason=slot_field_not_hashed`）`rc=101 [red]`，恢复 `rc=0 [green]`。
  另有形态①测试内反例元断言（相位漂移、漏接哈希字段、诊断名恒真、旧版本冒充通过、提交校验登记缺失）防恒真，见 `crates/w3-core/tests/reverse_validation_order_behavior.rs`。
- **规格门与指纹**：`python tools/scripts/verify_all.py --fingerprint m2-orders-behaviors-pathfinding` → `6dae64ac69b19b77b89fb3ad2c4cd6f4668b93fe07e3905cc4f223767a390585`，与规格门回填一致；`openspec validate m2-orders-behaviors-pathfinding` → `Change 'm2-orders-behaviors-pathfinding' is valid`；`tasks.md` 复选框勾选不改变归一化后的四件套指纹。
- **critic 代码门**：只读 `critic` 全清单审查发现 2 个 blocker（golden hash / A-B 未留档；两次校验冗余、指定缺陷态不可验红）并已处置：v22 golden hash 与 A-B 输出如实留档；提交时校验结论登记成 `order_behavior.submission_checks` 权威字段并进四处同步、执行帧判据集中到唯一入口使「去掉二次校验」缺陷态可验红、补形态①元断言。规则文档回放版本口径、C7 证据锚等 residual 已就地订正；复核报告结论「B1 / B2 实质解除、无阻塞提交的 blocker」。
- **规格锁定边界（复核 residual 登记）**：`submission_checks` 是为满足 `CODEBUDDY.md §5` 反向验证硬门而新增的权威字段，登记的是「提交时归属校验结论」这一只读留痕；`design.md` D2 的「资格是只读派生、不进权威状态」指 `is_actionable` / `is_movable_entity` 判据本身不进权威状态，与结论留痕不是同一对象，不构成规格漂移。本轮未改四件套任一 artifact、指纹 `6dae64ac…` 保持锁定、未触发规格解锁；若后续从严判定需回规格门，由 `spec-steward` 处理。
- **提交顺序敏感性（复核 residual 登记）**：`submission_checks` 覆盖式写入，最终值取决于提交顺序；联机两端由 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序键保证提交顺序一致，且字段进哈希 / 快照 / `first_difference()`，分歧可检出（ADR 0002 §3 / R13）。既有倒序提交回归未专门触发该敏感点，本轮未新增专属倒序双实例回归、如实登记为已知边界，不冒充已验证。
- **门禁分工补记**：VM 已按用户要求删除 `.git`，`verify_all.py` 中依赖 `git ls-files` / `git log` 的四类检查（encoding / source conventions / commit messages / asset scan）与 `asset_scan()` 之后的 porting docs / decision memo / spec gate / rule doc sync 在 VM 不可执行；这些只读检查在本机全绿（918 文本文件 / 316 Rust 文件 / 1 提交 / asset scan OK / porting docs 29 项自测 OK / `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` 均 OK），VM 侧 `cargo fmt --all -- --check`、`cargo test --workspace`、`openspec validate`（48 项）、code budget 全绿。CI 双平台 `verify_all.py` 与真窗口人工验收仍「待人工」、不标通过。
- **CI 双平台首次失败与处置（如实登记，不标通过）**：人工 push `e57383d` 后 GitHub Actions 运行 `50481943242` 的两个 `verify`（ubuntu-latest / windows-latest）`Run project gates` 均 `Verification FAILED`，`conventions` job 全绿。根因是 `cargo fmt --all -- --check` 对两个**既有文件**（`crates/w3-client/src/melee/defs.rs` 的 use 排序、`crates/w3-core/src/gameplay.rs` 的 use 顺序与 `}    ///` 连写）的 rustfmt 1.100.1 默认风格漂移；此前 VM 门禁先 `cargo fmt --all` 再 `--check`，把该漂移格式化掉，未暴露在提交版中。处置：提交 `fix: 按 rustfmt 默认风格订正两处既有源码格式`（`0224c6f`，纯格式、零逻辑改动，本机编码 / 源码约定 / code budget / `git diff --check` 与 VM `cargo fmt --all -- --check` 复核全绿），待人工 push 后由 CI 重跑双平台门禁；在 CI 结果确认前仍「待人工」、不标通过。

## 规格门

- status: approved
- fingerprint: 6dae64ac69b19b77b89fb3ad2c4cd6f4668b93fe07e3905cc4f223767a390585
- approved_by: 用户 2026-12-19 本会话指令「实施m2-orders-behaviors-pathfinding」（非仓库文件，由人工核对）
- date: 2026-12-19
- reason: 用户 2026-12-19 明确指令实施本 change，属**人对规格与实施放行的拍板**、等价于规格门批准（与归档 `2026-11-16-runtime-entity-movability` 的「用户指令作为批准」处理一致），非 pending、非 self-approve、不再向人请求批准。`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**（待确认项如实登记、不冒充通过）；用户拍板的是放行、不是逐条技术细节确认。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m2-orders-behaviors-pathfinding` 在四件套成文并 `validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。
