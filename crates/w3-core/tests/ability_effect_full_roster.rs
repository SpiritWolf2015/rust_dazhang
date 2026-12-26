//! M4 四族技能全量 CPU 判据：效果组合序列 / 升级链 / R5 真值消费的
//! 双实例逐帧哈希、快照往返、旧 v23 拒绝与 R7.6 边界（S3 / R5 / R6 / R7.6 /
//! ADR 0002 §6-8）。
//!
//! 复用 `ability_common` 的合成原创夹具（零文件 IO、零资产、不入库），
//! 命令流走 `submit_command` / `submit_gameplay_command` + `step()` 生产路径。

use w3_core::{
    EFFECT_COMPOSITION_HASHED_FIELDS, FactionSlot, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SnapshotError, StaticWorld,
};

mod ability_common;
use ability_common::{command_stream, hero, setup};

fn build(faction: FactionSlot) -> (RtsMatch, u64) {
    let (sim, _, content) = setup(&command_stream(faction));
    (sim, content)
}

/// 四族技能学习 / 升级 / 效果组合脚本，双实例逐帧哈希 / 快照 / 只读投影一致。
#[test]
fn four_faction_skill_streams_match_dual_instance_frame_hashes() {
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);
    for faction in FactionSlot::ALL {
        let (mut a, _) = build(faction);
        let (mut b, _) = build(faction);
        assert_eq!(
            a.ability_effect_state(),
            Default::default(),
            "reason=before_frame_zero"
        );
        for frame in 0..30 {
            a.step();
            b.step();
            assert_eq!(
                a.compute_state_hash(),
                b.compute_state_hash(),
                "reason=dual_instance_hash faction={} frame={frame}",
                faction.code()
            );
            assert_eq!(
                a.capture_snapshot(),
                b.capture_snapshot(),
                "reason=dual_instance_snapshot"
            );
            assert_eq!(
                a.ability_effect_state(),
                b.ability_effect_state(),
                "reason=dual_instance_projection"
            );
            assert_eq!(a.first_difference(&b), None, "reason=no_first_difference");
        }
        let state = a.ability_effect_state();
        assert!(!state.compositions.is_empty(), "reason=compositions_landed");
        assert!(
            !state.dispatch_counts.is_empty(),
            "reason=dispatches_landed"
        );
        assert!(
            state.upgrade_chain.contains_key(&hero()),
            "reason=upgrade_chain_landed"
        );
        for record in state.compositions.values() {
            assert!(
                record.sequence_len > 0,
                "reason=nonempty_composition_sequence"
            );
            assert!(
                record.composition_code != 0,
                "reason=composition_code_derived"
            );
            assert!(record.settled_frames > 0, "reason=settled_frames_recorded");
        }
        assert_eq!(
            EFFECT_COMPOSITION_HASHED_FIELDS.len(),
            3,
            "reason=three_diagnostic_names"
        );
    }
}

/// 快照往返从 N+1 继续一致；旧 v23 快照 / sim 版本明确拒绝。
#[test]
fn snapshot_roundtrip_continues_and_old_v23_is_rejected() {
    let (mut sim, content) = build(FactionSlot::First);
    for _ in 0..20 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert!(
        !snapshot.ability_effect.compositions.is_empty(),
        "reason=ability_effect_in_snapshot"
    );
    let mut restored =
        RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
            .expect("reason=snapshot_rejected");
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=roundtrip_hash"
    );
    assert_eq!(restored.ability_effect_state(), snapshot.ability_effect);
    restored.step();
    sim.step();
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=continue_from_n_plus_1"
    );
    assert_eq!(restored.first_difference(&sim), None);

    let mut old = snapshot.clone();
    old.version = 23;
    assert!(matches!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), content),
        Err(SnapshotError::UnsupportedVersion { found: 23 })
    ));
    let mut old_sim = snapshot;
    old_sim.sim_version = 23;
    assert!(matches!(
        RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), content),
        Err(SnapshotError::SimVersionMismatch {
            found: 23,
            expected: 24
        })
    ));
}

/// R5 真值消费与 6 级大招 / 冷却递减升级链快照可被权威状态观测。
#[test]
fn r5_consumption_and_upgrade_chain_are_authoritative() {
    let (mut sim, _) = build(FactionSlot::Third);
    for _ in 0..30 {
        sim.step();
    }
    let state = sim.ability_effect_state();
    let chain = state
        .upgrade_chain
        .get(&hero())
        .expect("reason=upgrade_chain_missing");
    assert!(chain.level >= 6, "reason=hero_reached_ultimate_level");
    assert!(chain.ultimate_unlocked, "reason=ultimate_unlocked");
    assert!(chain.learned_total > 0, "reason=abilities_learned");
    assert!(chain.cooling_frames > 0, "reason=cooling_frames_derived");
    assert!(
        state
            .compositions
            .values()
            .any(|record| record.hero_level == chain.level),
        "reason=upgrade_chain_snapshot_matches"
    );

    // 注入含 `EffectKind::Damage` 的组合序列，验证 R5 克制倍率经既有
    // `damage_ratio` 进入权威组合记录的伤害消费（默认 100% 中性）。
    let ability = 20_001;
    let defs = w3_core::FrozenDefinitions::new(
        vec![],
        vec![(
            ability,
            w3_core::AbilityDef {
                semantic_code: 0,
                levels: Vec::new(),
                mana_cost: 0,
                cooldown_frames: 0,
                cast_frames: 0,
                behavior: 0,
                effects: vec![w3_core::EffectDef {
                    kind: w3_core::EffectKind::Damage,
                    amount: 10,
                    duration_frames: 0,
                }],
            },
        )],
        vec![],
        vec![],
    )
    .expect("reason=r5_definitions_invalid");
    let cfg = w3_core::MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut damage = RtsMatch::create_with_definitions(cfg, StaticWorld::default(), defs);
    for (player, x) in [(1u8, 0i64), (2, 1)] {
        damage
            .submit_command(w3_core::Command::new(
                w3_core::Frame::new(0),
                player,
                1,
                w3_core::CommandKind::Spawn {
                    x: w3_core::SimFixed::from_int(x).unwrap(),
                    y: w3_core::SimFixed::ZERO,
                    hp: 100,
                    speed: w3_core::SimFixed::from_int(3).unwrap(),
                    attack_damage: 1,
                    attack_range: w3_core::SimFixed::from_int(10).unwrap(),
                    unit_def: 0,
                    facing: 0,
                },
            ))
            .unwrap();
    }
    damage
        .submit_gameplay_command(w3_core::GameplayCommand::new(
            w3_core::Frame::new(1),
            1,
            1,
            w3_core::GameplayCommandKind::Cast {
                caster: w3_core::EntityId::new(1).unwrap(),
                ability,
                target: w3_core::EntityId::new(2).unwrap(),
            },
        ))
        .unwrap();
    damage.step();
    damage.step();
    let ratio = damage.definitions().melee_mechanisms().damage_ratio(0, 0);
    let expected = w3_core::scale_damage_by_ratio(10, ratio);
    let composition = damage
        .ability_effect_state()
        .compositions
        .get(&(w3_core::EntityId::new(1).unwrap(), ability))
        .copied()
        .expect("reason=r5_composition_missing");
    assert_eq!(
        composition.scaled_damage, expected,
        "reason=r5_damage_consumed"
    );
    assert_eq!(composition.sequence_len, 1, "reason=single_damage_effect");
}

/// R7.6 边界：效果组合只走既有 `EffectDef` / `BehaviorCatalog`，无 JASS / 触发器 VM。
#[test]
fn r7_6_boundary_has_no_jass_or_trigger_vm() {
    let combat_src = include_str!("../src/sim_match_combat.rs");
    let effect_src = include_str!("../src/ability_effect.rs");
    let gameplay_src = include_str!("../src/gameplay.rs");
    let conditional_src = include_str!("../src/ability_conditional.rs");
    for src in [combat_src, effect_src, gameplay_src] {
        assert!(!src.contains("war3map.j"), "reason=jass_script_present");
        assert!(!src.contains("JassVm"), "reason=jass_vm_present");
        assert!(!src.contains("TriggerVm"), "reason=trigger_vm_present");
    }
    assert!(
        combat_src.contains("settle_composition"),
        "reason=effect_composition_wired"
    );
    assert!(
        conditional_src.contains("pub fn resolve_effects"),
        "reason=effect_def_composition"
    );
}
