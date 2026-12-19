# Spec Delta

## MODIFIED Requirements

### Requirement: 三态迷雾网格与已探索层单调累积

系统 SHALL 由 `w3-core` 唯一状态所有者为每个玩家视角维护一张分槽的三态迷雾网格：未探索 MASKED、已探索 FOGGED、当前可见 VISIBLE（R10.1 / R10.5）。网格初始全为 MASKED；当前可见格 SHALL 同时把该格记为已探索；离开视野后 VISIBLE 降级为 FOGGED、FOGGED 单调保留、MUST NOT 回退为 MASKED（R10.1）。该网格是**权威状态**，MUST 进入 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与恢复（R10.5 / ADR 0002 §6-8）。

#### Scenario: 初始不可见与探索后地形保留（R10.1 / R10.5）

- **WHEN** 一局开局、某玩家视角尚未让任何单位进入某区域，随后单位进入该区域再离开
- **THEN** 该区域开局为 MASKED 不呈现地形与敌方单位，进入时升为 VISIBLE 呈现地形与实体，离开后降为 FOGGED 且地形底图仍保留、敌方单位 / 建筑变化不再呈现（R10.1）；三态与转移由权威分槽网格按稳定顺序结算，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 反映权威态变化且双实例一致（R10.5 / ADR 0002）

#### Scenario: 已探索层单调不回退（R10.1）

- **WHEN** 同一格反复进出视野、并推进若干逻辑帧与多次重绘
- **THEN** FOGGED 状态单调累积、MUST NOT 因离开视野 / 重绘 / 相机移动 / 插值帧丢失而回退为 MASKED（R10.1）；「表现层假迷雾、无已探索层（每帧只绘制圆形黑幕、不累积探索）」的退化实现令该断言失败（R10.1 / ADR 0002）

#### Scenario: 三态为表现层本地状态（R10.5 / ADR 0002 §5）

- **WHEN** 校验迷雾网格的存储位置与写入路径
- **THEN** 网格由 `w3-core` 按玩家视角分槽持有、槽位顺序稳定、只由唯一状态所有者写入，MUST 出现在 `Snapshot` 顶层字段 / `compute_state_hash()` 输入 / `first_difference()` 差异字段集合（R10.5 / ADR 0002 §6-8）；对照 `vera20k@305ea3a75 src/sim/world/world_hash.rs:4,687-688` 把 fog 进哈希的做法，本拍板后按权威态口径借鉴其结构语义、不复制代码（ADR 0001）

### Requirement: 当前可见每帧重算

当前可见集合 SHALL 每逻辑帧在 `w3-core` 内重算一次：先把上一帧全部 VISIBLE 批量降为 FOGGED、再按本帧己方存活单位位置与视野半径做圆形揭示（R10.1）。重算 MUST 只读取权威单位状态与冻结整数输入、按稳定 `EntityId` 顺序结算，MUST NOT 引入墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / 表现层独立随机源，MUST NOT 由表现层反写（R10.5 / ADR 0002 §2-3）。

#### Scenario: 每帧先降级再揭示（R10.1）

- **WHEN** 单位在帧 N 位于 A 区、帧 N+1 移动到 B 区
- **THEN** 帧 N+1 先把 A 区 VISIBLE 降为 FOGGED（已探索层保留）、再揭示 B 区为 VISIBLE，A 区敌方单位 / 建筑变化不再可见（R10.1）；降级与揭示确定性执行、两实例同脚本逐帧 `compute_state_hash()` 相等（R12.4 / ADR 0002）

#### Scenario: 重算只读派生不改哈希（R10.1 / R10.5 / ADR 0002 §5）

- **WHEN** 连续推进若干帧并反复重算当前可见集合
- **THEN** 重算结果写入按玩家视角分槽的权威网格、按稳定 `EntityId` 序结算，逐帧 `compute_state_hash()` 与 `capture_snapshot()` 双实例一致、`first_difference()` 可定位分槽差异（R10.5 / ADR 0002 §6-8）；墙钟 / 渲染帧率 / `HashMap` 迭代顺序 / 表现层独立随机源的退化实现令确定性断言失败（ADR 0002 §2-3）

### Requirement: 迷雾 MUST NOT 进权威状态、状态哈希、快照与差异诊断

> 本条标题为 P8.5e 历史口径，自用户 2026-12-18「对齐上游权威化迷雾」拍板起被 **supersede**（`WC3-MELEE-RULES.md` R10.5 / §0.3 T3 / §15 2026-12-18 拍板行）；实际契约以本条正文为准，标题保留以匹配既有主 spec 的 MODIFIED 合并（不追溯改写历史主 spec 文字）。

迷雾网格 / 当前可见 / 已探索层 / 雾遮罩这组状态 SHALL 全部为 `w3-core` 按玩家视角分槽的权威状态，MUST 进入 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与 `restore_snapshot()` 四处同步（R10.5 / ADR 0002 §6-8）。`w3-core` 新增权威字段 MUST 由唯一状态所有者写入、按稳定槽位顺序结算；`first_difference()` SHALL 给出分槽字段的独立诊断名（R10.5）。

#### Scenario: 隔离回归逐字节一致（R10.5 / ADR 0002 §5 / R12.4）

- **WHEN** 以同一命令脚本分别驱动两实例，交错逐帧推进并比对
- **THEN** 每帧 `compute_state_hash()` 与 `capture_snapshot()` 字节逐条相等、`first_difference()` 为 `None`、`read_view()` / `drain_events()` 输出一致（R10.5 / R12.4 / ADR 0002 §5-8）；「把迷雾网格漏出 `Snapshot` 或 `compute_state_hash()`」的退化实现经生产路径注入后令该断言失败（`CODEBUDDY.md §5` 形态①）

#### Scenario: w3-core 零权威状态改动（R10.5 / ADR 0002 §5）

- **WHEN** 校验本 change 对 `crates/w3-core/` 的全部改动与 `Snapshot` 结构
- **THEN** `Snapshot` 顶层含迷雾分槽权威字段、FNV-1a 哈希输入集合与 `first_difference()` 字段集合同步扩展、恢复后逐帧哈希与原实例一致（R10.5 / ADR 0002 §6-8）；按主 spec 末尾「口径变更登记」段由本 change 的 `## MODIFIED Requirements` 合并收口、不静默沿用 P8.5e「零权威状态改动」口径

#### Scenario: 对照差异不抹平（R10.5 / ADR 0002 §5）

- **WHEN** 复核参考对照报告「fog 进哈希 / 进模拟层」的结论
- **THEN** `vera20k@305ea3a75 src/sim/world/world_hash.rs:589-591,1488-1497` 与 `WarsmashModEngine/.../CPlayerFogOfWar.java:11-35,201-225` 的做法由「对照差异、明确不借鉴」改为按 2026-12-18 拍板借鉴其分槽 / 唯一状态所有者的结构语义，仍 MUST NOT 复制 AGPLv3 / GPLv3 代码（R10.5 / ADR 0001）

### Requirement: 版本保持 7 不 bump、golden hash 不变、determinism 不因迷雾改动

> 本条标题为 P8.5e 历史口径，自 2026-12-18 拍板起被 **supersede**；实际契约以本条正文为准，标题保留以匹配既有主 spec 的 MODIFIED 合并。

`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` SHALL 按 ADR 0002 全套同步 bump、旧版本明确拒绝、golden hash 按新实现连跑两次实跑重取且不沿用旧值；`Snapshot` 结构、FNV-1a 哈希字段集合、`first_difference()` 字段集合 MUST 与迷雾分槽权威态四处同步扩展（R10.5 / ADR 0002 §6-8 / ADR 0005 §3）。`cargo test -p w3-core --test determinism` 与 `cargo test --workspace` SHALL 全绿（ADR 0002 §8 / `CODEBUDDY.md §5`）。

#### Scenario: 版本号硬断言与 golden hash 不变（R10.5 / R12.4 / ADR 0002）

- **WHEN** 复核三版本号常量、单测硬断言、golden hash 基线与旧版本拒绝守卫
- **THEN** 三版本号同步 bump 且全仓断言一致、旧版本快照 / 回放 / 包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、golden hash 按 v 新实现如实重取并记录在 ADR 0002 复核记录（R10.5 / R12.4 / ADR 0002 §6-8 / ADR 0005 §3）

#### Scenario: determinism 26 项不因迷雾改动（R12.4 / ADR 0002 §8 / CODEBUDDY.md §5）

- **WHEN** 跑 `cargo test -p w3-core --test determinism` 并以「迷雾分槽字段漏进哈希 / 快照 / 恢复」退化实现替换正式实现
- **THEN** 正式态全绿、golden hash 按新实现两次实跑一致；退化实现令四处同步回归断言失败、修复后通过（测试内反例 + 元断言防退化，或 A-B 对照输出，`CODEBUDDY.md §5` 形态① / ②）

#### Scenario: 反向验证形态①与跨平台不冒称（R12.4 / Q9 / Q12）

- **WHEN** 复核隔离回归的反向验证形态与跨平台确定性口径
- **THEN** 仅沿用 ADR 0002 复核记录既有验证范围，macOS / ARM64 / 其它 rustc 版本仍如实标注待验证、不声称全平台达成或有新验证；CI 双平台门禁与真窗口人工验收一律「待人工 / 待 VM」、不标通过（ADR 0002 / `CODEBUDDY.md §10`）

### Requirement: 只读派生联机两端与回放一致

> 本条标题为 P8.5e 历史口径，自 2026-12-18 拍板起被 **supersede**；实际契约以本条正文为准，标题保留以匹配既有主 spec 的 MODIFIED 合并（不追溯改写历史主 spec 文字）。

迷雾网格 SHALL 为权威状态分槽结算：联机两端各自按同一命令序列与冻结整数输入推进得到同一分槽权威网格、逐帧 checksum 比的是**含迷雾权威态**的状态哈希，MUST NOT 在 `CommandBatch` 中传输迷雾状态 / 游戏状态（R12.2 / R12.4 / ADR 0005 §4）。回放 SHALL 从快照 / 录像重建同一权威状态序列并按帧继续，迷雾进快照、恢复后从 N+1 继续、不重复累积（R10.5 / R12.4 / ADR 0002 §7）。

#### Scenario: 两端各自派生且只传命令（R12.2 / R12.4 / ADR 0005 §4）

- **WHEN** 一端逐帧推进、另一端一次推进 8 帧、两端共推进相同整数帧数并注入同一命令脚本
- **THEN** 两端逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节逐条一致、`first_difference()` 为 `None`，线格式只传玩家输入命令、不含任何 fog / visibility 字段（R12.2 / R12.4 / ADR 0002 §2-3 / ADR 0005 §4）；各视角的已探索层本就不同、按 `PlayerId` 分槽且进权威态，不是 desync

#### Scenario: 回放逐帧重建同一迷雾（R12.4 / ADR 0002 §7）

- **WHEN** 把一局存为快照 / 录像、销毁实例、恢复并从帧 N+1 逐帧推进，与原局同视角迷雾比对
- **THEN** 恢复后的分槽权威网格与原实例逐帧哈希一致、重放不重复累积已探索层、回放按同一权威状态序列得到同一三态网格（R10.5 / R12.4 / ADR 0002 §7）；重连 / 中途加入 / 变速 / 多视角观战（R12.3 / R12.5 `[待核]`）的契约不臆造、回到人拍板

### Requirement: 只读视图扩展边界与内核零 diff

> 本条标题为 P8.5e 历史口径，自 2026-12-18 拍板起被 **supersede**；实际契约以本条正文为准，标题保留以匹配既有主 spec 的 MODIFIED 合并。

本 change SHALL 在 `w3-core` 内新增迷雾分槽权威状态与只读投影，但不扩展 `WorldView` / `EntityView` 权威视图字段、不新增 `sight_radius` / `is_flying` 等运行时权威字段；视野半径 / 昼夜时长 / 格子分辨率仍为合成原创编译期整数 `[待核]` 常量、MUST NOT 冻结进 `FrozenDefinitions` 或写进仓库提交物（R10.1 / R10.5 / ADR 0001 / ADR 0004 / §14）。`EntityView` 无 `def_id` 是既有已知限制，MUST NOT 借本 change 静默塞进权威状态（R13.6）。

#### Scenario: 不扩展视图且内核零 diff（R10.5 / R13.6 / ADR 0002 §5）

- **WHEN** 校验迷雾权威态对 `WorldView` / `EntityView` / `w3-core` 结构的全部改动
- **THEN** `WorldView` 字段仍仅 `tick` / `rng` / `entities`、`EntityView` 九字段不变，迷雾分槽网格以独立顶层权威字段 + owned 只读投影提供、无表现层反写路径（R10.5 / R13.6 / ADR 0002 §5）；派生所需位置 / 归属 / 存活 / 帧号全在既有只读视图内且已受现有状态哈希保护

#### Scenario: 扩展视图或进内核触发重走规格门（R10.5 / ADR 0002 §5 / Q1）

- **WHEN** 复核视野常量来源与触及权威状态的范围项
- **THEN** 半径 / 时长 / 分辨率常量为合成 `[待核]` 且零资产 / 零 MPQ 派生，若与本机导出不符一律标 `[待核]` 并回到人拍板、不静默改规则；R3.5 / R5.5 / R11.3 等待拍板项 MUST NOT 静默纳入（R10.1 / ADR 0001 / ADR 0004 / §14）
