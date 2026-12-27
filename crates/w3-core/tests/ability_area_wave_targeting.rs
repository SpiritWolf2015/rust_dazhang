//! C13 专项回归：区域半径真值 / 多波整数帧调度 / KIND 与 ALLEGIANCE 目标允许 /
//! `def.code` 静态规则组与确定性契约（D1–D4）。
//!
//! 形态①：测试内构造反例 + 元断言防退化；经 `submit_command` /
//! `submit_gameplay_command` / `step()` / `capture_snapshot()` /
//! `compute_state_hash()` 生产接缝（CODEBUDDY.md §5 / ADR 0002）。
//! 全部为内联合成原创整数，零文件 IO、零资产、零外部依赖、零新增权威运行态字段。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::code_id;
use w3_core::{
    AREA_WAVE_RULES, AbilityDef, AbilityLevelDef, AreaWaveRule, CastPolarity, Command, CommandKind,
    DefId, EffectDef, EffectKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, StaticWorld, TARGS_WORD_BITS, TargetWord, WorldGameplayState, action_slots_by_code,
    admits, allows, area_radius_raw, area_wave_rule, conditional_effects, conditional_rule,
    declared_area_raw, has_targs_word, learned_level_at, resolve_effects, rule_active,
    rule_truth_shape, target_admitted, targs_word_bit, wave_schedule, zone_radius_raw,
};

const ABILITY: DefId = 9701;
const CASTER: u8 = 1;
const ENEMY_OWNER: u8 = 2;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const AREA_TRUTH: i64 = 9 << 16;
const RANGE_TRUTH: i64 = 5 << 16;
const POINT_TRUTH: i64 = 7 << 16;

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

/// C14：与 `w3-content::TARGS_CANON_WORDS` 逐字一致的 29 个规范词（字母序稳定序）。
///
/// 测试内独立真值，逐词比对 `TARGS_WORD_BITS` 的位序；`w3-core` 不依赖
/// `w3-content`（ADR 0002），两侧各自定义编译期常量、由专项回归比对。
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

/// C14：与 `w3-content::TARGS_ALIASES` 逐组一致的别名表（key 字母序稳定序）。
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

/// 与 `w3-content::definitions.rs::targs_mask` 同口径的测试内期望实现：
/// lowercase → 丢空 / `_` / `-` → 别名归一 → 规范词表序去重 → `1 << index`，
/// 零 FNV、未知词显式跳过；索引即 29 规范词的稳定位。
fn content_targs_mask(text: &str) -> u64 {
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

/// C13 旧 FNV 折叠口径，仅供形态①反例元断言：证明 5 组历史碰撞位已消除。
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

/// 由词面组装掩码（与 content 拆词折叠同一位或口径）。
fn mask_of(words: &[&str]) -> u64 {
    words
        .iter()
        .fold(0u64, |mask, word| mask | targs_word_bit(word))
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

/// 构造冻结定义：技能定义 + 可选角色表 + 可选 MetaData 槽位规格。
fn definitions(
    def: AbilityDef,
    roles: BTreeMap<DefId, FactionUnitRole>,
    slots: BTreeMap<(DefId, u8), u64>,
) -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_ability_meta_slots(slots)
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

fn zone_radii(sim: &RtsMatch) -> Vec<i64> {
    sim.capture_snapshot()
        .gameplay
        .abilities
        .zones
        .values()
        .map(|zone| zone.radius_raw)
        .collect()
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

/// 区域半径真值生效，点目标半径优先，中性夹具回落既有常量（形态①反例元断言）。
#[test]
fn area_radius_truth_activates_and_point_radius_wins() {
    let mut truth = level();
    truth.area_raw = AREA_TRUTH;
    truth.range_raw = RANGE_TRUTH;
    let mut range_only = level();
    range_only.range_raw = RANGE_TRUTH;
    let fallback = w3_core::SYNTHETIC_ABILITY_SYSTEM_CONSTANTS.point_radius_raw;
    assert_eq!(area_radius_raw(Some(&truth), fallback), AREA_TRUTH);
    assert_eq!(area_radius_raw(Some(&range_only), fallback), RANGE_TRUTH);
    assert_eq!(area_radius_raw(None, fallback), fallback);
    assert_eq!(area_radius_raw(Some(&level()), -1), 0);
    assert_eq!(declared_area_raw(Some(&truth)), Some(AREA_TRUTH));
    assert_eq!(declared_area_raw(Some(&level())), None);

    let area = w3_core::AbilityTargetKind::Area {
        x: 0,
        y: 0,
        radius_raw: POINT_TRUTH,
    };
    let point = w3_core::AbilityTargetKind::Point { x: 0, y: 0 };
    assert_eq!(
        zone_radius_raw(area, Some(&truth), fallback),
        POINT_TRUTH,
        "reason=point_radius_wins"
    );
    assert_eq!(
        zone_radius_raw(point, Some(&truth), fallback),
        AREA_TRUTH,
        "reason=area_truth_active"
    );
    assert_eq!(
        zone_radius_raw(point, None, fallback),
        fallback,
        "reason=c12_fallback"
    );
    // 元断言：真值、点目标半径与回落常量三者互不相同，上列断言非恒真。
    assert_ne!(AREA_TRUTH, fallback, "reason=truth_is_not_fallback");
    assert_ne!(POINT_TRUTH, AREA_TRUTH, "reason=point_is_not_truth");
    assert_ne!(
        zone_radius_raw(point, Some(&range_only), fallback),
        AREA_TRUTH,
        "reason=range_is_distinct"
    );
}

/// 生产路径：等级 `area_raw` 真值写入既有 `ZoneState.radius_raw`。
#[test]
fn production_zone_radius_consumes_area_truth() {
    let mut truth = level();
    truth.area_raw = AREA_TRUTH;
    let def = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        0,
        vec![truth],
    );
    let mut sim = build_match(definitions(def, BTreeMap::new(), BTreeMap::new()));
    sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
        .expect("reason=spawn_rejected");
    cast_point(&mut sim);
    sim.step();
    assert_eq!(
        zone_radii(&sim),
        vec![AREA_TRUTH],
        "reason=area_truth_written"
    );
    // 形态①反例元断言：中性夹具（无等级真值）逐字节回落既有常量。
    let neutral = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        0,
        Vec::new(),
    );
    let mut other = build_match(definitions(neutral, BTreeMap::new(), BTreeMap::new()));
    other
        .submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
        .expect("reason=spawn_rejected");
    cast_point(&mut other);
    other.step();
    let fallback = w3_core::SYNTHETIC_ABILITY_SYSTEM_CONSTANTS.point_radius_raw;
    assert_eq!(zone_radii(&other), vec![fallback], "reason=c12_fallback");
    assert_ne!(zone_radii(&sim), zone_radii(&other), "reason=truth_is_real");
}

/// 波数 / 波间隔为 30 Hz 整数帧调度，保底与引擎预算钳制生效。
#[test]
fn wave_schedule_is_integer_frame_and_clamped() {
    let mut explicit = level();
    explicit.data[0] = 3;
    explicit.cast_frames = 5;
    assert_eq!(wave_schedule(&explicit), (3, 5), "reason=explicit_truth");
    let mut neutral = level();
    assert_eq!(
        wave_schedule(&neutral),
        (6, 1),
        "reason=six_fallback_and_one_frame"
    );
    neutral.data[0] = 99;
    neutral.cast_frames = 8;
    assert_eq!(
        wave_schedule(&neutral),
        (16, 8),
        "reason=engine_budget_clamp"
    );
    neutral.data[0] = -2;
    assert_eq!(
        wave_schedule(&neutral),
        (0, 8),
        "reason=negative_clamped_to_zero"
    );
    // 元断言：保底 6 不是恒真结果，显式 3 与钳制 16 可区分。
    assert_ne!(
        wave_schedule(&explicit).0,
        6,
        "reason=fallback_is_not_identity"
    );
    assert_ne!(
        wave_schedule(&explicit).1,
        1,
        "reason=interval_is_not_identity"
    );
}

/// C10 `ConditionalRule::Wave` 改用 waveSchedule 口径：金额取 `data[1]`。
///
/// C21 追加段在链首：按 C20 先例逐下标断言新增段，C10 条件段紧随其后。
#[test]
fn wave_effects_carry_data_slot_and_interval() {
    let code = code_id("AHbz");
    let mut truth = level();
    truth.data[0] = 3;
    truth.data[1] = 42;
    truth.cast_frames = 5;
    let slots: BTreeMap<(DefId, u8), u64> = [(code, 0), (code, 1)]
        .into_iter()
        .map(|(key, slot)| ((key, slot), 0xabcd_1234))
        .collect();
    let defs = definitions(
        ability_def(Vec::new(), code, vec![truth]),
        BTreeMap::new(),
        slots.clone(),
    );
    let effects = conditional_effects(
        &defs,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        CastPolarity {
            ally: false,
            hostile: true,
            undead: false,
        },
    );
    // C21 追加段在链首、按 C20 先例逐下标断言新增段：`spellapi_effects()`
    // 派生的 `Wave` 取 `data[0]` 金额与 `level.duration_frames`，
    // 其后 3 段才是 C10 条件段（`data[1]` 金额与 `waveSchedule` 间隔）。
    assert_eq!(effects.len(), 4, "reason=c21_head_plus_three_waves");
    assert_eq!(
        effects[0],
        EffectDef {
            kind: EffectKind::Wave,
            amount: truth.data[0],
            duration_frames: truth.duration_frames,
        },
        "reason=c21_head_kind_amount_duration"
    );
    let waves = &effects[1..];
    assert_eq!(waves.len(), 3, "reason=three_waves");
    assert!(
        waves.iter().all(|effect| effect.kind == EffectKind::Wave
            && effect.amount == 42
            && effect.duration_frames == 5),
        "reason=wave_amount_and_interval"
    );
    // 元断言：链首追加段与首段 C10 条件段互异，逐下标断言非恒真、稳定序不变。
    assert_ne!(
        effects[0], effects[1],
        "reason=head_differs_from_first_wave"
    );
    // 形态①反例元断言：换金额真值 / 无槽位声明的结果与上列不同。
    let mut variant = level();
    variant.data[0] = 3;
    variant.data[1] = 7;
    variant.cast_frames = 5;
    let other = definitions(
        ability_def(Vec::new(), code, vec![variant]),
        BTreeMap::new(),
        slots,
    );
    let changed = conditional_effects(
        &other,
        &WorldGameplayState::default(),
        ABILITY,
        EntityId::NONE,
        CastPolarity {
            ally: false,
            hostile: true,
            undead: false,
        },
    );
    // C21 追加段在链首、按 C20 先例逐下标断言新增段：链首仍由 `data[0]`
    // 派生、不受 `data[1]` 真值变化影响，第 2 段起的 C10 条件段才取新金额。
    assert_eq!(changed.len(), 4, "reason=variant_same_chain_shape");
    assert_eq!(changed[0], effects[0], "reason=c21_head_unchanged_by_datab");
    assert_eq!(changed[1].amount, 7, "reason=amount_is_real_truth");
    let variant_waves = &changed[1..];
    assert_eq!(variant_waves.len(), 3, "reason=variant_three_waves");
    assert!(
        variant_waves
            .iter()
            .all(|effect| effect.kind == EffectKind::Wave
                && effect.amount == 7
                && effect.duration_frames == 5),
        "reason=variant_all_waves_use_truth"
    );
    assert_ne!(effects, changed, "reason=amount_is_not_constant");
    // C21 追加段在链首：C10 规则未激活时两侧都只含追加段，回落断言不变。
    let bare = definitions(
        ability_def(Vec::new(), code, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_eq!(
        conditional_effects(
            &bare,
            &WorldGameplayState::default(),
            ABILITY,
            EntityId::NONE,
            CastPolarity {
                ally: false,
                hostile: true,
                undead: false,
            },
        ),
        resolve_effects(
            &bare,
            &WorldGameplayState::default(),
            ABILITY,
            EntityId::NONE
        ),
        "reason=c12_neutral_fallback"
    );
}

/// C14：编译期词面位表与 29 规范词稳定位（content 同表同序）逐词一致。
#[test]
fn targs_word_bits_match_content_folding() {
    assert_eq!(
        TARGS_WORD_BITS.len(),
        EXPECTED_CANON_WORDS.len(),
        "reason=canon_word_count"
    );
    let mut previous = "";
    let mut seen = BTreeSet::new();
    for (index, (word, kind)) in TARGS_WORD_BITS.iter().enumerate() {
        let bit = 1u64 << index;
        assert_eq!(
            *word, EXPECTED_CANON_WORDS[index],
            "reason=canon_word_order"
        );
        assert_eq!(targs_word_bit(word), bit, "reason=stable_position_bit");
        assert_eq!(content_targs_mask(word), bit, "reason=content_stable_bit");
        assert!(has_targs_word(bit, *kind), "reason=kind_has_unique_bit");
        assert_ne!(targs_word_bit(word), 0, "reason=bit_is_not_zero");
        assert!(previous < *word, "reason=word_table_is_sorted");
        assert!(seen.insert(bit), "reason=word_table_has_no_duplicate_bits");
        previous = *word;
    }
    let text = "air,ground,enemy";
    let mask = content_targs_mask(text);
    assert_eq!(
        mask,
        mask_of(&["air", "ground", "enemy"]),
        "reason=multi_word_fold"
    );
    assert!(has_targs_word(mask, TargetWord::Air));
    assert!(has_targs_word(mask, TargetWord::Ground));
    assert!(has_targs_word(mask, TargetWord::Enemy));
    assert!(
        !has_targs_word(mask, TargetWord::Structure),
        "reason=undeclared_word_absent"
    );
    // 形态①反例元断言：旧 FNV 折叠在 5 组历史碰撞上确实同位，
    // 新稳定位必须两两不同（旧实现必失败、新实现必通过）。
    for (a, b) in [
        ("air", "self"),
        ("allies", "stru"),
        ("mech", "nonhero"),
        ("mech", "notself"),
        ("friend", "neut"),
        ("nonancient", "player"),
    ] {
        assert_eq!(
            legacy_fnv_bit(a),
            legacy_fnv_bit(b),
            "reason=legacy_collision"
        );
    }
    for (a, b) in [
        ("air", "self"),
        ("allies", "structure"),
        ("mechanical", "nonhero"),
        ("nonhero", "notself"),
        ("friend", "neutral"),
        ("nonancient", "player"),
    ] {
        assert_ne!(
            targs_word_bit(a),
            targs_word_bit(b),
            "reason=collision_removed"
        );
    }
    // 元断言：中性掩码恒放行，防位表恒 1 / 判据恒真。
    assert!(admits(0, None, false, false), "reason=neutral_mask_admits");
    assert!(allows(0, true, false, false), "reason=neutral_mask_allows");
}

/// KIND 位（air / ground / structure / organic / hero / ancient）分别命中与拒绝。
#[test]
fn kind_words_admit_or_refute_targets() {
    let building = role(true);
    let ground = role(false);
    let air_mask = mask_of(&["air"]);
    assert!(
        admits(air_mask, Some(&ground), false, true),
        "reason=air_admitted"
    );
    assert!(
        !admits(air_mask, Some(&ground), false, false),
        "reason=ground_refuted_by_air"
    );
    let ground_mask = mask_of(&["ground"]);
    assert!(
        admits(ground_mask, Some(&ground), false, false),
        "reason=ground_admitted"
    );
    assert!(
        !admits(ground_mask, Some(&ground), false, true),
        "reason=air_refuted_by_ground"
    );
    let structure_mask = mask_of(&["structure"]);
    assert!(
        admits(structure_mask, Some(&building), false, false),
        "reason=structure_admitted"
    );
    assert!(
        !admits(structure_mask, Some(&ground), false, false),
        "reason=structure_only_refutes"
    );
    let organic_mask = mask_of(&["organic"]);
    assert!(
        !admits(organic_mask, Some(&building), false, false),
        "reason=organic_refutes_building"
    );
    assert!(
        admits(organic_mask, Some(&ground), false, false),
        "reason=organic_admitted"
    );
    let hero_mask = mask_of(&["hero"]);
    assert!(
        admits(hero_mask, Some(&ground), true, false),
        "reason=hero_admitted"
    );
    assert!(
        !admits(hero_mask, Some(&ground), false, false),
        "reason=nonhero_refuted"
    );
    let mut ancient = role(false);
    ancient.uprootable = true;
    let nonancient_mask = mask_of(&["nonancient"]);
    assert!(
        !admits(nonancient_mask, Some(&ancient), false, false),
        "reason=ancient_refuted"
    );
    assert!(
        admits(nonancient_mask, Some(&ground), false, false),
        "reason=nonancient_admitted"
    );
    // 元断言：成对词不限制，证明上列拒绝来自真值位而非恒真 / 恒假。
    let pairs = mask_of(&[
        "hero",
        "nonhero",
        "ancient",
        "nonancient",
        "organic",
        "mechanical",
    ]);
    assert!(
        admits(pairs, Some(&ancient), false, false),
        "reason=pairs_restrict_nothing"
    );
    assert!(
        admits(0, Some(&building), true, true),
        "reason=neutral_mask_admits"
    );
}

/// ALLEGIANCE 位（self / friend / allies / enemy）分别命中与拒绝。
#[test]
fn allegiance_words_allow_or_refute_relations() {
    let enemy = mask_of(&["enemy"]);
    assert!(allows(enemy, false, true, false), "reason=enemy_admitted");
    assert!(
        !allows(enemy, true, false, false),
        "reason=ally_refuted_by_enemy"
    );
    let friend = mask_of(&["friend"]);
    assert!(allows(friend, true, false, false), "reason=friend_admitted");
    assert!(
        !allows(friend, false, true, false),
        "reason=enemy_refuted_by_friend"
    );
    let allies = mask_of(&["allies"]);
    assert!(allows(allies, true, false, false), "reason=allies_admitted");
    // C14：caster 特判对齐 `allegianceAdmits`，`allies` 单独只覆盖友方玩家。
    assert!(
        !allows(allies, true, false, true),
        "reason=allies_alone_spares_caster"
    );
    assert!(
        allows(mask_of(&["friend"]), true, false, true),
        "reason=friend_keeps_caster"
    );
    assert!(
        allows(mask_of(&["player"]), true, false, true),
        "reason=player_keeps_caster"
    );
    let self_only = mask_of(&["self"]);
    assert!(allows(self_only, true, false, true), "reason=self_admitted");
    assert!(
        !allows(self_only, true, false, false),
        "reason=nonself_refuted_by_self"
    );
    let notself = mask_of(&["notself"]);
    assert!(
        allows(notself, false, true, false),
        "reason=notself_admitted"
    );
    assert!(
        !allows(notself, true, false, true),
        "reason=notself_refutes_caster"
    );
    // 元断言：无 allegiance 位（只含 KIND 位）恒放行，组合判据与两部分一致。
    let kind_only = mask_of(&["ground"]);
    assert!(
        allows(kind_only, false, true, true),
        "reason=kind_only_allows"
    );
    assert!(
        target_admitted(enemy, None, false, false, false, true, false),
        "reason=combined_criterion_matches"
    );
    assert!(
        !target_admitted(enemy, None, false, false, true, false, false),
        "reason=combined_refutes"
    );
    assert!(
        !target_admitted(mask_of(&["air"]), None, false, false, false, true, false),
        "reason=kind_half_refutes"
    );
}

/// 两消费点判据一致：链入口与 Zone beneficiaries 都用同一 `target_admitted`。
#[test]
fn both_consumption_points_share_the_same_criterion() {
    let mask = mask_of(&["enemy"]);
    let mut truth = level();
    truth.targs_mask = mask;
    let def = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        0,
        vec![truth],
    );
    let mut sim = build_match(definitions(def, BTreeMap::new(), BTreeMap::new()));
    sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
        .expect("reason=caster_spawn");
    sim.submit_command(spawn(ENEMY_OWNER, 2, 4, WORKER_DEF, 3 << 16))
        .expect("reason=enemy_spawn");
    sim.submit_command(spawn(CASTER, 3, 8, WORKER_DEF, 3 << 16))
        .expect("reason=ally_spawn");
    cast_point(&mut sim);
    sim.step();
    let beneficiaries = zone_beneficiaries(&sim);
    // 命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 冻结：
    // 1 号 caster（玩家 1）、2 号友方（玩家 1 seq3）、3 号敌方（玩家 2）。
    let enemy_id = EntityId::new(3).expect("reason=entity_id");
    let expected: BTreeSet<EntityId> = [enemy_id].into_iter().collect();
    assert_eq!(beneficiaries, expected, "reason=enemy_only_beneficiaries");
    // 纯函数逐项重算同一判据（role 空表 / 非英雄 / 非飞行，与生产派生一致）。
    for (id, ally, hostile, is_self) in [
        (1u64, true, false, true),
        (2, true, false, false),
        (3, false, true, false),
    ] {
        assert_eq!(
            beneficiaries.contains(&EntityId::new(id).expect("reason=entity_id")),
            target_admitted(mask, None, false, false, ally, hostile, is_self),
            "reason=single_criterion id={id}"
        );
    }
    assert_eq!(zone_radii(&sim).len(), 1, "reason=zone_landed");
    // 形态①反例元断言：换 friend 位时受益人变为友方，证明过滤非恒真。
    let mut friendly = level();
    friendly.targs_mask = mask_of(&["friend"]);
    let other_def = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        0,
        vec![friendly],
    );
    let mut other = build_match(definitions(other_def, BTreeMap::new(), BTreeMap::new()));
    for (owner, seq, x) in [(CASTER, 1u32, 0i64), (ENEMY_OWNER, 2, 4), (CASTER, 3, 8)] {
        other
            .submit_command(spawn(owner, seq, x, WORKER_DEF, 3 << 16))
            .expect("reason=spawn_rejected");
    }
    cast_point(&mut other);
    other.step();
    assert_ne!(
        zone_beneficiaries(&other),
        beneficiaries,
        "reason=criterion_is_real"
    );
    assert!(zone_beneficiaries(&other).contains(&EntityId::new(1).expect("reason=entity_id")));
}

/// R1.4：建筑可被结构类技能判据命中，但 MUST NOT 获得 `Move` 资格。
#[test]
fn buildings_never_gain_move_eligibility_r1_4() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(
        ability_def(Vec::new(), 0, Vec::new()),
        roles,
        BTreeMap::new(),
    );
    let structure_mask = mask_of(&["structure"]);
    assert!(
        admits(structure_mask, Some(&role(true)), false, false),
        "reason=structure_target_pool_allows_building"
    );
    assert!(
        !admits(structure_mask, Some(&role(false)), false, false),
        "reason=structure_target_pool_refutes_worker"
    );
    let mut sim = build_match(defs);
    // `CommandQueue::submit` 要求 Spawn 的 speed.raw() > 0，故建筑实体只能以
    // 正 speed 出生；其不可移动性由定义层 `faction_unit_roles.is_building`
    // 与 `UnitDef.speed_raw == 0` 决定（R1.4 数据驱动判据，不是运行时速度）。
    sim.submit_command(spawn(CASTER, 1, 0, BUILDING_DEF, 3 << 16))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(CASTER, 2, 2, WORKER_DEF, 3 << 16))
        .expect("reason=worker_spawn");
    sim.step();
    let tables = sim.definition_tables();
    assert!(
        !tables.is_movable_def(BUILDING_DEF),
        "reason=building_not_movable"
    );
    assert!(tables.is_movable_def(WORKER_DEF), "reason=worker_movable");
    let selection = [
        EntityId::new(1).expect("reason=id"),
        EntityId::new(2).expect("reason=id"),
    ];
    assert_eq!(
        sim.movable_selection(&selection),
        vec![EntityId::new(2).expect("reason=id")],
        "reason=only_movable_units"
    );
    // 元断言：过滤确实发生，且判据允许建筑进技能目标池不等于放行可移动性。
    assert_ne!(
        sim.movable_selection(&selection),
        selection.to_vec(),
        "reason=filter_is_not_identity"
    );
}

/// 静态规则组：稳定 `code_id` 序、命中 / 未命中、真值门控与内容身份不变。
#[test]
fn static_rules_are_ordered_gated_and_outside_defs_hash() {
    let code_literals = [
        "ACtb", "ACtc", "AHbz", "AHtb", "AHtc", "ANrf", "AUcb", "AUfa", "AUfu",
    ];
    assert_eq!(
        AREA_WAVE_RULES.len(),
        code_literals.len(),
        "reason=rule_count"
    );
    let mut seen = BTreeSet::new();
    for (index, (literal, rule)) in code_literals.iter().zip(AREA_WAVE_RULES.iter()).enumerate() {
        assert_eq!(
            rule.code,
            code_id(literal),
            "reason=code_id_stable index={index}"
        );
        assert!(seen.insert(rule.code), "reason=no_duplicate_code");
    }
    assert!(
        AREA_WAVE_RULES
            .windows(2)
            .all(|pair| pair[0].code != pair[1].code)
    );
    // 规则组形状只复用既有 C9 / C11 / C10 静态表的真值可表达部分。
    for literal in code_literals {
        let code = code_id(literal);
        let shape = rule_truth_shape(code).expect("reason=shape_present");
        assert!(shape.semantics_kinds >= 1, "reason=c9_semantics_reused");
        assert_eq!(
            shape.action_slots,
            action_slots_by_code(code).map_or(0, |entry| entry.actions.len()),
            "reason=c11_slot_count_reused"
        );
        assert_eq!(
            shape.conditional_slots,
            conditional_rule(code).map_or(0, |rule| rule.slots().len()),
            "reason=c10_rule_count_reused"
        );
    }
    assert!(
        rule_truth_shape(code_id("ZZZZ")).is_none(),
        "reason=miss_returns_none"
    );
    let wave = area_wave_rule(code_id("AHbz")).expect("reason=wave_rule_present");
    assert!(wave.wave_field, "reason=wave_field_flag");
    assert_eq!(
        area_wave_rule(code_id("AHtb"))
            .expect("reason=shared_rule")
            .shared_handler_group,
        area_wave_rule(code_id("ACtb"))
            .expect("reason=shared_rule")
            .shared_handler_group,
        "reason=shared_handler_group"
    );
    assert!(
        area_wave_rule(code_id("ZZZZ")).is_none(),
        "reason=unregistered_code"
    );
    assert!(!rule_active(wave, None), "reason=no_level_not_active");
    assert!(
        !rule_active(wave, Some(&level())),
        "reason=no_truth_not_active"
    );
    let mut truth = level();
    truth.area_raw = AREA_TRUTH;
    assert!(rule_active(wave, Some(&truth)), "reason=truth_activates");
    // 形态①反例元断言：静态表不在 compute_defs_hash 的字节链中；
    // 相同注入定义两次构造内容身份一致，改真值则内容身份改变。
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("AREA_WAVE_RULES"),
        "reason=rules_not_hashed"
    );
    assert!(
        !gameplay_src.contains("ability_targeting"),
        "reason=no_targeting_in_defs_hash"
    );
    let def = ability_def(Vec::new(), code_id("AHbz"), vec![truth]);
    let a = definitions(def.clone(), BTreeMap::new(), BTreeMap::new());
    let b = definitions(def, BTreeMap::new(), BTreeMap::new());
    assert_eq!(
        a.content_hash(),
        b.content_hash(),
        "reason=content_identity_stable"
    );
    let changed = definitions(
        ability_def(Vec::new(), code_id("AHbz"), vec![level()]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_ne!(
        a.content_hash(),
        changed.content_hash(),
        "reason=truth_changes_identity"
    );
    let _: AreaWaveRule = *wave;
}

/// 静态规则组命中 / 未命中均逐字节回落 C12 链，等级换算钳到 levels 范围。
#[test]
fn static_rule_hit_and_miss_fall_back_to_c12_chain() {
    let code = code_id("AHbz");
    let mut truth = level();
    truth.data[0] = 2;
    let world = WorldGameplayState::default();
    let polarity = CastPolarity {
        ally: false,
        hostile: true,
        undead: false,
    };
    let registered = definitions(
        ability_def(Vec::new(), code, vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let unregistered = definitions(
        ability_def(Vec::new(), code_id("ZZZZ"), vec![truth]),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    assert_eq!(
        conditional_effects(&registered, &world, ABILITY, EntityId::NONE, polarity),
        resolve_effects(&registered, &world, ABILITY, EntityId::NONE),
        "reason=registered_without_slots_falls_back"
    );
    assert_eq!(
        conditional_effects(&unregistered, &world, ABILITY, EntityId::NONE, polarity),
        resolve_effects(&unregistered, &world, ABILITY, EntityId::NONE),
        "reason=unregistered_falls_back"
    );
    // 元断言：注入槽位后规则不再回落，证明回落断言非恒真。
    let slots: BTreeMap<(DefId, u8), u64> = [(code, 0), (code, 1)]
        .into_iter()
        .map(|(key, slot)| ((key, slot), 0x1234_5678))
        .collect();
    let active = definitions(
        ability_def(Vec::new(), code, vec![truth]),
        BTreeMap::new(),
        slots,
    );
    assert_ne!(
        conditional_effects(&active, &world, ABILITY, EntityId::NONE, polarity),
        resolve_effects(&active, &world, ABILITY, EntityId::NONE),
        "reason=gate_is_real"
    );
    let def = ability_def(Vec::new(), code, vec![level(), truth]);
    assert_eq!(
        learned_level_at(&def, 0),
        def.levels.first(),
        "reason=unlearned_first_level"
    );
    assert_eq!(
        learned_level_at(&def, 99),
        def.levels.last(),
        "reason=clamped_to_last_level"
    );
    let empty = ability_def(Vec::new(), code, Vec::new());
    assert_eq!(learned_level_at(&empty, 3), None, "reason=empty_levels");
}

/// 双实例逐帧哈希 / 快照一致，中性夹具逐字节回落，三版本号仍 24。
#[test]
fn dual_instance_and_neutral_fixture_stay_deterministic() {
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_24");
    assert_eq!(SIM_VERSION, 24, "reason=sim_version_24");
    let code = code_id("AHbz");
    let mut truth = level();
    truth.area_raw = AREA_TRUTH;
    truth.cast_frames = 4;
    truth.data[0] = 3;
    truth.data[1] = 11;
    truth.targs_mask = mask_of(&["ground", "enemy"]);
    let slots: BTreeMap<(DefId, u8), u64> = [(code, 0), (code, 1)]
        .into_iter()
        .map(|(key, slot)| ((key, slot), 0xabcd_1234))
        .collect();
    let def = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        code,
        vec![truth],
    );
    let build = || {
        let mut instance = build_match(definitions(def.clone(), BTreeMap::new(), slots.clone()));
        instance
            .submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
            .expect("reason=caster_spawn");
        instance
            .submit_command(spawn(ENEMY_OWNER, 2, 4, WORKER_DEF, 3 << 16))
            .expect("reason=enemy_spawn");
        cast_point(&mut instance);
        instance
    };
    let mut first = build();
    let mut second = build();
    let mut first_frame_radius = Vec::new();
    for frame in 0..12 {
        first.step();
        second.step();
        if frame == 0 {
            first_frame_radius = zone_radii(&first);
            assert_eq!(
                first_frame_radius,
                vec![AREA_TRUTH],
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
    // 形态①反例元断言：真值态与中性态的区域半径不同，且中性态回落常量。
    let neutral_def = ability_def(
        vec![EffectDef {
            kind: EffectKind::Zone,
            amount: 0,
            duration_frames: 1,
        }],
        code,
        Vec::new(),
    );
    let mut neutral = build_match(definitions(neutral_def, BTreeMap::new(), BTreeMap::new()));
    neutral
        .submit_command(spawn(CASTER, 1, 0, WORKER_DEF, 3 << 16))
        .expect("reason=caster_spawn");
    neutral
        .submit_command(spawn(ENEMY_OWNER, 2, 4, WORKER_DEF, 3 << 16))
        .expect("reason=enemy_spawn");
    cast_point(&mut neutral);
    neutral.step();
    let fallback = w3_core::SYNTHETIC_ABILITY_SYSTEM_CONSTANTS.point_radius_raw;
    assert_eq!(zone_radii(&neutral), vec![fallback], "reason=c12_fallback");
    assert_ne!(
        zone_radii(&neutral),
        first_frame_radius,
        "reason=truth_is_real"
    );
}
