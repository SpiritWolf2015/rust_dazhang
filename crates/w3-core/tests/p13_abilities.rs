//! P13 apply 批次 2：顺延项全量技能系统正向 CPU 回归。
//!
//! 覆盖全量分段清单的分类 / 族别 / 不规则技能数 / 合成原创 `DefId`、
//! 定义哈希敏感性、无四字符 ID 映射层、新增权威运行态四处同步、
//! 快照往返与双实例交错逐帧哈希一致。全部断言只用整数权威状态与
//! owned 投影，零文件 IO、零资产、零外部依赖，不 bump 版本，不声称
//! 双平台 / 全平台确定性有新结论；清单逐项 SLK 人工核对尚未执行，
//! 合成结构席位不冒充导出真值，也不冒充已逐项核对完成。

mod ability_common;

use std::collections::BTreeSet;

use ability_common::{assert_v11_versions, command_stream, config, hero, setup};
use w3_core::{
    ABILITY_CATALOG_BASE, ABILITY_CATALOG_LEN, ABILITY_ROSTER_HASHED_FIELDS, AbilityCastRecord,
    AbilityCatalog, AbilityCategory, AbilityRace, AbilityRosterRuntimeState,
    AbilitySystemDefinitions, BehaviorKind, FactionSlot, FrozenDefinitions, RtsMatch,
    SYNTHETIC_ABILITY_CATALOG, Snapshot, StateHasher, StaticWorld,
};

/// 冻结清单模块源码；用于静态排除四字符 ID → `DefId` 映射层。
const ABILITY_CATALOG_SOURCE: &str = include_str!("../src/ability_system.rs");
/// 新增权威运行态源码；用于静态排除浮点、无序容器与墙钟 / 异步来源。
const ABILITY_RUNTIME_SOURCE: &str = include_str!("../src/ability_runtime.rs");

/// 构造基线快照；新增权威运行态默认为空，顶层字段与 `Snapshot.gameplay` 镜像一致。
fn base_snapshot() -> (Snapshot, u64) {
    let defs = ability_common::ability_defs();
    let cfg = config(&defs);
    let mut sim = RtsMatch::create_with_definitions(cfg, StaticWorld::default(), defs.clone());
    sim.step();
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.ability_roster, snapshot.gameplay.ability_roster,
        "reason=baseline_snapshot_mirror"
    );
    (snapshot, cfg.content_hash)
}

/// 构造只改动一个权威运行态字段的变体；字段名来自稳定字段清单。
fn state_variant(field: &str) -> AbilityRosterRuntimeState {
    let mut state = AbilityRosterRuntimeState::default();
    let ability = ABILITY_CATALOG_BASE;
    match field {
        "ability_roster_learned_levels" => {
            state.learned_levels.insert((hero(), ability), 2);
        }
        "ability_roster_cooldowns" => {
            state.cooldowns.insert((hero(), ability), 7);
        }
        "ability_roster_cast_records" => {
            state.cast_records.insert(
                0,
                AbilityCastRecord {
                    caster: hero(),
                    ability,
                    category: AbilityCategory::Creep.code(),
                    race: AbilityRace::NonFaction.code(),
                    frame: 2,
                },
            );
        }
        "ability_roster_category_counts" => {
            state
                .category_counts
                .insert(AbilityCategory::NeutralHero.code(), 1);
        }
        "ability_roster_race_counts" => {
            state.race_counts.insert(AbilityRace::NonFaction.code(), 1);
        }
        "ability_roster_registered_abilities" => {
            state.registered_abilities.insert(ability);
        }
        "ability_roster_next_cast_seq" => {
            state.next_cast_seq = 9;
        }
        _ => panic!("reason=unknown_ability_roster_field field={field}"),
    }
    state
}

/// 把运行态同时注入顶层字段与 `Snapshot.gameplay` 镜像。
fn inject_roster(base: &Snapshot, state: &AbilityRosterRuntimeState) -> Snapshot {
    let mut snapshot = base.clone();
    snapshot.gameplay.ability_roster = state.clone();
    snapshot.ability_roster = state.clone();
    snapshot
}

/// 经真实恢复入口恢复快照；所有正向断言共用同一生产路径。
fn restore(snapshot: Snapshot, content: u64) -> RtsMatch {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("p13_abilities: reason=restore_ok")
}

/// 冻结清单目录的显式小端哈希，用于验证新增族别 / 分类维度进入定义哈希。
fn catalog_hash(catalog: &AbilityCatalog) -> u64 {
    let mut hasher = StateHasher::new();
    catalog.hash(&mut hasher);
    hasher.finish()
}

/// 全量分段清单：版本为 11；类别 / 族别 / 席位 / `DefId` 稳定且唯一。
#[test]
fn full_roster_catalog_categories_races_and_ids_are_stable() {
    assert_v11_versions();
    assert_eq!(
        ABILITY_CATALOG_LEN, 120,
        "reason=synthetic_structure_seat_count"
    );
    assert_eq!(
        SYNTHETIC_ABILITY_CATALOG.len(),
        ABILITY_CATALOG_LEN,
        "reason=catalog_length"
    );

    let mut ids = BTreeSet::new();
    let mut categories = BTreeSet::new();
    let mut races = BTreeSet::new();
    for (index, entry) in SYNTHETIC_ABILITY_CATALOG.iter().copied().enumerate() {
        assert_eq!(
            entry.id,
            ABILITY_CATALOG_BASE + index as u32,
            "reason=synthetic_def_id_is_sequential index={index}"
        );
        assert!(
            ids.insert(entry.id),
            "reason=synthetic_def_id_unique index={index}"
        );
        categories.insert(entry.category);
        races.insert(entry.race);
        let offset = entry
            .behavior_id
            .checked_sub(w3_core::BEHAVIOR_CATALOG_BASE)
            .expect("p13_abilities: reason=behavior_id_before_base");
        let code = u8::try_from(offset).expect("p13_abilities: reason=behavior_id_out_of_range");
        assert!(
            BehaviorKind::from_code(code).is_some(),
            "reason=catalog_behavior_registered index={index}"
        );
    }
    assert_eq!(ids.len(), ABILITY_CATALOG_LEN, "reason=all_ids_unique");
    for category in AbilityCategory::ALL {
        assert!(
            categories.contains(&category),
            "reason=category_covered category={category:?}"
        );
    }
    for race in AbilityRace::ALL {
        assert!(races.contains(&race), "reason=race_covered race={race:?}");
    }
    assert!(
        SYNTHETIC_ABILITY_CATALOG
            .iter()
            .any(|entry| entry.faction == FactionSlot::Neutral),
        "reason=neutral_faction_segment_present"
    );

    for faction in FactionSlot::ALL {
        let entries: Vec<_> = SYNTHETIC_ABILITY_CATALOG
            .iter()
            .copied()
            .filter(|entry| entry.faction == faction)
            .collect();
        assert_eq!(entries.len(), 18, "reason=four_race_fixture_size");
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.category == AbilityCategory::HeroBasic)
                .count(),
            12,
            "reason=four_race_basic_count"
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.category == AbilityCategory::HeroUltimate)
                .count(),
            4,
            "reason=four_race_ultimate_count"
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.category == AbilityCategory::Unit)
                .count(),
            1,
            "reason=four_race_unit_count"
        );
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.category == AbilityCategory::Item)
                .count(),
            1,
            "reason=four_race_item_count"
        );
    }

    let mut hero_totals = BTreeSet::new();
    let mut ultimate_counts = BTreeSet::new();
    for faction in FactionSlot::ALL {
        for hero_slot in 0u8..4 {
            let hero_entries: Vec<_> = SYNTHETIC_ABILITY_CATALOG
                .iter()
                .copied()
                .filter(|entry| {
                    entry.faction == faction
                        && entry.hero_slot == hero_slot
                        && matches!(
                            entry.category,
                            AbilityCategory::HeroBasic | AbilityCategory::HeroUltimate
                        )
                })
                .collect();
            hero_totals.insert(hero_entries.len());
            ultimate_counts.insert(
                hero_entries
                    .iter()
                    .filter(|entry| entry.category == AbilityCategory::HeroUltimate)
                    .count(),
            );
        }
    }
    assert!(
        hero_totals.contains(&3) && hero_totals.contains(&4) && hero_totals.contains(&5),
        "reason=irregular_hero_skill_counts"
    );
    assert!(
        ultimate_counts.contains(&0)
            && ultimate_counts.contains(&1)
            && ultimate_counts.contains(&2),
        "reason=irregular_ultimate_counts"
    );
}

/// 新族别 / 新分类维度 MUST 进入 `compute_defs_hash` 与快照头部 `defs_hash`。
#[test]
fn ability_catalog_definition_hash_includes_new_structure() {
    let base_catalog = AbilityCatalog::synthetic();
    let base_catalog_hash = catalog_hash(&base_catalog);

    let mut race_entries = SYNTHETIC_ABILITY_CATALOG;
    race_entries[0].race = AbilityRace::NonFaction;
    let race_catalog = AbilityCatalog::from_entries(&race_entries);
    let race_catalog_hash = catalog_hash(&race_catalog);
    assert_ne!(
        base_catalog_hash, race_catalog_hash,
        "reason=race_dimension_changes_catalog_hash"
    );

    let mut category_entries = SYNTHETIC_ABILITY_CATALOG;
    category_entries[0].category = AbilityCategory::NeutralItem;
    let category_catalog = AbilityCatalog::from_entries(&category_entries);
    let category_catalog_hash = catalog_hash(&category_catalog);
    assert_ne!(
        base_catalog_hash, category_catalog_hash,
        "reason=category_dimension_changes_catalog_hash"
    );

    let base_defs = FrozenDefinitions::empty();
    let mut race_definitions = AbilitySystemDefinitions::default();
    race_definitions.abilities = race_catalog;
    let race_defs = base_defs.clone().with_ability_system(race_definitions);
    let mut category_definitions = AbilitySystemDefinitions::default();
    category_definitions.abilities = category_catalog;
    let category_defs = base_defs.clone().with_ability_system(category_definitions);
    assert_ne!(
        base_defs.content_hash(),
        race_defs.content_hash(),
        "reason=race_definition_changes_content_hash"
    );
    assert_ne!(
        base_defs.content_hash(),
        category_defs.content_hash(),
        "reason=category_definition_changes_content_hash"
    );

    let base_match = RtsMatch::create_with_definitions(
        config(&base_defs),
        StaticWorld::default(),
        base_defs.clone(),
    );
    let race_match = RtsMatch::create_with_definitions(
        config(&race_defs),
        StaticWorld::default(),
        race_defs.clone(),
    );
    assert_ne!(
        base_match.capture_snapshot().defs_hash,
        race_match.capture_snapshot().defs_hash,
        "reason=snapshot_defs_hash_sensitive"
    );
    assert_eq!(
        base_match.ability_roster_state(),
        AbilityRosterRuntimeState::default(),
        "reason=runtime_roster_not_mixed_into_definitions"
    );
    assert_eq!(
        race_match.ability_roster_state(),
        AbilityRosterRuntimeState::default(),
        "reason=runtime_roster_not_mixed_into_variant_definitions"
    );
}

/// 新增权威运行态七字段进入哈希 / `first_difference` / 快照 / 恢复，且快照往返一致。
#[test]
fn ability_roster_runtime_state_is_four_way_synchronized() {
    let (base, content) = base_snapshot();
    for &field in ABILITY_ROSTER_HASHED_FIELDS {
        let expected = state_variant(field);
        let a = restore(base.clone(), content);
        let b = restore(inject_roster(&base, &expected), content);
        assert_ne!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=hash_detects_field field={field}"
        );
        assert_eq!(
            a.first_difference(&b),
            Some(field),
            "reason=first_difference_reports_field field={field}"
        );
        let snapshot_b = b.capture_snapshot();
        assert_eq!(
            snapshot_b.ability_roster,
            expected.clone(),
            "reason=snapshot_top_level_preserves_field field={field}"
        );
        assert_eq!(
            snapshot_b.gameplay.ability_roster,
            expected.clone(),
            "reason=snapshot_gameplay_preserves_field field={field}"
        );
        assert_eq!(
            b.ability_roster_state(),
            expected.clone(),
            "reason=owned_projection_preserves_field field={field}"
        );
        let roundtrip =
            RtsMatch::restore_snapshot(snapshot_b.clone(), StaticWorld::default(), content)
                .expect("p13_abilities: reason=roundtrip_restore_ok");
        assert_eq!(
            roundtrip.capture_snapshot(),
            snapshot_b,
            "reason=snapshot_roundtrip_equal field={field}"
        );
        assert_eq!(
            roundtrip.ability_roster_state(),
            expected,
            "reason=roundtrip_restores_field field={field}"
        );
    }
}

/// 双实例交错逐帧哈希一致，且从快照恢复后继续一致。
#[test]
fn interleaved_matches_with_full_roster_are_frame_deterministic() {
    let commands = command_stream(FactionSlot::First);
    let (mut a, _, content) = setup(&commands);
    let (mut b, _, _) = setup(&commands);
    let mut hashes = Vec::new();

    for frame in 0..24 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        let hash_a = a.compute_state_hash();
        let hash_b = b.compute_state_hash();
        assert_eq!(hash_a, hash_b, "reason=frame_hash_match frame={frame}");
        assert_eq!(
            a.first_difference(&b),
            None,
            "reason=frame_first_difference_none frame={frame}"
        );
        hashes.push(hash_a);
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=simulation_did_not_advance"
    );

    let snapshot = a.capture_snapshot();
    let mut restored =
        RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
            .expect("p13_abilities: reason=interleaved_restore_ok");
    assert_eq!(
        snapshot,
        restored.capture_snapshot(),
        "reason=snapshot_roundtrip_equal"
    );

    for _ in 0..8 {
        a.step();
        b.step();
        restored.step();
    }
    assert_eq!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=post_restore_interleaved_hash_match"
    );
    assert_eq!(
        a.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=post_restore_continues_identically"
    );
    assert_eq!(
        a.first_difference(&restored),
        None,
        "reason=post_restore_first_difference_none"
    );
}

/// 目录源码无四字符 ID 映射层；新增运行态源码无浮点 / 无序容器 / 墙钟 / 异步来源。
#[test]
fn source_has_no_four_character_mapping_or_unstable_runtime_sources() {
    for pattern in [
        "BTreeMap<[u8; 4],",
        "HashMap<[u8; 4],",
        "rawcode_to_def_id",
        "fourcc_to_def_id",
        "four_character_id",
    ] {
        assert!(
            !ABILITY_CATALOG_SOURCE.contains(pattern),
            "reason=four_character_mapping_absent pattern={pattern}"
        );
    }
    for token in [
        "f32",
        "f64",
        "HashMap",
        "DefaultHasher",
        "SystemTime",
        "Instant",
        "std::time",
        "async",
    ] {
        assert!(
            !ABILITY_RUNTIME_SOURCE.contains(token),
            "reason=unstable_runtime_source_absent token={token}"
        );
    }
}
