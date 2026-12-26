//! 真实规则开关下的建筑出生、根态和延期群移回归（D3 / R1.2 / R1.4 / R13.6）。

use super::*;
use crate::{FactionSlot, FactionUnitRole, MeleeMechanismsConstants, UnitDef};

const PLAYER: u8 = 1;
const ANCIENT_DEF: DefId = 7;
const BUILDING_DEF: DefId = 8;
const WORKER_DEF: DefId = 9;
const NONBUILDING_UPROOT_FLAG_DEF: DefId = 10;
const MOVE_GROUP: u32 = 4;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixture_value")
}

fn id(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=nonzero_fixture_entity_id")
}

fn fixture(enabled: bool) -> FrozenDefinitions {
    let role = |is_building, uprootable| FactionUnitRole {
        slot: FactionSlot::Fourth,
        is_building,
        uprootable,
        requires_blight: false,
        is_worker: !is_building,
        is_undead: false,
    };
    let roles = BTreeMap::from([
        (ANCIENT_DEF, role(true, true)),
        (BUILDING_DEF, role(true, false)),
        (WORKER_DEF, role(false, false)),
        (NONBUILDING_UPROOT_FLAG_DEF, role(false, true)),
    ]);
    let classes = roles
        .keys()
        .map(|&def_id| {
            (
                def_id,
                UnitDef {
                    hp: 50,
                    mana: 0,
                    speed_raw: fixed(30).raw(),
                    damage: 0,
                    range_raw: 0,
                    supply: 0,
                    train_frames: 1,
                },
            )
        })
        .collect();
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat.rooted_ancients_block_move = enabled;
    FrozenDefinitions::new(classes, Vec::new(), Vec::new(), Vec::new())
        .expect("reason=valid_fixture_definitions")
        .with_faction_unit_roles(roles)
        .with_melee_mechanisms(constants)
}

fn create(defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: 21,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(32, 32, SimFixed::ONE), defs)
}

fn submit(sim: &mut RtsMatch, player: u8, seq: u32, kind: CommandKind) {
    sim.submit_command(Command::new(sim.clock.current(), player, seq, kind))
        .expect("reason=fixture_command_accepted");
}

fn root(sim: &mut RtsMatch, player: u8, seq: u32, ancient: EntityId, rooted: bool) {
    sim.submit_gameplay_command(GameplayCommand::new(
        sim.clock.current(),
        player,
        seq,
        GameplayCommandKind::SetAncientRoot { ancient, rooted },
    ))
    .expect("reason=fixture_root_command_accepted");
}

fn spawn_kind(def_id: DefId, y: i64, attack_damage: i64) -> CommandKind {
    CommandKind::Spawn {
        x: fixed(2),
        y: fixed(y),
        hp: 50,
        speed: fixed(30),
        attack_damage,
        attack_range: fixed(20),
        unit_def: def_id,
        facing: 0,
    }
}

fn movement(entity: EntityId, x: i64, y: i64, group: u32, append: bool) -> CommandKind {
    CommandKind::Move {
        entity,
        x: fixed(x),
        y: fixed(y),
        group,
        append,
    }
}

fn spawned(enabled: bool) -> RtsMatch {
    let mut sim = create(fixture(enabled));
    for (index, def) in [
        ANCIENT_DEF,
        BUILDING_DEF,
        WORKER_DEF,
        NONBUILDING_UPROOT_FLAG_DEF,
    ]
    .into_iter()
    .enumerate()
    {
        submit(
            &mut sim,
            PLAYER,
            index as u32,
            spawn_kind(def, 2 + index as i64, 0),
        );
    }
    sim.step();
    sim
}

fn position(sim: &RtsMatch, entity: EntityId) -> (SimFixed, SimFixed) {
    let unit = &sim.units[&entity];
    (unit.x, unit.y)
}

fn actual_root(sim: &RtsMatch, entity: EntityId) -> Option<bool> {
    sim.faction_mechanics.rooted_ancients.get(&entity).copied()
}

fn restored(sim: &RtsMatch) -> RtsMatch {
    RtsMatch::restore_snapshot(
        sim.capture_snapshot(),
        sim.world.clone(),
        sim.config.content_hash,
    )
    .expect("reason=opening_root_snapshot_restores")
}

#[test]
fn spawn_classification_blocks_direct_moves_only_when_enabled() {
    let mut real = spawned(true);
    let mut legacy = spawned(false);
    let (ancient, building, worker) = (id(1), id(2), id(3));
    assert_eq!(
        actual_root(&real, ancient),
        Some(true),
        "reason=ancient_not_rooted_at_spawn"
    );
    assert_eq!(
        real.units[&ancient].speed,
        fixed(30),
        "reason=uproot_speed_lost"
    );
    assert_eq!(
        real.units[&building].speed,
        SimFixed::ZERO,
        "reason=building_speed_not_zeroed"
    );
    assert_eq!(
        actual_root(&legacy, ancient),
        None,
        "reason=legacy_spawn_must_not_register_root"
    );
    assert_eq!(
        legacy.units[&building].speed,
        fixed(30),
        "reason=legacy_building_speed_changed"
    );
    assert!(!real.is_movable_entity(ancient) && !real.is_movable_entity(building));
    assert!(real.is_movable_entity(worker));
    assert!(legacy.is_movable_entity(ancient) && legacy.is_movable_entity(building));
    for (index, entity) in [ancient, building, worker].into_iter().enumerate() {
        for sim in [&mut real, &mut legacy] {
            submit(
                sim,
                PLAYER,
                index as u32,
                movement(entity, 15, 2 + index as i64, 0, false),
            );
        }
    }
    for sim in [&mut real, &mut legacy] {
        sim.step();
    }
    assert_eq!(
        position(&real, ancient).0,
        fixed(2),
        "reason=rooted_ancient_moved"
    );
    assert_eq!(
        position(&real, building).0,
        fixed(2),
        "reason=ordinary_building_moved"
    );
    assert_eq!(real.units[&building].order, Order::Idle);
    for (sim, entity) in [(&real, worker), (&legacy, ancient), (&legacy, building)] {
        assert!(
            position(sim, entity).0 > fixed(2),
            "reason=control_entity_did_not_move entity={entity:?}"
        );
    }
    // 同一古树根态是独立哈希分量，往返与首差异均可观测。
    let mut roundtrip = restored(&real);
    assert!(!roundtrip.is_movable_entity(ancient));
    assert_eq!(roundtrip.capture_snapshot(), real.capture_snapshot());
    assert_eq!(roundtrip.compute_state_hash(), real.compute_state_hash());
    roundtrip
        .faction_mechanics
        .rooted_ancients
        .insert(ancient, false);
    assert!(roundtrip.is_movable_entity(ancient));
    assert_ne!(roundtrip.compute_state_hash(), real.compute_state_hash());
    assert_eq!(
        real.first_difference(&roundtrip),
        Some("faction_rooted_ancients")
    );
}

#[test]
fn root_command_rechecks_owner_class_and_death_at_execution() {
    let mut sim = spawned(true);
    let (ancient, building, worker, nonbuilding) = (id(1), id(2), id(3), id(4));
    sim.drain_events();
    root(&mut sim, 2, 1, ancient, false);
    root(&mut sim, PLAYER, 1, building, false);
    root(&mut sim, PLAYER, 2, worker, true);
    root(&mut sim, PLAYER, 3, nonbuilding, true);
    root(&mut sim, PLAYER, 4, id(100), true);
    sim.step();
    assert_eq!(
        sim.faction_mechanics_state().rooted_ancients,
        BTreeMap::from([(ancient, true)])
    );
    assert!(
        !sim.drain_events()
            .iter()
            .any(|event| event.kind == EventKind::AncientRootChanged)
    );
    assert!(sim.is_movable_entity(worker) && sim.is_movable_entity(nonbuilding));

    submit(&mut sim, 2, 1, spawn_kind(WORKER_DEF, 9, 100));
    sim.step();
    let killer = id(5);
    // 攻击先结算，合法归属的拔根命令到实际执行时古树已死亡。
    submit(
        &mut sim,
        2,
        1,
        CommandKind::Attack {
            attacker: killer,
            target: ancient,
        },
    );
    root(&mut sim, PLAYER, 1, ancient, false);
    sim.step();
    assert!(
        !sim.is_alive(ancient),
        "reason=fixture_attack_did_not_kill_ancient"
    );
    assert!(!sim.is_movable_entity(ancient));
    assert_eq!(
        actual_root(&sim, ancient),
        Some(true),
        "reason=dead_ancient_root_state_changed"
    );
    assert!(
        !sim.drain_events()
            .iter()
            .any(|event| event.kind == EventKind::AncientRootChanged)
    );
}

#[test]
fn derived_and_produced_buildings_share_spawn_classification() {
    let defs = fixture(true).with_static_placements(BTreeMap::from([
        (
            0,
            StaticPlacement {
                def_id: ANCIENT_DEF,
                owner: PLAYER,
                cell_x: 2,
                cell_y: 2,
            },
        ),
        (
            1,
            StaticPlacement {
                def_id: BUILDING_DEF,
                owner: PLAYER,
                cell_x: 4,
                cell_y: 2,
            },
        ),
    ]));
    let mut sim = create(defs);
    assert_eq!(actual_root(&sim, id(1)), Some(true));
    assert!(!sim.is_movable_entity(id(1)) && !sim.is_movable_entity(id(2)));
    for (index, unit_def) in [ANCIENT_DEF, BUILDING_DEF].into_iter().enumerate() {
        sim.submit_gameplay_command(GameplayCommand::new(
            sim.clock.current(),
            PLAYER,
            index as u32,
            GameplayCommandKind::Train {
                producer: id(1),
                unit_def,
                is_building: true,
            },
        ))
        .expect("reason=fixture_production_accepted");
    }
    for _ in 0..2 {
        sim.step();
    }
    assert_eq!(
        sim.units.len(),
        4,
        "reason=production_fixtures_not_completed"
    );
    assert_eq!(
        actual_root(&sim, id(3)),
        Some(true),
        "reason=produced_ancient_not_rooted"
    );
    assert_eq!(sim.units[&id(3)].speed, fixed(30));
    assert_eq!(sim.units[&id(4)].speed, SimFixed::ZERO);
    assert!(!sim.is_movable_entity(id(3)) && !sim.is_movable_entity(id(4)));
}

#[test]
fn move_submitted_with_root_still_integrates_that_frame() {
    let mut sim = spawned(true);
    let ancient = id(1);
    root(&mut sim, PLAYER, 1, ancient, false);
    sim.step();
    assert_eq!(sim.units[&ancient].order, Order::Idle);
    let origin = position(&sim, ancient);

    submit(&mut sim, PLAYER, 1, movement(ancient, 20, 2, 0, false));
    root(&mut sim, PLAYER, 1, ancient, true);
    sim.step();
    let rooted_at = position(&sim, ancient);
    assert!(
        rooted_at.0 > origin.0,
        "reason=same_frame_move_was_not_integrated"
    );
    assert_eq!(actual_root(&sim, ancient), Some(true));
    assert_eq!(sim.units[&ancient].order, Order::Stop);
    sim.step();
    assert_eq!(
        position(&sim, ancient),
        rooted_at,
        "reason=movement_continued_after_root"
    );
}

#[test]
fn rooting_cancels_pending_group_member_and_orders_without_undoing_same_frame_motion() {
    let mut sim = spawned(true);
    let (ancient, survivor, blocker) = (id(1), id(3), id(4));
    root(&mut sim, PLAYER, 1, ancient, false);
    sim.step();
    assert!(
        sim.is_movable_entity(ancient),
        "reason=owned_ancient_not_uprooted"
    );
    let origin = position(&sim, ancient);

    // 一个规划每帧提交，以三个更早的群组确保根命令生效后原计划仍存在。
    for group in 1..MOVE_GROUP {
        submit(
            &mut sim,
            PLAYER,
            group,
            movement(blocker, 14, 5, group, false),
        );
    }
    submit(&mut sim, PLAYER, 7, movement(ancient, 18, 2, 0, false));
    submit(&mut sim, PLAYER, 8, movement(ancient, 19, 2, 0, true));
    submit(
        &mut sim,
        PLAYER,
        9,
        movement(ancient, 21, 16, MOVE_GROUP, false),
    );
    submit(
        &mut sim,
        PLAYER,
        10,
        movement(survivor, 21, 16, MOVE_GROUP, false),
    );
    sim.step();
    assert!(position(&sim, ancient).0 > origin.0);
    assert!(matches!(
        sim.units[&ancient].order,
        Order::Move { group: 0, .. }
    ));
    assert_eq!(sim.units[&ancient].pending.len(), 1);
    let plan = &sim.group_plans[&MOVE_GROUP];
    assert_eq!(
        plan.members,
        [ancient, survivor],
        "reason=ancient_not_in_delayed_plan_before_root"
    );
    assert_eq!(
        plan.progress, 2,
        "reason=ready_plan_waits_for_earlier_groups"
    );
    let survivor_slot = plan.slots[1];
    let before_root = position(&sim, ancient);

    root(&mut sim, PLAYER, 1, ancient, true);
    sim.step();
    let rooted_at = position(&sim, ancient);
    assert!(
        rooted_at.0 > before_root.0,
        "reason=legal_motion_must_integrate_before_root"
    );
    assert!(!sim.is_movable_entity(ancient));
    let unit = &sim.units[&ancient];
    assert_eq!(unit.order, Order::Stop);
    assert!(
        unit.pending.is_empty() && unit.path.is_empty() && unit.goal.is_none(),
        "reason=root_left_active_or_appended_motion"
    );
    let plan = &sim.group_plans[&MOVE_GROUP];
    assert_eq!(
        plan.members,
        [survivor],
        "reason=root_left_ancient_in_delayed_plan"
    );
    assert_eq!(plan.slots, [survivor_slot]);
    assert_eq!(plan.progress, 1);
    let mut restore = restored(&sim);
    assert_eq!(sim.capture_snapshot(), restore.capture_snapshot());
    assert_eq!(sim.compute_state_hash(), restore.compute_state_hash());
    assert_eq!(sim.first_difference(&restore), None);

    // 先恢复并拔根，再到原计划可提交帧；提交资格复核不能替代主动撤销。
    for current in [&mut sim, &mut restore] {
        root(current, PLAYER, 1, ancient, false);
        current.step();
        assert!(current.is_movable_entity(ancient));
        assert!(current.group_plans.contains_key(&MOVE_GROUP));
        current.step();
        assert!(!current.group_plans.contains_key(&MOVE_GROUP));
        assert_eq!(
            current.units[&survivor].goal,
            Some(survivor_slot),
            "reason=remaining_group_member_did_not_commit"
        );
        assert_eq!(
            position(current, ancient),
            rooted_at,
            "reason=uproot_resumed_canceled_motion"
        );
        assert_eq!(current.units[&ancient].order, Order::Stop);
    }
    assert_eq!(sim.compute_state_hash(), restore.compute_state_hash());
    assert_eq!(sim.first_difference(&restore), None);
}

#[test]
fn group_commit_rechecks_rooted_member_even_if_still_in_plan() {
    let mut sim = spawned(true);
    let (ancient, survivor) = (id(1), id(3));
    let origin = position(&sim, ancient);
    // 非法滞留成员仅由私有夹具造出，只测试提交复核，不测试根命令撤销。
    sim.enqueue_group(
        MOVE_GROUP,
        vec![
            (ancient, fixed(20), fixed(8)),
            (survivor, fixed(20), fixed(8)),
        ],
    );
    assert_eq!(sim.group_plans[&MOVE_GROUP].members, [ancient, survivor]);
    assert!(!sim.is_movable_entity(ancient));
    sim.step();
    assert!(!sim.group_plans.contains_key(&MOVE_GROUP));
    assert_eq!(
        position(&sim, ancient),
        origin,
        "reason=stale_rooted_member_was_moved"
    );
    assert_eq!(
        sim.units[&ancient].order,
        Order::Idle,
        "reason=stale_rooted_member_got_order"
    );
    assert!(matches!(
        sim.units[&survivor].order,
        Order::Move {
            group: MOVE_GROUP,
            ..
        }
    ));
}
