use super::*;
use crate::targs_words::{TARGS_ALIASES, TARGS_CANON_WORDS, TARGS_WORD_COUNT, canon_targs_word};

/// 从合成 JSON 构造一张 SLK 表；所有 fixture 均为内联合成数据。
fn slk(json: &str) -> SlkTable {
    serde_yml::from_str(json).expect("synthetic table must parse")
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
        destructibles: None,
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
        destructibles: None,
        ..Default::default()
    })
    .unwrap();
    let from_nulls = from_slk_tables(&DefinitionTables {
        units: Some(&nulls),
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
fn real_unit_auxiliary_rows_do_not_create_units() {
    let data = slk(r#"{"records":[{"unitID":"U001","race":"synthetic"}]}"#);
    let balance = slk(r#"{"records":[
        {"unitBalanceID":"U001","HP":100}, {"unitBalanceID":"U002","HP":200}
    ]}"#);
    let weapons = slk(r#"{"records":[
        {"unitWeapID":"U003","avgdmg1":99}, {"unitWeapID":"U001","avgdmg1":8}
    ]}"#);
    let abilities = slk(r#"{"records":[
        {"unitAbilID":"U004","abilList":"S002"}, {"unitAbilID":"U001","abilList":"S001"}
    ]}"#);
    let definitions = from_slk_tables(&DefinitionTables {
        unit_data: Some(&data),
        unit_balance: Some(&balance),
        unit_weapons: Some(&weapons),
        unit_abilities: Some(&abilities),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();

    let [unit] = definitions.units.as_slice() else {
        panic!("unexpected unit count: {}", definitions.units.len());
    };
    assert_eq!(unit.id, "U001");
    assert_eq!(unit.race, "synthetic");
    assert_eq!(unit.max_hp, 100);
    assert_eq!(unit.avg_damage, 8 * FIXED_SCALE as i64);
    assert_eq!(unit.abil_list, "S001");
}

#[test]
fn missing_columns_take_explicit_defaults() {
    let balance = slk(r#"{"records":[{"unitBalanceID":"U001","HP":100}]}"#);
    let defs = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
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
fn mechanisms_damage_matrix_string_column_is_parsed() {
    let misc = slk(
        r#"{"records":[{"damage_matrix":"[[100,150,100,70,100,100,5,100],[200,75,100,35,100,50,5,150]]"}]}"#,
    );
    let defs = from_slk_tables(&DefinitionTables {
        misc: Some(&misc),
        destructibles: None,
        ..Default::default()
    })
    .unwrap();
    assert_eq!(defs.mechanisms.damage_matrix.len(), 2);
    assert_eq!(defs.mechanisms.damage_matrix[0][1], 150);
    assert_eq!(defs.mechanisms.damage_matrix[1][0], 200);
    assert_eq!(defs.mechanisms.damage_matrix[0][6], 5);
    // 非法字符串列显式报错，不静默回落中性默认。
    let bad = slk(r#"{"records":[{"damage_matrix":"[[1,2]"}]}"#);
    assert!(
        from_slk_tables(&DefinitionTables {
            misc: Some(&bad),
            destructibles: None,
            ..Default::default()
        })
        .is_err()
    );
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
        destructibles: None,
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

/// 从合成角色表构造冻结定义（其余四类为空，隔离角色段哈希）。
fn role_definitions(json: &str) -> FrozenDefinitions {
    let roles = slk(json);
    from_slk_tables(&DefinitionTables {
        unit_roles: Some(&roles),
        ..Default::default()
    })
    .expect("synthetic role table must parse")
}

#[test]
fn unit_role_production_columns_are_parsed_and_entered_in_content_hash() {
    // 真值列存在时按内容层自定义键解析，未知上游字段由 serde 忽略。
    let defs = role_definitions(
        r#"{"records":[
            {"unitID":"R001","isBuilding":1,"isTownHall":0,"isAltar":1,"isProducer":1,
             "trains":"H001,H002","builds":"","futureColumn":"kept out"},
            {"unitID":"R002","isTownHall":1,"trains":"U001"},
            {"unitID":"R001","isAltar":0}
        ]}"#,
    );
    assert_eq!(defs.unit_roles.len(), 2, "reason=keep_first_sorted");
    let altar = &defs.unit_roles[0];
    assert_eq!(altar.unit_id, "R001");
    assert!(altar.is_building);
    assert!(!altar.is_town_hall);
    assert!(altar.is_altar);
    assert!(altar.is_producer);
    assert_eq!(altar.trains, "H001,H002");
    assert_eq!(altar.builds, "");
    assert!(defs.unit_roles[1].is_town_hall);
    assert_eq!(defs.unit_roles[1].trains, "U001");
    assert!(
        !defs.unit_roles[1].is_altar,
        "reason=missing_column_is_neutral"
    );

    // 缺列 / 缺真值时尾段一个字节都不追加：既有 content_hash 逐字节不变。
    let neutral = role_definitions(r#"{"records":[{"unitID":"R001"},{"unitID":"R002"}]}"#);
    let unknown_field =
        role_definitions(r#"{"records":[{"unitID":"R001","futureColumn":"x"},{"unitID":"R002"}]}"#);
    assert_eq!(neutral.content_hash(), unknown_field.content_hash());
    assert!(
        neutral
            .unit_roles
            .iter()
            .all(|row| !row.is_altar && !row.is_producer && row.trains.is_empty())
    );
    // 反向验证：若新字段没进哈希，下面三条都必然失败（旧实现下 B == A）。
    assert_ne!(
        defs.content_hash(),
        neutral.content_hash(),
        "reason=new_truth_must_change_identity"
    );
    let trains_only =
        role_definitions(r#"{"records":[{"unitID":"R001","trains":"H001"},{"unitID":"R002"}]}"#);
    assert_ne!(trains_only.content_hash(), neutral.content_hash());
    assert_ne!(trains_only.content_hash(), defs.content_hash());
    let builds_only =
        role_definitions(r#"{"records":[{"unitID":"R001","builds":"B001"},{"unitID":"R002"}]}"#);
    assert_ne!(builds_only.content_hash(), trains_only.content_hash());
    let altar_only =
        role_definitions(r#"{"records":[{"unitID":"R001","isAltar":1},{"unitID":"R002"}]}"#);
    assert_ne!(altar_only.content_hash(), neutral.content_hash());
    assert_ne!(altar_only.content_hash(), trains_only.content_hash());
}

#[test]
fn invalid_record_count_is_rejected() {
    let units = slk(r#"{"recordCount":5,"records":[{"unitID":"AAAA"}]}"#);
    let error = from_slk_tables(&DefinitionTables {
        units: Some(&units),
        destructibles: None,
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
        destructibles: None,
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
        destructibles: None,
        ..DefinitionTables::default()
    })
    .unwrap();
    assert_ne!(base, injected, "reason=shop_shelves_enter_struct_equality");
}

// ---------------------------------------------------------------------------
// B2 形态① 反向验证：导出表 YAML 标量约定与 content_hash 字段顺序
// （tasks.md 3.6 / specs/native-asset-export「回归测试反向验证」）。
// 每个反例都在测试内构造「缺陷态」并加元断言，证明测试能捕获缺陷、
// 修复态通过；仅「全绿」不冒充验证。
// ---------------------------------------------------------------------------

/// 单元格未加引号时，`serde_yml` 0.0.13 实测把 `true` 推成 Bool、
/// `1e3` 推成 Number(1000.0)、`0x10` 推成 Number(16)；`de_i64` 的
/// Bool 分支会直接报错，而加引号后走 String 分支得到确定的整数值。
#[test]
fn unquoted_non_string_scalar_breaks_integer_parse() {
    let unquoted: Value = serde_yml::from_str("v: true").expect("reason=probe_parses");
    let bool_value = unquoted.get("v").cloned().expect("reason=key_present");
    // 元断言：确认缺陷态确实是非字符串，否则「验红」会退化成恒真。
    assert!(bool_value.is_boolean(), "reason=meta_unquoted_true_is_bool");
    assert!(de_i64(bool_value).is_err(), "reason=defect_state_must_fail");

    let quoted: Value = serde_yml::from_str("v: \"true\"").expect("reason=probe_parses");
    let string_value = quoted.get("v").cloned().expect("reason=key_present");
    assert!(string_value.is_string(), "reason=meta_quoted_is_string");
    assert_eq!(
        de_i64(string_value).expect("reason=fixed_state_ok"),
        0,
        "reason=non_numeric_string_falls_back_to_zero"
    );

    // 事实登记：`yes` / `no` 在本项目解析器下仍是 String，不构成布尔漂移；
    // 但一律加引号的约定仍必要（true / 1e3 / 0x 会漂移）。
    let yes: Value = serde_yml::from_str("v: yes").expect("reason=probe_parses");
    assert!(
        yes.get("v").is_some_and(Value::is_string),
        "reason=yes_is_string_in_serde_yml_0_0_13"
    );
}

/// 字符串与数字两种表示 MUST 解析出相同整数；缺陷态解析器只认整数字面量，
/// 元断言证明该缺陷会被本测试捕获。
#[test]
fn string_and_number_forms_parse_to_same_integer() {
    let from_string = de_i64(Value::String("250.5".into())).expect("reason=string_form_ok");
    let from_number = de_i64(serde_json::json!(250.5)).expect("reason=number_form_ok");
    assert_eq!(from_string, from_number, "reason=forms_agree");
    assert_eq!(from_string, 251, "reason=rounding_is_real");

    let defective = |text: &str| text.parse::<i64>().unwrap_or(0);
    assert_eq!(defective("250.5"), 0, "reason=defect_state_diverges");
    assert_ne!(
        defective("250.5"),
        from_number,
        "reason=defect_would_be_caught"
    );
}

/// `content_hash()` 按 `id` 升序编码、与存储顺序无关；缺陷态哈希按 Vec
/// 顺序拼接，元断言证明「字段顺序被调换」在该缺陷下必改变哈希。
#[test]
fn content_hash_field_order_is_locked() {
    let defs = definitions(&full_tables()).expect("reason=baseline_defs");
    let before = defs.content_hash();
    let mut reversed = defs.clone();
    reversed.units.reverse();
    reversed.upgrades.reverse();
    assert_eq!(reversed.content_hash(), before, "reason=order_independent");

    fn defective_order_hash(units: &[UnitDef]) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for def in units {
            for byte in def.id.as_bytes() {
                hash ^= u64::from(*byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        hash
    }
    assert_ne!(
        defective_order_hash(&defs.units),
        defective_order_hash(&reversed.units),
        "reason=defect_state_would_change_hash"
    );
    // 元断言：内容变化必变，防「哈希恒为常数」让上面两条断言假通过。
    let mut changed = defs.clone();
    changed.units[0].max_hp += 1;
    assert_ne!(
        changed.content_hash(),
        before,
        "reason=meta_hash_not_constant"
    );
}

// ---------------------------------------------------------------------------
// 方案 B：技能清单落位行（由两张必需导出表组合派生）
// ---------------------------------------------------------------------------

/// 全内联合成 fixture：不含经典技能名 / 四字符 rawcode / 导出数值。
fn ability_catalog_tables() -> (SlkTable, SlkTable) {
    let ability_data = slk(r#"{"recordCount":6,"records":[
        {"alias":"ability_ultimate","race":"human","hero":"1","item":"0","levels":"1","reqLevel":"6"},
        {"alias":"ability_basic","race":"orc","hero":"1","item":"0","levels":"3","reqLevel":"1"},
        {"alias":"ability_unit","race":"undead","hero":"0","item":"0","levels":"1","reqLevel":"0"},
        {"alias":"ability_item","race":"other","item":"1","hero":"0","levels":"1","reqLevel":"0"},
        {"alias":"ability_neutral_hero","race":"creeps","hero":"1","item":"0","levels":"3","reqLevel":"1"},
        {"alias":"ability_creep","race":"creeps","hero":"0","item":"0","levels":"1","reqLevel":"0"}
    ]}"#);
    let unit_abilities = slk(r#"{"recordCount":2,"records":[
        {"unitAbilID":"unit_a","heroAbilList":"ability_basic,ability_ultimate"},
        {"unitAbilID":"unit_b","heroAbilList":"ability_neutral_hero"}
    ]}"#);
    (ability_data, unit_abilities)
}

fn catalog_definitions(
    ability_data: Option<&SlkTable>,
    unit_abilities: Option<&SlkTable>,
) -> FrozenDefinitions {
    from_slk_tables(&DefinitionTables {
        ability_data,
        unit_abilities,
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=valid_catalog_tables")
}

#[test]
fn ability_catalog_rows_derive_from_export_columns() {
    let (ability, units) = ability_catalog_tables();
    let defs = catalog_definitions(Some(&ability), Some(&units));
    let rows = &defs.ability_catalog;
    assert_eq!(rows.len(), 6, "reason=all_rows_derived");
    // 按 alias 升序，与输入行顺序无关。
    assert_eq!(rows[0].alias, "ability_basic");
    assert_eq!(rows[5].alias, "ability_unit");

    let by_alias: BTreeMap<&str, &AbilityCatalogRow> =
        rows.iter().map(|row| (row.alias.as_str(), row)).collect();
    let basic = by_alias["ability_basic"];
    assert_eq!((basic.faction, basic.race, basic.category), (2, 2, 1));
    assert_eq!(basic.hero_slot, 1, "reason=first_hero_ability_list_slot");
    assert_eq!((basic.levels, basic.level_req), (3, 1));

    let ultimate = by_alias["ability_ultimate"];
    assert_eq!(
        (ultimate.faction, ultimate.race, ultimate.category),
        (1, 1, 2)
    );
    assert_eq!(ultimate.hero_slot, 2);
    assert_eq!((ultimate.levels, ultimate.level_req), (1, 6));

    assert_eq!(
        (
            by_alias["ability_unit"].faction,
            by_alias["ability_unit"].category
        ),
        (3, 3)
    );
    assert_eq!(by_alias["ability_unit"].hero_slot, 0);
    assert_eq!(
        (
            by_alias["ability_item"].faction,
            by_alias["ability_item"].category
        ),
        (5, 9)
    );
    assert_eq!(by_alias["ability_neutral_hero"].category, 5);
    assert_eq!(by_alias["ability_neutral_hero"].hero_slot, 1);
    assert_eq!(by_alias["ability_creep"].category, 7);
}

#[test]
fn ability_catalog_empty_when_any_source_table_missing() {
    let (ability, units) = ability_catalog_tables();
    assert!(catalog_definitions(None, None).ability_catalog.is_empty());
    assert!(
        catalog_definitions(Some(&ability), None)
            .ability_catalog
            .is_empty()
    );
    assert!(
        catalog_definitions(None, Some(&units))
            .ability_catalog
            .is_empty()
    );
}

#[test]
fn ability_catalog_does_not_change_content_hash() {
    let (ability, units) = ability_catalog_tables();
    let mut derived = catalog_definitions(Some(&ability), Some(&units));
    assert!(!derived.ability_catalog.is_empty());
    let before = derived.content_hash();
    // 落位行不进内容层 content_hash；注入态身份由内核 defs_hash 承担。
    derived.ability_catalog.clear();
    assert_eq!(derived.content_hash(), before);
    // 元断言：哈希不是恒等常数，防止上面一条断言假通过。
    let mut changed = derived.clone();
    changed.units.push(UnitDef::default());
    assert_ne!(
        changed.content_hash(),
        before,
        "reason=meta_hash_not_constant"
    );
}

#[test]
fn ability_catalog_hero_slot_follows_list_order() {
    let (ability, units) = ability_catalog_tables();
    let reordered = slk(r#"{"recordCount":1,"records":[
        {"unitAbilID":"unit_a","heroAbilList":"ability_ultimate,ability_basic"}
    ]}"#);
    let original = parse_ability_catalog(Some(&ability), Some(&units)).expect("reason=baseline");
    let swapped = parse_ability_catalog(Some(&ability), Some(&reordered)).expect("reason=swapped");
    let slot = |rows: &[AbilityCatalogRow], alias: &str| {
        rows.iter()
            .find(|row| row.alias == alias)
            .unwrap()
            .hero_slot
    };
    assert_eq!(slot(&original, "ability_basic"), 1);
    assert_ne!(
        slot(&swapped, "ability_basic"),
        slot(&original, "ability_basic"),
        "reason=slot_must_follow_list_order"
    );
    assert_eq!(slot(&swapped, "ability_basic"), 2);
    assert_eq!(slot(&swapped, "ability_ultimate"), 1);
}

#[test]
fn ability_catalog_ultimate_boundary_is_req_level_six() {
    let (ability, units) = ability_catalog_tables();
    let baseline = parse_ability_catalog(Some(&ability), Some(&units)).expect("reason=baseline");
    let downgraded = slk(r#"{"recordCount":1,"records":[
        {"alias":"ability_ultimate","race":"human","hero":"1","item":"0","levels":"1","reqLevel":"1"}
    ]}"#);
    let defective =
        parse_ability_catalog(Some(&downgraded), Some(&units)).expect("reason=defective");
    let category = |rows: &[AbilityCatalogRow]| {
        rows.iter()
            .find(|row| row.alias == "ability_ultimate")
            .unwrap()
            .category
    };
    assert_eq!(category(&baseline), 2, "reason=hero_ultimate");
    assert_ne!(
        category(&defective),
        category(&baseline),
        "reason=req_level_six_boundary_would_be_caught"
    );
    assert_eq!(category(&defective), 1, "reason=hero_basic_after_downgrade");
}

/// C1：合成 `AbilityData` 表，含两个等级的数值列与字符串列。
fn ability_level_table(levels: &str, swap: bool) -> SlkTable {
    let (a1, a2) = if swap { ("7", "3") } else { ("3", "7") };
    let json = format!(
        r#"{{"recordCount":1,"records":[{{"alias":"ability_alpha","code":"SYN1","levels":"{levels}",
        "Cost1":"10","Cool1":"1.5","Cast1":"0.5","Dur1":"2","HeroDur1":"3","Area1":"4","Rng1":"5",
        "DataA1":"{a1}","DataB1":"11","DataC1":"12","DataD1":"13","DataE1":"14",
        "DataF1":"15","DataG1":"16","DataH1":"17","DataI1":"18",
        "targs1":"AIR,ground","UnitID1":"unit_syn","BuffID1":"buff_syn","EfctID1":"effect_syn",
        "Cost2":"20","Cool2":"2.5","Cast2":"1.5","Dur2":"4","HeroDur2":"5","Area2":"6","Rng2":"7",
        "DataA2":"{a2}","DataB2":"21","DataC2":"22","DataD2":"23","DataE2":"24",
        "DataF2":"25","DataG2":"26","DataH2":"27","DataI2":"28",
        "targs2":"ground","UnitID2":"unit_syn2","BuffID2":"buff_syn2","EfctID2":"effect_syn2",
        "Cost3":"30","DataA3":"99"}}]}}"#
    );
    slk(&json)
}

#[test]
fn ability_levels_derive_per_level_columns() {
    let table = ability_level_table("3", false);
    let rows = parse_ability_levels(Some(&table)).expect("reason=derive");
    assert_eq!(rows.len(), 3, "reason=levels_column_clamps_row_count");
    assert_eq!(rows[0].level, 1);
    assert_eq!(rows[2].level, 3);
    assert_eq!(rows[0].mana_cost, 10);
    assert_eq!(rows[1].mana_cost, 20);
    assert_eq!(rows[0].data[0], 3);
    assert_eq!(rows[1].data[0], 7);
    assert_eq!(rows[2].data[0], 99);
    assert_eq!(rows[0].data[8], 18);
    // 定点列按 Q47.16 raw 口径，不落浮点。
    assert_eq!(rows[0].cooldown, 98_304);
    assert_eq!(rows[0].cast, 32_768);
    assert_eq!(rows[0].duration, 131_072);
    assert_eq!(rows[0].hero_duration, 196_608);
    assert_eq!(rows[0].area, 262_144);
    assert_eq!(rows[0].range, 327_680);
}

#[test]
fn ability_levels_cap_missing_columns_and_empty_table() {
    let capped =
        parse_ability_levels(Some(&ability_level_table("99", false))).expect("reason=capped");
    assert!(
        capped.len() <= ABILITY_LEVEL_CAP,
        "reason=structural_cap_not_export_truth"
    );
    assert_eq!(
        capped.len(),
        3,
        "reason=only_levels_with_truth_columns_are_rows"
    );
    assert_eq!(
        parse_ability_levels(None).expect("reason=no_table").len(),
        0
    );
    let sparse =
        slk(r#"{"recordCount":1,"records":[{"alias":"ability_beta","levels":"1","DataA1":"5"}]}"#);
    let rows = parse_ability_levels(Some(&sparse)).expect("reason=sparse");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].data[0], 5);
    assert_eq!(
        rows[0].mana_cost, 0,
        "reason=missing_column_is_explicit_zero"
    );
    assert_eq!(rows[0].targs_mask, 0);
    assert!(rows[0].unit_id.is_empty());
    // 无任何真值列时不产生定义层段，合成夹具字节链不变。
    let truthless = slk(r#"{"recordCount":1,"records":[{"alias":"ability_beta","levels":"1"}]}"#);
    assert_eq!(
        parse_ability_levels(Some(&truthless))
            .expect("reason=truthless")
            .len(),
        0
    );
}

#[test]
fn ability_levels_targs_mask_is_stable_and_ids_are_local_only() {
    let rows = parse_ability_levels(Some(&ability_level_table("2", false))).expect("reason=derive");
    assert_ne!(rows[0].targs_mask, 0, "reason=targs_words_are_encoded");
    assert_ne!(
        rows[0].targs_mask, rows[1].targs_mask,
        "reason=different_targs_produce_different_masks"
    );
    assert_eq!(
        targs_mask("AIR,ground"),
        targs_mask(" GROUND , Air "),
        "reason=word_order_case_and_whitespace_are_normalized"
    );
    // 字符串列只在运行时本机数据内存持有，由 app 层 FNV 派生键。
    assert_eq!(rows[0].unit_id, "unit_syn");
    assert_eq!(rows[0].buff_id, "buff_syn");
    assert_eq!(rows[0].effect_id, "effect_syn");
}

#[test]
fn ability_levels_do_not_change_content_hash() {
    let table = ability_level_table("2", false);
    let tables = DefinitionTables {
        ability_data: Some(&table),
        destructibles: None,
        ..Default::default()
    };
    let mut derived = from_slk_tables(&tables).expect("reason=derive");
    assert_eq!(derived.ability_levels.len(), 2);
    let before = derived.content_hash();
    derived.ability_levels.clear();
    assert_eq!(derived.content_hash(), before);
    // 元断言：哈希不是恒等常数，防止上面一条断言假通过。
    let mut changed = derived.clone();
    changed.units.push(UnitDef::default());
    assert_ne!(
        changed.content_hash(),
        before,
        "reason=meta_hash_not_constant"
    );
}

#[test]
fn ability_levels_reorder_defect_is_detected() {
    let baseline =
        parse_ability_levels(Some(&ability_level_table("2", false))).expect("reason=baseline");
    let swapped =
        parse_ability_levels(Some(&ability_level_table("2", true))).expect("reason=swapped");
    assert_ne!(
        baseline[0].data[0], swapped[0].data[0],
        "reason=level_column_order_defect_would_be_caught"
    );
    let shortened =
        parse_ability_levels(Some(&ability_level_table("1", false))).expect("reason=shortened");
    assert_ne!(
        baseline.len(),
        shortened.len(),
        "reason=levels_column_defect_would_be_caught"
    );
    // 元断言：两处缺陷态确实不同，防止恒真比较。
    assert_ne!(baseline, swapped, "reason=meta_swapped_not_baseline");
    assert_ne!(baseline, shortened, "reason=meta_shortened_not_baseline");
}

/// C3：构造一条指定等级与结构特征的逐等级真值行。
fn behavior_level(
    alias: &str,
    level: u8,
    patch: impl FnOnce(&mut AbilityLevelRow),
) -> AbilityLevelRow {
    let mut row = AbilityLevelRow {
        alias: alias.to_string(),
        level,
        ..Default::default()
    };
    patch(&mut row);
    row
}

#[test]
fn ability_behaviors_bits_are_independent() {
    let rows = vec![
        behavior_level("a", 1, |r| r.data[0] = 1),
        behavior_level("b", 1, |r| r.unit_id = "u".into()),
        behavior_level("c", 1, |r| r.buff_id = "b".into()),
        behavior_level("d", 1, |r| r.effect_id = "e".into()),
        behavior_level("e", 1, |r| r.area = 1),
        behavior_level("f", 1, |r| r.range = 1),
        behavior_level("g", 1, |r| r.duration = 1),
    ];
    let derived = parse_ability_behaviors(&rows);
    assert_eq!(derived.len(), 7, "reason=one_row_per_alias");
    let mask = |alias: &str| {
        derived
            .iter()
            .find(|row| row.alias == alias)
            .unwrap()
            .behavior_mask
    };
    assert_eq!(mask("a"), BEHAVIOR_BIT_DAMAGE);
    assert_eq!(mask("b"), BEHAVIOR_BIT_SUMMON_UNIT);
    assert_eq!(mask("c"), BEHAVIOR_BIT_DISPEL);
    assert_eq!(mask("d"), BEHAVIOR_BIT_REVEAL);
    assert_eq!(mask("e"), BEHAVIOR_BIT_AREA_DAMAGE);
    assert_eq!(mask("f"), BEHAVIOR_BIT_POINT_TARGET);
    assert_eq!(mask("g"), BEHAVIOR_BIT_CHANNEL);
    // 元断言：七个位互不相同，防止逐位断言恒真。
    let mut all = derived
        .iter()
        .map(|row| row.behavior_mask)
        .collect::<Vec<_>>();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 7, "reason=meta_bits_are_distinct");
}

#[test]
fn ability_behaviors_use_min_level_and_alias_order() {
    let rows = vec![
        behavior_level("b", 2, |r| r.unit_id = "u".into()),
        behavior_level("a", 1, |r| r.data[0] = 1),
        behavior_level("b", 1, |r| r.area = 1),
        behavior_level("b", 1, |r| r.targs_mask = 1),
    ];
    let derived = parse_ability_behaviors(&rows);
    assert_eq!(derived.len(), 2);
    assert_eq!(derived[0].alias, "a", "reason=alias_ascending");
    assert_eq!(derived[1].alias, "b");
    assert_eq!(
        derived[1].behavior_mask,
        BEHAVIOR_BIT_AREA_DAMAGE | BEHAVIOR_BIT_POINT_TARGET,
        "reason=min_level_rows_are_merged_not_later_levels"
    );
    assert_eq!(parse_ability_behaviors(&[]).len(), 0);
}

#[test]
fn ability_behaviors_are_truthless_neutral_and_not_hashed() {
    let rows = vec![behavior_level("a", 1, |_| {})];
    assert_eq!(
        parse_ability_behaviors(&rows).len(),
        0,
        "reason=no_features_no_row"
    );
    let table = ability_level_table("2", false);
    let tables = DefinitionTables {
        ability_data: Some(&table),
        destructibles: None,
        ..Default::default()
    };
    let mut derived = from_slk_tables(&tables).expect("reason=derive");
    assert!(!derived.ability_behaviors.is_empty());
    let before = derived.content_hash();
    derived.ability_behaviors.clear();
    assert_eq!(
        derived.content_hash(),
        before,
        "reason=behaviors_not_in_content_hash"
    );
    // 元断言：哈希不是恒等常数。
    let mut changed = derived.clone();
    changed.units.push(UnitDef::default());
    assert_ne!(
        changed.content_hash(),
        before,
        "reason=meta_hash_not_constant"
    );
}

#[test]
fn ability_behaviors_missing_column_defect_is_detected() {
    let baseline = parse_ability_behaviors(&[behavior_level("a", 1, |r| {
        r.unit_id = "u".into();
        r.data[0] = 1;
    })]);
    let defective = parse_ability_behaviors(&[behavior_level("a", 1, |r| r.data[0] = 1)]);
    assert_eq!(
        baseline[0].behavior_mask,
        BEHAVIOR_BIT_DAMAGE | BEHAVIOR_BIT_SUMMON_UNIT
    );
    assert_ne!(
        baseline[0].behavior_mask, defective[0].behavior_mask,
        "reason=missing_column_would_be_caught"
    );
    assert_ne!(baseline, defective, "reason=meta_defect_is_real");
}

/// C14 D1：本机合法导出 `targs1..4` 列只读统计的 27 个不同词面（合成对照锚）。
/// 其中 `ally` 是别名 key，归一到 `allies`、不占规范词位。
const LOCAL_TARGS_WORDS: &[&str] = &[
    "air",
    "alive",
    "ally",
    "ancient",
    "bridge",
    "dead",
    "debris",
    "enemy",
    "friend",
    "ground",
    "hero",
    "invu",
    "item",
    "mechanical",
    "neutral",
    "nonancient",
    "nonhero",
    "nonsapper",
    "notself",
    "organic",
    "player",
    "self",
    "structure",
    "tree",
    "vuln",
    "wall",
    "ward",
];

/// C14 D1 形态①：旧 FNV 词哈希折叠的缺陷态对照，仅测试内用于反例元断言，
/// 产品实现零 FNV、零明文词表保留。
fn legacy_fnv_mask(text: &str) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut mask = 0u64;
    for word in text.split(',') {
        let word = word.trim();
        if word.is_empty() || word == "-" || word == "_" {
            continue;
        }
        let mut hash = OFFSET;
        for byte in word.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(PRIME);
        }
        mask |= 1u64 << (hash % 64);
    }
    mask
}

/// 规范词按词表索引的期望稳定位。
fn canon_bit(word: &str) -> u64 {
    let index = TARGS_CANON_WORDS
        .iter()
        .position(|known| *known == word)
        .expect("reason=canon_word_present");
    1u64 << index
}

#[test]
fn targs_canon_words_are_alphabetical_unique_and_within_64_bits() {
    assert_eq!(
        TARGS_WORD_COUNT,
        TARGS_CANON_WORDS.len(),
        "reason=count_is_table_len"
    );
    assert_eq!(TARGS_WORD_COUNT, 29, "reason=canon_word_count");
    assert!(TARGS_WORD_COUNT <= 64, "reason=word_index_fits_u64");
    assert!(
        TARGS_CANON_WORDS.windows(2).all(|pair| pair[0] < pair[1]),
        "reason=table_is_alphabetical"
    );
    let unique: BTreeSet<&str> = TARGS_CANON_WORDS.iter().copied().collect();
    assert_eq!(unique.len(), TARGS_WORD_COUNT, "reason=no_duplicate_words");
    let bits: Vec<u64> = (0..TARGS_WORD_COUNT).map(|index| 1u64 << index).collect();
    let distinct: BTreeSet<u64> = bits.iter().copied().collect();
    assert_eq!(distinct.len(), bits.len(), "reason=no_bit_collision");
    for (index, word) in TARGS_CANON_WORDS.iter().enumerate() {
        assert_eq!(targs_mask(word), 1u64 << index, "reason=bit_is_index");
        assert_eq!(canon_bit(word), 1u64 << index, "reason=word_is_reversible");
    }
}

#[test]
fn targs_mask_maps_every_local_word_to_its_stable_bit() {
    assert_eq!(
        LOCAL_TARGS_WORDS.len(),
        27,
        "reason=local_export_word_count"
    );
    assert!(
        !TARGS_CANON_WORDS.contains(&"ally"),
        "reason=alias_key_is_not_canon_word"
    );
    assert_eq!(
        targs_mask("allies"),
        canon_bit("allies"),
        "reason=allies_bit_is_reversible"
    );
    assert_eq!(
        targs_mask("ally"),
        canon_bit("allies"),
        "reason=ally_normalizes_to_allies"
    );
    let mut bits: Vec<u64> = Vec::new();
    for word in LOCAL_TARGS_WORDS {
        let bit = targs_mask(word);
        assert_eq!(bit.count_ones(), 1, "reason=one_bit_per_word");
        if TARGS_CANON_WORDS.contains(word) {
            assert_eq!(bit, canon_bit(word), "reason=local_word_uses_index_bit");
            bits.push(bit);
        } else {
            assert_eq!(*word, "ally", "reason=only_alias_key_among_local_words");
            assert_eq!(bit, canon_bit("allies"), "reason=alias_key_uses_canon_bit");
        }
    }
    assert_eq!(bits.len(), 26, "reason=local_canon_word_count");
    let distinct: BTreeSet<u64> = bits.iter().copied().collect();
    assert_eq!(
        distinct.len(),
        bits.len(),
        "reason=local_canon_words_have_distinct_bits"
    );
}

#[test]
fn targs_aliases_point_to_canon_words_and_normalize() {
    assert_eq!(TARGS_ALIASES.len(), 19, "reason=alias_group_count");
    assert!(
        TARGS_ALIASES.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "reason=aliases_are_alphabetical"
    );
    for &(key, canon) in TARGS_ALIASES {
        assert!(
            TARGS_CANON_WORDS.contains(&canon),
            "reason=right_side_is_canon_word"
        );
        assert_eq!(canon_targs_word(key), canon, "reason=alias_lookup");
        assert_eq!(
            targs_mask(key),
            targs_mask(canon),
            "reason=alias_normalizes_to_canon"
        );
    }
    assert_eq!(
        targs_mask("INVULNERABLE, VULNERABLE"),
        canon_bit("invu") | canon_bit("vuln"),
        "reason=long_aliases"
    );
    assert_eq!(
        targs_mask("PLAYERUNITS"),
        canon_bit("player"),
        "reason=long_alias_player"
    );
    assert_eq!(
        targs_mask("ENEMIES"),
        canon_bit("enemy"),
        "reason=long_alias_enemy"
    );
    assert_eq!(
        targs_mask("alli, ally, ALLIES"),
        canon_bit("allies"),
        "reason=short_aliases_and_dedup"
    );
    for (alias, canon) in [
        ("enem", "enemy"),
        ("grou", "ground"),
        ("mech", "mechanical"),
        ("neut", "neutral"),
        ("nonh", "nonhero"),
        ("nots", "notself"),
        ("orga", "organic"),
        ("play", "player"),
        ("stru", "structure"),
        ("aliv", "alive"),
        ("debr", "debris"),
        ("terr", "terrain"),
    ] {
        assert_eq!(
            targs_mask(alias),
            canon_bit(canon),
            "reason=short_alias_normalizes"
        );
    }
    assert_eq!(
        canon_targs_word("ward"),
        "ward",
        "reason=unknown_alias_keeps_word"
    );
}

#[test]
fn targs_mask_lowercase_skip_and_dedup() {
    assert_eq!(
        targs_mask("AIR"),
        targs_mask("air"),
        "reason=lowercase_normalization"
    );
    assert_eq!(
        targs_mask("_, -, air, AIR, air"),
        targs_mask("air"),
        "reason=placeholders_skipped_and_dedup"
    );
    assert_eq!(
        targs_mask("ground,air"),
        targs_mask("air,ground"),
        "reason=stable_table_order"
    );
    assert_eq!(targs_mask("alpha,beta"), 0, "reason=unknown_words_skipped");
    assert_eq!(
        targs_mask("air,alpha"),
        targs_mask("air"),
        "reason=unknown_word_does_not_leak"
    );
    // 元断言：旧 FNV 折叠必失败、新实现必通过。
    assert_ne!(
        legacy_fnv_mask("alpha,beta"),
        0,
        "reason=legacy_fnv_would_encode_unknown_words"
    );
    assert_ne!(
        legacy_fnv_mask("alpha,beta"),
        targs_mask("alpha,beta"),
        "reason=meta_legacy_defect_is_real"
    );
}

#[test]
fn targs_mask_legacy_collision_groups_have_distinct_bits() {
    // C13 代码门实测的 5 组 FNV 跨类别碰撞：组内旧口径同位、新口径不同位。
    const GROUPS: &[&[&str]] = &[
        &["air", "self"],
        &["allies", "stru"],
        &["mech", "nonhero", "notself"],
        &["friend", "neut"],
        &["nonancient", "player"],
    ];
    for group in GROUPS {
        let legacy: BTreeSet<u64> = group.iter().map(|word| legacy_fnv_mask(word)).collect();
        assert_eq!(legacy.len(), 1, "reason=legacy_fnv_really_collides");
        let canonical: BTreeSet<u64> = group.iter().map(|word| targs_mask(word)).collect();
        assert_eq!(
            canonical.len(),
            group.len(),
            "reason=no_cross_category_collision"
        );
    }
}

#[test]
fn targs_mask_combines_words_by_bit_or() {
    assert_eq!(
        targs_mask("air,ground,friend"),
        canon_bit("air") | canon_bit("ground") | canon_bit("friend"),
        "reason=words_or_into_mask"
    );
    let rows = parse_ability_levels(Some(&ability_level_table("2", false))).expect("reason=derive");
    assert_eq!(
        rows[0].targs_mask,
        canon_bit("air") | canon_bit("ground"),
        "reason=targs1_column_or"
    );
    assert_eq!(
        rows[1].targs_mask,
        canon_bit("ground"),
        "reason=targs2_column_single"
    );
    let behaviors = parse_ability_behaviors(&rows);
    assert!(
        behaviors
            .iter()
            .any(|row| row.behavior_mask & BEHAVIOR_BIT_POINT_TARGET != 0),
        "reason=point_target_bit_unchanged"
    );
}

#[test]
fn targs_mask_empty_and_neutral_fixture_is_zero() {
    assert_eq!(targs_mask(""), 0, "reason=empty_text_is_zero");
    assert_eq!(
        targs_mask(" , _ , - ,,"),
        0,
        "reason=placeholders_only_is_zero"
    );
    let sparse = slk(
        r#"{"recordCount":1,"records":[{"alias":"ability_beta","levels":"1","DataA1":"5","targs1":""}]}"#,
    );
    let rows = parse_ability_levels(Some(&sparse)).expect("reason=sparse");
    assert_eq!(rows[0].targs_mask, 0, "reason=empty_targs_column_is_zero");
    assert_eq!(
        parse_ability_levels(None).expect("reason=no_table").len(),
        0,
        "reason=neutral_fixture"
    );
}

// ---------------------------------------------------------------------------
// ai-truth-definitions：造价 / 食物 / 建造时间 / 科技基础造价列同源回归。
// 对应 specs/ai-player-lockstep/spec.md 的「真值注入后各端定义同源」/
// 「缺源与资产边界」/「形态①反向验证」三个 Scenario 的内容层部分。
// fixture 全为内联合成数据：不含导出真值 / 原版字段名 / rawcode / 资产。
// ---------------------------------------------------------------------------

/// 六个真值列的合成期望值，刻意互不相同以便逐列定位串列 / 伪造。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TruthColumns {
    build_time: i64,
    gold_cost: i64,
    lumber_cost: i64,
    food_made: i64,
    food_used: i64,
    gold_cost_base: i64,
}

const TRUTH: TruthColumns = TruthColumns {
    build_time: 21,
    gold_cost: 135,
    lumber_cost: 40,
    food_made: 6,
    food_used: 3,
    gold_cost_base: 100,
};

/// 按 `EXPORT-YAML-SCHEMA.md` 标量约定把六列写成带引号字符串，并附一个
/// 未知列验证 schema 增长不破坏读取器。
fn truth_tables() -> (SlkTable, SlkTable) {
    let balance = slk(r#"{"recordCount":1,"records":[
        {"unitBalanceID":"U001","bldtm":"21","goldcost":"135","lumbercost":"40",
         "fmade":"6","fused":"3","futureColumn":"ignored"}
    ]}"#);
    let upgrade = slk(r#"{"recordCount":1,"records":[
        {"upgradeid":"G001","goldbase":"100","futureColumn":"ignored"}
    ]}"#);
    (balance, upgrade)
}

/// 从两张真实导出口径合成表构造冻结定义。
fn truth_definitions() -> FrozenDefinitions {
    let (balance, upgrade) = truth_tables();
    from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        upgrade_data: Some(&upgrade),
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=synthetic_truth_tables_parse")
}

/// 逐列一致性判据：六列 MUST 与合成 SLK 行完全相同、其余段保持中性。
fn truth_columns_match(defs: &FrozenDefinitions) -> bool {
    let [unit] = defs.units.as_slice() else {
        return false;
    };
    let [upgrade] = defs.upgrades.as_slice() else {
        return false;
    };
    unit.id == "U001"
        && unit.build_time == TRUTH.build_time
        && unit.gold_cost == TRUTH.gold_cost
        && unit.lumber_cost == TRUTH.lumber_cost
        && unit.food_made == TRUTH.food_made
        && unit.food_used == TRUTH.food_used
        && upgrade.id == "G001"
        && upgrade.gold_cost_base == TRUTH.gold_cost_base
        && defs.mechanisms == MechanismValues::default()
}

/// 六列各一个「改一列」变更器，供哈希敏感性判据使用。
fn truth_mutations() -> [(&'static str, fn(&mut FrozenDefinitions)); 6] {
    [
        ("build_time", |defs| defs.units[0].build_time += 1),
        ("gold_cost", |defs| defs.units[0].gold_cost += 1),
        ("lumber_cost", |defs| defs.units[0].lumber_cost += 1),
        ("food_made", |defs| defs.units[0].food_made += 1),
        ("food_used", |defs| defs.units[0].food_used += 1),
        ("gold_cost_base", |defs| {
            defs.upgrades[0].gold_cost_base += 1
        }),
    ]
}

/// 六列各一个「把该列归一回基线」擦除器，用来模拟漏接该列的哈希器。
fn truth_erasures() -> [(&'static str, fn(&mut FrozenDefinitions)); 6] {
    [
        ("build_time", |defs| {
            defs.units[0].build_time = TRUTH.build_time
        }),
        ("gold_cost", |defs| {
            defs.units[0].gold_cost = TRUTH.gold_cost
        }),
        ("lumber_cost", |defs| {
            defs.units[0].lumber_cost = TRUTH.lumber_cost
        }),
        ("food_made", |defs| {
            defs.units[0].food_made = TRUTH.food_made
        }),
        ("food_used", |defs| {
            defs.units[0].food_used = TRUTH.food_used
        }),
        ("gold_cost_base", |defs| {
            defs.upgrades[0].gold_cost_base = TRUTH.gold_cost_base
        }),
    ]
}

/// 哈希敏感性判据：六列任一改变 MUST 改变哈希，否则视为漏接哈希列。
fn truth_columns_hashed(
    hash: impl Fn(&FrozenDefinitions) -> u64,
    baseline: &FrozenDefinitions,
) -> bool {
    let before = hash(baseline);
    truth_mutations().iter().all(|(_, mutate)| {
        let mut changed = baseline.clone();
        mutate(&mut changed);
        hash(&changed) != before
    })
}

/// ① 解析往返：合成 SLK 行 → 内容层 `UnitDef` / `UpgradeDef` 逐项一致。
#[test]
fn truth_columns_round_trip_to_frozen_definitions() {
    let defs = truth_definitions();
    assert!(truth_columns_match(&defs), "reason=all_six_columns_match");
    let unit = &defs.units[0];
    assert_eq!(
        unit.build_time, TRUTH.build_time,
        "reason=bldtm_to_build_time"
    );
    assert_eq!(
        unit.gold_cost, TRUTH.gold_cost,
        "reason=goldcost_to_gold_cost"
    );
    assert_eq!(
        unit.lumber_cost, TRUTH.lumber_cost,
        "reason=lumbercost_to_lumber_cost"
    );
    assert_eq!(unit.food_made, TRUTH.food_made, "reason=fmade_to_food_made");
    assert_eq!(unit.food_used, TRUTH.food_used, "reason=fused_to_food_used");
    assert_eq!(
        defs.upgrades[0].gold_cost_base, TRUTH.gold_cost_base,
        "reason=goldbase_to_gold_cost_base"
    );
    // 未提供的列走显式默认，本层不解释游戏语义、不把浮点放进冻结定义。
    assert_eq!(unit.max_hp, 0, "reason=unlisted_integer_defaults_to_zero");
    assert_eq!(unit.speed, 0, "reason=unlisted_fixed_defaults_to_zero");
    assert!(defs.abilities.is_empty(), "reason=no_fabricated_abilities");
    assert!(defs.items.is_empty(), "reason=no_fabricated_items");
}

/// ① 旧合成列别名与 JSON 数字形式 MUST 解析出同一组真值与同一哈希。
#[test]
fn truth_columns_accept_legacy_aliases_and_number_forms() {
    let balance = slk(r#"{"records":[
        {"unitBalanceID":"U001","bldtm":21,"goldCost":135,"lumberCost":40,"fmade":"6","fused":"3"}
    ]}"#);
    let upgrade = slk(r#"{"records":[{"upgradeid":"G001","goldBase":100}]}"#);
    let defs = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        upgrade_data: Some(&upgrade),
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=alias_forms_parse");
    assert!(
        truth_columns_match(&defs),
        "reason=alias_and_number_forms_agree"
    );
    assert_eq!(
        defs.content_hash(),
        truth_definitions().content_hash(),
        "reason=same_truth_same_hash"
    );
}

/// ② `content_hash()` 对六列逐列敏感，同值重复逐字节一致。
#[test]
fn content_hash_is_sensitive_to_each_truth_column_and_repeatable() {
    let defs = truth_definitions();
    let first = defs.content_hash();
    assert_eq!(
        defs.content_hash(),
        first,
        "reason=repeatable_on_same_value"
    );
    assert_eq!(
        truth_definitions().content_hash(),
        first,
        "reason=repeatable_across_same_source"
    );
    for (column, mutate) in truth_mutations() {
        let mut changed = defs.clone();
        mutate(&mut changed);
        assert_ne!(
            changed.content_hash(),
            first,
            "reason={column}_enters_content_hash"
        );
    }
    assert!(
        truth_columns_hashed(FrozenDefinitions::content_hash, &defs),
        "reason=all_six_columns_are_hashed"
    );
    // 元断言：哈希不是恒等常数，防「全绿」退化成恒真。
    let mut unrelated = defs.clone();
    unrelated.units[0].max_hp += 1;
    assert_ne!(
        unrelated.content_hash(),
        first,
        "reason=meta_hash_not_constant"
    );
}

/// ③ 缺源 / 空表 / 空值哨兵时显式降级，既有中性夹具行为不变、不编造数值。
#[test]
fn missing_truth_sources_degrade_without_fabricating_values() {
    let empty = from_slk_tables(&DefinitionTables::default()).expect("reason=no_sources");
    assert_eq!(
        empty,
        FrozenDefinitions::default(),
        "reason=no_source_is_neutral"
    );

    let blank_balance = slk(r#"{"recordCount":0,"records":[]}"#);
    let blank_upgrade = slk(r#"{"recordCount":0,"records":[]}"#);
    let blank = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&blank_balance),
        upgrade_data: Some(&blank_upgrade),
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=empty_tables_parse");
    assert!(blank.units.is_empty(), "reason=empty_balance_no_units");
    assert!(blank.upgrades.is_empty(), "reason=empty_upgrade_no_rows");
    assert_eq!(
        blank.content_hash(),
        empty.content_hash(),
        "reason=empty_tables_keep_neutral_hash"
    );

    let sentinel = slk(r#"{"records":[
        {"unitBalanceID":"U001","bldtm":"-","goldcost":null,"lumbercost":"-",
         "fmade":null,"fused":"-"}
    ]}"#);
    let sentinel_upgrade = slk(r#"{"records":[{"upgradeid":"G001","goldbase":"-"}]}"#);
    let degraded = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&sentinel),
        upgrade_data: Some(&sentinel_upgrade),
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=sentinel_rows_parse");
    assert_eq!(
        degraded,
        FrozenDefinitions {
            units: vec![UnitDef {
                id: "U001".to_owned(),
                ..Default::default()
            }],
            upgrades: vec![UpgradeDef {
                id: "G001".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        },
        "reason=sentinel_degrades_to_explicit_defaults"
    );
    assert_eq!(
        degraded.mechanisms,
        MechanismValues::default(),
        "reason=mechanisms_stay_neutral"
    );

    // 既有中性夹具不因本批回归改变：六列仍为 0、哈希编码版本不变。
    let fixture = definitions(&full_tables()).expect("reason=legacy_fixture");
    let unit = &fixture.units[0];
    assert_eq!(unit.gold_cost, 0, "reason=fixture_gold_cost_neutral");
    assert_eq!(unit.lumber_cost, 0, "reason=fixture_lumber_cost_neutral");
    assert_eq!(unit.food_made, 0, "reason=fixture_food_made_neutral");
    assert_eq!(unit.food_used, 0, "reason=fixture_food_used_neutral");
    assert_eq!(unit.build_time, 0, "reason=fixture_build_time_neutral");
    assert_eq!(
        fixture.upgrades[0].gold_cost_base, 100,
        "reason=fixture_upgrade_goldbase_unchanged"
    );
    assert_eq!(CONTENT_HASH_SCHEMA, 3, "reason=hash_schema_not_bumped");
}

/// ③ 上游未知列由 serde 忽略，schema 增长不破坏读取器 / 不改变哈希。
#[test]
fn unknown_export_columns_are_ignored_by_reader_and_hash() {
    let with_extra = truth_definitions();
    let balance = slk(r#"{"recordCount":1,"records":[
        {"unitBalanceID":"U001","bldtm":"21","goldcost":"135","lumbercost":"40",
         "fmade":"6","fused":"3"}
    ]}"#);
    let upgrade = slk(r#"{"recordCount":1,"records":[{"upgradeid":"G001","goldbase":"100"}]}"#);
    let plain = from_slk_tables(&DefinitionTables {
        unit_balance: Some(&balance),
        upgrade_data: Some(&upgrade),
        destructibles: None,
        ..Default::default()
    })
    .expect("reason=plain_tables_parse");
    assert_eq!(
        plain, with_extra,
        "reason=unknown_column_not_in_definitions"
    );
    assert_eq!(
        plain.content_hash(),
        with_extra.content_hash(),
        "reason=unknown_column_not_in_hash"
    );
}

/// ④ 形态①反例元断言：伪造数值 / 漏接哈希列的缺陷态必判红、修复态必判绿。
#[test]
fn fabricated_values_and_missing_hash_columns_are_detected() {
    let defs = truth_definitions();
    // 修复态：解析逐列判据与哈希敏感性判据都通过。
    assert!(
        truth_columns_match(&defs),
        "reason=fixed_parse_state_passes"
    );
    assert!(
        truth_columns_hashed(FrozenDefinitions::content_hash, &defs),
        "reason=fixed_hash_state_passes"
    );

    // 缺陷态 A：读取器伪造数值（逐列 +1），逐列判据必判红。
    for (column, mutate) in truth_mutations() {
        let mut fabricated = defs.clone();
        mutate(&mut fabricated);
        assert_ne!(fabricated, defs, "reason=meta_fabrication_is_real_{column}");
        assert!(
            !truth_columns_match(&fabricated),
            "reason=fabricated_{column}_would_be_caught"
        );
    }

    // 缺陷态 B：哈希器漏接某一列（哈希前把该列归一回基线即等价不读该列），
    // 敏感性判据必判红；六列逐一漏接，证明判据不是只覆盖单列。
    for (column, erase) in truth_erasures() {
        let defective = |candidate: &FrozenDefinitions| {
            let mut erased = candidate.clone();
            erase(&mut erased);
            erased.content_hash()
        };
        assert!(
            !truth_columns_hashed(&defective, &defs),
            "reason=missing_hash_column_{column}_would_be_caught"
        );
        // 元断言：缺陷哈希不是恒等常数，防「判红」退化成恒真。
        let mut unrelated = defs.clone();
        unrelated.units[0].max_hp += 1;
        assert_ne!(
            defective(&unrelated),
            defective(&defs),
            "reason=meta_defect_hash_not_constant_{column}"
        );
    }
}

/// 真实形状的合成 `DestructableData` 表：三行、含未知列与非数字哨兵。
/// 只由内联合成文本构造，不读本机导出文件（ADR 0001）。
fn destructible_fixture() -> SlkTable {
    slk(r#"{"recordCount":3,"records":[
        {"DestructableID":"LTlt","targType":"tree","HP":"50","lumberRep":"0",
         "armor":"Wood","category":"T","futureColumn":true},
        {"DestructableID":"ATtr","targType":"tree","HP":25,"lumberRep":"10"},
        {"DestructableID":"ZDoor","targType":"","HP":"-","lumberRep":"-"}
    ]}"#)
}

/// 逐列判据：分类行必须与合成 fixture 的派生结果完全一致。
fn destructible_expected_rows() -> Vec<DestructableRow> {
    vec![
        DestructableRow {
            id: "ATtr".into(),
            targ_type: "tree".into(),
            hp: 25,
            lumber_rep: 10,
        },
        DestructableRow {
            id: "LTlt".into(),
            targ_type: "tree".into(),
            hp: 50,
            lumber_rep: 0,
        },
        DestructableRow {
            id: "ZDoor".into(),
            targ_type: String::new(),
            hp: 0,
            lumber_rep: 0,
        },
    ]
}

/// 真实形状的列派生正确、按 `id` 升序、上游未知列由 serde 忽略。
#[test]
fn destructible_rows_follow_real_slk_columns_and_sort_by_id() {
    let table = destructible_fixture();
    let defs = from_slk_tables(&DefinitionTables {
        destructibles: Some(&table),
        ..Default::default()
    })
    .expect("reason=destructible_table_must_parse");
    assert_eq!(
        defs.destructibles,
        destructible_expected_rows(),
        "reason=columns_derived_from_real_shape"
    );
    assert_eq!(
        defs.destructibles
            .iter()
            .map(|row| row.id.as_str())
            .collect::<Vec<_>>(),
        vec!["ATtr", "LTlt", "ZDoor"],
        "reason=sorted_by_id"
    );
    assert_eq!(
        defs.content_hash(),
        FrozenDefinitions::default().content_hash(),
        "reason=destructibles_not_in_content_hash"
    );
}

/// 重复主键 keep-first、空主键行跳过、未知列不改变结果。
#[test]
fn destructible_duplicate_ids_keep_first_and_empty_ids_are_skipped() {
    let plain = slk(r#"{"recordCount":1,"records":[
        {"DestructableID":"LTlt","targType":"tree","HP":"50","lumberRep":"0"}
    ]}"#);
    let noisy = slk(r#"{"recordCount":4,"records":[
        {"DestructableID":"LTlt","targType":"tree","HP":"50","lumberRep":"0"},
        {"DestructableID":"LTlt","targType":"fake","HP":"999","lumberRep":"999"},
        {"DestructableID":"","targType":"tree","HP":"1","lumberRep":"1"},
        {"targType":"tree","HP":"1","lumberRep":"1","futureColumn":"ignored"}
    ]}"#);
    let plain_defs = from_slk_tables(&DefinitionTables {
        destructibles: Some(&plain),
        ..Default::default()
    })
    .expect("reason=plain_table_must_parse");
    let noisy_defs = from_slk_tables(&DefinitionTables {
        destructibles: Some(&noisy),
        ..Default::default()
    })
    .expect("reason=noisy_table_must_parse");
    assert_eq!(
        noisy_defs, plain_defs,
        "reason=duplicates_and_empty_ids_ignored"
    );
    assert_eq!(noisy_defs.destructibles.len(), 1);
    assert_eq!(noisy_defs.destructibles[0].targ_type, "tree");
}

/// 缺表 / 空表 / 缺列 / 空值哨兵一律中性回落，哈希逐字节不变，且坏表仍报错。
#[test]
fn destructible_missing_or_degraded_tables_keep_neutral_state_and_hash() {
    let baseline = from_slk_tables(&DefinitionTables::default()).expect("reason=no_sources");
    assert_eq!(baseline, FrozenDefinitions::default());
    assert!(baseline.destructibles.is_empty());

    let empty = slk(r#"{"recordCount":0,"records":[]}"#);
    let blank_id = slk(r#"{"records":[{"targType":"tree","HP":"50","lumberRep":"0"}]}"#);
    let missing_cols = slk(r#"{"records":[{"DestructableID":"LTlt","futureColumn":true}]}"#);
    for table in [&empty, &blank_id, &missing_cols] {
        let defs = from_slk_tables(&DefinitionTables {
            destructibles: Some(table),
            ..Default::default()
        })
        .expect("reason=degraded_table_must_parse");
        assert_eq!(
            defs.content_hash(),
            baseline.content_hash(),
            "reason=degraded_table_keeps_neutral_hash"
        );
    }
    let empty_defs = from_slk_tables(&DefinitionTables {
        destructibles: Some(&empty),
        ..Default::default()
    })
    .expect("reason=empty_table_must_parse");
    assert!(
        empty_defs.destructibles.is_empty(),
        "reason=empty_table_no_rows"
    );
    assert_eq!(
        empty_defs, baseline,
        "reason=empty_table_keeps_neutral_state"
    );

    // 缺列不伪造真值：只保留主键，其余为显式中性默认。
    let defs = from_slk_tables(&DefinitionTables {
        destructibles: Some(&missing_cols),
        ..Default::default()
    })
    .expect("reason=missing_columns_must_parse");
    assert_eq!(
        defs.destructibles,
        vec![DestructableRow {
            id: "LTlt".into(),
            ..Default::default()
        }],
        "reason=missing_columns_degrade_to_explicit_defaults"
    );

    // 元断言：哈希判据不是恒真（哈希确实依赖其它冻结定义）。
    let mut unrelated = baseline.clone();
    unrelated.units.push(UnitDef {
        id: "U001".into(),
        ..Default::default()
    });
    assert_ne!(
        unrelated.content_hash(),
        baseline.content_hash(),
        "reason=meta_hash_is_not_constant"
    );

    // 边界校验仍生效：`recordCount` 不一致显式报错，不静默降级。
    let malformed = slk(r#"{"recordCount":7,"records":[{"DestructableID":"LTlt"}]}"#);
    let error = from_slk_tables(&DefinitionTables {
        destructibles: Some(&malformed),
        ..Default::default()
    })
    .expect_err("reason=record_count_mismatch_must_fail");
    assert_eq!(
        error,
        DefinitionError::InvalidTable(TableError::RecordCountMismatch {
            declared: 7,
            found: 1,
        }),
        "reason=boundary_validation_preserved"
    );
}

/// 形态①反例元断言：伪造分类列 / 让分类行混入哈希的缺陷态必判红。
#[test]
fn destructible_fabrication_and_hash_leak_are_detected() {
    let table = destructible_fixture();
    let fixed = from_slk_tables(&DefinitionTables {
        destructibles: Some(&table),
        ..Default::default()
    })
    .expect("reason=fixed_state_must_parse");
    // 修复态：逐列判据与「不纳入哈希」判据都通过。
    assert_eq!(
        fixed.destructibles,
        destructible_expected_rows(),
        "reason=fixed_parse_state_passes"
    );
    let absent = from_slk_tables(&DefinitionTables::default()).expect("reason=no_sources");
    assert_eq!(
        fixed.content_hash(),
        absent.content_hash(),
        "reason=fixed_hash_state_passes"
    );

    // 缺陷态 A：伪造任一分类列或凭空多一行，逐列判据必判红。
    let mutations: Vec<(&str, Box<dyn Fn(&mut FrozenDefinitions)>)> = vec![
        (
            "targ_type",
            Box::new(|defs: &mut FrozenDefinitions| {
                defs.destructibles[1].targ_type = "wall".into();
            }),
        ),
        (
            "hp",
            Box::new(|defs: &mut FrozenDefinitions| defs.destructibles[1].hp += 1),
        ),
        (
            "lumber_rep",
            Box::new(|defs: &mut FrozenDefinitions| defs.destructibles[1].lumber_rep += 1),
        ),
        (
            "extra_row",
            Box::new(|defs: &mut FrozenDefinitions| {
                defs.destructibles.push(DestructableRow::default());
            }),
        ),
    ];
    for (column, mutate) in mutations {
        let mut fabricated = fixed.clone();
        mutate(&mut fabricated);
        assert_ne!(
            fabricated, fixed,
            "reason=meta_fabrication_is_real_{column}"
        );
        assert_ne!(
            fabricated.destructibles,
            destructible_expected_rows(),
            "reason=fabricated_{column}_would_be_caught"
        );
    }

    // 缺陷态 B：假设实现把分类行纳入内容层哈希（等价泄漏哈希模拟）。
    // 「注入后哈希不变」的判据在缺陷态必判红，且泄漏哈希不是恒等常数。
    let leaked_hash = |defs: &FrozenDefinitions| {
        let mut hash = defs.content_hash();
        for row in &defs.destructibles {
            for byte in row.id.bytes().chain(row.targ_type.bytes()) {
                hash = (hash ^ byte as u64).wrapping_mul(FNV_PRIME);
            }
            hash = (hash ^ row.hp as u64).wrapping_mul(FNV_PRIME);
            hash = (hash ^ row.lumber_rep as u64).wrapping_mul(FNV_PRIME);
        }
        hash
    };
    assert_ne!(
        leaked_hash(&fixed),
        leaked_hash(&absent),
        "reason=meta_hash_leak_would_be_caught"
    );
    let mut unrelated = absent.clone();
    unrelated.units.push(UnitDef {
        id: "U001".into(),
        ..Default::default()
    });
    assert_ne!(
        leaked_hash(&unrelated),
        leaked_hash(&absent),
        "reason=meta_leak_hash_not_constant"
    );
}
