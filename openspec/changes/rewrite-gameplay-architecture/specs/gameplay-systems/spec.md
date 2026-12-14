# Spec Delta

## ADDED Requirements

### Requirement: 玩法层唯一状态所有者与实体字段分层

`w3-core` SHALL 以唯一状态所有者集中持有全部权威集合与帧计数 / 定时器 / 随机源 / handle 索引，实体字段按「widget（标识 / 位置 / 生命）→ unit（类型 / 朝向 / 法力 / 防御·回复 / 能力列表 / 订单队列 / 当前行为 / 冷却 / 死亡帧 / buff 表）→ player（种族 / 起点 / gold / lumber / foodCap / 科技 / 英雄 / handicap）」分层（R1.1 / R3.1）。**任何新增权威状态字段 MUST 同时进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（`openspec/config.yaml` 口径当前 12；实测 `crates/w3-core/src/snapshot.rs:159` 为 19，属存量口径差、以实测为准）定义的帧后完整快照与 `first_difference()`**，并跑 `cargo test -p w3-core --test determinism`（ADR 0002 §5 / R12.4）。

#### Scenario: 唯一所有者与分层字段的逐帧哈希一致

- **WHEN** 以相同冻结定义与相同开局命令构造两局并推进若干整数逻辑帧
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节和一致、`first_difference()` 为 `None`；权威集合只由唯一所有者持有，表现层与数据注入层 MUST NOT 反写，`w3-core` 零上层依赖（R1.1 / R3.1 / R12.4 / ADR 0002 §5）

#### Scenario: 新增权威状态遗漏进哈希或快照被拦截

- **WHEN** 分层新增任一权威状态字段却未加入状态哈希或由 `SNAPSHOT_VERSION` 定义的完整快照
- **THEN** `cargo test -p w3-core --test determinism` 对应反例断言失败、阻止合并；补齐后全绿，**golden hash 是否变化据实登记、不得声称不变**（R12.4 / `CODEBUDDY.md §5`）

#### Scenario: 单一 owner 与零资产零许可证变更

- **WHEN** 核对本 change 的改动文件清单与 `git status --short`
- **THEN** 仅 `crates/w3-core/` 玩法层模块（`sim-owner` 单一 owner）与本轮 `spec-steward` 的 `openspec/` 四件套；`w3-net` / `w3-relay` / `w3-content` / `w3-app` / CI / 工具脚本 / `docs/references/UPSTREAM.md` 零改动，仓库无任何 MPQ 派生数据 / 真实导出 JSON 入库，不引入 Java / LibGDX 依赖、不改 GPLv3-only 许可证（R12.2 / ADR 0001）

### Requirement: 冻结定义查表组织与 R1 可移动性

系统 SHALL 以构造注入的冻结定义建立「单位 / 技能 / 物品 / 升级 / 玩家」分层查表，对局中 MUST NOT 热更新定义；实体可移动性 MUST 由**定义层数据**（`UnitDef` 种族 / 建筑类别 / 可移动性字段）判定，MUST NOT 用名称白名单或 `f32` / `f64` 判定。**金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 出现在 `Move` 命令的 Scenario 中**；框选含建筑时 MUST 只为可移动单位生成 `Move`，落点按稳定 `EntityId` 顺序且与「只含可移动单位」的落点逐条相同（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）。

#### Scenario: 混合选中集合的可移动性过滤

- **WHEN** 一个「农民 + 主城 + 金矿 + 中立建筑」混合选中集合对地面右键或按 `M`，并经重组后的查表与订单骨架分发
- **THEN** 只为农民生成 `Move`；主城 / 金矿 / 中立建筑 MUST NOT 生成 `Move`、MUST NOT 改变位置；过滤后集合与「只含可移动单位」的落点逐条相同、按稳定 `EntityId` 顺序；`cargo test -p w3-core --test determinism` 与 `unit-orders` 相关回归全绿（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）

#### Scenario: 定义层数据驱动与待核数值不冻结

- **WHEN** 复核查表分类来源、`abilityBehaviors/*.json` 按种族分组不对称与 `CUnitAttack` 的 `float` 数值字段
- **THEN** 分类由定义层数据驱动、不用名称白名单；`[待核]` 数值（含 R5.3 克制矩阵数值）MUST NOT 冻结进权威定义；规则与本机导出数据不符时先标 `[待核]` 回到人拍板、不静默改规则（R1.2 / R5.1 / R5.2 / `WC3-MELEE-RULES.md §14`）

### Requirement: 订单与行为状态机骨架的确定性帧相位

系统 SHALL 在既有 30 Hz 整数帧内以「订单归属校验 → 目标 → 行为 begin / update → 帧计数递增」提供订单 / 行为骨架；命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序，MUST NOT 引入 delta / 墙钟 / 渲染帧率 / `f32` 或 `f64` 权威状态；AI 席位仍由既有 `run_ai` 唯一决策、各端确定性重算、MUST NOT 注入联机命令帧；胜负只结算一次、按稳定顺序（R1.3 / R11.4 / R12.2 / R12.7 / ADR 0002 §3-§8）。

#### Scenario: 订单骨架不改命令排序与帧相位

- **WHEN** 经重组后的订单 / 行为骨架处理同一批到期命令并推进若干整数逻辑帧
- **THEN** 排序键与帧相位不变、无 delta / 墙钟 / 渲染帧率、`run_ai` 内部命令不写回命令队列；逐帧状态哈希与相同脚本基线一致、`cargo test -p w3-core --test determinism` 全绿（R12.2 / R12.7 / R11.4 / ADR 0002 §3 / §5）

#### Scenario: 骨架范围收口与后续独立 change

- **WHEN** 复核技能数据驱动、触发器 / JASS 接缝、寻路范围枚举、Melee 初始化动作表与中立实体 / 玩家 / 胜负完整枚举
- **THEN** 一律登记为后续独立 change / 已知限制，本 change 不一次吞下、不臆造语义、不修订 ADR 0002；参考缺口回到人拍板（R9.1 / `UPSTREAM.md:122` / `WC3-MELEE-RULES.md §14`）

### Requirement: 玩法层组织的反向验证与验收边界

涉及 `w3-core` 权威状态 / 帧序 / 命令排序 / 哈希 / 快照的新增或修改回归 MUST 证明缺陷态失败、修复态通过（`CODEBUDDY.md §5` 形态① / ②）；`cargo test -p w3-core --test determinism` MUST 重跑；真窗口人工清单一律「待人工 / 不标通过」，CI MUST NOT 声称已验证真实画面或跨平台确定性新验证（R12.4 / R13.6）。

#### Scenario: 改坏验红

- **WHEN** 在测试内把订单队列 / 权威集合退化为 `HashMap` 迭代顺序、引入 delta 帧推进、旁路归属校验，或令新增权威状态遗漏进状态哈希 / 快照
- **THEN** 对应判据在缺陷态均失败、正式态通过，元断言证明判据非恒真；缺陷态 / 修复态命令输出留档，无法构造缺陷态时在 `design.md` 登记理由与替代证据（R12.4 / `CODEBUDDY.md §5`）

#### Scenario: 全量门禁与真窗口人工清单待人工

- **WHEN** 收尾执行 `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism`、`python tools/scripts/check_encoding.py`、`openspec validate rewrite-gameplay-architecture --strict` 与 `python tools/scripts/verify_all.py --fingerprint rewrite-gameplay-architecture`
- **THEN** 门禁除 `status: pending` 的预期 fail-closed 信号外全绿、四件套指纹如实记录不回填；真窗口人工清单逐项保持 `- [ ]` 与「待人工 / 不标通过」，不以 CPU 回归或 CI 全绿覆盖人工验收（R12.4 / `CODEBUDDY.md §9`）
