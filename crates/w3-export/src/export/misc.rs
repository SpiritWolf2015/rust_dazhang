//! 8 张 `Misc/*.yaml` 结构表生成（内容层自定义键，非 MPQ 直接导出）。
//!
//! War3 客户端不导出这些表；`ShopShelves.yaml` 从真实 `Units/ItemData.slk`
//! 逐条派生货架行，`UnitCombatTypes.yaml` 从 `UnitWeapons.slk` 的 `atkType1`
//! 与 `UnitBalance.slk` 的 `defType` 真值枚举派生合成类型码，其余 6 张生成
//! 结构完整的空表、source 明写「无对应导出源」，不编造任何数值 / 原版字段名
//! / rawcode（ADR 0001 / 0004）。语义与 `tools/scripts/gen_misc_tables.py`
//! 一致，但由 Rust 导出器自带，让 CLI 一次产出完整 16 张表、不依赖外部
//! Python 运行时。

use std::collections::{BTreeMap, BTreeSet};

use super::{ExportError, REQUIRED_MISC, SlkTableData};

const DERIVED_SOURCE: &str =
    "derived from Units/ItemData.slk (SLK export); effect* columns left neutral";
const COMBAT_DERIVED_SOURCE: &str = "derived from Units/UnitWeapons.slk atkType1 + Units/UnitBalance.slk defType (SLK export); synthetic enum codes in R5.3 order [待核]";
const PLACEHOLDER_SOURCE: &str = "structural placeholder: no War3 SLK export counterpart";

/// SLK 列可能是数字文本；无法解析时回落显式默认值，不臆造语义。
fn to_i64(value: Option<&String>, fallback: i64) -> i64 {
    value
        .and_then(|text| text.trim().parse::<i64>().ok())
        .unwrap_or(fallback)
}

/// 构造一张合法空结构表（`recordCount` 由 records 长度派生）。
fn structure(records: Vec<BTreeMap<String, String>>, source: &str) -> SlkTableData {
    let mut table = SlkTableData::empty(source);
    table.rows = records.len();
    table.records = records;
    table
}

/// 从真实 `ItemData` 逐条派生货架行，按 itemID 稳定排序保证确定性。
fn build_shop_shelves(
    item_data: &SlkTableData,
) -> Result<Vec<BTreeMap<String, String>>, ExportError> {
    let mut rows: Vec<&BTreeMap<String, String>> = item_data
        .records
        .iter()
        .filter(|row| row.get("itemID").is_some_and(|id| !id.trim().is_empty()))
        .collect();
    rows.sort_by(|left, right| left.get("itemID").cmp(&right.get("itemID")));
    if rows.is_empty() {
        return Err(ExportError::NoItemRows);
    }

    let mut shelves = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let item_id = row
            .get("itemID")
            .expect("reason=filtered_item_id_present")
            .trim()
            .to_string();
        let gold = to_i64(row.get("goldcost"), 0);
        let klass = row
            .get("class")
            .map(|text| text.to_ascii_lowercase())
            .unwrap_or_default();
        // 1 消耗品 / 2 永久宝物（app 层 category==2 判定 Permanent）。
        let category = if klass.contains("permanent") { 2 } else { 1 };
        let charges = to_i64(row.get("uses"), 1);
        let mut shelf = BTreeMap::new();
        let mut put = |key: &str, value: String| {
            shelf.insert(key.to_string(), value);
        };
        put("shelfID", (index + 1).to_string());
        put("shopID", "1".to_string());
        put("itemID", item_id);
        put("itemDef", "0".to_string());
        put("category", category.to_string());
        put("price", gold.to_string());
        // R7.4 已核 PawnItemRate=0.50：回购价为购入价 50%。
        put("sellPrice", (gold / 2).to_string());
        put("stockMax", to_i64(row.get("stockMax"), 0).to_string());
        put("replenishFrames", "0".to_string());
        put("unlockFrame", "0".to_string());
        put(
            "charges",
            if charges == 0 { 1 } else { charges }.to_string(),
        );
        put("cooldownFrames", "0".to_string());
        put("cooldownGroup", "0".to_string());
        put("effectKind", "0".to_string());
        put("effectAmount", "0".to_string());
        put("effectDuration", "0".to_string());
        put("townPortal", "0".to_string());
        put("usable", to_i64(row.get("usable"), 0).to_string());
        put("saleable", to_i64(row.get("sellable"), 0).to_string());
        put("tomeStr", "0".to_string());
        put("tomeAgi", "0".to_string());
        put("tomeInt", "0".to_string());
        drop(put);
        shelves.push(shelf);
    }
    Ok(shelves)
}

/// 与 `w3-app::inject::definition_id` 同款 FNV-1a 32（平台无关）。
/// 导出器不依赖 `w3-app` / `w3-core`，此处内联同款算法保证两套 DefId 空间一致。
fn definition_id(id: &str) -> u32 {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in id.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// R5.3 已核的 7 行攻击类型 / 8 列护甲类型（本机导出表物理行列序，
/// `WC3-MELEE-RULES.md:157`），与 Warsmash `CAttackType` / `CDefenseType`
/// 枚举 ordinal 一致；ADR 0002 下用整数合成码表达，MUST NOT 按字典序编号
/// 否则 `damage_ratio` 的行列语义错位。
const ATTACK_TYPE_ORDER: [&str; 7] = [
    "normal", "pierce", "siege", "magic", "chaos", "spells", "hero",
];
const ARMOR_TYPE_ORDER: [&str; 8] = [
    "small", "medium", "large", "fort", "normal", "hero", "divine", "none",
];

/// R5.3 已核七行 `DamageBonus*` 顺序（`WC3-MELEE-RULES.md:157,515`）；
/// 列序 SMALL,MEDIUM,LARGE,FORT,NORMAL,HERO,DIVINE,NONE 由 `MiscGame.txt`
/// 逗号分隔顺序给出（与 Warsmash `CGameplayConstants.java:156-180` 同口径）。
const DAMAGE_BONUS_KEYS: [&str; 7] = [
    "DamageBonusNormal",
    "DamageBonusPierce",
    "DamageBonusSiege",
    "DamageBonusMagic",
    "DamageBonusChaos",
    "DamageBonusSpells",
    "DamageBonusHero",
];
const DAMAGE_COLUMNS: usize = 8;
const MECHANISM_DERIVED_SOURCE: &str = "derived from Units/MiscGame.txt DamageBonus* (R5.3 7x8 truth); damage_matrix as percentage integers (ADR 0001 / 0004)";
const ROLES_DERIVED_SOURCE: &str = "derived from Units/UnitBalance.slk type (Peon, undead) + Units/UnitAbilities.slk abilList via AbilityData alias->code (Aroo); remaining flags neutral (ADR 0001 / 0004)";

/// 按已核固定序把枚举名映射为合成整数码；未知枚举返回 `None`，不臆造编号。
fn enum_code(order: &[&str], value: &str) -> Option<u8> {
    order
        .iter()
        .position(|name| *name == value)
        .map(|index| index as u8)
}

/// 把 `1.50` / `0.05` 倍率文本转成百分比整数（纯整数、无浮点，ADR 0002）。
fn percent_from_decimal(text: &str) -> Option<i64> {
    let (integer, fraction) = match text.split_once('.') {
        Some((left, right)) => (left, Some(right)),
        None => (text, None),
    };
    if integer.is_empty() || !integer.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut percent = integer.parse::<i64>().ok()?.checked_mul(100)?;
    if let Some(fraction) = fraction {
        if fraction.is_empty()
            || fraction.len() > 2
            || !fraction.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        let mut padded = fraction.to_string();
        while padded.len() < 2 {
            padded.push('0');
        }
        percent = percent.checked_add(padded.parse::<i64>().ok()?)?;
    }
    Some(percent)
}

/// 从本机合法导出 `MiscGame.txt` 的 `DamageBonus*` 七行派生 7×8 倍率矩阵，
/// 以 JSON 字符串写进 `MechanismValues.yaml` 的 `damage_matrix` 单元格
/// （内容层 `parse_mechanisms` 解析该字符串列；产物不入库，ADR 0001 / 0004）。
/// 缺字段 / 列数不符 / 倍率文本非法一律显式报错，不静默补默认值。
fn parse_damage_matrix(text: &str) -> Result<String, ExportError> {
    let mut fields: BTreeMap<&str, &str> = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            fields.insert(key.trim(), value.trim());
        }
    }
    let mut rows: Vec<Vec<i64>> = Vec::with_capacity(DAMAGE_BONUS_KEYS.len());
    for key in DAMAGE_BONUS_KEYS {
        let Some(value) = fields.get(key) else {
            return Err(ExportError::BadMiscGame(format!("missing field: {key}")));
        };
        let parts: Vec<&str> = value.split(',').collect();
        if parts.len() != DAMAGE_COLUMNS {
            return Err(ExportError::BadMiscGame(format!(
                "expected 8 columns: {key}"
            )));
        }
        let mut row = Vec::with_capacity(DAMAGE_COLUMNS);
        for part in parts {
            let Some(percent) = percent_from_decimal(part.trim()) else {
                return Err(ExportError::BadMiscGame(format!(
                    "invalid damage bonus value: {key}"
                )));
            };
            row.push(percent);
        }
        rows.push(row);
    }
    // 手工拼 JSON：元素是整数、无转义需求，避免引入 serde_json 依赖。
    let mut out = String::from("[");
    for (row_index, row) in rows.iter().enumerate() {
        if row_index > 0 {
            out.push(',');
        }
        out.push('[');
        for (col_index, value) in row.iter().enumerate() {
            if col_index > 0 {
                out.push(',');
            }
            out.push_str(&value.to_string());
        }
        out.push(']');
    }
    out.push(']');
    Ok(out)
}

/// 从真实攻击 / 护甲类型枚举派生 `UnitCombatTypes.yaml` 行（M1 第一块）。
///
/// 主键用四字符 String 经同款 FNV-1a 32 转十进制写入 `unitDef`（与权威
/// 定义空间一致）；攻击 / 护甲码按 R5.3 已核的固定行列序取值，是本项目
/// `[取舍]` 的合成整数码 `[待核]`、不冒充原版枚举数值。两表主键未对齐、
/// 枚举列缺失或枚举名不在已核序内的行稳定跳过，不静默补默认值
/// （ADR 0001 / 0004）。
fn build_unit_combat_types(
    unit_weapons: &SlkTableData,
    unit_balance: &SlkTableData,
) -> Vec<BTreeMap<String, String>> {
    let mut armor_by_id: BTreeMap<String, String> = BTreeMap::new();
    for row in &unit_balance.records {
        if let (Some(id), Some(value)) = (row.get("unitBalanceID"), row.get("defType")) {
            armor_by_id
                .entry(id.trim().to_string())
                .or_insert(value.trim().to_string());
        }
    }
    let mut rows = Vec::new();
    for row in &unit_weapons.records {
        let Some(id) = row.get("unitWeapID") else {
            continue;
        };
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        let Some(attack_code) = row
            .get("atkType1")
            .map(|value| value.trim())
            .and_then(|value| enum_code(&ATTACK_TYPE_ORDER, value))
        else {
            continue;
        };
        let Some(armor_code) = armor_by_id
            .get(id)
            .and_then(|value| enum_code(&ARMOR_TYPE_ORDER, value.as_str()))
        else {
            continue;
        };
        let mut out = BTreeMap::new();
        out.insert("unitDef".to_string(), definition_id(id).to_string());
        out.insert("attackType".to_string(), attack_code.to_string());
        out.insert("armorType".to_string(), armor_code.to_string());
        rows.push(out);
    }
    rows.sort_by_key(|row| {
        row.get("unitDef")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0)
    });
    rows
}

/// 从真实 SLK 列派生 `UnitRoles.yaml` 的两个无歧义标志（M1 第三块）。
///
/// `isWorker` 取 `UnitBalance.type` 分类含 Peon；`isUndead` 取同列分类词
/// 含 `undead`（分类而非 race，供 C10 极性半额判定）；`uprootable` 取
/// `UnitAbilities.abilList` 经 `AbilityData.alias → code` 映射含 Aroo
/// （与 `crates/w3-app/src/real_melee.rs:90-91,119-133` 既有口径一致）。
/// `requiresBlight` / `category` 无对应导出列，保持中性、不臆造。
fn build_unit_roles(
    unit_balance: &SlkTableData,
    unit_abilities: &SlkTableData,
    ability_data: &SlkTableData,
) -> Vec<BTreeMap<String, String>> {
    let mut alias_code: BTreeMap<&str, &str> = BTreeMap::new();
    for row in &ability_data.records {
        if let (Some(alias), Some(code)) = (row.get("alias"), row.get("code")) {
            let (alias, code) = (alias.trim(), code.trim());
            if !alias.is_empty() && !code.is_empty() {
                alias_code.entry(alias).or_insert(code);
            }
        }
    }
    let mut workers = BTreeSet::new();
    let mut rooted = BTreeSet::new();
    let mut undead = BTreeSet::new();
    for row in &unit_balance.records {
        let Some(id) = row.get("unitBalanceID") else {
            continue;
        };
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        let is_peon = row.get("type").is_some_and(|types| {
            types
                .split(',')
                .any(|part| part.trim().eq_ignore_ascii_case("peon"))
        });
        if is_peon {
            workers.insert(id.to_string());
        }
        let is_undead = row.get("type").is_some_and(|types| {
            types
                .split(',')
                .any(|part| part.trim().eq_ignore_ascii_case("undead"))
        });
        if is_undead {
            undead.insert(id.to_string());
        }
    }
    for row in &unit_abilities.records {
        let Some(id) = row.get("unitAbilID") else {
            continue;
        };
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        let Some(list) = row.get("abilList") else {
            continue;
        };
        for ability in list.split(',') {
            let ability = ability.trim();
            if ability.is_empty() || ability == "_" {
                continue;
            }
            if alias_code.get(ability).copied() == Some("Aroo") {
                rooted.insert(id.to_string());
                break;
            }
        }
    }
    let mut rows = Vec::new();
    for id in workers
        .iter()
        .chain(rooted.iter())
        .chain(undead.iter())
        .collect::<BTreeSet<_>>()
    {
        let mut row = BTreeMap::new();
        row.insert("unitID".to_string(), id.clone());
        row.insert(
            "isWorker".to_string(),
            u8::from(workers.contains(id.as_str())).to_string(),
        );
        row.insert(
            "uprootable".to_string(),
            u8::from(rooted.contains(id.as_str())).to_string(),
        );
        row.insert(
            "isUndead".to_string(),
            u8::from(undead.contains(id.as_str())).to_string(),
        );
        rows.push(row);
    }
    rows
}

/// 生成 8 张 Misc 表；返回「文件名 → 表」按 `REQUIRED_MISC` 顺序。
pub fn build_misc_tables(
    item_data: &SlkTableData,
    unit_weapons: &SlkTableData,
    unit_balance: &SlkTableData,
    unit_abilities: &SlkTableData,
    ability_data: &SlkTableData,
    misc_game: Option<&str>,
) -> Result<Vec<(String, SlkTableData)>, ExportError> {
    let mut shelves = build_shop_shelves(item_data)?;
    let mut combat = build_unit_combat_types(unit_weapons, unit_balance);
    let mut roles = build_unit_roles(unit_balance, unit_abilities, ability_data);
    // 有 MiscGame.txt 时投射 R5.3 已核 7×8 倍率；缺省回落中性空表。
    let mut mechanism = vec![BTreeMap::new()];
    let mut mechanism_source = PLACEHOLDER_SOURCE;
    if let Some(text) = misc_game {
        let mut row = BTreeMap::new();
        row.insert("damage_matrix".to_string(), parse_damage_matrix(text)?);
        mechanism = vec![row];
        mechanism_source = MECHANISM_DERIVED_SOURCE;
    }
    let mut out = Vec::with_capacity(REQUIRED_MISC.len());
    for &relative in REQUIRED_MISC {
        let name = relative
            .strip_prefix("Misc/")
            .unwrap_or(relative)
            .to_string();
        let table = match name.as_str() {
            "MechanismValues.yaml" => structure(std::mem::take(&mut mechanism), mechanism_source),
            "ShopShelves.yaml" => structure(std::mem::take(&mut shelves), DERIVED_SOURCE),
            "UnitCombatTypes.yaml" => structure(std::mem::take(&mut combat), COMBAT_DERIVED_SOURCE),
            "UnitRoles.yaml" => structure(std::mem::take(&mut roles), ROLES_DERIVED_SOURCE),
            _ => structure(Vec::new(), PLACEHOLDER_SOURCE),
        };
        out.push((name, table));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "misc_tests.rs"]
mod tests;
