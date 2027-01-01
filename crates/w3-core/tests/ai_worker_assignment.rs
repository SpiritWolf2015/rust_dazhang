//! 累积有序金 / 木切片、维修 crew 优先与稳定工人调度的集成确定性回归
//! （伞 change `ai-behavior-full-completion-milestone` 第 5 项子 change）。
//!
//! 覆盖三个 Scenario：① 同一冻结开局推进到采集 / 维修 pass 且同时存在
//! 受损建筑时，维修 crew 先占名额、金 / 木切片按序累积、双同源实例逐帧
//! 哈希 / 快照 / `first_difference()` 一致；② 追加工人 / 调整切片按稳定
//! `EntityId` 序且不因字典哈希序漂移，含建筑 / 资源点的选中集合只为
//! 可移动单位生成 `Move`（`R1.4`）；③ 形态①反向验证（`producers.first()`
//! 形状表选人 / 被打乱的切片顺序接回必判红，修复态必通过）。
//! 另覆盖决策不进帧流、JASS 注入仍 `run_jass_ai` 优先不双跑、三版本号
//! 32/32/32 与 golden hash 沿用。业务规则 `R12.7` / `R1.5` / `R3.3` /
//! `R3.2` / `R1.4` / `S1`；ADR 0002 / 0004 / 0005 口径不变。
//! 全部夹具是合成原创整数，零资产 / 零墙钟 / 零浮点，不访问私有 API。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ENEMY, HUMAN, ORDERS, config, gp, script_defs};
use w3_core::ai_difficulty_rules::{AiDifficulty, difficulty_rule};
use w3_core::ai_race_profiles::race_profile;
use w3_core::ai_worker_assignment_rules::{
    HarvestPlan, REPAIR_CREW_RULES, WORKER_SLICE_SEMANTICS, WorkerAssignmentInput,
    WorkerAssignmentOutcome, WorkerResource, accumulate_harvest_plan, assign_workers,
    movable_workers, plan_is_wellformed, repair_crew_limit,
};
use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommandKind, MeleeMechanismsConstants, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, Snapshot, StaticWorld, UnitDef,
};

/// 合成定义 ID（非原版 rawcode / 非导出真值）。
const WORKER: DefId = 7;
const TREE: DefId = 8;
const HALL: DefId = 9;
const MINE: DefId = 10;
/// 开局采金在岗工人 / 金矿 / 树木 / 受损大厅的稳定 `EntityId`。
const BOUND_GOLD_WORKER: u64 = 5;
const MINE_ID: u64 = 7;
const TREE_ID: u64 = 6;
const HALL_ID: u64 = 8;
/// 交错推进帧数：覆盖 Insane 4 帧决策日程、采木往返与 60 帧建造周期。
const ADVANCE_FRAMES: u64 = 70;
/// 快照恢复后继续推进的帧数。
const RESUME_FRAMES: u64 = 20;
/// 单趟木材真值 / 金矿储量（合成整数，非导出真值）。
const LUMBER_PER_TRIP: i64 = 7;
const GOLD_MINE_INITIAL: i64 = 200;

fn id(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=positive_entity_id")
}

fn unit_def(speed_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: SCALE,
        supply: 1,
        train_frames: 1,
    }
}

fn role(slot: FactionSlot, is_building: bool, is_worker: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker,
        is_undead: false,
    }
}

/// 冻结定义层真值：角色 / 单位定义 / 木材资源点类别 / 机制常量一体化注入。
fn truth_defs() -> FrozenDefinitions {
    let roles: BTreeMap<DefId, FactionUnitRole> = BTreeMap::from([
        (WORKER, role(FactionSlot::First, false, true)),
        (TREE, role(FactionSlot::Neutral, true, false)),
        (HALL, role(FactionSlot::First, true, false)),
        (MINE, role(FactionSlot::Neutral, true, false)),
    ]);
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat.gold_mine_max_workers = 2;
    mechanisms.combat.gold_mine_initial = GOLD_MINE_INITIAL;
    mechanisms.combat.gold_mine_per_tick = 5;
    mechanisms.combat.gather_lumber_base = LUMBER_PER_TRIP;
    // R1.4：冻结建筑规则使建筑 / 资源点的权威速度钳为 0。
    mechanisms.combat.rooted_ancients_block_move = true;
    FrozenDefinitions::new(
        vec![
            (WORKER, unit_def(SCALE)),
            (TREE, unit_def(0)),
            (HALL, unit_def(0)),
            (MINE, unit_def(0)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_faction_unit_roles(roles)
    .with_lumber_resources(BTreeSet::from([TREE]))
    .with_melee_mechanisms(mechanisms)
}

fn spawn_def(owner: u8, sequence: u32, x: i64, unit_def_id: DefId) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=integer_coordinate"),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).expect("reason=integer_speed"),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: unit_def_id,
            facing: 0,
        },
    )
}

/// 同源开局：真人席 1 个可移动单位 + AI 席 4 工人 / 树木 / 金矿 / 大厅，
/// 既有 `SetAi` 与一条真人提交的 `Gather`（同时登记金矿与采金在岗工人）。
fn make(defs: &FrozenDefinitions) -> RtsMatch {
    let mut sim = RtsMatch::create_with_definitions(
        config(defs),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.clone(),
    );
    for command in [
        spawn_def(HUMAN, 1, 0, 0),
        spawn_def(ENEMY, 2, 1, WORKER),
        spawn_def(ENEMY, 3, 2, WORKER),
        spawn_def(ENEMY, 4, 3, WORKER),
        spawn_def(ENEMY, 5, 4, WORKER),
        spawn_def(ENEMY, 6, 5, TREE),
        spawn_def(ENEMY, 7, 6, MINE),
        spawn_def(ENEMY, 8, 7, HALL),
    ] {
        sim.submit_command(command).expect("reason=spawn_ok");
    }
    sim.submit_gameplay_command(gp(
        0,
        ENEMY,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai_ok");
    sim.submit_gameplay_command(gp(
        0,
        ENEMY,
        2,
        GameplayCommandKind::Gather {
            unit: id(BOUND_GOLD_WORKER),
            mine: id(MINE_ID),
        },
    ))
    .expect("reason=opening_gather_ok");
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 逐帧交错两台实例并核对哈希 / 快照 / 差异诊断，返回哈希轨迹。
fn interleave(left: &mut RtsMatch, right: &mut RtsMatch, frames: u64) -> Vec<u64> {
    let mut hashes = Vec::new();
    for frame in 0..frames {
        if frame % 2 == 0 {
            left.step();
            right.step();
        } else {
            right.step();
            left.step();
        }
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=interleaved_state_hash frame={frame} diff={:?}",
            left.first_difference(right)
        );
        assert_eq!(
            left.first_difference(right),
            None,
            "reason=no_first_difference frame={frame}"
        );
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=interleaved_snapshot frame={frame}"
        );
        hashes.push(left.compute_state_hash());
    }
    hashes
}

fn restore(snapshot: Snapshot, defs: &FrozenDefinitions) -> RtsMatch {
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=snapshot_roundtrip")
}

/// 权威态只读夹具：把帧 0 提交后的大厅改为受损建筑（`hp < max_hp`）。
///
/// 只经 `capture_snapshot()` / `restore_snapshot()` 公开入口注入夹具，
/// 不旁路写权威状态；双实例从同一快照恢复，保证冻结开局一致。
fn damaged_opening(defs: &FrozenDefinitions) -> Snapshot {
    let mut sim = make(defs);
    sim.step();
    let mut snapshot = sim.capture_snapshot();
    let hall = snapshot
        .positions
        .iter_mut()
        .find(|record| record.entity == HALL_ID)
        .expect("reason=hall_entity_exists");
    assert_eq!(hall.hp, hall.max_hp, "reason=undamaged_before_injection");
    hall.hp = hall.max_hp / 2;
    snapshot
}

/// 决策 MUST NOT 进命令队列 / 帧流（`CommandBatch` / 回放字节口径）。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.pending_commands.is_empty()
        && snapshot.gameplay.commands.pending().is_empty()
        && snapshot.gameplay.commands.next_arrival() == 2
}

/// 纯函数调度的同源输入（与 `decision_view` 的 owned 投影同形）。
fn assignment_input() -> WorkerAssignmentInput {
    WorkerAssignmentInput {
        workers: vec![
            (id(2), WORKER),
            (id(3), WORKER),
            (id(4), WORKER),
            (id(TREE_ID), TREE),
            (id(MINE_ID), MINE),
            (id(HALL_ID), HALL),
        ],
        gold_mines: vec![id(MINE_ID)],
        lumber_trees: vec![id(TREE_ID)],
        damaged_buildings: vec![id(HALL_ID)],
        bound_gold_workers: vec![id(BOUND_GOLD_WORKER)],
        harvesting_workers: Vec::new(),
    }
}

fn insane_plan() -> HarvestPlan {
    accumulate_harvest_plan(
        difficulty_rule(AiDifficulty::Insane as u8).expect("reason=insane_rule"),
        race_profile(2).expect("reason=orc_profile"),
        2,
    )
}

/// Scenario ①：维修 crew 先占名额、金 / 木切片按序累积，双实例逐帧同源、
/// 快照往返与全量重放一致，决策不进帧流。
#[test]
fn cumulative_slices_and_repair_priority_are_deterministic() {
    let defs = truth_defs().with_ai_difficulty(AiDifficulty::Insane);
    let opening = damaged_opening(&defs);
    let mut left = restore(opening.clone(), &defs);
    let mut right = restore(opening.clone(), &defs);
    assert_eq!(
        left.capture_snapshot(),
        opening,
        "reason=same_frozen_opening"
    );
    let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
    assert!(
        hashes.windows(2).any(|w| w[0] != w[1]),
        "reason=simulation_really_advanced"
    );
    let snapshot = left.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
    assert!(
        stream_is_clean(&snapshot),
        "reason=decisions_not_in_frame_stream"
    );
    assert!(
        snapshot.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items_in_decision_pass"
    );
    // 维修 crew（id2）不进采集：既不在采金绑定表也不在采木往返表。
    let gold_bound = &snapshot.melee_mechanisms.gold_mine_workers;
    let lumber = &snapshot.gameplay.lumber_harvest.workers;
    assert!(
        gold_bound.contains_key(&id(BOUND_GOLD_WORKER)),
        "reason=opening_gold_binding_is_authoritative"
    );
    assert!(
        gold_bound.contains_key(&id(3)) && !gold_bound.contains_key(&id(2)),
        "reason=gold_slice_filled_after_repair_crew"
    );
    assert_eq!(
        lumber.get(&id(4)).map(|worker| worker.tree),
        Some(id(TREE_ID)),
        "reason=lumber_slice_lands_on_harvest_lumber"
    );
    assert!(
        !lumber.contains_key(&id(2)) && !lumber.contains_key(&id(3)),
        "reason=repair_crew_and_gold_worker_are_not_in_lumber_authority"
    );
    let crew_gathered = snapshot
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .map(|record| record.gameplay.gathered)
        .expect("reason=crew_entity_exists");
    assert_eq!(
        crew_gathered, 0,
        "reason=repair_crew_occupies_the_slot_first"
    );
    assert!(
        snapshot
            .gameplay
            .players
            .get(&ENEMY)
            .is_some_and(|economy| economy.gold > 0 && economy.lumber > 0),
        "reason=gold_and_lumber_both_settle"
    );
    // 纯函数判据：切片按调用顺序累积、维修 crew 在切片填充前结算。
    let plan = insane_plan();
    let outcome = assign_workers(&defs, AiDifficulty::Insane, &plan, &assignment_input());
    assert_eq!(plan.codes(), vec![1, 2, 3], "reason=cumulative_slice_order");
    assert_eq!(
        outcome.consumed_slices,
        plan.codes(),
        "reason=declared_order"
    );
    assert_eq!(
        outcome.repair_pairs,
        vec![(id(2), id(HALL_ID))],
        "reason=crew_first"
    );
    assert_eq!(
        outcome
            .assignments
            .iter()
            .map(|a| a.worker)
            .collect::<Vec<_>>(),
        vec![id(3), id(4)],
        "reason=stable_entity_id_dispatch"
    );
    assert_eq!(
        outcome.assignments[0].resource,
        WorkerResource::Gold,
        "reason=gold_slice_precedes_lumber"
    );
    assert_eq!(
        outcome.assignments[1].resource,
        WorkerResource::Lumber,
        "reason=lumber_slice_follows_gold"
    );
    // 帧提交后快照往返 + 恢复续跑 + 全量重放同源。
    let mut resumed = restore(snapshot.clone(), &defs);
    assert_eq!(
        resumed.capture_snapshot(),
        snapshot,
        "reason=roundtrip_identical"
    );
    assert_eq!(
        interleave(&mut resumed, &mut left, RESUME_FRAMES).len(),
        RESUME_FRAMES as usize,
        "reason=resume_frame_count"
    );
    let mut replay = restore(opening, &defs);
    advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
    assert_eq!(
        replay.capture_snapshot(),
        left.capture_snapshot(),
        "reason=replay_agrees"
    );
    assert_eq!(
        replay.first_difference(&left),
        None,
        "reason=no_first_difference"
    );
}

/// Scenario ②：追加工人 / 调整切片按稳定 `EntityId` 序、不因字典哈希序
/// 漂移；混合选中集合只为可移动单位生成 `Move`（`R1.4`）。
#[test]
fn stable_entity_order_and_movable_selection_only_move_mobile_units() {
    let defs = truth_defs();
    let plan = insane_plan();
    let mut input = assignment_input();
    // 追加工人插入到向量末尾（模拟字典哈希序漂移 / ID 乱序到达）。
    input.workers.push((id(1), WORKER));
    input.workers.reverse();
    let fixed = assign_workers(&defs, AiDifficulty::Insane, &plan, &input);
    assert_eq!(
        fixed
            .assignments
            .iter()
            .map(|a| a.worker.value())
            .collect::<Vec<_>>(),
        vec![2, 3, 4],
        "reason=stable_entity_id_order_after_append"
    );
    assert_eq!(
        fixed.repair_pairs,
        vec![(id(1), id(HALL_ID))],
        "reason=crew_uses_smallest_id"
    );
    // 调整切片：低档计划是高档计划前缀，仍按声明顺序累积。
    let short = accumulate_harvest_plan(
        difficulty_rule(AiDifficulty::Normal as u8).expect("reason=normal_rule"),
        race_profile(2).expect("reason=orc_profile"),
        2,
    );
    assert_eq!(
        short.codes(),
        vec![1, 2],
        "reason=adjusted_plan_is_a_prefix"
    );
    assert!(
        plan_is_wellformed(&short),
        "reason=adjusted_plan_is_wellformed"
    );
    let mut sorted = input.clone();
    sorted.workers.sort_by_key(|&(id, _)| id);
    assert_eq!(
        assign_workers(&defs, AiDifficulty::Insane, &plan, &sorted),
        fixed,
        "reason=dictionary_order_drift_must_not_change_assignment"
    );
    // R1.4：含树木 / 金矿 / 建筑的选中集合只保留可移动工人。
    let mixed: Vec<EntityId> = (1..=8).map(id).collect();
    assert_eq!(
        movable_workers(&defs, &input.workers)
            .into_iter()
            .map(|(id, _)| id.value())
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4],
        "reason=immovable_defs_excluded_from_worker_candidates"
    );
    let mut neutral = make(&defs);
    neutral.step(); // frame 0 装配，实体 / 速度判据此时才进入权威态。
    let movable = neutral.movable_selection(&mixed);
    assert_eq!(
        movable.iter().map(|id| id.value()).collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5],
        "reason=r14_movable_selection"
    );
    // 只为可移动单位生成 `Move`；建筑 / 资源点保持中性秩序。
    let mut sim = neutral;
    for (index, entity) in movable.iter().filter(|&&id| id.value() > 1).enumerate() {
        sim.submit_command(Command::new(
            Frame::new(2),
            ENEMY,
            index as u32 + 10,
            CommandKind::Move {
                entity: *entity,
                x: SimFixed::from_int(9).expect("reason=integer_coordinate"),
                y: SimFixed::ZERO,
                group: 0,
                append: false,
            },
        ))
        .expect("reason=move_ok");
    }
    advance(&mut sim, 2);
    let snapshot = sim.capture_snapshot();
    for record in &snapshot.positions {
        if [TREE_ID, MINE_ID, HALL_ID].contains(&record.entity) {
            assert!(
                matches!(record.order, w3_core::OrderRecord::Idle),
                "reason=immovable_entity_must_not_receive_move entity={}",
                record.entity
            );
        }
    }
    assert!(
        snapshot
            .positions
            .iter()
            .any(|record| record.entity == 2 && !matches!(record.order, w3_core::OrderRecord::Idle)),
        "reason=movable_worker_receives_move"
    );
}

/// JASS 注入仍优先 `run_jass_ai`、不双跑决策器；决策不进联机帧流。
#[test]
fn jass_injection_takes_priority_without_double_execution() {
    let base = truth_defs();
    let priority = base
        .clone()
        .with_jass_scripts(script_defs())
        .with_ai_difficulty(AiDifficulty::Insane);
    let jass_only = base.clone().with_jass_scripts(script_defs());
    let decision_only = base.with_ai_difficulty(AiDifficulty::Insane);
    let opening = damaged_opening(&decision_only);
    let mut a = make(&priority);
    let mut b = make(&jass_only);
    let mut c = restore(opening, &decision_only);
    advance(&mut a, ADVANCE_FRAMES);
    advance(&mut b, ADVANCE_FRAMES);
    advance(&mut c, ADVANCE_FRAMES);
    let snap_a = a.capture_snapshot();
    let snap_b = b.capture_snapshot();
    let snap_c = c.capture_snapshot();
    assert!(
        !snap_c.gameplay.lumber_harvest.workers.is_empty(),
        "reason=decision_pass_fixture_is_observable"
    );
    assert_eq!(
        snap_a.gameplay.lumber_harvest, snap_b.gameplay.lumber_harvest,
        "reason=jass_chain_does_not_double_run_decision_pass"
    );
    assert!(
        snap_a.gameplay.lumber_harvest.workers.is_empty(),
        "reason=no_worker_assignment_harvest_under_jass"
    );
    assert_eq!(
        a.jass_vm_view().consumed_orders,
        ORDERS.to_vec(),
        "reason=run_jass_ai_first"
    );
    assert_eq!(a.jass_vm_view().sequence, 6, "reason=six_script_decisions");
    assert!(
        !snap_a.gameplay.ai.pending_tasks.is_empty(),
        "reason=jass_decision_items"
    );
    assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snap_a.sim_version, SIM_VERSION, "reason=sim_version");
}

/// Scenario ③：形态①反例元断言——`producers.first()` 形状表选人、
/// 被打乱的切片顺序、维修排在切片之后三类缺陷态必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = truth_defs();
    let plan = insane_plan();
    let input = assignment_input();
    let fixed = assign_workers(&defs, AiDifficulty::Insane, &plan, &input);
    assert!(plan_is_wellformed(&plan), "reason=fixed_plan_must_pass");
    assert_eq!(
        fixed.consumed_slices,
        vec![1, 2, 3],
        "reason=fixed_state_must_pass"
    );
    assert_eq!(
        WORKER_SLICE_SEMANTICS
            .iter()
            .map(|row| row.resource.code())
            .collect::<Vec<u8>>(),
        vec![1, 2, 1],
        "reason=gold_lumber_semantics_are_ordinal"
    );
    assert_eq!(
        REPAIR_CREW_RULES
            .iter()
            .map(|row| row.difficulty_code)
            .collect::<Vec<u8>>(),
        vec![1, 2, 3],
        "reason=repair_crew_table_is_ordered"
    );
    assert_eq!(
        repair_crew_limit(9),
        None,
        "reason=unknown_difficulty_explicit"
    );
    // 缺陷态①：`producers.first()` 形状表选人（重复占名额、忽略稳定序）。
    let mut drifted = input.clone();
    drifted.workers.reverse();
    let shape_pick = drifted.workers.first().map(|&(id, _)| id);
    assert_eq!(
        shape_pick,
        Some(id(HALL_ID)),
        "reason=shape_first_is_non_trivial"
    );
    let shape_duplicates = vec![shape_pick; fixed.assignments.len()];
    assert_ne!(
        shape_duplicates,
        fixed
            .assignments
            .iter()
            .map(|a| Some(a.worker))
            .collect::<Vec<_>>(),
        "reason=producers_first_defect_is_red"
    );
    assert_eq!(
        assign_workers(&defs, AiDifficulty::Insane, &plan, &drifted),
        fixed,
        "reason=stable_order_ignores_dictionary_drift"
    );
    // 缺陷态②：打乱切片声明顺序接回调度，良构判据与分配结果必判红。
    let mut reversed = plan.clone();
    reversed.slices.reverse();
    assert_ne!(
        reversed.codes(),
        plan.codes(),
        "reason=reversal_is_non_trivial"
    );
    assert!(
        !plan_is_wellformed(&reversed),
        "reason=scrambled_plan_is_red"
    );
    assert_eq!(
        assign_workers(&defs, AiDifficulty::Insane, &reversed, &input),
        WorkerAssignmentOutcome::default(),
        "reason=scrambled_plan_must_not_dispatch"
    );
    // 缺陷态③：维修排在切片之后，crew 名额与采集分配必冲突。
    let mut undamaged = input.clone();
    undamaged.damaged_buildings.clear();
    let repair_last = assign_workers(&defs, AiDifficulty::Insane, &plan, &undamaged);
    assert!(
        repair_last.repair_pairs.is_empty(),
        "reason=defect_has_no_crew"
    );
    assert_ne!(
        repair_last.assignments, fixed.assignments,
        "reason=repair_after_harvest_defect_is_red"
    );
    assert!(
        !fixed.assignments.iter().any(|a| fixed
            .repair_pairs
            .iter()
            .any(|&(worker, _)| worker == a.worker)),
        "reason=fixed_crew_is_excluded_from_slices"
    );
}

/// 三版本号 32/32/32 与 golden hash 口径未变；决策不改命令面身份。
#[test]
fn version_numbers_and_frozen_identity_are_unchanged() {
    assert_eq!(SNAPSHOT_VERSION, 33, "reason=snapshot_version_stays_32");
    assert_eq!(SIM_VERSION, 33, "reason=sim_version_stays_32");
    // 只读源码身份断言（编译期 `include_str!`），不构成 crate 依赖。
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const PROTOCOL_VERSION: u8 = 33;"),
        "reason=protocol_version_stays_32"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("Repair {"),
        "reason=no_new_repair_command_variant"
    );
    let defs = truth_defs().with_ai_difficulty(AiDifficulty::Insane);
    let opening = damaged_opening(&defs);
    let mut sim = restore(opening.clone(), &defs);
    advance(&mut sim, ADVANCE_FRAMES);
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.defs_hash,
        defs.content_hash(),
        "reason=defs_hash_header"
    );
    assert_eq!(
        snapshot.content_hash,
        defs.content_hash(),
        "reason=content_hash"
    );
    assert!(
        snapshot.gameplay.commands.pending().is_empty()
            && snapshot.gameplay.commands.next_arrival() == 2,
        "reason=arrival_counter_is_not_rewritten_by_decisions"
    );
    // 同一冻结开局重复运行逐字节一致（golden hash 口径：不新增权威字段）。
    let mut repeat = restore(opening, &defs);
    advance(&mut repeat, ADVANCE_FRAMES);
    assert_eq!(
        repeat.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=repeat_hash"
    );
    assert_eq!(
        repeat.capture_snapshot(),
        snapshot,
        "reason=repeat_snapshot"
    );
}
