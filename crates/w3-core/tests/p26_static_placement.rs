//! p26 第 1 批（tasks 1.1 / 1.2 / 1.4）：静态摆放内容身份派生的生产入口回归。
//!
//! 全部经 `create_with_definitions` / `submit_command` /
//! `submit_gameplay_command` / `step()` / `capture_snapshot()` /
//! `restore_snapshot()` 生产接缝；同源双实例交错逐帧哈希相等、派生实体
//! 集合一致、只改一个身份字段在帧 0 前可诊断失败、非零帧快照往返、
//! 旧 v18 明确拒绝与 AI 目标合法性不退化（ADR 0002 §6-8 / R12.4 / R12.7）。

use std::collections::BTreeMap;

use w3_core::{
    Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, NEUTRAL_OWNER, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot,
    SnapshotError, StaticPlacement, StaticWorld, UnitDef, static_placement_identity,
};

const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const SEED: u64 = 0x5eed;
const PLACEMENT_COUNT: usize = 4;

/// 合成原创整数单位定义（`[待核]`、非原版数值、不入库）。
fn unit_defs() -> Vec<(u32, UnitDef)> {
    vec![
        (
            1,
            UnitDef {
                hp: 100,
                mana: 50,
                speed_raw: SimFixed::from_int(3).unwrap().raw(),
                damage: 10,
                range_raw: SimFixed::from_int(10).unwrap().raw(),
                supply: 1,
                train_frames: 2,
            },
        ),
        (
            2,
            UnitDef {
                hp: 200,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 2,
            },
        ),
    ]
}

/// 静态摆放登记段：按稳定索引顺序确定存活归属与 `EntityId` 生成顺序。
fn placements() -> BTreeMap<u32, StaticPlacement> {
    let mut table = BTreeMap::new();
    table.insert(
        1,
        StaticPlacement {
            def_id: 1,
            owner: HUMAN,
            cell_x: 2,
            cell_y: 3,
        },
    );
    table.insert(
        2,
        StaticPlacement {
            def_id: 2,
            owner: ENEMY,
            cell_x: 4,
            cell_y: 5,
        },
    );
    table.insert(
        3,
        StaticPlacement {
            def_id: 1,
            owner: NEUTRAL_OWNER,
            cell_x: 6,
            cell_y: 7,
        },
    );
    table.insert(
        4,
        StaticPlacement {
            def_id: 1,
            owner: ENEMY,
            cell_x: 8,
            cell_y: 9,
        },
    );
    table
}

fn defs() -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), Vec::new(), Vec::new(), Vec::new())
        .unwrap()
        .with_static_placements(placements())
}

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn config(content_hash: u64) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash,
    }
}

/// 生产创建接缝：静态摆放不再由 `Spawn` 上行，只传同一冻结输入。
fn make(content_hash: u64) -> RtsMatch {
    RtsMatch::create_with_definitions(config(content_hash), world(), defs())
}

fn restore(snapshot: Snapshot, content_hash: u64) -> Result<RtsMatch, SnapshotError> {
    RtsMatch::restore_snapshot(snapshot, world(), content_hash)
}

/// 帧 0 仅剩「开局实体与可玩预放」；派生态已由创建路径确立。
fn opening_commands(sim: &mut RtsMatch) {
    sim.submit_command(Command::new(
        Frame::new(0),
        HUMAN,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_int(1).unwrap(),
            y: SimFixed::from_int(1).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    ))
    .unwrap();
    sim.submit_command(Command::new(
        Frame::new(1),
        HUMAN,
        2,
        CommandKind::Move {
            entity: EntityId::new(1).unwrap(),
            x: SimFixed::from_int(5).unwrap(),
            y: SimFixed::from_int(3).unwrap(),
            group: 0,
            append: false,
        },
    ))
    .unwrap();
}

fn enable_ai(sim: &mut RtsMatch, target: u8) {
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        target,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .unwrap();
}

/// 同源双实例（只改提交交错次序）逐帧哈希相等、派生实体集合一致。
#[test]
fn two_instances_with_same_frozen_identity_match_frame_hashes() {
    let content = defs().content_hash();
    let mut a = make(content);
    let mut b = make(content);
    opening_commands(&mut a);
    // 倒序提交只改变到达序号，不改变稳定排序键（ADR 0002 §3）。
    let mut reversed = vec![
        Command::new(
            Frame::new(1),
            HUMAN,
            2,
            CommandKind::Move {
                entity: EntityId::new(1).unwrap(),
                x: SimFixed::from_int(5).unwrap(),
                y: SimFixed::from_int(3).unwrap(),
                group: 0,
                append: false,
            },
        ),
        Command::new(
            Frame::new(0),
            HUMAN,
            1,
            CommandKind::Spawn {
                x: SimFixed::from_int(1).unwrap(),
                y: SimFixed::from_int(1).unwrap(),
                hp: 100,
                speed: SimFixed::from_int(3).unwrap(),
                attack_damage: 10,
                attack_range: SimFixed::from_int(10).unwrap(),
                unit_def: 0,
                facing: 0,
            },
        ),
    ];
    reversed.reverse();
    for command in reversed {
        b.submit_command(command).unwrap();
    }
    assert_eq!(a.static_placement_state(), b.static_placement_state());
    assert_eq!(
        a.static_placement_state().entity_ids,
        vec![1, 2, 3, 4],
        "reason=derived_entity_ids_stable"
    );
    assert_eq!(a.first_difference(&b), None);

    for frame in 0..30 {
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
            "reason=interleaved_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(
            a.first_difference(&b),
            None,
            "reason=interleaved_difference frame={frame}"
        );
        assert_eq!(
            a.static_placement_state(),
            b.static_placement_state(),
            "reason=derived_state_diverged frame={frame}"
        );
    }
}

/// 派生实体经既有 `UnitState` 路径确立存活归属、定义数值与稳定生成顺序。
#[test]
fn derived_entities_establish_alive_ownership_and_stable_ids() {
    let sim = make(defs().content_hash());
    let snap = sim.capture_snapshot();
    let expected: Vec<u64> = (1..=PLACEMENT_COUNT as u64).collect();
    assert_eq!(snap.static_placement.entity_ids, expected);
    assert_eq!(sim.static_placement_state().entity_ids, expected);
    assert_eq!(snap.alive_entities, expected);
    assert_eq!(snap.next_entity_id, PLACEMENT_COUNT as u64 + 1);
    assert_eq!(
        snap.static_placement.identity,
        static_placement_identity(
            snap.defs_hash,
            snap.content_hash,
            snap.seed,
            snap.world_identity
        ),
        "reason=identity_bound_to_frozen_inputs"
    );

    let frozen = defs();
    for (slot, placement) in placements().values().enumerate() {
        let record = snap
            .positions
            .iter()
            .find(|record| record.entity == slot as u64 + 1)
            .unwrap();
        let def = frozen.units().get(&placement.def_id).unwrap();
        let center =
            world().cell_center(w3_core::GridCell::new(placement.cell_x, placement.cell_y));
        assert_eq!(record.def_id, placement.def_id);
        assert_eq!(record.owner, placement.owner);
        assert!(record.alive, "reason=alive_ownership_established");
        assert_eq!(record.hp, def.hp);
        assert_eq!(record.speed, def.speed_raw);
        assert_eq!(record.attack_damage, def.damage);
        assert_eq!(record.x, center.0.raw());
        assert_eq!(record.y, center.1.raw());
        assert_eq!(record.gameplay.mana, def.mana);
        assert_eq!(record.gameplay.max_mana, def.mana);
    }
    // 派生不消耗主 LCG / 不写命令队列 / 不产生历史事件。
    assert_eq!(snap.rng, SEED);
    assert!(snap.pending_commands.is_empty());
    assert_eq!(snap.next_event_seq, 0);
}

/// 只改一个身份字段：派生身份不同、帧 0 前可诊断且恢复显式拒绝。
#[test]
fn single_identity_field_change_is_rejected_before_frame_zero() {
    let content = defs().content_hash();
    let a = make(content);
    let b = make(content ^ 1);
    assert_ne!(
        a.static_placement_state().identity,
        b.static_placement_state().identity,
        "reason=identity_tracks_content_hash"
    );
    assert_eq!(
        a.static_placement_state().entity_ids,
        b.static_placement_state().entity_ids,
        "reason=derived_entity_set_unchanged"
    );
    assert_eq!(a.first_difference(&b), Some("content_hash"));

    let snapshot = a.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION);
    assert!(matches!(
        restore(snapshot.clone(), b.config().content_hash),
        Err(SnapshotError::ContentMismatch)
    ));
    // 只改派生身份一个字段即须在帧 0 前拒绝、不静默回退。
    let mut corrupt_identity = snapshot.clone();
    corrupt_identity.static_placement.identity ^= 1;
    assert!(matches!(
        restore(corrupt_identity, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 只改生成顺序一个字段同样显式拒绝。
    let mut corrupt_entities = snapshot.clone();
    corrupt_entities.static_placement.entity_ids.clear();
    assert!(matches!(
        restore(corrupt_entities, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 正式态恢复成功且哈希一致。
    let restored = restore(snapshot, content).unwrap();
    assert_eq!(a.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(a.first_difference(&restored), None);
}

/// 内容哈希 / seed / 定义哈希 / 世界身份四类反例均不产生可静默分叉。
#[test]
fn frozen_identity_mismatches_are_explicitly_rejected() {
    let content = defs().content_hash();
    let mut sim = make(content);
    sim.step();
    let base = sim.capture_snapshot();

    let mut wrong_seed = base.clone();
    wrong_seed.seed ^= 1;
    assert!(matches!(
        restore(wrong_seed, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    let mut wrong_defs_hash = base.clone();
    wrong_defs_hash.defs_hash ^= 1;
    assert!(matches!(
        restore(wrong_defs_hash, content),
        Err(SnapshotError::DefsMismatch)
    ));
    let mut wrong_world = base.clone();
    wrong_world.world_identity ^= 1;
    assert!(matches!(
        restore(wrong_world, content),
        Err(SnapshotError::WorldMismatch)
    ));
    assert!(matches!(
        restore(base.clone(), content ^ 1),
        Err(SnapshotError::ContentMismatch)
    ));
    assert_eq!(
        restore(base, content).unwrap().compute_state_hash(),
        sim.compute_state_hash()
    );
}

/// 非零帧 v19 快照往返：派生状态不重复创建、逐帧哈希一致。
#[test]
fn nonzero_frame_v19_snapshot_roundtrip_continues_identically() {
    let content = defs().content_hash();
    let mut original = make(content);
    opening_commands(&mut original);
    for _ in 0..10 {
        original.step();
    }
    let snapshot = original.capture_snapshot();
    assert_eq!(snapshot.version, 35, "reason=snapshot_version_26");
    assert_eq!(snapshot.sim_version, 35, "reason=sim_version_26");
    assert_eq!(snapshot.static_placement, original.static_placement_state());
    let mut restored = restore(snapshot.clone(), content).unwrap();
    assert_eq!(original.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(original.first_difference(&restored), None);
    assert_eq!(
        restored.capture_snapshot().alive_entities.len(),
        snapshot.alive_entities.len()
    );

    let mut reference = make(content);
    opening_commands(&mut reference);
    for _ in 0..30 {
        reference.step();
    }
    for frame in 10..30 {
        original.step();
        restored.step();
        assert_eq!(
            original.compute_state_hash(),
            restored.compute_state_hash(),
            "reason=restore_diverged frame={frame} diff={:?}",
            original.first_difference(&restored)
        );
        assert_eq!(original.first_difference(&restored), None);
    }
    assert_eq!(
        reference.compute_state_hash(),
        restored.compute_state_hash()
    );
    assert_eq!(
        restored.static_placement_state(),
        snapshot.static_placement,
        "reason=no_duplicate_derivation"
    );
    assert_eq!(
        restored.capture_snapshot().next_entity_id,
        reference.capture_snapshot().next_entity_id,
        "reason=id_counter_continues"
    );
}

/// 旧 v18 快照以英文明确拒绝，不提供跨版本迁移。
#[test]
fn old_v18_snapshot_is_explicitly_rejected() {
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_26");
    let content = defs().content_hash();
    let mut sim = make(content);
    sim.step();
    let base = sim.capture_snapshot();
    let mut old_version = base.clone();
    old_version.version = 18;
    assert!(matches!(
        restore(old_version, content),
        Err(SnapshotError::UnsupportedVersion { found: 18 })
    ));
    let mut old_sim = base;
    old_sim.sim_version = 18;
    assert!(matches!(
        restore(old_sim, content),
        Err(SnapshotError::SimVersionMismatch {
            found: 18,
            expected: SIM_VERSION
        })
    ));
}

/// 派生实体下 AI 目标合法性不退化：各端 `run_ai` 重算一致，中立不交 AI。
#[test]
fn ai_target_uses_only_derived_alive_owned_entities() {
    let content = defs().content_hash();
    let mut a = make(content);
    let mut b = make(content);
    enable_ai(&mut a, ENEMY);
    enable_ai(&mut b, ENEMY);
    for frame in 0..25 {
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
            "reason=ai_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
    }
    let snap = a.capture_snapshot();
    assert!(snap.gameplay.ai.targets.contains(&ENEMY));
    // 中立派生实体（索引 3 → id 3）不得被 AI 接管。
    let neutral = snap.positions.iter().find(|p| p.entity == 3).unwrap();
    assert_eq!(neutral.owner, NEUTRAL_OWNER);
    assert_eq!(
        neutral.gameplay.gathered, 0,
        "reason=neutral_not_given_to_ai"
    );
    // 敌席派生实体确实被 `run_ai` 重算触及（各端一致）。
    for id in [2, 4] {
        let owned = snap.positions.iter().find(|p| p.entity == id).unwrap();
        assert_eq!(owned.owner, ENEMY);
        assert!(
            owned.gameplay.gathered > 0,
            "reason=enemy_ai_recomputed id={id}"
        );
    }

    // 中立 / 未分配席开启 AI 不得获得目标。
    let mut neutral_ai = make(content);
    enable_ai(&mut neutral_ai, NEUTRAL_OWNER);
    for _ in 0..25 {
        neutral_ai.step();
    }
    assert!(neutral_ai.capture_snapshot().gameplay.ai.targets.is_empty());
}
