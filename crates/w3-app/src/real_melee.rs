//! 真实 Melee 分类的表连接与开局经济真值注入
//! （R1.2 / R1.4 / R3.1 / R3.2 / R13.6）。合成夹具仍走原注入器。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use w3_content::{CommandCardTruth, DefinitionTables, ParsedMap, SlkTable, load_table};
use w3_core::{AiDifficulty, DefId, FactionSlot, FrozenDefinitions, OpeningEconomyDef};

use crate::inject::{
    Injection, combine_content_hash, definition_id, inject_map_with_definitions,
    load_export_definitions,
};

/// 经典开局的逻辑键；不构成通用的建筑或移动资格白名单。
pub const OPENING_IDS: [[&str; 3]; 4] = [
    ["htow", "hpea", ""],
    ["ogre", "opeo", ""],
    ["unpl", "uaco", "ugho"],
    ["etol", "ewsp", ""],
];
const RACES: [(&str, FactionSlot); 4] = [
    ("human", FactionSlot::First),
    ("orc", FactionSlot::Second),
    ("undead", FactionSlot::Third),
    ("nightelf", FactionSlot::Fourth),
];

/// 可选命令卡字段表（`Buttonpos` / `Hotkey` / `Icon` 列存在时生效）。
///
/// 当前 16 张必需导出表与 UI 明文 txt 均不含这三类实际值列；缺此表时
/// 命令卡的可选格位 / 热键 / 图标映射保持显式中性，不臆造（R13.1 / ADR 0004）。
const OPTIONAL_COMMAND_CARD_TABLE: &str = "Units/CommandCard.yaml";

/// 从本机导出目录装配命令卡与 UI 真值段，供 `w3-client` 只读消费。
///
/// 该段在 `w3-core::FrozenDefinitions` 中无对应字段，故不经内核 builder 注入、
/// 不进 `defs_hash` / `content_hash` / 状态哈希 / 快照；缺表 / 缺列时由
/// [`CommandCardTruth::from_tables`] 返回显式中性段（ADR 0001 / ADR 0002 / ADR 0004）。
pub fn load_command_card_truth(directory: &Path) -> Result<CommandCardTruth, String> {
    let required = |file: &str| {
        let path = directory.join(file);
        if !path.exists() {
            return Err(format!(
                "melee command card: reason=table_missing table={file}"
            ));
        }
        load_table(&path)
            .map_err(|_| format!("melee command card: reason=table_read_failed table={file}"))
    };
    let optional = |file: &str| {
        let path = directory.join(file);
        if !path.exists() {
            return Ok(None);
        }
        load_table(&path)
            .map(Some)
            .map_err(|_| format!("melee command card: reason=table_read_failed table={file}"))
    };
    let data = required("Units/UnitData.yaml")?;
    let balance = required("Units/UnitBalance.yaml")?;
    let units = required("Units/UnitAbilities.yaml")?;
    let abilities = required("Units/AbilityData.yaml")?;
    let roles = optional("Misc/UnitRoles.yaml")?;
    let ui = optional(OPTIONAL_COMMAND_CARD_TABLE)?;
    Ok(CommandCardTruth::from_tables(
        &DefinitionTables {
            unit_data: Some(&data),
            unit_balance: Some(&balance),
            unit_abilities: Some(&units),
            ability_data: Some(&abilities),
            unit_roles: roles.as_ref(),
            ..DefinitionTables::default()
        },
        ui.as_ref(),
    ))
}

/// R3.1 / R3.2 1.27a 经典 Melee 开局经济拍板真值（2027-01-02 用户拍板，
/// `docs/references/WC3-MELEE-RULES.md:134`）：500 金 / 150 木、三档采金
/// 税率 `0 / 30 / 60`、阈值 fallback 三行 `(40,70)` / `(50,80)` / `(90,100)`
/// 按全局索引 `0` 选行。
///
/// 本机导出表无 `StartingGold` / `StartingLumber` 字段，故真值由真实 Melee
/// 装配入口经 [`FrozenDefinitions::with_opening_economy`] 运行时注入，
/// 不经 `config.toml` 直接读文件、不写进 `PlayerEconomy::default()`；
/// 注入后经 `compute_defs_hash` 的 `0xA6` 尾段进 `defs_hash` / `content_hash`
/// 快照头，缺注入段时保持中性（ADR 0001 / 0004）。
pub fn classic_opening_economy() -> OpeningEconomyDef {
    OpeningEconomyDef {
        gold: Some(500),
        lumber: Some(150),
        upkeep_tax_percent: Some([0, 30, 60]),
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    }
}

/// 读取真实分类、注入开局经济真值并构造冻结对局身份；不读取开局几何档，
/// 因回放也消费此输入。
pub fn inject_real_melee(
    map: &ParsedMap,
    directory: &Path,
    teams: [u8; 2],
) -> Result<Injection, String> {
    let (injection, _) = inject_real_melee_with_command_card_truth(map, directory, teams)?;
    Ok(injection)
}

/// 真实 Melee 注入并同步返回表现层只读命令卡真值段。
///
/// 返回的 [`Injection`]（含 `defs_hash` / `content_hash` / 冻结定义）与
/// [`inject_real_melee`] 逐字节一致；额外派生的 [`CommandCardTruth`] 不进
/// `w3-core` 权威状态 / 状态哈希 / 快照，供 `w3-client` 只读消费
/// （ADR 0002 / ADR 0004 / R13.1）。
pub fn inject_real_melee_with_command_card_truth(
    map: &ParsedMap,
    directory: &Path,
    teams: [u8; 2],
) -> Result<(Injection, CommandCardTruth), String> {
    let defs = load_export_definitions(directory)?;
    let mut injection =
        inject_map_with_definitions(map, &defs).map_err(|error| error.to_string())?;
    let table = |file| {
        load_table(&directory.join(file))
            .map_err(|_| format!("melee definitions: reason=table_read_failed table={file}"))
    };
    let data = table("Units/UnitData.yaml")?;
    let balance = table("Units/UnitBalance.yaml")?;
    let units = table("Units/UnitAbilities.yaml")?;
    let abilities = table("Units/AbilityData.yaml")?;
    let roles = table("Misc/UnitRoles.yaml")?;
    let ui = if directory.join(OPTIONAL_COMMAND_CARD_TABLE).exists() {
        Some(table(OPTIONAL_COMMAND_CARD_TABLE)?)
    } else {
        None
    };
    let command_card = CommandCardTruth::from_tables(
        &DefinitionTables {
            unit_data: Some(&data),
            unit_balance: Some(&balance),
            unit_abilities: Some(&units),
            ability_data: Some(&abilities),
            unit_roles: Some(&roles),
            ..DefinitionTables::default()
        },
        ui.as_ref(),
    );
    injection.definitions = freeze_classes(
        injection.definitions,
        [&data, &balance, &units, &abilities],
        teams,
    )?;
    injection.content_hash = combine_content_hash(
        injection.world.identity(),
        injection.definitions.content_hash(),
    );
    Ok((injection, command_card))
}

/// 联机装配入口：在既有真实 Melee 注入之上显式注入三档 AI 难度（可选冻结输入）。
///
/// `None` 时完整委托 [`inject_real_melee`]、`defs_hash` / `content_hash` 逐字节不变；
/// `Some` 时经 `FrozenDefinitions::with_ai_difficulty` 重算内容身份并同步刷新
/// `content_hash`，使各端以同一冻结定义构造 `RtsMatch`（ADR 0004 内容身份同源）。
/// 难度只作冻结输入，不进权威运行态 / 状态哈希 / 快照，不 bump 三版本号；
/// 房间 UI 选难度仍属后续待确认项，本入口不改变 `w3-net` 协议 / `MeleeConfig`。
pub fn inject_real_melee_with_difficulty(
    map: &ParsedMap,
    directory: &Path,
    teams: [u8; 2],
    difficulty: Option<AiDifficulty>,
) -> Result<Injection, String> {
    let mut injection = inject_real_melee(map, directory, teams)?;
    if let Some(difficulty) = difficulty {
        injection.definitions = injection.definitions.with_ai_difficulty(difficulty);
        injection.content_hash = combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash(),
        );
    }
    Ok(injection)
}

fn index<'a>(
    table: &'a SlkTable,
    key: &str,
    field: &str,
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let mut values = BTreeMap::new();
    for row in &table.records {
        let Some(id) = row
            .get(key)
            .and_then(|v| v.as_str())
            .filter(|id| !id.is_empty() && *id != "_")
        else {
            continue;
        };
        let value = row.get(field).and_then(|v| v.as_str()).ok_or_else(|| {
            format!("melee definitions: reason=missing_field field={field} key={id}")
        })?;
        if values.insert(id, value).is_some() {
            return Err(format!(
                "melee definitions: reason=duplicate_key column={key} key={id}"
            ));
        }
    }
    Ok(values)
}

fn freeze_classes(
    defs: FrozenDefinitions,
    [data, balance, units, abilities]: [&SlkTable; 4],
    teams: [u8; 2],
) -> Result<FrozenDefinitions, String> {
    let races = index(data, "unitID", "race")?;
    let buildings = index(balance, "unitBalanceID", "isbldg")?;
    let unit_abilities = index(units, "unitAbilID", "abilList")?;
    let ability_codes = index(abilities, "alias", "code")?;
    let start_keys: BTreeSet<_> = OPENING_IDS
        .into_iter()
        .flatten()
        .filter(|key| !key.is_empty())
        .collect();
    let workers: BTreeSet<_> = OPENING_IDS.into_iter().map(|ids| ids[1]).collect();
    let mut roles = defs.faction_unit_roles().clone();
    let class_error = |id, reason| format!("melee definitions: reason={reason} key={id}");
    let mut classified = BTreeSet::new();
    for (&key, &race) in &races {
        let id = definition_id(key);
        if !classified.insert(id) {
            return Err(class_error(key, "definition_identity_conflict"));
        }
        let role = roles
            .get_mut(&id)
            .ok_or_else(|| class_error(key, "missing_frozen_definition"))?;
        role.slot = RACES
            .iter()
            .find_map(|&(name, slot)| (name == race).then_some(slot))
            .unwrap_or(FactionSlot::Neutral);
        role.is_building = match buildings.get(key) {
            Some(&"0") => false,
            Some(&"1") => true,
            _ => return Err(class_error(key, "invalid_building_class")),
        };
        let mut uprootable = false;
        for ability in unit_abilities
            .get(key)
            .ok_or_else(|| class_error(key, "missing_unit_abilities"))?
            .split(',')
            .map(str::trim)
            .filter(|ability| !ability.is_empty() && *ability != "_")
        {
            match ability_codes.get(ability) {
                Some(&"Aroo") => uprootable = true,
                Some(_) => {}
                None => return Err(class_error(key, "missing_ability_code")),
            }
        }
        if uprootable && !role.is_building {
            return Err(class_error(key, "nonbuilding_uproot_class"));
        }
        role.uprootable = uprootable;
        if start_keys.contains(key) {
            role.is_worker = workers.contains(key);
        }
    }
    // 树木 / 木材资源点类别由 `Units/DestructableData.yaml` 的 `targType` 分类词
    // 派生，不在 `Units/UnitData.yaml` 的 `race` 分类域内，属合法的非战斗 /
    // 不可移动实体段（R1.4）；其定义也并入冻结 `units()`。这里显式承认它是
    // `classified` 之外的唯一合法分类段，不改变四族开局 / 建筑 / 拔根 /
    // 工人分类的任何既有校验。
    let lumber = defs.lumber_resources();
    let unit_ids: BTreeSet<DefId> = defs.units().keys().copied().collect();
    // 类别表每个 DefId MUST 有冻结 UnitDef，不静默放行悬空类别。
    if !lumber.is_subset(&unit_ids) {
        return Err("melee definitions: reason=unclassified_lumber_resource".into());
    }
    // 两段互不相交且恰好覆盖全部冻结单位定义：任何既不属于 `classified`
    // 也不属于 `lumber` 的冻结单位定义仍 MUST 显式失败，不静默放行。
    if !classified.is_disjoint(lumber)
        || classified.len().saturating_add(lumber.len()) != unit_ids.len()
    {
        return Err("melee definitions: reason=unclassified_frozen_units".into());
    }
    for ((race, _), [base, worker, fighter]) in RACES.into_iter().zip(OPENING_IDS) {
        for (key, building) in [(base, true), (worker, false), (fighter, false)] {
            if key.is_empty() {
                continue;
            }
            let id = definition_id(key);
            let class = roles
                .get(&id)
                .ok_or_else(|| class_error(key, "missing_opening_definition"))?;
            let speed = defs
                .units()
                .get(&id)
                .ok_or_else(|| class_error(key, "missing_opening_definition"))?
                .speed_raw;
            if races.get(key) != Some(&race)
                || class.is_building != building
                || class.uprootable != (key == "etol")
                || ((!building || class.uprootable) && speed <= 0)
            {
                return Err(class_error(key, "invalid_opening_class"));
            }
        }
    }
    let mut rules = defs.melee_mechanisms().clone();
    rules.player_teams = teams;
    rules.combat.rooted_ancients_block_move = true;
    Ok(defs
        .with_faction_unit_roles(roles)
        .with_melee_mechanisms(rules)
        // R3.1 / R3.2 拍板真值在 builder 链末尾冻结，随既有
        // `content_hash` 重算同源进入对局内容身份（ADR 0004）。
        .with_opening_economy(classic_opening_economy()))
}
