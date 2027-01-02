---
status: 在写
owner: client-owner
crates: crates/w3-client/ crates/w3-app/
updated: 2027-01-02
---

# 04 开局装配与 LAN 启动

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；业务规则见 `WC3-MELEE-RULES.md`，经典开局上游对照见 `docs/porting/comparison/05-经典开局装配与拾取对照.md`。

## 1. 背景

Melee 开局把起始点、种族、席位、AI 玩家与 LAN 房间装配成一场对局。本篇回答「开局参数如何转成命令、席位身份如何校验、房间如何启动」，覆盖 `melee/` 子模块与 `w3-app/real_melee.rs`；随机种族冻结解析、6 字节槽位描述符与裁判只读启动的增量细目见 [08-随机种族与裁判只读启动.md](08-随机种族与裁判只读启动.md)。

## 2. 结论

`[已核]` `melee/setup.rs` 定义世界常量与实体分类：`WORLD_WIDTH` / `WORLD_HEIGHT` / `CELL_SIZE`、`LOCAL_PLAYER` / `AI_PLAYER`、`EntityKind::model_key`；`melee/defs.rs` 的 `CATEGORY_SLOT_BASE` 与分类常量给命令卡与单位分域（`crates/w3-client/src/melee/setup.rs:25`；`crates/w3-client/src/melee/setup.rs:30`；`crates/w3-client/src/melee/setup.rs:83`；`crates/w3-client/src/melee/defs.rs:136`）。

`[已核]` `melee/lan_start.rs` 是开局命令构造：`melee_start_commands`、`handicap_spawn_hp`、`race_start_ids`、`melee_start_commands_with_races`；`start_locations.rs` 的 `EI_SLOC_EXPORT` / `EI_SLOC_WORLD` / `project_sloc` / `opening_pan` / `start_world` 把起始点折算成权威整数坐标（`crates/w3-client/src/melee/lan_start.rs:241`；`crates/w3-client/src/melee/lan_start.rs:267`；`crates/w3-client/src/melee/lan_start.rs:307`；`crates/w3-client/src/melee/start_locations.rs:23`；`crates/w3-client/src/melee/start_locations.rs:37`）。

`[已核]` 本批开局装配的真值注入与联机呈现帧都只增只读分支、不改开局命令 / 席位校验 / 命令排序：`w3-app::freeze_definitions` 的 builder 链尾部由 `build_truth_categories` 把有真值来源的 `DefId` 登记为 `TownHallTier::T1` 显式中性无门槛、`with_build_options` 只在 `Builds=` 建造菜单非空时追加 `0xA5` 定义层尾段，空表逐字节不变、三版本号 33/33/33 与 golden hash 不 bump；呈现帧侧 `w3-client/src/behavior_evidence.rs` 的 `BehaviorEvidence::observe` 从 `StepDriver::snapshot()` 的同一份 owned 只读快照拷贝派生 `building_complete` / `unit_trained` / `lumber_worker` / `army_attack` 四类英文 `ai_behavior_evidence: kind=...` 结构化日志，去重集合 / 上一帧摘要全是表现层专属数据、MUST NOT 进权威状态 / 哈希 / 快照 / `first_difference()`；`app.rs::render_one` 在 `next_frame` 之后复用该快照调用 `evidence.observe(&snapshot)`，经 `StepDriver` 接缝覆盖本地与联机两条路径（联机即 `apply_frame` 推进后的权威状态），不改 `step()` 次数、不提交命令、不新增权威状态字段（`crates/w3-app/src/inject.rs:839`；`crates/w3-app/src/inject.rs:871`；`crates/w3-app/src/inject.rs:703`；`crates/w3-core/src/snapshot.rs:360-361`；`crates/w3-net/src/packet.rs:173`；`crates/w3-client/src/lib.rs:48`；`crates/w3-client/src/lib.rs:78`；`crates/w3-client/src/behavior_evidence.rs:32`；`crates/w3-client/src/behavior_evidence.rs:35`；`crates/w3-client/src/behavior_evidence.rs:291`；`crates/w3-client/src/behavior_evidence.rs:171`；`crates/w3-client/src/behavior_evidence.rs:204`；`crates/w3-client/src/app.rs:42`；`crates/w3-client/src/app.rs:355`；`crates/w3-client/src/app.rs:414`；`crates/w3-client/src/app.rs:1238`；`crates/w3-client/src/app.rs:1256`）。

`[已核]` `melee-1-0-openwar3-parity` 在 `w3-app/src/real_melee.rs` 增加两条运行时真值注入：`classic_opening_economy()` 把用户 2027-01-02 拍板的 500 金 / 150 木、三档税率 `0/30/60` 与阈值三行 `[(40,70),(50,80),(90,100)]` 按索引 `0` 组装为 `OpeningEconomyDef`，并在 `freeze_classes` builder 链末尾经 `.with_opening_economy(...)` 随 `content_hash` 重算进入对局内容身份（导出表无 `StartingGold` / `StartingLumber` 列，不写进 `PlayerEconomy::default()`，ADR 0004 / R3.1 / R3.2）；`load_command_card_truth` / `inject_real_melee_with_command_card_truth` 从本机导出表派生 `CommandCardTruth`，而该段在 `FrozenDefinitions` 中无对应字段、不进 `defs_hash` / `content_hash` / 状态哈希 / 快照；客户端 `build_truth_command_catalog` 调 `load_command_card_truth` + `load_production_costs` + `CommandCatalog::from_truth`，缺表直接显式报错、不静默回落编译期 `1xx–4xx` 常量表（`crates/w3-app/src/real_melee.rs:33`；`crates/w3-app/src/real_melee.rs:40`；`crates/w3-app/src/real_melee.rs:89`；`crates/w3-app/src/real_melee.rs:116`；`crates/w3-app/src/real_melee.rs:312`；`crates/w3-app/src/real_melee.rs:317`；`crates/w3-client/src/melee/lan_launch.rs:671`；`crates/w3-core/src/gameplay.rs:1174`）。

`[取舍]` `lan_seats.rs` 的 `PLAYABLE_SLOT_COUNT = 12` / `NEUTRAL_OWNER_MIN` / `NEUTRAL_OWNER_MAX` / `PlacementOwner` / `SeatPlan` 与 `lan_launch.rs` 的 `validate_launch_identity` / `room_assembly` / `run_match` 把席位与启动身份做成显式校验，失败返回 `Result`、不静默降级（`crates/w3-client/src/melee/lan_seats.rs:34`；`crates/w3-client/src/melee/lan_seats.rs:54`；`crates/w3-client/src/melee/lan_launch.rs:320`；`crates/w3-client/src/melee/lan_launch.rs:366`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `melee/setup` | 世界常量与实体分类 | `crates/w3-client/src/melee/setup.rs:83` |
| `melee/lan_start` | 开局命令与种族 ID | `crates/w3-client/src/melee/lan_start.rs:342` |
| `melee/start_locations` | 起始点投影与开局平移 | `crates/w3-client/src/melee/start_locations.rs:56` |
| `melee/lan_seats` | 席位与归属计划 | `crates/w3-client/src/melee/lan_seats.rs:65` |
| `melee/lan_launch` | 启动身份校验与房间装配 | `crates/w3-client/src/melee/lan_launch.rs:190` |
| `w3-app/real_melee` | 真实 Melee 注入入口 | `crates/w3-app/src/real_melee.rs:101` |

`[已核]` `OPENING_IDS` 给出四族开局 ID 表，`inject_real_melee` 把真实 Melee 定义注入装配层；`w3-app::freeze_definitions` 把内容层定义冻结成内核定义（`crates/w3-app/src/real_melee.rs:16`；`crates/w3-app/src/real_melee.rs:101`；`crates/w3-app/src/inject.rs:448`）。

## 4. 调用链

`[已核]` 链路为「`validate_launch_identity` 校验启动身份 → `room_assembly` 装配房间 → `SeatPlan` / `PlacementOwner` 分配席位 → `melee_start_commands_with_races` 生成开局命令 → `command.rs` 冻结三键 → `w3-core` 权威状态」；`project_sloc` 把导出的浮点起始点折算成 `SimFixed`（`crates/w3-client/src/melee/lan_launch.rs:320`；`crates/w3-client/src/melee/lan_start.rs:342`；`crates/w3-client/src/melee/start_locations.rs:37`）。

来源锚：`crates/w3-client/src/melee/lan_launch.rs:434`、`crates/w3-app/src/inject.rs:448`

```mermaid
flowchart TD
    LAUNCH[LaunchConfig 启动配置] --> VALID[validate_launch_identity]
    VALID --> ROOM[room_assembly 房间装配]
    ROOM --> SEAT[SeatPlan PlacementOwner 席位]
    SEAT --> RACE[race_start_ids 种族 ID]
    RACE --> CMDS[melee_start_commands_with_races]
    CMDS --> FREEZE[Command::new 冻结三键]
    FREEZE --> CORE[w3-core 权威状态]
    SLOC[EI_SLOC_EXPORT 起始点] --> PROJECT[project_sloc 整数折算]
    PROJECT --> CMDS
```

上图节点对应 `crates/w3-client/src/melee/lan_launch.rs:434` 的对局启动、`crates/w3-app/src/inject.rs:448` 的定义冻结与 `crates/w3-client/src/melee/lan_start.rs:342` 的开局命令，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `VALID` / `ROOM` | 身份校验与房间装配 | `crates/w3-client/src/melee/lan_launch.rs:366` |
| `SEAT` / `RACE` | 席位计划与种族 ID | `crates/w3-client/src/melee/lan_seats.rs:65` |
| `CMDS` / `PROJECT` | 开局命令与起始点折算 | `crates/w3-client/src/melee/lan_start.rs:307` |
| `FREEZE` / `CORE` | 命令冻结与权威状态 | `crates/w3-core/src/command.rs:93` |

真值装配把开局经济注入内核内容身份、把命令卡真值留给表现层只读消费（`crates/w3-app/src/real_melee.rs:116`）。

来源锚：`crates/w3-app/src/real_melee.rs:317`、`crates/w3-client/src/melee/lan_launch.rs:671`

```mermaid
flowchart TD
    EXPORT[本机合法导出表] --> INJECT[inject_real_melee_with_command_card_truth]
    OPENING[classic_opening_economy] --> FREEZE[freeze_classes builder 链]
    INJECT --> FREEZE
    FREEZE --> ECON[with_opening_economy 0xA6 尾段]
    ECON --> IDENTITY[defs_hash content_hash 内容身份]
    INJECT --> TRUTH[CommandCardTruth 表现层只读段]
    TRUTH --> CATALOG[build_truth_command_catalog from_truth]
    IDENTITY --> CORE[w3-core 帧零 PlayerEconomy 投影]
    CATALOG --> HUD[w3-client 命令卡只读视图]
```

上图节点对应 `crates/w3-app/src/real_melee.rs:317` 的开局经济 builder 尾段与 `crates/w3-client/src/melee/lan_launch.rs:671` 的真值目录装配，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `OPENING` / `ECON` | 500 金 / 150 木与三档税率注入 | `crates/w3-app/src/real_melee.rs:89`；`crates/w3-app/src/real_melee.rs:317` |
| `IDENTITY` / `CORE` | 内容身份与帧零权威经济投影 | `crates/w3-core/src/gameplay.rs:1174`；`crates/w3-core/src/sim_match_player_economy.rs:40` |
| `TRUTH` / `CATALOG` | 表现层真值段与命令卡目录 | `crates/w3-app/src/real_melee.rs:40`；`crates/w3-client/src/melee/lan_launch.rs:671`；`crates/w3-client/src/melee/truth_command_card.rs:230` |

## 5. 算法语义

`[已核]` `project_sloc` 把导出坐标 `f64` 投影成 `SimFixed`、`start_world` 给出席位世界坐标、`opening_pan` 是编译期常量开局平移；这些是 ADR 0004「冻结输入」的具体落点（`crates/w3-client/src/melee/start_locations.rs:37`；`crates/w3-client/src/melee/start_locations.rs:56`；`crates/w3-client/src/melee/start_locations.rs:65`）。

`[已核]` `load_command_card_truth` 必需 `Units/UnitData.yaml` / `UnitBalance.yaml` / `UnitAbilities.yaml` / `AbilityData.yaml` 四张表，可选 `Misc/UnitRoles.yaml` 与 `Units/CommandCard.yaml`；当前 16 张必需导出表与 UI 明文 txt 不含 `Buttonpos` / `Hotkey` / `Icon` 实际值列，缺可选表时三项 UI 映射保持显式中性、不臆造格位与热键；`inject_real_melee_with_command_card_truth` 返回的 `Injection` 与 `inject_real_melee` 逐字节一致，仅额外返回表现层只读真值段（`crates/w3-app/src/real_melee.rs:29`；`crates/w3-app/src/real_melee.rs:33`；`crates/w3-app/src/real_melee.rs:60`；`crates/w3-app/src/real_melee.rs:112`；`crates/w3-app/src/real_melee.rs:133`）。

`[取舍]` `handicap_spawn_hp` 把让分百分比折成初始生命，`race_start_ids` 从 `FrozenDefinitions` 取种族起始 ID；开局命令仍走统一 `CommandQueue`，不另立写入通道（`crates/w3-client/src/melee/lan_start.rs:267`；`crates/w3-client/src/melee/lan_start.rs:307`）。

## 6. 局限与已知缺口

`[待核]` 真窗口双端联机 / 回放实证、开局布阵与农民位置的人工验收归人工 / VM、AI 不代签（`crates/w3-client/src/melee/lan_launch.rs:434`）。

`[待核]` 数值真值与键位绑定需本机导出数据或原版客户端核对；本篇不登记倍率（`crates/w3-content/src/definitions.rs:1178`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 世界常量 | `crates/w3-client/src/melee/setup.rs:25` |
| 开局命令 | `crates/w3-client/src/melee/lan_start.rs:241` |
| 起始点投影 | `crates/w3-client/src/melee/start_locations.rs:37` |
| 席位计划 | `crates/w3-client/src/melee/lan_seats.rs:65` |
| 启动身份校验 | `crates/w3-client/src/melee/lan_launch.rs:320` |
| 定义冻结 | `crates/w3-app/src/inject.rs:448` |
| T1 显式中性登记 / `0xA5` builder | `crates/w3-app/src/inject.rs:871`；`crates/w3-app/src/inject.rs:703` |
| 只读观察层模块与四类日志取值 | `crates/w3-client/src/lib.rs:48`；`crates/w3-client/src/behavior_evidence.rs:35`；`crates/w3-client/src/behavior_evidence.rs:171`；`crates/w3-client/src/behavior_evidence.rs:204` |
| `render_one` 联机 / 本地共用接缝 | `crates/w3-client/src/app.rs:1238`；`crates/w3-client/src/app.rs:1256`；`crates/w3-client/src/behavior_evidence.rs:291` |
| `classic_opening_economy` / `with_opening_economy` builder 尾段 | `crates/w3-app/src/real_melee.rs:89`；`crates/w3-app/src/real_melee.rs:317`；`crates/w3-core/src/gameplay.rs:1174` |
| `load_command_card_truth` / `inject_real_melee_with_command_card_truth` | `crates/w3-app/src/real_melee.rs:40`；`crates/w3-app/src/real_melee.rs:116` |
| `build_truth_command_catalog` 真值目录装配 | `crates/w3-client/src/melee/lan_launch.rs:671`；`crates/w3-client/src/melee/truth_command_card.rs:230` |
