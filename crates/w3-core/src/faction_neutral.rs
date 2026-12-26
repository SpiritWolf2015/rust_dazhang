//! 四族角色与中立建筑（R2 / R9 / S3 / S6）：定义层内容 + 权威运行态。
//!
//! 本模块严格区分两层（ADR 0002 §6-8 / `CODEBUDDY.md §5`）：
//! - **定义层内容**：[`FactionUnitRole`]（四族单位 / 建筑 / 建造约束角色）与
//!   [`NeutralBuildingKind`]（8 类中立建筑类别登记）由 app 层从本机导出
//!   SLK 的 `race` / `spd` 等列与可选角色表注入
//!   [`crate::gameplay::FrozenDefinitions`]，经 `compute_defs_hash` 进
//!   `defs_hash` / `content_hash` 快照头；MUST NOT 进入逐帧
//!   `compute_state_hash()`。
//! - **权威运行态**：[`NeutralBuildingState`] 挂在 `WorldGameplayState` 内，
//!   全落 `BTreeMap` 稳定序、按稳定 `EntityId` 顺序遍历，经
//!   `WorldGameplayState::hash` / `first_difference` 与 `Snapshot.gameplay`
//!   克隆恢复四处同步进 FNV-1a 状态哈希与快照。把运行态放进既有
//!   `WorldGameplayState`（而非 `Snapshot` 新顶层字段）使
//!   `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 零改动。
//!
//! 全部量为整数、无 `f32` / `f64`、无 `HashMap` 迭代、无墙钟、无独立随机源
//! （ADR 0002 §1-4）。代码只含列名映射逻辑与合成 `[待核]` 常量，任何真实
//! 导出数值 / 具体技能名 / 四字符 rawcode / 条目清单 MUST NOT 入库
//! （ADR 0001）；真值运行时从 gitignored 本机路径读取。
//!
//! 中立建筑为「不可移动 / 无主 / 可交互」（R9.1）：以保留 ID 段登记进
//! [`NeutralBuildingState::registered`]，不进 `EntityStore`，因此天然
//! MUST NOT 响应 `Move`（R1.4）；`is_actionable` 另按登记集合显式拦截。
//! 交互（招募 / 复活 / 购买 / 兑换 / 恢复 / 运输 / 传送）一律走既有
//! `GameplayCommandQueue → step → apply_gameplay` 命令面，MUST NOT 新增
//! 绕过 `step()` 的旁路（R9.3）。

use std::collections::BTreeMap;

use crate::ability_system::FactionSlot;
use crate::entity::EntityId;
use crate::gameplay::DefId;
use crate::state_hash::StateHasher;

/// 中立建筑保留 ID 基址：与 `GROUND_ITEM_ID_BASE`（`1<<32`）/
/// `SHOP_FIXTURE_ID_BASE`（`1<<40`）分段不重叠，且落在
/// `is_actionable` 的保留段拒绝区间内（R1.4 / R9.1）。
/// 合成常量 `[待核]`，不含任何导出真值。
pub const NEUTRAL_BUILDING_ID_BASE: u64 = 1u64 << 48;

/// 中立建筑交互半径（Q47.16 raw，`[待核]` 合成常量，不冒充原版）。
pub const NEUTRAL_INTERACT_RADIUS_RAW: i64 = 8 * (1 << 16);

/// 传送门 / 船坞位置转移的目标偏移（Q47.16 raw，`[待核]` 合成常量）。
pub const NEUTRAL_TRANSFER_OFFSET_RAW: i64 = 4 * (1 << 16);

// ---------------------------------------------------------------------------
// 定义层：中立建筑类别与交互服务
// ---------------------------------------------------------------------------

/// 中立建筑类别（R9，8 类）。定义层登记，非建筑名 / rawcode 白名单。
///
/// 显式 [`Self::code`] 单字节编码进 `compute_defs_hash`；新增类别只追加、
/// 不动既有码（ADR 0002 §6）。代码只登记类别语义，不含任何导出真值。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NeutralBuildingKind {
    /// 酒馆：招募中立英雄 / 阵亡英雄买活（与既有 `BuybackHero` 协同）。
    Tavern,
    /// 雇佣兵营地：招募中立战斗单位。
    MercenaryCamp,
    /// 地精实验室：购买 / 使用地精单位与服务。
    GoblinLaboratory,
    /// 市场：资源 / 物品兑换。
    Market,
    /// 泉水：范围内恢复生命 / 法力。
    Fountain,
    /// 巨龙栖地：招募大型单位。
    DragonRoost,
    /// 船坞：提供运输（位置转移）。
    Shipyard,
    /// 传送门：单位位置转移。
    Portal,
}

impl NeutralBuildingKind {
    /// 全部 8 类稳定顺序（新增类别只追加，不改既有码）。
    pub const ALL: [Self; 8] = [
        Self::Tavern,
        Self::MercenaryCamp,
        Self::GoblinLaboratory,
        Self::Market,
        Self::Fountain,
        Self::DragonRoost,
        Self::Shipyard,
        Self::Portal,
    ];

    /// 稳定单字节编码，值域固定为 1..=8。
    pub const fn code(self) -> u8 {
        match self {
            Self::Tavern => 1,
            Self::MercenaryCamp => 2,
            Self::GoblinLaboratory => 3,
            Self::Market => 4,
            Self::Fountain => 5,
            Self::DragonRoost => 6,
            Self::Shipyard => 7,
            Self::Portal => 8,
        }
    }

    /// 从显式编码还原；非法值返回 `None`（不静默回落）。
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Tavern),
            2 => Some(Self::MercenaryCamp),
            3 => Some(Self::GoblinLaboratory),
            4 => Some(Self::Market),
            5 => Some(Self::Fountain),
            6 => Some(Self::DragonRoost),
            7 => Some(Self::Shipyard),
            8 => Some(Self::Portal),
            _ => None,
        }
    }

    /// 定义层数据驱动：该类别是否支持某交互服务。
    /// MUST NOT 用建筑名 / DefId 数值特判（R9.1 参考对照口径）。
    pub const fn supports(self, service: NeutralService) -> bool {
        matches!(
            (self, service),
            (Self::Tavern, NeutralService::RecruitHero)
                | (Self::MercenaryCamp, NeutralService::RecruitMercenary)
                | (Self::GoblinLaboratory, NeutralService::PurchaseGoblin)
                | (Self::Market, NeutralService::TradeResource)
                | (Self::Fountain, NeutralService::RestoreFountain)
                | (Self::DragonRoost, NeutralService::RecruitDragon)
                | (Self::Shipyard, NeutralService::BoardTransport)
                | (Self::Portal, NeutralService::UsePortal)
        )
    }
}

/// 中立建筑交互服务（R9，8 类动作）。定义层枚举，命令面按码编码。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum NeutralService {
    /// 酒馆招募中立英雄（真生成单位）。
    RecruitHero,
    /// 雇佣兵营地招募（真生成单位）。
    RecruitMercenary,
    /// 地精实验室购买（真生成单位）。
    PurchaseGoblin,
    /// 市场资源兑换（真改黄金 / 木材）。
    TradeResource,
    /// 泉水恢复（真改生命）。
    RestoreFountain,
    /// 巨龙栖地招募（真生成单位）。
    RecruitDragon,
    /// 船坞运输（真改位置）。
    BoardTransport,
    /// 传送门位置转移（真改位置）。
    UsePortal,
}

impl NeutralService {
    /// 全部 8 类稳定顺序。
    pub const ALL: [Self; 8] = [
        Self::RecruitHero,
        Self::RecruitMercenary,
        Self::PurchaseGoblin,
        Self::TradeResource,
        Self::RestoreFountain,
        Self::RecruitDragon,
        Self::BoardTransport,
        Self::UsePortal,
    ];

    /// 稳定单字节编码，值域固定为 1..=8。
    pub const fn code(self) -> u8 {
        match self {
            Self::RecruitHero => 1,
            Self::RecruitMercenary => 2,
            Self::PurchaseGoblin => 3,
            Self::TradeResource => 4,
            Self::RestoreFountain => 5,
            Self::RecruitDragon => 6,
            Self::BoardTransport => 7,
            Self::UsePortal => 8,
        }
    }

    /// 从显式编码还原；非法值返回 `None`。
    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::RecruitHero),
            2 => Some(Self::RecruitMercenary),
            3 => Some(Self::PurchaseGoblin),
            4 => Some(Self::TradeResource),
            5 => Some(Self::RestoreFountain),
            6 => Some(Self::RecruitDragon),
            7 => Some(Self::BoardTransport),
            8 => Some(Self::UsePortal),
            _ => None,
        }
    }

    /// 该服务是否「真生成单位」（招募 / 购买类）。
    pub const fn spawns_unit(self) -> bool {
        matches!(
            self,
            Self::RecruitHero | Self::RecruitMercenary | Self::PurchaseGoblin | Self::RecruitDragon
        )
    }

    /// 该服务是否「真改单位位置」（运输 / 传送类）。
    pub const fn transfers_unit(self) -> bool {
        matches!(self, Self::BoardTransport | Self::UsePortal)
    }
}

// ---------------------------------------------------------------------------
// 定义层：四族单位角色
// ---------------------------------------------------------------------------

/// 四族单位 / 建筑的定义层角色登记（R2 / R4.6 / R1.2 / R1.5）。
///
/// 由 app 层从本机导出 SLK 列注入：`slot` 取 `race` 列的稳定映射、
/// `is_building` 取 `spd == 0`（定点注入值）、其余标志取可选角色表。
/// 代码只含列名映射逻辑，不含任何具体族名 / 单位名 / rawcode（ADR 0001）。
/// 显式逐字段编码进 `compute_defs_hash`，注入变化即改变
/// `defs_hash` / `content_hash`（ADR 0004）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FactionUnitRole {
    /// 四族席位（`FactionSlot::ALL` 四席位 + `Neutral` 归并非四族）。
    pub slot: FactionSlot,
    /// 冻结的建筑分类，不使用建筑名称白名单。
    pub is_building: bool,
    /// 建造是否 MUST 落在腐地格（R4.6，数据驱动）。
    pub requires_blight: bool,
    /// 是否可拔根移动的古树（R1.2，数据驱动）。
    pub uprootable: bool,
    /// 是否工人（采集 / 建造主体）。
    pub is_worker: bool,
    /// 是否亡灵分类（`UnitBalance.type` 分类词派生，非 race；C10 极性用）。
    pub is_undead: bool,
}

/// 定义层哈希：四族角色登记按稳定 `DefId` 顺序显式小端编码。
/// 供 [`crate::gameplay::FrozenDefinitions`] 的 `compute_defs_hash` 调用。
pub fn hash_faction_unit_roles(hasher: &mut StateHasher, table: &BTreeMap<DefId, FactionUnitRole>) {
    hasher.write_u64(table.len() as u64);
    for (&def_id, role) in table {
        hasher.write_u32(def_id);
        hasher.write_u8(role.slot.code());
        hasher.write_u8(u8::from(role.is_building));
        hasher.write_u8(u8::from(role.requires_blight));
        hasher.write_u8(u8::from(role.uprootable));
        hasher.write_u8(u8::from(role.is_worker));
        hasher.write_u8(u8::from(role.is_undead));
    }
}

/// 定义层哈希：8 类中立建筑类别登记按稳定 `DefId` 顺序显式小端编码。
/// 供 [`crate::gameplay::FrozenDefinitions`] 的 `compute_defs_hash` 调用。
pub fn hash_neutral_building_categories(
    hasher: &mut StateHasher,
    table: &BTreeMap<DefId, NeutralBuildingKind>,
) {
    hasher.write_u64(table.len() as u64);
    for (&def_id, &kind) in table {
        hasher.write_u32(def_id);
        hasher.write_u8(kind.code());
    }
}

/// 中立建筑实例定义（定义层注入段，按实例索引登记，R9）。
///
/// 由 app 层从本机导出的可选角色表构造：`def_id` 指向注入的单位定义，
/// 类别由 [`crate::gameplay::FrozenDefinitions::neutral_building_kind`]
/// 按 `def_id` 查表（数据驱动、非名字白名单）；`provided_unit_def` 是招募
/// 类服务产出的单位定义（从注入 `units` 查真实数值），`service_amount`
/// 是兑换 / 恢复 / 服务量，`x` / `y` 是 Q47.16 raw 冻结坐标。全部为整数、
/// 零文件 IO、不含任何导出真值 / 单位名 / rawcode（ADR 0001 / 0004）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeutralBuildingInstance {
    pub def_id: DefId,
    pub provided_unit_def: DefId,
    pub service_amount: i64,
    pub x: i64,
    pub y: i64,
}

/// 定义层哈希：中立建筑实例段按稳定索引顺序显式小端编码。
/// 注入变化即改变 `defs_hash` / `content_hash`（ADR 0004）。
pub fn hash_neutral_building_instances(
    hasher: &mut StateHasher,
    table: &BTreeMap<u32, NeutralBuildingInstance>,
) {
    hasher.write_u64(table.len() as u64);
    for (&index, inst) in table {
        hasher.write_u32(index);
        hasher.write_u32(inst.def_id);
        hasher.write_u32(inst.provided_unit_def);
        hasher.write_i64(inst.service_amount);
        hasher.write_i64(inst.x);
        hasher.write_i64(inst.y);
    }
}

// ---------------------------------------------------------------------------
// 权威运行态
// ---------------------------------------------------------------------------

/// 单个已登记中立建筑（保留 ID 段，无主、不可移动、可交互）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeutralBuildingRecord {
    /// 该建筑对应的单位定义（注入来源，供只读表现层派生）。
    pub def_id: DefId,
    /// 定义层类别（数据驱动分发，非名字特判）。
    pub kind: NeutralBuildingKind,
    /// 位置（Q47.16 raw，冻结输入，仅交互距离判据用）。
    pub x: i64,
    pub y: i64,
    /// 招募类服务产出的单位定义 ID（从注入 `units` 查真实数值）。
    pub provided_unit_def: DefId,
    /// 兑换 / 恢复 / 服务量（由装配层从注入定义派生）。
    pub service_amount: i64,
}

/// 单次招募 / 购买服务真实生成的单位登记。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeutralSpawnRecord {
    /// 触发服务。
    pub service: NeutralService,
    /// 交互的中立建筑。
    pub building: EntityId,
    /// 结算整数帧号。
    pub frame: u64,
    /// 产出单位的定义 ID（从注入 `units` 查真实数值）。
    pub unit_def: DefId,
}

/// 市场兑换的资源净变化登记（R9.3 走既有资源结算）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct NeutralTradeRecord {
    pub gold_delta: i64,
    pub lumber_delta: i64,
}

/// 单条中立建筑交互事实（稳定 `seq` 顺序，只读表现层按实体查表）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NeutralFact {
    pub seq: u64,
    pub frame: u64,
    pub entity: EntityId,
    pub service: NeutralService,
}

/// 四族建造约束 + 8 类中立建筑交互的顶层权威运行态。
///
/// 挂在 `WorldGameplayState` 内，全落 `BTreeMap` 稳定序、按稳定
/// `EntityId` / `DefId` 顺序遍历；字段顺序与
/// [`Self::first_difference`] 完全一致（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
/// 无 `HashMap` 迭代、无 `f32` / `f64`、无墙钟、无独立随机源。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct NeutralBuildingState {
    /// 已登记中立建筑（保留 ID 段，无主、不可移动，R9.1 / R1.4）。
    pub registered: BTreeMap<EntityId, NeutralBuildingRecord>,
    /// 招募 / 购买服务真实生成的单位（R9 酒馆 / 雇佣兵 / 实验室 / 巨龙）。
    pub spawned: BTreeMap<EntityId, NeutralSpawnRecord>,
    /// 泉水恢复累计（真改生命，R9 泉水）。
    pub restored: BTreeMap<EntityId, i64>,
    /// 市场兑换资源净变化累计（真改资源，R9 市场）。
    pub trades: BTreeMap<EntityId, NeutralTradeRecord>,
    /// 传送 / 运输位置转移计数（R9 船坞 / 传送门）。
    pub transfers: BTreeMap<EntityId, u32>,
    /// 每个建筑的交互次数（稳定 `EntityId` 键）。
    pub interactions: BTreeMap<EntityId, u32>,
    /// R4.6 建造约束拒绝计数（定义层腐地约束真参与结算的证据）。
    pub placement_rejections: BTreeMap<DefId, u32>,
    /// 幂等事实登记（稳定 `seq` 顺序）。
    pub facts: BTreeMap<u64, NeutralFact>,
    /// 下一个事实序号。
    pub next_fact_seq: u64,
}

/// 全部进入哈希 / 快照 / 差异诊断的字段名（稳定顺序）。
/// 供反向验证枚举，MUST NOT 含 fog / 表现层派生字段。
pub const NEUTRAL_HASHED_FIELDS: &[&str] = &[
    "neutral_registered",
    "neutral_spawned",
    "neutral_restored",
    "neutral_trades",
    "neutral_transfers",
    "neutral_interactions",
    "neutral_placement_rejections",
    "neutral_facts",
    "neutral_next_fact_seq",
];

impl NeutralBuildingState {
    /// 全部权威状态显式小端编码进 FNV-1a；字段顺序与
    /// [`Self::first_difference`] 完全一致。新增字段 MUST 同步接入本方法、
    /// `first_difference()` 与快照（`CODEBUDDY.md §5` 硬门禁）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.registered.len() as u64);
        for (&id, rec) in &self.registered {
            hasher.write_u64(id.value());
            hasher.write_u32(rec.def_id);
            hasher.write_u8(rec.kind.code());
            hasher.write_i64(rec.x);
            hasher.write_i64(rec.y);
            hasher.write_u32(rec.provided_unit_def);
            hasher.write_i64(rec.service_amount);
        }

        hasher.write_u64(self.spawned.len() as u64);
        for (&id, rec) in &self.spawned {
            hasher.write_u64(id.value());
            hasher.write_u8(rec.service.code());
            hasher.write_u64(rec.building.value());
            hasher.write_u64(rec.frame);
            hasher.write_u32(rec.unit_def);
        }

        hasher.write_u64(self.restored.len() as u64);
        for (&id, &amount) in &self.restored {
            hasher.write_u64(id.value());
            hasher.write_i64(amount);
        }

        hasher.write_u64(self.trades.len() as u64);
        for (&id, rec) in &self.trades {
            hasher.write_u64(id.value());
            hasher.write_i64(rec.gold_delta);
            hasher.write_i64(rec.lumber_delta);
        }

        hasher.write_u64(self.transfers.len() as u64);
        for (&id, &count) in &self.transfers {
            hasher.write_u64(id.value());
            hasher.write_u32(count);
        }

        hasher.write_u64(self.interactions.len() as u64);
        for (&id, &count) in &self.interactions {
            hasher.write_u64(id.value());
            hasher.write_u32(count);
        }

        hasher.write_u64(self.placement_rejections.len() as u64);
        for (&def_id, &count) in &self.placement_rejections {
            hasher.write_u32(def_id);
            hasher.write_u32(count);
        }

        hasher.write_u64(self.facts.len() as u64);
        for (&seq, fact) in &self.facts {
            hasher.write_u64(seq);
            hasher.write_u64(fact.frame);
            hasher.write_u64(fact.entity.value());
            hasher.write_u8(fact.service.code());
        }
        hasher.write_u64(self.next_fact_seq);
    }

    /// 按同一稳定顺序返回首个差异字段名，便于 desync 诊断（ADR 0002 §6）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.registered != other.registered {
            return Some("neutral_registered");
        }
        if self.spawned != other.spawned {
            return Some("neutral_spawned");
        }
        if self.restored != other.restored {
            return Some("neutral_restored");
        }
        if self.trades != other.trades {
            return Some("neutral_trades");
        }
        if self.transfers != other.transfers {
            return Some("neutral_transfers");
        }
        if self.interactions != other.interactions {
            return Some("neutral_interactions");
        }
        if self.placement_rejections != other.placement_rejections {
            return Some("neutral_placement_rejections");
        }
        if self.facts != other.facts {
            return Some("neutral_facts");
        }
        if self.next_fact_seq != other.next_fact_seq {
            return Some("neutral_next_fact_seq");
        }
        None
    }

    /// 登记一条幂等事实（稳定 `seq` 顺序，无 payload 游戏状态）。
    pub fn record_fact(&mut self, frame: u64, entity: EntityId, service: NeutralService) {
        let seq = self.next_fact_seq;
        self.facts.insert(
            seq,
            NeutralFact {
                seq,
                frame,
                entity,
                service,
            },
        );
        self.next_fact_seq = seq.saturating_add(1);
    }

    /// 由冻结定义层的中立建筑实例段投影权威运行态初值（R9.1 / ADR 0004）。
    ///
    /// 与 `item_shop.initialize_stock` 同精神：定义层内容（联机两端一致、
    /// 进 `defs_hash`）投影成权威运行态初值。类别按 `def_id` 查定义层登记，
    /// 未登记类别的实例显式跳过（不静默放行、不臆造类别）。实例 EntityId
    /// 用 `NEUTRAL_BUILDING_ID_BASE + index` 保留段：无主、不可移动，
    /// MUST NOT 响应 `Move`（R1.4 / R9.1）。
    pub fn initialize_from_definitions(
        &mut self,
        instances: &BTreeMap<u32, NeutralBuildingInstance>,
        categories: &BTreeMap<DefId, NeutralBuildingKind>,
    ) {
        for (&index, inst) in instances {
            let Some(&kind) = categories.get(&inst.def_id) else {
                continue;
            };
            let Some(id) = EntityId::new(NEUTRAL_BUILDING_ID_BASE.saturating_add(u64::from(index)))
            else {
                continue;
            };
            self.registered.insert(
                id,
                NeutralBuildingRecord {
                    def_id: inst.def_id,
                    kind,
                    x: inst.x,
                    y: inst.y,
                    provided_unit_def: inst.provided_unit_def,
                    service_amount: inst.service_amount,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_codes_are_stable_and_round_trip() {
        for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
            let code = (index + 1) as u8;
            assert_eq!(kind.code(), code);
            assert_eq!(NeutralBuildingKind::from_code(code), Some(*kind));
        }
        for (index, service) in NeutralService::ALL.iter().enumerate() {
            let code = (index + 1) as u8;
            assert_eq!(service.code(), code);
            assert_eq!(NeutralService::from_code(code), Some(*service));
        }
        assert_eq!(NeutralBuildingKind::from_code(0), None);
        assert_eq!(NeutralBuildingKind::from_code(9), None);
        assert_eq!(NeutralService::from_code(9), None);
    }

    #[test]
    fn each_kind_supports_exactly_its_service() {
        for (kind, service) in NeutralBuildingKind::ALL
            .iter()
            .zip(NeutralService::ALL.iter())
        {
            assert!(kind.supports(*service));
            // 定义层数据驱动：类别与错配服务 MUST 拒绝。
            let mismatched = NeutralService::ALL
                .iter()
                .copied()
                .find(|candidate| candidate != service)
                .unwrap();
            assert!(!kind.supports(mismatched));
        }
    }

    #[test]
    fn state_hash_is_sensitive_to_every_field() {
        let base = NeutralBuildingState::default();
        let mut hasher = StateHasher::new();
        base.hash(&mut hasher);
        let baseline = hasher.finish();

        let id = EntityId::new(NEUTRAL_BUILDING_ID_BASE + 1).unwrap();
        let unit = EntityId::new(1).unwrap();
        let role = NeutralBuildingRecord {
            def_id: 42,
            kind: NeutralBuildingKind::Tavern,
            x: 0,
            y: 0,
            provided_unit_def: 42,
            service_amount: 10,
        };
        let spawn = NeutralSpawnRecord {
            service: NeutralService::RecruitHero,
            building: id,
            frame: 3,
            unit_def: 42,
        };

        // 逐字段注入差异，每个 MUST 改变状态哈希。
        let mut variants: Vec<NeutralBuildingState> = Vec::new();
        let mut v = base.clone();
        v.registered.insert(id, role);
        variants.push(v);
        let mut v = base.clone();
        v.spawned.insert(unit, spawn);
        variants.push(v);
        let mut v = base.clone();
        v.restored.insert(unit, 25);
        variants.push(v);
        let mut v = base.clone();
        v.trades.insert(
            unit,
            NeutralTradeRecord {
                gold_delta: -10,
                lumber_delta: 10,
            },
        );
        variants.push(v);
        let mut v = base.clone();
        v.transfers.insert(unit, 1);
        variants.push(v);
        let mut v = base.clone();
        v.interactions.insert(id, 1);
        variants.push(v);
        let mut v = base.clone();
        v.placement_rejections.insert(42, 1);
        variants.push(v);
        let mut v = base.clone();
        v.record_fact(7, unit, NeutralService::UsePortal);
        variants.push(v);
        let mut v = base.clone();
        v.next_fact_seq = 9;
        variants.push(v);

        assert_eq!(variants.len(), NEUTRAL_HASHED_FIELDS.len());
        for (index, variant) in variants.iter().enumerate() {
            let mut h = StateHasher::new();
            variant.hash(&mut h);
            assert_ne!(
                h.finish(),
                baseline,
                "reason=field_{}_must_enter_hash",
                NEUTRAL_HASHED_FIELDS[index]
            );
            assert_eq!(
                base.first_difference(variant),
                Some(NEUTRAL_HASHED_FIELDS[index]),
                "reason=first_difference_locates_field_{}",
                index
            );
        }
    }

    #[test]
    fn initialize_from_definitions_registers_only_categorized_instances() {
        let mut instances = BTreeMap::new();
        instances.insert(
            0,
            NeutralBuildingInstance {
                def_id: 42,
                provided_unit_def: 77,
                service_amount: 25,
                x: 100,
                y: 200,
            },
        );
        // 未登记类别的实例 MUST 被跳过，不静默放行。
        instances.insert(
            1,
            NeutralBuildingInstance {
                def_id: 43,
                provided_unit_def: 0,
                service_amount: 0,
                x: 0,
                y: 0,
            },
        );
        let mut categories = BTreeMap::new();
        categories.insert(42, NeutralBuildingKind::Fountain);

        let mut state = NeutralBuildingState::default();
        state.initialize_from_definitions(&instances, &categories);
        assert_eq!(state.registered.len(), 1);
        let id = EntityId::new(NEUTRAL_BUILDING_ID_BASE).unwrap();
        let record = state.registered.get(&id).unwrap();
        assert_eq!(record.kind, NeutralBuildingKind::Fountain);
        assert_eq!(record.provided_unit_def, 77);
        assert_eq!(record.service_amount, 25);
        assert_eq!((record.x, record.y), (100, 200));
    }

    #[test]
    fn neutral_building_instances_hash_is_content_sensitive() {
        let mut instances = BTreeMap::new();
        let mut h0 = StateHasher::new();
        hash_neutral_building_instances(&mut h0, &instances);
        let empty = h0.finish();
        instances.insert(
            1,
            NeutralBuildingInstance {
                def_id: 7,
                provided_unit_def: 8,
                service_amount: 9,
                x: 10,
                y: 11,
            },
        );
        let mut h1 = StateHasher::new();
        hash_neutral_building_instances(&mut h1, &instances);
        assert_ne!(empty, h1.finish());
    }

    #[test]
    fn definition_hash_segments_are_content_sensitive() {
        let mut roles = BTreeMap::new();
        let mut h0 = StateHasher::new();
        hash_faction_unit_roles(&mut h0, &roles);
        let empty = h0.finish();
        roles.insert(
            7u32,
            FactionUnitRole {
                slot: FactionSlot::Third,
                is_building: true,
                requires_blight: true,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        );
        let mut h1 = StateHasher::new();
        hash_faction_unit_roles(&mut h1, &roles);
        assert_ne!(empty, h1.finish());

        let mut cats = BTreeMap::new();
        let mut c0 = StateHasher::new();
        hash_neutral_building_categories(&mut c0, &cats);
        let empty = c0.finish();
        cats.insert(7u32, NeutralBuildingKind::Fountain);
        let mut c1 = StateHasher::new();
        hash_neutral_building_categories(&mut c1, &cats);
        assert_ne!(empty, c1.finish());
    }
}
