//! C14 D3 专项回归：规范词稳定位 / 别名归一 / 5 组跨类别碰撞反例 /
//! KIND 与 ALLEGIANCE 判据分项 / 内容身份与确定性契约（形态①）。
//!
//! 测试内构造反例 + 元断言防退化：旧 FNV 折叠实现必失败、新稳定位实现必
//! 通过。`w3-core` 不依赖 `w3-content`（ADR 0002），两侧词表各自定义为编译
//! 期常量，本文件用逐字一致的独立期望词表 / 别名表逐词比对。全部为内联合成
//! 原创整数，零文件 IO、零资产、零外部依赖、零新增权威运行态字段。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::code_id;
use w3_core::{
    AbilityDef, AbilityLevelDef, Command, CommandKind, DefId, EffectDef, EffectKind, EntityId,
    FactionSlot, FactionUnitRole, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, StaticWorld, TARGS_WORD_BITS,
    TargetWord, admits, allows, has_targs_word, target_admitted, targs_word_bit,
};

const ABILITY: DefId = 9701;
const CASTER: u8 = 1;
const ENEMY_OWNER: u8 = 2;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;

/// 与 `w3-content::TARGS_CANON_WORDS` 逐字一致的 29 个规范词（字母序稳定序）。
const EXPECTED_CANON_WORDS: [&str; 29] = [
    "air",
    "alive",
    "allies",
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
    "sapper",
    "self",
    "structure",
    "terrain",
    "tree",
    "vuln",
    "wall",
    "ward",
];

/// 与 `w3-content::TARGS_ALIASES` 逐组一致的 19 组别名（key 字母序稳定序）。
const EXPECTED_ALIASES: [(&str, &str); 19] = [
    ("aliv", "alive"),
    ("alli", "allies"),
    ("allies", "allies"),
    ("ally", "allies"),
    ("debr", "debris"),
    ("enem", "enemy"),
    ("enemies", "enemy"),
    ("grou", "ground"),
    ("invulnerable", "invu"),
    ("mech", "mechanical"),
    ("neut", "neutral"),
    ("nonh", "nonhero"),
    ("nots", "notself"),
    ("orga", "organic"),
    ("play", "player"),
    ("playerunits", "player"),
    ("stru", "structure"),
    ("terr", "terrain"),
    ("vulnerable", "vuln"),
];

/// C13 的 5 组跨类别碰撞词面（旧 FNV 折叠同位，`bit55` / `bit63` / `bit44`
/// / `bit13` / `bit0`），只作元断言反例锚。
const LEGACY_COLLISIONS: [(&str, &str); 6] = [
    ("air", "self"),
    ("allies", "stru"),
    ("mech", "nonhero"),
    ("mech", "notself"),
    ("friend", "neut"),
    ("nonancient", "player"),
];

/// 碰撞组对应的规范词对（新稳定位必须两两不同）。
const CANON_PAIRS: [(&str, &str); 6] = [
    ("air", "self"),
    ("allies", "structure"),
    ("mechanical", "nonhero"),
    ("nonhero", "notself"),
    ("friend", "neutral"),
    ("nonancient", "player"),
];

/// 单个规范词的稳定位（内核查表面）。
fn bit(word: &str) -> u64 {
    targs_word_bit(word)
}

/// 由规范词组装掩码。
fn mask_of(words: &[&str]) -> u64 {
    words.iter().fold(0u64, |mask, word| mask | bit(word))
}

/// 与 `w3-content::definitions.rs::targs_mask` 同口径的测试内期望实现：
/// lowercase → 丢空 / `_` / `-` → 别名归一 → 规范词表序去重 → `1 << index`，
/// 零 FNV、未知词显式跳过。
fn expected_canon_mask(text: &str) -> u64 {
    let mut present = [false; EXPECTED_CANON_WORDS.len()];
    for raw in text.split(',') {
        let word = raw.trim().to_ascii_lowercase();
        if word.is_empty() || word == "-" || word == "_" {
            continue;
        }
        let canon = EXPECTED_ALIASES
            .iter()
            .find(|(key, _)| *key == word.as_str())
            .map_or(word.as_str(), |(_, canon)| *canon);
        if let Some(index) = EXPECTED_CANON_WORDS
            .iter()
            .position(|known| *known == canon)
        {
            present[index] = true;
        }
    }
    let mut mask = 0u64;
    for (index, hit) in present.iter().enumerate() {
        if *hit {
            mask |= 1u64 << index;
        }
    }
    mask
}

/// C13 旧 FNV 折叠，仅供形态①反例元断言。
fn legacy_fnv_bit(word: &str) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in word.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    1u64 << (hash % 64)
}

/// 合成原创等级真值（全 0 为中性夹具）。
fn level() -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        duration_frames: 0,
        hero_duration_frames: 0,
        area_raw: 0,
        range_raw: 0,
        data: [0i64; 9],
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

fn ability_def(
    effects: Vec<EffectDef>,
    semantic_code: DefId,
    levels: Vec<AbilityLevelDef>,
) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects,
        semantic_code,
        levels,
    }
}

fn unit_defs() -> Vec<(DefId, w3_core::UnitDef)> {
    let building = w3_core::UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    };
    let worker = w3_core::UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 3 << 16,
        damage: 1,
        range_raw: 10 << 16,
        supply: 1,
        train_frames: 1,
    };
    vec![(BUILDING_DEF, building), (WORKER_DEF, worker)]
}

fn role(is_building: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker: !is_building,
        is_undead: false,
    }
}

fn definitions(def: AbilityDef, roles: BTreeMap<DefId, FactionUnitRole>) -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_ability_meta_slots(BTreeMap::new())
}

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId, speed: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_raw(speed),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).expect("reason=fixed_conversion"),
            unit_def,
            facing: 0,
        },
    )
}

fn build_match(defs: FrozenDefinitions) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    )
}

fn cast_point(sim: &mut RtsMatch) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        CASTER,
        1,
        GameplayCommandKind::CastPoint {
            caster: EntityId::new(1).expect("reason=entity_id"),
            ability: ABILITY,
            x: 0,
            y: 0,
        },
    ))
    .expect("reason=cast_point_rejected");
}

fn zone_beneficiaries(sim: &RtsMatch) -> BTreeSet<EntityId> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .zones
        .values()
        .flat_map(|zone| zone.beneficiaries.iter().copied())
        .collect()
}

fn zone_radii(sim: &RtsMatch) -> Vec<i64> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .zones
        .values()
        .map(|zone| zone.radius_raw)
        .collect()
}

fn zone_effect() -> Vec<EffectDef> {
    vec![EffectDef {
        kind: EffectKind::Zone,
        amount: 0,
        duration_frames: 1,
    }]
}

/// 词表与 content 同表同序、索引即稳定位、`TargetWord` 变体一位一义。
#[test]
fn canonical_table_and_stable_positions_match_content() {
    assert_eq!(TARGS_WORD_BITS.len(), 29, "reason=canon_word_count");
    assert_eq!(EXPECTED_CANON_WORDS.len(), 29, "reason=expected_word_count");
    let mut seen = BTreeSet::new();
    for (index, (word, kind)) in TARGS_WORD_BITS.iter().enumerate() {
        let position = 1u64 << index;
        assert_eq!(
            *word, EXPECTED_CANON_WORDS[index],
            "reason=same_table_same_order index={index}"
        );
        assert_eq!(bit(word), position, "reason=index_is_stable_bit");
        assert_eq!(expected_canon_mask(word), position, "reason=content_bit");
        assert!(seen.insert(position), "reason=no_duplicate_bit");
        assert!(has_targs_word(position, *kind), "reason=kind_has_bit");
        for (other_index, (_, other)) in TARGS_WORD_BITS.iter().enumerate() {
            if other_index != index {
                assert!(
                    !has_targs_word(position, *other),
                    "reason=unique_kind_bit index={index}"
                );
            }
        }
    }
    // 形态①反例元断言：旧 FNV 折叠在 5 组碰撞上同位（旧实现非虚构），
    // 新稳定位两两不同（旧实现用同位必失败、新实现必通过）。
    for (a, b) in LEGACY_COLLISIONS {
        assert_eq!(
            legacy_fnv_bit(a),
            legacy_fnv_bit(b),
            "reason=legacy_collision"
        );
    }
    for (a, b) in CANON_PAIRS {
        assert_ne!(bit(a), bit(b), "reason=collision_removed");
    }
    // 别名 key 与大写词面不占规范位（归一由 content 单一折叠点完成）。
    for alias in ["mech", "stru", "neut", "alli", "nots", "AIR"] {
        assert_eq!(bit(alias), 0, "reason=alias_not_a_canon_bit");
    }
    assert!(admits(0, None, false, false), "reason=neutral_mask_admits");
    assert!(allows(0, true, false, false), "reason=neutral_mask_allows");
}

/// 词面全集覆盖：29 个规范词各有独立位、两两不同、可按位反查。
#[test]
fn canonical_word_surface_is_collision_free() {
    let surface = [
        "vuln",
        "invu",
        "alive",
        "debris",
        "terrain",
        "ward",
        "tree",
        "dead",
        "bridge",
        "item",
        "wall",
        "hero",
        "sapper",
        "nonsapper",
        "mechanical",
        "nonhero",
        "notself",
        "friend",
        "neutral",
        "nonancient",
        "player",
        "self",
        "allies",
        "structure",
        "air",
        "ground",
        "enemy",
        "organic",
        "ancient",
    ];
    let expected: BTreeSet<&str> = EXPECTED_CANON_WORDS.iter().copied().collect();
    let actual: BTreeSet<&str> = surface.iter().copied().collect();
    assert_eq!(actual, expected, "reason=surface_covers_canon_table");
    let mut seen = BTreeSet::new();
    for word in surface {
        let position = bit(word);
        assert_ne!(position, 0, "reason=bit_is_not_zero");
        assert_eq!(position.count_ones(), 1, "reason=single_bit");
        assert_eq!(position, expected_canon_mask(word), "reason=content_bit");
        assert!(seen.insert(position), "reason=distinct_bit word={word}");
    }
    assert_eq!(seen.len(), 29, "reason=twenty_nine_distinct_bits");
    // 元断言：位表按字母序稳定序，索引可反查词面。
    assert!(
        EXPECTED_CANON_WORDS
            .windows(2)
            .all(|pair| pair[0] < pair[1]),
        "reason=canon_words_are_sorted"
    );
    for (index, word) in EXPECTED_CANON_WORDS.iter().enumerate() {
        assert_eq!(bit(word), 1u64 << index, "reason=reverse_lookup");
    }
}

/// 别名归一：大小写 / 长短别名 / `_` 与 `-` 丢弃 / 去重 / 未知词跳过。
#[test]
fn alias_normalization_is_lowercase_dedup_and_skips_unknown() {
    assert_eq!(
        expected_canon_mask("AIR,GROUND,ENEMY"),
        mask_of(&["air", "ground", "enemy"]),
        "reason=lowercase"
    );
    assert_eq!(
        expected_canon_mask("invulnerable,vulnerable,playerunits,enemies"),
        mask_of(&["invu", "vuln", "player", "enemy"]),
        "reason=long_aliases"
    );
    for (alias, canon) in EXPECTED_ALIASES {
        assert_eq!(
            expected_canon_mask(alias),
            bit(canon),
            "reason=alias_maps_to_canon alias={alias}"
        );
    }
    assert_eq!(
        expected_canon_mask("_, -,air,air,AIR"),
        bit("air"),
        "reason=placeholder_dropped_and_dedup"
    );
    assert_eq!(
        expected_canon_mask("zzzz,air"),
        bit("air"),
        "reason=unknown_skipped"
    );
    assert_eq!(
        expected_canon_mask("unknown,word,_"),
        0,
        "reason=all_unknown_skipped"
    );
    assert_eq!(
        expected_canon_mask("AIR, MECH ,VULNERABLE"),
        mask_of(&["air", "mechanical", "vuln"]),
        "reason=trim_lowercase_alias"
    );
    // 形态①反例元断言：旧 FNV 不做 lowercase / 别名，给不同位；
    // 新归一必须给同一稳定位（不 lowercase / 不归一的旧口径必失败）。
    assert_ne!(
        legacy_fnv_bit("AIR"),
        legacy_fnv_bit("air"),
        "reason=legacy_no_lowercase"
    );
    assert_ne!(
        legacy_fnv_bit("mech"),
        legacy_fnv_bit("mechanical"),
        "reason=legacy_no_alias"
    );
    assert_eq!(
        expected_canon_mask("AIR"),
        expected_canon_mask("air"),
        "reason=new_lowercase"
    );
    assert_eq!(
        expected_canon_mask("mech"),
        expected_canon_mask("mechanical"),
        "reason=new_alias"
    );
    assert_ne!(
        bit("air"),
        legacy_fnv_bit("air"),
        "reason=zero_fnv_in_kernel"
    );
}

/// 5 组碰撞逐一给「注入 A 类位不触发 B 类 KIND 判据」的反例元断言。
#[test]
fn five_legacy_collision_groups_never_cross_trigger_kind() {
    let building = role(true);
    let ground = role(false);
    let mut ancient = role(false);
    ancient.uprootable = true;
    // bit55 air/self：`self` 位不触发 Air ALLOW-list；元断言 Air 位确实过滤。
    assert!(
        admits(bit("self"), Some(&ground), false, false),
        "reason=self_not_air"
    );
    assert!(
        !admits(bit("air"), Some(&ground), false, false),
        "reason=air_really_filters"
    );
    assert!(
        admits(bit("air"), Some(&ground), false, true),
        "reason=air_really_allows"
    );
    // bit63 allies/stru：`allies` 位不触发 Structure 单独正判。
    assert!(
        admits(bit("allies"), Some(&ground), false, false),
        "reason=allies_not_structure"
    );
    assert!(
        !admits(bit("structure"), Some(&ground), false, false),
        "reason=structure_really_filters"
    );
    assert!(
        admits(bit("structure"), Some(&building), false, false),
        "reason=structure_really_allows"
    );
    // bit44 mech/nonhero/notself：三者独立，只有 `nonhero` 排除英雄。
    assert!(
        admits(bit("notself"), Some(&ground), true, false),
        "reason=notself_not_nonhero"
    );
    assert!(
        admits(bit("mechanical"), Some(&ground), true, false),
        "reason=mechanical_not_nonhero"
    );
    assert!(
        !admits(bit("nonhero"), Some(&ground), true, false),
        "reason=nonhero_really_excludes"
    );
    assert!(
        admits(bit("nonsapper"), Some(&ground), true, false),
        "reason=nonsapper_independent"
    );
    // bit13 friend/neut：allegiance 位不触发任何 KIND 判据。
    assert!(
        admits(bit("neutral"), Some(&ancient), true, true),
        "reason=neutral_not_kind"
    );
    assert!(
        admits(bit("friend"), Some(&ancient), true, true),
        "reason=friend_not_kind"
    );
    assert!(
        !admits(bit("nonancient"), Some(&ancient), false, false),
        "reason=nonancient_really_excludes"
    );
    // bit0 nonancient/player：`player` 位不触发 nonancient 排除。
    assert!(
        admits(bit("player"), Some(&ancient), false, false),
        "reason=player_not_nonancient"
    );
    assert!(
        admits(bit("nonancient"), Some(&ground), false, false),
        "reason=nonancient_allows_ground"
    );
    assert!(
        admits(bit("nonancient"), Some(&ground), false, true),
        "reason=nonancient_not_air"
    );
}

/// 5 组碰撞逐一给「注入 A 类位不触发 B 类 ALLEGIANCE 判据」的反例元断言。
#[test]
fn five_legacy_collision_groups_never_cross_trigger_allegiance() {
    // bit55 air/self：`air` 位不激活 self 的 allegiance 过滤。
    assert!(
        allows(bit("air"), true, false, false),
        "reason=air_bit_does_not_activate_allegiance"
    );
    assert!(
        !allows(bit("self"), true, false, false),
        "reason=self_really_filters"
    );
    // bit63 allies/stru：`structure` 位不激活 allies 的 friend 判据。
    assert!(
        allows(bit("structure"), false, true, false),
        "reason=structure_bit_does_not_activate_friend"
    );
    assert!(
        !allows(bit("allies"), false, true, false),
        "reason=allies_really_filters"
    );
    // bit44 mech/nonhero/notself：两个非 notself 位不排除 caster。
    assert!(
        allows(bit("nonhero"), true, false, true),
        "reason=nonhero_not_notself"
    );
    assert!(
        allows(bit("mechanical"), true, false, true),
        "reason=mechanical_not_notself"
    );
    assert!(
        !allows(bit("notself"), true, false, true),
        "reason=notself_really_excludes"
    );
    // bit13 friend/neut：`neutral` 位不命中 caster 的 friend 特判。
    assert!(
        !allows(bit("neutral"), true, false, true),
        "reason=neutral_not_friend_caster"
    );
    assert!(
        allows(bit("friend"), true, false, true),
        "reason=friend_really_keeps_caster"
    );
    // bit0 nonancient/player：`nonancient` 位不触发 player 单独判据。
    assert!(
        allows(bit("nonancient"), false, true, false),
        "reason=nonancient_not_player"
    );
    assert!(
        !allows(bit("player"), false, true, false),
        "reason=player_really_filters"
    );
    // 元断言：全部 5 组在旧 FNV 折叠下同位（旧实现上列断言必失败）。
    for (a, b) in LEGACY_COLLISIONS {
        assert_eq!(
            legacy_fnv_bit(a),
            legacy_fnv_bit(b),
            "reason=legacy_collision_is_real"
        );
        assert_eq!(
            legacy_fnv_bit(a).count_ones(),
            1,
            "reason=legacy_single_bit"
        );
    }
}

/// KIND 判据分项命中 / 不命中：成对词 / 排除词 / 互斥 / 正判 / ALLOW-list。
#[test]
fn kind_criteria_hit_and_refute_after_c14() {
    let building = role(true);
    let ground = role(false);
    let mut ancient = role(false);
    ancient.uprootable = true;
    // 成对词 hero/nonhero 不限制，单侧词各自生效。
    let hero_pair = mask_of(&["hero", "nonhero"]);
    assert!(
        admits(hero_pair, Some(&ground), true, false),
        "reason=hero_pair_hero"
    );
    assert!(
        admits(hero_pair, Some(&ground), false, false),
        "reason=hero_pair_nonhero"
    );
    assert!(
        !admits(bit("hero"), Some(&ground), false, false),
        "reason=hero_only"
    );
    assert!(
        !admits(bit("nonhero"), Some(&ground), true, false),
        "reason=nonhero_only"
    );
    // 成对词 ancient/nonancient 不限制，`nonancient` 单独是排除词。
    let ancient_pair = mask_of(&["ancient", "nonancient"]);
    assert!(
        admits(ancient_pair, Some(&ancient), false, false),
        "reason=ancient_pair"
    );
    assert!(
        !admits(bit("nonancient"), Some(&ancient), false, false),
        "reason=nonancient_excludes"
    );
    assert!(
        admits(bit("ancient"), Some(&ancient), false, false),
        "reason=ancient_not_exclusion"
    );
    // `nonsapper` / `sapper` 成对不限制；[取舍] 无 sapper 权威字段不排除实体。
    assert!(
        admits(bit("nonsapper"), Some(&ground), false, false),
        "reason=nonsapper_tradeoff"
    );
    assert!(
        admits(
            mask_of(&["nonsapper", "sapper"]),
            Some(&ground),
            false,
            false
        ),
        "reason=sapper_pair"
    );
    // `organic` 与 `mechanical` 互斥（建筑为无机近似），成对时抵消。
    assert!(
        !admits(bit("organic"), Some(&building), false, false),
        "reason=organic_excludes"
    );
    assert!(
        admits(
            mask_of(&["organic", "mechanical"]),
            Some(&building),
            false,
            false
        ),
        "reason=organic_pair"
    );
    // `structure` 且无 ground/air 时单独正判，搭配 ground 后走 ALLOW-list。
    assert!(
        !admits(bit("structure"), Some(&ground), false, false),
        "reason=structure_positive"
    );
    assert!(
        admits(bit("structure"), Some(&building), false, false),
        "reason=structure_allows"
    );
    assert!(
        admits(
            mask_of(&["structure", "ground"]),
            Some(&ground),
            false,
            false
        ),
        "reason=structure_with_ground"
    );
    // air|ground|structure 三分 ALLOW-list（building→structure、flying→air）。
    assert!(
        !admits(bit("air"), Some(&ground), false, false),
        "reason=air_refutes_ground"
    );
    assert!(
        admits(bit("air"), Some(&ground), false, true),
        "reason=air_allows_flying"
    );
    assert!(
        !admits(bit("ground"), Some(&ground), false, true),
        "reason=ground_refutes_flying"
    );
    assert!(
        admits(mask_of(&["air", "ground"]), Some(&ground), false, true),
        "reason=allow_list_union"
    );
    assert!(
        !admits(mask_of(&["air", "ground"]), Some(&building), false, false),
        "reason=building_not_ground"
    );
    // 无 KIND 位恒放行（中性夹具逐字节回落 C13 链）。
    assert!(
        admits(0, Some(&building), true, true),
        "reason=neutral_mask"
    );
    assert!(
        admits(bit("enemy"), Some(&building), true, true),
        "reason=allegiance_only_mask"
    );
}

/// ALLEGIANCE 判据分项命中 / 不命中与两消费点同源 helper。
#[test]
fn allegiance_criteria_hit_and_refute_after_c14() {
    // 友方组合：`friend = friend | player | allies`。
    for word in ["friend", "player", "allies"] {
        assert!(allows(bit(word), true, false, false), "reason=friend_group");
        assert!(
            !allows(bit(word), false, true, false),
            "reason=hostile_refuted"
        );
    }
    // 无 `enemy|friend|self|neutral|notself` 任一词时恒放行。
    assert!(
        allows(bit("air"), false, true, true),
        "reason=no_allegiance_word"
    );
    assert!(
        allows(
            mask_of(&["ground", "structure", "vuln"]),
            false,
            true,
            false
        ),
        "reason=kind_only_mask"
    );
    // caster 特判：`self` 或 `friend` / `player` 才命中 caster。
    for word in ["self", "friend", "player"] {
        assert!(allows(bit(word), true, false, true), "reason=caster_hit");
    }
    for word in ["allies", "enemy", "neutral", "air"] {
        let expected = word == "air";
        assert_eq!(
            allows(bit(word), true, false, true),
            expected,
            "reason=caster_gate word={word}"
        );
    }
    // `notself` 排除 caster、非 caster 放行；敌对需 `enemy`；`neutral` [取舍]。
    assert!(
        !allows(bit("notself"), true, false, true),
        "reason=notself_excludes_caster"
    );
    assert!(
        allows(bit("notself"), false, true, false),
        "reason=notself_allows_other"
    );
    assert!(allows(bit("enemy"), false, true, false), "reason=enemy_hit");
    assert!(
        allows(mask_of(&["enemy", "friend"]), false, true, false),
        "reason=enemy_with_friend"
    );
    assert!(
        allows(bit("neutral"), true, false, false),
        "reason=neutral_allows_non_hostile"
    );
    assert!(
        !allows(bit("neutral"), false, true, false),
        "reason=neutral_refutes_hostile"
    );
    // `player` 单独仅同 owner；兜底 `friend`。
    assert!(
        allows(bit("player"), true, false, false),
        "reason=player_same_owner"
    );
    assert!(
        !allows(bit("enemy"), true, false, false),
        "reason=friend_fallback"
    );
    // 组合 helper 与两半判据同源，两消费点不会分叉。
    for mask in [0, bit("enemy"), bit("friend"), mask_of(&["air", "enemy"])] {
        for (ally, hostile, is_self) in [
            (true, false, true),
            (true, false, false),
            (false, true, false),
        ] {
            assert_eq!(
                target_admitted(mask, None, false, false, ally, hostile, is_self),
                admits(mask, None, false, false) && allows(mask, ally, hostile, is_self),
                "reason=single_helper"
            );
        }
    }
}

/// 生产路径：两消费点用稳定位判据，换掩码受益人变化（形态①反例元断言）。
#[test]
fn both_consumption_points_share_stable_bit_criterion() {
    let build = |mask: u64| {
        let mut truth = level();
        truth.targs_mask = mask;
        let mut sim = build_match(definitions(
            ability_def(zone_effect(), code_id("AHbz"), vec![truth]),
            BTreeMap::new(),
        ));
        for (owner, seq, x) in [(CASTER, 1u32, 0i64), (ENEMY_OWNER, 2, 4), (CASTER, 3, 8)] {
            sim.submit_command(spawn(owner, seq, x, WORKER_DEF, 3 << 16))
                .expect("reason=spawn_rejected");
        }
        cast_point(&mut sim);
        sim.step();
        sim
    };
    let enemy_mask = expected_canon_mask("enemy");
    assert_eq!(
        enemy_mask,
        bit("enemy"),
        "reason=canon_mask_feeds_production"
    );
    let hostile_sim = build(enemy_mask);
    let beneficiaries = zone_beneficiaries(&hostile_sim);
    let enemy_id = EntityId::new(3).expect("reason=entity_id");
    let expected: BTreeSet<EntityId> = [enemy_id].into_iter().collect();
    assert_eq!(beneficiaries, expected, "reason=enemy_only_beneficiaries");
    for (id, ally, hostile, is_self) in [
        (1u64, true, false, true),
        (2, true, false, false),
        (3, false, true, false),
    ] {
        assert_eq!(
            beneficiaries.contains(&EntityId::new(id).expect("reason=entity_id")),
            target_admitted(enemy_mask, None, false, false, ally, hostile, is_self),
            "reason=single_criterion id={id}"
        );
    }
    // 形态①反例元断言：换 friend 位受益人变为友方，证明过滤不是恒真。
    let friendly_sim = build(expected_canon_mask("friend"));
    let friendly = zone_beneficiaries(&friendly_sim);
    assert_ne!(friendly, beneficiaries, "reason=criterion_is_real");
    assert!(friendly.contains(&EntityId::new(1).expect("reason=entity_id")));
}

/// R1.4：建筑可被结构类判据命中，但 MUST NOT 获得 `Move` 资格。
#[test]
fn buildings_never_gain_move_eligibility_r1_4_c14() {
    let structure_mask = expected_canon_mask("stru");
    assert_eq!(
        structure_mask,
        bit("structure"),
        "reason=alias_is_canonical_bit"
    );
    assert!(
        admits(structure_mask, Some(&role(true)), false, false),
        "reason=building_admitted"
    );
    assert!(
        !admits(structure_mask, Some(&role(false)), false, false),
        "reason=worker_refuted"
    );
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let mut sim = build_match(definitions(ability_def(Vec::new(), 0, Vec::new()), roles));
    sim.submit_command(spawn(CASTER, 1, 0, BUILDING_DEF, 3 << 16))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(CASTER, 2, 2, WORKER_DEF, 3 << 16))
        .expect("reason=worker_spawn");
    sim.step();
    assert!(
        !sim.definition_tables().is_movable_def(BUILDING_DEF),
        "reason=building_not_movable"
    );
    assert!(
        sim.definition_tables().is_movable_def(WORKER_DEF),
        "reason=worker_movable"
    );
    let selection = [
        EntityId::new(1).expect("reason=id"),
        EntityId::new(2).expect("reason=id"),
    ];
    assert_eq!(
        sim.movable_selection(&selection),
        vec![EntityId::new(2).expect("reason=id")],
        "reason=only_movable_units"
    );
    assert_ne!(
        sim.movable_selection(&selection),
        selection.to_vec(),
        "reason=filter_is_not_identity"
    );
}

/// `defs_hash` 随 `targs_mask` 规范值变化而变（ADR 0004），三版本号仍 24。
#[test]
fn defs_hash_follows_canonical_targs_mask_and_versions_stay_24() {
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    let defs_for = |text: &str| {
        let mut truth = level();
        truth.targs_mask = expected_canon_mask(text);
        definitions(
            ability_def(Vec::new(), code_id("AHbz"), vec![truth]),
            BTreeMap::new(),
        )
    };
    let enemy = defs_for("air,ground,enemy");
    let friend = defs_for("air,ground,friend");
    assert_ne!(
        enemy.content_hash(),
        friend.content_hash(),
        "reason=truth_changes_identity"
    );
    assert_eq!(
        enemy.content_hash(),
        defs_for("AIR,GROU,ENEMIES").content_hash(),
        "reason=alias_stable_identity"
    );
    assert_ne!(
        defs_for("enemy").content_hash(),
        defs_for("").content_hash(),
        "reason=neutral_distinct"
    );
    // golden hash 两次实跑一致：同定义构造两次内容身份不变。
    assert_eq!(
        enemy.content_hash(),
        defs_for("air,ground,enemy").content_hash(),
        "reason=golden_twice"
    );
    // 元断言：静态词表按 C9 先例不进 compute_defs_hash 的字节链。
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("TARGS_WORD_BITS"),
        "reason=word_table_not_hashed"
    );
    assert!(
        !gameplay_src.contains("ability_targeting"),
        "reason=targeting_not_hashed"
    );
    assert!(
        gameplay_src.contains("level.targs_mask"),
        "reason=targs_mask_still_hashed"
    );
}

/// 双实例逐帧哈希 / 快照一致、中性夹具逐字节回落 C13 链。
#[test]
fn dual_instance_and_neutral_fixture_stay_deterministic_c14() {
    let build = |truths: Vec<AbilityLevelDef>| {
        let mut sim = build_match(definitions(
            ability_def(zone_effect(), code_id("AHbz"), truths),
            BTreeMap::new(),
        ));
        sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
            .expect("reason=caster_spawn");
        sim.submit_command(spawn(ENEMY_OWNER, 2, 4, WORKER_DEF, 3 << 16))
            .expect("reason=enemy_spawn");
        cast_point(&mut sim);
        sim
    };
    let mut truth = level();
    truth.area_raw = 9 << 16;
    truth.targs_mask = expected_canon_mask("ground,enemy");
    let mut first = build(vec![truth.clone()]);
    let mut second = build(vec![truth.clone()]);
    let mut first_frame_radius = Vec::new();
    for frame in 0..12 {
        first.step();
        second.step();
        if frame == 0 {
            first_frame_radius = zone_radii(&first);
            assert_eq!(
                first_frame_radius,
                vec![9 << 16],
                "reason=truth_zone_landed"
            );
        }
        assert_eq!(
            first.compute_state_hash(),
            second.compute_state_hash(),
            "reason=dual_instance_hash frame={frame}"
        );
        assert_eq!(
            first.capture_snapshot(),
            second.capture_snapshot(),
            "reason=dual_instance_snapshot"
        );
    }
    assert_eq!(
        first.first_difference(&second),
        None,
        "reason=no_first_difference"
    );
    // 中性夹具（mask == 0 / 无等级真值）逐字节回落 C13 链，且真值态可区分。
    let mut neutral = build(Vec::new());
    neutral.step();
    let fallback = w3_core::SYNTHETIC_ABILITY_SYSTEM_CONSTANTS.point_radius_raw;
    assert_eq!(zone_radii(&neutral), vec![fallback], "reason=c12_fallback");
    assert_ne!(
        zone_radii(&neutral),
        first_frame_radius,
        "reason=truth_is_real"
    );
    let mut zero_mask = build(vec![level()]);
    zero_mask.step();
    assert_eq!(
        zone_beneficiaries(&zero_mask),
        zone_beneficiaries(&neutral),
        "reason=mask_zero_fallback"
    );
    assert_eq!(
        zone_radii(&zero_mask),
        vec![fallback],
        "reason=mask_zero_radius_fallback"
    );
}
