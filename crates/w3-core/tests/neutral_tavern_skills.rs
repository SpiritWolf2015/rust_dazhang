//! C5：酒馆 / 中立英雄、野怪、中立建筑技能分域判据。
//!
//! 全部为内联合成命令 / 合成定义，零文件 IO / 零资产 / 零真值（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：剔除野怪条目、中立英雄大招未达
//! 6 级的缺陷态必被检出，并带元断言防恒真。
mod ability_common;

use w3_core::{AbilityCategory, GameplayCommand, GameplayCommandKind, SYNTHETIC_ABILITY_CATALOG};

const NEUTRAL_CATEGORIES: [AbilityCategory; 4] = [
    AbilityCategory::NeutralHero,
    AbilityCategory::NeutralHeroUltimate,
    AbilityCategory::Creep,
    AbilityCategory::NeutralUnit,
];

/// 顺延项全量分类帧流：升到 6 级 → 逐条学习 / 施法。
fn neutral_stream(include_creep: bool) -> Vec<GameplayCommand> {
    let hero = ability_common::hero();
    let target = ability_common::target();
    let mut commands = Vec::new();
    for index in 0..5u64 {
        commands.push(ability_common::gp(
            2 + index,
            ability_common::PLAYER,
            100 + index as u32,
            GameplayCommandKind::LevelUpHero { hero },
        ));
    }
    let mut frame = 8u64;
    let mut sequence = 200u32;
    for entry in SYNTHETIC_ABILITY_CATALOG.iter().copied().filter(|entry| {
        NEUTRAL_CATEGORIES.contains(&entry.category)
            && (include_creep || entry.category != AbilityCategory::Creep)
    }) {
        commands.push(ability_common::gp(
            frame,
            ability_common::PLAYER,
            sequence,
            GameplayCommandKind::LearnAbility {
                hero,
                ability: entry.id,
            },
        ));
        frame += 1;
        sequence += 1;
        commands.push(ability_common::gp(
            frame,
            ability_common::PLAYER,
            sequence,
            GameplayCommandKind::Cast {
                caster: hero,
                ability: entry.id,
                target,
            },
        ));
        frame += 1;
        sequence += 1;
    }
    commands
}

fn authority_is_touched(sim: &w3_core::RtsMatch) -> bool {
    let state = sim.ability_system_state();
    !state.passive_procs.is_empty()
        || !state.zones.is_empty()
        || !state.summons.is_empty()
        || !state.rng_draws.is_empty()
        || !state.pending_casts.is_empty()
        || !state.ability_levels.is_empty()
}

#[test]
fn neutral_category_streams_are_frame_deterministic() {
    let stream = neutral_stream(true);
    assert!(!stream.is_empty(), "reason=neutral_stream_not_empty");
    let (mut a, _, _) = ability_common::setup(&stream);
    let (mut b, _, _) = ability_common::setup(&stream);
    for frame in 0..60 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=neutral_stream_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
    }
    assert_eq!(a.capture_snapshot(), b.capture_snapshot());
    assert!(
        authority_is_touched(&a),
        "reason=neutral_skills_reach_authority_state"
    );
    // 四类顺延项都在合成清单中有席位，元断言防止空流恒真。
    for category in NEUTRAL_CATEGORIES {
        assert!(
            SYNTHETIC_ABILITY_CATALOG
                .iter()
                .any(|entry| entry.category == category),
            "reason=category_has_seat category={category:?}"
        );
    }
}

/// 形态①：中立英雄大招在 6 级前不可学、达 6 级后可学。
#[test]
fn neutral_hero_ultimate_requires_level_six() {
    let hero = ability_common::hero();
    let ultimate = SYNTHETIC_ABILITY_CATALOG
        .iter()
        .copied()
        .find(|entry| entry.category == AbilityCategory::NeutralHeroUltimate)
        .expect("reason=neutral_ultimate_entry")
        .id;
    let early = ability_common::gp(
        3,
        ability_common::PLAYER,
        300,
        GameplayCommandKind::LearnAbility {
            hero,
            ability: ultimate,
        },
    );
    let (mut defective, _, _) = ability_common::setup(&[early]);
    for _ in 0..12 {
        defective.step();
    }
    assert!(
        !defective
            .ability_system_state()
            .ability_levels
            .contains_key(&(hero, ultimate)),
        "reason=neutral_ultimate_before_six_rejected"
    );
    let mut baseline = Vec::new();
    for index in 0..5u64 {
        baseline.push(ability_common::gp(
            2 + index,
            ability_common::PLAYER,
            100 + index as u32,
            GameplayCommandKind::LevelUpHero { hero },
        ));
    }
    baseline.push(ability_common::gp(
        9,
        ability_common::PLAYER,
        300,
        GameplayCommandKind::LearnAbility {
            hero,
            ability: ultimate,
        },
    ));
    let (mut learned, _, _) = ability_common::setup(&baseline);
    for _ in 0..20 {
        learned.step();
    }
    assert!(
        learned
            .ability_system_state()
            .ability_levels
            .contains_key(&(hero, ultimate)),
        "reason=neutral_ultimate_at_six_learned"
    );
    assert_ne!(
        defective.ability_system_state(),
        learned.ability_system_state(),
        "reason=meta_defect_is_real"
    );
}

/// 形态①：剔除野怪条目的缺陷态必被检出；非英雄分类无需学习即可施法。
#[test]
fn creep_and_neutral_unit_skills_cast_without_learning() {
    let hero = ability_common::hero();
    let target = ability_common::target();
    let non_hero: Vec<_> = SYNTHETIC_ABILITY_CATALOG
        .iter()
        .copied()
        .filter(|entry| {
            matches!(
                entry.category,
                AbilityCategory::Creep | AbilityCategory::NeutralUnit
            )
        })
        .collect();
    assert!(!non_hero.is_empty(), "reason=meta_non_hero_entries_exist");
    let mut direct = Vec::new();
    for (index, entry) in non_hero.iter().enumerate() {
        direct.push(ability_common::gp(
            2 + index as u64,
            ability_common::PLAYER,
            400 + index as u32,
            GameplayCommandKind::Cast {
                caster: hero,
                ability: entry.id,
                target,
            },
        ));
    }
    let (mut sim, _, _) = ability_common::setup(&direct);
    for _ in 0..30 {
        sim.step();
    }
    assert!(
        authority_is_touched(&sim),
        "reason=direct_cast_reaches_authority"
    );

    let full = neutral_stream(true);
    let stripped = neutral_stream(false);
    assert_ne!(
        full.len(),
        stripped.len(),
        "reason=meta_creep_removal_is_real"
    );
    let (mut with_creep, _, _) = ability_common::setup(&full);
    let (mut without_creep, _, _) = ability_common::setup(&stripped);
    for _ in 0..40 {
        with_creep.step();
        without_creep.step();
    }
    assert_ne!(
        with_creep.compute_state_hash(),
        without_creep.compute_state_hash(),
        "reason=creep_defect_would_be_caught"
    );
}
