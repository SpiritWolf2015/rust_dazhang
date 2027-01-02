//! v32 采木命令 / 木材工人权威态的正向与反向验证（形态①反例 + 元断言）。
//!
//! 经 `w3-core` 公开 API 走真实命令面：`HarvestLumber` / `Gather` /
//! `SetAi` / `Move` 提交、`step()` 逐整数帧推进、`capture_snapshot()` /
//! `restore_snapshot()` / `compute_state_hash()` / `first_difference()` /
//! `movable_selection()`。全部 fixture 为合成原创整数，零文件资产、
//! 零墙钟、零浮点（ADR 0001 / 0002 / 0004）。覆盖：命令经同一校验门、
//! 冻结定义层资源点判据、携木往返逐帧、`lumber` 真实入账、不可移动
//! 实体不进 `Move`、四处同步、旧版拒绝、双实例交错 / 快照往返 / 回放、
//! 以及「`Gather{mine:NONE}` 旧形状无法冒充采木往返」的反例元断言。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandError, GameplayCommandKind,
    GameplayCommandQueue, LUMBER_HARVEST_HASHED_FIELDS, LumberHarvestState, LumberPhase,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, SnapshotError, StateHasher, StaticWorld, UnitDef,
};

const WORKER_DEF: DefId = 7;
const TREE_DEF: DefId = 8;
const OTHER_DEF: DefId = 9;
/// 注入的每趟木材真值（合成整数，非导出真值）。
const LUMBER_PER_TRIP: i64 = 10;
/// 工人与资源点相距 2 格 → 每相位 2 个整数帧。
const TRIP_FRAMES: u64 = 2;

fn unit_def(hp: i64, speed_raw: i64) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: SCALE,
        supply: 0,
        train_frames: 1,
    }
}

/// 注入三张定义层判据：资源点类别表 / 四族角色 / 每趟木材真值。
fn injected_defs() -> FrozenDefinitions {
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.gather_lumber_base = LUMBER_PER_TRIP;
    // R1.4：开启定义层建筑规则，使建筑 / 资源点的权威速度钳为 0。
    mechanisms.combat.rooted_ancients_block_move = true;
    let roles = BTreeMap::from([
        // 四族策略按 census 冻结角色登记派生真实族码，工人 MUST 有本族
        // 角色登记，否则决策编排显式不产出（不靠席位号合成族码）。
        (
            WORKER_DEF,
            FactionUnitRole {
                slot: FactionSlot::First,
                is_building: false,
                requires_blight: false,
                uprootable: false,
                is_worker: true,
                is_undead: false,
            },
        ),
        (
            TREE_DEF,
            FactionUnitRole {
                slot: FactionSlot::Neutral,
                is_building: true,
                requires_blight: false,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        ),
        (
            OTHER_DEF,
            FactionUnitRole {
                slot: FactionSlot::First,
                is_building: true,
                requires_blight: false,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        ),
    ]);
    FrozenDefinitions::new(
        vec![
            (WORKER_DEF, unit_def(100, 3 * SCALE)),
            (TREE_DEF, unit_def(200, 0)),
            (OTHER_DEF, unit_def(120, 0)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_lumber_resources(BTreeSet::from([TREE_DEF]))
    .with_faction_unit_roles(roles)
    .with_melee_mechanisms(mechanisms)
}

fn spawn(sequence: u32, x: i64, speed: i64, unit_def: DefId) -> Command {
    Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_raw(speed),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def,
            facing: 0,
        },
    )
}

/// frame 0 生成工人（id1）/ 树木资源点（id2）/ 普通建筑（id3）。
fn make() -> (RtsMatch, u64, EntityId, EntityId, EntityId) {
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
    sim.submit_command(spawn(1, 0, 3 * SCALE, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.submit_command(spawn(2, 2, 3 * SCALE, TREE_DEF))
        .expect("reason=tree_spawn");
    sim.submit_command(spawn(3, 3, 3 * SCALE, OTHER_DEF))
        .expect("reason=other_spawn");
    sim.step();
    let worker = EntityId::new(1).expect("reason=worker_id");
    let tree = EntityId::new(2).expect("reason=tree_id");
    let other = EntityId::new(3).expect("reason=other_id");
    (sim, content, worker, tree, other)
}

fn harvest(worker: EntityId, tree: EntityId) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::HarvestLumber { worker, tree },
    )
}

/// 正式态：工人表与拒单计数两条字段都进 FNV-1a。
fn formal_hash(state: &LumberHarvestState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化态：只编码工人键与相位，等价于「携木量漏接哈希」。
fn degenerate_hash(state: &LumberHarvestState) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.workers.len() as u64);
    for (&id, worker) in &state.workers {
        hasher.write_u64(id.value());
        hasher.write_u8(worker.phase.code());
    }
    hasher.finish()
}

/// 采木命令经同一校验门；携木往返逐帧可复现，返回相位才真实入账。
#[test]
fn harvest_roundtrip_frames_and_lumber_credit_are_authoritative() {
    let (mut sim, _, worker, tree, _) = make();
    assert_eq!(
        sim.submit_gameplay_command(harvest(EntityId::NONE, tree)),
        Err(GameplayCommandError::InvalidEntity),
        "reason=none_worker_rejected"
    );
    assert_eq!(
        sim.submit_gameplay_command(harvest(worker, EntityId::NONE)),
        Err(GameplayCommandError::InvalidEntity),
        "reason=none_tree_rejected"
    );
    sim.submit_gameplay_command(harvest(worker, tree))
        .expect("reason=harvest_accepted");
    sim.step(); // frame 1：登记作业 + 阶段 8 递减一次。
    let first = sim.capture_snapshot();
    let worker_state = first.gameplay.lumber_harvest.workers[&worker];
    assert_eq!(worker_state.tree, tree, "reason=target_is_authoritative");
    assert_eq!(worker_state.phase, LumberPhase::ToTree, "reason=to_tree");
    assert_eq!(worker_state.carried_lumber, 0, "reason=no_early_carry");
    assert_eq!(
        worker_state.remaining_frames,
        TRIP_FRAMES - 1,
        "reason=integer_frame_decrement"
    );
    assert_eq!(
        first
            .gameplay
            .players
            .get(&1)
            .map(|e| e.lumber)
            .unwrap_or(0),
        0,
        "reason=no_early_credit"
    );
    for _ in 0..TRIP_FRAMES {
        sim.step();
    }
    let returning = sim.capture_snapshot();
    assert_eq!(
        returning.gameplay.lumber_harvest.workers[&worker].phase,
        LumberPhase::Returning,
        "reason=returning_phase"
    );
    assert_eq!(
        returning.gameplay.lumber_harvest.workers[&worker].carried_lumber, LUMBER_PER_TRIP,
        "reason=carried_from_frozen_truth"
    );
    assert_eq!(
        returning
            .gameplay
            .players
            .get(&1)
            .map(|e| e.lumber)
            .unwrap_or(0),
        0,
        "reason=no_credit_before_return"
    );
    for _ in 0..TRIP_FRAMES {
        sim.step();
    }
    let delivered = sim.capture_snapshot();
    assert_eq!(
        delivered
            .gameplay
            .players
            .get(&1)
            .map(|e| e.lumber)
            .unwrap_or(0),
        LUMBER_PER_TRIP,
        "reason=lumber_credited_on_return"
    );
    assert_eq!(
        delivered.gameplay.lumber_harvest.workers[&worker].carried_lumber, 0,
        "reason=carry_reset_after_delivery"
    );
    assert_eq!(
        delivered.gameplay.lumber_harvest.workers[&worker].phase,
        LumberPhase::ToTree,
        "reason=cycle_restarts"
    );
    // 真值驱动：注入 0 的中性定义不产生携木量 / 入账。
    let neutral_defs = FrozenDefinitions::empty()
        .with_lumber_resources(BTreeSet::from([TREE_DEF]))
        .with_faction_unit_roles(BTreeMap::from([(
            TREE_DEF,
            FactionUnitRole {
                slot: FactionSlot::Neutral,
                is_building: true,
                requires_blight: false,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        )]));
    let mut neutral = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: neutral_defs.content_hash(),
        },
        StaticWorld::default(),
        neutral_defs,
    );
    neutral
        .submit_gameplay_command(harvest(worker, tree))
        .expect("reason=neutral_submit");
    for _ in 0..6 {
        neutral.step();
    }
    assert_eq!(
        neutral
            .capture_snapshot()
            .gameplay
            .players
            .get(&1)
            .map(|e| e.lumber),
        None,
        "reason=neutral_truth_never_fabricated"
    );
}

/// 资源点类型由冻结定义层 `lumber_resources` 表驱动；非法目标显式拒单。
#[test]
fn resource_type_is_definition_driven_and_rejections_are_explicit() {
    let (mut sim, _, worker, _, other) = make();
    let mut wrong = harvest(worker, other);
    wrong.sequence = 1;
    sim.submit_gameplay_command(wrong)
        .expect("reason=queue_accepts_then_authority_rejects");
    let mut missing = harvest(worker, EntityId::new(99).expect("reason=missing_id"));
    missing.sequence = 2;
    sim.submit_gameplay_command(missing)
        .expect("reason=queue_accepts_missing_probe");
    sim.step();
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.gameplay.lumber_harvest.workers.is_empty(),
        "reason=no_partial_worker_state"
    );
    assert_eq!(
        snapshot
            .gameplay
            .lumber_harvest
            .rejections
            .get(&OTHER_DEF)
            .copied(),
        Some(1),
        "reason=non_resource_def_rejected"
    );
    assert_eq!(
        snapshot.gameplay.lumber_harvest.rejections.get(&0).copied(),
        Some(1),
        "reason=missing_entity_rejected"
    );
    // 冻结定义层类别表变化 MUST 改变内容身份（ADR 0004）。
    let base = injected_defs();
    let changed = base
        .clone()
        .with_lumber_resources(BTreeSet::from([OTHER_DEF]));
    assert_ne!(
        base.content_hash(),
        changed.content_hash(),
        "reason=lumber_defs_are_hashed"
    );
}

/// 反例元断言：`Gather{mine:NONE}` 旧形状不能冒充采木往返权威态；
/// 注入态 AI 经内部 `HarvestLumber` 真正驱动工人，且不写回命令队列。
#[test]
fn old_gather_shape_cannot_masquerade_as_lumber_authority() {
    let (mut harvest_sim, _, worker, tree, _) = make();
    harvest_sim
        .submit_gameplay_command(harvest(worker, tree))
        .expect("reason=harvest_accepted");
    let (mut old_shape, _, _, _, _) = make();
    old_shape
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::Gather {
                unit: worker,
                mine: EntityId::NONE,
            },
        ))
        .expect("reason=old_gather_accepted");
    for _ in 0..4 {
        harvest_sim.step();
        old_shape.step();
    }
    let harvested = harvest_sim.capture_snapshot();
    let old = old_shape.capture_snapshot();
    assert!(
        old.gameplay.lumber_harvest.workers.is_empty(),
        "reason=old_shape_has_no_roundtrip_state"
    );
    assert!(
        !harvested.gameplay.lumber_harvest.workers.is_empty(),
        "reason=new_shape_has_roundtrip_state"
    );
    assert!(
        LUMBER_HARVEST_HASHED_FIELDS.contains(&"lumber_carried"),
        "reason=carried_diagnosis_registered"
    );
    // 注入态 AI 决策：真实资源点 + 难度注入 + SetAi，内部命令不入队。
    let ai_defs = injected_defs().with_ai_difficulty(AiDifficulty::Insane);
    let mut ai = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: ai_defs.content_hash(),
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        ai_defs,
    );
    ai.submit_command(spawn(1, 0, 3 * SCALE, WORKER_DEF))
        .expect("reason=ai_worker_spawn");
    ai.submit_command(spawn(2, 2, 3 * SCALE, TREE_DEF))
        .expect("reason=ai_tree_spawn");
    // 子 change 5：累积有序切片先填金片再填木片（Insane 每片名额 2），
    // 故夹具须至少三名工人才能让 AI 真正驱动一次采木往返权威态。
    ai.submit_command(spawn(3, 4, 3 * SCALE, WORKER_DEF))
        .expect("reason=ai_worker_spawn_3");
    ai.submit_command(spawn(4, 5, 3 * SCALE, WORKER_DEF))
        .expect("reason=ai_worker_spawn_4");
    ai.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai");
    for _ in 0..12 {
        ai.step();
    }
    let ai_snapshot = ai.capture_snapshot();
    assert!(
        !ai_snapshot.gameplay.lumber_harvest.workers.is_empty(),
        "reason=ai_drove_real_harvest"
    );
    assert!(
        ai_snapshot.gameplay.commands.pending().is_empty(),
        "reason=ai_decisions_not_in_command_batch"
    );
}

/// R1.4：树木 / 资源点 / 建筑 MUST NOT 响应 `Move`，位置与登记不变。
#[test]
fn immovable_resource_points_are_excluded_from_move() {
    let (mut sim, _, worker, tree, other) = make();
    assert_eq!(
        sim.movable_selection(&[worker, tree, other]),
        vec![worker],
        "reason=only_movable_worker"
    );
    let before = sim.capture_snapshot();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        1,
        CommandKind::Move {
            entity: tree,
            x: SimFixed::from_int(9).unwrap(),
            y: SimFixed::from_int(9).unwrap(),
            group: 0,
            append: false,
        },
    ))
    .expect("reason=move_submitted");
    sim.step();
    let after = sim.capture_snapshot();
    let tree_before = before
        .positions
        .iter()
        .find(|p| p.entity == tree.value())
        .unwrap();
    let tree_after = after
        .positions
        .iter()
        .find(|p| p.entity == tree.value())
        .unwrap();
    assert_eq!(
        (tree_before.x, tree_before.y),
        (tree_after.x, tree_after.y),
        "reason=tree_position_unchanged"
    );
    assert_eq!(
        sim.movable_selection(&[worker, tree, other]),
        vec![worker],
        "reason=selection_still_filtered"
    );
}

/// 四处同步 + 形态①退化态元断言 + 旧版拒绝 + kind 44 唯一性。
#[test]
fn four_sync_reverse_validation_and_old_version_are_red_on_defect() {
    let (mut sim, content, worker, tree, _) = make();
    sim.submit_gameplay_command(harvest(worker, tree))
        .expect("reason=harvest_accepted");
    for _ in 0..2 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    let world = StaticWorld::open_world(16, 16, SimFixed::ONE);
    let base = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
        .expect("reason=restore_base");
    assert_eq!(
        snapshot.gameplay.lumber_harvest.workers[&worker].carried_lumber, LUMBER_PER_TRIP,
        "reason=returning_carries_truth"
    );

    // 只改携木量：正式哈希必不同、诊断名必为 `lumber_carried`。
    let mut carried_variant = snapshot.clone();
    carried_variant
        .gameplay
        .lumber_harvest
        .workers
        .get_mut(&worker)
        .expect("reason=worker_present")
        .carried_lumber += 7;
    let carried_sim = RtsMatch::restore_snapshot(carried_variant.clone(), world.clone(), content)
        .expect("reason=restore_carried_variant");
    assert_ne!(
        base.compute_state_hash(),
        carried_sim.compute_state_hash(),
        "reason=carried_field_hashed"
    );
    assert_eq!(
        base.first_difference(&carried_sim),
        Some("lumber_carried"),
        "reason=independent_carried_diagnosis"
    );
    // 元断言：退化态编码 MUST 碰撞、正式编码 MUST 区分（判据非恒真）。
    assert_eq!(
        degenerate_hash(&snapshot.gameplay.lumber_harvest),
        degenerate_hash(&carried_variant.gameplay.lumber_harvest),
        "reason=degenerate_hash_collides"
    );
    assert_ne!(
        formal_hash(&snapshot.gameplay.lumber_harvest),
        formal_hash(&carried_variant.gameplay.lumber_harvest),
        "reason=formal_hash_distinguishes"
    );

    // 只改资源点目标 → 独立诊断名。
    let mut target_variant = snapshot.clone();
    target_variant
        .gameplay
        .lumber_harvest
        .workers
        .get_mut(&worker)
        .expect("reason=worker_present")
        .tree = EntityId::new(3).expect("reason=other_tree");
    let target_sim = RtsMatch::restore_snapshot(target_variant, world.clone(), content)
        .expect("reason=restore_target_variant");
    assert_eq!(
        base.first_difference(&target_sim),
        Some("lumber_harvest_targets"),
        "reason=independent_target_diagnosis"
    );

    // 只改拒单计数 → 独立诊断名且哈希必不同。
    let mut reject_variant = snapshot.clone();
    reject_variant
        .gameplay
        .lumber_harvest
        .rejections
        .insert(TREE_DEF, 3);
    let reject_sim = RtsMatch::restore_snapshot(reject_variant, world.clone(), content)
        .expect("reason=restore_reject_variant");
    assert_eq!(
        base.first_difference(&reject_sim),
        Some("lumber_harvest_rejections"),
        "reason=independent_rejection_diagnosis"
    );
    assert_ne!(
        base.compute_state_hash(),
        reject_sim.compute_state_hash(),
        "reason=rejection_field_hashed"
    );

    // 旧 v31 快照明确拒绝、不静默接纳 v32 新权威字段 / 新 tag。
    let mut old = snapshot;
    old.version = SNAPSHOT_VERSION - 1;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(old, world, content),
            Err(SnapshotError::UnsupportedVersion { found: 34 })
        ),
        "reason=old_version_rejected"
    );
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_32");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_32");
    let src = include_str!("../src/gameplay_command_hash.rs");
    assert_eq!(
        src.matches("hasher.write_u8(44)").count(),
        1,
        "reason=unique_kind_code_44"
    );
    let mut harvest_queue = GameplayCommandQueue::new();
    harvest_queue
        .submit(harvest(worker, tree))
        .expect("reason=harvest_queue_submit");
    let mut gather_queue = GameplayCommandQueue::new();
    gather_queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::Gather {
                unit: worker,
                mine: tree,
            },
        ))
        .expect("reason=gather_queue_submit");
    let mut a = StateHasher::new();
    harvest_queue.hash(&mut a);
    let mut b = StateHasher::new();
    gather_queue.hash(&mut b);
    assert_ne!(
        a.finish(),
        b.finish(),
        "reason=harvest_kind_encoding_is_distinct"
    );
}

/// 双实例交错逐帧哈希 / 快照一致 + 帧中途快照往返 + 回放一致。
#[test]
fn interleaved_instances_snapshot_roundtrip_and_replay_agree() {
    let (mut a, content, worker, tree, _) = make();
    let (mut b, _, _, _, _) = make();
    let command = harvest(worker, tree);
    a.submit_gameplay_command(command).expect("reason=a_submit");
    b.submit_gameplay_command(command).expect("reason=b_submit");
    let world = StaticWorld::open_world(16, 16, SimFixed::ONE);
    for frame in 0..10 {
        if frame == 3 {
            let snapshot = a.capture_snapshot();
            let mut resumed = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
                .expect("reason=snapshot_restores");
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
    assert!(
        a.capture_snapshot().gameplay.players[&1].lumber >= LUMBER_PER_TRIP,
        "reason=lumber_credited_in_interleaved_run"
    );
    let (mut replay, _, _, _, _) = make();
    replay
        .submit_gameplay_command(harvest(worker, tree))
        .expect("reason=replay_submit");
    for _ in 0..10 {
        replay.step();
    }
    assert_eq!(
        replay.compute_state_hash(),
        b.compute_state_hash(),
        "reason=replay_matches"
    );
}

/// 空类别表（未注入）时内核显式中性：AI 不发采木、权威态与 lumber 恒空，
/// MUST NOT 伪造资源点 / 每趟收益真值（ADR 0004）。
#[test]
fn missing_lumber_category_injection_is_explicitly_neutral() {
    let ai_defs = FrozenDefinitions::empty().with_ai_difficulty(AiDifficulty::Insane);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: ai_defs.content_hash(),
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        ai_defs,
    );
    sim.submit_command(spawn(1, 0, 3 * SCALE, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai");
    for _ in 0..12 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.gameplay.lumber_harvest.workers.is_empty(),
        "reason=no_fabricated_workers_without_injection"
    );
    assert!(
        snapshot.gameplay.lumber_harvest.rejections.is_empty(),
        "reason=no_rejected_harvest_without_trees"
    );
    assert!(
        snapshot
            .gameplay
            .players
            .get(&1)
            .map(|economy| economy.lumber)
            .unwrap_or(0)
            == 0,
        "reason=no_fabricated_lumber_without_truth"
    );
}
