# fnv-melee-assembly Specification

## Purpose

定义 FNV 空间可玩 Melee 对局的装配契约：可玩对局 `DefId` 空间由装配层注入的 `FrozenDefinitions` 唯一选定，本机真实导出 SLK 表冻结出的定义与 AI 外部命令源、命令卡、HUD 只读派生同源；`decision-memo.md` C11 的 B 组（Melee 对局可玩链路）单路径 FNV、合成整数段常量 MUST 清零，A 组（回归/诊断夹具白名单）逐条登记豁免且不构成第二条可玩路径；内容身份与快照随定义集合变化且回放逐帧一致。让 1.0 验收线「能打完一局 1v1 Melee」（`WC3-MELEE-RULES.md` §0.1 S1 / R12.7）在真实导出数据驱动的对局上成立，同时守住 ADR 0001 零资产与 ADR 0002 确定性边界。

## Requirements

### Requirement: 对局 DefId 空间由注入定义唯一选定且 B 组可玩链路不得混用

系统 SHALL 为每局可玩对局注入唯一的 FNV 空间 `FrozenDefinitions`；AI 命令源、命令卡 12 格与 HUD 派生 MUST 全部在该集合查表。B 组（Melee 可玩链路）MUST NOT 引用合成整数段常量，混用 MUST 显式检出、不得静默回退默认值；A 组为登记豁免的回归/诊断夹具、不算第二条可玩路径。分类清单与精确判据见 `decision-memo.md` C11 及下列 Scenario（R1.4 / R13.1 / R10.5、`CODEBUDDY.md §5` / ADR 0002 §8 / ADR 0004）。

#### Scenario: FNV 空间装配全链路同源

- **WHEN** 用本机导出的地图目录与 16 张 SLK 表装配一局 FNV 空间对局，并推进若干整数逻辑帧
- **THEN** 对局 `FrozenDefinitions` 的键全部由 `definition_id()` 生成；AI 命令目标、命令卡格位、HUD 选中关联查表键全部落在同一 `FrozenDefinitions` 的键集合内，逐帧 `compute_state_hash()` 与 `first_difference()` 为 `None`，`content_hash` 等于静态地图身份与冻结定义内容哈希的组合（ADR 0002 §6 / R12.4）

#### Scenario: 空间混用被显式拒绝

- **WHEN** 装配层把合成整数段 `DefId` 常量注入一台 FNV 空间对局的命令卡 / AI 脚本目标（人为构造缺陷态）
- **THEN** 装配或命令提交返回明确错误、不产生半初始化对局，且「混用仍全绿」的退化断言 MUST 失败（反向验证，`CODEBUDDY.md §5` 形态① / R13.6）

#### Scenario: B 组可玩链路合成段常量清零、A 组白名单登记

- **WHEN** 对 `crates/w3-client/src/`（含 `super::defs::` / `crate::melee::defs::` 两种形式）与 `crates/w3-client/examples/melee.rs` / `render_probe.rs` 检索 `defs::` / `synthetic_definitions` / `synthetic_world` / `SOLDIER` 等合成段常量，并逐条排除 `*_tests.rs`、`#[cfg(test)]` 内联测试块与 `melee/mod.rs` re-export
- **THEN** B 组生产可玩链路命中数为零、`melee_real.rs` 已删除；A 组四类白名单逐条登记且 `mod.rs` re-export 未被收窄；`playable.rs` 的局部 `fn synthetic_world()` / `fn synthetic_defs()` 登记为窗口冒烟夹具豁免、MUST NOT 写成第二条可玩入口（C11 / D2 / `tasks.md` 4.2 / 4.4）

#### Scenario: 单路径 FNV 装配与多注入定义集合回归一致

- **WHEN** 分别以本机导出表冻结定义与 A 组内联 fixture 的 FNV 定义集合（各自独立的 CPU 装配，不含本机资产读取）注入同一套派生函数
- **THEN** 两次装配都能启动并推进帧，各自 `compute_state_hash()` 稳定、`first_difference()` 为 `None`；`w3-core` 内核确定性基线（determinism 31 passed / golden hash `0xdefcd1bb1abd39b1`）不因客户端定义集合切换而改变（`CODEBUDDY.md §5` / `ADR 0002 §8` / R12.4）

### Requirement: 真实导出对局可打完一局

系统 SHALL 允许 FNV 空间装配的对局在窗口内完成「开局布置 → 采集 → 建造 / 训练 → AI 对手行动 → 摧毁敌方主城 → 胜负结算」闭环；权威逻辑只经 `w3-core` 既有命令面推进，导出数据只经运行时本机路径读取、MUST NOT 入库（`WC3-MELEE-RULES.md` §0.1 S1 / R12.7 / R11.1、ADR 0001）。

#### Scenario: FNV 对局具备确定性 AI 对手与胜负判据

- **WHEN** FNV 空间对局推进若干逻辑帧且未分胜负、AI 席位由外部确定性命令源按帧冻结注入
- **THEN** 对手空闲单位按整数帧周期产生采集行为（`Gather`）、两端可见相同状态变化且逐帧哈希相等；摧毁敌方主城后按既有 `resolve_victory` 产生唯一胜负结果（R11.1 / R12.4 / R12.7 / ADR 0002 §3 §4）

#### Scenario: 真实数据不入库且不改权威状态集合

- **WHEN** 用本机导出表装配 FNV 对局并读取任意只读视图
- **THEN** `git status --short` 无 `local_data/` / MPQ 派生文件被跟踪；`w3-core` 零改动、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 保持 17、golden hash `0xdefcd1bb1abd39b1` 不变（ADR 0001 / ADR 0002 §7 / ADR 0004）

### Requirement: 装配层 R1 可移动性过滤不退化

系统 SHALL 在 FNV 空间装配路径下继续由定义层可移动性数据驱动 `Move` / `Attack` 命令过滤；金矿 / 树木 / 主城 / 建筑等不可移动实体 MUST NOT 出现在生成 `Move` 命令的选中集合结果中，快捷键与右键路径复用同一过滤（R1.4 / R13.6 / `unit-orders` spec）。

#### Scenario: 框选含建筑只生成可移动单位命令

- **WHEN** FNV 空间对局中框选同时含农民与金矿 / 主城，并经键盘 `M` 或右键下达移动
- **THEN** 仅为可移动单位生成 `Move`，落点按稳定 `EntityId` 顺序分配；建筑与资源点不改变位置、不产生命令（R1.4 / R13.6 / ADR 0002 §5）

#### Scenario: 反向验证

- **WHEN** 把过滤改成「类型白名单」或「不做过滤全量放行」（缺陷态）
- **THEN** 「建筑响应 Move」的反例断言 MUST 失败、修复态通过（改坏验红，`CODEBUDDY.md §5` 形态① / R1.4）

### Requirement: 联机对局按真实导出 FNV 冻结定义两端同源装配

联机对局 SHALL 经 `w3_app::inject_map_with_definitions` / `load_export_definitions` 装配，把 `StaticWorld` / `FrozenDefinitions` 与 `injection.content_hash` 注入 `NetSessionDriver` 的冻结定义装配入口（`RtsMatch::create_with_definitions`）；两端 seed / world / defs / 开局命令夹具 MUST 同源，`defs_hash` / `content_hash` 进快照头部校验（R12.4 / R13.1 / ADR 0004 / ADR 0002 §6-8）。

#### Scenario: 同源装配与身份校验（R12.4 / ADR 0004）

- **WHEN** 两端以同一份导出地图与 16 张 SLK 表、相同 seed 装配联机对局
- **THEN** `sim.definitions().content_hash()` 与 `injection.content_hash` 两端相等、`capture_snapshot()` 的 `defs_hash` / `content_hash` 相等；训练 / 命令卡目标 `DefId` 落在当前对局 FNV 键集合内，MUST NOT 混用 `melee::defs::*` 合成整数段常量

#### Scenario: 内容身份不一致显式拒绝（ADR 0004）

- **WHEN** 一端使用不同导出表或不同 seed
- **THEN** 内容身份校验显式失败、不静默继续对局、不产生 desync 掩盖

### Requirement: 可玩入口按真实摆放接线实现已声明的一局闭环

系统 SHALL 让 FNV 空间可玩对局的唯一入口实际接上帧冻结 AI 对手脚本与敌方主城逐帧存活检测，使本 capability 既有「真实导出对局可打完一局」Requirement 在实现上成立；AI 布局 / 敌方主城 / `entity_defs` SHALL 由装配层按真实摆放派生（不硬编码合成开局 ID），不改既有 Requirement 语义（R1.4 / R11.1 / R12.7 / ADR 0002 §3）。

#### Scenario: 已声明契约落到入口实现（R11.1 / R12.7）

- **WHEN** FNV 空间对局经唯一可玩入口装配（接 `MeleeDriver` 帧冻结 AI 脚本与胜负检测）并推进至敌方主城被摧毁
- **THEN** AI 席位产生帧冻结采集 / 训练行为、`resolve_victory` 产生唯一胜负；入口装配不引用合成整数段布局 ID；双实例逐帧哈希一致（ADR 0002）

#### Scenario: 入口不接线时既有闭环契约不成立（反向验证，CODEBUDDY.md §5 形态①）

- **WHEN** 构造缺陷态把入口回退为通用步进客户端、不接 AI 脚本，经同一路径注入「一局可打完」判据
- **THEN** 判据在缺陷态必失败、正式接线态必通过；元断言证明缺陷态无 AI 命令 / 无胜负结算、判据非恒真
