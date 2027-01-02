# Spec Delta

## ADDED Requirements

### Requirement: AI 真实玩法行为的 11 项子 change 序列与进度跟踪（R12.7 / R12.2 / S1）

系统 SHALL 以本总 change 为伞，把按 `openwar3` 固定提交 `f66d2830` 源码设计用 Rust 完整实现经典 WC3 电脑 AI 真实玩法行为分解为按依赖顺序的 11 项子 change；每项 MUST 走四件套 + 规格门 + CPU 回归 + 反向验证 + 三类文档同步结论并归档，总纲 `tasks.md` MUST 逐项跟踪、MUST NOT 以总纲自身回归冒充子模块完成。AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内、MUST NOT 注入联机 `CommandBatch`；本序列只替换 `run_decision_pass` 形状表回落，JASS 脚本注入时仍优先 `run_jass_ai`、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态。业务规则 `R12.7` / `R12.2` / `R1.5` / `R4.1` / `R4.2` / `R6.3`，范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 子 change 逐个承接与进度勾选

- **WHEN** 按总纲新建 11 项序列中的某一个子 change
- **THEN** 11 项序列 MUST 按依赖顺序为定义层真值 / 建筑放置权威态 / 采木 / 有序建造表消费 / 工人调度 / 英雄与训练 / 研发与 tier / captain 与波次 / 三档差异 / EI 实跑验收 / 归档收口，且该 change MUST 声明所依据的 `openwar3` 固定提交 `f66d2830` 逐锚对照、Rust 落点、CPU 回归与反向验证、三类文档同步结论，引用 `WC3-MELEE-RULES.md` 的 `R-x.y`（含 `R3.2` / `R3.3` / `R10.5`），并在归档后由总纲 `tasks.md` §2 对应项勾选；未完成项 MUST 保持未勾选
- **THEN** 每批 MUST 给出可执行的验证命令与结果（含 `cargo test -p w3-core --test determinism` 与 `python tools/scripts/verify_all.py`），不以形状表或源码级判据代替

#### Scenario: 权威态四处同步与版本递增代价（首批 30→31）

- **WHEN** 任一子 change 引入建筑占位 / 施工进度、树木 / 木材工人、编组 / 进攻 / 撤退等新增权威状态字段
- **THEN** 该字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 30，首批新增字段后升 31、后续按实施时权威值递增）定义的快照、快照恢复与 `AiState::first_difference()` 独立诊断名；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` MUST 按实施时权威值递增一次（首批 30→31）全套同步、golden hash 按新实现重取、旧版显式拒绝（ADR 0002 / ADR 0005）；首批未新增字段按「内核零改动不 bump」口径处理
- **THEN** 该批 MUST 重跑 `tests/determinism.rs` 并证明新增回归在缺陷态失败、修复态通过（反向验证改坏验红）；命令面 / proto MUST 只追加 tag 且 `GameplayTrain` 扩字段只能从 tag 9 起（`reserved 4 to 8`），旧版 MUST 显式拒绝，联动哈希 / 校验 / 应用 / payload 双向映射与 `VersionMismatch` 同步（`R12.2` / `R12.7` / ADR 0005 §3）

#### Scenario: 决策源唯一、不可移动实体与总纲不冒充实现

- **WHEN** 任一子 change 把真实 AI 决策接入对局，或总 change 自身只有总纲四件套与进度勾选
- **THEN** 决策 MUST 经 `w3-core` 既有 `run_ai` 按整数帧在各端确定性重算，联机命令帧流 MUST 只承载真人命令、不含 AI 决策或脚本字节（§0.3 T5 / `R12.7` / `R12.2`）；结论 MUST NOT 写成「真实 AI 行为已完整实现」
- **THEN** `run_ai_decision_chain` MUST 在 `scripts.is_empty()` 为假时仍优先 `run_jass_ai`，缺源脚本才由真实 Rust 决策器承接 `run_decision_pass` 回落；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/references/WC3-MELEE-RULES.md:253`、`docs/decisions/0003-scope.md:184-189`、`openspec/specs/ai-jass-decisions/spec.md`）
- **THEN** 金矿 / 树木 / 主基地 / 建筑 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的判据或 Scenario 中，框选含建筑时 MUST 只为可移动单位生成 `Move`（`R1.4` / `R1.5`）；数值真值 MUST 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量

### Requirement: 总 change 归档条件与 EI 可观测行为验收（R12.7 / R4.1 / R4.2 / R1.5 / S1）

系统 SHALL 仅在 11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、EI 地图实跑给出可观测行为链证据、`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿、三类文档同步结论齐全、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档本总 change；MUST NOT 用形状表、源码级判据、`model fallback` 计数或 CPU 回归冒充已人工验收，AI 不代签。业务规则 `R12.7` / `R12.2` / `R1.5` / `R4.1` / `R4.2` / `R6.3`，1.0 范围 `S1`；`CODEBUDDY.md §3 / §5 / §8 / §9 / §10`。

#### Scenario: 归档前核对

- **WHEN** 提出归档本总 change
- **THEN** MUST 逐项核对 11 个子 change 的归档状态、主 specs 合并结果、总纲 `tasks.md` §1 / §2 / §3 勾选、三类文档同步结论与人工验收清单，缺一项即不得归档；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记

#### Scenario: EI 实跑可观测行为链

- **WHEN** 第 10 项 `ai-ei-behavior-verification` 在 EI 地图实跑一局双 / 单 AI 对战并留存日志证据
- **THEN** 实跑 MUST 能看见农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动的完整 AI 行为链（`R12.7` / `R4.1` / `R4.2` / `R1.5` / `R6.3` / `S1`），对应真实定义层造价 / 食物 / 前置与 `PlayerEconomy` 入账，而 MUST NOT 用形状表、`select_def` / `SpawnWave` 一类源码级判据或 `model fallback` 计数冒充
- **THEN** 该证据 MUST 由人工 / VM 给结论，AI 不代签；同机 CPU 回归 / 离屏截图 MUST NOT 冒充「规则已完整实现 / 已人工验收」

#### Scenario: 人工验收不代签

- **WHEN** CPU 回归与门禁给出全绿结果
- **THEN** 真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性 MUST 保持「待人工 / 待 VM」的如实标注，未标通过的一律不冒充通过（`CODEBUDDY.md §3 / §10`）
