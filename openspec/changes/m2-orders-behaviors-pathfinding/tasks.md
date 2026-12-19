# Tasks

## 1. 订单执行器归属校验与逐帧行为状态机

- [x] 1.1 在 `crates/w3-core/src/gameplay_architecture.rs` 把 `OrderPhase` 五相位骨架扩展为逐帧状态迁移，当前行为 / 订单队列落入权威集合，相位序列与 `ORDER_SKELETON_PHASES` 一致。验证：`cargo test -p w3-core --lib` 相位序列与稳定 `EntityId` 序回归通过。
- [x] 1.2 实现订单执行器归属校验：`submit_command` 与目标帧执行各一次，校验存活 / 在场 / 归属 / 可行动性 / 可移动性资格，失败不留部分状态；资格走定义层判据、不用白名单。验证：R1.4 编队 `Move` 回归（金矿 / 树木 / 主基地不响应）与越权订单双实例回归通过。
- [x] 1.3 补该组 CPU 回归 + 反向验证（改坏验红）：刻意去掉执行帧二次校验、把行为切换改成不稳定顺序，断言对应回归必失败、恢复后必通过，并加测试内反例元断言防恒真。验证：保留 A-B 对照命令输出，`cargo test -p w3-core --lib` 全绿。

## 2. 碰撞 / 寻路玩家分槽与 ADR 0002 全套

- [x] 2.1 在寻路模块按 `PlayerId` 分槽，固定工作量分帧规划、稳定槽位顺序，分槽字段为权威状态；不改 `pathfinding` 主 spec 既有三条契约。验证：多玩家同帧寻路双实例逐帧哈希一致、停住单位不被推移的既有回归仍通过。
- [x] 2.2 把新增权威字段同步进 `compute_state_hash()`、`capture_snapshot()` / `restore_snapshot()`、`first_difference()` 四处，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`、旧版本在解码 payload 前明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用旧值）。验证：`cargo test -p w3-core --test determinism -- --nocapture` 全绿、快照往返与旧版本拒绝回归通过、golden hash 复核记录写入 `docs/decisions/0002-determinism.md`。
- [x] 2.3 补该组 CPU 回归 + 反向验证（改坏验红）：让某分槽字段漏进哈希 / 快照，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加元断言防恒真。验证：A-B 对照输出 + `cargo test --workspace --no-fail-fast` 全绿、`cargo fmt --all -- --check` 通过。

## 3. 规格与活文档同步

- [x] 3.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R1 / R5 / R13 对应行末列实现状态与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量。验证：`decision-memo.md` 的「## 规则文档同步」小节给出结论、`openspec validate --specs` 通过。
- [x] 3.2 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无导出数据入库、编码基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。验证：门禁输出与人工清单登记在 `decision-memo.md`。

## Workflow follow-up

- 归档时把 `specs/order-behavior-state-machine/spec.md` 与 `specs/pathfinding/spec.md` 的 ADDED delta 合并进主 specs，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
