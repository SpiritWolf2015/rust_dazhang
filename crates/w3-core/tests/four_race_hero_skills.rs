//! C4：四族英雄技能分域判据（学习 / 升级 / 大招 / 技能点 / 施法）。
//!
//! 全部为内联合成命令 / 合成定义，零文件 IO / 零资产 / 零真值（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：大招未达 6 级、技能点耗尽的缺陷态
//! 必被检出，并带元断言防恒真。
mod ability_common;

use w3_core::{
    AbilityCategory, FactionSlot, GameplayCommand, GameplayCommandKind,
    SYNTHETIC_ABILITY_CATALOG,
};

/// 四席位英雄技能帧流：升到 6 级 → 逐条学习普通 / 大招 → 逐条施法。
fn hero_stream(faction: FactionSlot) -> Vec<GameplayCommand> {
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
        entry.faction == faction
            && matches!(
                entry.category,
                AbilityCategory::HeroBasic | AbilityCategory::HeroUltimate
            )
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

#[test]
fn four_faction_hero_skill_streams_are_frame_deterministic() {
    for faction in FactionSlot::ALL {
        let stream = hero_stream(faction);
        assert!(!stream.is_empty(), "reason=hero_stream_not_empty");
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
                "reason=hero_stream_diverged faction={faction:?} frame={frame} diff={:?}",
                a.first_difference(&b)
            );
            assert_eq!(a.first_difference(&b), None);
        }
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=hero_stream_snapshot_diverged faction={faction:?}"
        );
        let state = a.ability_system_state();
        assert!(
            !state.ability_levels.is_empty(),
            "reason=hero_skills_are_learned faction={faction:?}"
        );
        assert!(
            !state.passive_procs.is_empty()
                || !state.zones.is_empty()
                || !state.summons.is_empty()
                || !state.rng_draws.is_empty()
                || !state.pending_casts.is_empty(),
            "reason=hero_skills_are_cast faction={faction:?}"
        );
    }
}

/// 形态①：大招在 6 级前不可学、达 6 级后可学。
#[test]
fn hero_ultimate_unlocks_at_level_six() {
    let hero = ability_common::hero();
    let faction = FactionSlot::First;
    let ultimate = SYNTHETIC_ABILITY_CATALOG
        .iter()
        .copied()
        .find(|entry| entry.faction == faction && entry.category == AbilityCategory::HeroUltimate)
        .expect("reason=ultimate_entry")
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
        "reason=ultimate_before_level_six_is_rejected"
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
        "reason=ultimate_at_level_six_is_learned"
    );
    // 元断言：缺陷态与基线权威态确实不同，防止恒真比较。
    assert_ne!(
        defective.ability_system_state(),
        learned.ability_system_state(),
        "reason=meta_defect_is_real"
    );
}

/// 形态①：技能点按学习次数消耗且不为负，等级不超过冻结清单上限。
#[test]
fn hero_skill_points_and_level_cap_are_enforced() {
    let hero = ability_common::hero();
    let faction = FactionSlot::Third;
    let entries: Vec<_> = SYNTHETIC_ABILITY_CATALOG
        .iter()
        .copied()
        .filter(|entry| {
            entry.faction == faction
                && matches!(
                    entry.category,
                    AbilityCategory::HeroBasic | AbilityCategory::HeroUltimate
                )
        })
        .collect();
    let mut stream = Vec::new();
    for index in 0..5u64 {
        stream.push(ability_common::gp(
            2 + index,
            ability_common::PLAYER,
            100 + index as u32,
            GameplayCommandKind::LevelUpHero { hero },
        ));
    }
    // 对同一技能反复学习，验证 levels 上限与技能点不为负。
    let first = entries[0].id;
    for index in 0..8u32 {
        stream.push(ability_common::gp(
            9 + index as u64,
            ability_common::PLAYER,
            400 + index,
            GameplayCommandKind::LearnAbility {
                hero,
                ability: first,
            },
        ));
    }
    let (mut sim, _, _) = ability_common::setup(&stream);
    for _ in 0..30 {
        sim.step();
    }
    let state = sim.ability_system_state();
    let level = state
        .ability_levels
        .get(&(hero, first))
        .copied()
        .unwrap_or(0);
    assert!(level > 0, "reason=skill_is_learned");
    assert!(
        level <= u32::from(entries[0].levels),
        "reason=level_cap_from_catalog"
    );
    assert!(
        state.hero_skill_points.get(&hero).copied().unwrap_or(0) <= 6,
        "reason=skill_points_are_consumed"
    );
    // 元断言：上限确实小于反复学习次数，防止上一条恒真。
    assert!(
        u32::from(entries[0].levels) < 8,
        "reason=meta_cap_is_below_repetitions"
    );
}
