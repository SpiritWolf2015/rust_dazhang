//! v31 建筑放置 / 施工进度权威态的正向与反向验证（形态①反例 + 元断言）。
//!
//! 经 `w3-core` 公开 API 走真实命令面：`Build` / `Train` / `Gather` 提交、
//! `step()` 逐整数帧推进、`capture_snapshot()` / `restore_snapshot()` /
//! `compute_state_hash()` / `first_difference()`。全部 fixture 为合成原创
//! 整数，零文件资产、零墙钟、零浮点（ADR 0001 / 0002 / 0004）。
//! 覆盖：唯一 kind 码 43、冻结真值推导与显式拒单、施工进度四处同步、
//! 指定格坐标完工、建筑未完工不产兵、双实例交错 / 快照往返 / 回放一致、
//! 旧版明确拒绝与「漏接哈希 / 快照 / 诊断必判红」的退化态元断言。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    BUILD_PLACEMENT_HASHED_FIELDS, BuildingPlacementState, Command, CommandKind, DefId, EntityId,
    FactionSlot, FactionUnitRole, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandError,
    GameplayCommandKind, GameplayCommandQueue, MatchConfig, RtsMatch, SCALE, SIM_VERSION,
    SNAPSHOT_VERSION, SimFixed, SnapshotError, StateHasher, StaticWorld, UnitCostDef, UnitDef,
};

/// 工人 / 建筑 / 士兵 / 不在生产选项内的塔（合成 DefId，非导出真值）。
const WORKER_DEF: DefId = 7;
const BARRACKS_DEF: DefId = 8;
const SOLDIER_DEF: DefId = 9;
const TOWER_DEF: DefId = 10;
/// 施工整数帧数（30 Hz，ADR 0002 §2）。
const BUILD_FRAMES: u32 = 3;

fn unit_def(hp: i64, speed_raw: i64, train_frames: u32) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: SCALE,
        supply: 0,
        train_frames,
    }
}

fn zero_cost() -> UnitCostDef {
    UnitCostDef {
        gold_cost: 0,
        lumber_cost: 0,
        food_used: 0,
        food_made: 0,
    }
}

/// 三张真值表 + 建筑分类均由注入给出；空表 / 缺造价的中性回落另行验证。
fn injected_defs() -> FrozenDefinitions {
    let mut costs = BTreeMap::new();
    costs.insert(WORKER_DEF, zero_cost());
    costs.insert(
        BARRACKS_DEF,
        UnitCostDef {
            gold_cost: 1,
            lumber_cost: 0,
            food_used: 0,
            food_made: 10,
        },
    );
    costs.insert(SOLDIER_DEF, zero_cost());
    costs.insert(TOWER_DEF, zero_cost());
    let options = BTreeMap::from([
        (WORKER_DEF, BTreeSet::from([BARRACKS_DEF, SOLDIER_DEF])),
        (BARRACKS_DEF, BTreeSet::from([SOLDIER_DEF])),
    ]);
    let roles = BTreeMap::from([(
        BARRACKS_DEF,
        FactionUnitRole {
            slot: FactionSlot::First,
            is_building: true,
            requires_blight: false,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    )]);
    FrozenDefinitions::new(
        vec![
            (WORKER_DEF, unit_def(100, 3 * SCALE, 1)),
            (BARRACKS_DEF, unit_def(200, 0, BUILD_FRAMES)),
            (SOLDIER_DEF, unit_def(80, 2 * SCALE, 1)),
            (TOWER_DEF, unit_def(120, 0, 1)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_unit_costs(costs)
    .with_production_options(options)
    // `Build` 的 ②生产者能力门只查 `Builds=` 建造菜单；`Trains=` 训练表
    // 由 `Train` 路径消费，两表 MUST NOT 混用（ADR 0004 / R1.2）。
    // 不含 TOWER_DEF：验证建造菜单外的建筑被显式拒单并登记计数。
    .with_build_options(BTreeMap::from([(
        WORKER_DEF,
        BTreeSet::from([BARRACKS_DEF]),
    )]))
    .with_faction_unit_roles(roles)
}

/// 创建对局并让 frame 0 生成一个工人（id 1），同时用一次 `Gather` 攒 1 金。
fn make() -> (RtsMatch, u64, EntityId) {
    let defs = injected_defs();
    let content = defs.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    let worker = EntityId::new(1).expect("reason=worker_id");
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: SimFixed::ZERO,
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: WORKER_DEF,
            facing: 0,
        },
    ))
    .expect("reason=spawn_accepted");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::Gather {
            unit: worker,
            mine: EntityId::NONE,
        },
    ))
    .expect("reason=gather_accepted");
    sim.step();
    (sim, content, worker)
}

fn build(worker: EntityId, unit_def: DefId, cell_x: i32, cell_y: i32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Build {
            worker,
            unit_def,
            cell_x,
            cell_y,
        },
    )
}

fn train(worker: EntityId, unit_def: DefId, is_building: bool, frame: u64) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        1,
        2,
        GameplayCommandKind::Train {
            producer: worker,
            unit_def,
            is_building,
        },
    )
}

/// 正式态：施工占位与已完工占地两条字段都进 FNV-1a。
fn formal_hash(state: &BuildingPlacementState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化态：只编码占地集合，等价于「施工进度漏接哈希」。
fn degenerate_hash(state: &BuildingPlacementState) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.occupied_cells.len() as u64);
    for &(x, y) in &state.occupied_cells {
        hasher.write_i32(x);
        hasher.write_i32(y);
    }
    hasher.finish()
}

/// 四处同步①：`Build` 生成施工占位、精确扣费，完工在指定格坐标落地。
#[test]
fn build_placement_deducts_cost_and_completes_at_specified_cell() {
    let (mut sim, _, worker) = make();
    assert_eq!(
        sim.capture_snapshot().gameplay.players[&1].gold,
        1,
        "reason=gather_seed_gold"
    );
    sim.submit_gameplay_command(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=build_accepted");
    sim.step(); // frame 1：登记占位，阶段 8 递减一次。
    let snapshot = sim.capture_snapshot();
    let placement = snapshot.gameplay.building_placements.active[&(4, 3)];
    assert_eq!(placement.unit_def, BARRACKS_DEF, "reason=unit_def");
    assert_eq!(placement.worker, worker, "reason=worker");
    assert_eq!(placement.owner, 1, "reason=owner");
    assert_eq!((placement.cell_x, placement.cell_y), (4, 3), "reason=cell");
    assert_eq!(
        placement.remaining_frames,
        u64::from(BUILD_FRAMES) - 1,
        "reason=remaining_frames_decrements_once_per_frame"
    );
    assert_eq!(snapshot.gameplay.players[&1].gold, 0, "reason=cost_charged");
    assert_eq!(snapshot.positions.len(), 1, "reason=no_early_entity");
    assert!(
        snapshot
            .gameplay
            .building_placements
            .occupied_cells
            .is_empty(),
        "reason=cell_not_occupied_before_completion"
    );
    for _ in 0..BUILD_FRAMES {
        sim.step();
    }
    let done = sim.capture_snapshot();
    assert!(
        done.gameplay.building_placements.active.is_empty(),
        "reason=placement_drained"
    );
    assert!(
        done.gameplay
            .building_placements
            .occupied_cells
            .contains(&(4, 3)),
        "reason=cell_occupied_on_completion"
    );
    assert_eq!(done.positions.len(), 2, "reason=one_building_spawned");
    let spawned = done
        .positions
        .iter()
        .find(|record| record.entity != worker.value())
        .expect("reason=building_entity_exists");
    assert_eq!(spawned.def_id, BARRACKS_DEF, "reason=building_def_id");
    assert_eq!(spawned.owner, 1, "reason=building_owner");
    let center_x = 4 * SCALE + SCALE / 2;
    let center_y = 3 * SCALE + SCALE / 2;
    assert_eq!(spawned.x, center_x, "reason=spawned_at_cell_center_x");
    assert_eq!(spawned.y, center_y, "reason=spawned_at_cell_center_y");
    assert_ne!((spawned.x, spawned.y), (0, 0), "reason=not_at_producer");
}

/// 四处同步②：`Train { is_building: true }` 也走指定格坐标与占地登记。
#[test]
fn train_building_completion_uses_the_same_cell_and_occupancy() {
    let (mut sim, _, worker) = make();
    sim.submit_gameplay_command(train(worker, BARRACKS_DEF, true, 1))
        .expect("reason=train_building_accepted");
    sim.step();
    let queue = sim.capture_snapshot();
    assert_eq!(
        queue.positions[0].gameplay.production.len(),
        1,
        "reason=production_queue_kept"
    );
    for _ in 0..3 {
        sim.step();
    }
    let done = sim.capture_snapshot();
    assert!(
        done.gameplay
            .building_placements
            .occupied_cells
            .contains(&(2, 0)),
        "reason=derived_cell_occupied"
    );
    let spawned = done
        .positions
        .iter()
        .find(|record| record.entity != worker.value())
        .expect("reason=building_entity_exists");
    assert_eq!(
        spawned.x,
        2 * SCALE + SCALE / 2,
        "reason=train_building_not_at_producer_x"
    );
    assert_ne!(spawned.x, 0, "reason=train_building_not_at_producer");
}

/// 显式拒单：空实体 / 缺造价真值 / 费用不足 / 目标格不可放置 / 重复占格 /
/// 生产者能力不足，全部登记计数且不产生半初始化权威状态。
#[test]
fn build_rejections_are_explicit_and_counted() {
    let (mut sim, _, worker) = make();
    assert_eq!(
        sim.submit_gameplay_command(build(EntityId::NONE, BARRACKS_DEF, 4, 3)),
        Err(GameplayCommandError::InvalidEntity),
        "reason=none_worker_rejected"
    );
    // 缺造价真值（未登记 DefId）。
    sim.submit_gameplay_command(build(worker, 999, 4, 3))
        .expect("reason=queue_accepts_then_authority_rejects");
    // 目标格地形外 / 生产者能力不足 / 重复占格 / 费用不足（金已扣光）。
    sim.submit_gameplay_command(build(worker, BARRACKS_DEF, 99, 99))
        .expect("reason=queue_accepts_out_of_bounds");
    sim.submit_gameplay_command(build(worker, TOWER_DEF, 5, 5))
        .expect("reason=queue_accepts_capability_probe");
    sim.submit_gameplay_command(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=queue_accepts_valid");
    let mut other = build(worker, BARRACKS_DEF, 4, 3);
    other.sequence = 3;
    sim.submit_gameplay_command(other)
        .expect("reason=queue_accepts_duplicate");
    let mut no_gold = build(worker, BARRACKS_DEF, 7, 7);
    no_gold.sequence = 4;
    sim.submit_gameplay_command(no_gold)
        .expect("reason=queue_accepts_no_gold_probe");
    sim.step();
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.gameplay.building_placements.active.len(),
        1,
        "reason=only_one_legal_placement"
    );
    assert_eq!(
        snapshot.gameplay.players[&1].gold, 0,
        "reason=exact_single_charge"
    );
    let rejections = &snapshot.gameplay.neutral_buildings.placement_rejections;
    assert_eq!(rejections.get(&999).copied(), Some(1), "reason=no_truth");
    assert_eq!(
        rejections.get(&BARRACKS_DEF).copied(),
        Some(3),
        "reason=cell_capability_and_cost_rejections"
    );
    assert_eq!(
        rejections.get(&TOWER_DEF).copied(),
        Some(1),
        "reason=capability_rejection"
    );
}

/// 建筑未完工 MUST NOT 生产单位：施工期拒单、完工后同一命令被接受。
#[test]
fn building_under_construction_cannot_produce_units() {
    let (mut sim, _, worker) = make();
    sim.submit_gameplay_command(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=build_accepted");
    sim.step(); // frame 1：施工占位进行中。
    sim.submit_gameplay_command(train(worker, SOLDIER_DEF, false, 2))
        .expect("reason=train_submitted");
    sim.step(); // frame 2。
    let during = sim.capture_snapshot();
    assert!(
        during.positions[0].gameplay.production.is_empty(),
        "reason=no_unit_production_while_constructing"
    );
    assert_eq!(during.positions.len(), 1, "reason=no_early_unit_entity");
    assert!(
        !during.gameplay.building_placements.active.is_empty(),
        "reason=construction_still_active"
    );
    for _ in 0..BUILD_FRAMES {
        sim.step();
    }
    let frame = sim.read_view().tick;
    sim.submit_gameplay_command(train(worker, SOLDIER_DEF, false, frame))
        .expect("reason=train_after_completion");
    sim.step();
    let after = sim.capture_snapshot();
    // 士兵 `train_frames = 1`，同帧入队即完工，故观察产物实体而非队列项。
    assert!(
        after
            .positions
            .iter()
            .any(|record| record.def_id == SOLDIER_DEF),
        "reason=unit_production_allowed_after_completion"
    );
    // 元断言：正式态两条断言必须构成 A-B 对照（缺陷态恒成立则测试无意义）。
    assert!(
        !during
            .positions
            .iter()
            .any(|record| record.def_id == SOLDIER_DEF),
        "reason=meta_a_side"
    );
    assert!(
        after
            .positions
            .iter()
            .any(|record| record.def_id == SOLDIER_DEF),
        "reason=meta_b_side"
    );
}

/// 形态①反例 + 元断言：漏接哈希 / 快照 / 诊断必判红；旧版接纳新 tag 必判红。
#[test]
fn reverse_validation_four_sync_and_old_version_are_red_on_defect() {
    let (mut sim, content, worker) = make();
    sim.submit_gameplay_command(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=build_accepted");
    sim.step();
    let snapshot = sim.capture_snapshot();
    let base = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=restore_base");

    // 只改施工占位的剩余帧：正式哈希必不同，诊断名必为独立名。
    let mut active_variant = snapshot.clone();
    let placement = active_variant
        .gameplay
        .building_placements
        .active
        .get_mut(&(4, 3))
        .expect("reason=active_placement");
    placement.remaining_frames += 7;
    let active_sim = RtsMatch::restore_snapshot(
        active_variant.clone(),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=restore_active_variant");
    assert_ne!(
        base.compute_state_hash(),
        active_sim.compute_state_hash(),
        "reason=active_field_hashed"
    );
    assert_eq!(
        base.first_difference(&active_sim),
        Some(BUILD_PLACEMENT_HASHED_FIELDS[0]),
        "reason=independent_active_diagnosis"
    );
    // 元断言：退化态编码 MUST 碰撞（判据非恒真），正式编码 MUST 区分。
    assert_eq!(
        degenerate_hash(&snapshot.gameplay.building_placements),
        degenerate_hash(&active_variant.gameplay.building_placements),
        "reason=degenerate_hash_collides"
    );
    assert_ne!(
        formal_hash(&snapshot.gameplay.building_placements),
        formal_hash(&active_variant.gameplay.building_placements),
        "reason=formal_hash_distinguishes"
    );

    // 只改已完工占地集合：独立诊断名且哈希必不同。
    let mut cells_variant = snapshot.clone();
    cells_variant
        .gameplay
        .building_placements
        .occupied_cells
        .insert((6, 6));
    let cells_sim = RtsMatch::restore_snapshot(
        cells_variant,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=restore_cells_variant");
    assert_ne!(
        base.compute_state_hash(),
        cells_sim.compute_state_hash(),
        "reason=occupied_cells_hashed"
    );
    assert_eq!(
        base.first_difference(&cells_sim),
        Some(BUILD_PLACEMENT_HASHED_FIELDS[1]),
        "reason=independent_occupied_diagnosis"
    );

    // 旧版快照（30）明确拒绝、不静默接纳 v31 的新权威字段 / 新 tag。
    let mut old = snapshot;
    old.version = SNAPSHOT_VERSION - 1;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(
                old,
                StaticWorld::open_world(16, 16, SimFixed::ONE),
                content
            ),
            Err(SnapshotError::UnsupportedVersion { found: 34 })
        ),
        "reason=old_version_rejected"
    );
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_32");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_32");
    let src = include_str!("../src/gameplay_command_hash.rs");
    assert_eq!(
        src.matches("hasher.write_u8(43)").count(),
        1,
        "reason=unique_kind_code_43"
    );
    // 新变体 MUST 有自己的编码，不被静默当作既有 tag。
    let mut build_queue = GameplayCommandQueue::new();
    build_queue
        .submit(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=build_queue_submit");
    let mut train_queue = GameplayCommandQueue::new();
    // 除 kind 外全部冻结字段与 `Build` 命令逐项相同，断言只由编码差异成立。
    let mut train_kind = train(worker, BARRACKS_DEF, true, 1);
    train_kind.sequence = 1;
    train_queue
        .submit(train_kind)
        .expect("reason=train_queue_submit");
    let mut build_hasher = StateHasher::new();
    build_queue.hash(&mut build_hasher);
    let mut train_hasher = StateHasher::new();
    train_queue.hash(&mut train_hasher);
    assert_ne!(
        build_hasher.finish(),
        train_hasher.finish(),
        "reason=build_kind_encoding_is_distinct"
    );
}

/// 双实例交错逐帧哈希 / 快照一致 + 帧中途快照往返后继续一致。
#[test]
fn interleaved_instances_snapshot_roundtrip_and_replay_agree() {
    let (mut a, content, worker) = make();
    let (mut b, _, _) = make();
    let command = build(worker, BARRACKS_DEF, 4, 3);
    a.submit_gameplay_command(command).expect("reason=a_submit");
    b.submit_gameplay_command(command).expect("reason=b_submit");
    for frame in 0..8 {
        if frame == 3 {
            let snapshot = a.capture_snapshot();
            let mut resumed = RtsMatch::restore_snapshot(
                snapshot.clone(),
                StaticWorld::open_world(16, 16, SimFixed::ONE),
                content,
            )
            .expect("reason=snapshot_restores");
            assert_eq!(
                resumed.compute_state_hash(),
                a.compute_state_hash(),
                "reason=restore_hash"
            );
            assert_eq!(
                resumed.capture_snapshot(),
                snapshot,
                "reason=restore_snapshot_identical"
            );
            resumed.step();
            a.step();
            assert_eq!(
                resumed.compute_state_hash(),
                a.compute_state_hash(),
                "reason=resumed_frame_hash"
            );
            a = resumed;
        } else {
            a.step();
        }
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=interleaved_frame_hash"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=interleaved_snapshot"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_difference");
    }
    // 回放：同一命令脚本重放一遍得到同一终态。
    let (mut replay, _, _) = make();
    replay
        .submit_gameplay_command(build(worker, BARRACKS_DEF, 4, 3))
        .expect("reason=replay_submit");
    for _ in 0..8 {
        replay.step();
    }
    assert_eq!(
        replay.compute_state_hash(),
        b.compute_state_hash(),
        "reason=replay_matches"
    );
}
