//! P5 玩法系统：冻结内容定义、统一结算、技能三层扩展与可保存运行态。
//!
//! 本模块只提供纯整数的数据结构与确定性规则，不读取文件、不依赖
//! `w3-content` / 渲染 / 网络，也不持有闭包或活动对象。所有权威状态
//! 都可由显式数据重建，并同时进入状态哈希与快照（ADR 0002）。
//!
//! 设计要点：
//! - 冻结定义在对局创建时校验并冻结，类别内 ID 唯一，运行期无可变 API。
//! - 生命 / 法力 / 伤害 / 治疗 / Buff / 属性修正由 [`Settlement`] 单一所有者处理。
//! - 技能采用「模板 / 效果组合 / 按行为 ID 注册」三层扩展；M6 起脚本决策由独立整数 VM 模块承接。
//! - 玩家与 AI 命令共用 [`GameplayCommand`] 的校验与执行入口，AI 每帧确定性重算，
//!   内部 AI 命令不写回命令队列，重放只注入外部命令。

#[path = "gameplay_meta_slots.rs"]
mod meta_slots;

#[path = "gameplay_truth_tables.rs"]
mod truth_tables;

#[path = "ai_difficulty_injection.rs"]
mod difficulty_injection;

pub use truth_tables::{AiTruthDefinitions, UnitCostDef, UpgradeCostDef};

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::OnceLock;

use crate::ability_aura_deep_effects::{AuraDeepLedger, aura_state_first_difference};
use crate::ability_cast_context_actions::CastActionRuntimeState;
use crate::ability_runtime::AbilityRosterRuntimeState;
use crate::ability_system::{
    AbilitySystemConstants, AbilitySystemDefinitions, AbilitySystemState, BuffCategory,
};
use crate::ai_difficulty_rules::AiDifficulty;
use crate::creep::{
    CampScript, CreepConstants, DropTable, NeutralCategory, SYNTHETIC_CREEP_CONSTANTS,
};
pub use crate::effect_kind::{EffectKind, decode_effect_kind, effect_kind_code};
use crate::entity::EntityId;
use crate::faction_mechanics::{
    FactionMechanicsConstants, RegenCondition, SYNTHETIC_FACTION_MECHANICS, hash_regen_conditions,
};
use crate::faction_neutral::{
    FactionUnitRole, NeutralBuildingInstance, NeutralBuildingKind, NeutralBuildingState,
    hash_faction_unit_roles, hash_neutral_building_categories, hash_neutral_building_instances,
};
use crate::frame::Frame;
use crate::item_shop::{ItemShopConstants, ItemShopDefinitions};
use crate::jass_vm::{JassScriptDefinitions, hash_jass_scripts};
use crate::melee_mechanisms::MeleeMechanismsConstants;
use crate::state_hash::StateHasher;
use crate::static_placement::{StaticPlacement, hash_static_placements};

/// 冻结定义内容哈希的版本域分隔；编码变化时递增。
pub const CONTENT_HASH_SCHEMA: u64 = 1;

/// C3：行为组合位 → `EffectKind` 的固定位表（合成原创结构码，不携带
/// 任何 MPQ 派生名称 / 四字符 rawcode / 数值真值）。位号与
/// `w3-content` 的 `BEHAVIOR_BIT_*` 常量逐位一致，由回归断言守住。
pub const ABILITY_BEHAVIOR_BITS: [(u64, EffectKind); 7] = [
    (1 << 0, EffectKind::Damage),
    (1 << 1, EffectKind::SummonUnit),
    (1 << 2, EffectKind::Dispel),
    (1 << 3, EffectKind::Reveal),
    (1 << 4, EffectKind::AreaDamage),
    (1 << 5, EffectKind::PointTarget),
    (1 << 6, EffectKind::Channel),
];

/// 内容定义 ID。
pub type DefId = u32;

/// 玩家编号（命令排序键中的 `PlayerId`），内核以 `u8` 承载。
/// [`crate::creep::NEUTRAL_OWNER`]（0）是中立哨兵，不是可玩席。
pub type PlayerId = u8;

// ---------------------------------------------------------------------------
// 英雄复活冻结常量（P8.5a / Q3）
// ---------------------------------------------------------------------------

/// 祭坛英雄复活的冻结常量集合（全为合成 / 原创编译期整数常量 `[待核]`）。
///
/// 所有字段都是编译期整数，不含 `f64`、MPQ 派生数据、真实导出 JSON、
/// 参考项目单位名或 rawcode。费用按「基数 + 等级系数 → 绝对上限」表驱动
/// 计算。P18 起祭坛复活与酒馆买活的参数 / 命令分离已落地：祭坛复活沿用
/// 本套常量、`ReviveHero` 命令与队列恢复满生命 / 满法力；酒馆买活走
/// `BuybackHero` 命令与独立的 `BuybackConstants`，以半血无蓝入场，
/// MUST NOT 串用本套恢复百分比 / 费用参数（R6.3 / `design.md` G4）。
/// 改任一常量即改变 [`FrozenDefinitions::content_hash`]，进而改变快照头部。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReviveConstants {
    /// 复活黄金基数。
    pub gold_base: i64,
    /// 每英雄等级的黄金系数。
    pub gold_per_level: i64,
    /// 黄金绝对上限。
    pub gold_cap: i64,
    /// 复活木材基数。
    pub lumber_base: i64,
    /// 每英雄等级的木材系数。
    pub lumber_per_level: i64,
    /// 木材绝对上限。
    pub lumber_cap: i64,
    /// 复活占用的人口（恢复既有实体、不新增实体，合成约定取 0）。
    pub food_cost: i64,
    /// 复活时间基数（30 Hz 整数帧）。
    pub frames_base: u32,
    /// 每英雄等级的复活时间系数（整数帧）。
    pub frames_per_level: u32,
    /// 复活时间绝对上限（整数帧）。
    pub frames_cap: u32,
    /// 复活恢复生命的整数百分比（100 表示满生命）。
    pub hp_restore_percent: i64,
    /// 复活恢复法力的整数百分比（100 表示满法力）。
    pub mana_restore_percent: i64,
}

/// 合成 / 原创的复活冻结常量 `[待核]`；数值不冒充经典规则、不来自任何资产。
pub const SYNTHETIC_REVIVE_CONSTANTS: ReviveConstants = ReviveConstants {
    gold_base: 100,
    gold_per_level: 25,
    gold_cap: 400,
    lumber_base: 20,
    lumber_per_level: 5,
    lumber_cap: 100,
    food_cost: 0,
    frames_base: 60,
    frames_per_level: 15,
    frames_cap: 300,
    hp_restore_percent: 100,
    mana_restore_percent: 100,
};

impl Default for ReviveConstants {
    fn default() -> Self {
        SYNTHETIC_REVIVE_CONSTANTS
    }
}

/// 一次复活按英雄等级确定性结算出的费用与时间（全整数）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReviveCost {
    pub gold: i64,
    pub lumber: i64,
    pub food: i64,
    pub frames: u32,
}

impl ReviveConstants {
    /// 「基数 + 等级系数 → 绝对上限」表驱动计算；`i128` 中间量防溢出，
    /// 整数除法向零截断，绝不引入浮点（ADR 0002 §1）。
    pub fn cost(&self, level: u32) -> ReviveCost {
        let step = i128::from(level.saturating_sub(1));
        let clamp_gold = |base: i64, per: i64, cap: i64| -> i64 {
            let raw = i128::from(base) + i128::from(per) * step;
            raw.min(i128::from(cap)).max(0) as i64
        };
        let clamp_frames = |base: u32, per: u32, cap: u32| -> u32 {
            let raw = i128::from(base) + i128::from(per) * step;
            raw.min(i128::from(cap)).max(1) as u32
        };
        ReviveCost {
            gold: clamp_gold(self.gold_base, self.gold_per_level, self.gold_cap),
            lumber: clamp_gold(self.lumber_base, self.lumber_per_level, self.lumber_cap),
            food: self.food_cost,
            frames: clamp_frames(self.frames_base, self.frames_per_level, self.frames_cap),
        }
    }

    /// 显式小端编码进定义哈希；任一常量变化都改变结果。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_i64(self.gold_base);
        hasher.write_i64(self.gold_per_level);
        hasher.write_i64(self.gold_cap);
        hasher.write_i64(self.lumber_base);
        hasher.write_i64(self.lumber_per_level);
        hasher.write_i64(self.lumber_cap);
        hasher.write_i64(self.food_cost);
        hasher.write_u32(self.frames_base);
        hasher.write_u32(self.frames_per_level);
        hasher.write_u32(self.frames_cap);
        hasher.write_i64(self.hp_restore_percent);
        hasher.write_i64(self.mana_restore_percent);
    }
}

/// 按整数百分比恢复数值（复活生命 / 法力用），`i128` 中间量、全整数。
pub fn restore_by_percent(max_value: i64, percent: i64) -> i64 {
    let cap = i128::from(max_value.max(0));
    let scaled = cap * i128::from(percent) / 100;
    scaled.clamp(0, cap) as i64
}

// ---------------------------------------------------------------------------
// 主城升级冻结常量与等级枚举（P8.5b / Q3 / D2）
// ---------------------------------------------------------------------------

/// 主城等级（离散 T1 / T2 / T3，R4.1 可升级两次）。
///
/// 该类型是定义层 tier 需求链、顶层权威状态与升级命令共用的离散值，
/// 全部以显式 [`TownHallTier::code`] 字节编码进入哈希 / 快照 / 命令编码，
/// 不依赖枚举判别式的内存布局，保证跨平台确定性（ADR 0002 §6）。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TownHallTier {
    /// 初始等级。
    T1,
    /// 第二次等级（第一次升级后）。
    T2,
    /// 最高等级（第二次升级后）。
    T3,
}

impl TownHallTier {
    /// 稳定的小端无关单字节编码；值域固定为 1 / 2 / 3。
    pub const fn code(self) -> u8 {
        match self {
            TownHallTier::T1 => 1,
            TownHallTier::T2 => 2,
            TownHallTier::T3 => 3,
        }
    }

    /// 从显式编码还原等级；非法值返回 `None`。供线格式整数 ↔ 枚举对齐，
    /// 避免下游各自硬编码判别式（ADR 0005 canonical 约束）。
    pub const fn from_code(code: u8) -> Option<TownHallTier> {
        match code {
            1 => Some(TownHallTier::T1),
            2 => Some(TownHallTier::T2),
            3 => Some(TownHallTier::T3),
            _ => None,
        }
    }

    /// 下一级等级；T3 为顶，返回 `None`（逐级递进，禁止跳级）。
    pub const fn successor(self) -> Option<TownHallTier> {
        match self {
            TownHallTier::T1 => Some(TownHallTier::T2),
            TownHallTier::T2 => Some(TownHallTier::T3),
            TownHallTier::T3 => None,
        }
    }
}

impl Default for TownHallTier {
    fn default() -> Self {
        TownHallTier::T1
    }
}

/// 主城升级冻结常量集合（全为合成 / 原创编译期整数常量 `[待核]`）。
///
/// 费用按「T1→T2 基础费用 + T2→T3 差价」表驱动计算，MUST NOT 把导出
/// 总价直接当升级扣款（`CLASSIC_RULES_BASELINE.md` 语义，只借机制不借值）。
/// 时间为 30 Hz 整数帧，不含 `f64` / MPQ 派生 / 真实导出 JSON / 参考项目
/// 单位名或 rawcode。改任一常量即改变 [`FrozenDefinitions::content_hash`]。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TownHallConstants {
    /// T1→T2 升级黄金基础费用。
    pub tier2_gold: i64,
    /// T1→T2 升级木材基础费用。
    pub tier2_lumber: i64,
    /// T2→T3 相对 T1→T2 的黄金差价。
    pub price_delta_gold: i64,
    /// T2→T3 相对 T1→T2 的木材差价。
    pub price_delta_lumber: i64,
    /// 每级升级时间（30 Hz 整数帧）。
    pub frames: u32,
}

/// 一次升级按目标等级确定性结算出的费用与时间（全整数）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TownHallCost {
    pub gold: i64,
    pub lumber: i64,
    pub frames: u32,
}

impl TownHallConstants {
    /// 按目标等级取费用 / 时间；T1 不是可升级目标，返回 `None`。
    /// T3 采用「基础费用 + 差价」而非绝对总价，避免把导出总价当扣款。
    pub fn cost(&self, target: TownHallTier) -> Option<TownHallCost> {
        let frames = self.frames.max(1);
        match target {
            TownHallTier::T1 => None,
            TownHallTier::T2 => Some(TownHallCost {
                gold: self.tier2_gold,
                lumber: self.tier2_lumber,
                frames,
            }),
            TownHallTier::T3 => Some(TownHallCost {
                gold: self.tier2_gold.saturating_add(self.price_delta_gold),
                lumber: self.tier2_lumber.saturating_add(self.price_delta_lumber),
                frames,
            }),
        }
    }

    /// 显式小端编码进定义哈希；任一常量变化都改变结果。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_i64(self.tier2_gold);
        hasher.write_i64(self.tier2_lumber);
        hasher.write_i64(self.price_delta_gold);
        hasher.write_i64(self.price_delta_lumber);
        hasher.write_u32(self.frames);
    }
}

/// 合成 / 原创的主城升级冻结常量 `[待核]`；数值不冒充经典规则、不来自任何资产。
pub const SYNTHETIC_TOWN_HALL_CONSTANTS: TownHallConstants = TownHallConstants {
    tier2_gold: 150,
    tier2_lumber: 100,
    price_delta_gold: 100,
    price_delta_lumber: 60,
    frames: 60,
};

impl Default for TownHallConstants {
    fn default() -> Self {
        SYNTHETIC_TOWN_HALL_CONSTANTS
    }
}

// ---------------------------------------------------------------------------
// 冻结内容定义
// ---------------------------------------------------------------------------

/// 效果定义：效果组合的基本单元。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EffectDef {
    pub kind: EffectKind,
    pub amount: i64,
    pub duration_frames: u32,
}

/// 单位定义（字段均为冻结的整数初值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UnitDef {
    pub hp: i64,
    pub mana: i64,
    pub speed_raw: i64,
    pub damage: i64,
    pub range_raw: i64,
    pub supply: i64,
    pub train_frames: u32,
}

/// 技能定义：模板参数 + 效果组合 + 注册行为 ID + 逐等级真值与语义码（C1）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AbilityDef {
    pub mana_cost: i64,
    pub cooldown_frames: u32,
    pub cast_frames: u32,
    pub behavior: DefId,
    pub effects: Vec<EffectDef>,
    /// 由本机导出 `code` 列 FNV 派生的语义码（稳定分派键，C3 消费）。
    pub semantic_code: DefId,
    /// 逐等级真值；缺表 / 合成夹具时为空向量，既有字节链逐字节不变。
    pub levels: Vec<AbilityLevelDef>,
}

/// 单等级技能真值（C1）：定宽整数与派生键，不携带任何明文字符串。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AbilityLevelDef {
    pub mana_cost: i64,
    pub cooldown_frames: u32,
    pub cast_frames: u32,
    pub duration_frames: u32,
    pub hero_duration_frames: u32,
    pub area_raw: i64,
    pub range_raw: i64,
    pub data: [i64; 9],
    /// `DataA..I` 同九列的 Q47.16 raw（C10 弹射衰减等小数真值）。
    pub data_fixed: [i64; 9],
    pub targs_mask: u64,
    pub unit_id: DefId,
    pub buff_id: DefId,
    pub effect_id: DefId,
}

/// 物品定义（属性修正）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ItemDef {
    pub hp_mod: i64,
    pub damage_mod: i64,
}

/// 升级 / 科技定义。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UpgradeDef {
    pub damage_mod: i64,
    pub hp_mod: i64,
    pub research_frames: u32,
}

/// 冻结定义集合：类别内 ID 唯一，创建后不提供任何可变 API。
///
/// 四类定义字段全部私有，外部只能读取；`hash` 在 [`FrozenDefinitions::new`]
/// 中按当前内容一次性计算，由于没有可变入口，缓存与内容始终一致。
///
/// P8.5a 追加三个私有冻结字段：`revive` 为复活常量段，`altar_defs` /
/// `hero_defs` 为定义层登记的祭坛 / 英雄类别 DefId 集合。
/// P8.5b 追加三个私有冻结字段：`town_hall` 为主城升级冻结常量段，
/// `town_hall_defs` 为定义层登记的主城类别 DefId 集合，
/// `tier_requirements` 为「二线单位 / 科技 DefId → 所需 tier」需求链。
/// P8.5c 追加野怪冻结常量段 `creep`；营地脚本 / 掉落表 / 中立类别
/// 三张自定义结构表已按 Warsmash 方案移除（真值由元数据合并层与
/// JASS VM 批次承接），消费点中性回落、不进 `compute_defs_hash`。
/// P8.5d 追加一个私有冻结字段 `item_shop`：商店货架清单 / 类别 / 价格 /
/// 回购价 / 库存上限 / 刷新间隔 / 解锁时间 / 回城施法帧 / 次数 / 拾取半径 /
/// 售卖比例 / 友方主城分类标记全为合成原创编译期整数常量 `[待核]`，
/// 经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部（Q6 / Q8）。
/// 全部编入 `compute_defs_hash`，改常量或改类别 / 脚本 / 概率条目 / 货架登记
/// 即改变 `content_hash()`（Q3 / Q8）。类别与解锁判定只查定义层数据
/// （数据驱动），MUST NOT 用建筑名字符串白名单或硬编码 DefId（R1.2 / R13.3）。
/// 注意：这些是**冻结定义层内容**，不是权威状态字段；野怪 / 营地 / 掉落 /
/// 随机码消费序列的运行态在 `CreepCampState`，物品 / 商店 / 回城的
/// 六格背包 / 库存 / 传送 / 消费序列运行态在 `ItemShopState`（D1 / D4）。
///
/// P9 追加两个私有冻结字段：`faction_mechanics` 为族特色机制 9 个
/// 合成原创编译期整数 `[待核]` 常量段，`regen_conditions` 为「`DefId`
/// → 回血条件定义层枚举」类别登记（R10.3 / 参考对照 R9）。两者经
/// `compute_defs_hash` 进入 `defs_hash` / `content_hash` 快照头部
/// （Q3' / D2）；这是**定义层内容变化**，与 Q2 新增的
/// `FactionMechanicsState` 顶层权威状态严格区分，MUST NOT 混入
/// `compute_state_hash()`。回血条件由枚举查表、MUST NOT 用族名白名单。
///
/// P11 追加一个私有冻结字段 `ability_system`：四席位技能清单、行为目录、
/// buff 分类与合成原创整数 `[待核]` 常量全部经 `compute_defs_hash` 进入
/// `defs_hash` / `content_hash` 快照头部；这是**定义层内容**，与
/// `WorldGameplayState.abilities` 的技能权威运行态严格区分，MUST NOT
/// 作为运行态字段重复进入状态哈希。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FrozenDefinitions {
    units: BTreeMap<DefId, UnitDef>,
    abilities: BTreeMap<DefId, AbilityDef>,
    items: BTreeMap<DefId, ItemDef>,
    upgrades: BTreeMap<DefId, UpgradeDef>,
    revive: ReviveConstants,
    altar_defs: BTreeSet<DefId>,
    hero_defs: BTreeSet<DefId>,
    town_hall: TownHallConstants,
    town_hall_defs: BTreeSet<DefId>,
    tier_requirements: BTreeMap<DefId, TownHallTier>,
    creep: CreepConstants,
    item_shop: ItemShopDefinitions,
    faction_mechanics: FactionMechanicsConstants,
    regen_conditions: BTreeMap<DefId, RegenCondition>,
    ability_system: AbilitySystemDefinitions,
    /// 可注入的 Melee 机制冻结常量（R5.3 / R6.1 / R6.3 / R6.5 / R7.4）。
    ///
    /// 定义层内容，注入优先、未注入回落 `SYNTHETIC_*` 默认；经
    /// `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部（ADR 0004），
    /// 联机两端不一致按既有内容身份校验显式拒绝。与每帧权威运行态
    /// `MeleeMechanismsState` 严格区分，MUST NOT 混进状态哈希。
    melee_mechanisms: MeleeMechanismsConstants,
    /// 四族单位 / 建筑角色登记（R2 / R4.6 / R1.2）。app 层从本机导出
    /// SLK 列注入；定义层内容，经 `compute_defs_hash` 进 `defs_hash` /
    /// `content_hash` 快照头（ADR 0004），联机两端不一致显式拒绝。
    faction_unit_roles: BTreeMap<DefId, FactionUnitRole>,
    /// 8 类中立建筑类别登记（R9）。app 层从本机导出的可选角色表注入；
    /// 定义层内容，经 `compute_defs_hash` 进 `defs_hash` / `content_hash`
    /// 快照头（ADR 0004）。判定只查本类别表、MUST NOT 用建筑名 / rawcode
    /// 白名单（R1.2 / R9.1）。
    neutral_building_categories: BTreeMap<DefId, NeutralBuildingKind>,
    /// 中立建筑实例定义段（按实例索引登记，R9）。app 层从本机导出的
    /// 可选角色表注入；定义层内容，经 `compute_defs_hash` 进 `defs_hash` /
    /// `content_hash` 快照头（ADR 0004）。创建对局时投影成
    /// `NeutralBuildingState.registered` 权威运行态初值（无主、不可移动）。
    neutral_building_instances: BTreeMap<u32, NeutralBuildingInstance>,
    /// 单位 `DefId` → (攻击类型码, 护甲类型码) 定义层表（R5.3 完整按 DefId）。
    /// app 层从本机导出的可选类型码表注入；定义层内容，经 `compute_defs_hash`
    /// 进 `defs_hash` / `content_hash` 快照头（ADR 0004），联机两端不一致
    /// 按既有内容身份校验显式拒绝。攻击结算按 `UnitState.def_id` 查本表，
    /// 未命中（含 `def_id == 0`）回落 `EntityId % LEGACY_TYPE_DERIVE_BASE`
    /// 稳定派生，保证无导出表时既有结算逐字节不变。
    unit_type_codes: BTreeMap<DefId, (u8, u8)>,
    /// 静态摆放登记段（p26 / D1）：按稳定索引顺序登记的纯整数条目，
    /// 运行时由本机合法导出数据注入，创建对局时由冻结身份派生实体、
    /// 存活归属与稳定 `EntityId` 生成顺序；静态摆放数值一律 `[待核]`，
    /// MUST NOT 把本机导出的 `f64` 坐标或真实数值冻结进编译期常量表
    /// （ADR 0001 / 0004）。空表不改变 `compute_defs_hash` 的字节链。
    static_placements: BTreeMap<u32, StaticPlacement>,
    /// M6 冻结脚本登记段（定义层内容，非每帧权威运行态）：脚本身份摘要、
    /// 原生函数登记、触发序码 → 触发器 / 入口地址、整数指令表全为运行时
    /// 由本机合法导出脚本派生的纯整数，条目数 `[待核]` 不冻结进编译期常量。
    /// 非空时经 `compute_defs_hash` 追加编码段进 `defs_hash` /
    /// `content_hash` 快照头；空段与既有四参数 `new` 字节链逐字节一致。
    /// VM 执行游标 / 消费序列 / 决策项复用既有 `AiState.pending_tasks`，
    /// MUST NOT 新增权威状态字段或混入 `compute_state_hash()`。
    jass_scripts: JassScriptDefinitions,
    /// C3 / C16 D1 行为组合位掩码注册表（定义层内容，非每帧权威运行态）。
    /// 键语义为「优先 alias 键、回落 code 键」：alias 键与 `AbilityDef`
    /// 主键同口径，code 回落键为 `definition_id("code:<code>")`，两处查表
    /// 由 `ability_conditional::behavior_mask()` 单一 helper 收口。
    /// 由本机导出 `AbilityData` 的列结构特征运行时派生，按 `DefId` 稳定序；
    /// 非空时经 `compute_defs_hash` 追加编码段进 `defs_hash` /
    /// `content_hash` 快照头，空表与既有四参数 `new` 字节链逐字节一致。
    ability_behaviors: BTreeMap<DefId, u64>,
    /// C10：`(语义码, Data 槽位) → displayName` FNV 标签（定义层内容）。
    /// 由本机导出 `AbilityMetaData` 的 `useSpecific` 组运行时派生，
    /// 非空时追加进 `compute_defs_hash`；条件规则只在本表声明所需槽位时激活。
    ability_meta_slots: BTreeMap<(DefId, u8), u64>,
    /// 近战 AI 难度的开局冻结输入（`ai-difficulty-injection` / R12.7）。
    /// 这是**定义层内容**，非空才经 `compute_defs_hash` 末尾追加独立编码段
    /// 进 `defs_hash` / `content_hash` 快照头，空段逐字节不变、既有四参数
    /// `new` 与 golden hash 不受影响；MUST NOT 进每帧
    /// `compute_state_hash()`（沿用 `jass_scripts` 字段注释口径）。注入变化
    /// 即改变内容身份，联机两端不一致按既有内容身份校验显式拒绝（ADR 0004）。
    ai_difficulty: Option<AiDifficulty>,
    /// AI 定义层三张真值表（造价 / 人口 / 生产选项，`ai-truth-definitions`）。
    /// 运行时由本机合法导出表冻结，数值 `[待核]`、MUST NOT 用编译期默认
    /// 常量伪造真值（ADR 0001 / 0004）。非空才经 `compute_defs_hash`
    /// 末尾 `0xA2` 独立编码段进入 `defs_hash` / `content_hash` 快照头；
    /// 空表逐字节不变、既有四参数 `new` 与 golden hash 不受影响。
    /// 与 `UnitDef` 分开登记，使下游既有全字段字面量夹具零改动编译。
    /// 这是**冻结定义层内容**，MUST NOT 进每帧 `compute_state_hash()`
    /// 运行态 / 快照字段集合 / `first_difference()`（ADR 0002 §6-8）。
    truth: AiTruthDefinitions,
    hash: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DefinitionError {
    DuplicateId(DefId),
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate definition id: {id}"),
        }
    }
}

impl std::error::Error for DefinitionError {}

fn insert_unique<T>(
    map: &mut BTreeMap<DefId, T>,
    entries: Vec<(DefId, T)>,
) -> Result<(), DefinitionError> {
    for (id, value) in entries {
        if map.insert(id, value).is_some() {
            return Err(DefinitionError::DuplicateId(id));
        }
    }
    Ok(())
}

fn hash_effects(hasher: &mut StateHasher, effects: &[EffectDef]) {
    hasher.write_u64(effects.len() as u64);
    for effect in effects {
        hasher.write_u8(effect_kind_code(effect.kind));
        hasher.write_i64(effect.amount);
        hasher.write_u32(effect.duration_frames);
    }
}

fn compute_defs_hash(defs: &FrozenDefinitions) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(CONTENT_HASH_SCHEMA);
    hasher.write_u64(defs.units.len() as u64);
    for (&id, def) in &defs.units {
        hasher.write_u32(id);
        hasher.write_i64(def.hp);
        hasher.write_i64(def.mana);
        hasher.write_i64(def.speed_raw);
        hasher.write_i64(def.damage);
        hasher.write_i64(def.range_raw);
        hasher.write_i64(def.supply);
        hasher.write_u32(def.train_frames);
    }
    hasher.write_u64(defs.abilities.len() as u64);
    for (&id, def) in &defs.abilities {
        hasher.write_u32(id);
        hasher.write_i64(def.mana_cost);
        hasher.write_u32(def.cooldown_frames);
        hasher.write_u32(def.cast_frames);
        hasher.write_u32(def.behavior);
        hash_effects(&mut hasher, &def.effects);
        // C1：逐等级真值与语义码只在非空时追加编码段，缺表 / 合成夹具
        // 的既有字节链逐字节不变；注入态变化即改变内容身份（ADR 0004）。
        if def.semantic_code != 0 || !def.levels.is_empty() {
            hasher.write_u32(def.semantic_code);
            hasher.write_u64(def.levels.len() as u64);
            for level in &def.levels {
                hasher.write_i64(level.mana_cost);
                hasher.write_u32(level.cooldown_frames);
                hasher.write_u32(level.cast_frames);
                hasher.write_u32(level.duration_frames);
                hasher.write_u32(level.hero_duration_frames);
                hasher.write_i64(level.area_raw);
                hasher.write_i64(level.range_raw);
                for value in level.data.iter().chain(level.data_fixed.iter()) {
                    hasher.write_i64(*value);
                }
                hasher.write_u64(level.targs_mask);
                hasher.write_u32(level.unit_id);
                hasher.write_u32(level.buff_id);
                hasher.write_u32(level.effect_id);
            }
        }
    }
    hasher.write_u64(defs.items.len() as u64);
    for (&id, def) in &defs.items {
        hasher.write_u32(id);
        hasher.write_i64(def.hp_mod);
        hasher.write_i64(def.damage_mod);
    }
    hasher.write_u64(defs.upgrades.len() as u64);
    for (&id, def) in &defs.upgrades {
        hasher.write_u32(id);
        hasher.write_i64(def.damage_mod);
        hasher.write_i64(def.hp_mod);
        hasher.write_u32(def.research_frames);
    }
    // P8.5a：复活冻结常量段编入定义哈希，改常量即改变 content_hash()。
    defs.revive.hash(&mut hasher);
    // P8.5a：祭坛 / 英雄类别登记按稳定 DefId 顺序编入（定义层数据驱动）。
    hasher.write_u64(defs.altar_defs.len() as u64);
    for &id in &defs.altar_defs {
        hasher.write_u32(id);
    }
    hasher.write_u64(defs.hero_defs.len() as u64);
    for &id in &defs.hero_defs {
        hasher.write_u32(id);
    }
    // P8.5b：主城升级冻结常量段、主城类别登记、tier 需求链编入定义哈希。
    // 任一段变化都会改变 content_hash() 并进入快照头部（D2 / Q3）。
    defs.town_hall.hash(&mut hasher);
    hasher.write_u64(defs.town_hall_defs.len() as u64);
    for &id in &defs.town_hall_defs {
        hasher.write_u32(id);
    }
    hasher.write_u64(defs.tier_requirements.len() as u64);
    for (&id, &tier) in &defs.tier_requirements {
        hasher.write_u32(id);
        hasher.write_u8(tier.code());
    }
    // P8.5c：野怪冻结常量段编入定义哈希（营地脚本 / 掉落表 / 中立类别
    // 自定义结构表已按 Warsmash 方案移除，见 ADR 0002 复核记录）。
    defs.creep.hash(&mut hasher);
    // P8.5d：商店 / 道具 / 回城冻结定义段编入定义哈希。任一段
    // （常量 / 货架 / 商店表 / 类别 / 冷却组 / 效果 / 回城卷轴登记）变化
    // 都会改变 content_hash() 并进入快照头部（Q8 / tasks 1.2 / D4）。
    defs.item_shop.hash(&mut hasher);
    // P9：族特色机制冻结常量段 + 回血条件定义层类别登记编入定义哈希。
    // 9 个整数逐字段小端编码，改任一常量 / 改任一 `DefId` 的回血条件
    // 都会改变 content_hash() 并进入快照头部（Q3' / D2 / tasks 2.3 / 2.4）。
    // 定义层内容变化与 Q2 新增权威状态严格区分，MUST NOT 进 compute_state_hash。
    defs.faction_mechanics.hash(&mut hasher);
    hash_regen_conditions(&mut hasher, &defs.regen_conditions);
    // P11：技能清单 / 行为目录 / buff 分类 / 冻结常量进入定义哈希。
    // 改任一段都会改变 content_hash() 与快照头部；这不携带运行态。
    defs.ability_system.hash(&mut hasher);
    // 可注入 Melee 机制常量段：注入值变化即改变 content_hash() / defs_hash，
    // 联机两端定义不一致由既有内容身份校验显式拒绝（ADR 0004）。
    defs.melee_mechanisms.hash(&mut hasher);
    // 四族角色 / 8 类中立建筑类别登记：注入变化即改变 defs_hash /
    // content_hash，联机两端定义不一致由既有内容身份校验显式拒绝（ADR 0004）。
    // 只追加编码段、不递增 CONTENT_HASH_SCHEMA（沿用既有追加口径），
    // 不改动 SNAPSHOT_VERSION / SIM_VERSION / PROTOCOL_VERSION。
    hash_faction_unit_roles(&mut hasher, &defs.faction_unit_roles);
    hash_neutral_building_categories(&mut hasher, &defs.neutral_building_categories);
    hash_neutral_building_instances(&mut hasher, &defs.neutral_building_instances);
    // 块三十：R5.3 单位 DefId → (攻击类型码, 护甲类型码) 定义层表编入
    // 定义哈希（追加编码段、不递增 CONTENT_HASH_SCHEMA，沿用既有追加口径）。
    // 注入变化即改变 defs_hash / content_hash 快照头，联机两端不一致按
    // 既有内容身份校验显式拒绝（ADR 0004）；该表是定义层内容，MUST NOT
    // 作为每帧权威运行态重复进入 compute_state_hash。
    hasher.write_u64(defs.unit_type_codes.len() as u64);
    for (&def_id, &(attack, armor)) in &defs.unit_type_codes {
        hasher.write_u32(def_id);
        hasher.write_u8(attack);
        hasher.write_u8(armor);
    }
    // p26 / D1：静态摆放登记段只在非空表时追加编码，空表时既有
    // `defs_hash` / `content_hash` 逐字节不变；非空表按稳定索引顺序显式
    // 小端编码，注入变化即改变内容身份、联机两端不一致显式拒绝。
    if !defs.static_placements.is_empty() {
        hash_static_placements(&mut hasher, &defs.static_placements);
    }
    // M6 / D1：脚本登记段只在非空时追加编码，缺源脚本时中性回落、
    // 既有 `defs_hash` / `content_hash` 逐字节不变；注入变化即改变内容身份。
    if !defs.jass_scripts.is_empty() {
        hash_jass_scripts(&mut hasher, &defs.jass_scripts);
    }
    // 定义哈希尾部统一外置到子模块守代码预算：C3 行为组合注册表 / C10
    // `useSpecific` 槽位规格 / `0xA1` AI 难度段按原顺序编码、字节链一字
    // 不改；新增 `0xA2` AI 定义层真值段在既有字节链**末尾**只在三张表
    // 至少一个非空时追加，空表逐字节不变、既有 golden hash 不受影响。
    // 按稳定 `DefId` 序显式小端编码，注入变化即改变内容身份、联机两端
    // 不一致按既有内容身份校验显式拒绝（ADR 0004），不递增
    // `CONTENT_HASH_SCHEMA` / `SNAPSHOT_VERSION`，不改权威运行态。
    truth_tables::hash_defs_tail(&mut hasher, defs);
    hasher.finish()
}

impl FrozenDefinitions {
    /// 校验并冻结四类定义；类别内重复 ID 直接拒绝。
    pub fn new(
        units: Vec<(DefId, UnitDef)>,
        abilities: Vec<(DefId, AbilityDef)>,
        items: Vec<(DefId, ItemDef)>,
        upgrades: Vec<(DefId, UpgradeDef)>,
    ) -> Result<Self, DefinitionError> {
        let mut defs = Self {
            units: BTreeMap::new(),
            abilities: BTreeMap::new(),
            items: BTreeMap::new(),
            upgrades: BTreeMap::new(),
            revive: ReviveConstants::default(),
            altar_defs: BTreeSet::new(),
            hero_defs: BTreeSet::new(),
            town_hall: TownHallConstants::default(),
            town_hall_defs: BTreeSet::new(),
            tier_requirements: BTreeMap::new(),
            creep: CreepConstants::default(),
            item_shop: ItemShopDefinitions::default(),
            // P9：族特色机制冻结常量段由默认合成常量初始化，让 client
            // `synthetic_definitions()` 现有 `FrozenDefinitions::new(...)`
            // 调用点零改动即可编译（Q3' / leader 跨 crate 契约）。
            // `regen_conditions` 默认空表，类别登记由可选 builder 注入。
            faction_mechanics: SYNTHETIC_FACTION_MECHANICS,
            regen_conditions: BTreeMap::new(),
            // P11：默认注入编译期合成原创技能定义，既有四参数签名不变。
            ability_system: AbilitySystemDefinitions::default(),
            // 机制常量未显式注入时回落 SYNTHETIC_* 合成占位默认（非真值）。
            melee_mechanisms: MeleeMechanismsConstants::default(),
            // 四族角色 / 中立建筑类别默认空表，由可选 builder 注入；
            // client `synthetic_definitions()` 现有四参数调用点零改动编译。
            faction_unit_roles: BTreeMap::new(),
            neutral_building_categories: BTreeMap::new(),
            neutral_building_instances: BTreeMap::new(),
            // 块三十：单位类型码表默认空表，由可选 builder 注入；client
            // `synthetic_definitions()` 四参数调用点零改动编译，空表回落派生。
            unit_type_codes: BTreeMap::new(),
            // p26 / D1：静态摆放默认空表，由可选 builder 注入；既有
            // 四参数 `new` 调用点与 `defs_hash` 逐字节不变。
            static_placements: BTreeMap::new(),
            // M6：脚本登记段默认空，由可选 builder 注入；既有四参数
            // `new` 调用点与 `defs_hash` 逐字节不变。
            jass_scripts: JassScriptDefinitions::default(),
            // C3：注册表默认空表，由可选 builder 注入；既有四参数
            // `new` 调用点与 `defs_hash` 逐字节不变。
            ability_behaviors: BTreeMap::new(),
            // C10：MetaData 槽位规格默认空表，由可选 builder 注入；
            // 既有四参数 `new` 调用点与 `defs_hash` 逐字节不变。
            ability_meta_slots: BTreeMap::new(),
            // AI 难度默认未注入（`None`），由可选 builder 注入；空段不追加
            // `compute_defs_hash` 字节，既有四参数调用点逐字节不变。
            ai_difficulty: None,
            // AI 定义层真值表默认全空，由可选 builder 注入；空表不追加
            // `compute_defs_hash` 字节，既有四参数调用点逐字节不变。
            truth: AiTruthDefinitions::default(),
            hash: 0,
        };
        insert_unique(&mut defs.units, units)?;
        insert_unique(&mut defs.abilities, abilities)?;
        insert_unique(&mut defs.items, items)?;
        insert_unique(&mut defs.upgrades, upgrades)?;
        defs.hash = compute_defs_hash(&defs);
        Ok(defs)
    }

    /// 空定义集，供未注入内容定义的现有入口使用。
    pub fn empty() -> Self {
        Self::new(Vec::new(), Vec::new(), Vec::new(), Vec::new())
            .expect("empty definitions are always valid")
    }

    /// 纯新增构造路径：注入复活冻结常量与祭坛 / 英雄类别登记，重算内容哈希。
    ///
    /// 不改动 [`FrozenDefinitions::new`] 的四参数签名，既有调用方零改动；
    /// 需要祭坛复活的装配层可链式调用本方法。类别集合是定义层数据，
    /// 判定与建筑名 / DefId 数值白名单无关（R1.2 / R13.3 / D2 / Q3）。
    pub fn with_hero_revive(
        mut self,
        revive: ReviveConstants,
        altar_defs: BTreeSet<DefId>,
        hero_defs: BTreeSet<DefId>,
    ) -> Self {
        self.revive = revive;
        self.altar_defs = altar_defs;
        self.hero_defs = hero_defs;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入主城升级冻结常量、主城类别集合与 tier 需求链，
    /// 重算内容哈希。既有四参数签名不变，需要主城升级的装配层链式调用。
    ///
    /// 类别与需求链是定义层数据（数据驱动），判定与建筑名 / DefId 数值
    /// 白名单无关（R1.2 / R13.3 / D2 / Q3）；改任一常量 / 类别 / 需求链
    /// 即改变 `content_hash()` 并进入快照头部。
    pub fn with_town_hall_upgrade(
        mut self,
        constants: TownHallConstants,
        town_hall_defs: BTreeSet<DefId>,
        tier_requirements: BTreeMap<DefId, TownHallTier>,
    ) -> Self {
        self.town_hall = constants;
        self.town_hall_defs = town_hall_defs;
        self.tier_requirements = tier_requirements;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入 P8.5c 野怪 / 营地 / 掉落冻结常量段与中立类别
    /// 登记，重算内容哈希。既有四参数签名不变，需要野怪营地的装配层链式
    /// 调用；改任一常量 / 脚本 / 概率条目 / 类别即改变 `content_hash()`。
    ///
    /// 判定只查定义层类别与 set 数据（数据驱动），MUST NOT 用建筑名字符串
    /// 白名单或硬编码 DefId；以非经典命名的 DefId 登记后仍可判定
    /// （R1.2 / R13.3 / D4 / tasks 2.3）。
    pub fn with_creep_camps(mut self, constants: CreepConstants) -> Self {
        self.creep = constants;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入 P8.5d 商店 / 道具 / 回城冻结定义段，重算内容哈希。
    ///
    /// 既有四参数签名不变，需要物品 / 商店 / 回城卷轴的装配层链式调用。
    /// 货架清单 / 类别 / 价格 / 回购价 / 库存上限 / 刷新间隔 / 解锁时间 /
    /// 回城施法帧 / 次数 / 拾取半径 / 售卖比例 / 友方主城分类标记全为
    /// 冻结定义层合成原创整数 `[待核]`；改任一段即改变 `content_hash()`
    /// 并进入快照头部（Q6 / Q8 / tasks 1.2）。判定只查定义层类别登记
    /// （数据驱动），MUST NOT 用建筑名白名单 / 硬编码 DefId / rawcode。
    pub fn with_item_shop(mut self, definitions: ItemShopDefinitions) -> Self {
        self.item_shop = definitions;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 块三十四：注入两套 `DefId` 空间的别名桥接表（整数 `item_def` →
    /// FNV 权威定义 `DefId`）。纯冻结定义层改动：重算 `compute_defs_hash`
    /// 并进入快照头部 `defs_hash`，不新增权威运行态字段 / 不改快照
    /// 形状 / 不升三版本号（ADR 0002 §6-8）。空表时内容哈希与未注入
    /// 默认逐字节一致。
    pub fn with_item_def_aliases(mut self, aliases: BTreeMap<DefId, DefId>) -> Self {
        self.item_shop.def_id_aliases = aliases;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 块三十八：注入由真实导出 `ItemData.abilList` 派生的道具效果表
    /// （R7.6 真值独立通道）。无条件调用、不依赖 `Misc/ShopShelves.json`
    /// 是否存在；空表时循环不执行、逐字节中性。已有键按 SLK 真值覆盖
    /// （开发夹具 / Misc 合成占位不优先），重算 `compute_defs_hash`。
    pub fn with_item_effects(mut self, effects: BTreeMap<DefId, EffectDef>) -> Self {
        for (def, effect) in effects {
            self.item_shop.item_effects.insert(def, effect);
        }
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入 P9 族特色机制冻结常量段，重算内容哈希。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变，未显式注入的装配层
    /// 自动使用 `SYNTHETIC_FACTION_MECHANICS` 默认值（client 零改动编译）；
    /// 内容敏感性测试可链式调用本方法注入不同常量，验证 `content_hash()`
    /// 如实变化（Q3' / tasks 2.3 / 2.4 / 4.3 反向验证）。
    pub fn with_faction_mechanics(mut self, constants: FactionMechanicsConstants) -> Self {
        self.faction_mechanics = constants;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「`DefId` → 回血条件定义层枚举」类别登记，
    /// 重算内容哈希。类别由定义层数据驱动（数据驱动），MUST NOT 用
    /// 族名白名单（R1.2 / R10.3 / 参考对照 R9）。
    pub fn with_regen_conditions(
        mut self,
        regen_conditions: BTreeMap<DefId, RegenCondition>,
    ) -> Self {
        self.regen_conditions = regen_conditions;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入 P11 技能系统冻结定义并重算内容哈希。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；未显式注入的装配层
    /// 使用默认合成原创清单 / 行为目录 / 常量。改任一段即改变
    /// `content_hash()` 与快照头部，MUST NOT 改写技能权威运行态。
    pub fn with_ability_system(mut self, definitions: AbilitySystemDefinitions) -> Self {
        self.ability_system = definitions;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入可注入的 Melee 机制冻结常量并重算内容哈希。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；未显式注入的装配层
    /// 使用 `SYNTHETIC_*` 合成占位默认（`MeleeMechanismsConstants::default()`）。
    /// 注入值经 `compute_defs_hash` 进 `content_hash()` / `defs_hash` 快照头部。
    pub fn with_melee_mechanisms(mut self, constants: MeleeMechanismsConstants) -> Self {
        self.melee_mechanisms = constants;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 全量机制常量注入：只替换 5 段**冻结常量部分**，保留全部清单 /
    /// 类别集合 / 营地脚本 / 掉落表 / 角色登记。
    ///
    /// `with_hero_revive` / `with_town_hall_upgrade` / `with_item_shop` /
    /// `with_ability_system` 会连带覆盖类别集合与合成清单，不适合「只把
    /// 本机导出机制数值注入、不改清单」的场景；本方法只改各段常量，供
    /// app 层 `freeze_definitions` 一次性注入而不破坏合成定义。未注入
    /// 字段由调用方回落 `SYNTHETIC_*`，故缺表时 `content_hash()` 与既有
    /// fallback 逐字节一致。改任一常量即改变 `defs_hash` / `content_hash`
    /// 快照头部（ADR 0004），联机两端不一致按既有内容身份校验显式拒绝。
    pub fn with_injected_constants(
        mut self,
        revive: ReviveConstants,
        town_hall: TownHallConstants,
        faction_mechanics: FactionMechanicsConstants,
        ability_system: AbilitySystemConstants,
        item_shop: ItemShopConstants,
    ) -> Self {
        self.revive = revive;
        self.town_hall = town_hall;
        self.faction_mechanics = faction_mechanics;
        self.ability_system.constants = ability_system;
        self.item_shop.constants = item_shop;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「`DefId` → 四族单位 / 建筑角色」登记，重算内容哈希。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；未显式注入的装配层
    /// 使用空表（无本机角色表时的 fallback，注释明写非真值、不改变既有行为）。
    /// 改任一角色即改变 `content_hash()` 并进入快照头部（ADR 0004）。
    pub fn with_faction_unit_roles(mut self, roles: BTreeMap<DefId, FactionUnitRole>) -> Self {
        self.faction_unit_roles = roles;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「`DefId` → 8 类中立建筑类别」登记，重算内容哈希。
    pub fn with_neutral_buildings(
        mut self,
        categories: BTreeMap<DefId, NeutralBuildingKind>,
    ) -> Self {
        self.neutral_building_categories = categories;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「实例索引 → 中立建筑实例定义」段，重算内容哈希。
    ///
    /// 创建对局时由 `RtsMatch::create_with_definitions` 投影成
    /// `NeutralBuildingState.registered` 权威运行态初值（联机两端一致、
    /// 进 `defs_hash` / `content_hash`，ADR 0004）。缺表为空集 fallback、
    /// 不改变既有行为。
    pub fn with_neutral_building_instances(
        mut self,
        instances: BTreeMap<u32, NeutralBuildingInstance>,
    ) -> Self {
        self.neutral_building_instances = instances;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「`DefId` → (攻击类型码, 护甲类型码)」定义层表，
    /// 重算内容哈希（R5.3 完整按 DefId，块三十）。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；未显式注入的装配层
    /// 使用空表（无本机类型码表时的 fallback，攻击结算回落稳定 `EntityId`
    /// 派生、既有行为逐字节不变）。改任一 `DefId` 的类型码即改变
    /// `defs_hash` / `content_hash` 并进入快照头部（ADR 0004），联机两端
    /// 定义不一致按既有内容身份校验显式拒绝。类型码是纯整数小表，
    /// MUST NOT 冒充原版字段名 / rawcode / 数值（ADR 0001）。
    pub fn with_unit_type_codes(mut self, codes: BTreeMap<DefId, (u8, u8)>) -> Self {
        self.unit_type_codes = codes;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入静态摆放登记段并重算内容哈希（p26 / D1）。
    ///
    /// 条目是运行时由本机合法导出数据冻结的纯整数（格坐标 / 归属 /
    /// `DefId`），`[待核]` 数值 MUST NOT 冻结进编译期常量表；空表与
    /// 既有四参数 [`FrozenDefinitions::new`] 的字节链一致。非空表按
    /// 稳定索引顺序编入 `defs_hash` / `content_hash`，联机两端由同一
    /// 冻结身份在 `RtsMatch` 创建时派生同一批静态摆放实体。
    pub fn with_static_placements(mut self, placements: BTreeMap<u32, StaticPlacement>) -> Self {
        self.static_placements = placements;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入运行时本机合法导出脚本派生的冻结登记段，重算内容哈希。
    ///
    /// 既有四参数 [`FrozenDefinitions::new`] 签名不变；缺源脚本不调用本
    /// builder，空段时 `compute_defs_hash` 不追加字节、既有行为逐字节不变。
    /// 身份 / 任一登记条目变化即改变 `defs_hash` / `content_hash` 并进入快照头，
    /// 联机两端定义不一致按既有内容身份校验显式拒绝（ADR 0004）。
    pub fn with_jass_scripts(mut self, scripts: JassScriptDefinitions) -> Self {
        self.jass_scripts = scripts;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// 冻结脚本登记段（只读，稳定触发序码 / 代码地址键序，M6 / D1）。
    pub fn jass_scripts(&self) -> &JassScriptDefinitions {
        &self.jass_scripts
    }

    /// C3 / C16 D1 纯新增构造路径：注入运行时由本机导出表结构特征派生的
    /// 行为组合注册表，重算内容哈希。键语义为「优先 alias 键、回落 code
    /// 键」，布局沿用 `compute_defs_hash` 既有段、键变化即如实改变内容身份。
    /// 缺源表不调用本 builder，空表时 `compute_defs_hash` 不追加字节、
    /// 既有行为逐字节不变（ADR 0004）。
    pub fn with_ability_behaviors(mut self, behaviors: BTreeMap<DefId, u64>) -> Self {
        self.ability_behaviors = behaviors;
        self.hash = compute_defs_hash(&self);
        self
    }

    /// C3 / C16 D1 行为组合注册表（只读，稳定 `DefId` 键序）。
    ///
    /// 键语义为「优先 alias 键、回落 code 键」：消费点 MUST 经
    /// `ability_conditional::behavior_mask()` 单一 helper 查表，不得另立
    /// 第二套 alias / code 判定口径（ADR 0002）。
    pub fn ability_behaviors(&self) -> &BTreeMap<DefId, u64> {
        &self.ability_behaviors
    }

    /// 静态摆放登记段（只读，稳定索引顺序，p26 / D1）。
    pub fn static_placements(&self) -> &BTreeMap<u32, StaticPlacement> {
        &self.static_placements
    }

    /// 按 `DefId` 查单位类型码（只读，R5.3）；未登记返回 `None`，由结算侧
    /// 回落稳定派生。返回值为 `(攻击类型码, 护甲类型码)` 的单字节整数对。
    pub fn combat_type_codes(&self, def_id: DefId) -> Option<(u8, u8)> {
        self.unit_type_codes.get(&def_id).copied()
    }

    /// 中立建筑实例定义段（只读，稳定实例索引顺序，R9）。
    pub fn neutral_building_instances(&self) -> &BTreeMap<u32, NeutralBuildingInstance> {
        &self.neutral_building_instances
    }

    /// 四族单位 / 建筑角色登记（只读，稳定 `DefId` 顺序，R2 / R4.6）。
    pub fn faction_unit_roles(&self) -> &BTreeMap<DefId, FactionUnitRole> {
        &self.faction_unit_roles
    }

    /// 8 类中立建筑类别登记（只读，稳定 `DefId` 顺序，R9）。
    pub fn neutral_building_categories(&self) -> &BTreeMap<DefId, NeutralBuildingKind> {
        &self.neutral_building_categories
    }

    /// 按 `DefId` 查四族角色；未登记返回 `None`（不臆造族别）。
    pub fn faction_role(&self, def_id: DefId) -> Option<FactionUnitRole> {
        self.faction_unit_roles.get(&def_id).copied()
    }

    /// R4.6 定义层驱动：该建筑是否 MUST 落在腐地格。
    pub fn requires_blight(&self, def_id: DefId) -> bool {
        self.faction_unit_roles
            .get(&def_id)
            .is_some_and(|role| role.requires_blight)
    }

    /// R1.2 定义层驱动：该 `DefId` 是否为可拔根移动的古树。
    pub fn is_uprootable(&self, def_id: DefId) -> bool {
        self.faction_unit_roles
            .get(&def_id)
            .is_some_and(|role| role.uprootable)
    }

    /// R9.1 定义层驱动：该 `DefId` 的中立建筑类别；`None` 表示非中立建筑。
    /// 判定只查类别表、MUST NOT 用建筑名 / rawcode 白名单。
    pub fn neutral_building_kind(&self, def_id: DefId) -> Option<NeutralBuildingKind> {
        self.neutral_building_categories.get(&def_id).copied()
    }

    /// R4.6 建造约束判定（真参与结算）：`requires_blight` 为真时目标格
    /// MUST 已在腐地集合内，否则拒绝放置；其余建筑不受腐地约束。
    ///
    /// 判据只查定义层角色登记 + 传入的腐地权威格集合，MUST NOT 用族名 /
    /// 建筑名 / `DefId` 数值白名单（R1.2 / R1.4 / R4.6）。
    pub fn can_place_building(
        &self,
        def_id: DefId,
        blight_cells: &BTreeSet<(i32, i32)>,
        cell_x: i32,
        cell_y: i32,
    ) -> bool {
        if self.requires_blight(def_id) {
            blight_cells.contains(&(cell_x, cell_y))
        } else {
            true
        }
    }

    /// 可注入 Melee 机制冻结常量（只读，注入优先 / 合成默认 fallback）。
    pub fn melee_mechanisms(&self) -> &MeleeMechanismsConstants {
        &self.melee_mechanisms
    }

    /// 技能系统冻结定义（只读，P11 / D1 / D3）。
    pub fn ability_system(&self) -> &AbilitySystemDefinitions {
        &self.ability_system
    }

    /// 族特色机制冻结常量段（只读，Q3'）。
    pub fn faction_mechanics(&self) -> &FactionMechanicsConstants {
        &self.faction_mechanics
    }

    /// 冻结定义层回血条件类别登记（只读，稳定 `DefId` 顺序，R10.3）。
    pub fn regen_conditions(&self) -> &BTreeMap<DefId, RegenCondition> {
        &self.regen_conditions
    }

    /// 按 `DefId` 查回血条件；未登记返回 `RegenCondition::None`。
    /// 逐 tick 查表用，非族名硬编码（R10.3 / 参考对照 R9）。
    pub fn regen_condition(&self, def_id: DefId) -> RegenCondition {
        self.regen_conditions
            .get(&def_id)
            .copied()
            .unwrap_or_default()
    }

    /// 物品 / 商店 / 回城冻结定义段（只读，Q6 / Q8）。
    pub fn item_shop(&self) -> &ItemShopDefinitions {
        &self.item_shop
    }

    /// 野怪冻结常量（只读，Q8）。
    pub fn creep_constants(&self) -> &CreepConstants {
        &self.creep
    }

    /// 冻结营地脚本登记（只读，稳定脚本 id 顺序）。
    ///
    /// 按 Warsmash 方案移除自定义结构表后恒为空；真值由后续
    /// 元数据合并层 / JASS VM 批次承接，消费点已有中性回落。
    pub fn camp_scripts(&self) -> &'static BTreeMap<u32, CampScript> {
        static EMPTY: OnceLock<BTreeMap<u32, CampScript>> = OnceLock::new();
        EMPTY.get_or_init(BTreeMap::new)
    }
    /// 按冻结脚本标识查营地脚本（Q5 `SeedCreepCamp` 命令用）。
    pub fn camp_script(&self, script_id: u32) -> Option<&CampScript> {
        self.camp_scripts().get(&script_id)
    }
    /// 冻结掉落表（只读，稳定表 id 顺序）。
    pub fn drop_tables(&self) -> &'static BTreeMap<u32, DropTable> {
        static EMPTY: OnceLock<BTreeMap<u32, DropTable>> = OnceLock::new();
        EMPTY.get_or_init(BTreeMap::new)
    }
    /// 按表 id 查冻结掉落表（表 → 互斥 set → 概率条目，R7.2 / R8.6）。
    pub fn drop_table(&self, table_id: u32) -> Option<&DropTable> {
        self.drop_tables().get(&table_id)
    }
    /// 定义层中立类别登记（只读，稳定 DefId 顺序，Q7）。
    pub fn neutral_categories(&self) -> &'static BTreeMap<DefId, NeutralCategory> {
        static EMPTY: OnceLock<BTreeMap<DefId, NeutralCategory>> = OnceLock::new();
        EMPTY.get_or_init(BTreeMap::new)
    }

    /// 该 DefId 的中立类别 / 阵营标记；`None` 表示玩家阵营普通实体。
    pub fn neutral_category(&self, def_id: DefId) -> Option<NeutralCategory> {
        self.neutral_categories().get(&def_id).copied()
    }

    /// 定义层类别驱动：该 DefId 是否被登记为中立敌对野怪（R8.1）。
    pub fn is_creep(&self, def_id: DefId) -> bool {
        self.neutral_category(def_id) == Some(NeutralCategory::CreepHostile)
    }

    /// 定义层类别驱动：该 DefId 是否被登记为无主地面物品（R1.1）。
    pub fn is_ground_item(&self, def_id: DefId) -> bool {
        self.neutral_category(def_id) == Some(NeutralCategory::GroundItemOwnerless)
    }

    /// 默认野怪冻结常量（供未显式注入的装配层使用，合成原创 `[待核]`）。
    pub fn synthetic_creep_constants() -> CreepConstants {
        SYNTHETIC_CREEP_CONSTANTS
    }

    /// 定义层类别驱动：该 DefId 是否被登记为主城（MUST NOT 用名字白名单）。
    pub fn is_town_hall(&self, def_id: DefId) -> bool {
        self.town_hall_defs.contains(&def_id)
    }

    /// 定义层需求链：该二线单位 / 科技 DefId 解锁所需的最低 tier；
    /// `None` 表示无 tier 门槛（T1 即可）。按 tier 取需求（Warsmash 语义）。
    pub fn tier_requirement(&self, def_id: DefId) -> Option<TownHallTier> {
        self.tier_requirements.get(&def_id).copied()
    }

    /// 主城升级冻结常量（只读）。
    pub fn town_hall_constants(&self) -> &TownHallConstants {
        &self.town_hall
    }

    /// 已登记的主城 DefId 集合（只读，稳定顺序）。
    pub fn town_hall_defs(&self) -> &BTreeSet<DefId> {
        &self.town_hall_defs
    }

    /// tier 需求链（只读，稳定顺序）。
    pub fn tier_requirements(&self) -> &BTreeMap<DefId, TownHallTier> {
        &self.tier_requirements
    }

    /// 定义层类别驱动：该 DefId 是否被登记为祭坛，MUST NOT 用名字白名单。
    pub fn is_altar(&self, def_id: DefId) -> bool {
        self.altar_defs.contains(&def_id)
    }

    /// 定义层类别驱动：该 DefId 是否被登记为英雄。
    pub fn is_hero(&self, def_id: DefId) -> bool {
        self.hero_defs.contains(&def_id)
    }

    /// 已登记的祭坛 DefId 集合（只读，稳定顺序）。
    pub fn altar_defs(&self) -> &BTreeSet<DefId> {
        &self.altar_defs
    }

    /// 已登记的英雄 DefId 集合（只读，稳定顺序）。
    pub fn hero_defs(&self) -> &BTreeSet<DefId> {
        &self.hero_defs
    }

    /// 复活冻结常量（只读）。
    pub fn revive_constants(&self) -> &ReviveConstants {
        &self.revive
    }

    /// 按英雄等级确定性计算复活费用（读冻结常量，不含浮点）。
    pub fn revive_cost(&self, level: u32) -> ReviveCost {
        self.revive.cost(level)
    }

    /// 冻结定义的内容哈希；该值是对局配置的一部分，进入快照头与状态哈希。
    pub fn content_hash(&self) -> u64 {
        self.hash
    }

    /// 只读视图：运行期不能替换、增删或改动任何定义。
    pub fn units(&self) -> &BTreeMap<DefId, UnitDef> {
        &self.units
    }

    pub fn abilities(&self) -> &BTreeMap<DefId, AbilityDef> {
        &self.abilities
    }

    pub fn items(&self) -> &BTreeMap<DefId, ItemDef> {
        &self.items
    }

    /// 块三十四：按结算用的 `item_def`（货架 / 道具实例 / 掉落表整数
    /// 空间）经 `ItemShopDefinitions::canonical_item_def` 对齐到 FNV
    /// 定义空间，再查 `defs.items()` 的冻结道具定义。默认空别名表时
    /// 等价于直接 `items().get(&item_def)`；注入别名后同一道具的
    /// 「定义」与「结算」两个身份归一，闭环真值注入前提。只读查询、
    /// 不写权威状态、不进状态哈希（ADR 0002）。
    pub fn item_identity(&self, item_def: DefId) -> Option<ItemDef> {
        let canonical = self.item_shop().canonical_item_def(item_def);
        self.items.get(&canonical).copied()
    }

    pub fn upgrades(&self) -> &BTreeMap<DefId, UpgradeDef> {
        &self.upgrades
    }
}

impl Default for FrozenDefinitions {
    fn default() -> Self {
        Self::empty()
    }
}

// ---------------------------------------------------------------------------
// 统一结算服务
// ---------------------------------------------------------------------------

/// 效果执行结果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EffectOutcome {
    Applied,
    NoEffect,
}

/// 可结算字段的借用视图：所有改血 / 改法力 / Buff / 属性修正经此进入。
///
/// 仅 `pub(crate)`：下游 crate 既不能构造 `Vitals`，也不能拿到内部可变引用，
/// 从而无法绕过 [`Settlement`] 直接改写权威状态。
pub(crate) struct Vitals<'a> {
    pub(crate) hp: &'a mut i64,
    pub(crate) max_hp: i64,
    pub(crate) alive: &'a mut bool,
    pub(crate) mana: &'a mut i64,
    pub(crate) buffs: &'a mut Vec<BuffInstance>,
    pub(crate) stat_mods: &'a mut StatMods,
}

/// 单一结算所有者：技能、物品、攻击都不得绕过它直接改权威字段。
/// 仅 `pub(crate)`：下游 crate 无法构造 `Vitals`、也无法调用任何结算方法。
pub(crate) struct Settlement;

impl Settlement {
    /// 费用提交事务：余额不足、费用为负或已死亡返回 false，不产生任何改动。
    pub(crate) fn commit_cost(vitals: &mut Vitals<'_>, cost: i64) -> bool {
        if !*vitals.alive || cost < 0 || *vitals.mana < cost {
            return false;
        }
        *vitals.mana -= cost;
        true
    }

    /// 伤害结算：目标已死亡或非正伤害返回 `NoEffect`，死亡时生命归零。
    pub(crate) fn damage(vitals: &mut Vitals<'_>, amount: i64) -> EffectOutcome {
        if !*vitals.alive || amount <= 0 {
            return EffectOutcome::NoEffect;
        }
        let remaining = vitals.hp.saturating_sub(amount);
        if remaining <= 0 {
            *vitals.hp = 0;
            *vitals.alive = false;
        } else {
            *vitals.hp = remaining;
        }
        EffectOutcome::Applied
    }

    /// 治疗结算：不超过生命上限，目标已死亡或未存活返回 `NoEffect`。
    pub(crate) fn heal(vitals: &mut Vitals<'_>, amount: i64) -> EffectOutcome {
        if !*vitals.alive || amount <= 0 {
            return EffectOutcome::NoEffect;
        }
        let cap = vitals.max_hp.saturating_add(vitals.stat_mods.max_hp);
        *vitals.hp = (*vitals.hp).saturating_add(amount).min(cap);
        EffectOutcome::Applied
    }

    /// 施加 Buff 实例（含眩晕），目标已死亡返回 `NoEffect`。
    pub(crate) fn buff(vitals: &mut Vitals<'_>, effect: &EffectDef) -> EffectOutcome {
        if !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        // C25：既有 Buff 链默认可驱散、整数刷新时钟中性（逐字节不变）。
        vitals.buffs.push(BuffInstance::plain(
            effect.kind,
            effect.amount,
            effect.duration_frames,
        ));
        EffectOutcome::Applied
    }

    /// 属性修正（Buff 效果链）：同时登记一条短期 Buff 记录。
    pub(crate) fn stat_mod(vitals: &mut Vitals<'_>, effect: &EffectDef) -> EffectOutcome {
        if !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        vitals.stat_mods.damage = vitals.stat_mods.damage.saturating_add(effect.amount);
        vitals.buffs.push(BuffInstance::plain(
            effect.kind,
            effect.amount,
            effect.duration_frames,
        ));
        EffectOutcome::Applied
    }

    /// 物品 / 科技的属性修正：经结算服务同时更新攻击与生命上限修正。
    pub(crate) fn apply_stat_mod(
        vitals: &mut Vitals<'_>,
        damage_mod: i64,
        hp_mod: i64,
    ) -> EffectOutcome {
        if !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        vitals.stat_mods.damage = vitals.stat_mods.damage.saturating_add(damage_mod);
        vitals.stat_mods.max_hp = vitals.stat_mods.max_hp.saturating_add(hp_mod);
        EffectOutcome::Applied
    }

    /// 块三十六：道具失去持有时按账本精确回退属性修正
    /// （`saturating_sub` 与 `apply_stat_mod` 的 `saturating_add` 对称，
    /// 同样经结算服务单一所有者、不绕过）。账本为 0 时调用方跳过，
    /// 不改动任何权威态；死亡英雄 `alive = false` 返回 `NoEffect`。
    pub(crate) fn revert_stat_mod(
        vitals: &mut Vitals<'_>,
        damage_mod: i64,
        hp_mod: i64,
    ) -> EffectOutcome {
        if !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        vitals.stat_mods.damage = vitals.stat_mods.damage.saturating_sub(damage_mod);
        vitals.stat_mods.max_hp = vitals.stat_mods.max_hp.saturating_sub(hp_mod);
        EffectOutcome::Applied
    }

    /// 目标过滤：按稳定顺序保留存活候选。
    pub(crate) fn filter_targets(
        candidates: &[EntityId],
        is_alive: impl Fn(EntityId) -> bool,
    ) -> Vec<EntityId> {
        candidates
            .iter()
            .copied()
            .filter(|id| is_alive(*id))
            .collect()
    }

    /// Buff 分类移除：仍由单一结算所有者改写 Buff 列表，不开放可变引用。
    pub(crate) fn remove_buff_category(
        vitals: &mut Vitals<'_>,
        category: BuffCategory,
    ) -> EffectOutcome {
        if category == BuffCategory::None || !*vitals.alive {
            return EffectOutcome::NoEffect;
        }
        let before = vitals.buffs.len();
        vitals
            .buffs
            .retain(|buff| BuffCategory::from_effect_kind(buff.kind) != category);
        if vitals.buffs.len() != before {
            EffectOutcome::Applied
        } else {
            EffectOutcome::NoEffect
        }
    }
}

// ---------------------------------------------------------------------------
// 可保存运行态
// ---------------------------------------------------------------------------

/// Buff 实例。
///
/// C25 追加两个权威运行态字段：`undispellable` 承接上游
/// `survivesDispel`（`spells.ts:1384-1385`），`refresh_frames` 是整数
/// 刷新时钟（`AURA_TICK`:3911 / `AURA_REFRESH`:3916 形状），MUST NOT
/// 用浮点 `timeLeft`；两者进 `UnitGameplayState::hash` / 快照
/// （`PositionRecord.gameplay` 整体克隆）/ `restore_snapshot` /
/// `first_difference()`（`units` 稳定诊断名）四处同步（ADR 0002）。
/// 既有 Buff 链默认中性（false / 0），行为不叠加。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuffInstance {
    pub kind: EffectKind,
    pub amount: i64,
    pub remaining: u32,
    /// 不可驱散旗标（C25，权威运行态）。
    pub undispellable: bool,
    /// 整数帧刷新时钟（C25，权威运行态）。
    pub refresh_frames: u32,
}

/// 属性修正。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StatMods {
    pub damage: i64,
    pub max_hp: i64,
    /// R6.4 / 块三十二：属性书永久三属性加成（权威账本，进状态哈希 /
    /// 快照 / `first_difference()`）。力量 / 智力换算增量在应用时一次性
    /// 落既有权威字段（与英雄升级同构），敏捷 bonus 只在此登记、由护甲
    /// 结算派生；默认全 0 中性、既有行为逐字节不变（ADR 0002）。
    pub bonus_str: i64,
    pub bonus_agi: i64,
    pub bonus_int: i64,
    /// C25：九类光环深层派生 stat 账本（armor / manaRegen / hpRegen /
    /// haste / damagePct / lifesteal / thorns / dot / pctOfMax）。
    /// 每帧由既有 `auras` 消费点重算后**整体覆盖**、按组取最强、
    /// MUST NOT `saturating_add` 累加；进 `UnitGameplayState::hash` /
    /// 快照 / `restore_snapshot` / `first_difference()` 四处同步
    /// （ADR 0002 §6-8）。默认全 0 中性。
    pub aura_deep: AuraDeepLedger,
}

/// 施法 / 引导运行态。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastRuntime {
    pub ability: DefId,
    pub target: EntityId,
    pub remaining_frames: u32,
    pub channel: bool,
}

/// 英雄运行态。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HeroState {
    pub level: u32,
    pub xp: i64,
}

// ---------------------------------------------------------------------------
// 英雄复活权威状态（P8.5a / D1 / D2 / D4）
// ---------------------------------------------------------------------------

/// 英雄死亡登记：稳定 `EntityId` 键对应一条，含整数帧号与待恢复状态快照。
///
/// `death_frame` 是阵亡发生的整数逻辑帧号（`Frame::value()`），MUST NOT 使用
/// 墙钟 / 渲染帧率；`gameplay` 是阵亡瞬间完整的 [`UnitGameplayState`] 快照，
/// 逐项承载 `hero.level` / `hero.xp`、技能等级 / 冷却登记（`cooldowns`）、
/// 法力与 Buff，复活时回填到同一实体。P8.5d 起六格定长实例背包由
/// `ItemShopState.death_bags` 按实例 `EntityId` 身份恢复（R6.3），
/// MUST NOT 回退为 DefId 序列。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HeroDeathRecord {
    pub death_frame: u64,
    pub owner: u8,
    pub gameplay: UnitGameplayState,
    pub max_hp: i64,
}

/// 祭坛复活队列项：目标英雄 `EntityId` + 剩余帧数 + 本次费用。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReviveQueueItem {
    pub hero: EntityId,
    pub altar: EntityId,
    pub altar_def: DefId,
    pub owner: u8,
    pub remaining_frames: u32,
    pub total_frames: u32,
    pub gold: i64,
    pub lumber: i64,
}

/// 冻结扣费登记：事务性退款的精确逆运算依据，与队列效果执行链分离。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ReviveCharge {
    pub owner: u8,
    pub gold: i64,
    pub lumber: i64,
}

/// 三组英雄复活权威状态的唯一容器，全部按稳定 `EntityId` 顺序的 `BTreeMap`。
///
/// 死亡登记、复活队列项、费用登记三组 MUST 同时进入 FNV-1a 状态哈希、
/// 由 `SNAPSHOT_VERSION` 定义的快照与 `first_difference()` 差异字段集合
/// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct HeroReviveState {
    pub deaths: BTreeMap<EntityId, HeroDeathRecord>,
    pub queue: BTreeMap<EntityId, ReviveQueueItem>,
    pub charges: BTreeMap<EntityId, ReviveCharge>,
}

/// 稳定字节编码 `UnitGameplayState`（委托其既有 `hash`，避免重复定义）。
fn hash_hero_gameplay(hasher: &mut StateHasher, gameplay: &UnitGameplayState) {
    gameplay.hash(hasher);
}

impl HeroReviveState {
    /// 三组状态显式小端编码进 FNV-1a；按稳定 `EntityId` 顺序遍历。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.deaths.len() as u64);
        for (&id, record) in &self.deaths {
            hasher.write_u64(id.value());
            hasher.write_u64(record.death_frame);
            hasher.write_u8(record.owner);
            hasher.write_i64(record.max_hp);
            hash_hero_gameplay(hasher, &record.gameplay);
        }
        hasher.write_u64(self.queue.len() as u64);
        for (&id, item) in &self.queue {
            hasher.write_u64(id.value());
            hasher.write_u64(item.hero.value());
            hasher.write_u64(item.altar.value());
            hasher.write_u32(item.altar_def);
            hasher.write_u8(item.owner);
            hasher.write_u32(item.remaining_frames);
            hasher.write_u32(item.total_frames);
            hasher.write_i64(item.gold);
            hasher.write_i64(item.lumber);
        }
        hasher.write_u64(self.charges.len() as u64);
        for (&id, charge) in &self.charges {
            hasher.write_u64(id.value());
            hasher.write_u8(charge.owner);
            hasher.write_i64(charge.gold);
            hasher.write_i64(charge.lumber);
        }
    }

    /// 按同一稳定顺序返回首个差异字段，便于 desync 诊断。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.deaths != other.deaths {
            return Some("revive_deaths");
        }
        if self.queue != other.queue {
            return Some("revive_queue");
        }
        if self.charges != other.charges {
            return Some("revive_charges");
        }
        None
    }
}

// ---------------------------------------------------------------------------
// 主城升级权威状态（P8.5b / D1 / D4 / Q1）
// ---------------------------------------------------------------------------

/// 主城升级队列项：目标主城实体 + 来源 / 目标等级 + 整数帧剩余时间 + 本次费用。
///
/// `remaining_frames` 是 30 Hz 整数帧剩余量，MUST NOT 使用墙钟 / 渲染帧率 /
/// `f64`（ADR 0002 §2-3）；按稳定 `EntityId` 顺序登记在 `BTreeMap`。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TownHallUpgradeItem {
    pub town_hall: EntityId,
    pub town_hall_def: DefId,
    pub owner: u8,
    pub from_tier: TownHallTier,
    pub target_tier: TownHallTier,
    pub remaining_frames: u32,
    pub total_frames: u32,
    pub gold: i64,
    pub lumber: i64,
}

/// 升级扣费登记：事务性退款的精确逆运算依据，与队列效果执行链分离。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TownHallUpgradeCharge {
    pub owner: u8,
    pub gold: i64,
    pub lumber: i64,
}

/// 三组主城升级权威状态的唯一容器，全部按稳定 `EntityId` 顺序的 `BTreeMap`。
///
/// `tiers` 是离散等级 T1 / T2 / T3 的顶层权威状态（独立字段，MUST NOT 复用
/// `PlayerEconomy.upgrades` 布尔科技旗标，C5）；`queue` 是升级进度；
/// `charges` 是冻结扣费登记。三组 MUST 同时进入 FNV-1a 状态哈希、由
/// `SNAPSHOT_VERSION` 定义的快照与 `first_difference()` 差异字段集合
/// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
///
/// 注意：tier **需求链**属定义层冻结常量（进 `defs_hash` / `content_hash`），
/// 与本结构的 tier **权威状态**严格区分（D1 / D2）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TownHallUpgradeState {
    pub tiers: BTreeMap<EntityId, TownHallTier>,
    pub queue: BTreeMap<EntityId, TownHallUpgradeItem>,
    pub charges: BTreeMap<EntityId, TownHallUpgradeCharge>,
}

impl TownHallUpgradeState {
    /// 三组状态显式小端编码进 FNV-1a；按稳定 `EntityId` 顺序遍历。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.tiers.len() as u64);
        for (&id, &tier) in &self.tiers {
            hasher.write_u64(id.value());
            hasher.write_u8(tier.code());
        }
        hasher.write_u64(self.queue.len() as u64);
        for (&id, item) in &self.queue {
            hasher.write_u64(id.value());
            hasher.write_u64(item.town_hall.value());
            hasher.write_u32(item.town_hall_def);
            hasher.write_u8(item.owner);
            hasher.write_u8(item.from_tier.code());
            hasher.write_u8(item.target_tier.code());
            hasher.write_u32(item.remaining_frames);
            hasher.write_u32(item.total_frames);
            hasher.write_i64(item.gold);
            hasher.write_i64(item.lumber);
        }
        hasher.write_u64(self.charges.len() as u64);
        for (&id, charge) in &self.charges {
            hasher.write_u64(id.value());
            hasher.write_u8(charge.owner);
            hasher.write_i64(charge.gold);
            hasher.write_i64(charge.lumber);
        }
    }

    /// 按同一稳定顺序返回首个差异字段，便于 desync 诊断。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.tiers != other.tiers {
            return Some("town_hall_tiers");
        }
        if self.queue != other.queue {
            return Some("town_hall_queue");
        }
        if self.charges != other.charges {
            return Some("town_hall_charges");
        }
        None
    }
}

/// 生产 / 建造队列项。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProductionItem {
    pub unit_def: DefId,
    pub remaining_frames: u32,
    pub is_building: bool,
}

/// 单个单位的玩法运行态（全部整数，可进入哈希 / 快照 / 差异诊断）。
///
/// P8.5d：P5 遗留的 `bag: Vec<DefId>` DefId 序列已收敛为顶层权威状态
/// `ItemShopState.bags` 的六格定长实例背包（每格挂稳定 `EntityId` 指向
/// `CreepCampState.item_instances`），MUST NOT 回退为 DefId 序列（Q7 / R6.2）。
/// 复活恢复时 `HeroDeathRecord.gameplay` 只负责法力 / Buff / 冷却 / 英雄，
/// 六格实例背包由 `ItemShopState.death_bags` 按实例身份恢复（R6.3）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct UnitGameplayState {
    pub mana: i64,
    pub max_mana: i64,
    pub buffs: Vec<BuffInstance>,
    pub cast: Option<CastRuntime>,
    pub cooldowns: BTreeMap<DefId, u32>,
    pub hero: Option<HeroState>,
    pub production: Vec<ProductionItem>,
    pub stat_mods: StatMods,
    /// R6.4 / 块三十三：攻击冷却剩余整数帧（权威运行态）。默认 0；攻速
    /// 门控启用时每帧递减、归零才允许下一次攻击，攻击后重置为
    /// `interval - 1`。进 `hash()` / 快照（内联 `PositionRecord.gameplay`）/
    /// `first_difference()`（derive）/ `restore_snapshot` 四处同步
    /// （ADR 0002）。默认中性恒 0、既有行为逐字节不变。
    pub attack_cooldown_frames: u32,
    pub gathered: i64,
    /// C25：权威武器标记（由既有 `attack_range` 权威字段在实体创建时
    /// 派生），供 `rangedOnly` / `meleeOnly` 受益集判据使用
    /// （`ranged=!!t.weapon?.ranged`，`world.ts:18168`）。进本类型
    /// `hash` / 快照 / `first_difference()` / `restore_snapshot`
    /// 四处同步（ADR 0002）。默认 false 中性。
    pub weapon_ranged: bool,
}

impl UnitGameplayState {
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_i64(self.mana);
        hasher.write_i64(self.max_mana);
        hasher.write_u64(self.buffs.len() as u64);
        for buff in &self.buffs {
            hasher.write_u8(effect_kind_code(buff.kind));
            hasher.write_i64(buff.amount);
            hasher.write_u32(buff.remaining);
            // C25：两个新增 Buff 权威字段显式小端编码进 FNV-1a。
            hasher.write_u8(u8::from(buff.undispellable));
            hasher.write_u32(buff.refresh_frames);
        }
        match self.cast {
            Some(cast) => {
                hasher.write_u8(1);
                hasher.write_u32(cast.ability);
                hasher.write_u64(cast.target.value());
                hasher.write_u32(cast.remaining_frames);
                hasher.write_u8(u8::from(cast.channel));
            }
            None => hasher.write_u8(0),
        }
        hasher.write_u64(self.cooldowns.len() as u64);
        for (&ability, &remaining) in &self.cooldowns {
            hasher.write_u32(ability);
            hasher.write_u32(remaining);
        }
        match self.hero {
            Some(hero) => {
                hasher.write_u8(1);
                hasher.write_u32(hero.level);
                hasher.write_i64(hero.xp);
            }
            None => hasher.write_u8(0),
        }
        hasher.write_u64(self.production.len() as u64);
        for item in &self.production {
            hasher.write_u32(item.unit_def);
            hasher.write_u32(item.remaining_frames);
            hasher.write_u8(u8::from(item.is_building));
        }
        hasher.write_i64(self.stat_mods.damage);
        hasher.write_i64(self.stat_mods.max_hp);
        hasher.write_i64(self.stat_mods.bonus_str);
        hasher.write_i64(self.stat_mods.bonus_agi);
        hasher.write_i64(self.stat_mods.bonus_int);
        // C25：九类光环深层派生账本进入同一条 FNV-1a 链；漏接 MUST
        // 在反向验证中验红（ADR 0002 §6）。
        self.stat_mods.aura_deep.hash(hasher);
        hasher.write_u32(self.attack_cooldown_frames);
        hasher.write_i64(self.gathered);
        hasher.write_u8(u8::from(self.weapon_ranged));
    }
}

/// 玩家经济：库存 / 人口 / 采集 / 科技进度 / 存活标记。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerEconomy {
    pub gold: i64,
    pub lumber: i64,
    pub supply_used: i64,
    pub supply_cap: i64,
    pub produced: i64,
    pub research: Option<(DefId, u32)>,
    pub upgrades: BTreeMap<DefId, bool>,
    pub active: bool,
}

impl Default for PlayerEconomy {
    fn default() -> Self {
        Self {
            gold: 0,
            lumber: 0,
            supply_used: 0,
            supply_cap: 0,
            produced: 0,
            research: None,
            upgrades: BTreeMap::new(),
            active: true,
        }
    }
}

/// 胜负状态：在既定帧阶段只结算一次。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct VictoryState {
    pub resolved: bool,
    pub winner: Option<u8>,
    pub resolved_frame: u64,
}

/// AI 状态：确定性重算，内部命令不注入重放。
///
/// v30 起以有序容器 `BTreeSet<PlayerId>` 表达「零 / 一 / 两个 AI 目标」，
/// 取代 v18 的 `Option<PlayerId>` 零或一个目标；空集不启用 AI，非空只按
/// 稳定席位序驱动各非中立席的空闲实体。`SetAi` 只对该席作插入 / 移除，
/// 不并列第二个启用真值，也不新增多席权威表；日程（决策帧、周期）与
/// 待处理状态仍复用既有四字段语义、由全部目标共享一份。四个字段
/// （目标集合、决策日程、周期、待处理状态）同时进入
/// [`WorldGameplayState::hash`]、由 [`crate::snapshot::SNAPSHOT_VERSION`]
/// 定义的快照 / 恢复与本类型的 `first_difference()` 四处
/// （ADR 0002 §6-8 / R12.4 / R12.7）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AiState {
    /// 零 / 一 / 两个 AI 目标（稳定席位序）；空集表示不启用。
    pub targets: BTreeSet<PlayerId>,
    /// 下一次决策的整数帧号。
    pub next_decision_frame: u64,
    /// 决策周期（整数帧）。
    pub decision_period: u32,
    /// 待处理任务表（稳定键序）。
    pub pending_tasks: BTreeMap<u32, u32>,
}

impl AiState {
    /// 兼容读取：返回最小席位的目标，空集返回 `None`。
    ///
    /// 不扫描全局实体表，只取有序集合首项；诊断 / VM 投影等只读消费点沿用，
    /// 权威决策编排 MUST 迭代 `targets`（ADR 0002 §3 / R12.7）。
    pub fn ai_target(&self) -> Option<PlayerId> {
        self.targets.iter().next().copied()
    }

    /// 按固定字段顺序返回首个差异字段名，便于 desync 诊断。
    /// 目标集合与日程各自有独立诊断名，漏接任一字段 MUST 在反向验证中验红。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.targets != other.targets {
            return Some("ai_targets");
        }
        if self.next_decision_frame != other.next_decision_frame {
            return Some("ai_next_decision_frame");
        }
        if self.decision_period != other.decision_period {
            return Some("ai_decision_period");
        }
        if self.pending_tasks != other.pending_tasks {
            return Some("ai_pending_tasks");
        }
        None
    }
}

/// 光环实例。
///
/// C25 追加三个权威运行态字段：`side` 为三解 side 稳定码（由既有
/// `targs_mask` 旗标派生，`auraSide`:18327-18339）、`radius_raw` 为
/// Q47.16 raw 半径（`lvl.area`:18108，整数平方比较）、`duration_frames`
/// 为整数帧时效（`applyBuffInternal`:18183），均运行时注入、不冻结
/// 进编译期默认常量（ADR 0004）。三者进 `WorldGameplayState::hash` /
/// 快照（`Snapshot.gameplay` 整体克隆）/ `restore_snapshot` /
/// `first_difference()`（本类型独立诊断名）四处同步（ADR 0002）。
/// 旧 C23 / C24 夹具三字段为中性值（0 / 0 / 0），既有广播链不变。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraState {
    pub source: EntityId,
    pub ability: DefId,
    pub remaining: u32,
    /// 三解 side 稳定码（C25，权威运行态）。
    pub side: u8,
    /// Q47.16 raw 半径（C25，权威运行态）。
    pub radius_raw: i64,
    /// 整数帧时效（C25，权威运行态）。
    pub duration_frames: u32,
}

/// 波次运行态。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaveState {
    pub period: u32,
    pub remaining: u32,
    pub count: u32,
}

/// 注册行为：按行为 ID 决定特殊机制，只存数据不存闭包。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BehaviorSpec {
    pub id: DefId,
    pub extra_effect: EffectDef,
}

// ---------------------------------------------------------------------------
// 玩法命令（与网络 `Command` 分离，避免改动 protobuf 穷尽匹配）
// ---------------------------------------------------------------------------

/// 玩法命令种类。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameplayCommandKind {
    Cast {
        caster: EntityId,
        ability: DefId,
        target: EntityId,
    },
    Train {
        producer: EntityId,
        unit_def: DefId,
        is_building: bool,
    },
    CancelTrain {
        producer: EntityId,
        index: u32,
    },
    Research {
        upgrade: DefId,
    },
    BuyItem {
        unit: EntityId,
        item: DefId,
    },
    Gather {
        unit: EntityId,
        /// R3.3 单个金矿目标；`EntityId::NONE` 表示未指定、回落既有全局近似。
        mine: EntityId,
    },
    RegisterBehavior {
        id: DefId,
        effect: EffectDef,
    },
    SpawnWave {
        id: u32,
        period: u32,
    },
    /// 启用 / 关闭 AI：目标就是外层 `GameplayCommand.player_id`。
    /// v18 起 `enabled:false` 只对当前目标生效，错席无副作用；
    /// 内核拒绝中立哨兵与未就绪目标，线字段与编码 9 不变。
    SetAi {
        enabled: bool,
    },
    Leave {
        player: u8,
    },
    /// 提交祭坛复活：指定阵亡英雄、本族祭坛实体与祭坛定义 ID。
    ReviveHero {
        hero: EntityId,
        altar: EntityId,
        altar_def: DefId,
    },
    /// 取消某英雄的复活队列项并事务性退款。
    CancelRevive {
        hero: EntityId,
    },
    /// 主城升级 / 取消升级（P8.5b / Q2 / R-2）。
    ///
    /// 单命令参数 `cancel` 区分两种动作：`false` 发起向 `target_tier`
    /// 的升级（须为当前 tier 的下一级），`true` 取消该主城进行中的升级
    /// 并事务性退款（此时 `target_tier` 被忽略）。这是 R-2 授权的
    /// 「复用单命令参数表达」，MUST NOT 新增第二个 `CancelUpgradeTownHall`
    /// 变体，以维持「1 个变体 / 码 13 / proto 只追加 1 个 tag」口径。
    UpgradeTownHall {
        town_hall: EntityId,
        town_hall_def: DefId,
        target_tier: TownHallTier,
        cancel: bool,
    },
    /// P8.5c 系统级确定性命令：按冻结整数帧号初始化一个野怪营地（Q5 / D6）。
    ///
    /// 野怪 / 掉落是 `step()` 内部由 `seed` 驱动的被动系统，但营地 spawn
    /// 必须由 lockstep 两端一致注入，因此做成 frame-0（或任意冻结帧）
    /// 系统级命令：`camp` 是营地实例 id，`script` 是冻结
    /// [`crate::creep::CampScript`] 标识。`player_id` MUST 为
    /// [`crate::creep::NEUTRAL_OWNER`]（系统级，非玩家命令）；执行时重新
    /// 校验冻结脚本 / 中立类别 / 掉落表与幂等，不挂任何玩家 owner。
    /// 击杀 / 掉落仍是 `step()` 内部确定性事件，用新增 [`crate::sim_match::EventKind`]
    /// 事实事件供表现层只读消费，不与本命令面的被动系统语义矛盾。
    SeedCreepCamp {
        camp: u32,
        script: u32,
    },
    /// P8.5d 拾取地面物品：英雄走近 P8.5c 掉落的同一 `EntityId` 实例，
    /// MUST NOT 新建实例 / 重置充能冷却（R1.1 / R7.2 / R7.5）。
    PickupGroundItem {
        hero: EntityId,
        ground_item: EntityId,
    },
    /// P8.5d 商店购买事务：`shop` 是定义层商店 id，`shelf` 是冻结货架 id。
    /// 「距离 / 库存 / 黄金 / 背包空位校验 → 精确扣费 → 建实例 → 入包 →
    /// 库存递减」，失败事务性回滚退款（R7.3 / R9.3）。
    BuyFromShop {
        hero: EntityId,
        shop: u32,
        shelf: u32,
    },
    /// P8.5d 使用道具：先验证充能 > 0 / 冷却到期 / 目标合法再提交，
    /// 失败不扣次数（R7.5 / R7.6）。`target` 为 `EntityId::NONE` 表示自身。
    UseItem {
        hero: EntityId,
        instance: EntityId,
        target: EntityId,
    },
    /// P8.5d 丢弃道具：实例以同一 `EntityId` 回无主地面物品，
    /// 剩余充能 / 冷却「转交也不能刷新」（R1.1 / R7.5）。
    DropItem {
        hero: EntityId,
        instance: EntityId,
    },
    /// P8.5d 移交道具：两英雄六格背包间迁移同一实例，目标满包显式拒绝（R6.2）。
    TransferItem {
        from_hero: EntityId,
        to_hero: EntityId,
        instance: EntityId,
    },
    /// P8.5d 售卖道具：按实例移出背包、精确入账冻结回购价（R7.4 / R9.3）。
    SellItem {
        hero: EntityId,
        instance: EntityId,
        shop: u32,
    },
    /// P8.5d 使用回城卷轴：目标按「友方主城分类」定义层数据驱动选出，
    /// 无可用友方主城显式拒单不扣次数（R7.1 / 结论 7）。单英雄传送，
    /// MUST NOT 与大法师 MassTeleport 群体传送混淆。
    UseTownPortal {
        hero: EntityId,
        instance: EntityId,
    },
    /// P8.5d 显式中断回城施法（R7.5）；施法期主城被毁也由帧阶段自动取消。
    CancelTownPortal {
        hero: EntityId,
    },
    /// P8.5d 系统级市场刷新通知：`batch` 为批次 id，同一批次幂等不重复消费，
    /// 随机码复用 P8.5c 事件驱动流（R8.6 / Q6）。`player_id` MUST 为
    /// [`crate::creep::NEUTRAL_OWNER`]。
    RefreshMarket {
        shop: u32,
        batch: u32,
    },
    // -----------------------------------------------------------------------
    // P9 / Q2 / Q4 族特色机制命令面（kind 码 24 起，既有 1–23 不动）。
    //
    // 每个变体经 `GameplayCommand::new` 冻结 `(execute_frame, player_id,
    // sequence)`、由 `GameplayCommandQueue` 冻结到达序号、按
    // `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序执行；
    // 校验 / 哈希编码 / 穷尽分发三处同步（ADR 0002 §3 / §6）。
    // 命令只登记玩法机制输入，逐 30 Hz 整数帧结算由
    // `FactionMechanicsState::settle` 确定性完成；fog 可见性 MUST
    // 表现层只读派生，MUST NOT 由任何命令写进权威状态（R10.5 / §0.3 T3）。
    // -----------------------------------------------------------------------
    /// 腐地建造约束（R4.6）：登记一个腐地扩张源与初始腐地格。
    /// `cell_x` / `cell_y` 为整数网格坐标，`source` MUST 非 `EntityId::NONE`。
    SeedBlight {
        source: EntityId,
        cell_x: i32,
        cell_y: i32,
    },
    /// 尸体登记（`:119`）：登记一具尸体与剩余衰减整数帧，供食尸回血 /
    /// 召唤骷髅查表。`corpse` MUST 非 `EntityId::NONE`。
    RaiseCorpse {
        corpse: EntityId,
        decay_frames: u32,
    },
    /// 食尸回血 / 召唤骷髅（`:119`）：消费者消费指定尸体，确定性累计次数。
    /// `consumer` / `corpse` MUST 非 `EntityId::NONE`。
    ConsumeCorpse {
        consumer: EntityId,
        corpse: EntityId,
    },
    /// 诅咒金矿（R1.5）：登记金矿绑定为被诅咒的金矿（侍僧环绕获取）。
    /// `mine` MUST 非 `EntityId::NONE`。
    HauntGoldMine {
        mine: EntityId,
    },
    /// 缠绕金矿（R1.5）：登记金矿绑定为小精灵缠绕金矿。
    /// `mine` MUST 非 `EntityId::NONE`。
    EntangleGoldMine {
        mine: EntityId,
    },
    /// 古树状态：切换扎根（`rooted = true`，不可移动）/ 拔根。
    /// 可移动性由定义层数据决定，MUST NOT 用名字 / 段位白名单（R1.2）。
    /// `ancient` MUST 非 `EntityId::NONE`。
    SetAncientRoot {
        ancient: EntityId,
        rooted: bool,
    },
    /// 月亮井（R10.3）：登记月亮井及单次恢复量（合成原创整数 `[待核]`）。
    /// `well` MUST 非 `EntityId::NONE`。
    BindMoonWell {
        well: EntityId,
        restore: i64,
    },
    /// 隐身目标判定（R10.4 / S3）：登记单位的隐身态（玩法机制，
    /// 非 fog 可见性）。`unit` MUST 非 `EntityId::NONE`。
    SetStealth {
        unit: EntityId,
        cloaked: bool,
    },
    /// 反隐单位登记（R10.4）：把单位加入反隐集合。
    /// `unit` MUST 非 `EntityId::NONE`。
    RegisterDetector {
        unit: EntityId,
    },
    /// 暗夜夜间隐身特色（S3）：登记 / 移除夜间自动隐身候选单位。
    /// `unit` MUST 非 `EntityId::NONE`。
    SetNightCloak {
        unit: EntityId,
        enabled: bool,
    },
    /// 视线阻挡（R5.6 机制输入）：登记 / 移除阻挡视线的实体。
    /// 只登记机制输入，MUST NOT 存放 fog 可见性派生结果（R10.5）。
    /// `blocker` MUST 非 `EntityId::NONE`。
    MarkSightBlocker {
        blocker: EntityId,
        blocking: bool,
    },
    /// 野怪睡眠（R8.4）：登记野怪是否夜间睡眠（`false` 为夜间清醒例外）。
    /// `creep` MUST 非 `EntityId::NONE`。
    SetCreepSleep {
        creep: EntityId,
        sleeps_at_night: bool,
    },
    /// 回血条件（R10.3）：登记单位的定义层回血条件枚举，逐 tick 查表结算。
    /// `condition` 为 [`RegenCondition`]，线格式以 `condition.code()` 的
    /// `u8` 编码（值域 0..=4）。MUST NOT 用族名硬编码 / 白名单。
    /// `unit` MUST 非 `EntityId::NONE`。
    SetRegenCondition {
        unit: EntityId,
        condition: RegenCondition,
    },
    // -----------------------------------------------------------------------
    // P11 技能命令面（kind 码 37 起，既有 1–36 不动）。
    //
    // 施法仍走 `GameplayCommandKind::Cast` 系列；建造走
    // `Train { is_building: true }`，攻击 / 移动 / 停止走 `CommandKind`。
    // 新命令按同一队列冻结到达序号并按
    // `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序。
    // -----------------------------------------------------------------------
    /// 点目标施法；坐标为 Q47.16 整数原始值。
    CastPoint {
        caster: EntityId,
        ability: DefId,
        x: i64,
        y: i64,
    },
    /// 范围目标施法；半径使用 Q47.16 整数原始值。
    CastArea {
        caster: EntityId,
        ability: DefId,
        x: i64,
        y: i64,
        radius_raw: i64,
    },
    /// 方向目标施法；方向向量使用整数原始值。
    CastDirection {
        caster: EntityId,
        ability: DefId,
        dx: i64,
        dy: i64,
    },
    /// 学习 / 升级英雄技能；6 级前大招由冻结清单显式拒绝。
    LearnAbility {
        hero: EntityId,
        ability: DefId,
    },
    /// 英雄升级并累积技能点；本期不含 AI 自主升级 / 施法路径。
    LevelUpHero {
        hero: EntityId,
    },
    // -----------------------------------------------------------------------
    // P18 唯一新增玩法命令变体（kind 码 42，既有码 1–41 一个不动）。
    //
    // R7.4 回购价 / 交互距离走既有 `SellItem` 命令面与资源结算，
    // R8.5 三级 leash 走 `step()` 内部野怪 AI 结算，R6.1 经验阈值分档 /
    // R6.5 三类经验机制 / R5.3 克制矩阵均为击杀 / 攻击结算逻辑，
    // 全部 MUST NOT 新增命令变体或借命令旁路改写 R1.4 可移动性过滤。
    // -----------------------------------------------------------------------
    /// 酒馆买活：指定阵亡英雄与酒馆实体，按独立买活参数半血无蓝入场
    /// （R6.3）。与祭坛 `ReviveHero` 参数 / 命令分离；`hero` / `tavern`
    /// MUST 均非 `EntityId::NONE`。
    BuybackHero {
        hero: EntityId,
        tavern: EntityId,
    },
}

/// 玩法命令。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameplayCommand {
    pub execute_frame: Frame,
    pub player_id: u8,
    pub sequence: u32,
    pub kind: GameplayCommandKind,
    arrival: u64,
}

impl GameplayCommand {
    pub fn new(
        execute_frame: Frame,
        player_id: u8,
        sequence: u32,
        kind: GameplayCommandKind,
    ) -> Self {
        Self {
            execute_frame,
            player_id,
            sequence,
            kind,
            arrival: 0,
        }
    }

    pub const fn arrival(&self) -> u64 {
        self.arrival
    }

    fn with_arrival(mut self, arrival: u64) -> Self {
        self.arrival = arrival;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameplayCommandError {
    InvalidEntity,
    FrameInPast,
}

impl fmt::Display for GameplayCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEntity => f.write_str("invalid entity in gameplay command"),
            Self::FrameInPast => f.write_str("gameplay command frame is in the past"),
        }
    }
}

impl std::error::Error for GameplayCommandError {}

fn hash_gameplay_command(hasher: &mut StateHasher, command: &GameplayCommand) {
    hasher.write_u64(command.execute_frame.value());
    hasher.write_u8(command.player_id);
    hasher.write_u32(command.sequence);
    hasher.write_u64(command.arrival());
    if hash_gameplay_group_1(hasher, command.kind) {
        return;
    }
    if hash_gameplay_group_2(hasher, command.kind) {
        return;
    }
    hash_gameplay_group_3(hasher, command.kind);
}

fn hash_gameplay_group_1(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::Cast {
            caster,
            ability,
            target,
        } => {
            hasher.write_u8(1);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_u64(target.value());
        }
        GameplayCommandKind::Train {
            producer,
            unit_def,
            is_building,
        } => {
            hasher.write_u8(2);
            hasher.write_u64(producer.value());
            hasher.write_u32(unit_def);
            hasher.write_u8(u8::from(is_building));
        }
        GameplayCommandKind::CancelTrain { producer, index } => {
            hasher.write_u8(3);
            hasher.write_u64(producer.value());
            hasher.write_u32(index);
        }
        GameplayCommandKind::Research { upgrade } => {
            hasher.write_u8(4);
            hasher.write_u32(upgrade);
        }
        GameplayCommandKind::BuyItem { unit, item } => {
            hasher.write_u8(5);
            hasher.write_u64(unit.value());
            hasher.write_u32(item);
        }
        GameplayCommandKind::Gather { unit, mine } => {
            hasher.write_u8(6);
            hasher.write_u64(unit.value());
            hasher.write_u64(mine.value());
        }
        GameplayCommandKind::RegisterBehavior { id, effect } => {
            hasher.write_u8(7);
            hasher.write_u32(id);
            hasher.write_u8(effect_kind_code(effect.kind));
            hasher.write_i64(effect.amount);
            hasher.write_u32(effect.duration_frames);
        }
        GameplayCommandKind::SpawnWave { id, period } => {
            hasher.write_u8(8);
            hasher.write_u32(id);
            hasher.write_u32(period);
        }
        GameplayCommandKind::SetAi { enabled } => {
            hasher.write_u8(9);
            hasher.write_u8(u8::from(enabled));
        }
        GameplayCommandKind::Leave { player } => {
            hasher.write_u8(10);
            hasher.write_u8(player);
        }
        GameplayCommandKind::ReviveHero {
            hero,
            altar,
            altar_def,
        } => {
            hasher.write_u8(11);
            hasher.write_u64(hero.value());
            hasher.write_u64(altar.value());
            hasher.write_u32(altar_def);
        }
        GameplayCommandKind::CancelRevive { hero } => {
            hasher.write_u8(12);
            hasher.write_u64(hero.value());
        }
        GameplayCommandKind::UpgradeTownHall {
            town_hall,
            town_hall_def,
            target_tier,
            cancel,
        } => {
            // P8.5b：追加唯一编码 13；target_tier 用显式 code，不依赖枚举布局。
            hasher.write_u8(13);
            hasher.write_u64(town_hall.value());
            hasher.write_u32(town_hall_def);
            hasher.write_u8(target_tier.code());
            hasher.write_u8(u8::from(cancel));
        }
        GameplayCommandKind::SeedCreepCamp { camp, script } => {
            // P8.5c：追加唯一编码 14；camp / script 均显式小端编码，
            // 不与既有 1–13 变体碰撞，且与校验 / 穷尽分发同步（Q5 / D6）。
            hasher.write_u8(14);
            hasher.write_u32(camp);
            hasher.write_u32(script);
        }
        // P8.5d：追加唯一编码 15–23，既有码 1–14 一个不动；每个字段
        // 显式小端编码，且与校验 / 穷尽分发三处同步（Q5 / D2）。
        _ => return false,
    }
    true
}

fn hash_gameplay_group_2(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::PickupGroundItem { hero, ground_item } => {
            hasher.write_u8(15);
            hasher.write_u64(hero.value());
            hasher.write_u64(ground_item.value());
        }
        GameplayCommandKind::BuyFromShop { hero, shop, shelf } => {
            hasher.write_u8(16);
            hasher.write_u64(hero.value());
            hasher.write_u32(shop);
            hasher.write_u32(shelf);
        }
        GameplayCommandKind::UseItem {
            hero,
            instance,
            target,
        } => {
            hasher.write_u8(17);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
            hasher.write_u64(target.value());
        }
        GameplayCommandKind::DropItem { hero, instance } => {
            hasher.write_u8(18);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::TransferItem {
            from_hero,
            to_hero,
            instance,
        } => {
            hasher.write_u8(19);
            hasher.write_u64(from_hero.value());
            hasher.write_u64(to_hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::SellItem {
            hero,
            instance,
            shop,
        } => {
            hasher.write_u8(20);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
            hasher.write_u32(shop);
        }
        GameplayCommandKind::UseTownPortal { hero, instance } => {
            hasher.write_u8(21);
            hasher.write_u64(hero.value());
            hasher.write_u64(instance.value());
        }
        GameplayCommandKind::CancelTownPortal { hero } => {
            hasher.write_u8(22);
            hasher.write_u64(hero.value());
        }
        GameplayCommandKind::RefreshMarket { shop, batch } => {
            hasher.write_u8(23);
            hasher.write_u32(shop);
            hasher.write_u32(batch);
        }
        // P9：追加唯一编码 24–36，既有码 1–23 一个不动；每个字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（Q5 / D2）。
        GameplayCommandKind::SeedBlight {
            source,
            cell_x,
            cell_y,
        } => {
            hasher.write_u8(24);
            hasher.write_u64(source.value());
            hasher.write_i64(i64::from(cell_x));
            hasher.write_i64(i64::from(cell_y));
        }
        GameplayCommandKind::RaiseCorpse {
            corpse,
            decay_frames,
        } => {
            hasher.write_u8(25);
            hasher.write_u64(corpse.value());
            hasher.write_u32(decay_frames);
        }
        GameplayCommandKind::ConsumeCorpse { consumer, corpse } => {
            hasher.write_u8(26);
            hasher.write_u64(consumer.value());
            hasher.write_u64(corpse.value());
        }
        GameplayCommandKind::HauntGoldMine { mine } => {
            hasher.write_u8(27);
            hasher.write_u64(mine.value());
        }
        GameplayCommandKind::EntangleGoldMine { mine } => {
            hasher.write_u8(28);
            hasher.write_u64(mine.value());
        }
        _ => return false,
    }
    true
}

fn hash_gameplay_group_3(hasher: &mut StateHasher, kind: GameplayCommandKind) -> bool {
    match kind {
        GameplayCommandKind::SetAncientRoot { ancient, rooted } => {
            hasher.write_u8(29);
            hasher.write_u64(ancient.value());
            hasher.write_u8(u8::from(rooted));
        }
        GameplayCommandKind::BindMoonWell { well, restore } => {
            hasher.write_u8(30);
            hasher.write_u64(well.value());
            hasher.write_i64(restore);
        }
        GameplayCommandKind::SetStealth { unit, cloaked } => {
            hasher.write_u8(31);
            hasher.write_u64(unit.value());
            hasher.write_u8(u8::from(cloaked));
        }
        GameplayCommandKind::RegisterDetector { unit } => {
            hasher.write_u8(32);
            hasher.write_u64(unit.value());
        }
        GameplayCommandKind::SetNightCloak { unit, enabled } => {
            hasher.write_u8(33);
            hasher.write_u64(unit.value());
            hasher.write_u8(u8::from(enabled));
        }
        GameplayCommandKind::MarkSightBlocker { blocker, blocking } => {
            hasher.write_u8(34);
            hasher.write_u64(blocker.value());
            hasher.write_u8(u8::from(blocking));
        }
        GameplayCommandKind::SetCreepSleep {
            creep,
            sleeps_at_night,
        } => {
            hasher.write_u8(35);
            hasher.write_u64(creep.value());
            hasher.write_u8(u8::from(sleeps_at_night));
        }
        GameplayCommandKind::SetRegenCondition { unit, condition } => {
            hasher.write_u8(36);
            hasher.write_u64(unit.value());
            hasher.write_u8(condition.code());
        }
        // P11：追加唯一编码 37–41，既有码 1–36 一个不动；每个字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（D6 / Q3 / Q5）。
        GameplayCommandKind::CastPoint {
            caster,
            ability,
            x,
            y,
        } => {
            hasher.write_u8(37);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(x);
            hasher.write_i64(y);
        }
        GameplayCommandKind::CastArea {
            caster,
            ability,
            x,
            y,
            radius_raw,
        } => {
            hasher.write_u8(38);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(x);
            hasher.write_i64(y);
            hasher.write_i64(radius_raw);
        }
        GameplayCommandKind::CastDirection {
            caster,
            ability,
            dx,
            dy,
        } => {
            hasher.write_u8(39);
            hasher.write_u64(caster.value());
            hasher.write_u32(ability);
            hasher.write_i64(dx);
            hasher.write_i64(dy);
        }
        GameplayCommandKind::LearnAbility { hero, ability } => {
            hasher.write_u8(40);
            hasher.write_u64(hero.value());
            hasher.write_u32(ability);
        }
        GameplayCommandKind::LevelUpHero { hero } => {
            hasher.write_u8(41);
            hasher.write_u64(hero.value());
        }
        // P18：追加唯一编码 42，既有码 1–41 一个不动；两个实体字段显式
        // 小端编码，且与校验 / 穷尽分发三处同步（D4 / Q1）。
        GameplayCommandKind::BuybackHero { hero, tavern } => {
            hasher.write_u8(42);
            hasher.write_u64(hero.value());
            hasher.write_u64(tavern.value());
        }
        _ => return false,
    }
    true
}

/// 玩家与 AI 命令共用的实体合法性校验（同一校验入口的一部分）。
pub(crate) fn validate_gameplay_entities(
    kind: &GameplayCommandKind,
) -> Result<(), GameplayCommandError> {
    let invalid = match *kind {
        GameplayCommandKind::Cast { caster, target, .. } => {
            caster == EntityId::NONE || target == EntityId::NONE
        }
        GameplayCommandKind::Train { producer, .. }
        | GameplayCommandKind::CancelTrain { producer, .. }
        | GameplayCommandKind::BuyItem { unit: producer, .. }
        | GameplayCommandKind::Gather { unit: producer, .. } => producer == EntityId::NONE,
        GameplayCommandKind::ReviveHero {
            hero,
            altar,
            altar_def: _,
        } => hero == EntityId::NONE || altar == EntityId::NONE,
        GameplayCommandKind::CancelRevive { hero } => hero == EntityId::NONE,
        GameplayCommandKind::UpgradeTownHall { town_hall, .. } => town_hall == EntityId::NONE,
        // P8.5c：营地 id / 冻结脚本 id 均不得为 0（系统级命令的实体合法性
        // 校验），与 hash 编码 / 穷尽分发三处同步（Q5 / D6）。
        GameplayCommandKind::SeedCreepCamp { camp, script } => camp == 0 || script == 0,
        // P8.5d：`UseItem` 的 `target` 允许 `EntityId::NONE` 表示自身，
        // 其余实体字段 MUST NOT 为 0；商店 / 货架 / 批次 id 不得为 0。
        GameplayCommandKind::PickupGroundItem { hero, ground_item } => {
            hero == EntityId::NONE || ground_item == EntityId::NONE
        }
        GameplayCommandKind::BuyFromShop { hero, shop, shelf } => {
            hero == EntityId::NONE || shop == 0 || shelf == 0
        }
        GameplayCommandKind::UseItem { hero, instance, .. } => {
            hero == EntityId::NONE || instance == EntityId::NONE
        }
        GameplayCommandKind::DropItem { hero, instance } => {
            hero == EntityId::NONE || instance == EntityId::NONE
        }
        GameplayCommandKind::TransferItem {
            from_hero,
            to_hero,
            instance,
        } => from_hero == EntityId::NONE || to_hero == EntityId::NONE || instance == EntityId::NONE,
        GameplayCommandKind::SellItem {
            hero,
            instance,
            shop,
        } => hero == EntityId::NONE || instance == EntityId::NONE || shop == 0,
        GameplayCommandKind::UseTownPortal { hero, instance } => {
            hero == EntityId::NONE || instance == EntityId::NONE
        }
        GameplayCommandKind::CancelTownPortal { hero } => hero == EntityId::NONE,
        GameplayCommandKind::RefreshMarket { shop, batch } => shop == 0 || batch == 0,
        // 既有 1–23 中无实体字段的变体显式列出（行为不变），使本 match
        // 完全穷尽：任何将来新增变体都会触发编译错误，MUST NOT 靠
        // `_ => false` 默认放行（ADR 0002 §3 / Q5 三处同步）。
        GameplayCommandKind::Research { .. }
        | GameplayCommandKind::RegisterBehavior { .. }
        | GameplayCommandKind::SpawnWave { .. }
        | GameplayCommandKind::SetAi { .. }
        | GameplayCommandKind::Leave { .. } => false,
        // P9 / Q2 / Q4 新增变体：实体字段 MUST 逐个校验，
        // 新增命令变体漏分支即触发编译错误（Q5 / 反向验证形态①）。
        GameplayCommandKind::SeedBlight { source, .. } => source == EntityId::NONE,
        GameplayCommandKind::RaiseCorpse { corpse, .. } => corpse == EntityId::NONE,
        GameplayCommandKind::ConsumeCorpse { consumer, corpse } => {
            consumer == EntityId::NONE || corpse == EntityId::NONE
        }
        GameplayCommandKind::HauntGoldMine { mine } => mine == EntityId::NONE,
        GameplayCommandKind::EntangleGoldMine { mine } => mine == EntityId::NONE,
        GameplayCommandKind::SetAncientRoot { ancient, .. } => ancient == EntityId::NONE,
        GameplayCommandKind::BindMoonWell { well, .. } => well == EntityId::NONE,
        GameplayCommandKind::SetStealth { unit, .. } => unit == EntityId::NONE,
        GameplayCommandKind::RegisterDetector { unit } => unit == EntityId::NONE,
        GameplayCommandKind::SetNightCloak { unit, .. } => unit == EntityId::NONE,
        GameplayCommandKind::MarkSightBlocker { blocker, .. } => blocker == EntityId::NONE,
        GameplayCommandKind::SetCreepSleep { creep, .. } => creep == EntityId::NONE,
        GameplayCommandKind::SetRegenCondition { unit, .. } => unit == EntityId::NONE,
        // P11 新增命令：实体字段与非负半径 MUST 逐个校验，新增变体漏分支
        // 即触发编译错误，MUST NOT 靠默认放行（ADR 0002 §3）。
        GameplayCommandKind::CastPoint { caster, .. }
        | GameplayCommandKind::CastDirection { caster, .. } => caster == EntityId::NONE,
        GameplayCommandKind::CastArea {
            caster, radius_raw, ..
        } => caster == EntityId::NONE || radius_raw < 0,
        GameplayCommandKind::LearnAbility { hero, .. }
        | GameplayCommandKind::LevelUpHero { hero } => hero == EntityId::NONE,
        // P18 唯一新增变体：酒馆买活两个实体字段 MUST 逐个校验，新增变体
        // 漏分支即触发编译错误，MUST NOT 靠默认放行（ADR 0002 §3）。
        GameplayCommandKind::BuybackHero { hero, tavern } => {
            hero == EntityId::NONE || tavern == EntityId::NONE
        }
    };
    if invalid {
        return Err(GameplayCommandError::InvalidEntity);
    }
    Ok(())
}

/// 玩法命令队列：与 `CommandQueue` 相同的稳定排序键。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct GameplayCommandQueue {
    pending: Vec<GameplayCommand>,
    next_arrival: u64,
}

impl GameplayCommandQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// 校验、冻结到达序号并入队；被接收不等于最终执行成功。
    pub fn submit(&mut self, command: GameplayCommand) -> Result<u64, GameplayCommandError> {
        validate_gameplay_entities(&command.kind)?;
        let arrival = self.next_arrival;
        self.next_arrival += 1;
        self.pending.push(command.with_arrival(arrival));
        Ok(arrival)
    }

    pub fn freeze_frame(&mut self, frame: Frame) -> Vec<GameplayCommand> {
        let (mut due, rest): (Vec<GameplayCommand>, Vec<GameplayCommand>) = self
            .pending
            .drain(..)
            .partition(|command| command.execute_frame <= frame);
        self.pending = rest;
        due.sort_by_key(|command| {
            (
                command.execute_frame,
                command.player_id,
                command.sequence,
                command.arrival(),
            )
        });
        due
    }

    pub fn pending(&self) -> &[GameplayCommand] {
        &self.pending
    }

    pub fn next_arrival(&self) -> u64 {
        self.next_arrival
    }

    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.next_arrival);
        hasher.write_u64(self.pending.len() as u64);
        for command in &self.pending {
            hash_gameplay_command(hasher, command);
        }
    }
}

// ---------------------------------------------------------------------------
// 全局玩法运行态（唯一容器）
// ---------------------------------------------------------------------------

/// 全部玩法运行态的唯一容器，便于进入哈希 / 快照 / 差异诊断。
///
/// P11：`abilities` 承载技能系统新增权威运行态，与 `commands` 的未执行命令
/// 分离；该字段 MUST 同时进入本容器哈希、本容器差异诊断、快照克隆与恢复。
/// P13：`ability_roster` 承载顺延项全量技能系统新增权威运行态，与冻结定义
/// 层技能清单严格区分；本容器哈希 / 差异诊断、快照顶层镜像和恢复校验
/// MUST 同时同步全部字段（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct WorldGameplayState {
    pub players: BTreeMap<u8, PlayerEconomy>,
    pub victory: VictoryState,
    pub ai: AiState,
    pub waves: BTreeMap<u32, WaveState>,
    pub auras: BTreeMap<u32, AuraState>,
    pub behaviors: BTreeMap<DefId, BehaviorSpec>,
    pub abilities: AbilitySystemState,
    /// P13 顺延项全量技能系统权威运行态（只读表现层消费 owned 投影）。
    pub ability_roster: AbilityRosterRuntimeState,
    /// 四族建造约束 + 8 类中立建筑交互的权威运行态（R2 / R4.6 / R9）。
    /// 全落 `BTreeMap` 稳定序，经本容器 `hash` / `first_difference` 与
    /// `Snapshot.gameplay` 克隆恢复四处同步进 FNV-1a 状态哈希与快照；
    /// 挂在本容器内（非 `Snapshot` 新顶层字段）使三版本号零改动。
    pub neutral_buildings: NeutralBuildingState,
    /// C24：最后 11 个固有盲区 code 的逐 code 分派形状派生的整数帧
    /// 权威时效运行态。全落 `BTreeMap` 稳定序，随本容器 `hash` /
    /// `first_difference` 与 `Snapshot.gameplay` 克隆恢复四处同步
    /// （ADR 0002 §6-8 / `CODEBUDDY.md §5`）。
    pub cast_actions: CastActionRuntimeState,
    pub commands: GameplayCommandQueue,
}

impl WorldGameplayState {
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.players.len() as u64);
        for (&player, economy) in &self.players {
            hasher.write_u8(player);
            hasher.write_i64(economy.gold);
            hasher.write_i64(economy.lumber);
            hasher.write_i64(economy.supply_used);
            hasher.write_i64(economy.supply_cap);
            hasher.write_i64(economy.produced);
            match economy.research {
                Some((upgrade, remaining)) => {
                    hasher.write_u8(1);
                    hasher.write_u32(upgrade);
                    hasher.write_u32(remaining);
                }
                None => hasher.write_u8(0),
            }
            hasher.write_u64(economy.upgrades.len() as u64);
            for (&upgrade, &done) in &economy.upgrades {
                hasher.write_u32(upgrade);
                hasher.write_u8(u8::from(done));
            }
            hasher.write_u8(u8::from(economy.active));
        }
        hasher.write_u8(u8::from(self.victory.resolved));
        // Option 必须带 tag，区分 `None` 与 `Some(0)`，避免可构造的哈希碰撞。
        match self.victory.winner {
            Some(player) => {
                hasher.write_u8(1);
                hasher.write_u8(player);
            }
            None => hasher.write_u8(0),
        }
        hasher.write_u64(self.victory.resolved_frame);
        // v30：AI 目标集合按显式长度 + `BTreeSet` 稳定席位序编码进同一条
        // FNV-1a 链，取代 v18 的显式 Option tag；漏接任一目标（尤其第二个）
        // MUST 在反向验证中验红（ADR 0002 §6 / CODEBUDDY.md §5）。
        hasher.write_u64(self.ai.targets.len() as u64);
        for &player in &self.ai.targets {
            hasher.write_u8(player);
        }
        hasher.write_u64(self.ai.next_decision_frame);
        hasher.write_u32(self.ai.decision_period);
        hasher.write_u64(self.ai.pending_tasks.len() as u64);
        for (&id, &remaining) in &self.ai.pending_tasks {
            hasher.write_u32(id);
            hasher.write_u32(remaining);
        }
        hasher.write_u64(self.waves.len() as u64);
        for (&id, wave) in &self.waves {
            hasher.write_u32(id);
            hasher.write_u32(wave.period);
            hasher.write_u32(wave.remaining);
            hasher.write_u32(wave.count);
        }
        hasher.write_u64(self.auras.len() as u64);
        for (&id, aura) in &self.auras {
            hasher.write_u32(id);
            hasher.write_u64(aura.source.value());
            hasher.write_u32(aura.ability);
            hasher.write_u32(aura.remaining);
            // C25：三解 side / Q47.16 raw 半径 / 整数帧时效三个新增
            // 权威字段显式小端编码进 FNV-1a，漏接 MUST 验红。
            hasher.write_u8(aura.side);
            hasher.write_i64(aura.radius_raw);
            hasher.write_u32(aura.duration_frames);
        }
        hasher.write_u64(self.behaviors.len() as u64);
        for (&id, spec) in &self.behaviors {
            hasher.write_u32(id);
            hasher.write_u32(spec.id);
            hasher.write_u8(effect_kind_code(spec.extra_effect.kind));
            hasher.write_i64(spec.extra_effect.amount);
            hasher.write_u32(spec.extra_effect.duration_frames);
        }
        // P11：技能系统全部权威运行态进入 FNV-1a，字段顺序与
        // AbilitySystemState::first_difference() 一致。
        self.abilities.hash(hasher);
        // P13：顺延项全量技能系统权威运行态进入同一条 FNV-1a 链，
        // 字段顺序与 AbilityRosterRuntimeState::first_difference() 一致。
        self.ability_roster.hash(hasher);
        // 四族建造约束 + 8 类中立建筑权威运行态进入同一条 FNV-1a 链，
        // 字段顺序与 NeutralBuildingState::first_difference() 一致；
        // 漏接任一字段 MUST 在反向验证中验红（CODEBUDDY.md §5）。
        self.neutral_buildings.hash(hasher);
        // C24：逐 code 分派形状派生的整数帧权威时效进入同一条 FNV-1a 链，
        // 字段顺序与 CastActionRuntimeState::first_difference() 一致；
        // 漏接 MUST 在反向验证中验红（CODEBUDDY.md §5）。
        self.cast_actions.hash(hasher);
        self.commands.hash(hasher);
    }

    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.players != other.players {
            return Some("gameplay_players");
        }
        if self.victory != other.victory {
            return Some("victory");
        }
        // v30：目标集合 / 日程 / 周期 / 待处理状态各有独立诊断名，
        // `ai_targets` 覆盖第二个目标漏接的独立定位。
        if let Some(field) = self.ai.first_difference(&other.ai) {
            return Some(field);
        }
        if self.waves != other.waves {
            return Some("waves");
        }
        if self.auras != other.auras {
            // C25：新增权威字段按稳定 `BTreeMap` 键序返回独立诊断名，
            // 键集合不同仍回落既有 "auras" 诊断名。
            if self.auras.len() == other.auras.len() {
                for (&id, aura) in &self.auras {
                    let Some(other_aura) = other.auras.get(&id) else {
                        break;
                    };
                    if let Some(field) = aura_state_first_difference(aura, other_aura) {
                        return Some(field);
                    }
                }
            }
            return Some("auras");
        }
        if self.behaviors != other.behaviors {
            return Some("behaviors");
        }
        if let Some(field) = self.abilities.first_difference(&other.abilities) {
            return Some(field);
        }
        // P13：新增权威运行态按同一稳定顺序返回首个差异字段。
        if let Some(field) = self.ability_roster.first_difference(&other.ability_roster) {
            return Some(field);
        }
        // 四族建造约束 + 8 类中立建筑：新增权威运行态按同一稳定顺序
        // 返回首个差异字段（ADR 0002 §6 / CODEBUDDY.md §5）。
        if let Some(field) = self
            .neutral_buildings
            .first_difference(&other.neutral_buildings)
        {
            return Some(field);
        }
        // C24：新增权威运行态按同一稳定顺序返回首个差异字段。
        if let Some(field) = self.cast_actions.first_difference(&other.cast_actions) {
            return Some(field);
        }
        if self.commands != other.commands {
            return Some("gameplay_commands");
        }
        None
    }
}

#[cfg(test)]
#[path = "gameplay_tests.rs"]
mod tests;
