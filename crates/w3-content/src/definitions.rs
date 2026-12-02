//! SLK 中立行到冻结定义的转换，以及冻结定义的内容哈希。
//!
//! 对应 OpenSpec change `p5-gameplay-systems` 任务 1.1（SLK 表 → 冻结定义与
//! 内容哈希）；需求见 `specs/gameplay-systems/spec.md` 的 `Frozen content definitions`。
//!
//! ## 定位与边界
//!
//! - 本模块是**纯转换层**：输入是 [`SlkTable`] 的中立行，输出是中立、无
//!   `w3-core` 依赖的冻结定义。字段只用 `String` / `i64` / `bool`，不含
//!   `SimFixed`、不含任何 `f64`。`w3-core` 不依赖本 crate，app 层参照
//!   `inject.rs` 的冻结边界，再把中立定义转换成 `w3-core` 类型并注入对局。
//! - 上游 SLK 的数值列既可能是 JSON 整数，也可能是十进制字符串或浮点字符串
//!   （如 `spd` / `cool1` / `avgdmg1`）。本层在边界把浮点字符串按
//!   `SimFixed` Q47.16 意图**显式转成定宽整数**（[`de_i64`] 取整数部分，
//!   [`de_fixed_raw`] 取 `round(value × 2^16)` 的 raw），全程纯整数运算、
//!   不执行任何 `f64` 算术，因此 `f64` 绝不进入冻结定义 / 权威状态 / 快照 /
//!   状态哈希（ADR 0002 / ADR 0004）。
//! - 内容哈希在一次转换后作为对局配置的一部分（进快照头），不在运行时读表、
//!   不支持热更新；热更新与恢复校验由 `w3-core` 侧负责。
//!
//! ## 输入组织
//!
//! [`DefinitionTables`] 用具名字段显式标注每张表属于哪一类定义。第一版只支持
//! 四类「规范化合成表」（`units` / `abilities` / `items` / `upgrades`，列名是
//! 内容层自定义键，保留以兼容既有合成 fixture）。真实导出表以 `*_data` /
//! `*_balance` 等可选字段给出；单位定义跨 `unit_data` / `unit_balance` /
//! `unit_weapons` / `unit_abilities` 四张表按主键 join（见下）。同一类既有
//! 规范化表又有真实表时，**真实表优先**、规范化表忽略，避免两套主键 /
//! 列名落进同一行产生歧义。
//!
//! ## 字段映射
//!
//! 字段映射用 `#[serde(rename = "...", alias = "...")]`：
//! - 旧合成 fixture 的规范化列名（`unitID` / `hitPoints` / `abilityID` /
//!   `manaCost` …）以 `rename` / `alias` 保留，既有测试不破坏；
//! - 真实导出列名（见 `WC3-MELEE-RULES.md` 事实清单）以 `alias` 或独立字段
//!   接入；真实表未列出的列由 serde 忽略，schema 增长不破坏读取器。
//!
//! 主键：单位表四张各自使用 `unitID` / `unitBalanceID` / `unitWeapID` /
//! `unitAbilID`，四个别名都映射到 `UnitDef::id`；技能表 `abilityID` / `alias`；
//! 物品表 `itemID`；升级表 `upgradeID` / `upgradeid`。
//!
//! ## 默认值口径（明确、可复现）
//!
//! - **键缺失或值为 `null`**：数值字段取 `0`，字符串字段取 `""`，
//!   布尔字段取 `false`。缺失与 `null` 走同一默认值。
//! - 数值列接受 JSON 整数、可解析的十进制字符串、有限小数（浮点字符串 / JSON
//!   浮点）；整数列按「四舍五入、.5 远离零」取整数部分、定点列按
//!   `round(value × 2^16)` 取 raw；越界 / 非数字 / 非有限值按边界错误拒绝。
//! - 主键列必须为非空字符串；缺失、空串或 `null` 返回
//!   [`DefinitionError::MissingId`]。
//! - 数值不做取值范围裁剪、不解释游戏语义，全部是原始整数，交由 app /
//!   `w3-core` 层在冻结时决定约束。
//!
//! ## 机制数值（`MechanismValues`）
//!
//! 克制倍率 / 经验阈值 / 买活 / leash / 回购等机制常量在经典客户端里由
//! 专用平衡表提供，不在四类实体表列集合中；本层用一个**可选** `misc` 表作
//! 注入扩展点（列名是内容层自定义键，不是导出真值字段名）。缺表 / 缺列一律
//! 取 [`MechanismValues::default()`] 的显式合成整数（`[待核]` 占位），不臆造
//! 语义；app 层把它注入 `w3-core` 的冻结定义，令机制结算以注入值优先、
//! 未注入时回落到内核 `SYNTHETIC_*` 默认（见 `inject.rs` / `gameplay.rs`）。
//!
//! ## 重复 ID 口径
//!
//! 同一类别内的 ID 必须唯一，重复返回 [`DefinitionError::DuplicateId`]；
//! 每类定义输出时按 `id` 升序排列（用 `BTreeMap` 收集）。
//!
//! ## `content_hash` 编码约定
//!
//! 与 `w3-core::StateHasher` 同精神但本 crate 内独立实现：FNV-1a 64 位，
//! offset basis `0xcbf2_9ce4_8422_2325`、prime `0x0000_0100_0000_01b3`，
//! 逐字节 `hash = (hash ^ byte).wrapping_mul(prime)`，与平台字节序无关。
//! 字段集或编码变化时递增 [`CONTENT_HASH_SCHEMA`] 作版本域分隔；
//! `i64` / `u64` 用 `to_le_bytes()`（显式小端），`bool` 写单字节 `0` / `1`，
//! `String` 写「`u64` 小端字节长度 + UTF-8 字节」。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};

use crate::table::{SlkTable, TableError};

/// FNV-1a 64 位 offset basis，与 `w3-core::StateHasher` 一致。
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64 位 prime，与 `w3-core::StateHasher` 一致。
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Q47.16 定点缩放（与 `w3-core::SCALE` 同值，本层只作整数换算用）。
const FIXED_SCALE: i128 = 1 << 16;

/// 内容哈希编码版本；字段集或编码顺序变化时递增。
pub const CONTENT_HASH_SCHEMA: u64 = 3;

/// 冻结定义的类别，用于错误定位与哈希的类别域分隔。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DefinitionKind {
    /// 单位定义。
    Unit,
    /// 技能定义。
    Ability,
    /// 物品定义。
    Item,
    /// 升级定义。
    Upgrade,
    /// 机制数值段（仅用于错误定位，不参与四类定义的哈希域分隔）。
    Mechanism,
    /// 单位角色映射行（仅用于错误定位，不参与四类定义的哈希域分隔）。
    UnitRole,
    /// 商店货架清单行（仅用于错误定位，不参与四类定义的哈希域分隔）。
    ShopShelf,
    /// 野怪营地脚本行（仅用于错误定位，不参与四类定义的哈希域分隔）。
    CampScript,
    /// 掉落表条目行（仅用于错误定位，不参与四类定义的哈希域分隔）。
    DropTable,
    /// 中立类别登记行（仅用于错误定位，不参与四类定义的哈希域分隔）。
    NeutralCategory,
    /// 单位战斗类型码行（R5.3，仅用于错误定位，不参与四类定义的哈希域分隔）。
    UnitCombatType,
    /// 两套 `DefId` 空间对齐别名行（块三十四，仅用于错误定位）。
    ItemDefAlias,
}

impl DefinitionKind {
    /// 哈希编码用的固定类别标签，与枚举声明顺序解耦。
    fn tag(&self) -> u8 {
        match self {
            Self::Unit => 1,
            Self::Ability => 2,
            Self::Item => 3,
            Self::Upgrade => 4,
            Self::Mechanism => 5,
            Self::UnitRole => 6,
            Self::ShopShelf => 7,
            Self::CampScript => 8,
            Self::DropTable => 9,
            Self::NeutralCategory => 10,
            Self::UnitCombatType => 11,
            Self::ItemDefAlias => 12,
        }
    }

    /// 英文错误文本用的类别标签。
    fn label(&self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Ability => "ability",
            Self::Item => "item",
            Self::Upgrade => "upgrade",
            Self::Mechanism => "mechanism",
            Self::UnitRole => "unit_role",
            Self::ShopShelf => "shop_shelf",
            Self::CampScript => "camp_script",
            Self::DropTable => "drop_table",
            Self::NeutralCategory => "neutral_category",
            Self::UnitCombatType => "unit_combat_type",
            Self::ItemDefAlias => "item_def_alias",
        }
    }
}

/// 单位冻结定义（中立结构，字段只用 `String` / `i64` / `bool`）。
///
/// 前六个字段保留第一版规范化合成列名；其余字段接真实导出列。定点列
/// （`speed` / `range` / `acquire` / `regen_hp` …）存 Q47.16 raw，整数列
/// 存原始整数，口径见模块文档。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct UnitDef {
    /// 主键；四个真实表主键列都是它的别名。
    #[serde(
        default,
        rename = "unitID",
        alias = "unitBalanceID",
        alias = "unitWeapID",
        alias = "unitAbilID",
        deserialize_with = "de_string"
    )]
    pub id: String,
    /// 名称。
    #[serde(
        default,
        rename = "Name",
        alias = "comment",
        deserialize_with = "de_string"
    )]
    pub name: String,
    /// 生命上限（旧列 `hitPoints`；真实列 `HP`）。
    #[serde(
        default,
        rename = "hitPoints",
        alias = "HP",
        deserialize_with = "de_i64"
    )]
    pub max_hp: i64,
    /// 法力上限（旧列 `manaPoints`；真实列 `realM`）。
    #[serde(
        default,
        rename = "manaPoints",
        alias = "realM",
        deserialize_with = "de_i64"
    )]
    pub max_mana: i64,
    /// 护甲（旧列 `armor`；真实列 `def`）。
    #[serde(default, rename = "armor", alias = "def", deserialize_with = "de_i64")]
    pub armor: i64,
    /// 是否英雄（旧列 `isHero`）。
    #[serde(default, rename = "isHero", deserialize_with = "de_bool")]
    pub is_hero: bool,

    // ---- UnitBalance / UnitData 整数列 ----
    #[serde(default, rename = "realHP", deserialize_with = "de_i64")]
    pub real_hp: i64,
    #[serde(default, rename = "manaN", deserialize_with = "de_i64")]
    pub mana_max: i64,
    #[serde(default, rename = "realdef", deserialize_with = "de_i64")]
    pub real_def: i64,
    #[serde(default, rename = "defType", deserialize_with = "de_string")]
    pub def_type: String,
    /// 建造 / 训练时间（原始整数，交由 app 层换算成帧）。
    #[serde(default, rename = "bldtm", deserialize_with = "de_i64")]
    pub build_time: i64,
    #[serde(
        default,
        rename = "goldcost",
        alias = "goldCost",
        deserialize_with = "de_i64"
    )]
    pub gold_cost: i64,
    #[serde(
        default,
        rename = "lumbercost",
        alias = "lumberCost",
        deserialize_with = "de_i64"
    )]
    pub lumber_cost: i64,
    #[serde(default, rename = "level", deserialize_with = "de_i64")]
    pub level: i64,
    /// `type` 是 Rust 关键字，字段名用 `unit_type`。
    #[serde(default, rename = "type", deserialize_with = "de_string")]
    pub unit_type: String,
    #[serde(default, rename = "race", deserialize_with = "de_string")]
    pub race: String,
    /// 食物 / 人口：制造 / 占用（R3）。
    #[serde(default, rename = "fmade", deserialize_with = "de_i64")]
    pub food_made: i64,
    #[serde(default, rename = "fused", deserialize_with = "de_i64")]
    pub food_used: i64,
    #[serde(default, rename = "stockMax", deserialize_with = "de_i64")]
    pub stock_max: i64,
    #[serde(default, rename = "stockRegen", deserialize_with = "de_i64")]
    pub stock_regen: i64,
    #[serde(default, rename = "stockStart", deserialize_with = "de_i64")]
    pub stock_start: i64,
    #[serde(default, rename = "bountyplus", deserialize_with = "de_i64")]
    pub bounty_plus: i64,
    #[serde(default, rename = "bountydice", deserialize_with = "de_i64")]
    pub bounty_dice: i64,
    #[serde(default, rename = "bountysides", deserialize_with = "de_i64")]
    pub bounty_sides: i64,

    // ---- 定点列（Q47.16 raw，纯整数换算）----
    #[serde(default, rename = "spd", deserialize_with = "de_fixed_raw")]
    pub speed: i64,
    #[serde(default, rename = "minSpd", deserialize_with = "de_fixed_raw")]
    pub min_speed: i64,
    #[serde(default, rename = "maxSpd", deserialize_with = "de_fixed_raw")]
    pub max_speed: i64,
    #[serde(default, rename = "regenHP", deserialize_with = "de_fixed_raw")]
    pub regen_hp: i64,
    #[serde(default, rename = "regenMana", deserialize_with = "de_fixed_raw")]
    pub regen_mana: i64,
    #[serde(default, rename = "turnRate", deserialize_with = "de_fixed_raw")]
    pub turn_rate: i64,
    #[serde(default, rename = "cool1", deserialize_with = "de_fixed_raw")]
    pub cooldown: i64,
    #[serde(default, rename = "mincool1", deserialize_with = "de_fixed_raw")]
    pub min_cooldown: i64,
    #[serde(default, rename = "avgdmg1", deserialize_with = "de_fixed_raw")]
    pub avg_damage: i64,
    #[serde(default, rename = "rangeN1", deserialize_with = "de_fixed_raw")]
    pub range: i64,
    #[serde(default, rename = "minRange", deserialize_with = "de_fixed_raw")]
    pub min_range: i64,
    #[serde(default, rename = "acquire", deserialize_with = "de_fixed_raw")]
    pub acquire: i64,

    // ---- UnitWeapons 整数 / 字符串列 ----
    #[serde(default, rename = "dice1", deserialize_with = "de_i64")]
    pub dice: i64,
    #[serde(default, rename = "sides1", deserialize_with = "de_i64")]
    pub sides: i64,
    #[serde(default, rename = "dmgplus1", deserialize_with = "de_i64")]
    pub damage_plus: i64,
    #[serde(default, rename = "atkType1", deserialize_with = "de_string")]
    pub attack_type: String,
    #[serde(default, rename = "weapType1", deserialize_with = "de_string")]
    pub weapon_type: String,
    #[serde(default, rename = "targs1", deserialize_with = "de_string")]
    pub target_type: String,

    // ---- UnitAbilities 列 ----
    #[serde(default, rename = "abilList", deserialize_with = "de_string")]
    pub abil_list: String,
    #[serde(default, rename = "heroAbilList", deserialize_with = "de_string")]
    pub hero_abil_list: String,
    #[serde(default, rename = "auto", deserialize_with = "de_string")]
    pub auto_abilities: String,
}

/// 技能冻结定义。主键 `abilityID`（合成）/ `alias`（真实导出 4 字符 rawcode）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AbilityDef {
    #[serde(
        default,
        rename = "abilityID",
        alias = "alias",
        deserialize_with = "de_string"
    )]
    pub id: String,
    #[serde(default, rename = "Name", deserialize_with = "de_string")]
    pub name: String,
    /// 法力消耗（旧列 `manaCost`；真实列 `Cost1`）。
    #[serde(
        default,
        rename = "manaCost",
        alias = "Cost1",
        deserialize_with = "de_i64"
    )]
    pub mana_cost: i64,
    /// 冷却（旧列 `cooldown`；真实列 `Cool1`，定点 raw）。
    #[serde(
        default,
        rename = "cooldown",
        alias = "Cool1",
        deserialize_with = "de_fixed_raw"
    )]
    pub cooldown: i64,
    /// 是否英雄技能（真实列 `hero`）。
    #[serde(
        default,
        rename = "hero",
        alias = "isHeroAbility",
        deserialize_with = "de_bool"
    )]
    pub is_hero_ability: bool,

    // ---- AbilityData 列（多等级列选 level 1，其余列由 serde 忽略）----
    #[serde(default, rename = "code", deserialize_with = "de_string")]
    pub base_code: String,
    #[serde(
        default,
        rename = "item",
        alias = "useItem",
        deserialize_with = "de_bool"
    )]
    pub is_item_ability: bool,
    #[serde(default, rename = "race", deserialize_with = "de_string")]
    pub race: String,
    #[serde(default, rename = "levels", deserialize_with = "de_i64")]
    pub levels: i64,
    #[serde(default, rename = "levelSkip", deserialize_with = "de_i64")]
    pub level_skip: i64,
    #[serde(default, rename = "reqLevel", deserialize_with = "de_i64")]
    pub req_level: i64,
    #[serde(default, rename = "priority", deserialize_with = "de_i64")]
    pub priority: i64,
    #[serde(default, rename = "Dur1", deserialize_with = "de_fixed_raw")]
    pub duration: i64,
    #[serde(default, rename = "HeroDur1", deserialize_with = "de_fixed_raw")]
    pub hero_duration: i64,
    #[serde(default, rename = "Rng1", deserialize_with = "de_fixed_raw")]
    pub range: i64,
    #[serde(default, rename = "Area1", deserialize_with = "de_fixed_raw")]
    pub area: i64,
    #[serde(default, rename = "Cast1", deserialize_with = "de_fixed_raw")]
    pub cast: i64,
    #[serde(default, rename = "targs1", deserialize_with = "de_string")]
    pub targs: String,
    #[serde(default, rename = "DataA1", deserialize_with = "de_i64")]
    pub data_a: i64,
    #[serde(default, rename = "DataB1", deserialize_with = "de_i64")]
    pub data_b: i64,
    #[serde(default, rename = "DataC1", deserialize_with = "de_i64")]
    pub data_c: i64,
    #[serde(default, rename = "DataD1", deserialize_with = "de_i64")]
    pub data_d: i64,
    #[serde(default, rename = "DataE1", deserialize_with = "de_i64")]
    pub data_e: i64,
    #[serde(default, rename = "DataF1", deserialize_with = "de_i64")]
    pub data_f: i64,
    #[serde(default, rename = "DataG1", deserialize_with = "de_i64")]
    pub data_g: i64,
    #[serde(default, rename = "DataH1", deserialize_with = "de_i64")]
    pub data_h: i64,
    #[serde(default, rename = "DataI1", deserialize_with = "de_i64")]
    pub data_i: i64,
    #[serde(default, rename = "UnitID1", deserialize_with = "de_string")]
    pub unit_id: String,
    #[serde(default, rename = "BuffID1", deserialize_with = "de_string")]
    pub buff_id: String,
    #[serde(default, rename = "EfctID1", deserialize_with = "de_string")]
    pub effect_id: String,
}

/// 物品冻结定义。主键 `itemID`。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ItemDef {
    #[serde(default, rename = "itemID", deserialize_with = "de_string")]
    pub id: String,
    #[serde(default, rename = "Name", deserialize_with = "de_string")]
    pub name: String,
    /// 金币价格（旧列 `goldCost`；真实列 `goldcost`）。
    #[serde(
        default,
        rename = "goldCost",
        alias = "goldcost",
        deserialize_with = "de_i64"
    )]
    pub gold_cost: i64,
    /// 使用次数（旧列 `charges`；真实列 `uses`）。
    #[serde(
        default,
        rename = "charges",
        alias = "uses",
        deserialize_with = "de_i64"
    )]
    pub charges: i64,
    /// 是否永久物品（旧列 `permanent`）；真实列用 `perishable` 取反由 app 层判定。
    #[serde(default, rename = "permanent", deserialize_with = "de_bool")]
    pub is_permanent: bool,

    // ---- ItemData 列 ----
    #[serde(default, rename = "class", deserialize_with = "de_string")]
    pub class: String,
    #[serde(default, rename = "Level", deserialize_with = "de_i64")]
    pub level: i64,
    #[serde(default, rename = "oldLevel", deserialize_with = "de_i64")]
    pub old_level: i64,
    #[serde(default, rename = "abilList", deserialize_with = "de_string")]
    pub abil_list: String,
    #[serde(default, rename = "cooldownID", deserialize_with = "de_string")]
    pub cooldown_group: String,
    #[serde(default, rename = "ignoreCD", deserialize_with = "de_bool")]
    pub ignore_cooldown: bool,
    #[serde(default, rename = "usable", deserialize_with = "de_bool")]
    pub usable: bool,
    #[serde(default, rename = "perishable", deserialize_with = "de_bool")]
    pub perishable: bool,
    #[serde(default, rename = "droppable", deserialize_with = "de_bool")]
    pub droppable: bool,
    #[serde(default, rename = "pawnable", deserialize_with = "de_bool")]
    pub pawnable: bool,
    #[serde(default, rename = "sellable", deserialize_with = "de_bool")]
    pub sellable: bool,
    #[serde(
        default,
        rename = "lumbercost",
        alias = "lumberCost",
        deserialize_with = "de_i64"
    )]
    pub lumber_cost: i64,
    #[serde(default, rename = "HP", deserialize_with = "de_i64")]
    pub hp: i64,
    #[serde(default, rename = "stockMax", deserialize_with = "de_i64")]
    pub stock_max: i64,
    #[serde(default, rename = "stockRegen", deserialize_with = "de_i64")]
    pub stock_regen: i64,
    #[serde(default, rename = "stockStart", deserialize_with = "de_i64")]
    pub stock_start: i64,
}

/// 升级 / 科技冻结定义。主键 `upgradeID`（合成）/ `upgradeid`（真实）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct UpgradeDef {
    #[serde(
        default,
        rename = "upgradeID",
        alias = "upgradeid",
        deserialize_with = "de_string"
    )]
    pub id: String,
    #[serde(default, rename = "Name", deserialize_with = "de_string")]
    pub name: String,
    #[serde(
        default,
        rename = "maxLevel",
        alias = "maxlevel",
        deserialize_with = "de_i64"
    )]
    pub max_level: i64,
    /// 基础金币消耗（旧列 `goldBase`；真实列 `goldbase`）。
    #[serde(
        default,
        rename = "goldBase",
        alias = "goldbase",
        deserialize_with = "de_i64"
    )]
    pub gold_cost_base: i64,
    /// 基础研究时间（旧列 `timeBase`；真实列 `timebase`）。
    #[serde(
        default,
        rename = "timeBase",
        alias = "timebase",
        deserialize_with = "de_i64"
    )]
    pub time_base: i64,

    // ---- UpgradeData 列 ----
    #[serde(default, rename = "race", deserialize_with = "de_string")]
    pub race: String,
    #[serde(default, rename = "class", deserialize_with = "de_string")]
    pub class: String,
    #[serde(default, rename = "global", deserialize_with = "de_bool")]
    pub global: bool,
    #[serde(default, rename = "used", deserialize_with = "de_bool")]
    pub used: bool,
    #[serde(default, rename = "inherit", deserialize_with = "de_bool")]
    pub inherit: bool,
    #[serde(default, rename = "goldmod", deserialize_with = "de_i64")]
    pub gold_mod: i64,
    #[serde(
        default,
        rename = "lumberbase",
        alias = "lumberBase",
        deserialize_with = "de_i64"
    )]
    pub lumber_base: i64,
    #[serde(default, rename = "lumbermod", deserialize_with = "de_i64")]
    pub lumber_mod: i64,
    #[serde(default, rename = "timemod", deserialize_with = "de_i64")]
    pub time_mod: i64,
    #[serde(default, rename = "effect1", deserialize_with = "de_string")]
    pub effect1: String,
    #[serde(default, rename = "base1", deserialize_with = "de_i64")]
    pub base1: i64,
    #[serde(default, rename = "mod1", deserialize_with = "de_i64")]
    pub mod1: i64,
    #[serde(default, rename = "code1", deserialize_with = "de_string")]
    pub code1: String,
    #[serde(default, rename = "effect2", deserialize_with = "de_string")]
    pub effect2: String,
    #[serde(default, rename = "base2", deserialize_with = "de_i64")]
    pub base2: i64,
    #[serde(default, rename = "mod2", deserialize_with = "de_i64")]
    pub mod2: i64,
    #[serde(default, rename = "code2", deserialize_with = "de_string")]
    pub code2: String,
}

/// 机制数值注入扩展点（合成配置，不是导出真值字段名）。
///
/// 字段全部为纯整数；矩阵 / 阈值 / 分档表用 JSON 数组列承载，避免为 16 个
/// 全量机制常量注入补丁（列名是内容层自定义键、非导出真值字段名）。
///
/// 覆盖内核 7 段冻结常量中 `MechanismValues` 尚未暴露的字段：复活 / 主城
/// 升级 / 族特色机制 / 技能系统 / 商店道具 / 野怪剩余常量 / 买活木材段。
/// 每个字段 `None` 表示该常量未注入，app 层回落内核 `SYNTHETIC_*`
/// 合成占位默认值（`[待核]`）；`Some(value)` 表示本机导出表提供了该常量，
/// 注入优先。缺表 / 缺列时全部 `None`，`defs_hash` / `content_hash` 与既有
/// fallback 逐字节一致、既有行为不变（ADR 0001 / 0004）。
///
/// 数值统一用 `Option<i64>` 承载：帧数 / 类别码 / 比例 / 半径（Q47.16 raw）
/// 均为非负小整数，app 层按目标字段类型显式 `clamp` 转换，不静默溢出。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ConstantsPatch {
    // 英雄复活（ReviveConstants）。
    pub revive_gold_base: Option<i64>,
    pub revive_gold_per_level: Option<i64>,
    pub revive_gold_cap: Option<i64>,
    pub revive_lumber_base: Option<i64>,
    pub revive_lumber_per_level: Option<i64>,
    pub revive_lumber_cap: Option<i64>,
    pub revive_food_cost: Option<i64>,
    pub revive_frames_base: Option<i64>,
    pub revive_frames_per_level: Option<i64>,
    pub revive_frames_cap: Option<i64>,
    pub revive_hp_restore_percent: Option<i64>,
    pub revive_mana_restore_percent: Option<i64>,
    // 主城升级（TownHallConstants）。
    pub town_hall_tier2_gold: Option<i64>,
    pub town_hall_tier2_lumber: Option<i64>,
    pub town_hall_price_delta_gold: Option<i64>,
    pub town_hall_price_delta_lumber: Option<i64>,
    pub town_hall_frames: Option<i64>,
    // 族特色机制（FactionMechanicsConstants）。
    pub faction_day_frames: Option<i64>,
    pub faction_night_frames: Option<i64>,
    pub faction_blight_expansion_frames: Option<i64>,
    pub faction_corpse_decay_frames: Option<i64>,
    pub faction_blight_regen_per_frame: Option<i64>,
    pub faction_moon_well_restore: Option<i64>,
    pub faction_entangle_mine_interval: Option<i64>,
    pub faction_haunted_mine_interval: Option<i64>,
    pub faction_stealth_detect_radius: Option<i64>,
    pub faction_opening_phase_offset_frames: Option<i64>,
    // 技能系统（AbilitySystemConstants）。
    pub ability_zone_frames: Option<i64>,
    pub ability_summon_frames: Option<i64>,
    pub ability_summon_hp: Option<i64>,
    pub ability_aura_radius_raw: Option<i64>,
    pub ability_proc_modulus: Option<i64>,
    pub ability_transform_frames: Option<i64>,
    pub ability_chain_bounces: Option<i64>,
    pub ability_chain_damage: Option<i64>,
    pub ability_point_radius_raw: Option<i64>,
    pub ability_rng_mix_salt: Option<i64>,
    // 商店 / 道具（ItemShopConstants）。
    pub item_shop_bag_slots: Option<i64>,
    pub item_shop_pickup_radius_raw: Option<i64>,
    pub item_shop_shop_interact_radius_raw: Option<i64>,
    pub item_shop_sell_ratio_percent: Option<i64>,
    pub item_shop_default_charges: Option<i64>,
    pub item_shop_default_cooldown_frames: Option<i64>,
    pub item_shop_town_portal_cast_frames: Option<i64>,
    pub item_shop_town_portal_max_uses: Option<i64>,
    pub item_shop_town_portal_charge_cost: Option<i64>,
    pub item_shop_default_stock_max: Option<i64>,
    pub item_shop_default_replenish_interval_frames: Option<i64>,
    pub item_shop_town_hall_class: Option<i64>,
    pub item_shop_shop_class: Option<i64>,
    // 野怪剩余常量（CreepConstants）。
    pub creep_acquisition_range_raw: Option<i64>,
    pub creep_day_frames: Option<i64>,
    pub creep_night_frames: Option<i64>,
    pub creep_camp_tier_0: Option<i64>,
    pub creep_camp_tier_1: Option<i64>,
    pub creep_camp_tier_2: Option<i64>,
    pub creep_random_pool_category: Option<i64>,
    pub creep_item_charges: Option<i64>,
    pub creep_item_cooldown_frames: Option<i64>,
    pub creep_ai_decision_period: Option<i64>,
    // 买活木材段（BuybackConstants 的剩余字段）。
    pub melee_buyback_lumber_base: Option<i64>,
    pub melee_buyback_lumber_per_level: Option<i64>,
    pub melee_buyback_lumber_cap: Option<i64>,
    // 块二：R3.2 维护费 / R5.4 溅射弹射 / R5.6 空中单位 / R4.5 防御建筑
    // 的可注入战斗机制常量（缺列全部 `None` → 回落中性默认、行为不变）。
    pub combat_gather_gold_base: Option<i64>,
    pub combat_upkeep_low_threshold: Option<i64>,
    pub combat_upkeep_high_threshold: Option<i64>,
    pub combat_upkeep_low_percent: Option<i64>,
    pub combat_upkeep_high_percent: Option<i64>,
    pub combat_splash_radius_raw: Option<i64>,
    pub combat_splash_falloff_percent: Option<i64>,
    pub combat_bounce_targets: Option<i64>,
    pub combat_bounce_falloff_percent: Option<i64>,
    // 攻击方式码：0=Normal / 1=Splash / 2=Bounce，按攻击类型码 0..6 定长
    // （R5.3 维度 7 行，块三十扩展；新增 4..6 默认中性、不冒充真值）。
    pub combat_attack_mode_0: Option<i64>,
    pub combat_attack_mode_1: Option<i64>,
    pub combat_attack_mode_2: Option<i64>,
    pub combat_attack_mode_3: Option<i64>,
    pub combat_attack_mode_4: Option<i64>,
    pub combat_attack_mode_5: Option<i64>,
    pub combat_attack_mode_6: Option<i64>,
    // 空中单位布尔码：0=地面 / 1=空中，按攻击类型码 0..6 定长。
    pub combat_flying_0: Option<i64>,
    pub combat_flying_1: Option<i64>,
    pub combat_flying_2: Option<i64>,
    pub combat_flying_3: Option<i64>,
    pub combat_flying_4: Option<i64>,
    pub combat_flying_5: Option<i64>,
    pub combat_flying_6: Option<i64>,
    pub combat_defense_auto_engage: Option<i64>,
    pub combat_defense_acquisition_range_raw: Option<i64>,
    // 块三：R6.1 经验自动升级 / 等级上限 / R6.4 升级属性成长（默认中性）。
    pub combat_hero_auto_level: Option<i64>,
    pub combat_hero_level_cap: Option<i64>,
    pub combat_hero_hp_per_level: Option<i64>,
    pub combat_hero_damage_per_level: Option<i64>,
    pub combat_hero_mana_per_level: Option<i64>,
    // 块四：R6.4 三属性派生 / 护甲减伤（默认中性）。
    pub combat_hero_str_per_level: Option<i64>,
    pub combat_hero_agi_per_level: Option<i64>,
    pub combat_hero_int_per_level: Option<i64>,
    pub combat_hp_per_str: Option<i64>,
    pub combat_mana_per_int: Option<i64>,
    pub combat_armor_per_agi: Option<i64>,
    pub combat_armor_reduction_percent_per_point: Option<i64>,
    // 块五：R4.6 建造占位校验 / R8.2 营地分级收益（默认中性）。
    pub combat_build_placement_check: Option<i64>,
    pub combat_tier_xp_percent: Option<i64>,
    pub combat_tier_gold_percent: Option<i64>,
    // 块六：R8.4 野怪夜间睡眠抑制索敌 / R6.1 击杀敌方单位经验（默认中性）。
    pub combat_creep_sleep_blocks_attacks: Option<i64>,
    pub combat_kill_unit_xp: Option<i64>,
    // 块七：R3.1 木材采集 / R3.3 并行采集工人数上限（默认中性）。
    pub combat_gather_lumber_base: Option<i64>,
    pub combat_max_parallel_gatherers: Option<i64>,
    // 块八：R11.1 摧毁全部建筑判胜 / R10.4 隐身目标免被攻击（默认中性）。
    pub combat_victory_requires_buildings: Option<i64>,
    pub combat_stealth_blocks_attacks: Option<i64>,
    // 块九：R1.5 金矿结算产金 / R10.3 回血实际恢复生命（默认中性）。
    pub combat_mine_gold_per_settle: Option<i64>,
    pub combat_regen_hp_per_tick: Option<i64>,
    // 块十：R1.5 食尸回血 / R3.4 月亮井恢复（默认中性）。
    pub combat_corpse_consume_hp: Option<i64>,
    pub combat_moon_well_auto_restore: Option<i64>,
    // 块十一：R1.2 扎根古树不可移动 / R5.6 视线阻挡（默认中性）。
    pub combat_rooted_ancients_block_move: Option<i64>,
    pub combat_sight_blocker_radius_raw: Option<i64>,
    // 块十二：R6.1 / R6.5 三类经验机制真正参与入账（默认中性）。
    pub combat_xp_settlement_gate: Option<i64>,
    pub combat_xp_per_hero_tier_factor: Option<i64>,
    // 块十三：R7.1 / R6 光环受益集真正参与结算（默认中性）。
    pub combat_aura_regen_hp_per_tick: Option<i64>,
    pub combat_aura_regen_mana_per_tick: Option<i64>,
    // 块十四：R5 / R6 区域状态真正参与结算（默认中性）。
    pub combat_zone_damage_per_tick: Option<i64>,
    pub combat_zone_regen_hp_per_tick: Option<i64>,
    // 查漏补缺：R3.2 木材维护费 / R6.5 建筑击杀与召唤物折减（默认中性）。
    pub combat_upkeep_lumber_low_percent: Option<i64>,
    pub combat_upkeep_lumber_high_percent: Option<i64>,
    pub combat_building_kill_xp_switch: Option<i64>,
    pub combat_summon_kill_xp_factor: Option<i64>,
    // 块十五：R6.4 力量→攻击换算（默认中性）。
    pub combat_damage_per_str: Option<i64>,
    // 块十七：R8.2 营地等级 → 掉落梯度解锁步长（默认中性）。
    pub combat_tier_drop_unlock_step: Option<i64>,
    // 块十八：R3.2 维护费阈值 fallback 三行 + 选行索引（默认中性）。
    pub combat_upkeep_row_index: Option<i64>,
    pub combat_upkeep_row_0_low: Option<i64>,
    pub combat_upkeep_row_0_high: Option<i64>,
    pub combat_upkeep_row_1_low: Option<i64>,
    pub combat_upkeep_row_1_high: Option<i64>,
    pub combat_upkeep_row_2_low: Option<i64>,
    pub combat_upkeep_row_2_high: Option<i64>,
    /// 块二十一 R1.5 / R3.3 单矿采集（默认 None 中性、回落既有全局近似）。
    pub combat_gold_mine_initial: Option<i64>,
    pub combat_gold_mine_max_workers: Option<i64>,
    pub combat_gold_mine_per_tick: Option<i64>,
    /// 块二十三 R5 / R6 链式弹跳 / 点目标结算（默认 None 中性、不启用）。
    pub combat_chain_bounce_damage_per_tick: Option<i64>,
    pub combat_point_target_damage_per_tick: Option<i64>,
    pub combat_point_target_radius_raw: Option<i64>,
    /// 块二十四 R6 变身状态按 `state_code` 分档结算（默认 None 中性、不启用）。
    pub combat_transform_damage_per_state_code: Option<i64>,
    pub combat_transform_regen_hp_per_state_code: Option<i64>,
    /// 块二十八 R6 被动 proc / Buff 分类登记集合结算（默认 None 中性、不启用）。
    pub combat_passive_proc_damage_per_tick: Option<i64>,
    pub combat_passive_proc_random_regen_hp_per_tick: Option<i64>,
    pub combat_buff_category_damage_per_tick: Option<i64>,
    pub combat_buff_category_regen_hp_per_tick: Option<i64>,
    /// 块三十一 R10.3 月亮井存量份数（默认 None 中性、不启用存量消耗）。
    pub combat_moon_well_charges: Option<i64>,
    /// 块三十三 R6.4 攻击间隔基准整数帧（默认 None 中性、不启用攻速门控）。
    pub combat_base_attack_interval_frames: Option<i64>,
    /// 块三十三 R6.4 每点敏捷攻击加速百分比（默认 None 中性）。
    pub combat_agi_attack_speed_percent_per_point: Option<i64>,
}

/// 单元格各造一个列名。缺列时取 [`MechanismValues::default()`] 的显式合成
/// 整数（`[待核]` 占位口径），不臆造语义、不冒充原版真值（ADR 0001 / 0004）。
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct MechanismValues {
    /// 「攻击类型 × 护甲类型」克制倍率表（百分比整数，4×4）。
    pub damage_matrix: Vec<Vec<i64>>,
    /// 英雄经验阈值分档（累计经验门槛）。
    pub hero_xp_thresholds: Vec<i64>,
    /// 按英雄等级分档递减的经验因子（百分比整数）。
    pub xp_tier_factors: Vec<i64>,
    /// 全局经验池因子（百分比整数）。
    pub hero_level_xp_factor: i64,
    /// 买活黄金基数 / 每级系数 / 绝对上限。
    pub buyback_gold_base: i64,
    pub buyback_gold_per_level: i64,
    pub buyback_gold_cap: i64,
    /// 买活时间基数 / 每级系数 / 绝对上限（整数帧）。
    pub buyback_frames_base: i64,
    pub buyback_frames_per_level: i64,
    pub buyback_frames_cap: i64,
    /// 买活入场生命 / 法力百分比。
    pub buyback_hp_percent: i64,
    pub buyback_mana_percent: i64,
    /// 回购比例（百分比整数）与交互距离（Q47.16 raw）。
    pub repurchase_ratio_percent: i64,
    pub repurchase_interact_radius: i64,
    /// leash 半径 / 归巢阈值 / 经验分摊半径（Q47.16 raw）。
    pub leash_radius: i64,
    pub return_threshold: i64,
    pub xp_share_radius: i64,
    /// 全量机制常量注入补丁（缺列全部 `None` → 回落 `SYNTHETIC_*`）。
    ///
    /// `flatten`：本机导出的 misc 表是「一行多列」的平铺键值，补丁字段
    /// MUST 与 `damage_matrix` / `hero_xp_thresholds` 等既有列同级解析，
    /// 不能要求额外的 `constants` 嵌套对象（否则整段被 serde 当未知列
    /// 静默忽略、注入永远不生效）。
    #[serde(default, flatten)]
    pub constants: ConstantsPatch,
}

impl Default for MechanismValues {
    fn default() -> Self {
        Self {
            // 无 misc 表即无机制真值：克制倍率取中性 100%，不把 `[待核]`
            // 合成占位倍率当真值注入（避免占位数值改变真实伤害结算）。
            damage_matrix: vec![vec![100; 8]; 7],
            hero_xp_thresholds: vec![0, 8, 24, 48],
            xp_tier_factors: vec![100, 80, 60, 40],
            hero_level_xp_factor: 100,
            buyback_gold_base: 200,
            buyback_gold_per_level: 40,
            buyback_gold_cap: 900,
            buyback_frames_base: 1,
            buyback_frames_per_level: 1,
            buyback_frames_cap: 60,
            buyback_hp_percent: 50,
            buyback_mana_percent: 0,
            repurchase_ratio_percent: 40,
            repurchase_interact_radius: 8 * FIXED_SCALE as i64,
            leash_radius: 12 * FIXED_SCALE as i64,
            return_threshold: 2 * FIXED_SCALE as i64,
            xp_share_radius: 10 * FIXED_SCALE as i64,
            // 缺 misc 表 / 缺列：7 段常量全部回落 `SYNTHETIC_*`，既有行为不变。
            constants: ConstantsPatch::default(),
        }
    }
}

/// 单位角色映射行（可选本机导出表的一行）。
///
/// 列名是内容层自定义键（不是导出真值字段名）；`category` 是合成枚举码
/// （0 = 非中立建筑，1..8 对应内核 `NeutralBuildingKind` 的 8 类），
/// 不含任何四字符 rawcode / 具体技能名 / 单位名 / 数值。缺列一律走显式
/// 默认（0 / false），不臆造语义、不冒充原版真值（ADR 0001 / 0004）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct UnitRoleRow {
    #[serde(default, rename = "unitID", deserialize_with = "de_string")]
    pub unit_id: String,
    /// 中立建筑类别码（0 表示非中立建筑；1..8 为 8 类类别）。
    #[serde(default, rename = "category", deserialize_with = "de_i64")]
    pub category: i64,
    /// R4.6：建造是否 MUST 落在腐地格。
    #[serde(default, rename = "requiresBlight", deserialize_with = "de_bool")]
    pub requires_blight: bool,
    /// R1.2：是否可拔根移动的古树。
    #[serde(default, rename = "uprootable", deserialize_with = "de_bool")]
    pub uprootable: bool,
    /// 是否工人（采集 / 建造主体）。
    #[serde(default, rename = "isWorker", deserialize_with = "de_bool")]
    pub is_worker: bool,
    /// 中立建筑实例索引（0 时由 app 层按行序派生稳定序号）。
    #[serde(default, rename = "instance", deserialize_with = "de_i64")]
    pub instance: i64,
    /// 冻结位置（Q47.16 raw，仅交互距离判据用；缺列取 0 合成 fallback）。
    #[serde(default, rename = "x", deserialize_with = "de_i64")]
    pub x: i64,
    #[serde(default, rename = "y", deserialize_with = "de_i64")]
    pub y: i64,
    /// 招募类服务产出的单位 ID（内容层自定义键，经 FNV-1a 转 DefId）。
    #[serde(default, rename = "providedUnitID", deserialize_with = "de_string")]
    pub provided_unit_id: String,
    /// 兑换 / 恢复 / 服务量（合成整数 `[待核]`，由本机导出表注入）。
    #[serde(default, rename = "serviceAmount", deserialize_with = "de_i64")]
    pub service_amount: i64,
}

/// 商店货架清单行（内容层自定义键，非导出真值字段名）。
///
/// 列名为内容层自定义键，由玩家本机导出的货架清单表注入；全部取值为
/// 合成原创整数 `[待核]`，不冒充原版字段名 / 四字符 rawcode / 技能名 / 数值
/// （ADR 0001 / 0004）。缺表时回落空清单、既有行为逐字节不变。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ShopShelfRow {
    /// 货架稳定 id（主键，`> 0` 有效）。
    #[serde(default, rename = "shelfID", deserialize_with = "de_i64")]
    pub shelf_id: i64,
    /// 所属商店稳定 id（用于分组派生商店表）。
    #[serde(default, rename = "shopID", deserialize_with = "de_i64")]
    pub shop_id: i64,
    /// 货架售卖的道具定义 id（数据驱动，非硬编码 rawcode）。
    #[serde(default, rename = "itemDef", deserialize_with = "de_i64")]
    pub item_def: i64,
    /// 道具类别码（1 消耗品 / 2 永久宝物，其它回落消耗品）。
    #[serde(default, rename = "category", deserialize_with = "de_i64")]
    pub category: i64,
    /// 购入价（精确整数黄金，`[待核]`）。
    #[serde(default, rename = "price", deserialize_with = "de_i64")]
    pub price: i64,
    /// 回购价（`[待核]`）。
    #[serde(default, rename = "sellPrice", deserialize_with = "de_i64")]
    pub sell_price: i64,
    /// 库存上限（`[待核]`）。
    #[serde(default, rename = "stockMax", deserialize_with = "de_i64")]
    pub stock_max: i64,
    /// 刷新间隔（30 Hz 整数帧，`[待核]`）。
    #[serde(default, rename = "replenishFrames", deserialize_with = "de_i64")]
    pub replenish_frames: i64,
    /// 解锁时间（整数帧，`[待核]`）。
    #[serde(default, rename = "unlockFrame", deserialize_with = "de_i64")]
    pub unlock_frame: i64,
    /// 新建实例初始充能（`[待核]`）。
    #[serde(default, rename = "charges", deserialize_with = "de_i64")]
    pub charges: i64,
    /// 新建实例初始共享冷却组帧数（`[待核]`）。
    #[serde(default, rename = "cooldownFrames", deserialize_with = "de_i64")]
    pub cooldown_frames: i64,
    /// 共享冷却组整数 id（`[待核]`）。
    #[serde(default, rename = "cooldownGroup", deserialize_with = "de_i64")]
    pub cooldown_group: i64,
    /// 使用效果种类码（经 `decode_effect_kind` 还原，非法回落治疗）。
    #[serde(default, rename = "effectKind", deserialize_with = "de_i64")]
    pub effect_kind: i64,
    /// 使用效果量（`[待核]`）。
    #[serde(default, rename = "effectAmount", deserialize_with = "de_i64")]
    pub effect_amount: i64,
    /// 使用效果持续帧（`[待核]`）。
    #[serde(default, rename = "effectDuration", deserialize_with = "de_i64")]
    pub effect_duration: i64,
    /// 回城卷轴类别标记。
    #[serde(default, rename = "townPortal", deserialize_with = "de_bool")]
    pub town_portal: bool,
    /// 是否可主动使用。
    #[serde(default, rename = "usable", deserialize_with = "de_bool")]
    pub usable: bool,
    /// 是否可售卖。
    #[serde(default, rename = "saleable", deserialize_with = "de_bool")]
    pub saleable: bool,
    /// R6.4 / 块三十二：属性书永久力量加成（`[待核]` 合成原创整数）。
    /// 三列全 0 表示该道具非属性书、不登记，既有行为逐字节不变。
    #[serde(default, rename = "tomeStr", deserialize_with = "de_i64")]
    pub tome_str: i64,
    /// 属性书永久敏捷加成（`[待核]` 合成原创整数）。
    #[serde(default, rename = "tomeAgi", deserialize_with = "de_i64")]
    pub tome_agi: i64,
    /// 属性书永久智力加成（`[待核]` 合成原创整数）。
    #[serde(default, rename = "tomeInt", deserialize_with = "de_i64")]
    pub tome_int: i64,
    /// 块三十四：可选 String 主键列（与 `ItemData.itemID` 同源）。非空时
    /// app 层用 `definition_id()` 转成 FNV 权威定义 `DefId`，使货架 /
    /// 实例 / 登记集合与 `defs.items()` 同空间；缺列回落整数 `itemDef`、
    /// 既有合成 fixture 逐字节不变（ADR 0001 / 0004）。
    #[serde(default, rename = "itemID", deserialize_with = "de_string")]
    pub item_id: String,
}

/// 块三十四：两套 `DefId` 空间对齐别名行（内容层自定义键，非导出真值
/// 字段名）。`def_id` 是货架 / 掉落 / 类型码表使用的整数 `item_def`
/// （含 client 合成分段 DefId）；`def_key` 是与 `ItemData.itemID` /
/// `UnitData.unitID` 同源的 String 主键，app 层用 `definition_id()`
/// 转成 FNV 权威定义 `DefId`。全部取值为合成原创 `[待核]`、不入库
/// （ADR 0001 / 0004）。缺表时空清单、既有行为逐字节不变。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ItemDefAliasRow {
    /// 整数空间 DefId（主键，`> 0` 有效）。
    #[serde(default, rename = "defID", deserialize_with = "de_i64")]
    pub def_id: i64,
    /// FNV 空间 String 主键（与导出表 `itemID` / `unitID` 同源）。
    #[serde(default, rename = "defKey", deserialize_with = "de_string")]
    pub def_key: String,
}

/// 野怪营地脚本行（内容层自定义键，非导出真值字段名）。
///
/// 列名为内容层自定义键，由玩家本机导出的营地脚本表注入；全部取值为
/// 合成原创整数 `[待核]`，不冒充原版字段名 / 四字符 rawcode / 技能名 / 数值
/// （ADR 0001 / 0004）。`creep_defs` 用逗号分隔的十进制整数字符串表达稳定
/// DefId 列表，由 app 层解析，缺列回落空清单。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct CampScriptRow {
    /// 营地脚本稳定 id（主键，`> 0` 有效）。
    #[serde(default, rename = "campID", deserialize_with = "de_i64")]
    pub camp_id: i64,
    /// 营地分级编码（绿 / 黄 / 红，`[待核]`）。
    #[serde(default, rename = "tier", deserialize_with = "de_i64")]
    pub tier: i64,
    /// 击杀经验（`[待核]`）。
    #[serde(default, rename = "xp", deserialize_with = "de_i64")]
    pub xp: i64,
    /// 击杀方金币收益（`[待核]`）。
    #[serde(default, rename = "gold", deserialize_with = "de_i64")]
    pub gold: i64,
    /// home 锚点 x（Q47.16 raw，`[待核]`）。
    #[serde(default, rename = "homeX", deserialize_with = "de_i64")]
    pub home_x: i64,
    /// home 锚点 y（Q47.16 raw，`[待核]`）。
    #[serde(default, rename = "homeY", deserialize_with = "de_i64")]
    pub home_y: i64,
    /// 关联掉落表 id（`[待核]`）。
    #[serde(default, rename = "dropTable", deserialize_with = "de_i64")]
    pub drop_table: i64,
    /// 营地野怪 DefId 列表（逗号分隔十进制整数字符串，稳定顺序）。
    #[serde(default, rename = "creepDefs", deserialize_with = "de_string")]
    pub creep_defs: String,
}

/// 掉落表条目行（内容层自定义键，非导出真值字段名）。
///
/// 一行表达「某掉落表的某互斥组里的一个道具条目 + 该道具的效果定义」；
/// app 层按 `(table_id, set_id)` 稳定分组派生 `DropTable.sets` 与
/// `DropTable.effects`。全部取值为合成原创整数 `[待核]`（ADR 0001 / 0004）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct DropTableRow {
    /// 掉落表 id（`> 0` 有效）。
    #[serde(default, rename = "tableID", deserialize_with = "de_i64")]
    pub table_id: i64,
    /// 互斥组 id（`[待核]`）。
    #[serde(default, rename = "setID", deserialize_with = "de_i64")]
    pub set_id: i64,
    /// 道具 DefId（`> 0` 有效）。
    #[serde(default, rename = "itemDef", deserialize_with = "de_i64")]
    pub item_def: i64,
    /// 概率权重（`[待核]`）。
    #[serde(default, rename = "weight", deserialize_with = "de_i64")]
    pub weight: i64,
    /// 道具效果种类码（经 `decode_effect_kind` 还原，非法回落治疗）。
    #[serde(default, rename = "effectKind", deserialize_with = "de_i64")]
    pub effect_kind: i64,
    /// 道具效果量（`[待核]`）。
    #[serde(default, rename = "effectAmount", deserialize_with = "de_i64")]
    pub effect_amount: i64,
    /// 道具效果持续帧（`[待核]`）。
    #[serde(default, rename = "effectDuration", deserialize_with = "de_i64")]
    pub effect_duration: i64,
}

/// 中立类别登记行（内容层自定义键，非导出真值字段名）。
///
/// `category` 用既有 `NeutralCategory::from_code` 的单字节编码（1 中立敌对
/// 野怪 / 2 无主地面物品），非法码由 app 层稳定跳过；不写原版类别名或
/// rawcode（ADR 0001 / 0004）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct NeutralCategoryRow {
    /// 单位 / 道具 DefId（主键，`> 0` 有效）。
    #[serde(default, rename = "defID", deserialize_with = "de_i64")]
    pub def_id: i64,
    /// 中立类别单字节编码（1 / 2，其它为非法码）。
    #[serde(default, rename = "category", deserialize_with = "de_i64")]
    pub category: i64,
}

/// 单位战斗类型码行（R5.3 完整按 DefId，内容层自定义键、非导出真值字段名）。
///
/// 列名为内容层自定义键，由玩家本机导出的可选类型码表注入；`unit_def` 为
/// 稳定 DefId（正整数主键），`attack_type` / `armor_type` 为 R5.3 维度内
/// 的单字节类型码（合成原创整数 `[待核]`）。缺表时回落空清单、app 层不注入
/// `with_unit_type_codes`，攻击结算回落稳定 `EntityId` 派生、既有行为逐字节
/// 不变。不冒充原版字段名 / 四字符 rawcode / 技能名 / 数值（ADR 0001 / 0004）。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct UnitCombatTypeRow {
    /// 单位 DefId（主键，`> 0` 有效）。
    #[serde(default, rename = "unitDef", deserialize_with = "de_i64")]
    pub unit_def: i64,
    /// 攻击类型码（R5.3 行维度 0..6 的合成整数码，`[待核]`）。
    #[serde(default, rename = "attackType", deserialize_with = "de_i64")]
    pub attack_type: i64,
    /// 护甲类型码（R5.3 列维度 0..7 的合成整数码，`[待核]`）。
    #[serde(default, rename = "armorType", deserialize_with = "de_i64")]
    pub armor_type: i64,
}

/// SLK 表集合：四类规范化合成表（兼容既有 fixture）+ 真实导出可选表。
#[derive(Clone, Debug, Default)]
pub struct DefinitionTables<'a> {
    /// 规范化合成单位表（主键 `unitID`）。
    pub units: Option<&'a SlkTable>,
    /// 规范化合成技能表（主键 `abilityID`）。
    pub abilities: Option<&'a SlkTable>,
    /// 规范化合成物品表（主键 `itemID`）。
    pub items: Option<&'a SlkTable>,
    /// 规范化合成升级表（主键 `upgradeID`）。
    pub upgrades: Option<&'a SlkTable>,
    /// 真实导出 `UnitData`（主键 `unitID`）。
    pub unit_data: Option<&'a SlkTable>,
    /// 真实导出 `UnitBalance`（主键 `unitBalanceID`）。
    pub unit_balance: Option<&'a SlkTable>,
    /// 真实导出 `UnitWeapons`（主键 `unitWeapID`）。
    pub unit_weapons: Option<&'a SlkTable>,
    /// 真实导出 `UnitAbilities`（主键 `unitAbilID`）。
    pub unit_abilities: Option<&'a SlkTable>,
    /// 真实导出 `AbilityData`（主键 `alias`）。
    pub ability_data: Option<&'a SlkTable>,
    /// 真实导出 `ItemData`（主键 `itemID`）。
    pub item_data: Option<&'a SlkTable>,
    /// 真实导出 `UpgradeData`（主键 `upgradeid`）。
    pub upgrade_data: Option<&'a SlkTable>,
    /// 真实导出 `AbilityBuffData`（列定义元数据，本层只接收、不解析）。
    pub ability_buff: Option<&'a SlkTable>,
    /// 机制数值注入表（可选；缺表取 `MechanismValues::default()`）。
    pub misc: Option<&'a SlkTable>,
    /// 单位角色映射表（可选；列名为内容层自定义键，非导出真值字段名）。
    /// 缺表时四族仍按 SLK `race` 列稳定映射、中立建筑类别为空。
    pub unit_roles: Option<&'a SlkTable>,
    /// 商店货架清单表（可选；列名为内容层自定义键，非导出真值字段名）。
    /// 缺表时货架清单为空、app 层不注入 `with_item_shop`，既有行为逐字节不变。
    pub shop_shelves: Option<&'a SlkTable>,
    /// 野怪营地脚本表（可选；列名为内容层自定义键，非导出真值字段名）。
    /// 缺表时营地脚本为空、app 层向 `with_creep_camps` 传空表，既有行为不变。
    pub camp_scripts: Option<&'a SlkTable>,
    /// 掉落表条目表（可选；列名为内容层自定义键，非导出真值字段名）。
    /// 缺表时掉落表为空、app 层向 `with_creep_camps` 传空表，既有行为不变。
    pub drop_tables: Option<&'a SlkTable>,
    /// 中立类别登记表（可选；列名为内容层自定义键，非导出真值字段名）。
    /// 缺表时类别登记为空、app 层向 `with_creep_camps` 传空表，既有行为不变。
    pub neutral_categories: Option<&'a SlkTable>,
    /// 单位战斗类型码表（R5.3，可选；列名为内容层自定义键，非导出真值
    /// 字段名）。缺表时类型码表为空、app 层不注入 `with_unit_type_codes`，
    /// 攻击结算回落稳定 `EntityId` 派生、既有行为逐字节不变。
    pub unit_combat_types: Option<&'a SlkTable>,
    /// 两套 `DefId` 空间对齐别名表（块三十四，可选；列名为内容层自定义
    /// 键，非导出真值字段名）。缺表时空清单、app 层不注入别名、
    /// 既有行为逐字节不变。
    pub item_def_aliases: Option<&'a SlkTable>,
}

impl DefinitionTables<'_> {
    /// 是否提供了任一张真实单位表。
    fn has_real_units(&self) -> bool {
        self.unit_data.is_some()
            || self.unit_balance.is_some()
            || self.unit_weapons.is_some()
            || self.unit_abilities.is_some()
    }
}

/// 冻结定义的集合：四类定义各自按 `id` 升序排列，外加机制数值段。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrozenDefinitions {
    /// 单位定义，按 `id` 升序。
    pub units: Vec<UnitDef>,
    /// 技能定义，按 `id` 升序。
    pub abilities: Vec<AbilityDef>,
    /// 物品定义，按 `id` 升序。
    pub items: Vec<ItemDef>,
    /// 升级定义，按 `id` 升序。
    pub upgrades: Vec<UpgradeDef>,
    /// 机制数值注入段（缺表时为显式合成默认值）。
    pub mechanisms: MechanismValues,
    /// 单位角色映射行（按 `unit_id` 升序），来自可选本机导出表。
    pub unit_roles: Vec<UnitRoleRow>,
    /// 商店货架清单行（按 `shelf_id` 升序），来自可选本机导出表。
    ///
    /// 本清单不纳入内容层 [`FrozenDefinitions::content_hash`]：注入态身份由
    /// `w3-core::compute_defs_hash` 经 `with_item_shop` 消费货架清单保证，
    /// 缺表时为空向量，内容层默认哈希基线逐字节不变。
    pub shop_shelves: Vec<ShopShelfRow>,
    /// 野怪营地脚本行（按 `camp_id` 升序），来自可选本机导出表。
    pub camp_scripts: Vec<CampScriptRow>,
    /// 掉落表条目行（按 `(table_id, set_id, item_def)` 升序），来自可选本机导出表。
    pub drop_tables: Vec<DropTableRow>,
    /// 中立类别登记行（按 `def_id` 升序），来自可选本机导出表。
    ///
    /// 以上三段与 `shop_shelves` 同口径：均不纳入内容层 `content_hash`，
    /// 注入态身份由 `w3-core::compute_defs_hash` 经 `with_creep_camps`
    /// 消费营地脚本 / 掉落表 / 中立类别保证，缺表时为空向量、默认基线不变。
    pub neutral_categories: Vec<NeutralCategoryRow>,
    /// 单位战斗类型码行（按 `unit_def` 升序），来自可选本机导出表（R5.3）。
    ///
    /// 与 `shop_shelves` / 营地三表同口径：均不纳入内容层 `content_hash`，
    /// 注入态身份由 `w3-core::compute_defs_hash` 经 `with_unit_type_codes`
    /// 消费本表保证，缺表时为空向量、内容层默认哈希基线逐字节不变。
    pub unit_combat_types: Vec<UnitCombatTypeRow>,
    /// 两套 `DefId` 空间对齐别名行（按 `def_id` 升序），来自可选本机
    /// 导出表（块三十四）。与 `shop_shelves` 同口径：不纳入内容层
    /// `content_hash`，注入态身份由 `w3-core::compute_defs_hash` 经
    /// `with_item_def_aliases` 消费本表保证，缺表时为空向量。
    pub item_def_aliases: Vec<ItemDefAliasRow>,
}

/// 转换 / 校验冻结定义时的边界错误（错误文本一律英文）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefinitionError {
    /// 同一类别内出现重复 ID。
    DuplicateId { kind: DefinitionKind, id: String },
    /// 某行主键列缺失、为空或为 `null`。
    MissingId { kind: DefinitionKind, row: usize },
    /// 某行字段类型或取值非法（含越界 / 非有限数值）。
    InvalidRow {
        kind: DefinitionKind,
        row: usize,
        message: String,
    },
    /// 输入表的 `recordCount` 与 `records` 长度不一致。
    InvalidTable(TableError),
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { kind, id } => {
                write!(f, "duplicate {} definition id '{id}'", kind.label())
            }
            Self::MissingId { kind, row } => {
                write!(f, "missing id in {} definition at row {row}", kind.label())
            }
            Self::InvalidRow { kind, row, message } => {
                write!(
                    f,
                    "invalid {} definition at row {row}: {message}",
                    kind.label()
                )
            }
            Self::InvalidTable(error) => write!(f, "invalid SLK table: {error:?}"),
        }
    }
}

impl std::error::Error for DefinitionError {}

/// 让泛型转换 / 哈希函数能读取任意类别定义的主键。
trait DefinitionId {
    fn id(&self) -> &str;
}

impl DefinitionId for UnitDef {
    fn id(&self) -> &str {
        &self.id
    }
}

impl DefinitionId for AbilityDef {
    fn id(&self) -> &str {
        &self.id
    }
}

impl DefinitionId for ItemDef {
    fn id(&self) -> &str {
        &self.id
    }
}

impl DefinitionId for UpgradeDef {
    fn id(&self) -> &str {
        &self.id
    }
}

/// 把若干 SLK 表转换成冻结定义。
///
/// 单位：有真实表时按 `unitID` / `unitBalanceID` / `unitWeapID` /
/// `unitAbilID` 四主键 join；否则用规范化合成表。其余三类「真实表优先于
/// 合成表」。重复 ID、缺失 ID、非法取值都会返回明确的 [`DefinitionError`]。
pub fn from_slk_tables(
    tables: &DefinitionTables<'_>,
) -> Result<FrozenDefinitions, DefinitionError> {
    let units = if tables.has_real_units() {
        join_units(tables)?
    } else {
        parse_rows(DefinitionKind::Unit, tables.units)?
    };
    let abilities = real_or_legacy(
        DefinitionKind::Ability,
        tables.ability_data,
        "alias",
        tables.abilities,
    )?;
    let items = real_or_legacy(
        DefinitionKind::Item,
        tables.item_data,
        "itemID",
        tables.items,
    )?;
    let upgrades = real_or_legacy(
        DefinitionKind::Upgrade,
        tables.upgrade_data,
        "upgradeid",
        tables.upgrades,
    )?;
    let mechanisms = parse_mechanisms(tables.misc)?;
    let unit_roles = parse_unit_roles(tables.unit_roles)?;
    let shop_shelves = parse_shop_shelves(tables.shop_shelves)?;
    let camp_scripts = parse_camp_scripts(tables.camp_scripts)?;
    let drop_tables = parse_drop_tables(tables.drop_tables)?;
    let neutral_categories = parse_neutral_categories(tables.neutral_categories)?;
    let unit_combat_types = parse_unit_combat_types(tables.unit_combat_types)?;
    let item_def_aliases = parse_item_def_aliases(tables.item_def_aliases)?;
    Ok(FrozenDefinitions {
        units,
        abilities,
        items,
        upgrades,
        mechanisms,
        unit_roles,
        shop_shelves,
        camp_scripts,
        drop_tables,
        neutral_categories,
        unit_combat_types,
        item_def_aliases,
    })
}

/// 真实导出表优先于规范化合成表。
///
/// 真实表常含「空主键的元数据行」与重复别名（例：技能表少量空 `alias` 行）。
/// 这些行不承载定义，按稳定顺序跳过 / keep-first 去重后交给严格解析器；
/// 规范化合成表的重复 / 缺失 ID 仍按 [`DefinitionError`] 明确拒绝（既有口径）。
fn real_or_legacy<T>(
    kind: DefinitionKind,
    real: Option<&SlkTable>,
    primary_key: &str,
    legacy: Option<&SlkTable>,
) -> Result<Vec<T>, DefinitionError>
where
    T: DeserializeOwned + DefinitionId,
{
    if let Some(real) = real {
        let sanitized = sanitize_real_table(real, primary_key);
        return parse_rows(kind, Some(&sanitized));
    }
    parse_rows(kind, legacy)
}

/// 真实导出表规范化：跳过空 / 非字符串主键行、按主键 keep-first 去重，
/// 并重算 `recordCount` 使 `validate()` 通过。
fn sanitize_real_table(table: &SlkTable, primary_key: &str) -> SlkTable {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut records = Vec::new();
    for row in &table.records {
        let Some(id) = row
            .get(primary_key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
        else {
            continue;
        };
        if !seen.insert(id.to_owned()) {
            continue;
        }
        records.push(row.clone());
    }
    let record_count = records.len();
    SlkTable {
        source: table.source.clone(),
        columns: table.columns,
        rows: table.rows,
        headers: table.headers.clone(),
        record_count,
        records,
    }
}

/// 四张真实单位表按主键 join：把同一 rawcode 的所有列合并成一行，再交给
/// serde 反序列化。四个主键列名都归一化成单个 `unitID` 键，避免别名冲突。
fn join_units(tables: &DefinitionTables<'_>) -> Result<Vec<UnitDef>, DefinitionError> {
    const PRIMARY_KEYS: [&str; 4] = ["unitID", "unitBalanceID", "unitWeapID", "unitAbilID"];
    let sources: [(&str, Option<&SlkTable>); 4] = [
        ("unitID", tables.unit_data),
        ("unitBalanceID", tables.unit_balance),
        ("unitWeapID", tables.unit_weapons),
        ("unitAbilID", tables.unit_abilities),
    ];

    let mut merged: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for (primary_key, table) in sources {
        let Some(table) = table else {
            continue;
        };
        table.validate().map_err(DefinitionError::InvalidTable)?;
        for row in &table.records {
            // 真实表偶有空主键的元数据行：不承载单位定义，稳定跳过。
            let Some(id) = row
                .get(primary_key)
                .and_then(Value::as_str)
                .filter(|text| !text.is_empty())
            else {
                continue;
            };
            let id = id.to_owned();
            let entry = merged.entry(id.clone()).or_default();
            for (key, value) in row {
                // 四个主键列都跳过，稍后统一写回单个规范化主键。
                if PRIMARY_KEYS.contains(&key.as_str()) {
                    continue;
                }
                entry.insert(key.clone(), value.clone());
            }
            entry.insert("unitID".to_owned(), Value::String(id));
        }
    }

    let mut by_id: BTreeMap<String, UnitDef> = BTreeMap::new();
    for (row_index, (id, object)) in merged.into_iter().enumerate() {
        let def: UnitDef = serde_json::from_value(Value::Object(object)).map_err(|error| {
            DefinitionError::InvalidRow {
                kind: DefinitionKind::Unit,
                row: row_index,
                message: error.to_string(),
            }
        })?;
        if by_id.insert(id.clone(), def).is_some() {
            return Err(DefinitionError::DuplicateId {
                kind: DefinitionKind::Unit,
                id,
            });
        }
    }
    Ok(by_id.into_values().collect())
}

/// 解析可选机制数值表：把所有行合并成一个对象（后行覆盖前列），缺表 /
/// 缺列走 [`MechanismValues::default()`]。
fn parse_mechanisms(table: Option<&SlkTable>) -> Result<MechanismValues, DefinitionError> {
    let Some(table) = table else {
        return Ok(MechanismValues::default());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut object: Map<String, Value> = Map::new();
    for row in &table.records {
        for (key, value) in row {
            object.insert(key.clone(), value.clone());
        }
    }
    serde_json::from_value(Value::Object(object)).map_err(|error| DefinitionError::InvalidRow {
        kind: DefinitionKind::Mechanism,
        row: 0,
        message: error.to_string(),
    })
}

/// 解析可选单位角色表：按 `unitID` keep-first、按 id 升序；空主键行跳过。
///
/// 该表是本机导出的合成映射（列名为内容层自定义键、类别码是合成枚举码），
/// 非导出真值字段名；缺表返回空集（app 层仍按 SLK `race` 列稳定映射四族、
/// 中立建筑类别为空，fallback 注释明写非真值，ADR 0001 / 0004）。
fn parse_unit_roles(table: Option<&SlkTable>) -> Result<Vec<UnitRoleRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<String, UnitRoleRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: UnitRoleRow = serde_json::from_value(Value::Object(object)).map_err(|error| {
            DefinitionError::InvalidRow {
                kind: DefinitionKind::UnitRole,
                row: row_index,
                message: error.to_string(),
            }
        })?;
        if def.unit_id.is_empty() {
            continue;
        }
        // 导出表偶有重复行：按 keep-first 合并，不令整表加载失败。
        by_id.entry(def.unit_id.clone()).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的货架清单表转换成按 `shelf_id` 升序排列的行；缺表返回空清单。
///
/// 列名为内容层自定义键，不引用本机导出真值字段名；重复 `shelf_id` 按
/// keep-first 合并、非正 id 的行稳定跳过，不令整表加载失败。
fn parse_shop_shelves(table: Option<&SlkTable>) -> Result<Vec<ShopShelfRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<i64, ShopShelfRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: ShopShelfRow = serde_json::from_value(Value::Object(object)).map_err(|error| {
            DefinitionError::InvalidRow {
                kind: DefinitionKind::ShopShelf,
                row: row_index,
                message: error.to_string(),
            }
        })?;
        if def.shelf_id <= 0 {
            continue;
        }
        by_id.entry(def.shelf_id).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的单位战斗类型码表转换成按 `unit_def` 升序排列的行；缺表返回空清单。
///
/// 列名为内容层自定义键，不引用本机导出真值字段名；重复 `unit_def` 按
/// keep-first 合并、非正 id 的行稳定跳过，不令整表加载失败（R5.3 完整按
/// DefId）。`attack_type` / `armor_type` 的维度内钳制在 app 层冻结边界完成。
fn parse_unit_combat_types(
    table: Option<&SlkTable>,
) -> Result<Vec<UnitCombatTypeRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<i64, UnitCombatTypeRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: UnitCombatTypeRow =
            serde_json::from_value(Value::Object(object)).map_err(|error| {
                DefinitionError::InvalidRow {
                    kind: DefinitionKind::UnitCombatType,
                    row: row_index,
                    message: error.to_string(),
                }
            })?;
        if def.unit_def <= 0 {
            continue;
        }
        by_id.entry(def.unit_def).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的两套 `DefId` 空间别名表转换成按 `def_id` 升序排列的行；
/// 缺表返回空清单。重复整数主键按 keep-first 合并、非正 `def_id` /
/// 空 `def_key` 的行稳定跳过，不令整表加载失败（块三十四）。
fn parse_item_def_aliases(
    table: Option<&SlkTable>,
) -> Result<Vec<ItemDefAliasRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<i64, ItemDefAliasRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: ItemDefAliasRow =
            serde_json::from_value(Value::Object(object)).map_err(|error| {
                DefinitionError::InvalidRow {
                    kind: DefinitionKind::ItemDefAlias,
                    row: row_index,
                    message: error.to_string(),
                }
            })?;
        if def.def_id <= 0 || def.def_key.is_empty() {
            continue;
        }
        by_id.entry(def.def_id).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的营地脚本表转换成按 `camp_id` 升序排列的行；缺表返回空清单。
///
/// 重复 `camp_id` 按 keep-first 合并、非正 id 的行稳定跳过，不令整表加载失败。
fn parse_camp_scripts(table: Option<&SlkTable>) -> Result<Vec<CampScriptRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<i64, CampScriptRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: CampScriptRow =
            serde_json::from_value(Value::Object(object)).map_err(|error| {
                DefinitionError::InvalidRow {
                    kind: DefinitionKind::CampScript,
                    row: row_index,
                    message: error.to_string(),
                }
            })?;
        if def.camp_id <= 0 {
            continue;
        }
        by_id.entry(def.camp_id).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的掉落表条目表转换成按 `(table_id, set_id, item_def)` 升序排列的行；
/// 缺表返回空清单。重复复合键按 keep-first 合并、非正 `table_id` / `item_def`
/// 的行稳定跳过，不令整表加载失败。
fn parse_drop_tables(table: Option<&SlkTable>) -> Result<Vec<DropTableRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<(i64, i64, i64), DropTableRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: DropTableRow = serde_json::from_value(Value::Object(object)).map_err(|error| {
            DefinitionError::InvalidRow {
                kind: DefinitionKind::DropTable,
                row: row_index,
                message: error.to_string(),
            }
        })?;
        if def.table_id <= 0 || def.item_def <= 0 {
            continue;
        }
        by_id
            .entry((def.table_id, def.set_id, def.item_def))
            .or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把可选的中立类别登记表转换成按 `def_id` 升序排列的行；缺表返回空清单。
///
/// 重复 `def_id` 按 keep-first 合并、非正 id 的行稳定跳过；`category` 编码
/// 的合法性由 app 层经 `NeutralCategory::from_code` 判定，本层只解析不臆造。
fn parse_neutral_categories(
    table: Option<&SlkTable>,
) -> Result<Vec<NeutralCategoryRow>, DefinitionError> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;
    let mut by_id: BTreeMap<i64, NeutralCategoryRow> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let def: NeutralCategoryRow =
            serde_json::from_value(Value::Object(object)).map_err(|error| {
                DefinitionError::InvalidRow {
                    kind: DefinitionKind::NeutralCategory,
                    row: row_index,
                    message: error.to_string(),
                }
            })?;
        if def.def_id <= 0 {
            continue;
        }
        by_id.entry(def.def_id).or_insert(def);
    }
    Ok(by_id.into_values().collect())
}

/// 把单张表转换成一类定义：校验、反序列化、主键校验、重复检测、按 ID 排序。
fn parse_rows<T>(kind: DefinitionKind, table: Option<&SlkTable>) -> Result<Vec<T>, DefinitionError>
where
    T: DeserializeOwned + DefinitionId,
{
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    table.validate().map_err(DefinitionError::InvalidTable)?;

    let mut by_id: BTreeMap<String, T> = BTreeMap::new();
    for (row_index, row) in table.records.iter().enumerate() {
        let object: Map<String, Value> = row
            .iter()
            .map(|(key, value)| ((*key).clone(), (*value).clone()))
            .collect();
        let def: T = serde_json::from_value(Value::Object(object)).map_err(|error| {
            DefinitionError::InvalidRow {
                kind,
                row: row_index,
                message: error.to_string(),
            }
        })?;

        let id = def.id().to_owned();
        if id.is_empty() {
            return Err(DefinitionError::MissingId {
                kind,
                row: row_index,
            });
        }
        if by_id.contains_key(&id) {
            return Err(DefinitionError::DuplicateId { kind, id });
        }
        by_id.insert(id, def);
    }
    Ok(by_id.into_values().collect())
}

/// 把十进制文本按「四舍五入、.5 远离零」取整数部分；纯整数运算，不碰 `f64`。
fn decimal_to_i64(text: &str, scale: i128) -> Option<i64> {
    let text = text.trim();
    if text.is_empty() {
        return Some(0);
    }
    let (negative, body) = match text.as_bytes()[0] {
        b'-' => (true, &text[1..]),
        b'+' => (false, &text[1..]),
        _ => (false, text),
    };
    if body.is_empty() {
        return None;
    }
    let (int_part, frac_part) = match body.split_once('.') {
        Some((int_part, frac_part)) => (int_part, frac_part),
        None => (body, ""),
    };
    if !int_part.bytes().all(|byte| byte.is_ascii_digit())
        || !frac_part.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let int_value: i128 = if int_part.is_empty() {
        0
    } else {
        int_part.parse::<i128>().ok()?
    };
    let base = int_value.checked_mul(scale)?;
    let rounded_frac: i128 = if frac_part.is_empty() {
        0
    } else {
        let denominator = 10i128.checked_pow(frac_part.len() as u32)?;
        let numerator = frac_part.parse::<i128>().ok()?.checked_mul(scale)?;
        (numerator + denominator / 2) / denominator
    };
    let magnitude = base.checked_add(rounded_frac)?;
    if magnitude > i64::MAX as i128 {
        return None;
    }
    let signed = if negative { -magnitude } else { magnitude };
    i64::try_from(signed).ok()
}

/// 宽松整数（含浮点数值列）：JSON 整数、十进制字符串、JSON 浮点都接受，
/// 按四舍五入取整数部分；`null` 取 `0`。
///
/// 真实 SLK 用 `"-"` 作空值哨兵，且部分「数值」列实际承载 rawcode 字符串
/// （如技能 `DataA1` 为 `Edem`）。这类非数字字符串统一取显式默认 `0`，
/// 不臆造语义、不让整张表加载失败；JSON 数字越界仍按边界错误拒绝。
fn de_i64<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match &value {
        Value::Null => Ok(0),
        Value::Number(number) => decimal_to_i64(&number.to_string(), 1)
            .ok_or_else(|| <D::Error as serde::de::Error>::custom("integer value out of range")),
        Value::String(text) => Ok(decimal_to_i64(text, 1).unwrap_or(0)),
        _ => Err(<D::Error as serde::de::Error>::custom(
            "expected an integer value",
        )),
    }
}

/// 定点数值列：按 Q47.16 意图显式转成 `round(value × 2^16)` 的定宽整数，
/// 全程 `i128` 整数运算、不碰 `f64`；`null` / 非数字字符串取 `0`，
/// 数字越界按边界错误拒绝。
fn de_fixed_raw<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match &value {
        Value::Null => Ok(0),
        Value::Number(number) => decimal_to_i64(&number.to_string(), FIXED_SCALE)
            .ok_or_else(|| <D::Error as serde::de::Error>::custom("fixed value out of range")),
        Value::String(text) => Ok(decimal_to_i64(text, FIXED_SCALE).unwrap_or(0)),
        _ => Err(<D::Error as serde::de::Error>::custom(
            "expected a numeric value",
        )),
    }
}

/// 宽松字符串反序列化：字符串原样；数字转十进制文本；`null` 取默认空串。
fn de_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::String(text) => Ok(text),
        Value::Number(number) => Ok(number.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(<D::Error as serde::de::Error>::custom(
            "expected a string value",
        )),
    }
}

/// 宽松布尔反序列化：布尔、`0` / `1` 整数、常见字符串；`null` 取默认 `false`。
fn de_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    match value {
        Value::Bool(flag) => Ok(flag),
        Value::Number(number) => match number.as_i64() {
            Some(0) => Ok(false),
            Some(_) => Ok(true),
            None => Err(<D::Error as serde::de::Error>::custom(
                "expected an integer flag",
            )),
        },
        // 真实 SLK 的 `"-"` 空值哨兵 / 未知字符串统一取显式默认 `false`。
        Value::String(text) => match text.as_str() {
            "1" | "true" | "TRUE" => Ok(true),
            _ => Ok(false),
        },
        Value::Null => Ok(false),
        _ => Err(<D::Error as serde::de::Error>::custom(
            "expected a boolean value",
        )),
    }
}

/// 独立的 FNV-1a 64 位哈希器，与 `w3-core::StateHasher` 同精神但不依赖它。
struct ContentHasher(u64);

impl ContentHasher {
    fn new() -> Self {
        Self(FNV_OFFSET_BASIS)
    }

    fn write_bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(FNV_PRIME);
        }
    }

    fn write_u8(&mut self, value: u8) {
        self.write_bytes(&[value]);
    }

    fn write_u64(&mut self, value: u64) {
        self.write_bytes(&value.to_le_bytes());
    }

    fn write_i64(&mut self, value: i64) {
        self.write_bytes(&value.to_le_bytes());
    }

    fn write_bool(&mut self, value: bool) {
        self.write_u8(u8::from(value));
    }

    /// 长度前缀 + UTF-8 字节，消除变长字段的边界歧义。
    fn write_str(&mut self, value: &str) {
        self.write_u64(value.len() as u64);
        self.write_bytes(value.as_bytes());
    }

    fn finish(self) -> u64 {
        self.0
    }
}

/// 编码一类定义：类别标签 + 条数 + 按 id 升序的逐条字段。
fn hash_defs<T, F>(hasher: &mut ContentHasher, kind: DefinitionKind, defs: &[T], write_fields: F)
where
    T: DefinitionId,
    F: Fn(&mut ContentHasher, &T),
{
    hasher.write_u8(kind.tag());
    hasher.write_u64(defs.len() as u64);
    let mut ordered: Vec<&T> = defs.iter().collect();
    ordered.sort_by(|a, b| a.id().cmp(b.id()));
    for def in ordered {
        write_fields(hasher, def);
    }
}

/// 把机制数值段显式小端编码进内容哈希（注入值变化即改变 content_hash）。
fn hash_mechanisms(hasher: &mut ContentHasher, m: &MechanismValues) {
    hasher.write_u64(m.damage_matrix.len() as u64);
    for row in &m.damage_matrix {
        hasher.write_u64(row.len() as u64);
        for &value in row {
            hasher.write_i64(value);
        }
    }
    hasher.write_u64(m.hero_xp_thresholds.len() as u64);
    for &value in &m.hero_xp_thresholds {
        hasher.write_i64(value);
    }
    hasher.write_u64(m.xp_tier_factors.len() as u64);
    for &value in &m.xp_tier_factors {
        hasher.write_i64(value);
    }
    hasher.write_i64(m.hero_level_xp_factor);
    hasher.write_i64(m.buyback_gold_base);
    hasher.write_i64(m.buyback_gold_per_level);
    hasher.write_i64(m.buyback_gold_cap);
    hasher.write_i64(m.buyback_frames_base);
    hasher.write_i64(m.buyback_frames_per_level);
    hasher.write_i64(m.buyback_frames_cap);
    hasher.write_i64(m.buyback_hp_percent);
    hasher.write_i64(m.buyback_mana_percent);
    hasher.write_i64(m.repurchase_ratio_percent);
    hasher.write_i64(m.repurchase_interact_radius);
    hasher.write_i64(m.leash_radius);
    hasher.write_i64(m.return_threshold);
    hasher.write_i64(m.xp_share_radius);
    hash_constants_patch(hasher, &m.constants);
}

/// 把全量机制常量补丁显式编码进内容哈希（注入值变化即改变 content_hash）。
///
/// 每个 `Option` 先写存在标记再写值；`None` 只写 `false` 标记，保证缺列时
/// 编码与「未注入 / 回落 SYNTHETIC_*」语义一致、不臆造数值。字段顺序是
/// [`ConstantsPatch`] 定义顺序、稳定不变，联机两端不一致由内容身份校验拒绝。
fn hash_constants_patch(hasher: &mut ContentHasher, p: &ConstantsPatch) {
    let fields: [Option<i64>; 149] = [
        p.revive_gold_base,
        p.revive_gold_per_level,
        p.revive_gold_cap,
        p.revive_lumber_base,
        p.revive_lumber_per_level,
        p.revive_lumber_cap,
        p.revive_food_cost,
        p.revive_frames_base,
        p.revive_frames_per_level,
        p.revive_frames_cap,
        p.revive_hp_restore_percent,
        p.revive_mana_restore_percent,
        p.town_hall_tier2_gold,
        p.town_hall_tier2_lumber,
        p.town_hall_price_delta_gold,
        p.town_hall_price_delta_lumber,
        p.town_hall_frames,
        p.faction_day_frames,
        p.faction_night_frames,
        p.faction_blight_expansion_frames,
        p.faction_corpse_decay_frames,
        p.faction_blight_regen_per_frame,
        p.faction_moon_well_restore,
        p.faction_entangle_mine_interval,
        p.faction_haunted_mine_interval,
        p.faction_stealth_detect_radius,
        p.faction_opening_phase_offset_frames,
        p.ability_zone_frames,
        p.ability_summon_frames,
        p.ability_summon_hp,
        p.ability_aura_radius_raw,
        p.ability_proc_modulus,
        p.ability_transform_frames,
        p.ability_chain_bounces,
        p.ability_chain_damage,
        p.ability_point_radius_raw,
        p.ability_rng_mix_salt,
        p.item_shop_bag_slots,
        p.item_shop_pickup_radius_raw,
        p.item_shop_shop_interact_radius_raw,
        p.item_shop_sell_ratio_percent,
        p.item_shop_default_charges,
        p.item_shop_default_cooldown_frames,
        p.item_shop_town_portal_cast_frames,
        p.item_shop_town_portal_max_uses,
        p.item_shop_town_portal_charge_cost,
        p.item_shop_default_stock_max,
        p.item_shop_default_replenish_interval_frames,
        p.item_shop_town_hall_class,
        p.item_shop_shop_class,
        p.creep_acquisition_range_raw,
        p.creep_day_frames,
        p.creep_night_frames,
        p.creep_camp_tier_0,
        p.creep_camp_tier_1,
        p.creep_camp_tier_2,
        p.creep_random_pool_category,
        p.creep_item_charges,
        p.creep_item_cooldown_frames,
        p.creep_ai_decision_period,
        p.melee_buyback_lumber_base,
        p.melee_buyback_lumber_per_level,
        p.melee_buyback_lumber_cap,
        p.combat_gather_gold_base,
        p.combat_upkeep_low_threshold,
        p.combat_upkeep_high_threshold,
        p.combat_upkeep_low_percent,
        p.combat_upkeep_high_percent,
        p.combat_splash_radius_raw,
        p.combat_splash_falloff_percent,
        p.combat_bounce_targets,
        p.combat_bounce_falloff_percent,
        p.combat_attack_mode_0,
        p.combat_attack_mode_1,
        p.combat_attack_mode_2,
        p.combat_attack_mode_3,
        p.combat_attack_mode_4,
        p.combat_attack_mode_5,
        p.combat_attack_mode_6,
        p.combat_flying_0,
        p.combat_flying_1,
        p.combat_flying_2,
        p.combat_flying_3,
        p.combat_flying_4,
        p.combat_flying_5,
        p.combat_flying_6,
        p.combat_defense_auto_engage,
        p.combat_defense_acquisition_range_raw,
        p.combat_hero_auto_level,
        p.combat_hero_level_cap,
        p.combat_hero_hp_per_level,
        p.combat_hero_damage_per_level,
        p.combat_hero_mana_per_level,
        p.combat_hero_str_per_level,
        p.combat_hero_agi_per_level,
        p.combat_hero_int_per_level,
        p.combat_hp_per_str,
        p.combat_mana_per_int,
        p.combat_armor_per_agi,
        p.combat_armor_reduction_percent_per_point,
        p.combat_build_placement_check,
        p.combat_tier_xp_percent,
        p.combat_tier_gold_percent,
        p.combat_creep_sleep_blocks_attacks,
        p.combat_kill_unit_xp,
        p.combat_gather_lumber_base,
        p.combat_max_parallel_gatherers,
        p.combat_victory_requires_buildings,
        p.combat_stealth_blocks_attacks,
        p.combat_mine_gold_per_settle,
        p.combat_regen_hp_per_tick,
        p.combat_corpse_consume_hp,
        p.combat_moon_well_auto_restore,
        p.combat_rooted_ancients_block_move,
        p.combat_sight_blocker_radius_raw,
        p.combat_xp_settlement_gate,
        p.combat_xp_per_hero_tier_factor,
        p.combat_aura_regen_hp_per_tick,
        p.combat_aura_regen_mana_per_tick,
        p.combat_zone_damage_per_tick,
        p.combat_zone_regen_hp_per_tick,
        p.combat_upkeep_lumber_low_percent,
        p.combat_upkeep_lumber_high_percent,
        p.combat_building_kill_xp_switch,
        p.combat_summon_kill_xp_factor,
        p.combat_damage_per_str,
        p.combat_tier_drop_unlock_step,
        p.combat_upkeep_row_index,
        p.combat_upkeep_row_0_low,
        p.combat_upkeep_row_0_high,
        p.combat_upkeep_row_1_low,
        p.combat_upkeep_row_1_high,
        p.combat_upkeep_row_2_low,
        p.combat_upkeep_row_2_high,
        p.combat_gold_mine_initial,
        p.combat_gold_mine_max_workers,
        p.combat_gold_mine_per_tick,
        p.combat_chain_bounce_damage_per_tick,
        p.combat_point_target_damage_per_tick,
        p.combat_point_target_radius_raw,
        p.combat_transform_damage_per_state_code,
        p.combat_transform_regen_hp_per_state_code,
        p.combat_passive_proc_damage_per_tick,
        p.combat_passive_proc_random_regen_hp_per_tick,
        p.combat_buff_category_damage_per_tick,
        p.combat_buff_category_regen_hp_per_tick,
        p.combat_moon_well_charges,
        p.combat_base_attack_interval_frames,
        p.combat_agi_attack_speed_percent_per_point,
    ];
    hasher.write_u64(fields.len() as u64);
    for value in fields {
        match value {
            Some(v) => {
                hasher.write_bool(true);
                hasher.write_i64(v);
            }
            None => hasher.write_bool(false),
        }
    }
}

/// 单位角色映射段显式小端编码进内容哈希（注入变化即改变 content_hash）。
/// 与四类定义 / 机制段的编码同精神，按 `unit_id` 升序、逐字段定长编码。
fn hash_unit_roles(hasher: &mut ContentHasher, rows: &[UnitRoleRow]) {
    hasher.write_u64(rows.len() as u64);
    for row in rows {
        hasher.write_str(&row.unit_id);
        hasher.write_i64(row.category);
        hasher.write_bool(row.requires_blight);
        hasher.write_bool(row.uprootable);
        hasher.write_bool(row.is_worker);
        hasher.write_i64(row.instance);
        hasher.write_i64(row.x);
        hasher.write_i64(row.y);
        hasher.write_str(&row.provided_unit_id);
        hasher.write_i64(row.service_amount);
    }
}

impl FrozenDefinitions {
    /// 计算全部冻结定义的内容哈希（FNV-1a 64，显式小端编码）。
    ///
    /// 版本域分隔 → 四类按固定顺序 → 机制段 → 每类按 `id` 升序 →
    /// 逐字段定长 / 带长度前缀编码。内容变化则哈希变化；结果与输入行顺序
    /// 及各 `Vec` 存储顺序无关。
    pub fn content_hash(&self) -> u64 {
        let mut hasher = ContentHasher::new();
        hasher.write_u64(CONTENT_HASH_SCHEMA);

        hash_defs(
            &mut hasher,
            DefinitionKind::Unit,
            &self.units,
            |hasher, def| {
                hasher.write_str(&def.id);
                hasher.write_str(&def.name);
                hasher.write_i64(def.max_hp);
                hasher.write_i64(def.max_mana);
                hasher.write_i64(def.armor);
                hasher.write_bool(def.is_hero);
                hasher.write_i64(def.real_hp);
                hasher.write_i64(def.mana_max);
                hasher.write_i64(def.real_def);
                hasher.write_str(&def.def_type);
                hasher.write_i64(def.build_time);
                hasher.write_i64(def.gold_cost);
                hasher.write_i64(def.lumber_cost);
                hasher.write_i64(def.level);
                hasher.write_str(&def.unit_type);
                hasher.write_str(&def.race);
                hasher.write_i64(def.food_made);
                hasher.write_i64(def.food_used);
                hasher.write_i64(def.stock_max);
                hasher.write_i64(def.stock_regen);
                hasher.write_i64(def.stock_start);
                hasher.write_i64(def.bounty_plus);
                hasher.write_i64(def.bounty_dice);
                hasher.write_i64(def.bounty_sides);
                hasher.write_i64(def.speed);
                hasher.write_i64(def.min_speed);
                hasher.write_i64(def.max_speed);
                hasher.write_i64(def.regen_hp);
                hasher.write_i64(def.regen_mana);
                hasher.write_i64(def.turn_rate);
                hasher.write_i64(def.cooldown);
                hasher.write_i64(def.min_cooldown);
                hasher.write_i64(def.avg_damage);
                hasher.write_i64(def.range);
                hasher.write_i64(def.min_range);
                hasher.write_i64(def.acquire);
                hasher.write_i64(def.dice);
                hasher.write_i64(def.sides);
                hasher.write_i64(def.damage_plus);
                hasher.write_str(&def.attack_type);
                hasher.write_str(&def.weapon_type);
                hasher.write_str(&def.target_type);
                hasher.write_str(&def.abil_list);
                hasher.write_str(&def.hero_abil_list);
                hasher.write_str(&def.auto_abilities);
            },
        );
        hash_defs(
            &mut hasher,
            DefinitionKind::Ability,
            &self.abilities,
            |hasher, def| {
                hasher.write_str(&def.id);
                hasher.write_str(&def.name);
                hasher.write_i64(def.mana_cost);
                hasher.write_i64(def.cooldown);
                hasher.write_bool(def.is_hero_ability);
                hasher.write_str(&def.base_code);
                hasher.write_bool(def.is_item_ability);
                hasher.write_str(&def.race);
                hasher.write_i64(def.levels);
                hasher.write_i64(def.level_skip);
                hasher.write_i64(def.req_level);
                hasher.write_i64(def.priority);
                hasher.write_i64(def.duration);
                hasher.write_i64(def.hero_duration);
                hasher.write_i64(def.range);
                hasher.write_i64(def.area);
                hasher.write_i64(def.cast);
                hasher.write_str(&def.targs);
                hasher.write_i64(def.data_a);
                hasher.write_i64(def.data_b);
                hasher.write_i64(def.data_c);
                hasher.write_i64(def.data_d);
                hasher.write_i64(def.data_e);
                hasher.write_i64(def.data_f);
                hasher.write_i64(def.data_g);
                hasher.write_i64(def.data_h);
                hasher.write_i64(def.data_i);
                hasher.write_str(&def.unit_id);
                hasher.write_str(&def.buff_id);
                hasher.write_str(&def.effect_id);
            },
        );
        hash_defs(
            &mut hasher,
            DefinitionKind::Item,
            &self.items,
            |hasher, def| {
                hasher.write_str(&def.id);
                hasher.write_str(&def.name);
                hasher.write_i64(def.gold_cost);
                hasher.write_i64(def.charges);
                hasher.write_bool(def.is_permanent);
                hasher.write_str(&def.class);
                hasher.write_i64(def.level);
                hasher.write_i64(def.old_level);
                hasher.write_str(&def.abil_list);
                hasher.write_str(&def.cooldown_group);
                hasher.write_bool(def.ignore_cooldown);
                hasher.write_bool(def.usable);
                hasher.write_bool(def.perishable);
                hasher.write_bool(def.droppable);
                hasher.write_bool(def.pawnable);
                hasher.write_bool(def.sellable);
                hasher.write_i64(def.lumber_cost);
                hasher.write_i64(def.hp);
                hasher.write_i64(def.stock_max);
                hasher.write_i64(def.stock_regen);
                hasher.write_i64(def.stock_start);
            },
        );
        hash_defs(
            &mut hasher,
            DefinitionKind::Upgrade,
            &self.upgrades,
            |hasher, def| {
                hasher.write_str(&def.id);
                hasher.write_str(&def.name);
                hasher.write_i64(def.max_level);
                hasher.write_i64(def.gold_cost_base);
                hasher.write_i64(def.time_base);
                hasher.write_str(&def.race);
                hasher.write_str(&def.class);
                hasher.write_bool(def.global);
                hasher.write_bool(def.used);
                hasher.write_bool(def.inherit);
                hasher.write_i64(def.gold_mod);
                hasher.write_i64(def.lumber_base);
                hasher.write_i64(def.lumber_mod);
                hasher.write_i64(def.time_mod);
                hasher.write_str(&def.effect1);
                hasher.write_i64(def.base1);
                hasher.write_i64(def.mod1);
                hasher.write_str(&def.code1);
                hasher.write_str(&def.effect2);
                hasher.write_i64(def.base2);
                hasher.write_i64(def.mod2);
                hasher.write_str(&def.code2);
            },
        );

        hash_mechanisms(&mut hasher, &self.mechanisms);
        hash_unit_roles(&mut hasher, &self.unit_roles);
        hasher.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 从合成 JSON 构造一张 SLK 表；所有 fixture 均为内联合成数据。
    fn slk(json: &str) -> SlkTable {
        serde_json::from_str(json).expect("synthetic table must parse")
    }

    /// 覆盖四类定义各一条的合成表集合，供哈希类测试复用。
    fn full_tables() -> (SlkTable, SlkTable, SlkTable, SlkTable) {
        let units = slk(r#"{"recordCount":2,"records":[
                {"unitID":"BBBB","Name":"Synthetic B","hitPoints":200,"manaPoints":50,"armor":3,"isHero":1,"futureColumn":true},
                {"unitID":"AAAA","Name":"Synthetic A","hitPoints":"100","isHero":false}
            ]}"#);
        let abilities = slk(
            r#"{"records":[{"abilityID":"CCCC","Name":"Synthetic C","manaCost":10,"cooldown":5,"hero":true}]}"#,
        );
        let items =
            slk(r#"{"records":[{"itemID":"DDDD","goldCost":250,"charges":2,"permanent":"1"}]}"#);
        let upgrades = slk(
            r#"{"records":[{"upgradeID":"EEEE","Name":"Synthetic E","goldBase":100,"timeBase":60}]}"#,
        );
        (units, abilities, items, upgrades)
    }

    fn definitions(
        tables: &(SlkTable, SlkTable, SlkTable, SlkTable),
    ) -> Result<FrozenDefinitions, DefinitionError> {
        from_slk_tables(&DefinitionTables {
            units: Some(&tables.0),
            abilities: Some(&tables.1),
            items: Some(&tables.2),
            upgrades: Some(&tables.3),
            ..Default::default()
        })
    }

    #[test]
    fn converts_rows_with_documented_defaults_and_ignores_unknown_fields() {
        let defs = definitions(&full_tables()).expect("conversion must succeed");

        assert_eq!(defs.units.len(), 2);
        assert_eq!(defs.units[0].id, "AAAA");
        assert_eq!(defs.units[1].id, "BBBB");

        let a = &defs.units[0];
        assert_eq!(a.name, "Synthetic A");
        assert_eq!(a.max_hp, 100);
        assert_eq!(a.max_mana, 0);
        assert_eq!(a.armor, 0);
        assert!(!a.is_hero);

        let b = &defs.units[1];
        assert_eq!(b.max_hp, 200);
        assert_eq!(b.max_mana, 50);
        assert_eq!(b.armor, 3);
        assert!(b.is_hero);

        assert_eq!(defs.abilities[0].mana_cost, 10);
        assert_eq!(defs.abilities[0].cooldown, 5 * FIXED_SCALE as i64);
        assert!(defs.abilities[0].is_hero_ability);
        assert_eq!(defs.items[0].name, "");
        assert_eq!(defs.items[0].gold_cost, 250);
        assert_eq!(defs.items[0].charges, 2);
        assert!(defs.items[0].is_permanent);
        assert_eq!(defs.upgrades[0].max_level, 0);
        assert_eq!(defs.upgrades[0].gold_cost_base, 100);
        assert_eq!(defs.upgrades[0].time_base, 60);
    }

    #[test]
    fn explicit_null_matches_missing_field_defaults() {
        let missing = slk(r#"{"records":[{"unitID":"AAAA"}]}"#);
        let nulls =
            slk(r#"{"records":[{"unitID":"AAAA","Name":null,"hitPoints":null,"isHero":null}]}"#);
        let from_missing = from_slk_tables(&DefinitionTables {
            units: Some(&missing),
            ..Default::default()
        })
        .unwrap();
        let from_nulls = from_slk_tables(&DefinitionTables {
            units: Some(&nulls),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(from_missing, from_nulls);
        assert_eq!(from_nulls.units[0].name, "");
        assert_eq!(from_nulls.units[0].max_hp, 0);
        assert!(!from_nulls.units[0].is_hero);
    }

    #[test]
    fn content_hash_is_stable_and_independent_of_input_order() {
        let a = definitions(&full_tables()).unwrap();
        let b = definitions(&full_tables()).unwrap();
        assert_eq!(a.content_hash(), b.content_hash());

        let reordered = slk(r#"{"records":[
                {"unitID":"AAAA","Name":"Synthetic A","hitPoints":"100","isHero":false,"extra":1},
                {"unitID":"BBBB","Name":"Synthetic B","hitPoints":200,"manaPoints":50,"armor":3,"isHero":1}
            ]}"#);
        let (_, abilities, items, upgrades) = full_tables();
        let c = from_slk_tables(&DefinitionTables {
            units: Some(&reordered),
            abilities: Some(&abilities),
            items: Some(&items),
            upgrades: Some(&upgrades),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(a.content_hash(), c.content_hash());
    }

    #[test]
    fn content_hash_is_independent_of_storage_order() {
        let mut defs = definitions(&full_tables()).unwrap();
        let before = defs.content_hash();
        defs.units.reverse();
        defs.upgrades.reverse();
        assert_eq!(defs.content_hash(), before);
    }

    #[test]
    fn content_hash_changes_when_content_changes() {
        let defs = definitions(&full_tables()).unwrap();
        let original = defs.content_hash();

        let mut changed_value = defs.clone();
        changed_value.units[0].max_hp += 1;
        assert_ne!(changed_value.content_hash(), original);

        let mut changed_real_column = defs.clone();
        changed_real_column.units[0].speed += 1;
        assert_ne!(changed_real_column.content_hash(), original);

        let mut changed_name = defs.clone();
        changed_name.abilities[0].name.push('!');
        assert_ne!(changed_name.content_hash(), original);

        let mut added = defs.clone();
        added.items.push(ItemDef {
            id: "FFFF".to_owned(),
            ..Default::default()
        });
        assert_ne!(added.content_hash(), original);

        let mut changed_mechanism = defs.clone();
        changed_mechanism.mechanisms.buyback_gold_base += 1;
        assert_ne!(changed_mechanism.content_hash(), original);

        let mut moved = defs.clone();
        moved.units.clear();
        assert_ne!(moved.content_hash(), original);
    }

    #[test]
    fn all_four_kinds_contribute_to_the_hash() {
        let defs = definitions(&full_tables()).unwrap();
        let original = defs.content_hash();

        let mut no_units = defs.clone();
        no_units.units.clear();
        assert_ne!(no_units.content_hash(), original);

        let mut no_abilities = defs.clone();
        no_abilities.abilities.clear();
        assert_ne!(no_abilities.content_hash(), original);

        let mut no_items = defs.clone();
        no_items.items.clear();
        assert_ne!(no_items.content_hash(), original);

        let mut no_upgrades = defs.clone();
        no_upgrades.upgrades.clear();
        assert_ne!(no_upgrades.content_hash(), original);
    }

    #[test]
    fn duplicate_id_in_same_kind_is_rejected() {
        let units = slk(r#"{"recordCount":2,"records":[{"unitID":"AAAA"},{"unitID":"AAAA"}]}"#);
        let error = from_slk_tables(&DefinitionTables {
            units: Some(&units),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(
            error,
            DefinitionError::DuplicateId {
                kind: DefinitionKind::Unit,
                id: "AAAA".to_owned(),
            }
        );
        assert!(
            error
                .to_string()
                .contains("duplicate unit definition id 'AAAA'")
        );
    }

    #[test]
    fn same_id_in_different_kinds_is_allowed() {
        let units = slk(r#"{"records":[{"unitID":"SAME"}]}"#);
        let items = slk(r#"{"records":[{"itemID":"SAME"}]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            units: Some(&units),
            items: Some(&items),
            ..Default::default()
        })
        .expect("different kinds have independent id spaces");
        assert_eq!(defs.units[0].id, "SAME");
        assert_eq!(defs.items[0].id, "SAME");
    }

    #[test]
    fn missing_id_is_rejected() {
        let units = slk(r#"{"records":[{"unitID":"AAAA"},{"Name":"no id here"}]}"#);
        let error = from_slk_tables(&DefinitionTables {
            units: Some(&units),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(
            error,
            DefinitionError::MissingId {
                kind: DefinitionKind::Unit,
                row: 1,
            }
        );
    }

    #[test]
    fn floating_point_integer_column_is_rounded_not_rejected() {
        // 旧语义列 `hitPoints` 现在也接受浮点字符串并整数化（不再拒绝 f64 入权威态）。
        let units = slk(r#"{"records":[{"unitID":"AAAA","hitPoints":1.5}]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            units: Some(&units),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(defs.units[0].max_hp, 2);
    }

    #[test]
    fn fixed_point_conversion_boundaries_are_integer_only() {
        // 定点列：1.5 → 1.5 × 2^16；0.5 → 0.5 × 2^16；纯整数 3 → 3 × 2^16。
        let units = slk(r#"{"records":[
                {"unitBalanceID":"AAAA","spd":1.5,"rangeN1":0.5,"cool1":3,"avgdmg1":"12.25"}
            ]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            unit_balance: Some(&units),
            ..Default::default()
        })
        .unwrap();
        let unit = &defs.units[0];
        assert_eq!(unit.speed, 3 * FIXED_SCALE as i64 / 2);
        assert_eq!(unit.range, FIXED_SCALE as i64 / 2);
        assert_eq!(unit.cooldown, 3 * FIXED_SCALE as i64);
        assert_eq!(unit.avg_damage, 49 * FIXED_SCALE as i64 / 4);

        // 四舍五入、.5 远离零；负值与空串取 0。
        assert_eq!(decimal_to_i64("2.5", 1), Some(3));
        assert_eq!(decimal_to_i64("-2.5", 1), Some(-3));
        assert_eq!(decimal_to_i64("2.49", 1), Some(2));
        assert_eq!(decimal_to_i64("", 1), Some(0));
        assert_eq!(decimal_to_i64("1e3", FIXED_SCALE), None);
        assert_eq!(decimal_to_i64("99999999999999999999", 1), None);
    }

    #[test]
    fn real_unit_tables_join_by_primary_key() {
        // 四张真实表各用不同主键列名、同一批合成 rawcode；join 后列合并。
        let data = slk(r#"{"records":[{"unitID":"U001","race":"synthetic","movetp":"foot"}]}"#);
        let balance = slk(r#"{"records":[
                {"unitBalanceID":"U001","HP":420,"realM":150,"spd":2.5,"goldcost":135,"bldtm":20,"fused":3}
            ]}"#);
        let weapons = slk(r#"{"records":[
                {"unitWeapID":"U001","avgdmg1":18.5,"rangeN1":4,"dice1":2,"sides1":6,"atkType1":"normal"}
            ]}"#);
        let abilities = slk(r#"{"records":[
                {"unitAbilID":"U001","abilList":"S001 S002","heroAbilList":"S003"}
            ]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            unit_data: Some(&data),
            unit_balance: Some(&balance),
            unit_weapons: Some(&weapons),
            unit_abilities: Some(&abilities),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(defs.units.len(), 1);
        let unit = &defs.units[0];
        assert_eq!(unit.id, "U001");
        assert_eq!(unit.max_hp, 420);
        assert_eq!(unit.max_mana, 150);
        assert_eq!(unit.speed, 5 * FIXED_SCALE as i64 / 2);
        assert_eq!(unit.gold_cost, 135);
        assert_eq!(unit.build_time, 20);
        assert_eq!(unit.food_used, 3);
        assert_eq!(unit.avg_damage, 37 * FIXED_SCALE as i64 / 2);
        assert_eq!(unit.range, 4 * FIXED_SCALE as i64);
        assert_eq!(unit.dice, 2);
        assert_eq!(unit.sides, 6);
        assert_eq!(unit.attack_type, "normal");
        assert_eq!(unit.race, "synthetic");
        assert_eq!(unit.abil_list, "S001 S002");
        assert_eq!(unit.hero_abil_list, "S003");
    }

    #[test]
    fn missing_columns_take_explicit_defaults() {
        let balance = slk(r#"{"records":[{"unitBalanceID":"U001","HP":100}]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            unit_balance: Some(&balance),
            ..Default::default()
        })
        .unwrap();
        let unit = &defs.units[0];
        assert_eq!(unit.max_hp, 100);
        assert_eq!(unit.speed, 0);
        assert_eq!(unit.avg_damage, 0);
        assert_eq!(unit.abil_list, "");
        assert!(!unit.is_hero);
    }

    #[test]
    fn real_tables_win_over_synthetic_canonical_tables() {
        let canonical = slk(r#"{"records":[{"unitID":"U001","hitPoints":999}]}"#);
        let balance = slk(r#"{"records":[{"unitBalanceID":"U001","HP":100,"spd":1}]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            units: Some(&canonical),
            unit_balance: Some(&balance),
            ..Default::default()
        })
        .unwrap();
        // 真实表优先，规范化表的 999 不进入定义。
        assert_eq!(defs.units[0].max_hp, 100);
        assert_eq!(defs.units[0].speed, FIXED_SCALE as i64);
    }

    #[test]
    fn ability_and_item_real_columns_are_mapped() {
        let ability_data = slk(r#"{"records":[
                {"alias":"A001","code":"X000","hero":1,"levels":3,"Cost1":25,"Cool1":1.5,"Cast1":0.5,"DataA1":40}
            ]}"#);
        let item_data = slk(r#"{"records":[
                {"itemID":"I001","class":"permanent","Level":2,"uses":3,"goldcost":175,"sellable":1,"perishable":0}
            ]}"#);
        let upgrade_data = slk(r#"{"records":[
                {"upgradeid":"G001","maxlevel":3,"goldbase":100,"timebase":30,"base1":5,"mod1":2,"effect1":"synthetic"}
            ]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            ability_data: Some(&ability_data),
            item_data: Some(&item_data),
            upgrade_data: Some(&upgrade_data),
            ..Default::default()
        })
        .unwrap();
        let ability = &defs.abilities[0];
        assert_eq!(ability.id, "A001");
        assert_eq!(ability.base_code, "X000");
        assert_eq!(ability.mana_cost, 25);
        assert_eq!(ability.cooldown, 3 * FIXED_SCALE as i64 / 2);
        assert_eq!(ability.cast, FIXED_SCALE as i64 / 2);
        assert_eq!(ability.data_a, 40);
        assert_eq!(ability.levels, 3);
        assert!(ability.is_hero_ability);

        let item = &defs.items[0];
        assert_eq!(item.gold_cost, 175);
        assert_eq!(item.charges, 3);
        assert_eq!(item.level, 2);
        assert_eq!(item.class, "permanent");
        assert!(item.sellable);
        assert!(!item.perishable);

        let upgrade = &defs.upgrades[0];
        assert_eq!(upgrade.id, "G001");
        assert_eq!(upgrade.max_level, 3);
        assert_eq!(upgrade.gold_cost_base, 100);
        assert_eq!(upgrade.time_base, 30);
        assert_eq!(upgrade.base1, 5);
        assert_eq!(upgrade.mod1, 2);
        assert_eq!(upgrade.effect1, "synthetic");
    }

    #[test]
    fn mechanisms_default_and_override() {
        let empty = from_slk_tables(&DefinitionTables::default()).unwrap();
        assert_eq!(empty.mechanisms, MechanismValues::default());

        let misc = slk(r#"{"records":[
                {"damage_matrix":[[200,200,200,200],[200,200,200,200],[200,200,200,200],[200,200,200,200]],
                 "buyback_gold_base":777,"repurchase_ratio_percent":55}
            ]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            misc: Some(&misc),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(defs.mechanisms.damage_matrix[0][0], 200);
        assert_eq!(defs.mechanisms.buyback_gold_base, 777);
        assert_eq!(defs.mechanisms.repurchase_ratio_percent, 55);
        // 未提供的列走显式默认，不臆造。
        assert_eq!(
            defs.mechanisms.hero_xp_thresholds,
            MechanismValues::default().hero_xp_thresholds
        );
        assert_ne!(defs.content_hash(), empty.content_hash());
    }

    #[test]
    fn unit_roles_table_is_parsed_and_changes_content_hash() {
        let roles = slk(r#"{"records":[
                {"unitID":"U001","category":5,"requiresBlight":1,"uprootable":0,"isWorker":1},
                {"unitID":"U002","category":8},
                {"unitID":"U001","category":1}
            ]}"#);
        let defs = from_slk_tables(&DefinitionTables {
            unit_roles: Some(&roles),
            ..Default::default()
        })
        .unwrap();
        // 按 unit_id 升序、keep-first 去重。
        assert_eq!(defs.unit_roles.len(), 2);
        assert_eq!(defs.unit_roles[0].unit_id, "U001");
        assert_eq!(defs.unit_roles[0].category, 5);
        assert!(defs.unit_roles[0].requires_blight);
        assert!(defs.unit_roles[0].is_worker);
        assert!(!defs.unit_roles[0].uprootable);
        assert_eq!(defs.unit_roles[1].unit_id, "U002");
        assert_eq!(defs.unit_roles[1].category, 8);
        assert!(!defs.unit_roles[1].requires_blight);

        // 角色段进 content_hash：改任一映射即变化（ADR 0004）。
        let mut changed = defs.clone();
        changed.unit_roles[0].category += 1;
        assert_ne!(defs.content_hash(), changed.content_hash());

        // 缺表 fallback：空角色行、哈希稳定（非真值、注释见模块文档）。
        let empty = from_slk_tables(&DefinitionTables::default()).unwrap();
        assert!(empty.unit_roles.is_empty());
    }

    #[test]
    fn invalid_record_count_is_rejected() {
        let units = slk(r#"{"recordCount":5,"records":[{"unitID":"AAAA"}]}"#);
        let error = from_slk_tables(&DefinitionTables {
            units: Some(&units),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(
            error,
            DefinitionError::InvalidTable(TableError::RecordCountMismatch {
                declared: 5,
                found: 1,
            })
        );
    }

    #[test]
    fn empty_tables_produce_empty_definitions_and_stable_hash() {
        let a = from_slk_tables(&DefinitionTables::default()).unwrap();
        let b = from_slk_tables(&DefinitionTables::default()).unwrap();
        assert!(a.units.is_empty());
        assert!(a.abilities.is_empty());
        assert!(a.items.is_empty());
        assert!(a.upgrades.is_empty());
        assert_eq!(a.content_hash(), b.content_hash());
        assert_ne!(
            a.content_hash(),
            definitions(&full_tables()).unwrap().content_hash()
        );
    }

    #[test]
    fn shop_shelves_are_parsed_without_changing_content_layer_hash() {
        // 货架清单注入不纳入内容层 `content_hash`：注入态身份由 w3-core
        // `compute_defs_hash` 经 `with_item_shop` 消费货架清单保证，缺表 /
        // 有表的内容层默认哈希基线逐字节不变（块十九）。
        let empty = from_slk_tables(&DefinitionTables::default()).unwrap();
        let shelves = slk(r#"{"records":[
            {"shelfID": 41, "shopID": 2, "itemDef": 9501, "price": 13, "stockMax": 2}
        ]}"#);
        let injected = from_slk_tables(&DefinitionTables {
            shop_shelves: Some(&shelves),
            ..DefinitionTables::default()
        })
        .unwrap();
        assert!(empty.shop_shelves.is_empty());
        assert_eq!(injected.shop_shelves.len(), 1);
        assert_eq!(injected.shop_shelves[0].shelf_id, 41);
        assert_eq!(
            empty.content_hash(),
            injected.content_hash(),
            "reason=shop_shelves_excluded_from_content_layer_hash"
        );
    }

    #[test]
    fn frozen_definitions_equality_distinguishes_shop_shelves() {
        let base = from_slk_tables(&DefinitionTables::default()).unwrap();
        let shelves = slk(r#"{"records":[{"shelfID": 42, "price": 7}]}"#);
        let injected = from_slk_tables(&DefinitionTables {
            shop_shelves: Some(&shelves),
            ..DefinitionTables::default()
        })
        .unwrap();
        assert_ne!(base, injected, "reason=shop_shelves_enter_struct_equality");
    }

    #[test]
    fn creep_camp_tables_are_parsed_without_changing_content_layer_hash() {
        // 营地脚本 / 掉落表 / 中立类别三段与 shop_shelves 同口径：均不纳入
        // 内容层 `content_hash`，注入态身份由 w3-core `compute_defs_hash` 经
        // `with_creep_camps` 消费三段保证，缺表 / 有表的默认哈希基线逐字节
        // 不变（块二十）。
        let empty = from_slk_tables(&DefinitionTables::default()).unwrap();
        let camps = slk(r#"{"records":[{"campID":71,"tier":2,"xp":17,"creepDefs":"11,12"}]}"#);
        let drops = slk(r#"{"records":[{"tableID":81,"setID":1,"itemDef":9501,"weight":4}]}"#);
        let cats = slk(r#"{"records":[{"defID":11,"category":1}]}"#);
        let injected = from_slk_tables(&DefinitionTables {
            camp_scripts: Some(&camps),
            drop_tables: Some(&drops),
            neutral_categories: Some(&cats),
            ..DefinitionTables::default()
        })
        .unwrap();
        assert!(empty.camp_scripts.is_empty());
        assert_eq!(injected.camp_scripts.len(), 1);
        assert_eq!(injected.camp_scripts[0].creep_defs, "11,12");
        assert_eq!(injected.drop_tables.len(), 1);
        assert_eq!(injected.neutral_categories.len(), 1);
        assert_eq!(
            empty.content_hash(),
            injected.content_hash(),
            "reason=creep_camp_tables_excluded_from_content_layer_hash"
        );
    }

    #[test]
    fn frozen_definitions_equality_distinguishes_creep_camp_tables() {
        let base = from_slk_tables(&DefinitionTables::default()).unwrap();
        let camps = slk(r#"{"records":[{"campID":72,"xp":9}]}"#);
        let injected = from_slk_tables(&DefinitionTables {
            camp_scripts: Some(&camps),
            ..DefinitionTables::default()
        })
        .unwrap();
        assert_ne!(
            base, injected,
            "reason=creep_camp_tables_enter_struct_equality"
        );
    }
}
