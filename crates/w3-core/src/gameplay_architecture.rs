//! 玩法层组织架构（clean-room 按 Warsmash 组织架构 / 数据结构 / 算法语义重写）。
//!
//! 本模块以 Rust 组合 / 所有权承接四组语义，只借鉴设计语义、不复制任何
//! AGPLv3 Java 代码、不引入 Java / LibGDX / 外部依赖：
//! - `CSimulation` 唯一状态所有者 + 构造注入冻结定义后建 `C*Data` 分层查表，
//!   落在 [`DefinitionTables`]（只读借用 [`FrozenDefinitions`]）；
//! - `CWidget` → `CUnit` → `CPlayer` 字段分层，落在
//!   [`WidgetTier`] / [`UnitTier`] / [`PlayerTier`] 的 owned 只读投影；
//! - `CPlayerUnitOrderExecutor` → `COrder` → `CBehavior` 订单 / 行为骨架，
//!   落在 [`OrderPhase`] / [`OrderTarget`] / [`order_skeleton_phases`]；
//! - `DataTable` / `StandardObjectData` 分层查表（单位 / 技能 / 物品 /
//!   升级 / 玩家），落在 [`DefinitionTables`] 的分层只读视图。
//!
//! **权威状态边界（ADR 0002 §5 / `CODEBUDDY.md §5`）**：本模块不新增任何
//! 权威状态字段。`DefinitionTables` 只读借用冻结定义，`LayeredView` 是由
//! `read_view()` / `capture_snapshot()` 派生的 owned 拷贝，订单骨架是纯函数
//! 与编译期常量；因此四者 MUST NOT 进入 `compute_state_hash()` /
//! `capture_snapshot()` / `restore_snapshot()` / `first_difference()`，
//! 表现层与数据注入层 MUST NOT 反写权威状态。M2 的相位迁移 / 归属校验
//! 判据同样是纯函数；真正的逐帧行为状态机与玩家分槽权威字段落在
//! `order_behavior.rs`，由唯一写入者 `RtsMatch`（`sim_match.rs`）持有，
//! 全落 `BTreeMap` 稳定序。
//!
//! 全部量为整数与 [`SimFixed`] Q47.16（`i128` 中间量），`f32` / `f64`
//! MUST NOT 进入本模块；无 `HashMap` 迭代顺序、无 delta / 墙钟 / 渲染帧率、
//! 无独立随机源、无 `Gdx.graphics.getDeltaTime()` / JASS `GlobalScope` 依赖。
//! `[待核]` 数值（R5.3 克制矩阵等）MUST NOT 冻结进权威定义。

use std::collections::{BTreeMap, BTreeSet};

use crate::command::CommandKind;
use crate::entity::EntityId;
use crate::faction_neutral::{FactionUnitRole, NeutralBuildingKind};
use crate::fixed::SimFixed;
use crate::gameplay::{AbilityDef, DefId, FrozenDefinitions, ItemDef, UnitDef, UpgradeDef};
use crate::sim_match::{EntityView, WorldView};
use crate::snapshot::{OrderRecord, PositionRecord, Snapshot};

/// 群体落点的稳定偏移表，与 `sim_match::formation_slot` 同源、按稳定
/// `EntityId` 顺序依次分配；纯编译期整数常量，不含 `[待核]` 真值。
pub const LAYER_FORMATION_OFFSETS: [(i64, i64); 16] = [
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

/// 既有权威字段清单（只读锚，供反向验证元断言核对）。
///
/// M2 追加 `order_behavior_units` / `order_behavior_slots` /
/// `order_behavior_submission_checks` 三个独立诊断名：逐帧行为状态机、
/// 玩家分槽与提交时归属校验结论登记都是新增权威状态，MUST 同步进
/// `compute_state_hash()` / 快照 / `first_difference()` / 恢复四处
/// （ADR 0002 §6-8）。
pub const LAYERED_HASHED_FIELDS: &[&str] = &[
    "units",
    "frozen_definitions",
    "gameplay_players",
    "static_placement_identity",
    "pending_commands",
    "order_behavior_units",
    "order_behavior_slots",
    "order_behavior_submission_checks",
];

/// 冻结定义分层查表（`C*Data` 语义）：构造注入的冻结定义的只读借用视图。
///
/// 对局创建后无热更新入口；五张表分别对应单位 / 技能 / 物品 / 升级 /
/// 玩家（四族角色）定义层。查表全部落 `BTreeMap` 稳定 `DefId` 顺序，
/// 不含任何运行期可变集合，不构成第二状态所有者。
#[derive(Clone, Copy, Debug)]
pub struct DefinitionTables<'a> {
    defs: &'a FrozenDefinitions,
}

impl<'a> DefinitionTables<'a> {
    /// 由唯一所有者持有的冻结定义构造只读查表层。
    pub fn new(defs: &'a FrozenDefinitions) -> Self {
        Self { defs }
    }

    /// 单位定义表（稳定 `DefId` 顺序）。
    pub fn units(&self) -> &BTreeMap<DefId, UnitDef> {
        self.defs.units()
    }

    /// 技能定义表（稳定 `DefId` 顺序）。
    pub fn abilities(&self) -> &BTreeMap<DefId, AbilityDef> {
        self.defs.abilities()
    }

    /// 物品定义表（稳定 `DefId` 顺序）。
    pub fn items(&self) -> &BTreeMap<DefId, ItemDef> {
        self.defs.items()
    }

    /// 升级 / 科技定义表（稳定 `DefId` 顺序）。
    pub fn upgrades(&self) -> &BTreeMap<DefId, UpgradeDef> {
        self.defs.upgrades()
    }

    /// 玩家 / 四族角色登记（稳定 `DefId` 顺序，R2 / R4.6）。
    pub fn faction_roles(&self) -> &BTreeMap<DefId, FactionUnitRole> {
        self.defs.faction_unit_roles()
    }

    /// 中立建筑类别登记（稳定 `DefId` 顺序，R9）。
    pub fn neutral_building_categories(&self) -> &BTreeMap<DefId, NeutralBuildingKind> {
        self.defs.neutral_building_categories()
    }

    /// R5.1 攻击类型 / R5.2 护甲类型的定义层码对；未登记返回 `None`。
    ///
    /// 只查定义层类型码表，MUST NOT 回落名称白名单或 `[待核]` 数值。
    pub fn combat_codes(&self, def_id: DefId) -> Option<(u8, u8)> {
        self.defs.combat_type_codes(def_id)
    }

    /// 定义层数据驱动的可移动性判定（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）。
    ///
    /// 查三类定义层数据：中立建筑类别、四族角色（建筑 / 可拔根）、
    /// 单位定义 `speed_raw` 可移动性字段。`def_id == 0` 表示未指定定义，
    /// 回落运行时权威 `EntityView.speed` 判据（R13.6），不臆造族别。
    /// MUST NOT 使用建筑名字符串 / `DefId` 数值白名单。
    pub fn is_movable_def(&self, def_id: DefId) -> bool {
        if self
            .defs
            .neutral_building_categories()
            .contains_key(&def_id)
        {
            return false;
        }
        if let Some(role) = self.defs.faction_role(def_id) {
            if role.is_building && !role.uprootable {
                return false;
            }
        }
        match self.defs.units().get(&def_id) {
            Some(unit) => unit.speed_raw != 0,
            None => true,
        }
    }

    /// 五张冻结定义查表的规模（纯派生整数，供分层断言与元断言使用）。
    pub fn layer_counts(&self) -> DefinitionLayerCounts {
        DefinitionLayerCounts {
            units: self.units().len() as u64,
            abilities: self.abilities().len() as u64,
            items: self.items().len() as u64,
            upgrades: self.upgrades().len() as u64,
            roles: self.faction_roles().len() as u64,
        }
    }

    /// 冻结定义内容身份（定义层哈希，不进逐帧状态哈希）。
    pub fn content_hash(&self) -> u64 {
        self.defs.content_hash()
    }
}

/// 五张冻结定义查表的规模（只读派生，稳定字段顺序）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DefinitionLayerCounts {
    pub units: u64,
    pub abilities: u64,
    pub items: u64,
    pub upgrades: u64,
    pub roles: u64,
}

/// widget 层：标识 / 位置 / 生命（`CWidget` 语义的 owned 只读投影）。
///
/// 坐标为 Q47.16 整数；速度 / 朝向 / 法力等更高层字段由 [`UnitTier`] 承接。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WidgetTier {
    pub id: EntityId,
    pub x: SimFixed,
    pub y: SimFixed,
    pub hp: i64,
    pub max_hp: i64,
    pub alive: bool,
    pub owner: u8,
}

impl WidgetTier {
    /// 由只读视图与快照位置记录派生（owned 整数拷贝，不反写权威状态）。
    pub fn derive(view: &EntityView, position: &PositionRecord) -> Self {
        Self {
            id: EntityId::new(view.id).unwrap_or(EntityId::NONE),
            x: SimFixed::from_raw(view.x),
            y: SimFixed::from_raw(view.y),
            hp: position.hp,
            max_hp: position.max_hp,
            alive: position.alive,
            owner: position.owner,
        }
    }
}

/// unit 层：类型 / 朝向 / 法力 / 防御·回复 / 能力列表 / 订单队列 /
/// 当前行为 / 冷却 / 死亡帧 / buff 表（`CUnit` 语义的 owned 只读投影）。
///
/// 全部为整数 / `SimFixed` / 稳定 `BTreeMap` / `BTreeSet`；`f32` / `f64`
/// MUST NOT 出现。冷却与攻速按整数帧递减，无 delta / 墙钟累加。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct UnitTier {
    pub widget: WidgetTier,
    pub def_id: DefId,
    /// 朝向（`Angle` 的 Q47.16 raw 整数）。
    pub facing: i64,
    /// 运行时权威速度（Q47.16），R13.6 只读投影判据。
    pub speed: SimFixed,
    pub mana: i64,
    pub max_mana: i64,
    /// R5.1 攻击类型码 / R5.2 护甲类型码（定义层查表，未登记为 `None`）。
    pub attack_type: Option<u8>,
    pub armor_type: Option<u8>,
    /// 能力列表（稳定 `DefId` 顺序，来自冷却登记与进行中施法）。
    pub ability_ids: BTreeSet<DefId>,
    /// 当前行为（订单记录，与权威 `Order` 一一对应）。
    pub order: OrderRecord,
    /// 订单队列（稳定追加顺序，与权威 `pending` 一一对应）。
    pub order_queue: Vec<OrderRecord>,
    /// 冷却表（稳定 `DefId` 顺序，按整数帧递减）。
    pub cooldowns: BTreeMap<DefId, u32>,
    /// 攻击冷却剩余整数帧（回复 / 攻速按 tick 推进）。
    pub attack_cooldown_frames: u32,
    /// buff 表规模（权威 Buff 向量的只读派生计数）。
    pub buff_count: u32,
    /// 死亡帧（英雄阵亡登记的整数逻辑帧；未登记为 `None`）。
    pub death_frame: Option<u64>,
    pub hero_level: Option<u32>,
}

impl UnitTier {
    /// 由 widget 层 + 冻结定义查表 + 快照位置记录派生 owned 只读投影。
    pub fn derive(
        widget: WidgetTier,
        tables: &DefinitionTables<'_>,
        position: &PositionRecord,
        snapshot: &Snapshot,
    ) -> Self {
        let (attack_type, armor_type) = match tables.combat_codes(position.def_id) {
            Some((attack, armor)) => (Some(attack), Some(armor)),
            None => (None, None),
        };
        let mut ability_ids = BTreeSet::new();
        for &ability in position.gameplay.cooldowns.keys() {
            ability_ids.insert(ability);
        }
        if let Some(cast) = position.gameplay.cast {
            ability_ids.insert(cast.ability);
        }
        let id = widget.id;
        Self {
            widget,
            def_id: position.def_id,
            facing: position.facing,
            speed: SimFixed::from_raw(position.speed),
            mana: position.gameplay.mana,
            max_mana: position.gameplay.max_mana,
            attack_type,
            armor_type,
            ability_ids,
            order: position.order,
            order_queue: position.pending.clone(),
            cooldowns: position.gameplay.cooldowns.clone(),
            attack_cooldown_frames: position.gameplay.attack_cooldown_frames,
            buff_count: position.gameplay.buffs.len() as u32,
            death_frame: snapshot
                .revive
                .deaths
                .get(&id)
                .map(|record| record.death_frame),
            hero_level: position.gameplay.hero.map(|hero| hero.level),
        }
    }

    /// 定义层数据驱动的 R1 可移动性（不回退名称白名单）。
    pub fn is_movable(&self, tables: &DefinitionTables<'_>) -> bool {
        self.speed.raw() != 0
            && self.widget.alive
            && (self.def_id == 0 || tables.is_movable_def(self.def_id))
    }
}

/// player 层：种族 / 起点 / gold / lumber / foodCap / 科技 / 英雄 /
/// handicap（`CPlayer` 语义的 owned 只读投影）。
///
/// R3.1 三资源分层：gold / lumber / 人口（food）分别登记；`handicap`
/// 与 `start` 在既有权威状态中未登记，以 `None` 表示未注入、不臆造
/// `[待核]` 数值、不冻结进权威定义。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerTier {
    pub player: u8,
    /// 定义层四族席位码（由己方单位角色派生；未登记为 `None`）。
    pub race: Option<u8>,
    /// 起点（既有权威状态未登记，`None` 表示未注入）。
    pub start: Option<(SimFixed, SimFixed)>,
    pub gold: i64,
    pub lumber: i64,
    pub food_used: i64,
    pub food_cap: i64,
    /// 科技 / 升级登记（稳定 `DefId` 顺序）。
    pub tech: BTreeMap<DefId, bool>,
    /// 英雄实体（稳定 `EntityId` 顺序）。
    pub heroes: BTreeSet<EntityId>,
    /// handicap（既有权威状态未登记，`None` 表示未注入）。
    pub handicap: Option<i64>,
    pub active: bool,
}

/// widget → unit → player 三层字段分层的 owned 只读投影。
///
/// 三层全落 `BTreeMap` 稳定键序（稳定 `EntityId` / 席位顺序），
/// 由唯一所有者的 `read_view()` / `capture_snapshot()` 派生；
/// 表现层只能消费 owned 拷贝，MUST NOT 反写权威状态（ADR 0002 §5）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct LayeredView {
    pub widgets: BTreeMap<EntityId, WidgetTier>,
    pub units: BTreeMap<EntityId, UnitTier>,
    pub players: BTreeMap<u8, PlayerTier>,
}

impl LayeredView {
    /// 由 owned 只读投影构造三层分层视图（零可变借用、零权威状态写入）。
    pub fn derive(tables: &DefinitionTables<'_>, view: &WorldView, snapshot: &Snapshot) -> Self {
        let mut widgets = BTreeMap::new();
        let mut units = BTreeMap::new();
        for entity in &view.entities {
            let id = EntityId::new(entity.id).unwrap_or(EntityId::NONE);
            let Some(position) = snapshot.positions.iter().find(|p| p.entity == entity.id) else {
                continue;
            };
            let widget = WidgetTier::derive(entity, position);
            let unit = UnitTier::derive(widget.clone(), tables, position, snapshot);
            widgets.insert(id, widget);
            units.insert(id, unit);
        }
        let mut players = BTreeMap::new();
        for (&player, economy) in &snapshot.gameplay.players {
            let mut heroes = BTreeSet::new();
            let mut race = None;
            for (id, unit) in &units {
                if unit.widget.owner != player {
                    continue;
                }
                if unit.hero_level.is_some() {
                    heroes.insert(*id);
                }
                if race.is_none() {
                    race = tables.defs_role_code(unit.def_id);
                }
            }
            players.insert(
                player,
                PlayerTier {
                    player,
                    race,
                    start: None,
                    gold: economy.gold,
                    lumber: economy.lumber,
                    food_used: economy.supply_used,
                    food_cap: economy.supply_cap,
                    tech: economy.upgrades.clone(),
                    heroes,
                    handicap: None,
                    active: economy.active,
                },
            );
        }
        Self {
            widgets,
            units,
            players,
        }
    }

    /// 混合选中集合的 R1 可移动性过滤（按稳定 `EntityId` 顺序）。
    ///
    /// 判据由定义层数据（`is_movable_def`）与运行时权威 `speed` 共同驱动，
    /// MUST NOT 回退建筑名白名单；中立建筑 / 资源点 / 主基地 MUST NOT
    /// 出现在结果中（R1.1 / R1.2 / R1.4 / R9.1 / R13.6）。
    pub fn movable_selection(
        &self,
        tables: &DefinitionTables<'_>,
        selection: &[EntityId],
    ) -> Vec<EntityId> {
        let ordered: BTreeSet<EntityId> = selection.iter().copied().collect();
        ordered
            .into_iter()
            .filter(|id| {
                self.units
                    .get(id)
                    .is_some_and(|unit| unit.is_movable(tables))
            })
            .collect()
    }

    /// 过滤后集合的稳定落点（按稳定 `EntityId` 顺序分配偏移）。
    ///
    /// 与生产路径 `formation_slot` 同源；输入含建筑时过滤结果与
    /// 「只含可移动单位」逐条相同（R1.4 / R13.6）。
    pub fn movable_landings(
        &self,
        tables: &DefinitionTables<'_>,
        selection: &[EntityId],
        goal: (SimFixed, SimFixed),
        cell_size: SimFixed,
    ) -> Vec<(EntityId, (SimFixed, SimFixed))> {
        let ids = self.movable_selection(tables, selection);
        ids.iter()
            .enumerate()
            .map(|(index, id)| (*id, formation_slot(index, goal, cell_size)))
            .collect()
    }
}

/// 群体落点的稳定偏移换算（与 `sim_match::formation_slot` 同一整数公式）。
///
/// 纯整数、无浮点；环数按偏移表长度递增，间距按格尺寸整数倍扩张。
pub fn formation_slot(
    index: usize,
    goal: (SimFixed, SimFixed),
    cell_size: SimFixed,
) -> (SimFixed, SimFixed) {
    let ring = (index / LAYER_FORMATION_OFFSETS.len()) as i64 + 1;
    let (ox, oy) = LAYER_FORMATION_OFFSETS[index % LAYER_FORMATION_OFFSETS.len()];
    let spacing = cell_size.raw().saturating_mul(2).saturating_mul(ring);
    let x = goal.0.raw().saturating_add(ox.saturating_mul(spacing));
    let y = goal.1.raw().saturating_add(oy.saturating_mul(spacing));
    (SimFixed::from_raw(x), SimFixed::from_raw(y))
}

/// 订单 / 行为状态机骨架的帧内相位（`COrder` / `CBehavior` 语义）。
///
/// 相位序列固定，完全落在既有 30 Hz 整数帧内；`FrameAdvance` 对应
/// `FrameClock::advance()` 固定 +1，MUST NOT 引入 delta / 墙钟 / 渲染帧率。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum OrderPhase {
    /// 订单归属校验（`is_actionable`：存活 / 归属 / 眩晕 / 中立登记）。
    OwnershipCheck,
    /// 目标解析（点目标 / 实体目标 / 无目标）。
    Target,
    /// 行为 begin（订单赋值、寻路准备）。
    BehaviorBegin,
    /// 行为 update（移动积分、攻击结算、定时器递减）。
    BehaviorUpdate,
    /// 帧计数递增（整数帧 +1 后提交）。
    FrameAdvance,
}

/// 固定相位序列（编译期常量，顺序即既有帧阶段顺序）。
pub const ORDER_SKELETON_PHASES: [OrderPhase; 5] = [
    OrderPhase::OwnershipCheck,
    OrderPhase::Target,
    OrderPhase::BehaviorBegin,
    OrderPhase::BehaviorUpdate,
    OrderPhase::FrameAdvance,
];

/// 返回固定相位序列（纯函数，不读取状态、不推进帧）。
pub fn order_skeleton_phases() -> [OrderPhase; 5] {
    ORDER_SKELETON_PHASES
}

/// 逐帧相位迁移：在固定序列中前进一位，末位回到首位。
///
/// M2 把 `BehaviorBegin` / `BehaviorUpdate` 从编译期常量升级为实际逐帧
/// 状态迁移；本函数只做纯映射，帧递增仍由 `FrameClock::advance()` 承担，
/// MUST NOT 引入第二处帧推进（D1 / ADR 0002 §2-3）。
pub fn order_phase_advance(phase: OrderPhase) -> OrderPhase {
    let index = ORDER_SKELETON_PHASES
        .iter()
        .position(|candidate| *candidate == phase)
        .unwrap_or(0);
    ORDER_SKELETON_PHASES[(index + 1) % ORDER_SKELETON_PHASES.len()]
}

/// 订单执行器归属校验的只读结果（提交与目标帧执行各一次）。
///
/// `Accepted` 只表示校验通过、可进入目标解析相位，MUST NOT 等同于订单
/// 执行成功；`Rejected` 时唯一状态所有者不产生部分状态变更
/// （R1.3 / R1.4 / R13.6）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderExecutorCheck {
    Accepted(OrderPhase),
    Rejected,
}

/// 订单目标（`COrder` 目标类型的只读派生）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderTarget {
    /// 点目标（Q47.16 整数坐标）。
    Point { x: SimFixed, y: SimFixed },
    /// 实体目标（稳定 `EntityId`）。
    Widget { id: EntityId },
    /// 无目标（原地 / 保持位置 / 停止）。
    None,
}

/// 从命令面解析订单目标（纯派生，不校验归属、不写状态）。
pub fn order_target(kind: &CommandKind) -> OrderTarget {
    match *kind {
        CommandKind::Move { x, y, .. }
        | CommandKind::Patrol { x, y, .. }
        | CommandKind::AttackMove { x, y, .. } => OrderTarget::Point { x, y },
        CommandKind::Stop { entity } | CommandKind::HoldPosition { entity } => {
            OrderTarget::Widget { id: entity }
        }
        CommandKind::Attack { target, .. } => OrderTarget::Widget { id: target },
        _ => OrderTarget::None,
    }
}

impl<'a> DefinitionTables<'a> {
    /// 按 `DefId` 查四族席位码（只读派生族别，不臆造玩家种族）。
    pub fn defs_role_code(&self, def_id: DefId) -> Option<u8> {
        self.defs.faction_role(def_id).map(|role| role.slot.code())
    }
}
