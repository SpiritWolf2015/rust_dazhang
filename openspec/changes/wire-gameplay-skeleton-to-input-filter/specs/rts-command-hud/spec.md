# Spec Delta

## ADDED Requirements

### Requirement: 装配期可移动性映射复用定义层三层判据

表现层 `derive_movability` SHALL 仅对已登记 `DefId` 复用 `w3_core::DefinitionTables::is_movable_def` 的三层判据（中立建筑类别 / 四族角色 `is_building`·`uprootable` / `UnitDef.speed_raw`）派生装配期只读映射，MUST NOT 另立 `speed_raw` 单判据、名称白名单或 `DefId` 数值白名单；未登记 `DefId` SHALL 保守记 `false`、MUST NOT 生成 `Move`（R1.1 / R1.2 / R1.4 / R9.1 / R13.6，ADR 0002 §5）。相关 ADR：ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三层判据与内核口径一致（R1.1 / R1.2 / R9.1）

- **WHEN** 以含中立建筑类别、四族建筑角色、可拔根（`uprootable`）角色与 `UnitDef.speed_raw` 的冻结定义装配 frame-0 映射，与 `DefinitionTables::is_movable_def` 逐**已登记 `DefId`** 比对，并注入一个未登记 `DefId`（如 `999_999`）
- **THEN** 对**已登记 `DefId`**，每个 `EntityId` 的登记值与同一 `DefId` 的三层判据结果逐条相同；中立建筑类别 / 建筑角色记 `false`、可拔根例外与 `speed_raw != 0` 的单位记 `true`，不出现第二套判据或名称白名单；**未登记 `DefId` 保守 `false`、MUST NOT 生成 `Move`**，由 `input.rs` 内登记判据（`defs.units().contains_key`）保守拦截内核 `None => true`（内核既有语义、本 change 不修订，`crates/w3-core/src/gameplay_architecture.rs:143-146` / `openspec/config.yaml:45`），既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化（`crates/w3-core/src/gameplay_architecture.rs:130,143-146` / `crates/w3-client/src/input.rs:48,55-58` / `openspec/config.yaml:45` / R1.2 / R1.4 / R9.1）

#### Scenario: 混选含建筑只给可移动单位生成 Move（R1.4 / R13.6）

- **WHEN** 框选集合同时含农民、主城、金矿 / 树木与中立建筑，对地面右键或按 `M` 下达移动
- **THEN** 只为可移动单位生成 `Move`；建筑 / 资源点 / 中立建筑 MUST NOT 出现在 `Move` 生成集合中、MUST NOT 改变位置；落点按稳定 `EntityId` 顺序且与「只含可移动单位」的等效脚本逐条相同（R1.1 / R1.4 / R9.1 / R13.6 / `openspec/config.yaml` 的 `rules.specs` 第 4 条）

#### Scenario: 待核数值不冻结进权威定义（R1.2 / ADR 0001 / ADR 0004）

- **WHEN** 复核 `UnitDef.speed_raw` 等 `[待核]` 数值与本机导出 SLK 是否相符
- **THEN** 一律以本机导出数据核对、标注 `[待核]`、不冻结进 `FrozenDefinitions`、不入库、不进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照；规则与数据不符先标 `[待核]` 回到人拍板、不静默改规则（`WC3-MELEE-RULES.md §14` / R13.6）

### Requirement: 有效映射与消费点语义不变且保住 R1.4 反向验证理由

`effective_movability` / `filter_movable` 与其两处消费点 SHALL 保持签名与分层判据语义不变；已登记 frame-0 项 MUST NOT 被 `WorldView.speed` 覆盖，键盘 `M` / `A` 路径 MUST 继续复用 R1.4 过滤（R1.4 / R13.6，ADR 0002 §5）。

#### Scenario: 视图 speed 不覆盖装配期已登记项（R1.4 / R13.6）

- **WHEN** `Builder::spawn` 因 `CommandQueue::submit` 的 `speed > 0` 校验把 frame-0 建筑 `speed` 抬到 `max(1)`，其运行时视图 `speed > 0`，而装配映射已登记为不可移动，随后按 `M` 或右键
- **THEN** 有效映射原样保留已登记项、该建筑 MUST NOT 生成 `Move` 且位置不变；以「用 `WorldView.speed` 覆盖已登记项」的缺陷态注入可复现 R1 bug 复发，正式实现不复发（`crates/w3-client/src/input.rs:96` / `runtime-entity-orders/spec.md`「frame-0 speed 被抬过、视图 speed 不可替代装配映射」/ `CODEBUDDY.md §5`）

#### Scenario: 运行时动态实体分层补齐不变（R1.4 / R13.6）

- **WHEN** 运行时 `Train` / `Build` 产出建筑（`EntityView.speed == 0`、不在装配期 `def_ids` 关联）或战斗单位（`speed > 0`）并框选下达移动
- **THEN** 未登记项仍按只读 `EntityView.speed` 补齐：建筑不生成 `Move`、战斗单位正常生成 `Move`；两条来源 MUST NOT 互相替代，有效映射每次从当前只读 `view` 现算、不持久化、不反写模拟状态（ADR 0002 §5）

#### Scenario: 消费点与 trait 签名零改动（ADR 0002 / ADR 0005）

- **WHEN** 核对 `effective_movability` / `filter_movable` 与 `input.rs:966` / `:1073` 两处消费点，以及 `app.rs` 的 `ClientApp` trait 签名
- **THEN** 签名与既有断言逐字不变、只读派生边界不变；`LayeredView` 不下发、`RtsMatch` 权威集合不重组、`w3-core` 零 diff，`git diff` 仅含 `crates/w3-client/src/input.rs`（R13.6 / ADR 0005 命令帧边界）

### Requirement: 零新增权威状态与确定性契约零冲击

本 change MUST NOT 新增权威状态字段，故无需扩展 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的帧后完整快照与 `first_difference()`；表现层只读派生 MUST NOT 反写模拟状态（ADR 0002 §1 / §5）。

#### Scenario: 内核零 diff 与确定性基线（ADR 0002 / R12.4 / R13.6）

- **WHEN** 重跑 `cargo test -p w3-core --test determinism` 并核对 `git diff -- crates/w3-core/`
- **THEN** 全绿且内核零 diff、`SNAPSHOT_VERSION` 不变（实测 `crates/w3-core/src/snapshot.rs:159` 为 19、`openspec/config.yaml:13` 口径当前 12，存量口径差不据本 change 订正）、`fixed.rs` / `frame.rs` / `command.rs` / `state_hash.rs` / `snapshot.rs` 契约不动；逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不变（R12.4 / ADR 0002 §6-8）

#### Scenario: golden hash 据实登记与不声称跨平台新验证（ADR 0002 / R13.6）

- **WHEN** 比对接入前后的 golden hash 并复核 ADR 0002 复核记录
- **THEN** golden hash 变化据实登记（预期不变但 MUST NOT 声称必然不变）、不据本 change 声称跨平台确定性有新验证，macOS / ARM64 / 其它 rustc 仍为待验证项；不新增 / 重排 S1–S6 / N1–N6 编号、不改参考项目数量（仍五个）

### Requirement: 判据接入的反向验证与验收边界

新增 / 修改回归 MUST 证明测试在缺陷态失败、修复后通过（`CODEBUDDY.md §5` 形态① / ②）；真窗口人工清单一律「待人工 / 不标通过」（R13.6 / ADR 0002）。

#### Scenario: 四类缺陷态改坏验红（R1.4 / R13.6 / CODEBUDDY.md §5）

- **WHEN** 真经生产路径分别注入「退化为名称白名单 / `DefId` 数值白名单」「用 `WorldView.speed` 覆盖装配期已登记项」「绕过 `DefinitionTables::is_movable_def` 另立单判据」「未登记 `DefId` 被 `None => true` 放行生成 `Move`」四类缺陷态
- **THEN** 对应判据在缺陷态均失败、正式实现下通过，元断言证明判据非恒真；未登记 `DefId` 保守 `false` 判据与既有 `crates/w3-client/tests/movability.rs:232-233` 断言不退化；缺陷态 / 修复态命令输出留档，非旁路模拟；仅「全绿」MUST NOT 视为完成（R1.2 / R1.4 / R9.1 / `openspec/config.yaml` 的 `rules.tasks` 第三条）

#### Scenario: 全量门禁与真窗口人工清单待人工（R13.6 / ADR 0002）

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate wire-gameplay-skeleton-to-input-filter --strict` 与 `python tools/scripts/verify_all.py --fingerprint wire-gameplay-skeleton-to-input-filter`
- **THEN** 门禁除 `status: pending` 的预期 fail-closed 信号外全绿、四件套指纹如实记录不回填；真窗口人工清单逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归或 CI 全绿覆盖人工验收（R13.6 / `CODEBUDDY.md §9`）
