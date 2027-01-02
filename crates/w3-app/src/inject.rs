//! 冻结地图数据注入 `w3-core`（见 ADR 0004 与 `design.md`）。
//!
//! `ParsedMap` 的原始 `f64` 在边界经 [`freeze_f64`] 转成 `SimFixed`，
//! 再组装成中立的 `StaticWorld` 与出生命令。`w3-core` 不读取文件、
//! 不反向依赖内容层。
//!
//! P5 追加：把 `w3-content` 从 SLK 表转换出的中立冻结定义，经本模块转换成
//! `w3-core` 的冻结定义并注入对局配置，令「SLK 表 → 内容层定义 → 内核定义 →
//! 内容哈希进快照头」的链路在真实 app 入口成立。
//!
//! 跨 crate 真值注入：内容层按真实导出列名解析出的整数 / Q47.16 定点值，
//! 在本冻结边界逐字段映射进 `w3-core` 的 `UnitDef` / `AbilityDef` /
//! `ItemDef` / `UpgradeDef` 与机制数值段，不再用 `DEFAULT_*` 冻结常量覆盖。
//!
//! p26 / D1 追加：本机合法导出地图的静态摆放只在运行时由 [`freeze_f64`] 与
//! `StaticWorld::world_to_cell` 转成纯整数登记段，经
//! [`CoreDefinitions::with_static_placements`] 注入冻结定义；各端在
//! `RtsMatch` 创建时由同一冻结身份本地派生实体，装配层 MUST NOT 再为静态
//! 摆放产出 `Spawn` 或本地静默注入。登记段只在运行时构造，MUST NOT 把
//! 本机导出的真实数值 / 坐标冻结进编译期常量表或写进仓库（ADR 0001 / 0004）。

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use w3_content::metadata::MetaData;
use w3_content::{
    AbilityBehaviorRow, AbilityCatalogRow, AbilityMetaSlotRow, ConstantsPatch, DefinitionTables,
    FrozenDefinitions as ContentDefinitions, HeightfieldError, MechanismValues, ParsedMap,
    ShopShelfRow, SlkTable, UnitCombatTypeRow, UnitRoleRow, from_slk_tables, load_table,
};
use w3_core::{
    ARMOR_TYPE_COUNT, ATTACK_TYPE_COUNT, AbilityCatalog, AbilityCatalogEntry, AbilityCategory,
    AbilityDef as CoreAbilityDef, AbilityLevelDef as CoreAbilityLevelDef, AbilityRace,
    AbilitySystemConstants, AbilitySystemDefinitions, AttackMode, BuybackConstants,
    CombatConstants, Command, CommandKind, CreepConstants, DefId,
    DefinitionError as CoreDefinitionError, DifficultyBonusDef, EffectDef, EffectKind,
    FactionMechanicsConstants, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions as CoreDefinitions, ItemCategory, ItemDef as CoreItemDef, ItemShopConstants,
    ItemShopDefinitions, MatchConfig, MeleeMechanismsConstants, NeutralBuildingInstance,
    NeutralBuildingKind, ReviveConstants, RtsMatch, SCALE, SYNTHETIC_ABILITY_SYSTEM_CONSTANTS,
    SYNTHETIC_BUYBACK_CONSTANTS, SYNTHETIC_CREEP_CONSTANTS, SYNTHETIC_FACTION_MECHANICS,
    SYNTHETIC_ITEM_SHOP_CONSTANTS, SYNTHETIC_REVIVE_CONSTANTS, SYNTHETIC_TOWN_HALL_CONSTANTS,
    ShopFixture, ShopShelf, SimFixed, StaticPlacement, StaticWorld, TomeBonus, TownHallConstants,
    TownHallTier, UnitCostDef, UnitDef as CoreUnitDef, UpgradeCostDef,
    UpgradeDef as CoreUpgradeDef, decode_effect_kind, synthetic_item_shop_definitions,
};

use crate::freeze::{FrozenError, freeze_f64};

/// 上游 `MAP_DATA.md` 给出的 `tileSize` 默认值（缺失时使用）。
const DEFAULT_TILE_SIZE: f64 = 128.0;

/// 起始点摆放标记（`units.yaml` 只作席位元数据的条目，不派生静态摆放实体）。
///
/// 与装配层席位分类把起始点只作元数据的口径一致；该常量是格式标记，
/// 不是本机导出的数值 / 坐标，MUST NOT 把真实摆放真值冻结进常量表
/// （ADR 0001 / 0004）。
const START_LOCATION_METADATA_ID: &str = "sloc";

/// 技能效果列（`DataA1..`）缺席时的最小回落伤害值。
///
/// 这是唯一保留的显式常量，且只用于「合成 fixture 没有技能效果列」时让
/// 既有夹具仍可结算；真实导出注入时 `effects` 一律由 `DataA1..` 组合生成，
/// 该常量不参与（不冒充真值、不覆盖注入值）。
const FALLBACK_ABILITY_DAMAGE: i64 = 10;

/// 导出单位坐标 → 玩法世界尺度的整数投影分母。
///
/// 与 `w3-client::real_map::WORLD_SCALE = 2/128 = 1/64` 及
/// `melee::lan_start::COORDINATE_DIVISOR = 64` 同源：导出 `tileSize=128`
/// 对应玩法世界 1 tile = 2 单位。帧 0 命令、相机、地形 `TerrainMesh`
/// 都用世界尺度，`StaticWorld` MUST 也用世界尺度，否则
/// `derive_static_placements` 经 `cell_center` 派生出的静态预放实体
/// 坐标会比帧 0 单位大 64 倍，被迷雾与视锥剔除（2026-12-13 CPU 全链
/// 诊断 `opening_entity_chain.rs` 实测）。
const WORLD_COORDINATE_DIVISOR: i64 = 64;

/// `UnitBalance.type` 列的主城分类词标签（引擎语义字符串，非单位名 /
/// rawcode / 数值真值）。只用于在该类别列里按分类词识别主城身份；
/// 缺列时集合为空、显式降级（ADR 0001 / 0004）。
const TOWN_HALL_TYPE_TOKEN: &str = "TownHall";

/// `DestructableData.targType` 列的树木分类词（引擎语义字符串，非单位名 /
/// rawcode / 数值真值）。只用于按导出分类词识别采木资源点类别；缺列 /
/// 无命中时集合为空、显式中性回落（ADR 0001 / 0004）。
const LUMBER_RESOURCE_TARG_TYPE: &str = "tree";

/// `doodads.yaml` 装饰物静态摆放的中立被动席位约定（WC3 地图席位约定，
/// 不是本机导出的数值真值，MUST NOT 冒充导出列 / 冻结进权威定义真值表，
/// ADR 0001 / 0004）。
const NEUTRAL_PASSIVE_OWNER: i64 = 15;

/// 冻结 `f64` 导出坐标并整数投影到玩法世界尺度。
///
/// `freeze_f64` 只做 `f64 → Q47.16 raw` 位分解、不执行浮点算术；投影用
/// 整数除法而非 `value / 64.0`，避免宿主浮点差异进入冻结边界
/// （ADR 0004）。量化残差与装配层 `COORDINATE_DIVISOR` 口径一致。
/// 导出摆放角度（弧度）冻结成权威离散角（一整圈 = `ANGLE_SCALE`）。
///
/// 非有限值由 `freeze_f64` 显式拒绝；`f64` 只在冻结边界出现，
/// 换算结果进入 `CommandKind::Spawn.facing` 整数面（ADR 0004）。
fn discrete_facing(angle: f64) -> Result<i64, InjectError> {
    let frozen = freeze_f64(angle)?;
    Ok((frozen.raw() as f64 / std::f64::consts::TAU).round() as i64)
}

fn world_fixed(value: f64) -> Result<SimFixed, InjectError> {
    Ok(SimFixed::from_raw(
        freeze_f64(value)?.raw() / WORLD_COORDINATE_DIVISOR,
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InjectError {
    Frozen(FrozenError),
    Heightfield(HeightfieldError),
    /// 冻结定义转换失败（目前仅 `String` ID 编码碰撞导致的重复 ID）。
    Definition(CoreDefinitionError),
    InvalidCellSize,
    /// 静态摆放登记的 `DefId` 在冻结单位定义中不可查（p26 / D1）。
    StaticPlacementUnknownDef {
        index: u32,
        def_id: DefId,
    },
    /// 静态摆放登记的冻结单位定义生命非正（p26 / D1）。
    StaticPlacementInvalidHp {
        index: u32,
        def_id: DefId,
        hp: i64,
    },
    /// 行为组合表的 alias 派生键与语义码回落键 / 另一 alias 键 FNV 冲突（C16 / D1）。
    AbilityBehaviorKeyCollision {
        key: DefId,
    },
}

impl From<FrozenError> for InjectError {
    fn from(error: FrozenError) -> Self {
        Self::Frozen(error)
    }
}

impl fmt::Display for InjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frozen(error) => write!(f, "coordinate freeze failed: {error}"),
            Self::Heightfield(error) => write!(f, "invalid heightfield: {error:?}"),
            Self::Definition(error) => write!(f, "definition freeze failed: {error}"),
            Self::InvalidCellSize => f.write_str("tileSize must be positive"),
            Self::StaticPlacementUnknownDef { index, def_id } => write!(
                f,
                "static placement unknown def: index={index} def_id={def_id}"
            ),
            Self::StaticPlacementInvalidHp { index, def_id, hp } => write!(
                f,
                "static placement invalid hp: index={index} def_id={def_id} hp={hp}"
            ),
            Self::AbilityBehaviorKeyCollision { key } => {
                write!(f, "ability behavior key collision: key={key}")
            }
        }
    }
}

impl std::error::Error for InjectError {}

/// 内容层 `String` 主键 → 内核 `DefId(u32)` 的稳定编码：FNV-1a 32 位 over UTF-8。
///
/// 显式、平台无关；若两个不同 ID 碰撞，`CoreDefinitions::new` 会以
/// `DuplicateId` 明确拒绝，不静默合并定义。
pub fn definition_id(id: &str) -> DefId {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in id.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// 把静态地图身份与冻结定义内容哈希组合成对局内容身份。
///
/// 显式小端 FNV-1a，平台无关；任一输入变化都会改变结果。app 层把它写进
/// `MatchConfig.content_hash`，恢复校验时作为 `expected_content_hash` 传入，
/// 从而同时锚定地图与内容定义。
pub fn combine_content_hash(world_identity: u64, defs_hash: u64) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in world_identity
        .to_le_bytes()
        .into_iter()
        .chain(defs_hash.to_le_bytes())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// Q47.16 raw → 整数：四舍五入、.5 远离零；`i128` 中间量、全整数运算，
/// 不执行任何 `f64` 算术（ADR 0002 / ADR 0004）。
fn fixed_to_int(raw: i64) -> i64 {
    let value = raw as i128;
    let scale = SCALE as i128;
    let quotient = if value >= 0 {
        (value + scale / 2) / scale
    } else {
        -((-value + scale / 2) / scale)
    };
    quotient.clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// Q47.16 raw → 非负整数帧（越界钳到 `u32::MAX`，负值钳 0）。
fn fixed_to_frames(raw: i64) -> u32 {
    fixed_to_int(raw).clamp(0, u32::MAX as i64) as u32
}

/// C1：字符串列 → 稳定定义键；空值 / `"-"` 哨兵取 0，避免合成夹具产生中性键。
fn stable_def_id(key: &str) -> DefId {
    if key.is_empty() || key == "-" || key == "_" {
        0
    } else {
        definition_id(key)
    }
}

/// C1：由 `code` 列派生语义码；空列取 0，保证合成夹具字节链不变。
fn ability_semantic_code(base_code: &str) -> DefId {
    if base_code.is_empty() || base_code == "-" || base_code == "_" {
        0
    } else {
        definition_id(&format!("code:{base_code}"))
    }
}

/// C1：把内容层逐等级真值行按别名分组成内核等级真值（定宽整数 + 派生键）。
fn build_ability_levels(defs: &ContentDefinitions) -> BTreeMap<String, Vec<CoreAbilityLevelDef>> {
    let mut out: BTreeMap<String, Vec<CoreAbilityLevelDef>> = BTreeMap::new();
    for row in &defs.ability_levels {
        out.entry(row.alias.clone())
            .or_default()
            .push(CoreAbilityLevelDef {
                mana_cost: row.mana_cost,
                cooldown_frames: fixed_to_frames(row.cooldown),
                cast_frames: fixed_to_frames(row.cast),
                duration_frames: fixed_to_frames(row.duration),
                hero_duration_frames: fixed_to_frames(row.hero_duration),
                area_raw: row.area,
                range_raw: row.range,
                data: row.data,
                data_fixed: row.data_fixed,
                targs_mask: row.targs_mask,
                unit_id: stable_def_id(&row.unit_id),
                buff_id: stable_def_id(&row.buff_id),
                effect_id: stable_def_id(&row.effect_id),
            });
    }
    out
}

/// C3 / C16 D1：把内容层结构特征派生的行为组合行注入内核定义层。
///
/// 键语义为「优先 alias 键、回落 code 键」：每个 `AbilityBehaviorRow` 以
/// `definition_id(row.alias)` 为键注入自己的 `behavior_mask`（与
/// `CoreAbilityDef` 主键同口径），消除同 base code 多 alias 时
/// `out.insert(code, mask)` 的互相覆盖；每个语义码另按 alias 稳定序取该
/// code 下首个非空掩码写入 `definition_id("code:<code>")` 回落键，保证既有
/// 按语义码查表的回落链不断裂（[取舍]，登记于四件套与决策纪要）。
/// 键与位掩码都由运行时本机导出数据决定，仓库不含任何四字符 rawcode /
/// 技能名 / 数值字面量（ADR 0001 路径 A / ADR 0004）。
/// 不同来源落到同一 `DefId` 的 FNV 派生碰撞 MUST 显式拒绝、不静默降级；
/// 同一 alias 的重复行按稳定序 keep-first。空表不追加任何段、
/// `defs_hash` 逐字节不变（ADR 0002 / ADR 0004）。
fn build_ability_behaviors(defs: &ContentDefinitions) -> Result<BTreeMap<DefId, u64>, InjectError> {
    let mut semantic: BTreeMap<&str, DefId> = BTreeMap::new();
    for def in &defs.abilities {
        let code = ability_semantic_code(&def.base_code);
        if code != 0 {
            semantic.insert(def.id.as_str(), code);
        }
    }
    // 内容层已按 alias 升序，本地再显式稳定排序：稳定序不依赖上层实现，
    // 相同 alias 的重复行保持原有先后（keep-first）。
    let mut rows: Vec<&AbilityBehaviorRow> = defs.ability_behaviors.iter().collect();
    rows.sort_by(|left, right| left.alias.cmp(&right.alias));
    let mut out: BTreeMap<DefId, u64> = BTreeMap::new();
    let mut origin: BTreeMap<DefId, String> = BTreeMap::new();
    let mut fallback: BTreeMap<DefId, u64> = BTreeMap::new();
    for row in rows {
        insert_behavior_key(
            &mut out,
            &mut origin,
            definition_id(&row.alias),
            row.behavior_mask,
            &format!("alias:{}", row.alias),
        )?;
        if row.behavior_mask == 0 {
            continue;
        }
        if let Some(&code) = semantic.get(row.alias.as_str()) {
            fallback.entry(code).or_insert(row.behavior_mask);
        }
    }
    for (&code, &mask) in &fallback {
        insert_behavior_key(&mut out, &mut origin, code, mask, &format!("code:{code}"))?;
    }
    Ok(out)
}

/// C16 / D1：行为组合键的稳定插入（FNV 派生碰撞显式拒绝、同源重复 keep-first）。
///
/// `origin` 记录每个键的来源标签，用于区分「同一 alias 的重复行」与
/// 「不同 alias / alias 与 code 回落键的派生碰撞」；纯整数与字符串比较、
/// 不引入新随机源或迭代顺序依赖（ADR 0002）。
fn insert_behavior_key(
    out: &mut BTreeMap<DefId, u64>,
    origin: &mut BTreeMap<DefId, String>,
    key: DefId,
    mask: u64,
    label: &str,
) -> Result<(), InjectError> {
    if let Some(existing) = origin.get(&key) {
        if existing == label {
            return Ok(());
        }
        return Err(InjectError::AbilityBehaviorKeyCollision { key });
    }
    origin.insert(key, label.to_string());
    out.insert(key, mask);
    Ok(())
}

/// C10：把 `useSpecific` 槽位规格注入内核定义层。
///
/// code 由 `definition_id("code:<code>")` 派生（与 C1 `ability_semantic_code`
/// / `ability_semantics::code_id` 同口径），slot 为 0–8，tag 为本地化键
/// FNV 标签；空表不调用 builder，既有 `defs_hash` 逐字节不变（ADR 0004）。
fn build_ability_meta_slots(rows: &[AbilityMetaSlotRow]) -> BTreeMap<(DefId, u8), u64> {
    let mut out = BTreeMap::new();
    for row in rows {
        out.insert(
            (definition_id(&format!("code:{}", row.code)), row.slot),
            row.tag,
        );
    }
    out
}

/// 由 `DestructableData` 导出分类词派生采木资源点类别与冻结单位定义。
///
/// - 类别只认 `targType` 分类词 [`LUMBER_RESOURCE_TARG_TYPE`]，MUST NOT 按
///   fourcc / 名字白名单判定（R1.2 / R1.5）；缺表 / 空表 / 无命中返回空集，
///   不伪造资源点（ADR 0001 / 0004）。
/// - `hp` 取导出行 `HP` 真值（`max(1)` 保证派生实体生命为正），
///   `speed_raw: 0` 保证资源点不可移动（R1.4）；其余字段本机导出表无
///   对应真值列，显式取 0、不臆造语义。
/// - 键由 [`definition_id`] FNV 派生、`BTreeSet` / `BTreeMap` 稳定键序；
///   既有单位定义与资源点定义同键时 keep-first，不产生重复 ID 冲突。
fn lumber_resource_definitions(
    defs: &ContentDefinitions,
) -> (BTreeMap<DefId, CoreUnitDef>, BTreeSet<DefId>) {
    let mut units = BTreeMap::new();
    let mut resources = BTreeSet::new();
    for row in &defs.destructibles {
        if row.targ_type.trim() != LUMBER_RESOURCE_TARG_TYPE {
            continue;
        }
        let id = definition_id(&row.id);
        resources.insert(id);
        units.entry(id).or_insert(CoreUnitDef {
            hp: row.hp.max(1),
            mana: 0,
            speed_raw: 0,
            damage: 0,
            range_raw: 0,
            supply: 0,
            train_frames: 0,
        });
    }
    (units, resources)
}

/// 把内容层中立冻结定义转换成内核冻结定义（真值注入边界）。
///
/// 字段映射（内容层真实导出列 → 内核冻结字段）：
/// - 主键：[`definition_id`]（FNV-1a 32 位）；碰撞由 `new` 明确拒绝。
/// - 单位：`hp ← max_hp`（`HP` / `hitPoints`）、`mana ← max_mana`（`realM` /
///   `manaPoints`）、`speed_raw ← spd`（Q47.16 raw 直接用）、`damage ←
///   avgdmg1` 的定点还原或 `dice1 × (sides1+1)/2 + dmgplus1` 合成、
///   `range_raw ← rangeN1`（Q47.16 raw 直接用）、`supply ← fused`（人口占用）、
///   `train_frames ← bldtm`。
/// - 技能：`mana_cost ← Cost1`、`cooldown_frames ← Cool1`（定点还原）、
///   `cast_frames ← Cast1`（定点还原）、`effects ← DataA1..DataI1` 组合
///   （`EffectKind::Damage`）；效果列全缺席时回落单条最小伤害效果。
/// - 物品：`hp_mod ← HP`；内核 `CoreItemDef` 无 `gold_cost` / `charges` /
///   `permanent` / `effects` 对应字段，`damage_mod` 显式取 0（不臆造语义）。
/// - 升级：`damage_mod ← base1`、`hp_mod ← mod1`、
///   `research_frames ← timebase`。
///
/// 上面的 `DEFAULT_*` 冻结常量已全部移除：内核有对应字段的取值一律来自
/// 注入定义；缺列时由内容层的显式 0 / 空默认表达，不再用编译期常量冒充真值。
///
/// AI 定义层真值（`ai-truth-definitions`）：四类真值表 / 类别登记在 builder
/// 链尾部经 [`CoreDefinitions::with_unit_costs`] / `with_upgrade_costs` /
/// `with_production_options` / `with_hero_revive` / `with_town_hall_upgrade`
/// 冻结，`gold_cost` 等导出列逐项同源进 `0xA2` 定义哈希尾段。祭坛类别与
/// 生产选项真值由 `Misc/UnitRoles.yaml` 的 `isAltar` / `isProducer` /
/// `trains` 列运行时注入（自研导出器从本机合法导出的 `*UnitFunc.txt` 的
/// `Trains=` 键派生），非空才接线；缺列 / 无源一律空表显式中性，既有合成
/// 夹具与中性路径逐字节不变（ADR 0001 / 0002 / 0004）。
///
/// tier 需求链（伞 change 第 10 项 EI 实跑收尾）：本机合法导出表没有
/// 「单位 → T2/T3 主城 tier 门槛」真值列，属 ADR 0004 合法 `[待核]` 参考
/// 缺口。注入层 MUST NOT 臆造 T2/T3 门槛，而是由 `trains` / `builds` /
/// 英雄类别真值列派生「已核查过的无门槛」显式中性 T1 登记，经既有
/// [`CoreDefinitions::with_town_hall_upgrade`] 冻结；这样第 7 项「真值注入态
/// 空需求链显式拒单」门不再把参考缺口当空链，祭坛 / 兵营完工后可出英雄
/// 与步兵。经典 T2/T3 门槛仍待本机合法导出表运行时注入覆盖（注入优先、
/// 缺列显式中性不静默降级）。
///
/// 建造菜单真值（`ai-behavior-full-completion-milestone` 第 10 项）：
/// `Misc/UnitRoles.yaml` 的 `builds` 列（自研导出器从本机合法导出的
/// `*UnitFunc.txt` 的 `Builds=` 键派生）由 [`build_build_options`] 转成
/// 「工人 `DefId` → 可建造建筑 `DefId` 集合」，在 builder 链末尾经
/// [`CoreDefinitions::with_build_options`] 按 ADR 0004 运行时注入，非空才
/// 追加 `0xA5` 定义哈希尾段。缺列 / 空表 / 全占位清单一律显式中性：不调用
/// builder、不追加 `0xA5` 字节，既有 `defs_hash` / `content_hash` 逐字节
/// 不变；`0xA5` 只是冻结定义层内容，不进状态哈希 / 快照、不 bump 三版本号。
/// `Builds=` 建造菜单与 `Trains=` 训练表 MUST NOT 混用：`Place` / `Expand`
/// 建造只查 `can_build`，`Train` 训练只查 `can_produce`（ADR 0001 / 0002 /
/// 0004 / R1.2）。
///
/// 采木类别（`ai-harvest-lumber`）：`DestructableData.targType` 分类词派生
/// 的资源点定义并入单位定义链，类别集合在 builder 链末尾经
/// [`CoreDefinitions::with_lumber_resources`] 冻结、同源进 `0xA3` 尾段；
/// 缺表 / 空集不追加字节、既有身份逐字节不变。
///
/// 难度倍率真值（`ai-difficulty-behavior`）：本机合法导出表当前没有难度
/// 倍率 / 波次帧列（`Misc/MechanismValues.yaml` 只有 `damage_matrix`），
/// 故 [`freeze_definitions`] 只走空表中性回落；真值由
/// [`freeze_definitions_with_difficulty_bonuses`] 的可选入口在运行时注入，
/// builder 链最末尾经 [`CoreDefinitions::with_difficulty_bonuses`] 冻结、
/// 同源进 `0xA4` 尾段。倍率保持 `[待核]`，MUST NOT 冻结进编译期常量
/// 或写进仓库（ADR 0001 / 0004）。
pub fn freeze_definitions(defs: &ContentDefinitions) -> Result<CoreDefinitions, InjectError> {
    freeze_definitions_with_difficulty_bonuses(defs, &[])
}

/// 三档难度倍率真值的可选运行时注入入口（`ai-difficulty-behavior` / ADR 0004）。
///
/// `rows` 是人工用本机合法导出表 / 原版客户端核对后提供的可选真值行；
/// 经 `build_difficulty_bonuses` 按「四列齐全才登记」口径转成冻结定义，在
/// builder 链尾部（[`CoreDefinitions::with_lumber_resources`] 之后、
/// `inject_map_with_definitions` 组合内容身份之前）注入 `0xA4` 尾段；其后
/// 再由 [`build_build_options`] 视 `builds` 列非空追加 `0xA5` 尾段，哈希链
/// 顺序由 `hash_defs_tail` 固定、与 builder 调用顺序无关。
/// 空 `rows` / 缺任一真值列的行一律得到空表，`defs_hash` / `content_hash`
/// 与 [`freeze_definitions`] 逐字节一致、既有行为不变；未登记难度档显式
/// 中性、不回落编译期常量、不伪造真值（ADR 0001 / 0002 / 0004）。
pub fn freeze_definitions_with_difficulty_bonuses(
    defs: &ContentDefinitions,
    rows: &[DifficultyBonusTruthRow],
) -> Result<CoreDefinitions, InjectError> {
    let ability_levels = build_ability_levels(defs);
    let (lumber_units, lumber_resources) = lumber_resource_definitions(defs);
    let mut units: BTreeMap<DefId, CoreUnitDef> = defs
        .units
        .iter()
        .map(|def| {
            let hp = if def.max_hp != 0 {
                def.max_hp
            } else {
                def.real_hp
            };
            let mana = if def.max_mana != 0 {
                def.max_mana
            } else {
                def.mana_max
            };
            // 平均伤害定点还原；缺列时按骰子 / 面数 / 加值合成（纯整数）。
            let damage = if def.avg_damage != 0 {
                fixed_to_int(def.avg_damage)
            } else if def.dice != 0 && def.sides != 0 {
                def.damage_plus
                    .saturating_add(def.dice.saturating_mul(def.sides.saturating_add(1)) / 2)
            } else {
                0
            };
            (
                definition_id(&def.id),
                CoreUnitDef {
                    hp: hp.max(0),
                    mana: mana.max(0),
                    speed_raw: def.speed,
                    damage: damage.max(0),
                    range_raw: def.range.max(0),
                    supply: def.food_used.max(0),
                    train_frames: def.build_time.clamp(0, u32::MAX as i64) as u32,
                },
            )
        })
        .collect();
    // 采木资源点定义并入同一收集链：既有单位定义 keep-first、稳定键序，
    // 不与 `CoreDefinitions::new` 的重复 ID 校验冲突（ADR 0002）。
    for (id, def) in lumber_units {
        units.entry(id).or_insert(def);
    }
    let units: Vec<(DefId, CoreUnitDef)> = units.into_iter().collect();
    let abilities: Vec<(DefId, CoreAbilityDef)> = defs
        .abilities
        .iter()
        .map(|def| {
            let duration = fixed_to_frames(def.duration);
            let mut effects: Vec<EffectDef> = Vec::new();
            for amount in [
                def.data_a, def.data_b, def.data_c, def.data_d, def.data_e, def.data_f, def.data_g,
                def.data_h, def.data_i,
            ] {
                if amount != 0 {
                    effects.push(EffectDef {
                        kind: EffectKind::Damage,
                        amount,
                        duration_frames: duration,
                    });
                }
            }
            if effects.is_empty() {
                effects.push(EffectDef {
                    kind: EffectKind::Damage,
                    amount: FALLBACK_ABILITY_DAMAGE,
                    duration_frames: 0,
                });
            }
            (
                definition_id(&def.id),
                CoreAbilityDef {
                    mana_cost: def.mana_cost.max(0),
                    cooldown_frames: fixed_to_frames(def.cooldown),
                    cast_frames: fixed_to_frames(def.cast),
                    behavior: 0,
                    effects,
                    // C1：语义码与逐等级真值由本机导出表派生，缺表 / 合成
                    // 夹具取 0 / 空向量，`defs_hash` 逐字节不变。
                    semantic_code: ability_semantic_code(&def.base_code),
                    levels: ability_levels.get(&def.id).cloned().unwrap_or_default(),
                },
            )
        })
        .collect();
    let items: Vec<(DefId, CoreItemDef)> = defs
        .items
        .iter()
        .map(|def| {
            (
                definition_id(&def.id),
                CoreItemDef {
                    hp_mod: def.hp.max(0),
                    // 内核无「物品伤害修正」字段对应导出列，显式取 0。
                    damage_mod: 0,
                },
            )
        })
        .collect();
    let upgrades: Vec<(DefId, CoreUpgradeDef)> = defs
        .upgrades
        .iter()
        .map(|def| {
            (
                definition_id(&def.id),
                CoreUpgradeDef {
                    damage_mod: def.base1.max(0),
                    hp_mod: def.mod1.max(0),
                    research_frames: def.time_base.clamp(0, u32::MAX as i64) as u32,
                },
            )
        })
        .collect();
    // 块三十七：在 `abilities` 被 `CoreDefinitions::new` 移动前派生
    // `ItemData.abilList` 关联的技能效果（R7.6 真值通道）。
    let abil_effects = build_abil_item_effects(defs, &abilities);
    let (mechanisms, creep) = freeze_mechanisms(&defs.mechanisms);
    let (revive, town_hall, faction_mechanics, ability_system, item_shop) =
        freeze_constants(&defs.mechanisms);
    CoreDefinitions::new(units, abilities, items, upgrades)
        .map_err(InjectError::Definition)
        // 全量机制数值注入优先：Melee / Creep 两段由 freeze_mechanisms、
        // 复活 / 主城 / 族特色 / 技能 / 商店 5 段由 freeze_constants。
        // 未注入（缺 misc 表 / 缺列）时 `MechanismValues::default()` 与
        // `ConstantsPatch::default()`（全 None）逐字段回落内核 `SYNTHETIC_*`
        // 合成占位 fallback，`defs_hash` / `content_hash` 与既有行为逐字节一致。
        .and_then(|core| {
            // 四族角色 / 8 类中立建筑类别：从真实 SLK `race` / `spd` 列与
            // 可选本机角色表注入（零真值硬编码，ADR 0001）。缺表时四族
            // 仍按 race 稳定映射、角色标志取显式 false、类别为空（fallback
            // 非真值、注释见 freeze_faction_roles）。
            let (roles, categories, instances) = freeze_faction_roles(defs);
            let core = core
                .with_melee_mechanisms(mechanisms)
                .with_creep_camps(creep)
                .with_injected_constants(
                    revive,
                    town_hall,
                    faction_mechanics,
                    ability_system,
                    item_shop,
                )
                .with_faction_unit_roles(roles)
                .with_neutral_buildings(categories)
                .with_neutral_building_instances(instances)
                // R5.3 完整按 DefId：单位战斗类型码表整表注入（缺表为空表，
                // compute_defs_hash 逐字节不变、攻击结算回落稳定派生）。
                .with_unit_type_codes(build_unit_type_codes(&defs.unit_combat_types));
            // R7.3 货架清单整表注入：仅当本机导出表给出行时经既有
            // `with_item_shop` 替换商店定义；缺表时保持内核默认（空货架）
            // 逐字节不变，`defs_hash` / `content_hash` 与既有 fallback 一致。
            let core = if defs.shop_shelves.is_empty() {
                core
            } else {
                core.with_item_shop(build_item_shop_definitions(&defs.shop_shelves, item_shop))
            };
            // 方案 B：仅当两张导出表派生出落位行时替换技能清单，保留已注入
            // 的技能常量与合成行为目录；缺表时合成清单与 defs_hash 逐字节不变。
            let core = if defs.ability_catalog.is_empty() {
                core
            } else {
                core.with_ability_system(build_ability_catalog(
                    &defs.ability_catalog,
                    ability_system,
                )?)
            };
            // 块三十八：SLK `abilList` 派生真值无条件覆盖 `item_effects`
            // （R7.6 独立通道，不受 `shop_shelves` 是否为空门控；空表中性）。
            let core = core.with_item_effects(abil_effects.clone());
            // C3 / C16 D1：仅当结构特征派生出行为组合行时注入注册表，
            // 缺表 / 空表不注入、既有 `defs_hash` 逐字节不变；派生键
            // 碰撞由 builder 显式拒绝、不静默降级。
            let behaviors = build_ability_behaviors(defs)?;
            let core = if behaviors.is_empty() {
                core
            } else {
                core.with_ability_behaviors(behaviors)
            };
            // C10：MetaData 槽位规格只在非空时注入并追加定义哈希段，
            // 缺表时条件逻辑不激活、既有字节链逐字节不变。
            let meta_slots = build_ability_meta_slots(&defs.ability_meta_slots);
            let core = if meta_slots.is_empty() {
                core
            } else {
                core.with_ability_meta_slots(meta_slots)
            };
            // AI 定义层真值接线（ai-truth-definitions）：单位 / 升级造价与
            // 人口真值由导出列逐项冻结，非空表才追加 `0xA2` 定义哈希尾段；
            // 合成夹具缺列时三张表全空、既有字节链逐字节不变。
            let (unit_costs, upgrade_costs) = build_truth_costs(defs);
            let (hero_defs, altar_defs, town_hall_defs, tier_requirements) =
                build_truth_categories(defs);
            let production_options = build_production_options(defs);
            let core = core
                .with_unit_costs(unit_costs)
                .with_upgrade_costs(upgrade_costs);
            // 生产选项由 `UnitRoles.yaml` 的 `isProducer` / `trains` 列派生：
            // 非空才经既有 builder 追加 `0xA2` 真值尾段；缺列 / 空表显式
            // 中性，不覆盖默认表、不伪造「谁能生产谁」（ADR 0001 / 0004）。
            let core = if production_options.is_empty() {
                core
            } else {
                core.with_production_options(production_options)
            };
            // 类别登记只在确有类别列真值时注入，避免覆盖已注入的冻结常量；
            // 英雄 / 祭坛 / 主城集合缺列为空，tier 需求由 trains / builds /
            // 英雄类别列派生显式中性 T1 登记（见 build_truth_categories）。
            let core = if hero_defs.is_empty() && altar_defs.is_empty() {
                core
            } else {
                core.with_hero_revive(revive, altar_defs, hero_defs)
            };
            // 既有门控保持：主城集合与需求链同时为空才不调用 builder；
            // 需求链非空时正常调用，非空才经 compute_defs_hash 改变同源口径。
            let core = if town_hall_defs.is_empty() && tier_requirements.is_empty() {
                core
            } else {
                core.with_town_hall_upgrade(town_hall, town_hall_defs, tier_requirements)
            };
            // 采木类别冻结：非空才追加 `0xA3` 尾段进 `defs_hash` /
            // `content_hash`，空集时重算结果逐字节不变。
            let core = core.with_lumber_resources(lumber_resources);
            // 难度倍率真值在 builder 链尾部冻结：非空才追加 `0xA4` 尾段，
            // 空表一个字节都不追加、既有身份逐字节不变；必须在
            // `inject_map_with_definitions` 组合内容身份之前完成。
            let core = core.with_difficulty_bonuses(build_difficulty_bonuses(rows));
            // 建造菜单真值在 builder 链末尾冻结：`builds` 列非空才经
            // `with_build_options` 追加 `0xA5` 尾段，空表不调用 builder、
            // 一个字节都不追加、既有身份逐字节不变；`Builds=` 建造菜单与
            // `Trains=` 训练表 MUST NOT 混用（ADR 0001 / 0004 / R1.2）。
            // 哈希链顺序由 `hash_defs_tail` 固定，与 builder 调用顺序无关。
            let build_options = build_build_options(defs);
            Ok(if build_options.is_empty() {
                core
            } else {
                core.with_build_options(build_options)
            })
        })
}

/// 一档难度倍率的可选真值列（运行时注入，不是编译期常量表）。
///
/// 字段与 `w3-content` 的 `ConstantsPatch` 同口径用 `Option<i64>` 承载，
/// 缺列即 `None`；本机导出表目前无对应列，故 [`freeze_definitions`] 传空
/// 切片、真值由人工核对后经 [`freeze_definitions_with_difficulty_bonuses`]
/// 注入，四列缺一即跳过该档不伪造 0 真值。数值语义由
/// `w3-core::DifficultyBonusDef` 定义，本结构不冻结任何倍率 / 波次帧真值
/// （ADR 0001 / 0004）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DifficultyBonusTruthRow {
    /// 难度档码（`MELEE_NEWBIE=1` / `MELEE_NORMAL=2` / `MELEE_INSANE=3`）。
    pub code: Option<i64>,
    /// 存款入账倍率分子。
    pub deposit_bonus_numerator: Option<i64>,
    /// 首波延迟整数帧。
    pub first_wave_delay_frames: Option<i64>,
    /// 波间隔整数帧。
    pub wave_gap_frames: Option<i64>,
}

/// 把可选真值行转成 `w3-core` 冻结定义表。
///
/// 只有「难度码列 + 三个真值列」全部存在才登记该档；缺任一列的行一律
/// 跳过（显式中性不伪造真值），MUST NOT 用整数 0 冒充缺列真值：
/// `w3-core` 的 `first_wave_frames` / `wave_gap_frames` 把已登记档视为
/// 已注入并直接取该字段，0 会静默改写形状表的首波 / 波间隔值（显式失败
/// 不静默降级）。已确认存在的列仍经 `u8_or` / `u32_or` / `u64_or` 做
/// 显式 clamp，其 fallback 不可达。键序由 `BTreeMap` 稳定，同表重复构造
/// 逐字节一致（ADR 0002 / 0004）。
fn build_difficulty_bonuses(rows: &[DifficultyBonusTruthRow]) -> BTreeMap<u8, DifficultyBonusDef> {
    let mut bonuses = BTreeMap::new();
    for row in rows {
        let (Some(code), Some(deposit), Some(first_wave), Some(wave_gap)) = (
            row.code,
            row.deposit_bonus_numerator,
            row.first_wave_delay_frames,
            row.wave_gap_frames,
        ) else {
            continue;
        };
        bonuses.insert(
            u8_or(Some(code), 0),
            DifficultyBonusDef {
                deposit_bonus_numerator: u32_or(Some(deposit), 0),
                first_wave_delay_frames: u64_or(Some(first_wave), 0),
                wave_gap_frames: u64_or(Some(wave_gap), 0),
            },
        );
    }
    bonuses
}

/// 从内容层单位 / 升级定义冻结 AI 定义层造价与人口真值表。
///
/// 单位侧逐字段取 `goldcost` / `lumbercost` / `fused` / `fmade`（`i64`、
/// 负值钳 0），升级侧取 `goldbase` / `lumberbase`；`required_tier` 在本机
/// 导出表无对应 tier 需求列时显式取 `None`（不臆造门槛）。内容层缺列按
/// 显式 0 表达，故「所有造价 / 人口列全 0」视为无真值列：整表回落空表、
/// `0xA2` 段不追加、合成夹具逐字节不变（ADR 0001 / 0004）。
fn build_truth_costs(
    defs: &ContentDefinitions,
) -> (
    BTreeMap<DefId, UnitCostDef>,
    BTreeMap<DefId, UpgradeCostDef>,
) {
    let mut unit_costs: BTreeMap<DefId, UnitCostDef> = BTreeMap::new();
    let mut has_unit_truth = false;
    for def in &defs.units {
        let cost = UnitCostDef {
            gold_cost: def.gold_cost.max(0),
            lumber_cost: def.lumber_cost.max(0),
            food_used: def.food_used.max(0),
            food_made: def.food_made.max(0),
        };
        has_unit_truth |= cost.gold_cost != 0
            || cost.lumber_cost != 0
            || cost.food_used != 0
            || cost.food_made != 0;
        unit_costs.insert(definition_id(&def.id), cost);
    }
    let mut upgrade_costs: BTreeMap<DefId, UpgradeCostDef> = BTreeMap::new();
    let mut has_upgrade_truth = false;
    for def in &defs.upgrades {
        let cost = UpgradeCostDef {
            gold_cost_base: def.gold_cost_base.max(0),
            lumber_cost_base: def.lumber_base.max(0),
            // 缺 tier 需求列：显式 `None`（无 tier 门槛），不编造等级。
            required_tier: None,
        };
        has_upgrade_truth |= cost.gold_cost_base != 0 || cost.lumber_cost_base != 0;
        upgrade_costs.insert(definition_id(&def.id), cost);
    }
    if !has_unit_truth {
        unit_costs.clear();
    }
    if !has_upgrade_truth {
        upgrade_costs.clear();
    }
    (unit_costs, upgrade_costs)
}

/// 从本机导出类别列冻结英雄 / 祭坛 / 主城类别与 tier 需求链。
///
/// - 英雄：`isHero` 布尔列，或 `UnitAbilities.heroAbilList` 分类列非空
///   （`""` / `"_"` / `"-"` 占位视为缺列，与 [`stable_def_id`] 同口径）。
/// - 主城：`UnitBalance.type` 分类列含 [`TOWN_HALL_TYPE_TOKEN`] 分类词
///   （逗号分隔、按导出原值精确比对分类词），不按单位名 / rawcode 判定；
///   `UnitRoles.yaml` 的 `isTownHall` 是同源核对列，MUST NOT 另造一份可能
///   不一致的主城集合。
/// - 祭坛：`UnitRoles.yaml` 的 `isAltar` 列（由自研导出器从 `*UnitFunc.txt`
///   的 `Trains=` 键派生：建筑且可训练单位全是英雄），经 [`definition_id`]
///   转 `DefId` 登记；缺列 / 无命中为空集显式中性（ADR 0001 / 0004）。
/// - tier 需求：本机合法导出表**无**「单位 → T2/T3 主城 tier 门槛」真值列
///   （`Units/*UnitFunc.txt` 的 `Requires` / `Requires1` / `Requires2` 是升级
///   ID 列表而非 tier 码；`Units/MiscMetaData.yaml` 只有 `Requires1..8`
///   字段名；`Misc/MechanismValues.yaml` 唯一键 `damage_matrix`），属 ADR 0004
///   合法 `[待核]` 参考缺口。本函数做的是**真值缺列时的显式无门槛中性登记**，
///   不是经典 T2/T3 门槛真值：把每个有真值来源的 DefId 登记为
///   [`TownHallTier::T1`]（无门槛），让 `w3-core` 第 7 项「真值注入态空需求链
///   MUST 显式拒单」门不把参考缺口误判成空链；`required <= tier` 对 T1
///   自然通过。键全部来自运行时本机合法导出表的 `UnitRoles.yaml` `trains` /
///   `builds` 真值列（直接复用 [`build_production_options`] /
///   [`build_build_options`] 的派生结果：经 [`definition_id`] 转 `DefId`、
///   占位哨兵同口径过滤、缺列跳过）以及同类列派生的 `hero_defs` 集合；不按
///   名字 / rawcode 白名单、不冻结编译期常量。
///   `town_hall_defs` 里的主城 DefId 不登记，主城升级链另由
///   `tier_chain_is_registered` 判定，本批 MUST NOT 臆造 T2/T3。`[待核]` 的
///   T2/T3 门槛按 ADR 0004 由本机合法导出表运行时注入覆盖，注入优先、缺列
///   显式中性而不静默降级；缺列 / 空角色表且无英雄类别列时整表为空，合成
///   夹具逐字节不变（ADR 0001 / 0002 / 0004）。
#[allow(clippy::type_complexity)]
fn build_truth_categories(
    defs: &ContentDefinitions,
) -> (
    BTreeSet<DefId>,
    BTreeSet<DefId>,
    BTreeSet<DefId>,
    BTreeMap<DefId, TownHallTier>,
) {
    let mut hero_defs = BTreeSet::new();
    let mut altar_defs = BTreeSet::new();
    let mut town_hall_defs = BTreeSet::new();
    let mut tier_requirements: BTreeMap<DefId, TownHallTier> = BTreeMap::new();
    for unit in &defs.units {
        let id = definition_id(&unit.id);
        let hero_abil_list = unit.hero_abil_list.trim();
        if unit.is_hero
            || (!hero_abil_list.is_empty() && hero_abil_list != "_" && hero_abil_list != "-")
        {
            hero_defs.insert(id);
        }
        // `type` 列是逗号分隔的分类词串，只认分类词标签、不认单位身份。
        if unit
            .unit_type
            .split(',')
            .any(|token| token.trim() == TOWN_HALL_TYPE_TOKEN)
        {
            town_hall_defs.insert(id);
        }
    }
    // 英雄类别列（`isHero` / `heroAbilList`）是同一份运行时导出真值：显式
    // 登记为 T1，避免英雄候选被空链拒单门误判。
    for &id in &hero_defs {
        tier_requirements.insert(id, TownHallTier::T1);
    }
    // 直接复用两张真值表 builder 的派生结果，不另写一份列解析 / 门控：
    // 逗号分隔、逐项 trim、过滤空串 / `_` / `-` 占位、definition_id 转
    // DefId、缺列 / 空表 / 全占位清单跳过，全部与生产 / 建造选项同源。
    for options in build_production_options(defs).values() {
        for &id in options {
            tier_requirements.insert(id, TownHallTier::T1);
        }
    }
    for options in build_build_options(defs).values() {
        for &id in options {
            tier_requirements.insert(id, TownHallTier::T1);
        }
    }
    for row in &defs.unit_roles {
        if row.is_altar {
            altar_defs.insert(definition_id(&row.unit_id));
        }
    }
    (hero_defs, altar_defs, town_hall_defs, tier_requirements)
}

/// 从 `UnitRoles.yaml` 的 `isProducer` / `trains` 列构造「生产者 → 可训练单位」表。
///
/// 真值来源：自研导出器从本机合法导出的 `*UnitFunc.txt` 的 `Trains=` 键派生
/// `trains` 列（逗号分隔的被训练 `unitID` 原值），`isProducer` 标记建筑且该
/// 键非空。键与集合成员一律经 [`definition_id`] FNV-1a 转 `DefId`；逐项
/// `trim` 后过滤空串 / `_` / `-` 占位（与 [`stable_def_id`] 同口径），集合
/// 稳定序由 `BTreeSet` 保证。`builds`（`Builds=` 建造菜单）MUST NOT 进
/// 生产选项，由 [`build_build_options`] 单独接线进 `0xA5` 建造菜单段。
/// 缺列 / 空表 / 全占位行一律跳过（沿用
/// `build_difficulty_bonuses` 的「缺列跳过 / 显式拒绝」纪律），返回空表显式
/// 中性，MUST NOT 伪造编译期「谁能生产谁」（ADR 0001 / 0002 / 0004）。
fn build_production_options(defs: &ContentDefinitions) -> BTreeMap<DefId, BTreeSet<DefId>> {
    let mut out: BTreeMap<DefId, BTreeSet<DefId>> = BTreeMap::new();
    for row in &defs.unit_roles {
        if !row.is_producer || row.trains.is_empty() {
            continue;
        }
        let options: BTreeSet<DefId> = row
            .trains
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty() && *token != "_" && *token != "-")
            .map(definition_id)
            .collect();
        // 全占位清单不登记键：否则 `production_options().contains_key()` 会把
        // 无可训练单位的建筑误判成生产者（静默降级成假真值）。
        if options.is_empty() {
            continue;
        }
        out.insert(definition_id(&row.unit_id), options);
    }
    out
}

/// 从 `UnitRoles.yaml` 的 `builds` 列构造「工人 → 可建造建筑」表。
///
/// 真值来源：自研导出器从本机合法导出的 `*UnitFunc.txt` 的 `Builds=` 键
/// 派生 `builds` 列（逗号分隔的可建造建筑 `unitID` 原值），经 ADR 0004
/// 运行时注入、非空才追加 `0xA5` 定义哈希尾段。键与集合成员一律经
/// [`definition_id`] FNV-1a 转 `DefId`；逐项 `trim` 后过滤空串 / `_` / `-`
/// 占位（与 [`stable_def_id`] 同口径），集合稳定序由 `BTreeSet` 保证。
/// 只登记值非空的行：否则 `build_options().contains_key()` 会把无建造菜单
/// 的工人误判成建造者（显式中性、不静默降级成假真值）。
///
/// `Builds=` 建造菜单与 `Trains=` 训练表 MUST NOT 混用：本表键是工人、
/// 值是可建造建筑，`Place` / `Expand` 建造只查 `can_build`；
/// [`build_production_options`] 键是生产者 / 建筑、值是可训练单位，
/// `Train` 训练只查 `can_produce`（ADR 0001 / 0002 / 0004 / R1.2）。
/// 缺列 / 空表 / 全占位行一律跳过（沿用 `build_difficulty_bonuses` /
/// [`build_production_options`] 的「缺列跳过 / 显式拒绝」纪律），返回空表
/// 显式中性，MUST NOT 静默降级成 0 或伪造编译期「谁能建造谁」。
fn build_build_options(defs: &ContentDefinitions) -> BTreeMap<DefId, BTreeSet<DefId>> {
    let mut out: BTreeMap<DefId, BTreeSet<DefId>> = BTreeMap::new();
    for row in &defs.unit_roles {
        if row.builds.is_empty() {
            continue;
        }
        let options: BTreeSet<DefId> = row
            .builds
            .split(',')
            .map(str::trim)
            .filter(|token| !token.is_empty() && *token != "_" && *token != "-")
            .map(definition_id)
            .collect();
        // 全占位清单不登记键：否则 `build_options().contains_key()` 会把
        // 无可建造建筑的工人误判成建造者（静默降级成假真值）。
        if options.is_empty() {
            continue;
        }
        out.insert(definition_id(&row.unit_id), options);
    }
    out
}

/// 内容层席位码 → 内核 `FactionSlot`；非法码回落到中立。
fn faction_from_code(code: u8) -> FactionSlot {
    match code {
        1 => FactionSlot::First,
        2 => FactionSlot::Second,
        3 => FactionSlot::Third,
        4 => FactionSlot::Fourth,
        _ => FactionSlot::Neutral,
    }
}

/// 内容层族别码 → 内核 `AbilityRace`；非法码回落到非四族。
fn race_from_code(code: u8) -> AbilityRace {
    match code {
        1 => AbilityRace::First,
        2 => AbilityRace::Second,
        3 => AbilityRace::Third,
        4 => AbilityRace::Fourth,
        _ => AbilityRace::NonFaction,
    }
}

/// 内容层分类码 → 内核 `AbilityCategory`；非法码回落到非四族单位技能。
fn category_from_code(code: u8) -> AbilityCategory {
    match code {
        1 => AbilityCategory::HeroBasic,
        2 => AbilityCategory::HeroUltimate,
        3 => AbilityCategory::Unit,
        4 => AbilityCategory::Item,
        5 => AbilityCategory::NeutralHero,
        6 => AbilityCategory::NeutralHeroUltimate,
        7 => AbilityCategory::Creep,
        8 => AbilityCategory::NeutralUnit,
        9 => AbilityCategory::NeutralItem,
        _ => AbilityCategory::NeutralUnit,
    }
}

/// 方案 B：把内容层落位行转成内核冻结技能清单，并保留已注入的技能常量。
///
/// `alias` 经 `definition_id()` FNV-1a 32 派生权威 `DefId`；`behavior_id`
/// 由同一主键加固定前缀稳定派生，不臆造行为原语真值（行为目录接通归
/// 后续 JASS / behavior 批次）。两个不同主键碰撞时显式拒绝，不静默合并
/// 清单条目（ADR 0002）。
fn build_ability_catalog(
    rows: &[AbilityCatalogRow],
    constants: AbilitySystemConstants,
) -> Result<AbilitySystemDefinitions, InjectError> {
    let mut seen: BTreeSet<DefId> = BTreeSet::new();
    let mut entries: Vec<AbilityCatalogEntry> = Vec::with_capacity(rows.len());
    for row in rows {
        let id = definition_id(&row.alias);
        if !seen.insert(id) {
            return Err(InjectError::Definition(CoreDefinitionError::DuplicateId(
                id,
            )));
        }
        entries.push(AbilityCatalogEntry {
            id,
            faction: faction_from_code(row.faction),
            race: race_from_code(row.race),
            hero_slot: row.hero_slot,
            category: category_from_code(row.category),
            levels: row.levels,
            level_req: row.level_req,
            behavior_id: definition_id(&format!("behavior:{}", row.alias)),
        });
    }
    let mut definitions = AbilitySystemDefinitions::synthetic();
    definitions.constants = constants;
    definitions.abilities = AbilityCatalog::from_entries(&entries);
    Ok(definitions)
}

/// 把内容层单位战斗类型码行转换成内核 `DefId -> (攻击类型码, 护甲类型码)`
/// 定义表（R5.3 完整按 DefId，块三十）。
///
/// 非正 / 超 `u32` 值域的主键稳定跳过；类型码钳到单字节值域后由内核
/// `damage_ratio` / `is_flying` / `attack_mode` 各自钳到维度内（7×8），
/// 不在本层臆造维度边界。重复主键按 keep-first 合并（与内容层整表口径
/// 一致）。全部取值为合成原创整数 `[待核]`，不冒充原版字段名 / rawcode /
/// 数值（ADR 0001 / 0004）。缺表时返回空表，`compute_defs_hash` 与内核
/// 默认空表逐字节一致、攻击结算回落稳定 `EntityId` 派生。
/// 块三十四：两套 `DefId` 空间统一解析。String 主键非空时用
/// [`definition_id`] 转成 FNV 权威定义 DefId（与 `defs.items()` /
/// `defs.units()` 同空间）；缺列（空串）回落既有整数 `item_def`，
/// 合成 fixture 逐字节不变（ADR 0001 / 0004）。
fn resolve_def_id(key: &str, fallback: i64) -> DefId {
    if key.is_empty() {
        fallback.clamp(0, u32::MAX as i64) as DefId
    } else {
        definition_id(key)
    }
}

fn build_unit_type_codes(rows: &[UnitCombatTypeRow]) -> BTreeMap<DefId, (u8, u8)> {
    let mut codes = BTreeMap::new();
    for row in rows {
        if row.unit_def <= 0 || row.unit_def > i64::from(u32::MAX) {
            continue;
        }
        let attack = row.attack_type.clamp(0, i64::from(u8::MAX)) as u8;
        let armor = row.armor_type.clamp(0, i64::from(u8::MAX)) as u8;
        let unit_def = row.unit_def as DefId;
        codes.entry(unit_def).or_insert((attack, armor));
    }
    codes
}

/// 把内容层货架清单行转换成内核商店冻结定义（R7.3 整表注入结构）。
///
/// 以合成原创定义为基底，只替换 `shelves` 与由货架行派生的道具登记集合；
/// `constants` 用注入常量段，`shops` / `shop_defs` 按货架行的 `shop_id`
/// 稳定分组派生（坐标 / 交互半径沿用合成基底单店）。全部取值为合成原创
/// 整数 `[待核]`，不冒充原版字段名 / rawcode / 技能名 / 数值（ADR 0001 / 0004）。
/// 块三十七：把真实导出 `ItemData.abilList` 关联的技能效果派生为道具
/// 冻结效果表（R7.6）。`abil_list` 按逗号 / 分号 / 空白拆分技能 String
/// 主键，经 `definition_id` 查 `CoreAbilityDef.effects`；一物品多技能取
/// 首条可解析效果（`item_effects` 单值 `[取舍]`）。效果种类沿用既有
/// `AbilityData` `DataA1..DataI1` 的 `EffectKind::Damage` 映射，WC3 物品
/// 技能的治疗 / 召唤等语义仍 `[待核]`、不臆造、不入库（ADR 0001 / 0004）。
fn build_abil_item_effects(
    content: &ContentDefinitions,
    abilities: &[(DefId, CoreAbilityDef)],
) -> BTreeMap<DefId, EffectDef> {
    let ability_map: BTreeMap<DefId, &CoreAbilityDef> =
        abilities.iter().map(|(id, def)| (*id, def)).collect();
    let mut out = BTreeMap::new();
    for item in &content.items {
        if item.abil_list.trim().is_empty() {
            continue;
        }
        let item_def = definition_id(&item.id);
        for skill in item
            .abil_list
            .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(def) = ability_map.get(&definition_id(skill)) {
                if let Some(effect) = def.effects.first().copied() {
                    out.entry(item_def).or_insert(effect);
                    break;
                }
            }
        }
    }
    out
}

fn build_item_shop_definitions(
    rows: &[ShopShelfRow],
    constants: ItemShopConstants,
) -> ItemShopDefinitions {
    let mut defs = synthetic_item_shop_definitions();
    defs.constants = constants;

    let mut shelves: BTreeMap<u32, ShopShelf> = BTreeMap::new();
    let mut item_categories: BTreeMap<u32, ItemCategory> = BTreeMap::new();
    let mut item_effects: BTreeMap<u32, EffectDef> = BTreeMap::new();
    let mut item_sell_prices: BTreeMap<u32, i64> = BTreeMap::new();
    let mut item_cooldown_groups: BTreeMap<u32, u32> = BTreeMap::new();
    let mut town_portal_items: BTreeSet<u32> = BTreeSet::new();
    let mut tome_bonuses: BTreeMap<u32, TomeBonus> = BTreeMap::new();
    let mut shop_shelf_ids: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();

    for row in rows {
        let shelf_id = row.shelf_id.clamp(0, u32::MAX as i64) as u32;
        // 有 `itemID` String 主键列时统一到 FNV 定义空间，否则回落整数 `itemDef`。
        let item_def = resolve_def_id(&row.item_id, row.item_def);
        let shop_id = row.shop_id.clamp(0, u32::MAX as i64) as u32;
        let category = if row.category == 2 {
            ItemCategory::Permanent
        } else {
            ItemCategory::Consumable
        };
        let effect = EffectDef {
            kind: decode_effect_kind(row.effect_kind.clamp(0, u8::MAX as i64) as u8)
                .unwrap_or(EffectKind::Heal),
            amount: row.effect_amount,
            duration_frames: row.effect_duration.clamp(0, u32::MAX as i64) as u32,
        };
        shelves.insert(
            shelf_id,
            ShopShelf {
                item_def,
                category,
                price: row.price,
                sell_price: row.sell_price,
                stock_max: row.stock_max.clamp(0, u32::MAX as i64) as u32,
                replenish_interval_frames: row.replenish_frames.clamp(0, u32::MAX as i64) as u32,
                unlock_frame: row.unlock_frame.max(0) as u64,
                charges: row.charges.clamp(0, u32::MAX as i64) as u32,
                cooldown_frames: row.cooldown_frames.clamp(0, u32::MAX as i64) as u32,
                cooldown_group: row.cooldown_group.clamp(0, u32::MAX as i64) as u32,
                effect,
                town_portal: row.town_portal,
                usable: row.usable,
                saleable: row.saleable,
            },
        );
        item_categories.insert(item_def, category);
        item_effects.insert(item_def, effect);
        item_sell_prices.insert(item_def, row.sell_price);
        item_cooldown_groups.insert(
            item_def,
            row.cooldown_group.clamp(0, u32::MAX as i64) as u32,
        );
        if row.town_portal {
            town_portal_items.insert(item_def);
        }
        // R6.4 / 块三十二：三列全 0 的货架行不登记属性书，默认中性逐字节不变。
        if row.tome_str != 0 || row.tome_agi != 0 || row.tome_int != 0 {
            tome_bonuses.insert(
                item_def,
                TomeBonus {
                    bonus_str: row.tome_str,
                    bonus_agi: row.tome_agi,
                    bonus_int: row.tome_int,
                },
            );
        }
        shop_shelf_ids.entry(shop_id).or_default().insert(shelf_id);
    }

    let base_shop = defs.shops.values().next().cloned();
    let mut shops: BTreeMap<u32, ShopFixture> = BTreeMap::new();
    let mut shop_defs: BTreeSet<u32> = BTreeSet::new();
    for (&shop_id, shelf_ids) in &shop_shelf_ids {
        if let Some(base) = &base_shop {
            let mut fixture = base.clone();
            fixture.shop = shop_id;
            fixture.shelf_ids = shelf_ids.clone();
            shops.insert(shop_id, fixture);
        }
        shop_defs.insert(shop_id);
    }

    defs.shelves = shelves;
    defs.item_categories = item_categories;
    defs.item_effects = item_effects;
    defs.item_sell_prices = item_sell_prices;
    defs.item_cooldown_groups = item_cooldown_groups;
    defs.town_portal_items = town_portal_items;
    defs.tome_bonuses = tome_bonuses;
    defs.shops = shops;
    defs.shop_defs = shop_defs;
    defs
}

/// 补丁数值 → 有界整数转换辅助（显式 clamp，不静默溢出；缺列回落 fallback）。
fn i64_or(value: Option<i64>, fallback: i64) -> i64 {
    value.unwrap_or(fallback)
}

fn u32_or(value: Option<i64>, fallback: u32) -> u32 {
    value
        .map(|v| v.clamp(0, u32::MAX as i64) as u32)
        .unwrap_or(fallback)
}

fn u64_or(value: Option<i64>, fallback: u64) -> u64 {
    value.map(|v| v.max(0) as u64).unwrap_or(fallback)
}

fn u8_or(value: Option<i64>, fallback: u8) -> u8 {
    value
        .map(|v| v.clamp(0, u8::MAX as i64) as u8)
        .unwrap_or(fallback)
}

/// 布尔码（0=false / 非 0=true）→ 布尔；缺列回落 fallback。
fn bool_or(value: Option<i64>, fallback: bool) -> bool {
    value.map(|v| v != 0).unwrap_or(fallback)
}

/// 把内容层机制数值转换成内核可注入冻结常量。
///
/// `MechanismValues` 的既有字段 + `ConstantsPatch` 的野怪剩余 / 买活木材
/// 字段一并映射；补丁缺列（`None`）一律回落内核 `SYNTHETIC_*` 合成占位
/// 默认值（`[待核]`），故缺 misc 表时 `defs_hash` / `content_hash` 与既有
/// fallback 逐字节一致、既有行为不变（ADR 0001 / 0004）。
fn freeze_mechanisms(m: &MechanismValues) -> (MeleeMechanismsConstants, CreepConstants) {
    let p: &ConstantsPatch = &m.constants;
    let mut damage_matrix = [[100i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT];
    for (row_index, row) in m.damage_matrix.iter().enumerate().take(ATTACK_TYPE_COUNT) {
        for (col_index, &value) in row.iter().enumerate().take(ARMOR_TYPE_COUNT) {
            damage_matrix[row_index][col_index] = value;
        }
    }
    let combat = freeze_combat(m, p);
    let mechanisms = MeleeMechanismsConstants {
        damage_matrix,
        hero_xp_thresholds: m.hero_xp_thresholds.clone(),
        xp_tier_factors: m.xp_tier_factors.clone(),
        buyback: BuybackConstants {
            gold_base: m.buyback_gold_base,
            gold_per_level: m.buyback_gold_per_level,
            gold_cap: m.buyback_gold_cap,
            lumber_base: i64_or(
                p.melee_buyback_lumber_base,
                SYNTHETIC_BUYBACK_CONSTANTS.lumber_base,
            ),
            lumber_per_level: i64_or(
                p.melee_buyback_lumber_per_level,
                SYNTHETIC_BUYBACK_CONSTANTS.lumber_per_level,
            ),
            lumber_cap: i64_or(
                p.melee_buyback_lumber_cap,
                SYNTHETIC_BUYBACK_CONSTANTS.lumber_cap,
            ),
            frames_base: m.buyback_frames_base.clamp(0, u32::MAX as i64) as u32,
            frames_per_level: m.buyback_frames_per_level.clamp(0, u32::MAX as i64) as u32,
            frames_cap: m.buyback_frames_cap.clamp(0, u32::MAX as i64) as u32,
        },
        buyback_hp_percent: m.buyback_hp_percent,
        buyback_mana_percent: m.buyback_mana_percent,
        repurchase_ratio_percent: m.repurchase_ratio_percent,
        repurchase_interact_radius_raw: m.repurchase_interact_radius,
        combat,
        // 房间队伍归属不由导出表给出：注入器保持独立阵营，装配层在
        // 联机入口按房间权威槽位覆盖并冻结进 defs_hash（ADR 0004）。
        player_teams: [0, 0],
    };
    let creep = CreepConstants {
        leash_radius_raw: m.leash_radius,
        return_threshold_raw: m.return_threshold,
        acquisition_range_raw: i64_or(
            p.creep_acquisition_range_raw,
            SYNTHETIC_CREEP_CONSTANTS.acquisition_range_raw,
        ),
        xp_share_radius_raw: m.xp_share_radius,
        day_frames: u32_or(p.creep_day_frames, SYNTHETIC_CREEP_CONSTANTS.day_frames),
        night_frames: u32_or(p.creep_night_frames, SYNTHETIC_CREEP_CONSTANTS.night_frames),
        hero_level_xp_factor: m.hero_level_xp_factor,
        camp_tiers: [
            u8_or(p.creep_camp_tier_0, SYNTHETIC_CREEP_CONSTANTS.camp_tiers[0]),
            u8_or(p.creep_camp_tier_1, SYNTHETIC_CREEP_CONSTANTS.camp_tiers[1]),
            u8_or(p.creep_camp_tier_2, SYNTHETIC_CREEP_CONSTANTS.camp_tiers[2]),
        ],
        random_pool_category: u32_or(
            p.creep_random_pool_category,
            SYNTHETIC_CREEP_CONSTANTS.random_pool_category,
        ),
        item_charges: u32_or(p.creep_item_charges, SYNTHETIC_CREEP_CONSTANTS.item_charges),
        item_cooldown_frames: u32_or(
            p.creep_item_cooldown_frames,
            SYNTHETIC_CREEP_CONSTANTS.item_cooldown_frames,
        ),
        ai_decision_period: u32_or(
            p.creep_ai_decision_period,
            SYNTHETIC_CREEP_CONSTANTS.ai_decision_period,
        ),
    };
    (mechanisms, creep)
}

fn freeze_combat(m: &MechanismValues, p: &ConstantsPatch) -> CombatConstants {
    let mut damage_matrix = [[100i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT];
    for (row_index, row) in m.damage_matrix.iter().enumerate().take(ATTACK_TYPE_COUNT) {
        for (col_index, &value) in row.iter().enumerate().take(ARMOR_TYPE_COUNT) {
            damage_matrix[row_index][col_index] = value;
        }
    }
    // 块二四个已核机制的可注入常量：缺列逐字段回落 `CombatConstants::default()`
    // 中性值（采金 1 / 无维护费 / 无溅射弹射 / 全地面 / 塔不自动索敌），
    // 故无 misc 补丁时既有结算行为逐字节不变（ADR 0001 / 0004）。
    let neutral = CombatConstants::default();
    CombatConstants {
        gather_gold_base: i64_or(p.combat_gather_gold_base, neutral.gather_gold_base),
        upkeep_low_threshold: i64_or(p.combat_upkeep_low_threshold, neutral.upkeep_low_threshold),
        upkeep_high_threshold: i64_or(
            p.combat_upkeep_high_threshold,
            neutral.upkeep_high_threshold,
        ),
        upkeep_low_percent: i64_or(p.combat_upkeep_low_percent, neutral.upkeep_low_percent),
        upkeep_high_percent: i64_or(p.combat_upkeep_high_percent, neutral.upkeep_high_percent),
        attack_modes: [
            AttackMode::from_code(i64_or(p.combat_attack_mode_0, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_1, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_2, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_3, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_4, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_5, 0)),
            AttackMode::from_code(i64_or(p.combat_attack_mode_6, 0)),
        ],
        splash_radius_raw: i64_or(p.combat_splash_radius_raw, neutral.splash_radius_raw),
        splash_falloff_percent: i64_or(
            p.combat_splash_falloff_percent,
            neutral.splash_falloff_percent,
        ),
        bounce_targets: u32_or(p.combat_bounce_targets, neutral.bounce_targets),
        bounce_falloff_percent: i64_or(
            p.combat_bounce_falloff_percent,
            neutral.bounce_falloff_percent,
        ),
        flying_by_attack_type: [
            bool_or(p.combat_flying_0, false),
            bool_or(p.combat_flying_1, false),
            bool_or(p.combat_flying_2, false),
            bool_or(p.combat_flying_3, false),
            bool_or(p.combat_flying_4, false),
            bool_or(p.combat_flying_5, false),
            bool_or(p.combat_flying_6, false),
        ],
        defense_auto_engage: bool_or(p.combat_defense_auto_engage, false),
        defense_acquisition_range_raw: i64_or(
            p.combat_defense_acquisition_range_raw,
            neutral.defense_acquisition_range_raw,
        ),
        hero_auto_level: bool_or(p.combat_hero_auto_level, false),
        hero_level_cap: u32_or(p.combat_hero_level_cap, neutral.hero_level_cap),
        hero_hp_per_level: i64_or(p.combat_hero_hp_per_level, neutral.hero_hp_per_level),
        hero_damage_per_level: i64_or(
            p.combat_hero_damage_per_level,
            neutral.hero_damage_per_level,
        ),
        hero_mana_per_level: i64_or(p.combat_hero_mana_per_level, neutral.hero_mana_per_level),
        hero_str_per_level: i64_or(p.combat_hero_str_per_level, neutral.hero_str_per_level),
        hero_agi_per_level: i64_or(p.combat_hero_agi_per_level, neutral.hero_agi_per_level),
        hero_int_per_level: i64_or(p.combat_hero_int_per_level, neutral.hero_int_per_level),
        hp_per_str: i64_or(p.combat_hp_per_str, neutral.hp_per_str),
        mana_per_int: i64_or(p.combat_mana_per_int, neutral.mana_per_int),
        armor_per_agi: i64_or(p.combat_armor_per_agi, neutral.armor_per_agi),
        armor_reduction_percent_per_point: i64_or(
            p.combat_armor_reduction_percent_per_point,
            neutral.armor_reduction_percent_per_point,
        ),
        build_placement_check: bool_or(p.combat_build_placement_check, false),
        tier_xp_percent: i64_or(p.combat_tier_xp_percent, neutral.tier_xp_percent),
        tier_gold_percent: i64_or(p.combat_tier_gold_percent, neutral.tier_gold_percent),
        creep_sleep_blocks_attacks: bool_or(p.combat_creep_sleep_blocks_attacks, false),
        kill_unit_xp: i64_or(p.combat_kill_unit_xp, neutral.kill_unit_xp),
        gather_lumber_base: i64_or(p.combat_gather_lumber_base, neutral.gather_lumber_base),
        max_parallel_gatherers: i64_or(
            p.combat_max_parallel_gatherers,
            neutral.max_parallel_gatherers,
        ),
        victory_requires_buildings: bool_or(p.combat_victory_requires_buildings, false),
        stealth_blocks_attacks: bool_or(p.combat_stealth_blocks_attacks, false),
        mine_gold_per_settle: i64_or(p.combat_mine_gold_per_settle, neutral.mine_gold_per_settle),
        regen_hp_per_tick: i64_or(p.combat_regen_hp_per_tick, neutral.regen_hp_per_tick),
        corpse_consume_hp: i64_or(p.combat_corpse_consume_hp, neutral.corpse_consume_hp),
        moon_well_auto_restore: bool_or(p.combat_moon_well_auto_restore, false),
        rooted_ancients_block_move: bool_or(p.combat_rooted_ancients_block_move, false),
        sight_blocker_radius_raw: i64_or(
            p.combat_sight_blocker_radius_raw,
            neutral.sight_blocker_radius_raw,
        ),
        xp_settlement_gate: bool_or(p.combat_xp_settlement_gate, false),
        xp_per_hero_tier_factor: bool_or(p.combat_xp_per_hero_tier_factor, false),
        aura_regen_hp_per_tick: i64_or(
            p.combat_aura_regen_hp_per_tick,
            neutral.aura_regen_hp_per_tick,
        ),
        aura_regen_mana_per_tick: i64_or(
            p.combat_aura_regen_mana_per_tick,
            neutral.aura_regen_mana_per_tick,
        ),
        zone_damage_per_tick: i64_or(p.combat_zone_damage_per_tick, neutral.zone_damage_per_tick),
        zone_regen_hp_per_tick: i64_or(
            p.combat_zone_regen_hp_per_tick,
            neutral.zone_regen_hp_per_tick,
        ),
        upkeep_lumber_low_percent: i64_or(
            p.combat_upkeep_lumber_low_percent,
            neutral.upkeep_lumber_low_percent,
        ),
        upkeep_lumber_high_percent: i64_or(
            p.combat_upkeep_lumber_high_percent,
            neutral.upkeep_lumber_high_percent,
        ),
        building_kill_xp_switch: i64_or(
            p.combat_building_kill_xp_switch,
            neutral.building_kill_xp_switch,
        ),
        summon_kill_xp_factor: i64_or(
            p.combat_summon_kill_xp_factor,
            neutral.summon_kill_xp_factor,
        ),
        damage_per_str: i64_or(p.combat_damage_per_str, neutral.damage_per_str),
        tier_drop_unlock_step: i64_or(
            p.combat_tier_drop_unlock_step,
            neutral.tier_drop_unlock_step,
        ),
        upkeep_row_index: i64_or(p.combat_upkeep_row_index, neutral.upkeep_row_index),
        upkeep_row_low: [
            i64_or(p.combat_upkeep_row_0_low, neutral.upkeep_row_low[0]),
            i64_or(p.combat_upkeep_row_1_low, neutral.upkeep_row_low[1]),
            i64_or(p.combat_upkeep_row_2_low, neutral.upkeep_row_low[2]),
        ],
        upkeep_row_high: [
            i64_or(p.combat_upkeep_row_0_high, neutral.upkeep_row_high[0]),
            i64_or(p.combat_upkeep_row_1_high, neutral.upkeep_row_high[1]),
            i64_or(p.combat_upkeep_row_2_high, neutral.upkeep_row_high[2]),
        ],
        gold_mine_initial: i64_or(p.combat_gold_mine_initial, neutral.gold_mine_initial),
        gold_mine_max_workers: i64_or(
            p.combat_gold_mine_max_workers,
            neutral.gold_mine_max_workers,
        ),
        gold_mine_per_tick: i64_or(p.combat_gold_mine_per_tick, neutral.gold_mine_per_tick),
        chain_bounce_damage_per_tick: i64_or(
            p.combat_chain_bounce_damage_per_tick,
            neutral.chain_bounce_damage_per_tick,
        ),
        point_target_damage_per_tick: i64_or(
            p.combat_point_target_damage_per_tick,
            neutral.point_target_damage_per_tick,
        ),
        point_target_radius_raw: i64_or(
            p.combat_point_target_radius_raw,
            neutral.point_target_radius_raw,
        ),
        transform_damage_per_state_code: i64_or(
            p.combat_transform_damage_per_state_code,
            neutral.transform_damage_per_state_code,
        ),
        transform_regen_hp_per_state_code: i64_or(
            p.combat_transform_regen_hp_per_state_code,
            neutral.transform_regen_hp_per_state_code,
        ),
        passive_proc_damage_per_tick: i64_or(
            p.combat_passive_proc_damage_per_tick,
            neutral.passive_proc_damage_per_tick,
        ),
        passive_proc_random_regen_hp_per_tick: i64_or(
            p.combat_passive_proc_random_regen_hp_per_tick,
            neutral.passive_proc_random_regen_hp_per_tick,
        ),
        buff_category_damage_per_tick: i64_or(
            p.combat_buff_category_damage_per_tick,
            neutral.buff_category_damage_per_tick,
        ),
        buff_category_regen_hp_per_tick: i64_or(
            p.combat_buff_category_regen_hp_per_tick,
            neutral.buff_category_regen_hp_per_tick,
        ),
        moon_well_charges: i64_or(p.combat_moon_well_charges, neutral.moon_well_charges),
        base_attack_interval_frames: i64_or(
            p.combat_base_attack_interval_frames,
            i64::from(neutral.base_attack_interval_frames),
        )
        .clamp(0, u32::MAX as i64) as u32,
        agi_attack_speed_percent_per_point: i64_or(
            p.combat_agi_attack_speed_percent_per_point,
            neutral.agi_attack_speed_percent_per_point,
        ),
    }
}

/// 把内容层全量常量补丁转换成内核 5 段冻结常量（复活 / 主城 / 族特色 /
/// 技能系统 / 商店道具）。
///
/// 逐字段 `unwrap_or(SYNTHETIC_*.field)`：缺列（`None`）保持合成占位默认，
/// 有注入值则覆盖。`with_injected_constants` 只替换常量、保留合成清单 /
/// 类别集合，故注入后 `content_hash()` 如实变化而清单语义不变。
#[allow(clippy::type_complexity)]
fn freeze_constants(
    m: &MechanismValues,
) -> (
    ReviveConstants,
    TownHallConstants,
    FactionMechanicsConstants,
    AbilitySystemConstants,
    ItemShopConstants,
) {
    let p: &ConstantsPatch = &m.constants;
    let r = SYNTHETIC_REVIVE_CONSTANTS;
    let revive = ReviveConstants {
        gold_base: i64_or(p.revive_gold_base, r.gold_base),
        gold_per_level: i64_or(p.revive_gold_per_level, r.gold_per_level),
        gold_cap: i64_or(p.revive_gold_cap, r.gold_cap),
        lumber_base: i64_or(p.revive_lumber_base, r.lumber_base),
        lumber_per_level: i64_or(p.revive_lumber_per_level, r.lumber_per_level),
        lumber_cap: i64_or(p.revive_lumber_cap, r.lumber_cap),
        food_cost: i64_or(p.revive_food_cost, r.food_cost),
        frames_base: u32_or(p.revive_frames_base, r.frames_base),
        frames_per_level: u32_or(p.revive_frames_per_level, r.frames_per_level),
        frames_cap: u32_or(p.revive_frames_cap, r.frames_cap),
        hp_restore_percent: i64_or(p.revive_hp_restore_percent, r.hp_restore_percent),
        mana_restore_percent: i64_or(p.revive_mana_restore_percent, r.mana_restore_percent),
    };
    let t = SYNTHETIC_TOWN_HALL_CONSTANTS;
    let town_hall = TownHallConstants {
        tier2_gold: i64_or(p.town_hall_tier2_gold, t.tier2_gold),
        tier2_lumber: i64_or(p.town_hall_tier2_lumber, t.tier2_lumber),
        price_delta_gold: i64_or(p.town_hall_price_delta_gold, t.price_delta_gold),
        price_delta_lumber: i64_or(p.town_hall_price_delta_lumber, t.price_delta_lumber),
        frames: u32_or(p.town_hall_frames, t.frames),
    };
    let f = SYNTHETIC_FACTION_MECHANICS;
    let faction_mechanics = FactionMechanicsConstants {
        day_frames: u32_or(p.faction_day_frames, f.day_frames),
        night_frames: u32_or(p.faction_night_frames, f.night_frames),
        blight_expansion_frames: u32_or(
            p.faction_blight_expansion_frames,
            f.blight_expansion_frames,
        ),
        corpse_decay_frames: u32_or(p.faction_corpse_decay_frames, f.corpse_decay_frames),
        blight_regen_per_frame: i64_or(p.faction_blight_regen_per_frame, f.blight_regen_per_frame),
        moon_well_restore: i64_or(p.faction_moon_well_restore, f.moon_well_restore),
        entangle_mine_interval: u32_or(p.faction_entangle_mine_interval, f.entangle_mine_interval),
        haunted_mine_interval: u32_or(p.faction_haunted_mine_interval, f.haunted_mine_interval),
        stealth_detect_radius: i64_or(p.faction_stealth_detect_radius, f.stealth_detect_radius),
        opening_phase_offset_frames: u32_or(
            p.faction_opening_phase_offset_frames,
            f.opening_phase_offset_frames,
        ),
    };
    let a = SYNTHETIC_ABILITY_SYSTEM_CONSTANTS;
    let ability_system = AbilitySystemConstants {
        zone_frames: u32_or(p.ability_zone_frames, a.zone_frames),
        summon_frames: u32_or(p.ability_summon_frames, a.summon_frames),
        summon_hp: i64_or(p.ability_summon_hp, a.summon_hp),
        aura_radius_raw: i64_or(p.ability_aura_radius_raw, a.aura_radius_raw),
        proc_modulus: u64_or(p.ability_proc_modulus, a.proc_modulus),
        transform_frames: u32_or(p.ability_transform_frames, a.transform_frames),
        chain_bounces: u32_or(p.ability_chain_bounces, a.chain_bounces),
        chain_damage: i64_or(p.ability_chain_damage, a.chain_damage),
        point_radius_raw: i64_or(p.ability_point_radius_raw, a.point_radius_raw),
        rng_mix_salt: u64_or(p.ability_rng_mix_salt, a.rng_mix_salt),
    };
    let s = SYNTHETIC_ITEM_SHOP_CONSTANTS;
    let item_shop = ItemShopConstants {
        bag_slots: u8_or(p.item_shop_bag_slots, s.bag_slots),
        pickup_radius_raw: i64_or(p.item_shop_pickup_radius_raw, s.pickup_radius_raw),
        shop_interact_radius_raw: i64_or(
            p.item_shop_shop_interact_radius_raw,
            s.shop_interact_radius_raw,
        ),
        sell_ratio_percent: i64_or(p.item_shop_sell_ratio_percent, s.sell_ratio_percent),
        default_charges: u32_or(p.item_shop_default_charges, s.default_charges),
        default_cooldown_frames: u32_or(
            p.item_shop_default_cooldown_frames,
            s.default_cooldown_frames,
        ),
        town_portal_cast_frames: u32_or(
            p.item_shop_town_portal_cast_frames,
            s.town_portal_cast_frames,
        ),
        town_portal_max_uses: u32_or(p.item_shop_town_portal_max_uses, s.town_portal_max_uses),
        town_portal_charge_cost: u32_or(
            p.item_shop_town_portal_charge_cost,
            s.town_portal_charge_cost,
        ),
        default_stock_max: u32_or(p.item_shop_default_stock_max, s.default_stock_max),
        default_replenish_interval_frames: u32_or(
            p.item_shop_default_replenish_interval_frames,
            s.default_replenish_interval_frames,
        ),
        town_hall_class: u32_or(p.item_shop_town_hall_class, s.town_hall_class),
        shop_class: u32_or(p.item_shop_shop_class, s.shop_class),
    };
    (
        revive,
        town_hall,
        faction_mechanics,
        ability_system,
        item_shop,
    )
}

/// 把内容层 SLK `race` 列与可选角色表映射成内核四族角色 / 中立建筑类别。
///
/// **零真值硬编码**（ADR 0001）：代码只含列名映射逻辑，不含任何具体族名 /
/// 单位名 / 四字符 rawcode 字符串。
/// - 四族席位：收集所有 `race` 列的不同非空值到 `BTreeSet`（字典序稳定），
///   按序映射到 `FactionSlot::ALL[0..4]`，第 5+ 归 `FactionSlot::Neutral`。
/// - `is_building`：由注入 `spd` 定点列 `== 0` 判定（非名字白名单，R1.2）。
/// - `requires_blight` / `uprootable` / `is_worker` / 中立建筑类别：取可选
///   `Misc/UnitRoles.yaml` 表；缺表 / 缺行取显式默认（false / 类别码 0），
///   该 fallback **非真值**、只保证无本机数据时既有行为不变（ADR 0001 / 0004）。
///
/// 全部经 `compute_defs_hash` 进 `defs_hash` / `content_hash`，联机两端
/// 定义不一致由既有内容身份校验显式拒绝、不静默降级。
fn freeze_faction_roles(
    defs: &ContentDefinitions,
) -> (
    BTreeMap<DefId, FactionUnitRole>,
    BTreeMap<DefId, NeutralBuildingKind>,
    BTreeMap<u32, NeutralBuildingInstance>,
) {
    // 不同 race 值按字典序 → 四席位（数据驱动、无族名常量）。
    let mut races: BTreeSet<String> = BTreeSet::new();
    for unit in &defs.units {
        if !unit.race.is_empty() {
            races.insert(unit.race.clone());
        }
    }
    let mut slot_by_race: BTreeMap<String, FactionSlot> = BTreeMap::new();
    for (index, race) in races.iter().enumerate() {
        let slot = FactionSlot::ALL
            .get(index)
            .copied()
            .unwrap_or(FactionSlot::Neutral);
        slot_by_race.insert(race.clone(), slot);
    }

    // 可选角色表按 unit_id → 行（内容层已按 id 升序、keep-first 去重）。
    let mut role_rows: BTreeMap<String, &UnitRoleRow> = BTreeMap::new();
    for row in &defs.unit_roles {
        role_rows.insert(row.unit_id.clone(), row);
    }

    let mut roles: BTreeMap<DefId, FactionUnitRole> = BTreeMap::new();
    let mut categories: BTreeMap<DefId, NeutralBuildingKind> = BTreeMap::new();
    for unit in &defs.units {
        let id = definition_id(&unit.id);
        let slot = slot_by_race
            .get(unit.race.as_str())
            .copied()
            .unwrap_or(FactionSlot::Neutral);
        let row = role_rows.get(unit.id.as_str()).copied();
        roles.insert(
            id,
            FactionUnitRole {
                slot,
                // 建筑可移动性由注入的定点速度列决定（speed == 0 即建筑），
                // MUST NOT 用建筑名 / DefId 白名单（R1.2 / R1.4）。
                is_building: unit.speed == 0,
                requires_blight: row.is_some_and(|r| r.requires_blight),
                uprootable: row.is_some_and(|r| r.uprootable),
                is_worker: row.is_some_and(|r| r.is_worker),
                is_undead: row.is_some_and(|r| r.is_undead),
            },
        );
        if let Some(kind) =
            row.and_then(|r| NeutralBuildingKind::from_code(u8::try_from(r.category).unwrap_or(0)))
        {
            categories.insert(id, kind);
        }
    }

    // 中立建筑实例段：每个「类别码非 0」的角色行 → 一个实例（数据驱动、
    // 零真值硬编码）。坐标 / 产出单位 / 服务量均来自可选本机导出表；
    // 缺列取显式合成 fallback（注释明写非真值，ADR 0001 / 0004）。
    let mut instances: BTreeMap<u32, NeutralBuildingInstance> = BTreeMap::new();
    for (row_index, role) in defs.unit_roles.iter().enumerate() {
        if role.category <= 0 {
            continue;
        }
        let index = u32::try_from(role.instance).unwrap_or(0);
        let index = if index > 0 {
            index
        } else {
            u32::try_from(row_index)
                .unwrap_or(u32::MAX)
                .saturating_add(1)
        };
        let def_id = definition_id(&role.unit_id);
        let provided_unit_def = if role.provided_unit_id.is_empty() {
            // 缺列 fallback：用建筑自身定义（非真值、不改变既有行为）。
            def_id
        } else {
            definition_id(&role.provided_unit_id)
        };
        instances.insert(
            index,
            NeutralBuildingInstance {
                def_id,
                provided_unit_def,
                service_amount: role.service_amount,
                x: role.x,
                y: role.y,
            },
        );
    }
    (roles, categories, instances)
}

/// 从本机导出目录加载真实 SLK 表并转成内容层冻结定义。
///
/// 只读：不写仓库、不打印任何导出真值；文件缺失视为该类空定义集。路径由
/// 调用方在运行时提供（来自 gitignored `config.toml` 或环境变量），绝不入库
/// （ADR 0001）。真实导出表优先于旧版规范化合成表；机制数值表为可选扩展点。
/// 可选加载 `Units/UnitMetaData.yaml` 并解析成元数据字段映射（合并层输入）。
///
/// 缺文件返回 `None`（中性，不令 16 张必需表加载失败）；读取 / 解析失败
/// 显式上报英文错误。元数据只作字段 ID → 可读名的合并视图，不进
/// `content_hash` / `defs_hash` / 快照（ADR 0002）。
pub fn load_unit_metadata(dir: &Path) -> Result<Option<MetaData>, String> {
    let path = dir.join("Units/UnitMetaData.yaml");
    if !path.exists() {
        return Ok(None);
    }
    let table = load_table(&path)
        .map_err(|error| format!("load_table failed for {}: {error}", path.display()))?;
    MetaData::from_table(&table)
        .map(Some)
        .map_err(|error| format!("metadata parse failed: {error}"))
}

pub fn load_export_definitions(dir: &Path) -> Result<ContentDefinitions, String> {
    /// 块三十八：必需导出表缺失 / 解析失败 MUST 显式报错，
    /// 不再静默回退合成默认假装数据齐全（错误信息只含相对路径）。
    fn required(dir: &Path, relative: &str) -> Result<SlkTable, String> {
        let path = dir.join(relative);
        if !path.exists() {
            return Err(format!("missing required export table: {relative}"));
        }
        load_table(&path)
            .map_err(|error| format!("load_table failed for {}: {error}", path.display()))
    }
    fn optional(dir: &Path, relative: &str) -> Result<Option<SlkTable>, String> {
        let path = dir.join(relative);
        if !path.exists() {
            return Ok(None);
        }
        load_table(&path)
            .map(Some)
            .map_err(|error| format!("load_table failed for {}: {error}", path.display()))
    }

    // 真实导出表（四类实体 + 机制扩展点，主键列名由内容层 join 处理）。
    let unit_data = required(dir, "Units/UnitData.yaml")?;
    let unit_balance = required(dir, "Units/UnitBalance.yaml")?;
    let unit_weapons = required(dir, "Units/UnitWeapons.yaml")?;
    let unit_abilities = required(dir, "Units/UnitAbilities.yaml")?;
    let ability_data = required(dir, "Units/AbilityData.yaml")?;
    let item_data = required(dir, "Units/ItemData.yaml")?;
    let upgrade_data = required(dir, "Units/UpgradeData.yaml")?;
    let ability_buff = required(dir, "Units/AbilityBuffData.yaml")?;
    let misc = required(dir, "Misc/MechanismValues.yaml")?;
    // 可选单位角色映射表（列名为内容层自定义键、类别码是合成枚举码，
    // 非导出真值字段；缺表时四族仍按 race 稳定映射、中立类别为空）。
    let unit_roles = required(dir, "Misc/UnitRoles.yaml")?;
    // 可选商店货架清单表（列名为内容层自定义键、非导出真值字段名，R7.3；
    // 缺表时货架清单为空、app 层不注入 `with_item_shop`、既有行为逐字节不变）。
    let shop_shelves = required(dir, "Misc/ShopShelves.yaml")?;
    // 可选单位战斗类型码表（R5.3，列名为内容层自定义键、非导出真值字段名）；
    // 缺表时类型码表为空、app 层 `with_unit_type_codes` 传空表，攻击结算
    // 回落稳定 `EntityId` 派生、既有行为逐字节不变。
    let unit_combat_types = required(dir, "Misc/UnitCombatTypes.yaml")?;
    // C10 可选元数据表：`useSpecific` 字段语义输入；缺表时槽位规格为空、
    // app 层不注入、条件逻辑不激活（ADR 0001 路径 A / ADR 0004）。
    let ability_meta = optional(dir, "Units/AbilityMetaData.yaml")?;
    // 可选可破坏物数据表：`targType` 分类词驱动采木资源点类别、`HP` 作
    // 资源点生命真值；缺表 / 空表为空向量、显式中性回落，身份由内核
    // `0xA3` 尾段承载（ADR 0001 / 0004）。
    let destructibles = optional(dir, "Units/DestructableData.yaml")?;
    // 旧版规范化合成表（兼容既有 defs-dir 夹具）。
    let units = optional(dir, "units.yaml")?;
    let abilities = optional(dir, "abilities.yaml")?;
    let items = optional(dir, "items.yaml")?;
    let upgrades = optional(dir, "upgrades.yaml")?;

    let tables = DefinitionTables {
        units: units.as_ref(),
        abilities: abilities.as_ref(),
        items: items.as_ref(),
        upgrades: upgrades.as_ref(),
        unit_data: Some(&unit_data),
        unit_balance: Some(&unit_balance),
        unit_weapons: Some(&unit_weapons),
        unit_abilities: Some(&unit_abilities),
        ability_data: Some(&ability_data),
        item_data: Some(&item_data),
        upgrade_data: Some(&upgrade_data),
        ability_buff: Some(&ability_buff),
        misc: Some(&misc),
        unit_roles: Some(&unit_roles),
        shop_shelves: Some(&shop_shelves),
        unit_combat_types: Some(&unit_combat_types),
        ability_meta: ability_meta.as_ref(),
        destructibles: destructibles.as_ref(),
    };
    from_slk_tables(&tables).map_err(|error| format!("from_slk_tables failed: {error}"))
}

/// 注入结果：冻结世界、其内容身份、稳定顺序的出生命令与冻结内核定义。
pub struct Injection {
    pub world: StaticWorld,
    /// 取 `world.identity()`；注入定义后取 [`combine_content_hash`] 的结果。
    /// 作为对局 `content_hash` 与恢复校验依据。
    pub content_hash: u64,
    /// 稳定顺序的出生命令；静态摆放已由派生登记段覆盖时为空（p26 / D1）。
    pub spawn_commands: Vec<Command>,
    /// SLK 派生、经 app 层冻结的内核定义（含运行时静态摆放登记段）；
    /// 未注入定义时为空集。
    pub definitions: CoreDefinitions,
}

fn owner_to_player(owner: i64) -> u8 {
    owner.clamp(0, u8::MAX as i64) as u8
}

/// 把一张已解析的地图转成可注入的冻结数据。
///
/// - `cell_size` 由 `tileSize` 冻结（缺失取 128），`origin` 由 `centerOffset`
///   冻结（缺失取 0,0）；单位世界坐标原样 1:1 冻结，不平移。
/// - 格子数取 `tilepoint - 1`；每格高度取对应瓦片左上角顶点。
/// - 非正 `tileSize` 在冻结边界显式拒绝，避免 `world_to_cell` 与
///   `cell_center` 的格距口径不自洽。
/// - P2 竖切**不读 `pathing.yaml`（WPM）**：静态阻挡保持全可走，动态阻挡
///   由帧命令增删（见 `design.md` 的 Open Questions 结论）。
/// - 未注入 SLK 定义时 `definitions` 为空集、`content_hash` 为地图身份。
pub fn inject_map(map: &ParsedMap) -> Result<Injection, InjectError> {
    let heightfield = &map.heightfield;
    heightfield.validate().map_err(InjectError::Heightfield)?;

    let width = heightfield.tilepoint_width.saturating_sub(1).max(1) as u32;
    let height = heightfield.tilepoint_height.saturating_sub(1).max(1) as u32;
    let cell_size = world_fixed(heightfield.tile_size.unwrap_or(DEFAULT_TILE_SIZE))?;
    if cell_size.raw() <= 0 {
        return Err(InjectError::InvalidCellSize);
    }
    let origin = match heightfield.center_offset {
        Some(offset) => (world_fixed(offset.x)?, world_fixed(offset.y)?),
        None => (SimFixed::ZERO, SimFixed::ZERO),
    };

    let cells = (width as usize).saturating_mul(height as usize);
    let mut heights = Vec::with_capacity(cells);
    let mut blocked = Vec::with_capacity(cells);
    for y in 0..height as usize {
        for x in 0..width as usize {
            let vertex = heightfield.height_at(x, y).unwrap_or(0.0);
            heights.push(world_fixed(vertex)?);
            blocked.push(false);
        }
    }

    let world = StaticWorld::new(width, height, cell_size, origin, blocked, heights);
    let content_hash = world.identity();

    let spawn_commands = map
        .units
        .iter()
        .enumerate()
        .map(|(index, unit)| {
            let x = world_fixed(unit.position.x)?;
            let y = world_fixed(unit.position.y)?;
            // 导出摆放角度（弧度）→ 权威离散角：f64 只作冻结输入，
            // 转换结果进命令面整数，不新增浮点到权威状态的路径（ADR 0004）。
            let facing = discrete_facing(unit.angle)?;
            Ok(Command::new(
                Frame::new(0),
                owner_to_player(unit.owner),
                (index + 1) as u32,
                CommandKind::Spawn {
                    x,
                    y,
                    hp: 100,
                    speed: SimFixed::from_int(3).expect("bounded spawn speed"),
                    attack_damage: 10,
                    attack_range: SimFixed::from_int(10).expect("bounded spawn range"),
                    unit_def: 0,
                    facing,
                },
            ))
        })
        .collect::<Result<Vec<Command>, InjectError>>()?;

    Ok(Injection {
        world,
        content_hash,
        spawn_commands,
        definitions: CoreDefinitions::empty(),
    })
}

/// 登记单条静态摆放：`f64` 导出坐标只在 [`world_fixed`] 冻结边界出现，
/// 格坐标由 `StaticWorld::world_to_cell` 整数换算；缺冻结单位定义 / 非正
/// 生命时只记录首个失败原因、不静默放行（口径与既有 `map.units` 段一致）。
fn register_static_placement(
    table: &mut BTreeMap<u32, StaticPlacement>,
    failure: &mut Option<InjectError>,
    world: &StaticWorld,
    defs: &CoreDefinitions,
    index: u32,
    def_id: DefId,
    owner: i64,
    x: f64,
    y: f64,
) -> Result<(), InjectError> {
    let Some(def) = defs.units().get(&def_id).copied() else {
        if failure.is_none() {
            *failure = Some(InjectError::StaticPlacementUnknownDef { index, def_id });
        }
        return Ok(());
    };
    if def.hp <= 0 {
        if failure.is_none() {
            *failure = Some(InjectError::StaticPlacementInvalidHp {
                index,
                def_id,
                hp: def.hp,
            });
        }
        return Ok(());
    }
    let cell = world.world_to_cell(world_fixed(x)?, world_fixed(y)?);
    table.insert(
        index,
        StaticPlacement {
            def_id,
            owner: owner_to_player(owner),
            cell_x: cell.x,
            cell_y: cell.y,
        },
    );
    Ok(())
}

/// 把本机合法导出地图的静态摆放转成纯整数登记段（p26 / D1）。
///
/// - `def_id` 复用 [`definition_id`] 把 `typeId` String 主键映射到 FNV 权威
///   定义空间（与 [`freeze_definitions`] 同口径）；MUST NOT 静默用
///   `unit_def: 0` 冒充，内核派生遇未知 `def_id` 会显式 panic。
/// - `owner` 与 [`inject_map`] 的 [`owner_to_player`] 同源。
/// - 格坐标由已冻结 Q47.16 世界坐标经 `StaticWorld::world_to_cell` 换算，
///   `f64` 只作 [`freeze_f64`] 的冻结输入、不进登记段 / 哈希 / 快照。
/// - 索引按 `map.units` 稳定枚举顺序，起始点标记只作元数据、不登记。
/// - 采木类别（`ai-harvest-lumber`）：`map.doodads` 中 `id` 命中冻结定义层
///   资源点类别的条目另起一段登记，索引 = `map.units.len() + position`，
///   `owner` 用 [`NEUTRAL_PASSIVE_OWNER`] 中立被动席位约定；类别由导出
///   `targType` 分类词驱动、不按 fourcc / 名字白名单（R1.2 / R1.5）。
///   类别表为空时 doodads 段完全不参与登记 / 内容身份（显式中性）。
///
/// 至少一条摆放可解析时，任何缺定义 / 非正生命 MUST 显式失败；一条都不可
/// 解析时返回空表（无本机定义覆盖，沿用默认空表「派生不产生实体、既有
/// 行为逐字节不变」的语义），不静默丢弃半张登记表。
fn build_static_placements(
    map: &ParsedMap,
    world: &StaticWorld,
    defs: &CoreDefinitions,
) -> Result<BTreeMap<u32, StaticPlacement>, InjectError> {
    let mut table = BTreeMap::new();
    let mut failure: Option<InjectError> = None;
    for (position, unit) in map.units.iter().enumerate() {
        if unit.type_id == START_LOCATION_METADATA_ID {
            continue;
        }
        register_static_placement(
            &mut table,
            &mut failure,
            world,
            defs,
            position as u32,
            definition_id(&unit.type_id),
            unit.owner,
            unit.position.x,
            unit.position.y,
        )?;
    }
    let unit_count = map.units.len() as u32;
    for (position, doodad) in map.doodads.iter().enumerate() {
        let def_id = definition_id(&doodad.id);
        if !defs.is_lumber_resource(def_id) {
            continue;
        }
        register_static_placement(
            &mut table,
            &mut failure,
            world,
            defs,
            unit_count.saturating_add(position as u32),
            def_id,
            NEUTRAL_PASSIVE_OWNER,
            doodad.position.x,
            doodad.position.y,
        )?;
    }
    if !table.is_empty() {
        if let Some(error) = failure {
            return Err(error);
        }
    }
    Ok(table)
}

/// 在 [`inject_map`] 基础上把 SLK 派生的冻结定义与静态摆放登记注入对局配置。
///
/// 内容身份由「静态地图身份 + 内核定义内容哈希」组合而成，与
/// `Snapshot.defs_hash` 一起构成恢复校验的双重锚点；登记段进
/// `core_defs.content_hash()` 后同时改变 `injection.content_hash` 与快照
/// `defs_hash`，两端同一份导出数据即一致（p26 / D1 同源内容身份）。
pub fn inject_map_with_definitions(
    map: &ParsedMap,
    defs: &ContentDefinitions,
) -> Result<Injection, InjectError> {
    let mut injection = inject_map(map)?;
    let mut core_defs = freeze_definitions(defs)?;
    let placements = build_static_placements(map, &injection.world, &core_defs)?;
    if !placements.is_empty() {
        // 登记段只在运行时由本机合法导出数据构造；内核创建对局时按同一
        // 冻结身份派生静态摆放，装配层 MUST NOT 再产出 `Spawn`。
        core_defs = core_defs.with_static_placements(placements);
        injection.spawn_commands.clear();
    }
    injection.content_hash = combine_content_hash(injection.content_hash, core_defs.content_hash());
    injection.definitions = core_defs;
    Ok(injection)
}

/// 用注入结果创建对局；静态摆放由冻结定义派生，空登记段沿用出生命令。
///
/// 冻结定义（含 SLK 派生）经 `create_with_definitions` 注入；定义为空集时
/// 与旧行为一致。p26 / D1：登记段非空即代表内核已在创建路径派生静态摆放，
/// 本地单机夹具 MUST NOT 再提交同一份 `spawn_commands`，避免「派生 +
/// `Spawn`」双份创建；登记段为空时（无本机定义覆盖）既有出生命令提交
/// 逐字节不变。
pub fn create_match(injection: &Injection, seed: u64) -> RtsMatch {
    let config = MatchConfig {
        seed,
        logic_fps: 30,
        content_hash: injection.content_hash,
    };
    let mut sim = RtsMatch::create_with_definitions(
        config,
        injection.world.clone(),
        injection.definitions.clone(),
    );
    if injection.definitions.static_placements().is_empty() {
        for command in &injection.spawn_commands {
            sim.submit_command(*command)
                .expect("validated spawn command");
        }
    }
    sim
}
