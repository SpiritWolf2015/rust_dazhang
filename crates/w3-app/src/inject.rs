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

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

use w3_content::{
    DefinitionTables, FrozenDefinitions as ContentDefinitions, HeightfieldError, MechanismValues,
    ParsedMap, SlkTable, UnitRoleRow, from_slk_tables, load_table,
};
use w3_core::{
    ARMOR_TYPE_COUNT, ATTACK_TYPE_COUNT, AbilityDef as CoreAbilityDef, BuybackConstants, Command,
    CommandKind, CreepConstants, DefId, DefinitionError as CoreDefinitionError, EffectDef,
    EffectKind, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions as CoreDefinitions,
    ItemDef as CoreItemDef, MatchConfig, MeleeMechanismsConstants, NeutralBuildingInstance,
    NeutralBuildingKind, RtsMatch, SCALE, SYNTHETIC_BUYBACK_CONSTANTS, SYNTHETIC_CREEP_CONSTANTS,
    SimFixed, StaticWorld, UnitDef as CoreUnitDef, UpgradeDef as CoreUpgradeDef,
};

use crate::freeze::{FrozenError, freeze_f64};

/// 上游 `MAP_DATA.md` 给出的 `tileSize` 默认值（缺失时使用）。
const DEFAULT_TILE_SIZE: f64 = 128.0;

/// 技能效果列（`DataA1..`）缺席时的最小回落伤害值。
///
/// 这是唯一保留的显式常量，且只用于「合成 fixture 没有技能效果列」时让
/// 既有夹具仍可结算；真实导出注入时 `effects` 一律由 `DataA1..` 组合生成，
/// 该常量不参与（不冒充真值、不覆盖注入值）。
const FALLBACK_ABILITY_DAMAGE: i64 = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InjectError {
    Frozen(FrozenError),
    Heightfield(HeightfieldError),
    /// 冻结定义转换失败（目前仅 `String` ID 编码碰撞导致的重复 ID）。
    Definition(CoreDefinitionError),
    InvalidCellSize,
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
pub fn freeze_definitions(defs: &ContentDefinitions) -> Result<CoreDefinitions, InjectError> {
    let units: Vec<(DefId, CoreUnitDef)> = defs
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
    let (mechanisms, creep) = freeze_mechanisms(&defs.mechanisms);
    CoreDefinitions::new(units, abilities, items, upgrades)
        .map_err(InjectError::Definition)
        // 机制数值注入优先；未注入（缺 misc 表）时 `MechanismValues::default()`
        // 与内核 `MeleeMechanismsConstants::default()` / `SYNTHETIC_CREEP_CONSTANTS`
        // 的 `[待核]` 合成占位 fallback 同值，不改变既有行为。
        .map(|core| {
            // 四族角色 / 8 类中立建筑类别：从真实 SLK `race` / `spd` 列与
            // 可选本机角色表注入（零真值硬编码，ADR 0001）。缺表时四族
            // 仍按 race 稳定映射、角色标志取显式 false、类别为空（fallback
            // 非真值、注释见 freeze_faction_roles）。
            let (roles, categories, instances) = freeze_faction_roles(defs);
            core.with_melee_mechanisms(mechanisms)
                .with_creep_camps(creep, BTreeMap::new(), BTreeMap::new(), BTreeMap::new())
                .with_faction_unit_roles(roles)
                .with_neutral_buildings(categories)
                .with_neutral_building_instances(instances)
        })
}

/// 把内容层机制数值转换成内核可注入冻结常量。
///
/// 矩阵 / 阈值 / 分档表按固定维度补中性默认值（不臆造语义）；买活木材段与
/// 野怪其余常量沿用内核 `SYNTHETIC_*` 合成占位默认值（非真值、仅 fallback）。
fn freeze_mechanisms(m: &MechanismValues) -> (MeleeMechanismsConstants, CreepConstants) {
    let mut damage_matrix = [[100i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT];
    for (row_index, row) in m.damage_matrix.iter().enumerate().take(ATTACK_TYPE_COUNT) {
        for (col_index, &value) in row.iter().enumerate().take(ARMOR_TYPE_COUNT) {
            damage_matrix[row_index][col_index] = value;
        }
    }
    let mechanisms = MeleeMechanismsConstants {
        damage_matrix,
        hero_xp_thresholds: m.hero_xp_thresholds.clone(),
        xp_tier_factors: m.xp_tier_factors.clone(),
        buyback: BuybackConstants {
            gold_base: m.buyback_gold_base,
            gold_per_level: m.buyback_gold_per_level,
            gold_cap: m.buyback_gold_cap,
            frames_base: m.buyback_frames_base.clamp(0, u32::MAX as i64) as u32,
            frames_per_level: m.buyback_frames_per_level.clamp(0, u32::MAX as i64) as u32,
            frames_cap: m.buyback_frames_cap.clamp(0, u32::MAX as i64) as u32,
            ..SYNTHETIC_BUYBACK_CONSTANTS
        },
        buyback_hp_percent: m.buyback_hp_percent,
        buyback_mana_percent: m.buyback_mana_percent,
        repurchase_ratio_percent: m.repurchase_ratio_percent,
        repurchase_interact_radius_raw: m.repurchase_interact_radius,
    };
    let creep = CreepConstants {
        leash_radius_raw: m.leash_radius,
        return_threshold_raw: m.return_threshold,
        xp_share_radius_raw: m.xp_share_radius,
        hero_level_xp_factor: m.hero_level_xp_factor,
        ..SYNTHETIC_CREEP_CONSTANTS
    };
    (mechanisms, creep)
}

/// 把内容层 SLK `race` 列与可选角色表映射成内核四族角色 / 中立建筑类别。
///
/// **零真值硬编码**（ADR 0001）：代码只含列名映射逻辑，不含任何具体族名 /
/// 单位名 / 四字符 rawcode 字符串。
/// - 四族席位：收集所有 `race` 列的不同非空值到 `BTreeSet`（字典序稳定），
///   按序映射到 `FactionSlot::ALL[0..4]`，第 5+ 归 `FactionSlot::Neutral`。
/// - `is_building`：由注入 `spd` 定点列 `== 0` 判定（非名字白名单，R1.2）。
/// - `requires_blight` / `uprootable` / `is_worker` / 中立建筑类别：取可选
///   `Misc/UnitRoles.json` 表；缺表 / 缺行取显式默认（false / 类别码 0），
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
pub fn load_export_definitions(dir: &Path) -> Result<ContentDefinitions, String> {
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
    let unit_data = optional(dir, "Units/UnitData.json")?;
    let unit_balance = optional(dir, "Units/UnitBalance.json")?;
    let unit_weapons = optional(dir, "Units/UnitWeapons.json")?;
    let unit_abilities = optional(dir, "Units/UnitAbilities.json")?;
    let ability_data = optional(dir, "Units/AbilityData.json")?;
    let item_data = optional(dir, "Units/ItemData.json")?;
    let upgrade_data = optional(dir, "Units/UpgradeData.json")?;
    let ability_buff = optional(dir, "Units/AbilityBuffData.json")?;
    let misc = optional(dir, "Misc/MechanismValues.json")?;
    // 可选单位角色映射表（列名为内容层自定义键、类别码是合成枚举码，
    // 非导出真值字段；缺表时四族仍按 race 稳定映射、中立类别为空）。
    let unit_roles = optional(dir, "Misc/UnitRoles.json")?;
    // 旧版规范化合成表（兼容既有 defs-dir 夹具）。
    let units = optional(dir, "units.json")?;
    let abilities = optional(dir, "abilities.json")?;
    let items = optional(dir, "items.json")?;
    let upgrades = optional(dir, "upgrades.json")?;

    let tables = DefinitionTables {
        units: units.as_ref(),
        abilities: abilities.as_ref(),
        items: items.as_ref(),
        upgrades: upgrades.as_ref(),
        unit_data: unit_data.as_ref(),
        unit_balance: unit_balance.as_ref(),
        unit_weapons: unit_weapons.as_ref(),
        unit_abilities: unit_abilities.as_ref(),
        ability_data: ability_data.as_ref(),
        item_data: item_data.as_ref(),
        upgrade_data: upgrade_data.as_ref(),
        ability_buff: ability_buff.as_ref(),
        misc: misc.as_ref(),
        unit_roles: unit_roles.as_ref(),
    };
    from_slk_tables(&tables).map_err(|error| format!("from_slk_tables failed: {error}"))
}

/// 注入结果：冻结世界、其内容身份、稳定顺序的出生命令与冻结内核定义。
pub struct Injection {
    pub world: StaticWorld,
    /// 取 `world.identity()`；注入定义后取 [`combine_content_hash`] 的结果。
    /// 作为对局 `content_hash` 与恢复校验依据。
    pub content_hash: u64,
    pub spawn_commands: Vec<Command>,
    /// SLK 派生、经 app 层冻结的内核定义；未注入定义时为空集。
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
/// - P2 竖切**不读 `pathing.json`（WPM）**：静态阻挡保持全可走，动态阻挡
///   由帧命令增删（见 `design.md` 的 Open Questions 结论）。
/// - 未注入 SLK 定义时 `definitions` 为空集、`content_hash` 为地图身份。
pub fn inject_map(map: &ParsedMap) -> Result<Injection, InjectError> {
    let heightfield = &map.heightfield;
    heightfield.validate().map_err(InjectError::Heightfield)?;

    let width = heightfield.tilepoint_width.saturating_sub(1).max(1) as u32;
    let height = heightfield.tilepoint_height.saturating_sub(1).max(1) as u32;
    let cell_size = freeze_f64(heightfield.tile_size.unwrap_or(DEFAULT_TILE_SIZE))?;
    if cell_size.raw() <= 0 {
        return Err(InjectError::InvalidCellSize);
    }
    let origin = match heightfield.center_offset {
        Some(offset) => (freeze_f64(offset.x)?, freeze_f64(offset.y)?),
        None => (SimFixed::ZERO, SimFixed::ZERO),
    };

    let cells = (width as usize).saturating_mul(height as usize);
    let mut heights = Vec::with_capacity(cells);
    let mut blocked = Vec::with_capacity(cells);
    for y in 0..height as usize {
        for x in 0..width as usize {
            let vertex = heightfield.height_at(x, y).unwrap_or(0.0);
            heights.push(freeze_f64(vertex)?);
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
            let x = freeze_f64(unit.position.x)?;
            let y = freeze_f64(unit.position.y)?;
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

/// 在 [`inject_map`] 基础上把 SLK 派生的冻结定义注入对局配置。
///
/// 内容身份由「静态地图身份 + 内核定义内容哈希」组合而成，与
/// `Snapshot.defs_hash` 一起构成恢复校验的双重锚点。
pub fn inject_map_with_definitions(
    map: &ParsedMap,
    defs: &ContentDefinitions,
) -> Result<Injection, InjectError> {
    let mut injection = inject_map(map)?;
    let core_defs = freeze_definitions(defs)?;
    injection.content_hash = combine_content_hash(injection.content_hash, core_defs.content_hash());
    injection.definitions = core_defs;
    Ok(injection)
}

/// 用注入结果创建对局并提交出生命令。出生发生在第 0 帧。
///
/// 冻结定义（含 SLK 派生）经 `create_with_definitions` 注入；定义为空集时
/// 与旧行为一致。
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
    for command in &injection.spawn_commands {
        sim.submit_command(*command)
            .expect("validated spawn command");
    }
    sim
}
