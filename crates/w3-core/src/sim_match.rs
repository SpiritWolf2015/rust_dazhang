//! 权威对局状态的唯一所有者。
//!
//! `RtsMatch` 是唯一写入者；所有公开读取都返回所有权拷贝，
//! 绝不暴露可变的内部集合。`step()` 恰好推进一个逻辑帧，不接受 delta。
//!
//! P2 竖切：订单、寻路、动态占地与群体规划全部由本模块独占，并同时进入
//! 状态哈希、快照与 `first_difference()`（见 ADR 0002 / 0004）。

use std::collections::{BTreeMap, BTreeSet};

use crate::ability_deep_predicate_helpers::DeepPredicateRuntimeState;
use crate::ability_effect::EffectCompositionState;
use crate::ability_runtime::AbilityRosterRuntimeState;
use crate::ability_system::{
    AbilityRngDraw, AbilitySystemState, AbilityTargetKind, AuraBeneficiarySet, BehaviorKind,
    BuffCategory, ChainState, PassiveProcState, PendingAbilityCast, PointTargetState, SummonState,
    TransformState, ZoneState,
};
use crate::ability_wave_budget_reentry::WaveFrontRuntimeState;
use crate::angle::{Angle, slope_speed_scale};
use crate::command::{Command, CommandError, CommandKind, CommandQueue};
use crate::creep::{
    CREEP_RNG_SALT, CampState, CreepCampState, CreepDeathNotice, CreepState, GROUND_ITEM_ID_BASE,
    GroundItemState, ItemInstanceState, KillReward, LeashPhase, NEUTRAL_OWNER, NeutralCategory,
    RngDraw,
};
use crate::entity::{EntityId, EntityStore};
use crate::faction_mechanics::{
    FactionFactKind, FactionMechanicsState, MineKind, MineRecord, RegenCondition, RegenRecord,
};
use crate::faction_neutral::{
    NEUTRAL_BUILDING_ID_BASE, NEUTRAL_INTERACT_RADIUS_RAW, NEUTRAL_TRANSFER_OFFSET_RAW,
    NeutralBuildingState, NeutralService, NeutralSpawnRecord, NeutralTradeRecord,
};
use crate::fixed::{SCALE, SimFixed, isqrt};
use crate::fog_of_war::FogOfWarState;
use crate::frame::{Frame, FrameClock};
use crate::gameplay::{
    AuraState, BehaviorSpec, CastRuntime, DefId, EffectDef, EffectKind, EffectOutcome,
    FrozenDefinitions, GameplayCommand, GameplayCommandError, GameplayCommandKind, HeroDeathRecord,
    HeroReviveState, HeroState, ProductionItem, ReviveCharge, ReviveQueueItem, Settlement,
    TownHallTier, TownHallUpgradeCharge, TownHallUpgradeItem, TownHallUpgradeState,
    UnitGameplayState, VictoryState, Vitals, WaveState, WorldGameplayState, restore_by_percent,
    validate_gameplay_entities,
};
use crate::item_shop::{
    ItemBag, ItemCategory, ItemShopFact, ItemShopFactKind, ItemShopState, PurchaseCharge,
    ShopRefreshDraw, TomeBonus, TownPortalCast, shop_fixture_id,
};
use crate::jass_vm::{
    JASS_TASK_KEY_BASE, JassActionPlan, JassRejection, JassScriptDefinitions, JassVmView,
    JassWorldView, jass_action_to_command, jass_cursor, jass_evaluate_trigger, jass_plan_action,
    jass_record_decision, jass_sequence, jass_task_key, jass_vm_view,
};
use crate::melee_mechanisms::{
    AttackMode, BuybackRecord, LEGACY_TYPE_DERIVE_BASE, MeleeMechanismsState, RepurchaseRecord,
    XpSettlementRecord, scale_damage_by_ratio, synthetic_damage_ratio,
};
use crate::nav::{self, DEFAULT_NODE_BUDGET, DynamicObstacles, GridArea};
use crate::order_behavior::{OrderBehaviorRuntimeState, SLOT_PLAN_BUDGET};
use crate::snapshot::{
    GroupPlanRecord, ObstacleRecord, OrderRecord, PositionRecord, SIM_VERSION, SNAPSHOT_VERSION,
    Snapshot, SnapshotError,
};
use crate::state_hash::StateHasher;
use crate::static_placement::{StaticPlacement, StaticPlacementDerivation};
use crate::world::{GridCell, StaticWorld};

/// 每帧群体规划推进的槽位预算（固定工作量，见 `pathfinding` spec）。
const PLAN_BUDGET: usize = 64;
/// 连续拥堵判失败的帧数（30 Hz 下 3 秒）。
const CONGESTION_TIMEOUT_FRAMES: u32 = 90;
/// 每单位待执行订单上限。
const MAX_PENDING_ORDERS: usize = 64;
/// 出生单位的冻结初始法力（`Spawn` 命令不携带法力，见 P2 内联初值口径）。
const DEFAULT_UNIT_MANA: i64 = 100;
/// 默认每帧转向增量（1/16 圈）。
const DEFAULT_TURN_RATE: i64 = 1 << 12;
/// 英雄出生等级（合成原创编译期整数常量 `[待核]`）。
const HERO_SPAWN_LEVEL: u32 = 1;
/// 英雄出生经验（合成原创编译期整数常量 `[待核]`）。
const HERO_SPAWN_XP: i64 = 0;

/// 群体落点的稳定偏移表，按 `EntityId` 排序后依次分配。
const FORMATION_OFFSETS: [(i64, i64); 16] = [
    (0, 0),
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
    (2, 0),
    (0, 2),
    (-2, 0),
    (0, -2),
    (2, 2),
    (-2, 2),
    (2, -2),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatchConfig {
    pub seed: u64,
    pub logic_fps: u32,
    pub content_hash: u64,
}

impl Default for MatchConfig {
    fn default() -> Self {
        Self {
            seed: 1,
            logic_fps: 30,
            content_hash: 0,
        }
    }
}

/// 单个玩家的权威意图。
///
/// P19 三命令变体（R13.2 / R13.6）：`HoldPosition` / `AttackMove` /
/// `AttackMoveEngaged` / `Patrol` 与既有 `Move` / `Stop` 同属订单状态机，
/// 全部经 `hash_order` → `hash_unit` 进 FNV-1a 状态哈希、经
/// `order_record` / `order_from_record` 进 `SNAPSHOT_VERSION`（当前 25）
/// 定义的快照。`AttackMoveEngaged` 把原行军目标与交战目标一并编码进
/// 订单本身，避免新增 `UnitState` 权威字段造成第五处同步（ADR 0002 §6-8）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Order {
    Idle,
    Stop,
    /// 保持位置：钉住单位、不主动追击，与 `Stop` 语义分离（R13.2:280）。
    HoldPosition,
    Move {
        x: SimFixed,
        y: SimFixed,
        group: u32,
    },
    /// 攻击移动行军中（R13.2:271 / R13.2:279）。
    AttackMove {
        x: SimFixed,
        y: SimFixed,
        group: u32,
    },
    /// 攻击移动途中遇敌交战：保存原行军目标，目标消失后恢复行军。
    AttackMoveEngaged {
        x: SimFixed,
        y: SimFixed,
        group: u32,
        target: EntityId,
    },
    /// 巡逻两点往返（R13.2:273）：`leg = true` 朝 `(x, y)`，
    /// `false` 朝 `(anchor_x, anchor_y)`（下达时的当前位置）。
    Patrol {
        x: SimFixed,
        y: SimFixed,
        anchor_x: SimFixed,
        anchor_y: SimFixed,
        group: u32,
        leg: bool,
    },
    Attack {
        target: EntityId,
    },
}

/// 返回订单当前的行军目标（供移动积分 / 重规划 / 到达判据共用）。
///
/// `HoldPosition` / `Stop` / `Idle` / `Attack` 不参与移动积分，返回 `None`。
fn order_move_goal(order: &Order) -> Option<(SimFixed, SimFixed, u32)> {
    match *order {
        Order::Move { x, y, group } | Order::AttackMove { x, y, group } => Some((x, y, group)),
        Order::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => {
            if leg {
                Some((x, y, group))
            } else {
                Some((anchor_x, anchor_y, group))
            }
        }
        _ => None,
    }
}

/// 攻击移动 / 巡逻途中索敌半径（Q47.16 raw）`[待核]`。
///
/// 编译期合成原创整数常量，MUST NOT 冒充原版数值、不进
/// `compute_defs_hash()` / `defs_hash` / `content_hash`、不入库
/// （ADR 0001 / ADR 0004 / §14）。
const COMMAND_ENGAGE_RANGE_RAW: i64 = 6 * SCALE;

/// 单位的全部权威状态，由 `RtsMatch` 独占写入。
#[derive(Clone, PartialEq, Eq, Debug)]
struct UnitState {
    /// 单位定义 ID（R5.3 完整按 DefId）：来自 `Spawn.unit_def` / 生产 /
    /// 召唤 / 野怪生成路径，进状态哈希 / 快照 / `first_difference()` /
    /// `restore_snapshot` 四处同步（ADR 0002 §6）。0 表示未指定、攻击结算
    /// 回落稳定 `EntityId` 派生；非 0 供定义层类型码表按 `DefId` 查表。
    def_id: DefId,
    x: SimFixed,
    y: SimFixed,
    facing: Angle,
    speed: SimFixed,
    hp: i64,
    max_hp: i64,
    owner: u8,
    attack_damage: i64,
    attack_range: SimFixed,
    turn_rate: i64,
    alive: bool,
    order: Order,
    pending: Vec<Order>,
    goal: Option<(SimFixed, SimFixed)>,
    path: Vec<(SimFixed, SimFixed)>,
    path_index: usize,
    blocked_frames: u32,
    group: u32,
    /// P5 玩法运行态（法力 / Buff / 施法 / 冷却 / 英雄 / 背包 / 生产队列）。
    gameplay: UnitGameplayState,
}

impl UnitState {
    fn new(
        def_id: DefId,
        x: SimFixed,
        y: SimFixed,
        owner: u8,
        hp: i64,
        speed: SimFixed,
        attack_damage: i64,
        attack_range: SimFixed,
        facing: i64,
    ) -> Self {
        Self {
            def_id,
            x,
            y,
            facing: Angle::from_raw(facing),
            speed,
            hp,
            max_hp: hp,
            owner,
            attack_damage,
            attack_range,
            turn_rate: DEFAULT_TURN_RATE,
            alive: true,
            order: Order::Idle,
            pending: Vec::new(),
            goal: None,
            path: Vec::new(),
            path_index: 0,
            blocked_frames: 0,
            group: 0,
            // C25：权威武器标记由既有 `attack_range` 权威字段派生
            // （`ranged=!!t.weapon?.ranged`，`world.ts:18168`），
            // 与 `UnitGameplayState::hash` / 快照 / 恢复 / 差异诊断
            // 四处同步；零射程为近战、既有实体默认中性。
            gameplay: UnitGameplayState {
                weapon_ranged: attack_range.raw() > 0,
                ..UnitGameplayState::default()
            },
        }
    }
}

/// 固定工作量分帧规划的作业状态。
#[derive(Clone, PartialEq, Eq, Debug)]
struct GroupPlan {
    goal: (SimFixed, SimFixed),
    members: Vec<EntityId>,
    slots: Vec<(SimFixed, SimFixed)>,
    progress: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventKind {
    Spawned,
    Arrived,
    Stopped,
    Died,
    AttackHit,
    MoveFailed,
    /// P8.5a 英雄阵亡事实事件（供只读表现层消费，不进权威状态）。
    HeroDied,
    /// P8.5a 英雄复活完成事实事件。
    Revived,
    /// P8.5b 主城升级开始事实事件（已扣费、队列项建立，供只读表现层消费）。
    TownHallUpgradeStarted,
    /// P8.5b 主城升级完成事实事件（tier 递进、解锁立即生效）。
    TownHallUpgradeCompleted,
    /// P8.5b 主城升级取消 / 中止事实事件（事务性退款，供只读表现层消费）。
    TownHallUpgradeCancelled,
    /// P8.5c 野怪营地按冻结脚本初始化完成（frame-0 系统级命令的事实事件）。
    /// `Event.entity` 携带营地实例 id；野怪实体逐个发既有 `Spawned`。
    CreepCampSeeded,
    /// P8.5c 野怪进入 ENGAGED 追击（供只读表现层消费，不进权威状态）。
    CreepEngaged,
    /// P8.5c 野怪切 RETURNING 归巢（leash 越界，MUST NOT 无限追出营地）。
    CreepLeashReturning,
    /// P8.5c 野怪归巢到 home 阈值内恢复 IDLE（R8.5）。
    CreepLeashReturned,
    /// P8.5c 野怪被击杀（共享结算服务的幂等死亡通知，Q6 / R8.3 / R8.6）。
    CreepDied,
    /// P8.5c 地面物品掉落事实事件（无主，`Event.entity` 为地面物品 id）。
    ItemDropped,
    /// P8.5d 拾取地面物品事实事件（`Event.entity` 为英雄 id，按只读
    /// `Snapshot.item_shop.facts` / `Snapshot.item_shop.bags` 查表）。
    ItemPickedUp,
    /// P8.5d 商店购买事实事件（精确扣费 / 建实例 / 库存递减）。
    ItemPurchased,
    /// P8.5d 使用道具事实事件（充能 / 冷却 / 既有 `EffectDef` 组合）。
    ItemUsed,
    /// P8.5d 丢弃道具回地面事实事件（保持实例身份与剩余冷却）。
    ItemDiscarded,
    /// P8.5d 两英雄间移交道具事实事件。
    ItemTransferred,
    /// P8.5d 售卖道具事实事件（精确入账冻结回购价）。
    ItemSold,
    /// P8.5d 回城施法开始事实事件（目标按友方主城分类数据驱动）。
    TownPortalStarted,
    /// P8.5d 回城传送完成事实事件（单英雄整数坐标传送）。
    TownPortalCompleted,
    /// P8.5d 回城施法中断 / 拒单事实事件（不产生半传送位置）。
    TownPortalCancelled,
    /// P8.5d 市场刷新事实事件（幂等，复用 P8.5c 事件驱动随机流）。
    MarketRefreshed,
    /// P8.5d 命令被显式拒绝事实事件（满包 / 售罄 / 黄金不足 / 非法目标 /
    /// 冷却未到 / 无友方主城 / 旧 `BuyItem` 占位旁路被拒）。
    ItemShopCommandRejected,
    // -----------------------------------------------------------------------
    // P9 / Q2 / Q4 族特色机制只读事实事件（`Event` 结构不变、无 payload）。
    // 表现层由 `Event.entity` 查只读 `Snapshot.faction_mechanics` 得到
    // 全部事实；历史事件 MUST NOT 进权威哈希 / 快照（ADR 0002 §5-6）。
    // fog 可见性 MUST NOT 由任何事实事件反写权威状态（R10.5 / §0.3 T3）。
    // -----------------------------------------------------------------------
    /// 腐地扩张源与初始格登记（R4.6）。
    BlightSeeded,
    /// 尸体登记（`:119`）。
    CorpseRaised,
    /// 食尸回血 / 召唤骷髅（`:119`）。
    CorpseConsumed,
    /// 诅咒金矿绑定（R1.5）。
    GoldMineHaunted,
    /// 缠绕金矿绑定（R1.5）。
    GoldMineEntangled,
    /// 古树扎根 / 拔根状态切换。
    AncientRootChanged,
    /// 月亮井登记（R10.3）。
    MoonWellBound,
    /// 隐身目标判定登记（R10.4 / S3，玩法机制，非 fog 可见性）。
    StealthTargetChanged,
    /// 反隐单位登记（R10.4）。
    DetectorRegistered,
    /// 夜间隐身候选登记（S3）。
    NightCloakChanged,
    /// 视线阻挡机制输入登记（R5.6，非 fog 可见性派生结果）。
    SightBlockerChanged,
    /// 野怪睡眠登记（R8.4）。
    CreepSleepRegistered,
    /// 回血条件定义层枚举登记（R10.3）。
    RegenConditionChanged,
    /// 昼夜相位切换（R10.2 逐 tick 结算事实）。
    DayNightPhaseChanged,
    /// 隐身目标被反隐揭示（R10.4 逐 tick 结算事实，玩法判定）。
    StealthRevealed,
    /// 腐地扩张一格（逐 tick 结算事实）。
    BlightExpanded,
    /// 尸体衰减完成移除（逐 tick 结算事实）。
    CorpseDecayed,
    /// 金矿完成一次采集结算（逐 tick 结算事实）。
    MineSettled,
    /// 回血条件首次生效（逐 tick 结算事实）。
    RegenApplied,
    /// 野怪睡眠状态切换（逐 tick 结算事实）。
    CreepSleepChanged,
    /// 夜间隐身生效 / 解除（逐 tick 结算事实）。
    NightCloakApplied,
    /// 族特色机制命令被显式拒绝（非法实体 / 未登记尸体等，显式失败不静默降级）。
    FactionMechanicRejected,
}

/// 只读事实事件（`drain_events()` 返回 owned 拷贝，序号不重置）。
///
/// P8.5c 不新增 payload 字段：按 D6「扩展只读事实事件」，新增
/// `EventKind` 变体即可；`Event.entity` 携带营地 id / 野怪 `EntityId` /
/// 地面物品 id，表现层由 owned `Snapshot.creep_camps` 与
/// [`RtsMatch::creep_camps`] 只读投影查表得到「掉什么 / 给谁经验」
/// 等全部事实（复用 P8.5a `ReviveHudModel::derive(snapshot, events)` 范式）。
/// P8.5d 同样不新增 payload：拾取 / 购买 / 使用 / 丢弃 / 移交 / 售卖 /
/// 回城 / 刷新事实由 `Event.entity` 查只读 `Snapshot.item_shop.facts` /
/// `Snapshot.item_shop.bags` / `Snapshot.item_shop.stock` 得到（Q5 / D6）。
/// 历史事件不进入状态哈希 / 快照 / `first_difference()`（ADR 0002 §5-6）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub frame: u64,
    pub sequence: u64,
    pub entity: u64,
    pub kind: EventKind,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct EntityView {
    pub id: u64,
    pub x: i64,
    pub y: i64,
    pub facing: i64,
    /// 投影自 `UnitState.speed` 的只读视图字段，供表现层 R1.4 分层判据；
    /// 不进入权威状态 / 状态哈希 / 快照。
    pub speed: i64,
    pub hp: i64,
    pub owner: u8,
    pub alive: bool,
    pub has_target: bool,
}

/// 具备所有权的只读世界视图，修改它不会影响模拟。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WorldView {
    pub tick: u64,
    pub rng: u64,
    pub entities: Vec<EntityView>,
}

pub struct RtsMatch {
    config: MatchConfig,
    clock: FrameClock,
    entities: EntityStore,
    units: BTreeMap<EntityId, UnitState>,
    commands: CommandQueue,
    world: StaticWorld,
    obstacles: DynamicObstacles,
    group_plans: BTreeMap<u32, GroupPlan>,
    rng: u64,
    events: Vec<Event>,
    next_event_seq: u64,
    /// 冻结内容定义（创建后无可变 API，拒绝运行期热更新）。
    defs: FrozenDefinitions,
    /// 全局玩法运行态（经济 / 胜负 / AI / 光环 / 波次 / 行为注册 / 玩法命令）。
    gameplay: WorldGameplayState,
    /// P8.5a 英雄复活三组权威状态（死亡登记 / 复活队列 / 费用登记）。
    /// 字段私有，仅本结构可写；同时进入状态哈希、快照与差异诊断。
    revive: HeroReviveState,
    /// P8.5b 主城升级三组权威状态（等级 / 升级队列 / 费用登记）。
    /// 独立字段，MUST NOT 复用 `PlayerEconomy.upgrades` 布尔旗标；
    /// 同时进入状态哈希、快照与差异诊断（ADR 0002 §6-8 / C5）。
    town_hall: TownHallUpgradeState,
    /// P8.5c 野怪营地与掉落全部权威状态（Q1 / D1 / D5）。
    /// 字段私有，仅本结构可写；全部落 `BTreeMap` / `BTreeSet`
    /// 确定性有序容器，同时进入状态哈希、快照与差异诊断。
    creep_camps: CreepCampState,
    /// P8.5d 物品 / 商店 / 回城卷轴全部权威状态（Q6 / Q7 / D1 / D5）。
    /// 字段私有，仅本结构可写；六格定长实例背包与 `creep_camps`
    /// 的 `item_instances` 按稳定 `EntityId` 构成单一实例身份口径。
    /// 同时进入状态哈希、由 `SNAPSHOT_VERSION`（当前 25）定义的快照与差异诊断。
    item_shop: ItemShopState,
    /// P9 / Q2 / Q4 族特色机制顶层权威状态（腐地 / 尸体 / 金矿 / 古树 /
    /// 昼夜相位 / 隐身目标判定 / 月亮井 / 缠绕金矿 / 夜间隐身 + Q4 全量）。
    /// 字段私有，仅本结构可写；全部落 `BTreeMap` / `BTreeSet`
    /// 确定性有序容器、按稳定 `EntityId` 顺序遍历；四处同步进 FNV-1a
    /// 状态哈希、由 `SNAPSHOT_VERSION`（11）定义的 `Snapshot` 顶层字段、
    /// `first_difference()` 与 `restore_snapshot`（ADR 0002 §6-8）。
    /// 昼夜相位 / 夜间隐身 / 反隐由本字段权威结算；迷雾 / 视野网格自
    /// M3 起改由独立的 `fog_of_war` 分槽权威字段承接（R10.5 / §0.3 T3）。
    faction_mechanics: FactionMechanicsState,
    /// P18 全量 Melee 机制顶层权威运行态（三类经验机制结算 / 经验阈值分档 /
    /// 克制矩阵查表 / 买活 / 回购 / leash 归巢计数）。
    /// 字段私有，仅本结构可写；全落 `BTreeMap` 确定性有序容器、按稳定
    /// `EntityId` 顺序遍历；四处同步进 FNV-1a 状态哈希、由
    /// `SNAPSHOT_VERSION`（当前 25）定义的 `Snapshot` 顶层字段、
    /// `first_difference()` 与 `restore_snapshot`（ADR 0002 §6-8 /
    /// `CODEBUDDY.md §5` / D1）。本容器只存每帧结算派生出的运行态；机制常量
    /// 是 `FrozenDefinitions.melee_mechanisms` 的**定义层内容**（注入优先、
    /// 未注入回落 `SYNTHETIC_*`），经 `compute_defs_hash` 进 `defs_hash` /
    /// `content_hash` 快照头部，与此处运行态严格区分、不混进状态哈希。
    melee_mechanisms: MeleeMechanismsState,
    /// p26 / D1 静态摆放派生的额外权威状态（派生身份 + 稳定 `EntityId`
    /// 生成顺序）。派生实体本身经既有 `UnitState::new` 落地，由
    /// `entities` / `hash_unit` / `PositionRecord` / `first_difference()`
    /// 覆盖；本字段四处同步进 `compute_state_hash()`、由
    /// `SNAPSHOT_VERSION`（当前 25）定义的 `Snapshot` 顶层字段、
    /// `first_difference()` 与 `restore_snapshot()`（ADR 0002 §6-8）。
    /// 帧 0 前按冻结身份重算，不符以
    /// `SnapshotError::DerivedPlacementMismatch` 明确拒绝。
    static_placement: StaticPlacementDerivation,
    /// M2 订单 / 行为逐帧状态机与碰撞 / 寻路玩家分槽的顶层权威运行态。
    /// 相位按 `ORDER_SKELETON_PHASES` 固定序列逐帧迁移，槽位按稳定
    /// `PlayerId` 顺序、每槽固定工作量分帧规划；四处同步进 FNV-1a
    /// 状态哈希 / `Snapshot.order_behavior` / `first_difference()` /
    /// `restore_snapshot()`（ADR 0002 §6-8 / D1 / D3）。
    order_behavior: OrderBehaviorRuntimeState,
    /// M3 迷雾 / 视野按玩家视角分槽的顶层权威状态（R10.5 / 2026-12-18 拍板）。
    /// 三态网格 / 当前可见集合 / 已探索层按稳定 `PlayerId` 槽位与稳定
    /// `EntityId` 顺序每帧固定工作量结算；四处同步进 FNV-1a 状态哈希 /
    /// `Snapshot.fog_of_war` / `first_difference()` / `restore_snapshot()`
    /// （ADR 0002 §6-8）。表现层只经 owned 只读投影消费，MUST NOT
    /// 另立第二套网格或反写本字段（R10.5 / §0.3 T3 / D1 / D4）。
    fog_of_war: FogOfWarState,
    /// M4 效果组合序列 / 技能升级链顶层权威状态（S3 / R5 / R6 / ADR 0002 §6-8）。
    /// 组合身份 / 分派计数 / R5 真值消费后的伤害 / 升级链快照按稳定
    /// `(EntityId, DefId)` 与 `EntityId` 键序登记；四处同步进 FNV-1a
    /// 状态哈希 / `Snapshot.ability_effect` / `first_difference()` /
    /// `restore_snapshot()`，由唯一状态所有者在 `apply_ability_effects()`
    /// 写入，表现层只经 owned 只读投影消费。
    ability_effect: EffectCompositionState,
    /// C26 权威波前运行态（`CastContext.wave` 预算重入 / `WaveImpact`
    /// 对象展开后的真正缺口）。字段私有，仅本结构可写；`fronts` 落
    /// `BTreeMap<u32, WaveFront>` 稳定键序、`hit` 落 `BTreeSet<EntityId>`
    /// 稳定 `EntityId` 序，几何与额度一律 Q47.16 整数、波前推进为
    /// 30 Hz 整数帧步长。四处同步进 FNV-1a 状态哈希 /
    /// `Snapshot.wave_fronts` / `first_difference()` /
    /// `restore_snapshot()`（ADR 0002 §6-8 / `CODEBUDDY.md §5`）；
    /// 按到达序逐个消费剩余额度、跨 body 累计不跨波重置，不改
    /// `step()` 既有阶段顺序、不新增帧阶段或独立随机源。
    wave_fronts: WaveFrontRuntimeState,
    /// C27 深层判据权威运行态（`getUnit` / `hostile` / `lv` helper
    /// 分层链承接后的真正缺口）。字段私有，仅本结构可写；`records`
    /// 落 `BTreeMap<u32, DeepPredicateRecord>` 稳定键序，记录内
    /// `caster` / `target` 为稳定 `EntityId`，金额一律 Q47.16 整数。
    /// 四处同步进 FNV-1a 状态哈希 / `Snapshot.deep_predicates` /
    /// `first_difference()` / `restore_snapshot()`（ADR 0002 §6-8 /
    /// `CODEBUDDY.md §5`）；不改 `step()` 既有阶段顺序、不新增帧
    /// 阶段或独立随机源。
    deep_predicates: DeepPredicateRuntimeState,
}

/// 技能效果结算上下文：全部为冻结整数输入，不携带闭包或宿主随机源。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct AbilityEffectContext {
    caster: EntityId,
    ability: DefId,
    target: AbilityTargetKind,
    player: u8,
    frame: u64,
}

/// 纯整数 LCG：相同状态总是产生相同的后继状态。
fn next_rng(state: u64) -> u64 {
    state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}

/// 从本帧唯一 LCG 后继状态派生逻辑随机码；不推进主 LCG、不新增独立流。
fn mix_ability_rng(state: u64, salt: u64, seq: u64, ability: DefId) -> u64 {
    let mixed = state
        .wrapping_add(salt)
        .wrapping_add((u64::from(ability) << 32) ^ seq.rotate_left(17));
    mixed ^ (mixed >> 33)
}

/// P9 / Q4 把逐 tick 结算事实类别映射为只读 `EventKind` 事实事件。
/// 穷尽匹配，新增事实类别 MUST 同步登记事件（无遗漏默认放行）；
/// 事件无 payload，表现层由 `Event.entity` 查只读
/// `Snapshot.faction_mechanics.facts` 得到全部细节（ADR 0002 §5）。
fn fact_event_kind(kind: FactionFactKind) -> EventKind {
    match kind {
        FactionFactKind::BlightExpanded => EventKind::BlightExpanded,
        FactionFactKind::CorpseDecayed => EventKind::CorpseDecayed,
        FactionFactKind::MineSettled => EventKind::MineSettled,
        FactionFactKind::PhaseChanged => EventKind::DayNightPhaseChanged,
        FactionFactKind::StealthRevealed => EventKind::StealthRevealed,
        FactionFactKind::NightCloakApplied => EventKind::NightCloakApplied,
        FactionFactKind::RegenApplied => EventKind::RegenApplied,
        FactionFactKind::CreepSleepChanged => EventKind::CreepSleepChanged,
    }
}

fn formation_slot(
    index: usize,
    goal: (SimFixed, SimFixed),
    cell_size: SimFixed,
) -> (SimFixed, SimFixed) {
    let ring = (index / FORMATION_OFFSETS.len()) as i64 + 1;
    let (ox, oy) = FORMATION_OFFSETS[index % FORMATION_OFFSETS.len()];
    let spacing = cell_size.raw().saturating_mul(2).saturating_mul(ring);
    let x = goal.0.raw().saturating_add(ox.saturating_mul(spacing));
    let y = goal.1.raw().saturating_add(oy.saturating_mul(spacing));
    (SimFixed::from_raw(x), SimFixed::from_raw(y))
}

fn order_record(order: Order) -> OrderRecord {
    match order {
        Order::Idle => OrderRecord::Idle,
        Order::Stop => OrderRecord::Stop,
        Order::HoldPosition => OrderRecord::HoldPosition,
        Order::Move { x, y, group } => OrderRecord::Move {
            x: x.raw(),
            y: y.raw(),
            group,
        },
        Order::AttackMove { x, y, group } => OrderRecord::AttackMove {
            x: x.raw(),
            y: y.raw(),
            group,
        },
        Order::AttackMoveEngaged {
            x,
            y,
            group,
            target,
        } => OrderRecord::AttackMoveEngaged {
            x: x.raw(),
            y: y.raw(),
            group,
            target: target.value(),
        },
        Order::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => OrderRecord::Patrol {
            x: x.raw(),
            y: y.raw(),
            anchor_x: anchor_x.raw(),
            anchor_y: anchor_y.raw(),
            group,
            leg,
        },
        Order::Attack { target } => OrderRecord::Attack {
            target: target.value(),
        },
    }
}

fn order_from_record(record: OrderRecord) -> Order {
    match record {
        OrderRecord::Idle => Order::Idle,
        OrderRecord::Stop => Order::Stop,
        OrderRecord::HoldPosition => Order::HoldPosition,
        OrderRecord::Move { x, y, group } => Order::Move {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(y),
            group,
        },
        OrderRecord::AttackMove { x, y, group } => Order::AttackMove {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(y),
            group,
        },
        OrderRecord::AttackMoveEngaged {
            x,
            y,
            group,
            target,
        } => Order::AttackMoveEngaged {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(y),
            group,
            target: EntityId::new(target).unwrap_or(EntityId::NONE),
        },
        OrderRecord::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => Order::Patrol {
            x: SimFixed::from_raw(x),
            y: SimFixed::from_raw(y),
            anchor_x: SimFixed::from_raw(anchor_x),
            anchor_y: SimFixed::from_raw(anchor_y),
            group,
            leg,
        },
        OrderRecord::Attack { target } => Order::Attack {
            target: EntityId::new(target).unwrap_or(EntityId::NONE),
        },
    }
}

fn hash_command(hasher: &mut StateHasher, command: &Command) {
    hasher.write_u64(command.execute_frame.value());
    hasher.write_u8(command.player_id);
    hasher.write_u32(command.sequence);
    hasher.write_u64(command.arrival());
    match command.kind {
        CommandKind::Noop => hasher.write_u8(0),
        CommandKind::Spawn {
            x,
            y,
            hp,
            speed,
            attack_damage,
            attack_range,
            unit_def,
            facing,
        } => {
            hasher.write_u8(1);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_i64(hp);
            hasher.write_i64(speed.raw());
            hasher.write_i64(attack_damage);
            hasher.write_i64(attack_range.raw());
            // 块三十：unit_def 是命令面的权威字段，显式小端编码进命令哈希，
            // 与 proto / payload 双向携带一致（ADR 0002 / ADR 0005）。
            hasher.write_u32(unit_def);
            // 权威开局朝向是命令面字段，显式小端编码进命令哈希，与
            // proto / payload 双向携带一致（ADR 0002 / ADR 0005）。
            hasher.write_i64(facing);
        }
        CommandKind::Move {
            entity,
            x,
            y,
            group,
            append,
        } => {
            hasher.write_u8(2);
            hasher.write_u64(entity.value());
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(group);
            hasher.write_u8(u8::from(append));
        }
        CommandKind::Stop { entity } => {
            hasher.write_u8(3);
            hasher.write_u64(entity.value());
        }
        CommandKind::Attack { attacker, target } => {
            hasher.write_u8(4);
            hasher.write_u64(attacker.value());
            hasher.write_u64(target.value());
        }
        CommandKind::SetObstacle { id, x, y, w, h } => {
            hasher.write_u8(5);
            hasher.write_u64(id);
            hasher.write_i64(x as i64);
            hasher.write_i64(y as i64);
            hasher.write_i64(w as i64);
            hasher.write_i64(h as i64);
        }
        CommandKind::RemoveObstacle { id } => {
            hasher.write_u8(6);
            hasher.write_u64(id);
        }
        // P19 三命令变体：只追加 tag 7–9，既有 0–6 编码一字不动。
        CommandKind::HoldPosition { entity } => {
            hasher.write_u8(7);
            hasher.write_u64(entity.value());
        }
        CommandKind::Patrol {
            entity,
            x,
            y,
            group,
            append,
        } => {
            hasher.write_u8(8);
            hasher.write_u64(entity.value());
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(group);
            hasher.write_u8(u8::from(append));
        }
        CommandKind::AttackMove {
            entity,
            x,
            y,
            group,
            append,
        } => {
            hasher.write_u8(9);
            hasher.write_u64(entity.value());
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(group);
            hasher.write_u8(u8::from(append));
        }
    }
}

fn hash_order(hasher: &mut StateHasher, order: &Order) {
    match order {
        Order::Idle => hasher.write_u8(0),
        Order::Stop => hasher.write_u8(1),
        Order::Move { x, y, group } => {
            hasher.write_u8(2);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(*group);
        }
        Order::Attack { target } => {
            hasher.write_u8(3);
            hasher.write_u64(target.value());
        }
        // P19 三命令订单变体：只追加 tag 4–7，既有 0–3 编码一字不动。
        Order::HoldPosition => hasher.write_u8(4),
        Order::AttackMove { x, y, group } => {
            hasher.write_u8(5);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(*group);
        }
        Order::AttackMoveEngaged {
            x,
            y,
            group,
            target,
        } => {
            hasher.write_u8(6);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_u32(*group);
            hasher.write_u64(target.value());
        }
        Order::Patrol {
            x,
            y,
            anchor_x,
            anchor_y,
            group,
            leg,
        } => {
            hasher.write_u8(7);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
            hasher.write_i64(anchor_x.raw());
            hasher.write_i64(anchor_y.raw());
            hasher.write_u32(*group);
            hasher.write_u8(u8::from(*leg));
        }
    }
}

fn hash_unit(hasher: &mut StateHasher, unit: &UnitState) {
    // 块三十：def_id 是权威运行态，显式小端编码进状态哈希（ADR 0002 §6），
    // 与 capture_snapshot / restore_snapshot / first_difference 四处同步。
    hasher.write_u32(unit.def_id);
    hasher.write_i64(unit.x.raw());
    hasher.write_i64(unit.y.raw());
    hasher.write_i64(unit.facing.raw());
    hasher.write_i64(unit.speed.raw());
    hasher.write_i64(unit.hp);
    hasher.write_i64(unit.max_hp);
    hasher.write_u8(unit.owner);
    hasher.write_i64(unit.attack_damage);
    hasher.write_i64(unit.attack_range.raw());
    hasher.write_i64(unit.turn_rate);
    hasher.write_u8(u8::from(unit.alive));
    hash_order(hasher, &unit.order);
    hasher.write_u64(unit.pending.len() as u64);
    for order in &unit.pending {
        hash_order(hasher, order);
    }
    match unit.goal {
        Some((x, y)) => {
            hasher.write_u8(1);
            hasher.write_i64(x.raw());
            hasher.write_i64(y.raw());
        }
        None => hasher.write_u8(0),
    }
    hasher.write_u64(unit.path.len() as u64);
    for &(x, y) in &unit.path {
        hasher.write_i64(x.raw());
        hasher.write_i64(y.raw());
    }
    hasher.write_u64(unit.path_index as u64);
    hasher.write_u32(unit.blocked_frames);
    hasher.write_u32(unit.group);
    unit.gameplay.hash(hasher);
}

#[path = "sim_match_frame.rs"]
mod frame;

#[path = "sim_match_combat.rs"]
mod combat;

#[path = "sim_match_items_faction.rs"]
mod items_faction;

#[path = "sim_match_world.rs"]
mod world;
// C26：权威波前逐帧消费点独立成文件，守单文件 2000 行代码预算。
#[path = "sim_match_wave_fronts.rs"]
mod wave_fronts;

#[path = "sim_match_ai_casting.rs"]
mod ai_casting;

#[path = "sim_match_state.rs"]
mod state;

#[path = "ai_difficulty_schedule.rs"]
mod difficulty_schedule;

// 三档 AI 决策编排：形态①唯一编排点外置以守单文件代码预算。
#[path = "ai_decision_pass.rs"]
mod decision_pass;

// v30 多 AI 目标稳定席位序编排：`run_ai` 唯一编排点外置以守单文件代码预算。
#[path = "ai_multi_target_pass.rs"]
mod multi_target_pass;

// v31 建筑放置 / 施工进度唯一结算点外置，守单文件 2000 行代码预算。
#[path = "sim_match_build_placement.rs"]
mod build_placement;

// v32 采木往返唯一结算点外置，守单文件 2000 行代码预算。
#[path = "sim_match_lumber_harvest.rs"]
mod lumber_harvest;

// 采金持续结算唯一推进点外置，与 v32 采木往返对称，守单文件代码预算。
#[path = "sim_match_gold_gathering.rs"]
mod gold_gathering;

// v33 captain 四态机 / 六级 ladder 权威态唯一结算点外置，守单文件代码预算。
#[path = "sim_match_captain.rs"]
mod captain;

// 开局玩家经济人口初值投影唯一落点外置，守单文件代码预算。
#[path = "sim_match_player_economy.rs"]
mod player_economy;

#[cfg(test)]
#[path = "sim_match_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "sim_match_opening_root_tests.rs"]
mod opening_root_tests;

// 开局玩家经济人口初值投影的同模块外置回归，守单文件代码预算。
#[cfg(test)]
#[path = "sim_match_player_economy_tests.rs"]
mod player_economy_tests;

#[cfg(test)]
#[path = "ai_difficulty_injection_tests.rs"]
mod difficulty_injection_tests;
