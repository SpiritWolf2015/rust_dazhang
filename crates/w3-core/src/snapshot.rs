//! 帧边界处已完成提交的完整、带版本的对局状态。
//!
//! 快照是第 N 帧提交完成后的状态，恢复后从第 N+1 帧继续。包含随机流、
//! 下一 ID 计数器、已接收但尚未执行的命令、全部单位订单与寻路状态、
//! 动态占地与群体规划进度。行为由 ID 与显式数据重建，绝不来自闭包、
//! 任务或活动对象。静态地图不嵌入快照，只记录其身份用于恢复校验。
//!
//! v3 由 P5 引入：在 v2 基础上追加冻结内容定义、内容哈希头与全部玩法
//! 运行态。未发布过其它 v3 快照，恢复时 `world_identity` / `defs_hash` /
//! `content_hash` 校验会拒绝编码不一致或被篡改的状态，不提供跨版本迁移。
//!
//! v4 由 P8.5a 引入：追加英雄复活三组权威状态（死亡登记 / 复活队列 /
//! 费用登记），并同步 `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 4。旧 v3
//! 快照因版本不匹配被明确拒绝（`SnapshotError::UnsupportedVersion`），
//! 不提供跨版本迁移（ADR 0002 §7）。
//!
//! v5 由 P8.5b 引入：追加主城升级三组权威状态（等级 / 升级队列 /
//! 费用登记），并同步 `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 5。旧 v4
//! 及更早快照按版本不匹配明确拒绝，不提供跨版本迁移（ADR 0002 §7 / Q1）。
//!
//! v6 由 P8.5c 引入：追加野怪 / 营地 / 中立归属 / leash / home 状态机 /
//! 掉落事实 / 地面物品 / 物品实例 / 击杀收益登记 / 确定性随机码消费序列
//! 等权威状态，并同步 `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 6。旧 v5
//! 及更早快照按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝，
//! 不提供跨版本迁移（ADR 0002 §7 / Q4）。
//!
//! v7 由 P8.5d 引入：追加顶层权威状态 `item_shop`（六格定长实例背包 /
//! 复活死亡背包 / 拾取购买使用丢弃移交售卖事实 / 商店库存与刷新计数 /
//! 回城传送施法帧目标中断次数 / 确定性随机码消费序列 / 购买事务扣费登记），
//! 并把 `ItemInstanceState` 扩展出 `holder` / `slot`；商店 / 道具 / 回城
//! 冻结定义段进入 `defs_hash` / `content_hash` 快照头部。同步
//! `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 7。旧 v6 及更早快照按
//! `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本
//! 迁移（ADR 0002 §7 / Q4）。
//!
//! v8 由 P9（Q2 / Q3 / Q4 / Q5' 已拍板）引入：追加顶层权威状态
//! `faction_mechanics`（9 类族特色机制 + Q4 全量机制的确定性运行态，
//! 全落 `BTreeMap` / `BTreeSet`、按稳定 `EntityId` 顺序遍历），四处同步
//! 进 FNV-1a 状态哈希 / 本快照顶层字段 / `first_difference()` /
//! `restore_snapshot`；族特色机制冻结常量段与回血条件定义层类别登记
//! 经 `compute_defs_hash` 进入 `defs_hash` / `content_hash` 快照头部。
//! 迷雾 / 视野可见性当时 MUST 表现层只读派生、MUST NOT 进本快照
//! （R10.5 / §0.3 T3 / Q2'、对照差异 D1 明确不借鉴）；该口径已被
//! 2026-12-18「对齐上游权威化迷雾」拍板 supersede，v23 起迷雾改为
//! `fog_of_war` 分槽权威态进本快照（见下文 v23 段），本行按先例保留
//! 作历史沿革叙述、不作为当前契约。同步
//! `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 8。旧 v7 及更早快照按
//! `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本
//! 迁移、不静默兼容（ADR 0002 §7 / Q3 / Q5'）。
//!
//! v9 由 P11（Q3 / Q4 / Q5 已拍板）引入：在 `Snapshot.gameplay` 内追加
//! `AbilitySystemState` 技能权威运行态（zone / 召唤 / 光环受益集 /
//! 被动 proc / 变身 / buff 分类 / 链接 / `rng_draws` 与进行中施法），
//! 全部落 `BTreeMap` / `BTreeSet` 稳定序，经 `WorldGameplayState::hash`
//! / `first_difference()` 与 `Snapshot.gameplay` 克隆恢复四处同步；
//! 技能清单 / 行为目录 / buff 分类 / 冻结常量经 `compute_defs_hash`
//! 进入 `defs_hash` / `content_hash` 快照头部，与运行态严格区分。
//! 同步 `SNAPSHOT_VERSION` 与 `SIM_VERSION` 到 9。旧 v8 及更早快照按
//! `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本
//! 迁移（ADR 0002 §7）。
//!
//! v10 由 P18（Q1 / Q2 / Q3 已拍板）引入：新增顶层权威状态
//! `melee_mechanisms`（三类经验机制结算 / 经验阈值分档 / 克制矩阵查表
//! 产出 / 买活 / 回购 / leash 归巢计数，全落 `BTreeMap` 稳定序），
//! 四处同步进 FNV-1a 状态哈希 / 本快照顶层字段 / `first_difference()` /
//! `restore_snapshot`；`BuybackHero` 为唯一新增玩法命令变体。p18 当时机制
//! 常量属编译期合成占位层、不编入 `compute_defs_hash()`；后续「真值注入」
//! 改动把它们变成 `FrozenDefinitions.melee_mechanisms` 可注入定义层内容
//! （注入优先、`SYNTHETIC_*` 仅作 fallback），经 `compute_defs_hash` 进
//! `defs_hash` / `content_hash` 快照头部，但**不新增权威运行态字段**、
//! 不改快照结构、不 bump `SNAPSHOT_VERSION`。同步 `SNAPSHOT_VERSION` 与
//! `SIM_VERSION` 到 10（p18 历史记录，沿用不改），
//! 旧 v9 及更早快照 / 回放按 `UnsupportedVersion` /
//! `SimVersionMismatch` 明确拒绝、不提供跨版本迁移（ADR 0002 §7 / D3）。
//!
//! P13 apply 批次 2 曾保持 `SNAPSHOT_VERSION` / `SIM_VERSION` 仍为 10，
//! 追加顶层权威运行态 `ability_roster`，并要求其与
//! `Snapshot.gameplay.ability_roster` 镜像一致；恢复时镜像不一致按
//! `SnapshotError::AbilityRosterMismatch` 明确拒绝。字段经
//! `WorldGameplayState::hash` / `first_difference` 与四处同步进入状态哈希、
//! 快照、差异诊断和恢复（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
//!
//! v11 由 P13 apply 批次 3 引入：把 `SNAPSHOT_VERSION` / `SIM_VERSION`
//! bump 10→11，按 v11 新实现重取 golden hash，不沿用 v10 基线；旧 v10
//! 及更早快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确
//! 拒绝，不提供跨版本迁移、不静默降级（ADR 0002 §7）。本批只改版本标签
//! 与拒绝守卫 / 测试，不动新增权威状态字段集合；`PROTOCOL_VERSION` 与
//! 上层协议仍留后续批次同步。清单逐项 SLK 人工核对尚未执行、实际条目数
//! 未核实，MUST NOT 冒充已核对完成，也不声称双平台 / 全平台确定性有新结论。
//!
//! v12 由 P19 三命令变体引入：`CommandKind` 新增 `HoldPosition` /
//! `Patrol` / `AttackMove`，`Order` / `OrderRecord` 同步新增 4 个订单变体
//! （含交战态与巡逻往返 `leg`），`SNAPSHOT_VERSION` / `SIM_VERSION` /
//! `PROTOCOL_VERSION` 11→12 全套同步。旧 v11 及更早快照 / 回放 / 网络包
//! 按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch`
//! 明确拒绝，不提供跨版本迁移、不静默降级（ADR 0002 §7 / ADR 0005 §3）。
//! golden hash 按 v12 实现如实重取，不沿用 v11 基线、不声称双平台比对完成。

use crate::ability_deep_predicate_helpers::DeepPredicateRuntimeState;
use crate::ability_effect::EffectCompositionState;
use crate::ability_runtime::AbilityRosterRuntimeState;
use crate::ability_wave_budget_reentry::WaveFrontRuntimeState;
use crate::command::Command;
use crate::creep::CreepCampState;
use crate::faction_mechanics::FactionMechanicsState;
use crate::fog_of_war::FogOfWarState;
use crate::gameplay::{
    DefId, FrozenDefinitions, HeroReviveState, TownHallUpgradeState, UnitGameplayState,
    WorldGameplayState,
};
use crate::item_shop::ItemShopState;
use crate::melee_mechanisms::MeleeMechanismsState;
use crate::order_behavior::OrderBehaviorRuntimeState;
use crate::static_placement::StaticPlacementDerivation;

// v14 由块三十（R5.3 克制矩阵维度 7×8 + 完整按 DefId）引入：`Spawn`
// 命令面新增 `unit_def`、`UnitState` 新增权威运行态 `def_id`，类型码改由
// 定义层 `unit_type_codes` 表按 `DefId` 查得、未命中回落稳定派生（码 0..3）。
// `PositionRecord` 新增 `def_id`，四处同步进状态哈希 / 快照 /
// `first_difference()` / `restore_snapshot`；三版本号 13→14 全套同步，
// 旧 v13 及更早快照 / 回放 / 网络包明确拒绝、不提供跨版本迁移
//（ADR 0002 §6-8 / ADR 0005 §3 / R5.3 / §15 拍板行）。
// v15 由块三十二（R6.4 属性书永久加成）引入：`StatMods` 新增
// `bonus_str` / `bonus_agi` / `bonus_int` 三个权威运行态字段，
// `UnitGameplayState` 内联进 `PositionRecord.gameplay`，四处同步进
// 状态哈希 / 快照 / `first_difference()` / `restore_snapshot`；
// `ItemShopDefinitions` 新增 `tome_bonuses` 冻结定义表并进 `defs_hash`。
// 三版本号 14→15 全套同步，旧 v14 及更早快照 / 回放 / 网络包明确
// 拒绝、不提供跨版本迁移（ADR 0002 §6-8 / ADR 0005 §3 / R6.4）。
// v16 由块三十三（R6.4 攻速承接）引入：`UnitGameplayState` 新增
// `attack_cooldown_frames` 权威运行态字段（默认 0），四处同步进
// 状态哈希（本类型 `hash` 显式 `write_u32`）/ 快照（内联
// `PositionRecord.gameplay`）/ `first_difference()`（derive）/
// `restore_snapshot`；`CombatConstants` 新增攻速双常量并进
// `defs_hash`。三版本号 15→16 全套同步，旧 v15 及更早快照 /
// 回放 / 网络包明确拒绝、不提供跨版本迁移（ADR 0002 §6-8 /
// ADR 0005 §3 / R6.4）。默认 `base == 0` 时门控短路、既有逐帧
// 结算逐字节不变。
// v17 由块三十六（道具属性修正回退）引入：`ItemInstanceState` 新增
// `applied_damage_mod` / `applied_hp_mod` 两个权威运行态账本字段，
// `CreepCampState::hash` 逐实例显式编码、`first_difference()` 增
// `creep_item_applied_mods` 独立诊断名，快照按整体 `creep_camps`
// clone 自动覆盖、`restore_snapshot` 同；`Settlement` 新增
// `revert_stat_mod` 对称入口。三版本号 16→17 全套同步，旧 v16 及
// 更早快照 / 回放 / 网络包明确拒绝、不提供跨版本迁移（ADR 0002
// §6-8 / ADR 0005 §3 / R7）。本块 proto 线格式一字不动、仅联动 bump。
// v18 由 P25（联机席位与单位归属）引入：`AiState.enabled` 全局 bool 改为
// `AiState.target: Option<PlayerId>`（零或一个目标）；`SetAi` 的目标取外层
// `GameplayCommand.player_id`，`run_ai` 只按稳定实体序筛选目标席空闲实体，
// 保留决策周期 / 日程与一次主随机流。目标存在性及值、日程与待处理状态
// 四处同步进 FNV-1a 状态哈希（`WorldGameplayState::hash` / 显式 Option tag）、
// 本快照（`Snapshot.gameplay.ai` 整体 clone）、`restore_snapshot` 同与
// `first_difference()`（`AiState::first_difference` 独立诊断名）；不新增
// 多席权威表、不改帧阶段 / 整数帧 / 排序键 / proto 线字段。
// `SNAPSHOT_VERSION` 与 `SIM_VERSION` 17→18 同步，旧 v17 及更早快照按
// `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本
// 迁移（ADR 0002 §6-8 / R12.4 / R12.7 / D5）。
// 2027-01-01 按 §14 第 2 条就地更新（依据：伞 change
// `referee-dual-ai-full-completion-milestone` 子 change 2
// `ai-multi-target-authority` 用户拍板「房主裁判 + 2 个令人发狂 AI 电脑对战」）：
// 上段 v18「零或一个目标 / 不新增多席权威表」自 v30 起由
// `AiState.targets: BTreeSet<PlayerId>` 有序容器取代，日程与待处理状态
// 仍复用既有四字段语义、不并列第二套启用真值；v18 段作为历史沿革保留。
// v19 由 p26（真数据 Melee 启动的静态摆放身份派生）引入：新增权威派生
// 状态 `static_placement`（派生身份 + 稳定 `EntityId` 生成顺序），派生
// 实体经既有 `UnitState` / `PositionRecord` 落地，四处同步进 FNV-1a
// 状态哈希 / 本快照顶层字段 / `first_difference()` / `restore_snapshot`；
// 恢复按冻结身份重算期望派生状态，不符以
// `SnapshotError::DerivedPlacementMismatch` 明确拒绝、不静默回退。
// `SNAPSHOT_VERSION` 与 `SIM_VERSION` 18→19 同步，旧 v18 及更早快照按
// `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本
// 迁移（ADR 0002 §6-8 / R12.4 / R12.7 / D1 / D2）。
// v22 由 M2（订单 / 行为逐帧状态机 + 碰撞 / 寻路玩家分槽）引入：新增
// 顶层权威状态 `order_behavior`（逐实体相位 / 当前行为 / 队列长度与
// 按 `PlayerId` 分槽的规划工作量 / 提交数 / 占地增删计数），四处同步进
// FNV-1a 状态哈希 / 本快照顶层字段 / `first_difference()` /
// `restore_snapshot`；相位按 `ORDER_SKELETON_PHASES` 固定序列逐帧迁移，
// 槽位顺序稳定、每槽固定工作量，既有 `pathfinding` 三条契约不变。
// `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 21→22 全套
// 同步，旧 v21 及更早快照 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移、
// 不静默降级；回放靠 `REPLAY_VERSION=3` 头部身份哈希校验，MUST NOT
// 声称按 sim 版本拒绝（ADR 0002 §6-8 / ADR 0005 §3 / D1 / D3）。golden hash 按
// v22 实现如实重取，不沿用 v21 基线。
// v23 由 M3（四族完整化 + 迷雾权威化）引入：新增顶层权威状态
// `fog_of_war`（按 `PlayerId` 分槽的三态网格 / 当前可见集合 / 已探索层），
// 四处同步进 FNV-1a 状态哈希 / 本快照顶层字段 / `first_difference()` /
// `restore_snapshot()`；每帧固定工作量、稳定 `EntityId` 序结算降级 /
// 揭示 / 单调累积，昼夜半径只取既有权威 `DayNightClock` 相位。表现层
// 只经 owned 只读投影消费、MUST NOT 另立第二套网格或反写权威状态
// （R10.5 / §0.3 T3 / 2026-12-18 拍板 / D1 / D4）。网格边长 / 格跨度 /
// 视野半径仍是合成原创编译期整数 `[待核]` 常量，MUST NOT 进
// `compute_defs_hash` / `defs_hash` / `content_hash` 快照头部
// （ADR 0001 / ADR 0004 / §14）。
// `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 22→23 全套
// 同步，旧 v22 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移、
// 不静默降级；回放仍靠 `REPLAY_VERSION=3` 头部身份哈希校验，MUST NOT
// 声称按 sim 版本拒绝（ADR 0002 §6-8 / ADR 0005 §3）。golden hash 按
// v23 实现连跑两次如实重取，不沿用 v22 基线。
// v24 由 M4（能力 / 效果层全量）引入：新增顶层权威状态 `ability_effect`
// （按 `(EntityId, DefId)` 稳定键序的效果组合身份 / 分派计数 / 升级链快照
// 与 R5 真值消费后的伤害），四处同步进 FNV-1a 状态哈希 / 本快照顶层字段 /
// `first_difference()` / `restore_snapshot()`；由唯一状态所有者在既有
// `apply_ability_effects()` 效果链按稳定效果码序与稳定 `EntityId` 序结算，
// 不改帧阶段 / 命令排序键 / `CommandKind` 变体，不扩展 `WorldView` /
// `EntityView`（R5 / R6 / R7.6 / ADR 0002 §2-3、§6-8）。真值仍运行时读
// 玩家本机合法导出表、不入库、不冻结进权威定义（ADR 0001 / 0004 / §14）。
// `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 23→24 全套同步，
// 旧 v23 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；
// golden hash 按 v24 实现连跑两次如实重取，不沿用 v23 基线。
// v25 由 C24（`ability-cast-context-actions`）引入：承接最后 11 个固有
// 盲区 code 的逐 code 分派形状与施法 `ctx` 三字段，新增整数帧权威时效
// 运行态 `CastActionRuntimeState` 挂 `Snapshot.gameplay` 内，进
// `compute_state_hash` / 本快照 / `first_difference()` / `restore_snapshot`
// 四处同步；`w3net.proto` 一字不动、无新增 message / proto 变体 / tag。
// `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 24→25 全套同步，
// 旧 v24 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；
// golden hash 按 v25 实现连跑两次如实重取，不沿用 v24 基线。
// v26 由 C25（`ability-aura-deep-effects`）引入：承接 C23 只做了静态
// 形状的 14 个 `AURA_BUFFS` 光环深层语义，新增权威运行态字段
// `BuffInstance.undispellable` / `refresh_frames`（整数刷新时钟）、
// `StatMods.aura_deep`（九类派生 stat 账本）、`UnitGameplayState.
// weapon_ranged`（权威武器标记）与 `AuraState.side` / `radius_raw` /
// `duration_frames`（三解 side / Q47.16 raw 半径 / 整数帧时效）。
// 全部进 `compute_state_hash`（`WorldGameplayState::hash` 光环段与
// `UnitGameplayState::hash` Buff / 账本 / 武器段）/ 本快照
// （`Snapshot.gameplay` 与 `PositionRecord.gameplay` 整体克隆）/
// `restore_snapshot` / `first_difference()`（"aura_side" 等独立诊断名
// 与 "units" 稳定诊断名）四处同步（ADR 0002 §6-8 / `CODEBUDDY.md §5`）；
// `compute_defs_hash` 布局与内容身份不变、编译期静态表按 C9 先例不进
// `compute_defs_hash`、无新增 proto 变体 / tag / `EffectKind` 码。
// `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 25→26 全套
// 同步，旧 v25 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；
// golden hash 按 v26 实现连跑两次如实重取，不沿用 v25 基线。
// v27 由 C26（`ability-wave-budget-reentry`）引入：承接 `CastContext.wave`
// 预算重入与 `WaveImpact` 对象展开，新增顶层权威运行态 `wave_fronts`
// （单一权威波前对象含几何 `ox,oy,dirX,dirY,travelled,dist,halfWidth,margin`、
// 额度与身份 `speed,budget,cap,per_body,hit,code,rank,abilityId,casterId`、
// 重入态 `casting_saved,cast_target` + `next_id` / `casting`），全为 Q47.16
// 整数与稳定 `EntityId` 有序集合；四处同步进 `compute_state_hash`
// （`WaveFrontRuntimeState::hash` 显式小端编码）/ 本快照顶层字段 /
// `first_difference()`（"wave_fronts" 等独立诊断名）/ `restore_snapshot`
// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。波前结算按 30 Hz 整数帧步长、
// 按到达序逐个消费剩余额度、跨 body 累计不跨波重置、耗尽后仍跑到
// `dist` 仅伤害为 0；均摊侧复用既有 `WaveField` / `settled_wave_amount()`
// 不重复登记为「新覆盖」。`compute_defs_hash` 布局与内容身份不变、
// 编译期静态表按 C9 先例不进 `compute_defs_hash`、无新增 proto 变体 /
// tag / `EffectKind` 码。`SNAPSHOT_VERSION` / `SIM_VERSION` /
// `PROTOCOL_VERSION` 26→27 全套同步，旧 v26 及更早快照 / 回放 / 网络包
// 按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch`
// 明确拒绝、不提供跨版本迁移；golden hash 按 v27 实现连跑两次如实
// 重取，不沿用 v26 基线。本批属已知限制收口、不是新增 code 承接。
// v28 由 C27（`ability-deep-predicate-helpers`）引入：承接 `getUnit`
// 稳定 id 查表、`hostile` 三段有向联盟矩阵裁决、`lv` / `d()` /
// `requiredHeroLevel` 等级读形与 1-based 越界钳制，新增顶层权威运行态
// `deep_predicates`（逐条记录 `code,caster,target,rank,data_slot`、
// Q47.16 金额、等级门、`hostile` 结论与命中段、KIND / ALLEGIANCE
// 分层结论 + `next_id`），全为整数与稳定 `EntityId` 序 `BTreeMap`；
// 四处同步进 `compute_state_hash`（`DeepPredicateRuntimeState::hash`
// 显式小端编码）/ 本快照顶层字段 / `first_difference()`
// （"deep_predicate_records" 等独立诊断名）/ `restore_snapshot`
// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。编译期静态表按 C9 先例
// 不进 `compute_defs_hash`、布局与内容身份不变、无新增 proto 变体 /
// tag / `EffectKind` 码；`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code
// 与 `SpellApiAction` 37 变体逐字保留。`SNAPSHOT_VERSION` /
// `SIM_VERSION` / `PROTOCOL_VERSION` 27→28 全套同步，旧 v27 及更早
// 快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本
// 迁移；golden hash 按 v28 实现连跑两次如实重取，不沿用 v27 基线。
// 本批属已知限制收口、不是新增 code 承接。
// v29 由 C28（`ability-predicate-runtime-wiring`）引入：把运行链的
// 中性夹具换成权威真值——`AllianceMatrix` 升为权威运行态（grants +
// written 位图、`player_passive()` 的 `Option<bool>` 二分、seed 在脚本
// 之前由冻结席位段与权威 owner 稳定序注入），并让 `cast.hero_level`
// 在固定帧阶段唯一执行器 `settle_deep_predicate()` 内经
// `check_level_gate()` 被 `required_hero_level()` / `learn_allowed()` /
// `downgrade_level()` 真实读取、门不通过登记英文 `reason=` 显式失败。
// 新增 / 修改权威字段（联盟矩阵 grants / written、等级门裁决 / 失败登记 /
// 下一 ID）随 `DeepPredicateRuntimeState` 进四处同步：`compute_state_hash`
// （`hash()` 显式小端编码）/ 本快照顶层字段 `deep_predicates` /
// `first_difference()`（"deep_predicate_alliance_grants" 等独立诊断名）/
// `restore_snapshot`（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
// 编译期静态表按 C9 先例不进 `compute_defs_hash`、布局与内容身份不变、
// 无新增 proto 变体 / tag / `EffectKind` 码；244 条 / 188 code 与
// 37 变体逐字保留。`SNAPSHOT_VERSION` / `SIM_VERSION` /
// `PROTOCOL_VERSION` 28→29 全套同步，旧 v28 及更早快照 / 回放 / 网络包
// 按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch`
// 明确拒绝、不提供跨版本迁移；golden hash 按 v29 实现连跑两次如实重取。
// 本批属已知限制收口、不是新增 code 承接。
// v30 由子 change 2（`ai-multi-target-authority`）与 8
//（`referee-dual-ai-determinism`）引入，2027-01-01 拍板「房主裁判 + 2 个
// 令人发狂 AI 电脑对战」：`AiState.target: Option<PlayerId>` 改为
// `AiState.targets: BTreeSet<PlayerId>`（零 / 一 / 两个有序目标），
// `SetAi` 按席插入 / 移除、`run_ai` 按稳定席位序让每个目标各自走既有
// JASS / `ai_decision_pass` / 中性 `Gather` / `run_ai_casting` 接缝，
// 共享日程只推进一次、不新增第二套启用真值 / 随机流 / 帧阶段。
// 四处同步：`WorldGameplayState::hash` 改为显式长度 + `BTreeSet` 稳定
// 席位序编码（取代 v18 的 Option tag）/ 本快照 `Snapshot.gameplay.ai`
// 整体 clone / `restore_snapshot()` 整体恢复 / `first_difference()`
// （`ai_targets` 独立诊断名，漏接第二目标 MUST 验红）。
// `SNAPSHOT_VERSION` / `SIM_VERSION` 29→30 与 `PROTOCOL_VERSION` 29→30
// 全套同步，旧 v29 及更早快照 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移；
// golden hash 按 v30 实现连跑两次如实重取，不沿用 v29 基线
//（ADR 0002 §6-8 / ADR 0005 §3 / R12.4 / R12.7 / CODEBUDDY.md §5）。
// v31 由子 change `ai-build-placement-authority` 引入：新增唯一玩法命令
// 变体 `GameplayCommandKind::Build`（kind 码 43，只带意图与整数格坐标）
// 与 `WorldGameplayState.building_placements` 权威运行态（施工占位按
// 目标格稳定键序的 `BTreeMap`、已完工占地按稳定键序 `BTreeSet`）。
// 四处同步：`WorldGameplayState::hash` 显式小端编码进 FNV-1a 链 /
// 本快照 `Snapshot.gameplay` 整体 clone / `restore_snapshot()` 整体恢复 /
// `first_difference()` 的 `building_placements` 与
// `building_occupied_cells` 独立诊断名。`Train { is_building: true }`
// 与新增 `Build` 共用同一施工占位与指定格坐标口径，建筑未完工不产兵；
// 施工推进挂在既有阶段 8 末尾，不新增帧阶段 / 独立随机源 / 排序键。
// `SNAPSHOT_VERSION` / `SIM_VERSION` 30→31 与 `PROTOCOL_VERSION` 30→31
// 全套同步，旧 v30 及更早快照 / 回放 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝，不提供跨版本迁移、
// 不静默降级；golden hash 与分层哈希链基线按 v31 新实现连跑两次实跑
// 重取，不沿用 v30 基线（ADR 0002 §6-8 / ADR 0005 §3 / `CODEBUDDY.md §5`）。
// v32 由子 change `ai-harvest-lumber` 引入：新增唯一玩法命令变体
// `GameplayCommandKind::HarvestLumber`（kind 码 44，只带工人与资源点
// 意图），资源点类别由冻结定义层 `lumber_resources` 表数据驱动；新增
// `WorldGameplayState.lumber_harvest` 权威运行态（按稳定 `EntityId` 键序
// 的木材工人：资源点 / 携木量 / 剩余整数帧 / 往返相位）。四处同步：
// `WorldGameplayState::hash` → `LumberHarvestState::hash` 显式小端编码 /
// 本快照 `Snapshot.gameplay` 整体 clone / `restore_snapshot()` 整体恢复 /
// `first_difference()` 的独立诊断名。作业推进挂在既有阶段 8 末尾，
// 不新增帧阶段 / 独立随机源 / 排序键；携木返回按冻结真值
// `CombatConstants.gather_lumber_base` 饱和入账 `PlayerEconomy.lumber`。
// `SNAPSHOT_VERSION` / `SIM_VERSION` 31→32 与 `PROTOCOL_VERSION` 31→32
// 全套同步，旧 v31 及更早快照 / 网络包按 `UnsupportedVersion` /
// `SimVersionMismatch` / `VersionMismatch` 明确拒绝，不提供跨版本迁移、
// 不静默降级；golden hash 与分层哈希链基线按 v32 新实现连跑两次实跑
// 重取，不沿用 v31 基线（ADR 0002 §6-8 / ADR 0005 §3 / `CODEBUDDY.md §5`）。
// v33 由子 change `ai-captain-and-waves` 引入：新增
// `WorldGameplayState.captains` 权威运行态（captain 四态机 / 六级
// `pickTarget` ladder 的编组、进攻、撤退；按稳定 `PlayerId` 分槽的
// `BTreeMap` / `BTreeSet`，全整数帧、无浮点秒波次周期）。四处同步：
// `CaptainState::hash` 显式小端编码经 `WorldGameplayState::hash` 接入
// `compute_state_hash()` 的 FNV-1a 链 / 本快照 `Snapshot.gameplay`
// 整体 clone / `restore_snapshot()` 整体恢复 / `first_difference()`
// 的九枚独立诊断名（captain_phases 等）。波浪计数器
// `GameplayCommandKind::SpawnWave` 在 `ai_decision_pass` 的波次 pass
// 被 captain 状态机 + ladder 计划替换，作业推进挂既有阶段 8 末尾、
// 复用 `assign_move` / `chase_target` / `order_attack` 内部接缝，
// 不新增帧阶段 / 独立随机流 / 命令排序键、不新增玩法命令变体、不进
// 联机 `CommandBatch` / 回放字节；`bypassFog` 只作基于 `R10.5`
// 权威迷雾分槽的只读知识门，不反写迷雾权威态、不另立第二套网格。
// `SNAPSHOT_VERSION` / `SIM_VERSION` 32→33 与 `PROTOCOL_VERSION`
// 32→33 全套同步，旧 v32 及更早快照 / 回放 / 网络包按
// `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch`
// 明确拒绝，不提供跨版本迁移、不静默降级；golden hash 与分层哈希链
// 基线按 v33 新实现连跑两次实跑重取，不沿用 v32 基线
// （ADR 0002 §6-8 / ADR 0005 §3 / `CODEBUDDY.md §5` / R12.7 / R10.5）。
// v34 由 change `melee-1-0-openwar3-parity` 第一批（开局经济真值）引入：
// `FrozenDefinitions` 新增可选 `opening_economy` 段（R3.1 开局 500 金 /
// 150 木与 R3.2 维护费三档税率 0% / 30% / 60% 及阈值三行按全局索引
// 0..=2 选行），非空才经 `compute_defs_hash` 末尾 `0xA6` 独立段进入
// `defs_hash` / `content_hash` 快照头；帧零由既有
// `initialize_player_economy()` 投影进已有权威字段
// `PlayerEconomy.gold` / `lumber`（四字段已在 `WorldGameplayState::hash` /
// 本快照 `gameplay.players` / `restore_snapshot` / `first_difference()`
// 四处同步），维护费在唯一 `gather()` 入账路径一次性折减、不重复扣税；
// 不新增每帧权威运行态字段、不改帧阶段 / 命令排序键 / 单 LCG / 30 Hz /
// Q47.16，默认 `None` 逐字节中性。`SNAPSHOT_VERSION` / `SIM_VERSION`
// 33→34 同步 bump，`PROTOCOL_VERSION` 由 net-owner 并行处理；旧 v33 及
// 更早快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、
// 不提供跨版本迁移。golden hash 重取口径：默认中性段不追加任何字节，
// 按 v34 新实现连跑两次 `cargo run -q -p w3-core --example golden_hash`
// 逐字节比对如实记录同值 / 变化，不沿用旧基线冒充已重取
// （ADR 0002 §6-8 / ADR 0004 / `CODEBUDDY.md §5` / R3.1 / R3.2）。
// v35 由 change `melee-1-0-openwar3-parity` 第二批（采集往返权威态）引入：
// `LumberHarvestState.workers` 的 `LumberWorker` 新增 `dropoff`（完工主城 /
// 送回点）、`carried_gold`（携金量）、`is_gold`（资源类别），`LumberPhase`
// 新增 `AtResource` / `ToDropoff` 两相位，`Gather` 与 `HarvestLumber` 共用
// 这一套四相位往返状态机（趋近 → 采集 → 携载送回 → 入账），金矿经
// `MeleeMechanismsState.gold_mine_remaining` 递减、金入账按 R3.2 维护费
// 税率折减、木入账后携木清零、树木按稳定 `EntityId` 序轮转；三新增字段与
// 新相位显式编码经 `LumberHarvestState::hash` → `WorldGameplayState::hash`
// → `compute_state_hash`，随 `Snapshot.gameplay` 整体克隆 / 恢复并经
// `LumberHarvestState::first_difference()` 独立诊断名四处同步；
// `dropoff == EntityId::NONE` 保留 v32 中性兼容路径，默认合成夹具哈希链
// 与字节取值不变。`SNAPSHOT_VERSION` / `SIM_VERSION` 34→35 同步 bump，
// `PROTOCOL_VERSION` 由 net-owner 并行处理；旧 v34 及更早快照 / 回放按
// `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、不提供跨版本迁移。
// golden hash 按 v35 新实现连跑两次 `cargo run -q -p w3-core --example
// golden_hash` 逐字节比对如实记录，不沿用旧基线冒充已重取
// （ADR 0002 §6-8 / ADR 0004 / `CODEBUDDY.md §5` / R1.4 / R3.1 / R3.3）。
pub const SNAPSHOT_VERSION: u32 = 35;
pub const SIM_VERSION: u32 = 35;

/// 订单的快照表示（与权威 `Order` 一一对应）。
///
/// P19 三命令变体（R13.2 / R13.6）：新增 4 个订单记录变体，与
/// `SNAPSHOT_VERSION`（当前 27）定义的快照头部同批生效；旧 v11 快照
/// 因版本不匹配被明确拒绝、不提供跨版本迁移（ADR 0002 §7）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderRecord {
    Idle,
    Stop,
    HoldPosition,
    Move {
        x: i64,
        y: i64,
        group: u32,
    },
    AttackMove {
        x: i64,
        y: i64,
        group: u32,
    },
    AttackMoveEngaged {
        x: i64,
        y: i64,
        group: u32,
        target: u64,
    },
    Patrol {
        x: i64,
        y: i64,
        anchor_x: i64,
        anchor_y: i64,
        group: u32,
        leg: bool,
    },
    Attack {
        target: u64,
    },
}

/// 单个动态占地矩形。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ObstacleRecord {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// 一个进行中的群体规划作业。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GroupPlanRecord {
    pub group: u32,
    pub goal: (i64, i64),
    pub members: Vec<u64>,
    pub slots: Vec<(i64, i64)>,
    pub progress: u32,
}

/// 单个单位在帧边界的完整权威状态（订单、寻路、朝向、战斗与生命）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PositionRecord {
    pub entity: u64,
    /// 单位定义 ID（R5.3 完整按 DefId）：与 `UnitState.def_id` 一一对应，
    /// 进状态哈希 / 快照 / `first_difference()` / `restore_snapshot` 四处同步。
    /// 0 表示未指定、回落稳定派生；非 0 供定义层类型码表按 `DefId` 查表。
    pub def_id: DefId,
    pub x: i64,
    pub y: i64,
    pub facing: i64,
    pub speed: i64,
    pub hp: i64,
    pub max_hp: i64,
    pub owner: u8,
    pub attack_damage: i64,
    pub attack_range: i64,
    pub turn_rate: i64,
    pub alive: bool,
    pub order: OrderRecord,
    pub pending: Vec<OrderRecord>,
    pub goal: Option<(i64, i64)>,
    pub path: Vec<(i64, i64)>,
    pub path_index: u32,
    pub blocked_frames: u32,
    pub group: u32,
    /// 单位玩法运行态（法力 / Buff / 施法 / 冷却 / 英雄 / 背包 / 生产队列）。
    /// C25 整体克隆含 `BuffInstance` 两旗标 / `StatMods.aura_deep`
    /// 九类账本 / `weapon_ranged` 权威武器标记，与 `restore_snapshot`
    /// 对称（ADR 0002 四处同步）。
    pub gameplay: UnitGameplayState,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Snapshot {
    pub version: u32,
    pub sim_version: u32,
    pub seed: u64,
    /// 对局配置的内容身份（P2 既有字段，由 app 层提供）。
    pub content_hash: u64,
    /// 冻结内容定义的内容哈希，恢复时与 `defs` 重新计算的结果比对。
    pub defs_hash: u64,
    pub logic_fps: u32,
    pub tick: u64,
    pub rng: u64,
    pub next_entity_id: u64,
    pub alive_entities: Vec<u64>,
    pub positions: Vec<PositionRecord>,
    pub pending_commands: Vec<Command>,
    pub next_arrival: u64,
    pub next_event_seq: u64,
    /// 静态地图身份，恢复时与实际注入的世界比对（ADR 0004）。
    pub world_identity: u64,
    pub obstacles: Vec<ObstacleRecord>,
    pub group_plans: Vec<GroupPlanRecord>,
    /// 冻结内容定义（恢复时据此重建，不依赖内容层）。
    pub defs: FrozenDefinitions,
    /// 全局玩法运行态（经济 / 胜负 / AI / 光环 / 波次 / 行为注册 /
    /// P11 技能权威运行态 / 玩法命令）。C25 整体克隆含 `AuraState`
    /// 三解 side / Q47.16 raw 半径 / 整数帧时效三字段，与
    /// `restore_snapshot` 对称（ADR 0002 四处同步）。
    /// v32：整体克隆亦含 `lumber_harvest` 的木材工人往返（资源点 /
    /// 携木量 / 剩余整数帧 / 相位）与按 `DefId` 稳定序的拒单计数，
    /// 恢复后从 N+1 继续、不重复入账 `PlayerEconomy.lumber`。
    /// v35：同一次整体克隆亦含金 / 木统一往返新增的 `dropoff`（完工主城 /
    /// 送回点）、`carried_gold`、`is_gold` 与 `AtResource` / `ToDropoff`
    /// 相位，恢复后从 N+1 继续、不重复扣金矿储量或重复入账。
    /// v33：整体克隆亦含 `captains` 的 captain 四态机相位 / ladder 目标 /
    /// 阶梯码 / 编组成员 / 归巢落点 / 剩余整数帧 / 波次与撤退计数，
    /// 恢复后从 N+1 继续不重复出动、不重复迁移相位。
    /// v31：整体克隆同时含 `building_placements` 的施工占位（单位定义 /
    /// 工人 / 归属 / 整数格 / 剩余整数帧）与已完工占地集合，帧 N 提交后
    /// 的完整状态 MUST 含两者，恢复后从 N+1 继续不重复施工 / 不重复占地。
    pub gameplay: WorldGameplayState,
    /// 英雄复活三组权威状态（死亡登记 / 复活队列 / 费用登记，v4 新增）。
    /// 帧 N 提交后的完整状态必须包含它们，恢复后从 N+1 继续不重复复活
    /// （ADR 0002 §7 / R12.4）。
    pub revive: HeroReviveState,
    /// 主城升级三组权威状态（等级 / 升级队列 / 费用登记，v5 新增）。
    /// 帧 N 提交后的完整状态必须包含它们，恢复后从 N+1 继续不残留 /
    /// 不重复升级（ADR 0002 §7 / R12.4）。
    pub town_hall: TownHallUpgradeState,
    /// 野怪营地与掉落全部权威状态（v6 新增，P8.5c / Q1 / D1）。
    /// 帧 N 提交后的完整状态必须包含营地 / 野怪 / 中立归属 / 地面物品 /
    /// 物品实例 / 死亡登记 / 收益登记 / 随机码消费序列，恢复后从 N+1
    /// 继续不重复掉落、不残留上一局状态（ADR 0002 §6-8 / R12.4）。
    pub creep_camps: CreepCampState,
    /// 物品 / 商店 / 回城卷轴全部权威状态（v7 新增，P8.5d / Q4 / D1）。
    /// 帧 N 提交后的完整状态必须包含六格定长实例背包 / 复活死亡背包 /
    /// 拾取购买使用丢弃移交售卖事实 / 商店库存与刷新计数 / 回城传送 /
    /// 随机码消费序列 / 购买扣费登记，恢复后从 N+1 继续不残留 /
    /// 不重复购买或刷新（ADR 0002 §6-8 / R11.5 / R12.4）。
    pub item_shop: ItemShopState,
    /// 族特色机制顶层权威状态（v8 新增，P9 / Q2 / Q4 / D4）。
    /// 帧 N 提交后的完整状态 MUST 包含腐地 / 尸体 / 金矿 / 古树 /
    /// 昼夜相位 / 隐身目标判定 / 月亮井 / 缠绕金矿 / 夜间隐身 +
    /// Q4 全量结算态，全落 `BTreeMap` / `BTreeSet`、稳定 `EntityId`
    /// 顺序，恢复后从 N+1 继续不残留、不重复结算
    /// （ADR 0002 §6-8 / CODEBUDDY.md §5 / Q2 / Q3）。
    /// 迷雾 / 视野网格自 M3 起由独立的 `fog_of_war` 分槽权威字段承接，
    /// MUST NOT 塞进本字段（R10.5 / §0.3 T3）。
    pub faction_mechanics: FactionMechanicsState,
    /// P18 全量 Melee 机制顶层权威运行态（三类经验机制结算 / 经验阈值分档 /
    /// 克制矩阵查表产出 / 买活 / 回购 / leash 归巢计数）。
    /// 帧 N 提交后的完整状态 MUST 含本字段，恢复后从 N+1 继续不残留；
    /// 全落 `BTreeMap` 稳定序、按稳定 `EntityId` 顺序遍历，四处同步进
    /// FNV-1a 状态哈希 / 本快照 / `first_difference()` / `restore_snapshot`
    /// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。机制常量属冻结占位层、
    /// MUST NOT 进本字段 / 哈希 / 快照 / `first_difference()`（D1）。
    pub melee_mechanisms: MeleeMechanismsState,
    /// P13 顺延项全量技能系统顶层权威运行态（技能学习 / 冷却 / 施放记录 /
    /// 分类计数 / 族别计数 / 已登记技能 / 施放序号）。
    /// 本字段与 `Snapshot.gameplay.ability_roster` 是同一状态的镜像；
    /// 帧 N 提交后的完整状态 MUST 同时含两处，恢复时不一致明确拒绝。
    /// 全部落 `BTreeMap` / `BTreeSet` 稳定序，四处同步进 FNV-1a 状态哈希 /
    /// 本快照 / `first_difference()` / `restore_snapshot`（ADR 0002 §6-8）。
    /// 本批未 bump 版本、未重取 golden hash，不声称跨平台确定性有新结论。
    pub ability_roster: AbilityRosterRuntimeState,
    /// 静态摆放派生权威状态（v19 新增，p26 / D1 / D2）。
    /// 帧 N 提交后的完整状态 MUST 含派生身份（绑定 `defs_hash` /
    /// `content_hash` / seed / `world_identity`）与稳定 `EntityId` 生成
    /// 顺序；恢复时按冻结身份重算期望值，不符明确拒绝、不重复派生实体，
    /// 与 `compute_state_hash()` / `first_difference()` 四处同步。
    pub static_placement: StaticPlacementDerivation,
    /// M2 订单 / 行为逐帧状态机与碰撞 / 寻路玩家分槽顶层权威状态（v22）。
    /// 帧 N 提交后的完整状态 MUST 含逐实体相位 / 当前行为 / 队列长度与
    /// 稳定 `PlayerId` 槽位状态；四处同步进 FNV-1a 状态哈希 /
    /// `first_difference()` / `restore_snapshot()`，恢复后从 N+1 继续、
    /// 不重复推进相位或分槽工作量（ADR 0002 §6-8 / D1 / D3）。
    pub order_behavior: OrderBehaviorRuntimeState,
    /// M3 迷雾 / 视野按玩家视角分槽的顶层权威状态（v23 新增，R10.5）。
    /// 帧 N 提交后的完整状态 MUST 含全部槽位的三态网格与当前可见集合；
    /// 四处同步进 FNV-1a 状态哈希 / `first_difference()` /
    /// `restore_snapshot()`，恢复后从 N+1 继续、不重复降级 / 揭示、
    /// 已探索层单调保留（ADR 0002 §6-8 / D1 / D4）。
    pub fog_of_war: FogOfWarState,
    /// M4 效果组合序列 / 技能升级链顶层权威状态（v24 新增，S3 / R5 / R6）。
    /// 帧 N 提交后的完整状态 MUST 含组合身份 / 分派计数 / 升级链快照；
    /// 四处同步进 FNV-1a 状态哈希 / `first_difference()` /
    /// `restore_snapshot()`，恢复后从 N+1 继续、不重复累计分派。
    pub ability_effect: EffectCompositionState,
    /// C26 权威波前运行态顶层字段（v27 新增，`CastContext.wave` 预算重入）。
    /// 帧 N 提交后的完整状态 MUST 含全部波前的 Q47.16 整数几何 / 剩余
    /// 额度 / 稳定 `EntityId` 序去重集合 / 下一波前 ID / 嵌套重入施法态；
    /// 四处同步进 FNV-1a 状态哈希 / `first_difference()` /
    /// `restore_snapshot()`，恢复后从 N+1 继续、不跨波重置预算、
    /// 不重复消费额度（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
    pub wave_fronts: WaveFrontRuntimeState,
    /// C27 深层判据权威运行态顶层字段（v28 新增，`SpellApi` 深层判据
    /// helper 承接）。帧 N 提交后的完整状态 MUST 含全部逐 code 判据
    /// 记录的 Q47.16 金额 / 等级门 / 有向敌我命中段 / KIND 与
    /// ALLEGIANCE 分层结论及下一记录 ID；四处同步进 FNV-1a 状态哈希 /
    /// `first_difference()` / `restore_snapshot()`，恢复后从 N+1 继续、
    /// 不重复登记判据记录（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
    /// C28 / v29：本字段另含 seed-before-script 注入的有向联盟矩阵
    /// （grants + written 稳定键序）与等级门裁决 / 显式失败登记，
    /// 两处同步进上述四处、恢复后逐帧哈希与销毁前一致。
    pub deep_predicates: DeepPredicateRuntimeState,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SnapshotError {
    UnsupportedVersion {
        found: u32,
    },
    SimVersionMismatch {
        found: u32,
        expected: u32,
    },
    ContentMismatch,
    DefsMismatch,
    WorldMismatch,
    /// 顶层技能权威运行态与 `Snapshot.gameplay` 镜像不一致。
    AbilityRosterMismatch,
    /// 派生身份 / 稳定生成顺序与冻结输入重算的期望值不一致（v19）。
    DerivedPlacementMismatch,
    UnknownEntity(u64),
    MissingMotion,
    MalformedGroupPlan,
}
