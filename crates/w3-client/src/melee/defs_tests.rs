use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::input::derive_movability;

/// `units` 类别定义编号全集（既有 6 个基线 + 分段 + P8.1 人族六类 +
/// P8.2 兽族六类 + P8.5b T2 需求链单位 + P8.5c 合成野怪单位 +
/// P8.5d 商店 / 回城目标真实单位定义 + P9 不死 `3xx` / 暗夜 `4xx`
/// 双族最小集）。
fn all_unit_ids() -> Vec<DefId> {
    vec![
        PEASANT,
        SOLDIER,
        TOWN_HALL,
        BARRACKS,
        GOLD_MINE,
        TREE,
        HUMAN_PEASANT,
        HUMAN_SOLDIER,
        HUMAN_TOWN_HALL,
        HUMAN_BARRACKS,
        HUMAN_RANGED,
        HUMAN_SIEGE,
        HUMAN_FARM,
        HUMAN_ALTAR,
        HUMAN_SMITHY,
        HUMAN_HERO,
        ORC_PEASANT,
        ORC_SOLDIER,
        ORC_TOWN_HALL,
        ORC_BARRACKS,
        ORC_RANGED,
        ORC_SIEGE,
        ORC_FARM,
        ORC_ALTAR,
        ORC_SMITHY,
        ORC_HERO,
        NEUTRAL_GOLD_MINE,
        NEUTRAL_TREE,
        UNDEAD_PEASANT,
        UNDEAD_SOLDIER,
        UNDEAD_TOWN_HALL,
        UNDEAD_BARRACKS,
        UNDEAD_RANGED,
        UNDEAD_SIEGE,
        UNDEAD_FARM,
        UNDEAD_ALTAR,
        UNDEAD_SMITHY,
        UNDEAD_HERO,
        NIGHT_ELF_PEASANT,
        NIGHT_ELF_SOLDIER,
        NIGHT_ELF_TOWN_HALL,
        NIGHT_ELF_BARRACKS,
        NIGHT_ELF_RANGED,
        NIGHT_ELF_SIEGE,
        NIGHT_ELF_FARM,
        NIGHT_ELF_ALTAR,
        NIGHT_ELF_SMITHY,
        NIGHT_ELF_HERO,
        NIGHT_ELF_ANCIENT_UPROOTED,
        TIER2_UNIT,
        CREEP_UNIT,
        SHOP_DEF,
        TOWN_HALL_PORTAL_DEF,
    ]
}

/// P8.1 人族新类别 `DefId`（供分段 / 唯一性 / 内容敏感性回归复用）。
const HUMAN_NEW_UNIT_IDS: [DefId; 6] = [
    HUMAN_RANGED,
    HUMAN_SIEGE,
    HUMAN_FARM,
    HUMAN_ALTAR,
    HUMAN_SMITHY,
    HUMAN_HERO,
];

/// P8.1 新增建筑（MUST `speed_raw == 0`，R1.4 / R13.6）。
const HUMAN_NEW_BUILDING_IDS: [DefId; 3] = [HUMAN_FARM, HUMAN_ALTAR, HUMAN_SMITHY];

/// P8.2 兽族新类别 `DefId`（供分段 / 唯一性 / 内容敏感性回归复用）。
const ORC_NEW_UNIT_IDS: [DefId; 6] = [
    ORC_RANGED, ORC_SIEGE, ORC_FARM, ORC_ALTAR, ORC_SMITHY, ORC_HERO,
];

/// P8.2 兽族新增建筑（MUST `speed_raw == 0`，R1.4 / R13.6）。
const ORC_NEW_BUILDING_IDS: [DefId; 3] = [ORC_FARM, ORC_ALTAR, ORC_SMITHY];

/// 四族英雄主动技能（类别内唯一 ID，供内容敏感性 / EffectKind 回归复用）。
const NEW_ABILITY_IDS: [DefId; 4] = [
    HERO_ABILITY,
    ORC_HERO_ABILITY,
    UNDEAD_HERO_ABILITY,
    NIGHT_ELF_HERO_ABILITY,
];

/// P9 不死段新类别 `DefId`（供分段 / 唯一性 / 内容敏感性回归复用）。
const UNDEAD_NEW_UNIT_IDS: [DefId; 10] = [
    UNDEAD_PEASANT,
    UNDEAD_SOLDIER,
    UNDEAD_TOWN_HALL,
    UNDEAD_BARRACKS,
    UNDEAD_RANGED,
    UNDEAD_SIEGE,
    UNDEAD_FARM,
    UNDEAD_ALTAR,
    UNDEAD_SMITHY,
    UNDEAD_HERO,
];

/// P9 暗夜段新类别 `DefId`（含拔根态古树，供分段 / 内容敏感性回归复用）。
const NIGHT_ELF_NEW_UNIT_IDS: [DefId; 11] = [
    NIGHT_ELF_PEASANT,
    NIGHT_ELF_SOLDIER,
    NIGHT_ELF_TOWN_HALL,
    NIGHT_ELF_BARRACKS,
    NIGHT_ELF_RANGED,
    NIGHT_ELF_SIEGE,
    NIGHT_ELF_FARM,
    NIGHT_ELF_ALTAR,
    NIGHT_ELF_SMITHY,
    NIGHT_ELF_HERO,
    NIGHT_ELF_ANCIENT_UPROOTED,
];

/// P9 不死新增建筑（MUST `speed_raw == 0`，R1.4 / R13.6）。
const UNDEAD_NEW_BUILDING_IDS: [DefId; 5] = [
    UNDEAD_TOWN_HALL,
    UNDEAD_BARRACKS,
    UNDEAD_FARM,
    UNDEAD_ALTAR,
    UNDEAD_SMITHY,
];

/// P9 暗夜新增建筑（扎根态，MUST `speed_raw == 0`，R1.2 / R1.4 / R13.6）。
const NIGHT_ELF_NEW_BUILDING_IDS: [DefId; 5] = [
    NIGHT_ELF_TOWN_HALL,
    NIGHT_ELF_BARRACKS,
    NIGHT_ELF_FARM,
    NIGHT_ELF_ALTAR,
    NIGHT_ELF_SMITHY,
];

/// P8.5b T2 需求链真实单位（供内容敏感性回归复用）。
const TIER2_NEW_UNIT_IDS: [DefId; 1] = [TIER2_UNIT];

/// P8.5c 合成野怪单位（供内容敏感性回归复用）。
const CREEP_NEW_UNIT_IDS: [DefId; 1] = [CREEP_UNIT];

/// P8.5d 商店 / 回城目标真实单位定义（供内容敏感性回归复用）。
const ITEM_SHOP_NEW_UNIT_IDS: [DefId; 2] = [SHOP_DEF, TOWN_HALL_PORTAL_DEF];

/// 新增升级定义编号全集（P8.1 / P8.2 + P8.5b T2 需求链科技 +
/// P9 不死 / 暗夜攻防升级）。
const NEW_UPGRADE_IDS: [DefId; 9] = [
    UPGRADE_WEAPONS,
    UPGRADE_ARMOR,
    ORC_UPGRADE_WEAPONS,
    ORC_UPGRADE_ARMOR,
    TIER2_TECH,
    UNDEAD_UPGRADE_WEAPONS,
    UNDEAD_UPGRADE_ARMOR,
    NIGHT_ELF_UPGRADE_WEAPONS,
    NIGHT_ELF_UPGRADE_ARMOR,
];

/// 新增 `UnitDef` 编号全集（P8.1 / P8.2 新类别 + P8.5b T2 需求链单位 +
/// P8.5c 合成野怪单位 + P8.5d 商店 / 回城目标真实单位定义 +
/// P9 不死 / 暗夜双族最小集）。
fn new_unit_ids() -> Vec<DefId> {
    HUMAN_NEW_UNIT_IDS
        .iter()
        .chain(ORC_NEW_UNIT_IDS.iter())
        .chain(UNDEAD_NEW_UNIT_IDS.iter())
        .chain(NIGHT_ELF_NEW_UNIT_IDS.iter())
        .chain(TIER2_NEW_UNIT_IDS.iter())
        .chain(CREEP_NEW_UNIT_IDS.iter())
        .chain(ITEM_SHOP_NEW_UNIT_IDS.iter())
        .copied()
        .collect()
}

#[test]
fn definitions_cover_all_kinds_and_are_stable() {
    let defs = synthetic_definitions();
    // 既有 32 个基线 / 分段定义 + P9 不死 10 类 + 暗夜 11 类（含拔根古树）。
    assert_eq!(defs.units().len(), 53, "reason=definition_count");
    assert!(defs.units().contains_key(&PEASANT));
    assert!(defs.units().contains_key(&SOLDIER));
    assert!(defs.units().contains_key(&TOWN_HALL));
    assert!(defs.units().contains_key(&BARRACKS));
    assert!(defs.units().contains_key(&GOLD_MINE));
    assert!(defs.units().contains_key(&TREE));
    for id in HUMAN_NEW_UNIT_IDS {
        assert!(
            defs.units().contains_key(&id),
            "reason=missing_human_new_unit id={id}"
        );
    }
    for id in ORC_NEW_UNIT_IDS {
        assert!(
            defs.units().contains_key(&id),
            "reason=missing_orc_new_unit id={id}"
        );
    }
    // P9 双族定义齐备（Q1'）：不死 / 暗夜最小集全部登记为真实 `UnitDef`。
    for id in UNDEAD_NEW_UNIT_IDS {
        assert!(
            defs.units().contains_key(&id),
            "reason=missing_undead_new_unit id={id}"
        );
    }
    for id in NIGHT_ELF_NEW_UNIT_IDS {
        assert!(
            defs.units().contains_key(&id),
            "reason=missing_night_elf_new_unit id={id}"
        );
    }
    assert!(defs.units().contains_key(&TIER2_UNIT));
    assert!(defs.units().contains_key(&CREEP_UNIT));
    assert!(
        defs.units().contains_key(&SHOP_DEF),
        "reason=shop_unit_registered"
    );
    assert!(
        defs.units().contains_key(&TOWN_HALL_PORTAL_DEF),
        "reason=portal_town_hall_unit_registered"
    );
    assert!(
        defs.is_creep(CREEP_UNIT),
        "reason=creep_category_registered"
    );
    assert!(
        defs.is_ground_item(CREEP_ITEM_ALWAYS),
        "reason=always_drop_category_registered"
    );
    assert!(
        defs.is_ground_item(CREEP_ITEM_CHOICE),
        "reason=choice_drop_category_registered"
    );
    assert!(
        defs.camp_script(CREEP_CAMP_SCRIPT).is_some(),
        "reason=camp_script_registered"
    );
    assert!(
        defs.drop_table(CREEP_DROP_TABLE).is_some(),
        "reason=drop_table_registered"
    );
    let tier2_unit = defs
        .units()
        .get(&TIER2_UNIT)
        .expect("reason=missing_tier2_unit_def");
    assert!(
        tier2_unit.train_frames > 1,
        "reason=tier2_unit_train_frames"
    );
    assert!(defs.abilities().contains_key(&ABILITY));
    assert!(defs.abilities().contains_key(&HERO_ABILITY));
    assert!(defs.abilities().contains_key(&ORC_HERO_ABILITY));
    // P9 双族英雄主动技能登记为真实 `AbilityDef`（走既有 `Cast`）。
    for id in [UNDEAD_HERO_ABILITY, NIGHT_ELF_HERO_ABILITY] {
        assert!(
            defs.abilities().contains_key(&id),
            "reason=missing_p9_hero_ability id={id}"
        );
    }
    assert!(defs.items().contains_key(&ITEM));
    for id in [
        ITEM_SHOP_CONSUMABLE,
        TOWN_PORTAL_ITEM,
        ITEM_SHOP_PERMANENT,
        ITEM_SHOP_DROP_CONSUMABLE,
        ITEM_SHOP_DROP_PERMANENT,
    ] {
        assert!(
            defs.items().contains_key(&id),
            "reason=item_shop_item_def_registered id={id}"
        );
    }
    assert!(
        defs.item_shop().shop(SHOP_ID).is_some(),
        "reason=shop_fixture_registered"
    );
    assert!(
        defs.item_shop().is_shop_def(SHOP_DEF),
        "reason=shop_definition_category_registered"
    );
    assert!(
        defs.item_shop().is_town_hall_def(TOWN_HALL_PORTAL_DEF),
        "reason=portal_town_hall_definition_category_registered"
    );
    assert!(
        defs.item_shop().is_town_portal_item(TOWN_PORTAL_ITEM),
        "reason=town_portal_item_category_registered"
    );
    assert!(
        defs.item_shop().shelf(SHELF_TOWN_PORTAL).is_some(),
        "reason=town_portal_shelf_registered"
    );
    assert!(
        defs.is_ground_item(ITEM_SHOP_DROP_CONSUMABLE)
            && defs.is_ground_item(ITEM_SHOP_DROP_PERMANENT),
        "reason=item_shop_drop_categories_registered"
    );
    assert_eq!(defs.items().len(), 6, "reason=item_definition_count");
    assert!(defs.upgrades().contains_key(&UPGRADE));
    assert!(defs.upgrades().contains_key(&UPGRADE_WEAPONS));
    assert!(defs.upgrades().contains_key(&UPGRADE_ARMOR));
    assert!(defs.upgrades().contains_key(&ORC_UPGRADE_WEAPONS));
    assert!(defs.upgrades().contains_key(&ORC_UPGRADE_ARMOR));
    assert!(defs.upgrades().contains_key(&TIER2_TECH));
    // P9 双族各两项攻防升级登记为真实 `UpgradeDef`（走既有 `Research`）。
    for id in [
        UNDEAD_UPGRADE_WEAPONS,
        UNDEAD_UPGRADE_ARMOR,
        NIGHT_ELF_UPGRADE_WEAPONS,
        NIGHT_ELF_UPGRADE_ARMOR,
    ] {
        assert!(
            defs.upgrades().contains_key(&id),
            "reason=missing_p9_upgrade id={id}"
        );
    }
    let tier2_tech = defs
        .upgrades()
        .get(&TIER2_TECH)
        .expect("reason=missing_tier2_tech_def");
    assert!(
        tier2_tech.research_frames > 1 && tier2_tech.damage_mod > 0 && tier2_tech.hp_mod > 0,
        "reason=tier2_tech_settles"
    );
    assert_eq!(defs.abilities().len(), 5);
    assert_eq!(defs.upgrades().len(), 10);
    assert_eq!(defs, synthetic_definitions());
}

#[test]
fn units_def_ids_are_globally_unique_and_segmented() {
    check_def_id_uniqueness_and_constants();
    check_def_id_segments();
    check_p9_namespaces();
}

fn check_def_id_uniqueness_and_constants() {
    let ids = all_unit_ids();
    let unique: BTreeSet<DefId> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "units 类别 DefId 必须全局唯一");

    // 分段只约束 units 类别：三个非 units 类别沿用类别内唯一 ID；
    // P8.1 / P8.2 新增技能 / 升级取类别内唯一 ID，不占 `1xx` / `2xx` 段位。
    // P8.5b tier 需求链另用独立 `8xxx` 段真实定义，P8.5c 野怪 / 道具
    // 再用 `9xxx` 段，均不与两族 / 中立资源段冲突。
    assert_eq!(ABILITY, 10);
    assert_eq!(HERO_ABILITY, 11);
    assert_eq!(ORC_HERO_ABILITY, 12);
    assert_eq!(UNDEAD_HERO_ABILITY, 13);
    assert_eq!(NIGHT_ELF_HERO_ABILITY, 14);
    assert_eq!(UPGRADE, 20);
    assert_eq!(UPGRADE_WEAPONS, 21);
    assert_eq!(UPGRADE_ARMOR, 22);
    assert_eq!(ORC_UPGRADE_WEAPONS, 23);
    assert_eq!(ORC_UPGRADE_ARMOR, 24);
    assert_eq!(UNDEAD_UPGRADE_WEAPONS, 25);
    assert_eq!(UNDEAD_UPGRADE_ARMOR, 26);
    assert_eq!(NIGHT_ELF_UPGRADE_WEAPONS, 27);
    assert_eq!(NIGHT_ELF_UPGRADE_ARMOR, 28);
    assert_eq!(ITEM, 30);
    let category_ids = [
        ABILITY,
        HERO_ABILITY,
        ORC_HERO_ABILITY,
        UNDEAD_HERO_ABILITY,
        NIGHT_ELF_HERO_ABILITY,
        UPGRADE,
        UPGRADE_WEAPONS,
        UPGRADE_ARMOR,
        ORC_UPGRADE_WEAPONS,
        ORC_UPGRADE_ARMOR,
        UNDEAD_UPGRADE_WEAPONS,
        UNDEAD_UPGRADE_ARMOR,
        NIGHT_ELF_UPGRADE_WEAPONS,
        NIGHT_ELF_UPGRADE_ARMOR,
        ITEM,
        TIER2_TECH,
        CREEP_ITEM_ALWAYS,
        CREEP_ITEM_CHOICE,
        SHOP_DEF,
        TOWN_HALL_PORTAL_DEF,
        ITEM_SHOP_CONSUMABLE,
        TOWN_PORTAL_ITEM,
        ITEM_SHOP_PERMANENT,
        ITEM_SHOP_DROP_CONSUMABLE,
        ITEM_SHOP_DROP_PERMANENT,
    ];
    let category_unique: BTreeSet<DefId> = category_ids.into_iter().collect();
    assert_eq!(
        category_unique.len(),
        category_ids.len(),
        "reason=category_internal_ids_must_be_unique"
    );
}

fn check_def_id_segments() {
    // 既有 6 个基线定义保持原值，分段常量不得与之冲突。
    let baseline: BTreeSet<DefId> = [1, 2, 3, 4, 5, 6].into_iter().collect();
    // P8.5b 两条 T2 需求链真实定义落在独立 `8xxx` 段，且不与基线冲突。
    assert!(
        (8000..9000).contains(&TIER2_UNIT),
        "reason=tier2_unit_independent_segment"
    );
    assert!(
        (8000..9000).contains(&TIER2_TECH),
        "reason=tier2_tech_independent_segment"
    );
    assert!(
        !baseline.contains(&TIER2_UNIT) && !baseline.contains(&TIER2_TECH),
        "reason=tier2_ids_not_baseline"
    );
    // P8.5c 野怪 / 道具 DefId 落在独立 `9xxx` 段，不与基线 / `8xxx` /
    // `9_101` 测试常量重合；道具只登记类别与掉落表，不属于 units 类别。
    assert!(
        (9000..10_000).contains(&CREEP_UNIT),
        "reason=creep_unit_independent_segment"
    );
    assert!(
        (9000..10_000).contains(&CREEP_ITEM_ALWAYS) && (9000..10_000).contains(&CREEP_ITEM_CHOICE),
        "reason=drop_defs_independent_segment"
    );
    assert!(
        !baseline.contains(&CREEP_UNIT),
        "reason=creep_id_not_baseline"
    );
    let segmented = [
        HUMAN_PEASANT,
        HUMAN_SOLDIER,
        HUMAN_TOWN_HALL,
        HUMAN_BARRACKS,
        HUMAN_RANGED,
        HUMAN_SIEGE,
        HUMAN_FARM,
        HUMAN_ALTAR,
        HUMAN_SMITHY,
        HUMAN_HERO,
        ORC_PEASANT,
        ORC_SOLDIER,
        ORC_TOWN_HALL,
        ORC_BARRACKS,
        ORC_RANGED,
        ORC_SIEGE,
        ORC_FARM,
        ORC_ALTAR,
        ORC_SMITHY,
        ORC_HERO,
        UNDEAD_PEASANT,
        UNDEAD_SOLDIER,
        UNDEAD_TOWN_HALL,
        UNDEAD_BARRACKS,
        UNDEAD_RANGED,
        UNDEAD_SIEGE,
        UNDEAD_FARM,
        UNDEAD_ALTAR,
        UNDEAD_SMITHY,
        UNDEAD_HERO,
        NIGHT_ELF_PEASANT,
        NIGHT_ELF_SOLDIER,
        NIGHT_ELF_TOWN_HALL,
        NIGHT_ELF_BARRACKS,
        NIGHT_ELF_RANGED,
        NIGHT_ELF_SIEGE,
        NIGHT_ELF_FARM,
        NIGHT_ELF_ALTAR,
        NIGHT_ELF_SMITHY,
        NIGHT_ELF_HERO,
        NIGHT_ELF_ANCIENT_UPROOTED,
        NEUTRAL_GOLD_MINE,
        NEUTRAL_TREE,
        CREEP_UNIT,
    ];
    assert!(
        segmented.iter().all(|id| !baseline.contains(id)),
        "分段 DefId 不得与既有 6 个 UnitDef 冲突"
    );

    // 段位分配：人族 1xx（含 P8.1 六类）/ 兽族 2xx（含 P8.2 六类）/
    // 中立资源 9xx。P8.2 新 ID 落在 205..210、不与 201..204 冲突。
    for id in [
        HUMAN_PEASANT,
        HUMAN_SOLDIER,
        HUMAN_TOWN_HALL,
        HUMAN_BARRACKS,
        HUMAN_RANGED,
        HUMAN_SIEGE,
        HUMAN_FARM,
        HUMAN_ALTAR,
        HUMAN_SMITHY,
        HUMAN_HERO,
    ] {
        assert!((100..200).contains(&id), "人族段应落在 1xx: {id}");
    }
    for id in [
        ORC_PEASANT,
        ORC_SOLDIER,
        ORC_TOWN_HALL,
        ORC_BARRACKS,
        ORC_RANGED,
        ORC_SIEGE,
        ORC_FARM,
        ORC_ALTAR,
        ORC_SMITHY,
        ORC_HERO,
    ] {
        assert!((200..300).contains(&id), "兽族段应落在 2xx: {id}");
    }
    for id in UNDEAD_NEW_UNIT_IDS {
        assert!((300..400).contains(&id), "不死段应落在 3xx: {id}");
    }
    for id in NIGHT_ELF_NEW_UNIT_IDS {
        assert!((400..500).contains(&id), "暗夜段应落在 4xx: {id}");
    }
    for id in [NEUTRAL_GOLD_MINE, NEUTRAL_TREE] {
        assert!((900..1000).contains(&id), "中立资源段应落在 9xx: {id}");
    }
}

fn check_p9_namespaces() {
    let category_ids = [
        ABILITY,
        HERO_ABILITY,
        ORC_HERO_ABILITY,
        UNDEAD_HERO_ABILITY,
        NIGHT_ELF_HERO_ABILITY,
        UPGRADE,
        UPGRADE_WEAPONS,
        UPGRADE_ARMOR,
        ORC_UPGRADE_WEAPONS,
        ORC_UPGRADE_ARMOR,
        UNDEAD_UPGRADE_WEAPONS,
        UNDEAD_UPGRADE_ARMOR,
        NIGHT_ELF_UPGRADE_WEAPONS,
        NIGHT_ELF_UPGRADE_ARMOR,
        ITEM,
        TIER2_TECH,
        CREEP_ITEM_ALWAYS,
        CREEP_ITEM_CHOICE,
        SHOP_DEF,
        TOWN_HALL_PORTAL_DEF,
        ITEM_SHOP_CONSUMABLE,
        TOWN_PORTAL_ITEM,
        ITEM_SHOP_PERMANENT,
        ITEM_SHOP_DROP_CONSUMABLE,
        ITEM_SHOP_DROP_PERMANENT,
    ];
    // P9 五段分段唯一性（Q1' / Q5'）：四族 + 中立五段两两不重叠、
    // 每段区间内 DefId 唯一，且新段 MUST NOT 混入 `8xxx` / `9xxx` /
    // 道具 / 按钮 `70_000` / 槽位 `1_000_000` 命名空间。
    let race_segments: [(DefId, DefId); 4] = [(100, 200), (200, 300), (300, 400), (400, 500)];
    for (index, (lo, hi)) in race_segments.iter().enumerate() {
        for (other_lo, other_hi) in race_segments.iter().skip(index + 1) {
            assert!(
                hi <= other_lo || other_hi <= lo,
                "reason=race_segments_must_not_overlap lo={lo} hi={hi}"
            );
        }
    }
    for id in UNDEAD_NEW_UNIT_IDS
        .iter()
        .chain(NIGHT_ELF_NEW_UNIT_IDS.iter())
    {
        assert!(
            (300..500).contains(id),
            "reason=p9_def_must_not_mix_into_8xxx_9xxx id={id}"
        );
        assert_ne!(
            *id, TIER2_UNIT,
            "reason=p9_def_must_not_collide_tier2_unit id={id}"
        );
        assert_ne!(
            *id, TIER2_TECH,
            "reason=p9_def_must_not_collide_tier2_tech id={id}"
        );
        assert_ne!(
            *id, TOWN_HALL_PORTAL_DEF,
            "reason=p9_def_must_not_collide_portal_def id={id}"
        );
    }
    // 命名空间逐一核对（Q5'）：P9 新段 `300..500` 与全部既有
    // `units` 段 / 类别内唯一 ID / `8xxx` / `9xxx` / 按钮 `70_000` /
    // 槽位 `1_000_000` 命名空间不重叠。既有 `category_ids` 里
    // `SHOP_DEF` / `TOWN_HALL_PORTAL_DEF` 等跨类别共用同一 DefId，
    // 故此处只做区间互斥核对，不把它们与 `all_unit_ids()` 串联去重。
    let reserved_ids: [DefId; 6] = [
        SHOP_DEF,
        TOWN_HALL_PORTAL_DEF,
        TIER2_UNIT,
        TIER2_TECH,
        CREEP_UNIT,
        CREEP_ITEM_ALWAYS,
    ];
    for id in UNDEAD_NEW_UNIT_IDS
        .iter()
        .chain(NIGHT_ELF_NEW_UNIT_IDS.iter())
    {
        for reserved in reserved_ids.iter() {
            assert_ne!(
                id, reserved,
                "reason=p9_def_collides_reserved_namespace id={id} reserved={reserved}"
            );
        }
        assert!(
            !category_ids.contains(id),
            "reason=p9_def_collides_category_id id={id}"
        );
        // 按钮命名空间 `70_000` 与槽位命名空间 `1_000_000`：
        // P9 新段落在 `300..500`，与二者互不相交。
        assert!(
            !(70_000..70_100).contains(id) && !(1_000_000..1_000_100).contains(id),
            "reason=p9_def_collides_button_or_slot_namespace id={id}"
        );
    }
    // 五段分段唯一性：四族段共 10×4 个新类别 DefId 全局唯一。
    let p9_ids: BTreeSet<DefId> = UNDEAD_NEW_UNIT_IDS
        .iter()
        .chain(NIGHT_ELF_NEW_UNIT_IDS.iter())
        .copied()
        .collect();
    assert_eq!(
        p9_ids.len(),
        UNDEAD_NEW_UNIT_IDS.len() + NIGHT_ELF_NEW_UNIT_IDS.len(),
        "reason=p9_five_segments_unique"
    );
}

#[test]
fn defs_hash_is_fixed_and_content_sensitive() {
    let a = synthetic_definitions();
    let b = synthetic_definitions();
    assert_eq!(
        a.content_hash(),
        b.content_hash(),
        "构造可重复、defs_hash 固定"
    );
    assert_eq!(a, b);

    // 少一个分段单位即改变内容哈希（天然覆盖分段定义差异，不新增字段）。
    let mut units: Vec<(DefId, UnitDef)> = a
        .units()
        .iter()
        .map(|(&id, &def)| (id, def))
        .filter(|(id, _)| *id != ORC_PEASANT)
        .collect();
    units.sort_by_key(|(id, _)| *id);
    let smaller = FrozenDefinitions::new(
        units,
        a.abilities()
            .iter()
            .map(|(&id, d)| (id, d.clone()))
            .collect(),
        a.items().iter().map(|(&id, &d)| (id, d)).collect(),
        a.upgrades().iter().map(|(&id, &d)| (id, d)).collect(),
    )
    .unwrap()
    // P8.5a：反向验证的重建定义 MUST 与正式定义同源登记复活段，
    // 否则 `FrozenDefinitions::new` 的类别集合为空会让 `assert_ne!` 恒真、
    // 稀释「少一个单位即改哈希」的判别力（CODEBUDDY §5 / 不静默降级）。
    // P8.5b：四张定义表均从 `a` 的公开 getter 克隆，新增 8101 / 8102
    // 真实定义自动同源；再同源登记主城升级段，避免冻结常量 / 类别 / 需求链
    // 差异让「少一个单位即改哈希」恒真、稀释反向验证判别力（CODEBUDDY §5）。
    // P8.5c：野怪营地段同样同源登记，使缺陷态仍只差「少一个单位」。
    .with_hero_revive(
        *a.revive_constants(),
        a.altar_defs().clone(),
        a.hero_defs().clone(),
    )
    .with_town_hall_upgrade(
        *a.town_hall_constants(),
        a.town_hall_defs().clone(),
        a.tier_requirements().clone(),
    )
    .with_creep_camps(
        *a.creep_constants(),
        a.camp_scripts().clone(),
        a.drop_tables().clone(),
        a.neutral_categories().clone(),
    )
    // P8.5d：同源登记商店段，使缺陷态仍只差「少一个单位」。
    .with_item_shop(a.item_shop().clone());
    assert_ne!(a.content_hash(), smaller.content_hash());
}

/// 反例辅助：从完整定义集删除指定条目，模拟「漏接某类新定义」的缺陷态。
/// 用于 `defs_hash` 内容敏感性反向验证（CODEBUDDY.md §5 / tasks 1.5）。
fn rebuild_definitions(
    drop_unit: Option<DefId>,
    drop_ability: Option<DefId>,
    drop_upgrade: Option<DefId>,
) -> FrozenDefinitions {
    let full = synthetic_definitions();
    let units = full
        .units()
        .iter()
        .filter(|&(&id, _)| Some(id) != drop_unit)
        .map(|(&id, &d)| (id, d))
        .collect();
    let abilities = full
        .abilities()
        .iter()
        .filter(|&(&id, _)| Some(id) != drop_ability)
        .map(|(&id, d)| (id, d.clone()))
        .collect();
    let items = full.items().iter().map(|(&id, &d)| (id, d)).collect();
    let upgrades = full
        .upgrades()
        .iter()
        .filter(|&(&id, _)| Some(id) != drop_upgrade)
        .map(|(&id, &d)| (id, d))
        .collect();
    // P8.5a：重建定义经公开 getter 同源登记复活段，使 `full` 与 `variant`
    // 的唯一差异就是被删除的条目，保住 `content_hash()` 反向验证判别力。
    // P8.5b：四张定义表均从 `full` 的公开 getter 克隆，新增 8101 / 8102
    // 真实定义自动同源；同理同源登记主城升级段（冻结常量 / 类别 / 需求链），
    // 避免段差异让 `content_hash()` 反向验证判别力被稀释（CODEBUDDY §5）。
    // P8.5c：再同源登记野怪营地段，使每个反例只差被删除的条目。
    FrozenDefinitions::new(units, abilities, items, upgrades)
        .expect("melee defs: reason=rebuild_definitions_failed")
        .with_hero_revive(
            *full.revive_constants(),
            full.altar_defs().clone(),
            full.hero_defs().clone(),
        )
        .with_town_hall_upgrade(
            *full.town_hall_constants(),
            full.town_hall_defs().clone(),
            full.tier_requirements().clone(),
        )
        .with_creep_camps(
            *full.creep_constants(),
            full.camp_scripts().clone(),
            full.drop_tables().clone(),
            full.neutral_categories().clone(),
        )
        // P8.5d：同源登记商店段，使每个反例只差被删除的条目。
        .with_item_shop(full.item_shop().clone())
}

/// 退化哈希（缺陷态）：只散列 P8.0 基线 16 个 `UnitDef`，忽略全部
/// P8.1 / P8.2 / P8.5b / P8.5c / P8.5d / P9 新增单位 / 技能 / 升级，
/// 模拟 `compute_defs_hash` 漏接新定义的退化实现。仅用于反向验证，
/// 生产实现 MUST 用 `content_hash()`。
///
/// BASELINE 刻意**保持 P8.0 的 16 个**、不塞入兽族新 ID、P8.5b 的
/// `8xxx` 真实定义、P8.5c 的 `9301` 野怪定义或 P9 的 `3xx` / `4xx`
/// 新段：它要模拟的正是「退化哈希完全不覆盖任何新定义」。
/// 若把新 ID 加进 BASELINE，退化哈希就会对漏接新定义变敏感，
/// `reverse_validation_..._degenerate_fails` 的「缺陷态断言必失败」证据
/// 随即失真（退化实现反而能通过断言），对称于 P8.1 的处理方式。
fn degenerate_hash_ignoring_new(defs: &FrozenDefinitions) -> u64 {
    const BASELINE: [DefId; 16] = [
        1, 2, 3, 4, 5, 6, 101, 102, 103, 104, 201, 202, 203, 204, 901, 902,
    ];
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for id in BASELINE {
        if let Some(def) = defs.units().get(&id) {
            hash = (hash ^ id as u64).wrapping_mul(0x0000_0100_0000_01b3);
            hash = (hash ^ def.hp as u64).wrapping_mul(0x0000_0100_0000_01b3);
            hash = (hash ^ def.speed_raw as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

/// 正向回归：正式 `content_hash()` 对漏接的每一类新定义都敏感，
/// 证明新增定义经既有 `compute_defs_hash` 进 `defs_hash` / `content_hash`
/// 快照头部，而不是新增权威状态字段（ADR 0002 / C3）。P8.2 覆盖 6 个
/// 兽族 `UnitDef` + 1 个 `AbilityDef` + 2 个 `UpgradeDef`；P8.5b 再覆盖
/// 8101 / 8102 两条 T2 需求链真实定义，P8.5c 再覆盖 `9301` 野怪单位。
#[test]
fn defs_hash_detects_each_new_definition() {
    let full = synthetic_definitions();
    for id in new_unit_ids() {
        let variant = rebuild_definitions(Some(id), None, None);
        assert_ne!(
            full.content_hash(),
            variant.content_hash(),
            "reason=content_hash_must_cover_new_unit id={id}"
        );
    }
    for id in NEW_ABILITY_IDS {
        let no_ability = rebuild_definitions(None, Some(id), None);
        assert_ne!(
            full.content_hash(),
            no_ability.content_hash(),
            "reason=content_hash_must_cover_new_ability id={id}"
        );
    }
    for id in NEW_UPGRADE_IDS {
        let variant = rebuild_definitions(None, None, Some(id));
        assert_ne!(
            full.content_hash(),
            variant.content_hash(),
            "reason=content_hash_must_cover_new_upgrade id={id}"
        );
    }
}

/// 反向验证·修复态：正式实现（`content_hash()`）通过「少一个定义即改哈希」
/// 断言。与下一条「缺陷态」构成 `CODEBUDDY.md` §5 的反例元断言证据对。
/// P8.5b 把 8101 / 8102 两条 T2 需求链真实定义、P8.5c 把 `9301`
/// 野怪单位也纳入同一断言。
#[test]
fn reverse_validation_defs_hash_formal_passes_the_assertion() {
    let full = synthetic_definitions();
    for id in new_unit_ids() {
        let variant = rebuild_definitions(Some(id), None, None);
        assert!(
            full.content_hash() != variant.content_hash(),
            "reason=formal_hash_must_detect_missing_unit id={id}"
        );
    }
    for id in NEW_ABILITY_IDS {
        let no_ability = rebuild_definitions(None, Some(id), None);
        assert!(full.content_hash() != no_ability.content_hash());
    }
    for id in NEW_UPGRADE_IDS {
        let no_upgrade = rebuild_definitions(None, None, Some(id));
        assert!(full.content_hash() != no_upgrade.content_hash());
    }
}

/// 反向验证·缺陷态：退化哈希（只覆盖 P8.0 基线 16 个定义）对漏接的
/// 任一新定义**不敏感**，故「少一个定义即改哈希」断言在退化实现下必然
/// 失败；同时证明正式 `content_hash()` 能抓出同一缺陷（元断言防退化）。
/// 兽族新定义、P8.5b 两条 T2 需求链真实定义与 P8.5c 野怪单位同样经真实
/// `FrozenDefinitions::new` 重建后喂给 `content_hash()` 与退化哈希，
/// 不是旁路模拟（D9 / tasks 6.1）。
#[test]
fn reverse_validation_defs_hash_degenerate_fails_the_same_assertion() {
    let full = synthetic_definitions();
    for id in new_unit_ids() {
        let variant = rebuild_definitions(Some(id), None, None);
        assert_eq!(
            degenerate_hash_ignoring_new(&full),
            degenerate_hash_ignoring_new(&variant),
            "reason=degenerate_hash_must_not_detect_missing_unit id={id}"
        );
        assert!(
            full.content_hash() != variant.content_hash(),
            "reason=formal_hash_must_catch_the_defect id={id}"
        );
    }
    for id in NEW_ABILITY_IDS {
        let no_ability = rebuild_definitions(None, Some(id), None);
        assert_eq!(
            degenerate_hash_ignoring_new(&full),
            degenerate_hash_ignoring_new(&no_ability),
            "reason=degenerate_hash_must_not_detect_missing_ability id={id}"
        );
        assert!(full.content_hash() != no_ability.content_hash());
    }
    for id in NEW_UPGRADE_IDS {
        let no_upgrade = rebuild_definitions(None, None, Some(id));
        assert_eq!(
            degenerate_hash_ignoring_new(&full),
            degenerate_hash_ignoring_new(&no_upgrade),
            "reason=degenerate_hash_must_not_detect_missing_upgrade id={id}"
        );
        assert!(full.content_hash() != no_upgrade.content_hash());
    }
}

/// 定义属性（P8.1 design D1 / P8.2 design D1 / P9 Q1'）：新增建筑
/// `speed_raw == 0`、远程射程大于近战、英雄 `mana > 0`。均为冻结定义内容，
/// 不进运行时权威状态。P9 不死 / 暗夜新增建筑同样经
/// `unit(..., speed=0, ...)` 构造，供 `derive_movability` 派生
/// R1.4 / R13.6 过滤（D7）。
#[test]
fn new_definitions_carry_required_frozen_properties() {
    let defs = synthetic_definitions();
    for id in HUMAN_NEW_BUILDING_IDS
        .iter()
        .chain(ORC_NEW_BUILDING_IDS.iter())
        .chain(UNDEAD_NEW_BUILDING_IDS.iter())
        .chain(NIGHT_ELF_NEW_BUILDING_IDS.iter())
    {
        let def = defs.units().get(id).expect("reason=missing_new_building");
        assert_eq!(def.speed_raw, 0, "reason=building_speed_raw_zero id={id}");
    }
    for (ranged_id, soldier_id) in [
        (HUMAN_RANGED, HUMAN_SOLDIER),
        (ORC_RANGED, ORC_SOLDIER),
        (UNDEAD_RANGED, UNDEAD_SOLDIER),
        (NIGHT_ELF_RANGED, NIGHT_ELF_SOLDIER),
    ] {
        let ranged = defs.units().get(&ranged_id).unwrap();
        let soldier = defs.units().get(&soldier_id).unwrap();
        assert!(
            ranged.range_raw > soldier.range_raw,
            "reason=ranged_out_ranges_melee id={ranged_id}"
        );
    }
    for hero_id in [HUMAN_HERO, ORC_HERO, UNDEAD_HERO, NIGHT_ELF_HERO] {
        let hero = defs.units().get(&hero_id).unwrap();
        assert!(hero.mana > 0, "reason=hero_has_mana id={hero_id}");
        assert!(hero.speed_raw > 0, "reason=hero_is_movable id={hero_id}");
    }
    // P9 R1.2：扎根态 / 拔根态古树同为 `4xx` 段，可移动性 MUST 由
    // 定义层 `speed_raw` 数据决定（扎根 0 / 拔根 > 0），MUST NOT
    // 用名字 / 段位 / 白名单推断。
    let rooted = defs.units().get(&NIGHT_ELF_BARRACKS).unwrap();
    let uprooted = defs.units().get(&NIGHT_ELF_ANCIENT_UPROOTED).unwrap();
    assert_eq!(rooted.speed_raw, 0, "reason=rooted_ancient_immovable");
    assert!(uprooted.speed_raw > 0, "reason=uprooted_ancient_movable");
}

/// P8.2 `[取舍]`（design D1 / D10）：兽族与人族数值差异只以合成常量
/// **相对大小**表达——更肉（hp 更高）、更快（speed_raw 更高）、更低
/// 远程稳定度（远程单位射程与单发伤害更低但仍大于近战）；MUST NOT 新增
/// `armor_type` / `attack_type` 字段、逻辑层 MUST NOT 按种族分支改写状态。
/// 这些是本项目在 R2 / R5 / R5.1 / R5.3 `[已核]` 框架下的原创取舍，
/// 不是参考项目得来的经典事实（design D1 / D10 / 归因纠正②）。
#[test]
fn orc_values_differ_from_human_by_synthetic_tradeoffs() {
    let defs = synthetic_definitions();
    let get = |id| *defs.units().get(&id).expect("reason=missing_unit_def");
    let orc_ranged: UnitDef = get(ORC_RANGED);
    let human_ranged: UnitDef = get(HUMAN_RANGED);
    // 更肉、更快。
    assert!(orc_ranged.hp > human_ranged.hp, "reason=orc_ranged_tankier");
    assert!(
        orc_ranged.speed_raw > human_ranged.speed_raw,
        "reason=orc_ranged_faster"
    );
    // 更低远程稳定度：射程与单发伤害相对更低，但仍大于近战。
    assert!(
        orc_ranged.range_raw < human_ranged.range_raw,
        "reason=orc_ranged_shorter_range"
    );
    assert!(
        orc_ranged.damage < human_ranged.damage,
        "reason=orc_ranged_lower_damage"
    );
    let orc_soldier: UnitDef = get(ORC_SOLDIER);
    assert!(
        orc_ranged.range_raw > orc_soldier.range_raw,
        "reason=orc_ranged_still_out_ranges_melee"
    );
    // 反重甲第三战斗单位以更高单发伤害表达 R5.3 克制 `[取舍]`。
    let orc_siege: UnitDef = get(ORC_SIEGE);
    let human_siege: UnitDef = get(HUMAN_SIEGE);
    assert!(
        orc_siege.damage > human_siege.damage,
        "reason=orc_siege_higher_burst"
    );
    // 三类新增建筑仍一律不可移动（不因「更肉」破坏 R1.4）。
    for id in ORC_NEW_BUILDING_IDS {
        assert_eq!(
            get(id).speed_raw,
            0,
            "reason=orc_building_immovable id={id}"
        );
    }
}

/// 四族英雄主动技能仍以既有 `EffectDef` 组合表达（design D2 / N5 / P11）。
///
/// P8.1 曾以「穷尽匹配四个既有 `EffectKind` 变体」充当「不新增
/// `EffectKind`」的编译期守卫，并约定「若新增变体本测试将无法编译」；
/// 该约束是 P8.1 当期 change 内约束、非永久门禁，P11 已由用户
/// 2026-11-24 拍板「四族全量 + bump 9 全套」取代（design D1 /
/// 结论 4 / Risks）：内核 `EffectKind` 已扩到 13 变体（稳定码 0–12），
/// 并只追加点 / 范围 / 方向技能命令。本测试改用内核
/// `w3_core::effect_kind_code` 取稳定码，不再以编译失败阻止扩展；
/// 语义保留为「英雄技能仍用 `EffectDef` 组合表达、断言效果组合结构」：
/// 每条技能至少两段效果、组合内至少两种原语、稳定码可逆解码、
/// 四族技能只用基础四原语（码 0–3）组合、兽族技能含
/// `Damage + Stun` 结构（Q1' / D2 / T4）。JASS VM（N5）仍不做。
#[test]
fn hero_ability_uses_only_existing_effect_kinds() {
    // 元断言：稳定码覆盖 P11 全部 13 变体且解码可逆，防止
    // `effect_kind_code` 退化成旧 4 变体口径时本测试悄悄恒真。
    for code in 0u8..=12 {
        let decoded = w3_core::decode_effect_kind(code)
            .unwrap_or_else(|| panic!("reason=effect_kind_code_uncovered code={code}"));
        assert_eq!(
            w3_core::effect_kind_code(decoded),
            code,
            "reason=effect_kind_stable_code_roundtrip code={code}"
        );
    }
    let defs = synthetic_definitions();
    for ability_id in NEW_ABILITY_IDS {
        let ability = defs
            .abilities()
            .get(&ability_id)
            .expect("reason=missing_hero_ability");
        assert!(
            ability.effects.len() >= 2,
            "reason=ability_must_compose_multiple_effects id={ability_id}"
        );
        let codes: BTreeSet<u8> = ability
            .effects
            .iter()
            .map(|effect| w3_core::effect_kind_code(effect.kind))
            .collect();
        assert!(
            codes.len() >= 2,
            "reason=ability_composes_distinct_effect_kinds id={ability_id}"
        );
        // 这四条合成原创英雄技能仍只用基础四原语（码 0–3）的
        // `EffectDef` 组合表达；P11 新增九类原语由内核技能清单 /
        // 行为目录承载，不在这些技能定义里直接混用（R7.6 / N5）。
        assert!(
            codes.iter().all(|code| *code <= 3),
            "reason=hero_ability_uses_base_effect_kinds id={ability_id}"
        );
    }
    // 兽族技能确实用 Damage + Stun 表达「伤害 + 控制」结构（D2 / T4）。
    let orc = defs.abilities().get(&ORC_HERO_ABILITY).unwrap();
    assert!(
        orc.effects
            .iter()
            .any(|e| matches!(e.kind, EffectKind::Damage))
    );
    assert!(
        orc.effects
            .iter()
            .any(|e| matches!(e.kind, EffectKind::Stun))
    );
}

/// 新增类别分派（P8.1 design D3 / P8.2 design D3）：人族六类落在 `1xx`、
/// 兽族六类落在 `2xx` **真实新常量**（不再是 `ORC_SOLDIER` /
/// `ORC_BARRACKS` 占位），与既有四个分派一致且不冲突；技能 / 升级是
/// 类别内唯一 ID、不分段。
#[test]
fn new_category_dispatch_is_segmented() {
    let human_ids = [
        Race::Human.ranged(),
        Race::Human.siege(),
        Race::Human.farm(),
        Race::Human.altar(),
        Race::Human.smithy(),
        Race::Human.hero(),
    ];
    assert!(human_ids.iter().all(|id| (100..200).contains(id)));
    assert_eq!(human_ids, HUMAN_NEW_UNIT_IDS);
    let orc_ids = [
        Race::Orc.ranged(),
        Race::Orc.siege(),
        Race::Orc.farm(),
        Race::Orc.altar(),
        Race::Orc.smithy(),
        Race::Orc.hero(),
    ];
    assert!(orc_ids.iter().all(|id| (200..300).contains(id)));
    // P8.2：兽族六个新类别 MUST 指向真实 `2xx` 新常量、不回落占位、
    // 且六个值互不相同（占位表只有两个重复值）。
    assert_eq!(orc_ids, ORC_NEW_UNIT_IDS);
    let distinct: BTreeSet<DefId> = orc_ids.iter().copied().collect();
    assert_eq!(distinct.len(), 6, "reason=orc_categories_not_placeholders");
    for id in orc_ids {
        assert_ne!(
            id, ORC_SOLDIER,
            "reason=orc_category_still_soldier_placeholder"
        );
        assert_ne!(
            id, ORC_BARRACKS,
            "reason=orc_category_still_barracks_placeholder"
        );
    }
    // P9 Q1'：不死 `3xx` / 暗夜 `4xx` 六类同样落在真实新常量段内，
    // 与既有 1xx / 2xx 段不重叠、六值互不相同（不是占位）。
    let undead_ids = [
        Race::Undead.ranged(),
        Race::Undead.siege(),
        Race::Undead.farm(),
        Race::Undead.altar(),
        Race::Undead.smithy(),
        Race::Undead.hero(),
    ];
    assert!(undead_ids.iter().all(|id| (300..400).contains(id)));
    assert_eq!(undead_ids.len(), BTreeSet::from(undead_ids).len());
    let night_elf_ids = [
        Race::NightElf.ranged(),
        Race::NightElf.siege(),
        Race::NightElf.farm(),
        Race::NightElf.altar(),
        Race::NightElf.smithy(),
        Race::NightElf.hero(),
    ];
    assert!(night_elf_ids.iter().all(|id| (400..500).contains(id)));
    assert_eq!(night_elf_ids.len(), BTreeSet::from(night_elf_ids).len());
    let human_binding = Race::Human.category_def_ids();
    let orc_binding = Race::Orc.category_def_ids();
    let undead_binding = Race::Undead.category_def_ids();
    let night_elf_binding = Race::NightElf.category_def_ids();
    assert_eq!(human_binding.len(), 6);
    assert_eq!(orc_binding.len(), 6);
    assert_eq!(undead_binding.len(), 6);
    assert_eq!(night_elf_binding.len(), 6);
    assert_ne!(human_binding, orc_binding);
    assert_ne!(human_binding, undead_binding);
    assert_ne!(human_binding, night_elf_binding);
    assert_ne!(undead_binding, night_elf_binding);
    // 四族 `category_def_ids` 值集合两两不相交（五段分段唯一性）。
    let sets: [BTreeSet<DefId>; 4] = [
        human_binding.values().copied().collect(),
        orc_binding.values().copied().collect(),
        undead_binding.values().copied().collect(),
        night_elf_binding.values().copied().collect(),
    ];
    for (index, a) in sets.iter().enumerate() {
        for b in sets.iter().skip(index + 1) {
            assert!(a.is_disjoint(b), "reason=four_race_bindings_disjoint");
        }
    }
}

/// 技能 / 升级 ID 按族只读分派（P8.2 design D3 / D5 / P9 Q1'）：四族各自
/// 返回所属类别内唯一 ID；`ABILITY`（10）四族共用。分派是定义层纯查表，
/// MUST NOT 写入运行时权威状态。
#[test]
fn race_dispatches_ability_and_upgrade_ids() {
    assert_eq!(Race::Human.hero_ability(), HERO_ABILITY);
    assert_eq!(Race::Orc.hero_ability(), ORC_HERO_ABILITY);
    assert_eq!(Race::Undead.hero_ability(), UNDEAD_HERO_ABILITY);
    assert_eq!(Race::NightElf.hero_ability(), NIGHT_ELF_HERO_ABILITY);
    assert_eq!(Race::Human.weapons_upgrade(), UPGRADE_WEAPONS);
    assert_eq!(Race::Orc.weapons_upgrade(), ORC_UPGRADE_WEAPONS);
    assert_eq!(Race::Undead.weapons_upgrade(), UNDEAD_UPGRADE_WEAPONS);
    assert_eq!(Race::NightElf.weapons_upgrade(), NIGHT_ELF_UPGRADE_WEAPONS);
    assert_eq!(Race::Human.armor_upgrade(), UPGRADE_ARMOR);
    assert_eq!(Race::Orc.armor_upgrade(), ORC_UPGRADE_ARMOR);
    assert_eq!(Race::Undead.armor_upgrade(), UNDEAD_UPGRADE_ARMOR);
    assert_eq!(Race::NightElf.armor_upgrade(), NIGHT_ELF_UPGRADE_ARMOR);
    for race in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
        assert_eq!(race.harass_ability(), ABILITY);
    }
    // 四族英雄技能 / 攻防升级 ID 两两不同。
    let heroes: BTreeSet<DefId> = [
        Race::Human.hero_ability(),
        Race::Orc.hero_ability(),
        Race::Undead.hero_ability(),
        Race::NightElf.hero_ability(),
    ]
    .into_iter()
    .collect();
    assert_eq!(heroes.len(), 4, "reason=four_hero_ability_ids_distinct");
    let weapons: BTreeSet<DefId> = [
        Race::Human.weapons_upgrade(),
        Race::Orc.weapons_upgrade(),
        Race::Undead.weapons_upgrade(),
        Race::NightElf.weapons_upgrade(),
    ]
    .into_iter()
    .collect();
    assert_eq!(weapons.len(), 4, "reason=four_weapons_upgrade_ids_distinct");
    let armors: BTreeSet<DefId> = [
        Race::Human.armor_upgrade(),
        Race::Orc.armor_upgrade(),
        Race::Undead.armor_upgrade(),
        Race::NightElf.armor_upgrade(),
    ]
    .into_iter()
    .collect();
    assert_eq!(armors.len(), 4, "reason=four_armor_upgrade_ids_distinct");
}

#[test]
fn race_selects_the_matching_def_id_segment() {
    assert_eq!(Race::default(), Race::Human);
    // P9 Q1'：4 变体各自返回本族段（`opponent()` 确定性对合）。
    assert_eq!(Race::Human.opponent(), Race::Orc);
    assert_eq!(Race::Orc.opponent(), Race::Human);
    assert_eq!(Race::Undead.opponent(), Race::NightElf);
    assert_eq!(Race::NightElf.opponent(), Race::Undead);
    for race in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
        let (lo, hi) = match race {
            Race::Human => (100, 200),
            Race::Orc => (200, 300),
            Race::Undead => (300, 400),
            Race::NightElf => (400, 500),
        };
        for id in [
            race.peasant(),
            race.soldier(),
            race.town_hall(),
            race.barracks(),
            race.ranged(),
            race.siege(),
            race.farm(),
            race.altar(),
            race.smithy(),
            race.hero(),
        ] {
            assert!((lo..hi).contains(&id), "种族单位应落在对应段: {id}");
        }
        assert_eq!(race.gold_mine(), NEUTRAL_GOLD_MINE);
        assert_eq!(race.tree(), NEUTRAL_TREE);
    }
    assert_ne!(Race::Human.peasant(), Race::Orc.peasant());
    assert_ne!(Race::Human.town_hall(), Race::Orc.town_hall());
    assert_ne!(Race::Human.peasant(), Race::Undead.peasant());
    assert_ne!(Race::Undead.town_hall(), Race::NightElf.town_hall());
}

#[test]
fn derive_movability_reads_speed_raw_not_type_names() {
    let defs = synthetic_definitions();
    let entity_defs: BTreeMap<u64, DefId> = [
        (1, HUMAN_PEASANT),
        (2, HUMAN_TOWN_HALL),
        (3, NEUTRAL_GOLD_MINE),
        (4, NEUTRAL_TREE),
        (5, ORC_SOLDIER),
        (6, ORC_BARRACKS),
        (7, HUMAN_RANGED),
        (8, HUMAN_SIEGE),
        (9, HUMAN_HERO),
        (10, HUMAN_FARM),
        (11, HUMAN_ALTAR),
        (12, HUMAN_SMITHY),
        // P8.2 兽族六类新定义：判据仍只读 `speed_raw`。
        (13, ORC_RANGED),
        (14, ORC_SIEGE),
        (15, ORC_HERO),
        (16, ORC_FARM),
        (17, ORC_ALTAR),
        (18, ORC_SMITHY),
        // P9 不死 / 暗夜混合选中集合（2.2 / R1.2 / R1.4）：
        // 建筑 / 扎根古树 `speed_raw == 0` 不可移动，可移动单位 /
        // 英雄 `speed_raw > 0` 可移动，拔根古树 `speed_raw > 0` 可移动。
        (19, UNDEAD_PEASANT),
        (20, UNDEAD_TOWN_HALL),
        (21, UNDEAD_FARM),
        (22, UNDEAD_ALTAR),
        (23, UNDEAD_SMITHY),
        (24, UNDEAD_RANGED),
        (25, UNDEAD_SIEGE),
        (26, UNDEAD_HERO),
        (27, NIGHT_ELF_PEASANT),
        (28, NIGHT_ELF_TOWN_HALL),
        (29, NIGHT_ELF_BARRACKS),
        (30, NIGHT_ELF_FARM),
        (31, NIGHT_ELF_ALTAR),
        (32, NIGHT_ELF_SMITHY),
        (33, NIGHT_ELF_RANGED),
        (34, NIGHT_ELF_SIEGE),
        (35, NIGHT_ELF_HERO),
        (36, NIGHT_ELF_ANCIENT_UPROOTED),
    ]
    .into_iter()
    .collect();
    let map = derive_movability(&defs, &entity_defs);
    assert_eq!(map.get(&1), Some(&true), "农民速度 > 0 可移动");
    assert_eq!(map.get(&2), Some(&false), "主城速度 0 不可移动");
    assert_eq!(map.get(&3), Some(&false), "金矿速度 0 不可移动");
    assert_eq!(map.get(&4), Some(&false), "树木速度 0 不可移动");
    assert_eq!(map.get(&5), Some(&true), "兽族士兵速度 > 0 可移动");
    assert_eq!(map.get(&6), Some(&false), "兽族兵营速度 0 不可移动");
    // P8.1 新类别：判据仍只读 `speed_raw`，不来自类型名 / 运行时速度。
    for id in [7u64, 8, 9] {
        assert_eq!(map.get(&id), Some(&true), "reason=movable_new_unit id={id}");
    }
    for id in [10u64, 11, 12] {
        assert_eq!(
            map.get(&id),
            Some(&false),
            "reason=immovable_new_building id={id}"
        );
    }
    // P8.2 兽族新类别：三个战斗单位 / 英雄可移动，三个新增建筑不可移动。
    // 判据来自定义层 `speed_raw == 0`，MUST NOT 回退类型白名单或运行时
    // 视图 `speed`（R1.4 / R13.6 / design D7）。
    for id in [13u64, 14, 15] {
        assert_eq!(
            map.get(&id),
            Some(&true),
            "reason=movable_orc_new_unit id={id}"
        );
    }
    for id in [16u64, 17, 18] {
        assert_eq!(
            map.get(&id),
            Some(&false),
            "reason=immovable_orc_new_building id={id}"
        );
    }
    // P9 不死 / 暗夜混合集合：判据 100% 来自 `UnitDef.speed_raw`，
    // MUST NOT 用名字 / `4xx` 段位 / 白名单。生命之树 / 月亮井 /
    // 战争古树（rooted）/ 祭坛 / 猎手大厅 / 主城一律不可移动。
    for id in [19u64, 24, 25, 26, 27, 33, 34, 35, 36] {
        assert_eq!(map.get(&id), Some(&true), "reason=movable_p9_unit id={id}");
    }
    for id in [20u64, 21, 22, 23, 28, 29, 30, 31, 32] {
        assert_eq!(
            map.get(&id),
            Some(&false),
            "reason=immovable_p9_building id={id}"
        );
    }
    // 混合选中集合（含生命之树 / 月亮井 / 战争古树 rooted / 金矿 /
    // 树木 / 主城）MUST NOT 生成 `Move`：`filter_movable` 只筛出
    // `speed_raw > 0` 的实体，且按稳定 `EntityId` 顺序。
    let mixed: BTreeSet<u64> = (19..=36).chain([2u64, 3, 4]).collect();
    let movable = crate::input::filter_movable(&mixed, &map);
    assert!(
        movable
            .iter()
            .all(|id| [19u64, 24, 25, 26, 27, 33, 34, 35, 36].contains(id)),
        "reason=mixed_selection_only_movable_units"
    );
    for id in [2u64, 3, 4, 20, 21, 22, 23, 28, 29, 30, 31, 32] {
        assert!(
            !movable.contains(&id),
            "reason=immovable_must_not_receive_move id={id}"
        );
    }
    // 定义缺失的实体按不可移动处理（显式保守）。
    let missing = derive_movability(&defs, &[(99, 999_999)].into_iter().collect());
    assert_eq!(missing.get(&99), Some(&false));
}

/// 退化定义（缺陷态，反向验证用）：把兽族英雄 `mana` 退化为 0，模拟
/// 「漏用 `unit_with_mana`」的实现。经真实 [`FrozenDefinitions::new`]
/// 重建，`content_hash()` 会随该字段变化——退化注入不是旁路模拟。
fn degenerate_defs_with_mana_less_orc_hero() -> FrozenDefinitions {
    let full = synthetic_definitions();
    let units: Vec<(DefId, UnitDef)> = full
        .units()
        .iter()
        .map(|(&id, &def)| {
            let mut def = def;
            if id == ORC_HERO {
                def.mana = 0;
            }
            (id, def)
        })
        .collect();
    FrozenDefinitions::new(
        units,
        full.abilities()
            .iter()
            .map(|(&id, d)| (id, d.clone()))
            .collect(),
        full.items().iter().map(|(&id, &d)| (id, d)).collect(),
        full.upgrades().iter().map(|(&id, &d)| (id, d)).collect(),
    )
    .expect("melee defs: reason=degenerate_mana_defs_invalid")
    // P8.5a：同源登记复活段，使缺陷态只差「mana 退化」这一项，
    // 避免类别集合差异让 `content_hash()` 断言失真（CODEBUDDY §5）。
    // P8.5b：四张定义表均从 `full` 的公开 getter 克隆，新增 8101 / 8102
    // 真实定义自动同源；同源登记主城升级段，使缺陷态仍只差「mana 退化」。
    // P8.5c：同源登记野怪营地段，避免新冻结段差异稀释该缺陷态的
    // `content_hash()` 判别力（CODEBUDDY §5）。
    .with_hero_revive(
        *full.revive_constants(),
        full.altar_defs().clone(),
        full.hero_defs().clone(),
    )
    .with_town_hall_upgrade(
        *full.town_hall_constants(),
        full.town_hall_defs().clone(),
        full.tier_requirements().clone(),
    )
    .with_creep_camps(
        *full.creep_constants(),
        full.camp_scripts().clone(),
        full.drop_tables().clone(),
        full.neutral_categories().clone(),
    )
    // P8.5d：同源登记商店段，避免新冻结段差异稀释 mana 缺陷态。
    .with_item_shop(full.item_shop().clone())
}

/// 被反向验证的断言：兽族英雄定义在冻结定义层带 `mana > 0`（R6）。
fn orc_hero_has_mana(defs: &FrozenDefinitions) -> bool {
    defs.units().get(&ORC_HERO).is_some_and(|def| def.mana > 0)
}

/// 反向验证·修复态（D9 / tasks 6.3）：正式定义通过「兽族英雄 mana > 0」
/// 断言，且 `content_hash()` 能抓出「mana 退化为 0」的缺陷。
#[test]
fn reverse_validation_orc_hero_mana_formal_passes_the_assertion() {
    let formal = synthetic_definitions();
    assert!(
        orc_hero_has_mana(&formal),
        "reason=formal_orc_hero_has_mana"
    );
    let degenerate = degenerate_defs_with_mana_less_orc_hero();
    assert_ne!(
        formal.content_hash(),
        degenerate.content_hash(),
        "reason=formal_content_hash_detects_mana_defect"
    );
}

/// 反向验证·缺陷态（D9 / tasks 6.3）：mana=0 的退化定义在
/// 「兽族英雄 mana > 0」断言下必然失败；正式定义仍通过（元断言防退化）。
#[test]
fn reverse_validation_orc_hero_mana_degenerate_fails_the_same_assertion() {
    let degenerate = degenerate_defs_with_mana_less_orc_hero();
    assert!(
        !orc_hero_has_mana(&degenerate),
        "reason=degenerate_mana_defs_must_fail_the_same_assertion"
    );
    assert!(orc_hero_has_mana(&synthetic_definitions()));
}

/// P8.1 时代兽族仍回落占位的退化 `category_def_ids`（缺陷态，反向验证用）。
fn degenerate_orc_category_def_ids() -> BTreeMap<u64, DefId> {
    [
        (CATEGORY_RANGED, ORC_SOLDIER),
        (CATEGORY_SIEGE, ORC_SOLDIER),
        (CATEGORY_FARM, ORC_BARRACKS),
        (CATEGORY_ALTAR, ORC_BARRACKS),
        (CATEGORY_SMITHY, ORC_BARRACKS),
        (CATEGORY_HERO, ORC_SOLDIER),
    ]
    .into_iter()
    .collect()
}

/// 被反向验证的断言：兽族 `category_def_ids` 六类已替换占位——六个值
/// 互不相同、全部落在 `2xx` 真实新常量、且不等于 `ORC_SOLDIER` /
/// `ORC_BARRACKS` 占位（C3 / design D3）。
fn orc_dispatch_replaces_placeholders(catalog: &BTreeMap<u64, DefId>) -> bool {
    let values: Vec<DefId> = catalog.values().copied().collect();
    let distinct: BTreeSet<DefId> = values.iter().copied().collect();
    values.len() == 6
        && distinct.len() == 6
        && values.iter().all(|id| (200..300).contains(id))
        && values
            .iter()
            .all(|id| *id != ORC_SOLDIER && *id != ORC_BARRACKS)
}

/// 反向验证·修复态（D9 / tasks 6.4）：正式 `Race::Orc` 分派替换占位，
/// 通过「六个真实 2xx 新常量」断言。
#[test]
fn reverse_validation_orc_dispatch_formal_passes_the_assertion() {
    assert!(orc_dispatch_replaces_placeholders(
        &Race::Orc.category_def_ids()
    ));
}

/// 反向验证·缺陷态（D9 / tasks 6.4）：仍回落 `ORC_SOLDIER` /
/// `ORC_BARRACKS` 占位的退化分派必然失败；正式实现仍通过（元断言）。
#[test]
fn reverse_validation_orc_dispatch_degenerate_fails_the_same_assertion() {
    assert!(!orc_dispatch_replaces_placeholders(
        &degenerate_orc_category_def_ids()
    ));
    assert!(orc_dispatch_replaces_placeholders(
        &Race::Orc.category_def_ids()
    ));
    // 退化表与人族段断言也不成立：占位表只有两个重复值。
    assert_ne!(
        degenerate_orc_category_def_ids(),
        Race::Human.category_def_ids()
    );
}

#[test]
fn export_source_falls_back_without_io() {
    let missing = ExportSource::default();
    assert!(!missing.is_available());
    assert_eq!(missing.definitions(), synthetic_definitions());

    let provided = ExportSource {
        map_dir: Some("C:/export/echoisles".to_string()),
        table_path: Some("C:/export/UnitBalance.yaml".to_string()),
    };
    assert!(provided.is_available());
    assert_eq!(provided.definitions(), synthetic_definitions());
}

/// P9 干净环境零资产构造（2.1 / ADR 0001 / ADR 0004）：不读取
/// `config.toml`、导出 JSON / PNG / GLB / 音效，无本机资产目录也能
/// 构造含五段（含不死 `3xx` / 暗夜 `4xx`）的 `FrozenDefinitions`；
/// `ExportSource::definitions()` 恒回落，`is_available()` 不影响结果。
#[test]
fn clean_environment_constructs_all_five_segments_without_assets() {
    let direct = synthetic_definitions();
    let via_export = ExportSource::default().definitions();
    assert_eq!(direct, via_export, "reason=zero_io_fallback");
    assert_eq!(direct.content_hash(), via_export.content_hash());
    // 五段各自有代表 `UnitDef` 登记，且不为空。
    for (segment, representative) in [
        (100u32, HUMAN_PEASANT),
        (200, ORC_PEASANT),
        (300, UNDEAD_PEASANT),
        (400, NIGHT_ELF_PEASANT),
        (900, NEUTRAL_GOLD_MINE),
    ] {
        assert!(
            direct.units().contains_key(&representative),
            "reason=segment_has_unit segment={segment}"
        );
        assert_eq!(def_segment_of(representative), segment);
    }
}

/// P9 段号只读辅助（与 `runtime_models::def_segment` 同口径，测试内
/// 局部实现，避免跨模块依赖）。
fn def_segment_of(def_id: DefId) -> DefId {
    if def_id >= 900 {
        900
    } else if def_id >= 400 {
        400
    } else if def_id >= 300 {
        300
    } else if def_id >= 200 {
        200
    } else {
        100
    }
}

/// P9 Q2 / Q4 冻结常量登记（2.3）：全部为合成原创编译期整数 `[待核]`，
/// 本批次只在 client 侧登记、供 sim-owner 批次 B 引用；MUST NOT 冒充
/// 原版、不进 `FrozenDefinitions`、不改 `w3-core::compute_defs_hash`。
#[test]
fn p9_mechanic_constants_are_registered_as_pending_synthetic_integers() {
    let constants: [(u32, i64); 9] = [
        (P9_DAY_FRAMES, 0),
        (P9_NIGHT_FRAMES, 0),
        (P9_BLIGHT_EXPANSION_FRAMES, 0),
        (P9_CORPSE_DECAY_FRAMES, 0),
        (0, P9_BLIGHT_REGEN_PER_FRAME),
        (0, P9_MOON_WELL_RESTORE),
        (P9_ENTANGLE_MINE_INTERVAL, 0),
        (P9_HAUNTED_MINE_INTERVAL, 0),
        (0, P9_STEALTH_DETECT_RADIUS),
    ];
    for (frames, amount) in constants {
        assert!(
            frames > 0 || amount > 0,
            "reason=p9_constant_must_be_positive frames={frames} amount={amount}"
        );
    }
    // 两套既有昼夜常量口径未统一（R14 / Q3'）：登记值与二者并列存在，
    // MUST NOT 静默统一或写死到权威定义。此处只断言登记值自身稳定，
    // 编码进 `defs_hash` / `content_hash` 由批次 B 承接。
    assert!(P9_DAY_FRAMES > 0 && P9_NIGHT_FRAMES > 0);
    assert_eq!(
        synthetic_definitions().content_hash(),
        synthetic_definitions().content_hash(),
        "reason=defs_hash_still_fixed_with_p9_constants"
    );
}

/// P9 内容哈希差异来自 units / abilities / upgrades 段（2.4）：
/// 新增不死 / 暗夜 `UnitDef` / `AbilityDef` / `UpgradeDef` 进
/// `FrozenDefinitions` 既有 vec 后 `content_hash()` 如实变化，
/// 而 `defs_hash_is_fixed_and_content_sensitive` 元断言仍复绿。
/// 冻结常量段进哈希由批次 B 承接（本批次不改 `compute_defs_hash`）。
#[test]
fn p9_content_hash_changes_from_definition_vectors_only() {
    let full = synthetic_definitions();
    // 每个新增单位 / 技能 / 升级漏接都会让 `content_hash()` 变化，
    // 证明差异来自既有四张定义表（未经 `w3-core` 编码逻辑改动）。
    for id in UNDEAD_NEW_UNIT_IDS
        .iter()
        .chain(NIGHT_ELF_NEW_UNIT_IDS.iter())
    {
        let variant = rebuild_definitions(Some(*id), None, None);
        assert_ne!(
            full.content_hash(),
            variant.content_hash(),
            "reason=p9_unit_changes_content_hash id={id}"
        );
    }
    for id in [UNDEAD_HERO_ABILITY, NIGHT_ELF_HERO_ABILITY] {
        let variant = rebuild_definitions(None, Some(id), None);
        assert_ne!(
            full.content_hash(),
            variant.content_hash(),
            "reason=p9_ability_changes_content_hash id={id}"
        );
    }
    for id in [
        UNDEAD_UPGRADE_WEAPONS,
        UNDEAD_UPGRADE_ARMOR,
        NIGHT_ELF_UPGRADE_WEAPONS,
        NIGHT_ELF_UPGRADE_ARMOR,
    ] {
        let variant = rebuild_definitions(None, None, Some(id));
        assert_ne!(
            full.content_hash(),
            variant.content_hash(),
            "reason=p9_upgrade_changes_content_hash id={id}"
        );
    }
    // Q2 / Q4 冻结常量是 client 侧独立 `pub const`，不进
    // `FrozenDefinitions`，故 `content_hash()` 不因其登记而变化
    // （批次 B 才把常量段编码进 `defs_hash` / `content_hash`）。
    assert_eq!(full, synthetic_definitions());
}

/// 从正式 [`synthetic_definitions`] 的公开 getter 同源克隆四张定义表 +
/// 全部冻结段，仅对 `units` 应用变换后经真实 [`FrozenDefinitions::new`]
/// 重建（P9 反向验证形态① 的退化注入辅助）。退化实现真经生产路径，
/// 非旁路模拟：与 P8.5a–d 的 `rebuild_definitions` /
/// `degenerate_defs_with_mana_less_orc_hero` 同源登记先例一致。
fn rebuild_units_with(transform: impl FnOnce(&mut Vec<(DefId, UnitDef)>)) -> FrozenDefinitions {
    let full = synthetic_definitions();
    let mut units: Vec<(DefId, UnitDef)> =
        full.units().iter().map(|(&id, &def)| (id, def)).collect();
    transform(&mut units);
    FrozenDefinitions::new(
        units,
        full.abilities()
            .iter()
            .map(|(&id, d)| (id, d.clone()))
            .collect(),
        full.items().iter().map(|(&id, &d)| (id, d)).collect(),
        full.upgrades().iter().map(|(&id, &d)| (id, d)).collect(),
    )
    .expect("melee defs: reason=degenerate_units_rebuild_failed")
    .with_hero_revive(
        *full.revive_constants(),
        full.altar_defs().clone(),
        full.hero_defs().clone(),
    )
    .with_town_hall_upgrade(
        *full.town_hall_constants(),
        full.town_hall_defs().clone(),
        full.tier_requirements().clone(),
    )
    .with_creep_camps(
        *full.creep_constants(),
        full.camp_scripts().clone(),
        full.drop_tables().clone(),
        full.neutral_categories().clone(),
    )
    .with_item_shop(full.item_shop().clone())
}

/// 退化定义（缺陷态 ①）：把扎根态战争古树
/// [`NIGHT_ELF_BARRACKS`] 的 `speed_raw` 改成非 0，模拟「新定义
/// 未遵循 `speed_raw == 0`」的缺陷实现，令建筑响应 `Move`。
fn degenerate_defs_with_movable_rooted_ancient() -> FrozenDefinitions {
    rebuild_units_with(|units| {
        for (id, def) in units.iter_mut() {
            if *id == NIGHT_ELF_BARRACKS {
                def.speed_raw = 3 * SCALE;
            }
        }
    })
}

/// 退化定义（缺陷态 ②）：把不死段某 DefId 从 `3xx` 改成 `8xxx`
/// 段（8103，刻意避开既有 `TIER2_UNIT=8101` /
/// `TOWN_HALL_PORTAL_DEF=8002`），模拟「`3xx` / `4xx` 段混入
/// `8xxx`」的分段缺陷。
fn degenerate_defs_with_8xxx_mixed() -> FrozenDefinitions {
    rebuild_units_with(|units| {
        for (id, _) in units.iter_mut() {
            if *id == UNDEAD_PEASANT {
                *id = 8103;
            }
        }
    })
}

/// 被反向验证的断言（R1.2 / R1.4 / R13.6 / 2.2）：含生命之树 /
/// 月亮井 / 战争古树（rooted）/ 金矿 / 树木 / 主城的混合选中集合
/// MUST NOT 为不可移动建筑生成 `Move`，只有可移动单位响应。
/// 判据 100% 来自冻结定义 `UnitDef.speed_raw`，MUST NOT 用名字 /
/// `4xx` 段位 / 白名单推断。
fn rooted_ancient_does_not_move(defs: &FrozenDefinitions) -> bool {
    let entity_defs: BTreeMap<u64, DefId> = [
        (1, NIGHT_ELF_TOWN_HALL),
        (2, NIGHT_ELF_FARM),
        (3, NIGHT_ELF_BARRACKS),
        (4, NEUTRAL_GOLD_MINE),
        (5, NEUTRAL_TREE),
        (6, HUMAN_TOWN_HALL),
        (7, NIGHT_ELF_PEASANT),
    ]
    .into_iter()
    .collect();
    let map = derive_movability(defs, &entity_defs);
    let selection: BTreeSet<u64> = (1..=7).collect();
    let movable = crate::input::filter_movable(&selection, &map);
    !movable.contains(&3) && movable == vec![7]
}

/// 被反向验证的断言（Q5' / 五段分段唯一性）：P9 不死 / 暗夜段
/// 最小集 DefId 全部登记且落在 `3xx` / `4xx`，定义集 DefId 集合
/// 与正式定义逐项一致，MUST NOT 混入 `8xxx` 段。
fn p9_segments_stay_clean(defs: &FrozenDefinitions) -> bool {
    let formal = synthetic_definitions();
    let formal_ids: BTreeSet<DefId> = formal.units().keys().copied().collect();
    let given_ids: BTreeSet<DefId> = defs.units().keys().copied().collect();
    given_ids == formal_ids
        && UNDEAD_NEW_UNIT_IDS
            .iter()
            .all(|id| defs.units().contains_key(id) && (300..400).contains(id))
        && NIGHT_ELF_NEW_UNIT_IDS
            .iter()
            .all(|id| defs.units().contains_key(id) && (400..500).contains(id))
}

/// 反向验证·修复态（形态①）：正式定义同时通过「混合选中集合建筑
/// 不响应 Move」与「五段段位干净」两条断言。
#[test]
fn reverse_validation_p9_formal_passes_segment_and_movability() {
    let formal = synthetic_definitions();
    assert!(
        rooted_ancient_does_not_move(&formal),
        "reason=formal_rooted_immovable"
    );
    assert!(
        p9_segments_stay_clean(&formal),
        "reason=formal_segments_clean"
    );
}

/// 反向验证·缺陷态（形态①，元断言防退化）：两组退化实现经
/// [`synthetic_definitions`] getter 同源克隆 + [`FrozenDefinitions::new`]
/// 生产路径注入后，令对应断言在缺陷态必然失败；正式定义仍通过
/// （元断言证明判据有判别力、缺陷被抓出而非断言失效）。
#[test]
fn reverse_validation_p9_degenerate_fails_the_same_assertions() {
    // 退化 ①：rooted 古树 `speed_raw` 改非 0 → 建筑响应 Move → 断言失败。
    let movable = degenerate_defs_with_movable_rooted_ancient();
    assert!(
        !rooted_ancient_does_not_move(&movable),
        "reason=speed_raw_degenerate_must_fail"
    );
    // 元断言：该退化只破坏 speed_raw，段位集合仍干净（判据不旁路）。
    assert!(p9_segments_stay_clean(&movable));
    // 退化 ②：`3xx` 混入 `8xxx` → 段位唯一性断言失败。
    let mixed = degenerate_defs_with_8xxx_mixed();
    assert!(
        !p9_segments_stay_clean(&mixed),
        "reason=8xxx_mix_degenerate_must_fail"
    );
    // 元断言：修复态两条断言仍通过（防退化）。
    let formal = synthetic_definitions();
    assert!(rooted_ancient_does_not_move(&formal));
    assert!(p9_segments_stay_clean(&formal));
}

/// P11：四族技能清单编译期常量表的规模与分类（design D1 / 结论 7 / C13）。
/// 只断言结构与分类、不臆造「四族全量 = 某精确数字」；逐项按本机
/// 导出 SLK 人工核对属「待人工」，本测试不冒充已对齐 SLK。
#[test]
fn four_race_ability_catalog_is_synthetic_structure() {
    assert_eq!(
        FOUR_RACE_ABILITY_CATALOG.len(),
        w3_core::FactionSlot::ALL.len(),
        "reason=four_faction_slots"
    );
    for (faction_index, layout) in FOUR_RACE_ABILITY_CATALOG.iter().enumerate() {
        assert_eq!(
            layout.hero_slots, 4,
            "reason=four_heroes_per_faction faction={faction_index}"
        );
        assert_eq!(
            layout.skills_per_hero, 4,
            "reason=four_skills_per_hero faction={faction_index}"
        );
        assert_eq!(
            layout.hero_basic_skills, 3,
            "reason=three_basic_skills faction={faction_index}"
        );
        assert_eq!(
            layout.hero_ultimate_skills, 1,
            "reason=one_level_six_ultimate faction={faction_index}"
        );
        assert_eq!(
            layout.hero_basic_skills + layout.hero_ultimate_skills,
            layout.skills_per_hero,
            "reason=basic_plus_ultimate_equals_skills faction={faction_index}"
        );
        assert_eq!(
            layout.unit_skills, 1,
            "reason=representative_unit_skill faction={faction_index}"
        );
        assert_eq!(
            layout.item_skills, 1,
            "reason=representative_item_skill faction={faction_index}"
        );
    }
    // 规模元数据推导的条目数与内核合成占位清单长度对齐（编译期守卫
    // 已静态断言，此处为运行期复核，防常量被悄悄改写而守卫失效）。
    assert_eq!(
        FOUR_RACE_ABILITY_CATALOG_LEN,
        w3_core::ABILITY_CATALOG_LEN,
        "reason=catalog_len_matches_kernel_synthetic_placeholder"
    );
}

/// P13：顺延项分段表按内核 9 类分类登记合成结构席位（design D2 / D3 /
/// C4 / R2）。只断言结构与分类对齐、不臆造精确条目数、不冒充已逐项
/// 对齐本机导出 SLK；数值一律 `[待核]`、以人工逐项核对为准。
#[test]
fn deferred_ability_segments_align_with_kernel_categories() {
    let all = w3_core::AbilityCategory::ALL;
    let mut seen: BTreeSet<w3_core::AbilityCategory> = BTreeSet::new();
    for segment in DEFERRED_ABILITY_SEGMENTS {
        assert!(
            all.contains(&segment.category),
            "reason=deferred_category_is_kernel_category category={:?}",
            segment.category
        );
        assert!(
            segment.seats > 0 && segment.catalog_len() == segment.seats as usize,
            "reason=deferred_segment_structural_seats category={:?}",
            segment.category
        );
        seen.insert(segment.category);
    }
    // 四族英雄普通 / 大招由 [`FOUR_RACE_ABILITY_CATALOG`] 承载，其余
    // 7 类分类由顺延项分段承载，合起来覆盖内核全量 9 类分类。
    for category in all {
        let is_hero_segment = matches!(
            category,
            w3_core::AbilityCategory::HeroBasic | w3_core::AbilityCategory::HeroUltimate
        );
        if !is_hero_segment {
            assert!(
                seen.contains(&category),
                "reason=deferred_classification_covers_category category={category:?}"
            );
        }
    }
    // 两段求和 = 内核合成占位清单长度（编译期守卫已静态断言，此处
    // 运行期复核结构与分类对齐不被悄悄改写）。
    assert_eq!(
        FOUR_RACE_ABILITY_CATALOG_LEN,
        w3_core::ABILITY_CATALOG_LEN,
        "reason=two_segment_sum_matches_kernel_catalog_len"
    );
    assert!(
        DEFERRED_ABILITY_CATALOG_LEN > 0
            && DEFERRED_ABILITY_CATALOG_LEN < FOUR_RACE_ABILITY_CATALOG_LEN,
        "reason=deferred_segment_is_proper_part_of_full_catalog"
    );
}

/// P11：`with_ability_system` 注入路径把冻结定义纳入 `content_hash()`
/// （定义层 `defs_hash`），改一段冻结常量即改哈希（CODEBUDDY §5 形态①）；
/// 该段是定义层而非权威运行态，MUST NOT 反写权威状态 / 进状态哈希。
#[test]
fn ability_system_injection_is_frozen_definitions_not_runtime_state() {
    let defs = synthetic_definitions();
    let injected = defs.ability_system();
    assert!(
        injected
            .first_difference(&w3_core::AbilitySystemDefinitions::synthetic())
            .is_none(),
        "reason=injected_definitions_are_kernel_synthetic_catalog"
    );
    assert_eq!(
        injected.abilities.entries().len(),
        w3_core::ABILITY_CATALOG_LEN,
        "reason=injected_catalog_len"
    );
    // 反向验证：改一段冻结常量 → defs_hash 必变；证明注入段确实
    // 进入 `compute_defs_hash`，不是绕过内容哈希的空登记。
    let mut altered = w3_core::AbilitySystemDefinitions::synthetic();
    altered.constants.zone_frames += 1;
    let changed = defs.clone().with_ability_system(altered);
    assert_ne!(
        defs.content_hash(),
        changed.content_hash(),
        "reason=ability_system_definitions_change_defs_hash"
    );
    // 正向：同一装配两次生成完全一致，纯编译期零文件 IO、无墙钟。
    assert_eq!(
        defs.content_hash(),
        synthetic_definitions().content_hash(),
        "reason=definitions_are_pure_and_zero_file_io"
    );
    // `ExportSource` 回落也拿到同一份注入定义（零文件 IO 证据）。
    assert!(
        ExportSource::default()
            .definitions()
            .ability_system()
            .first_difference(injected)
            .is_none(),
        "reason=export_source_fallback_carries_injected_catalog"
    );
}
