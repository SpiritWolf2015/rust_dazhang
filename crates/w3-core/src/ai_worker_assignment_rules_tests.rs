//! `ai_worker_assignment_rules` 纯函数回归（同模块外置，守单文件代码预算）。
//!
//! 全部夹具是合成原创整数，不访问私有 API / 不写权威状态；覆盖静态表
//! 精确查表、按调用顺序累积、维修 crew 先占名额、稳定 `EntityId` 序、
//! 已在岗不重派与形态①反例元断言（`CODEBUDDY.md §5` / ADR 0002）。

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::ability_system::FactionSlot;
use crate::ai_difficulty_rules::{AiDifficulty, difficulty_rule};
use crate::ai_race_profiles::race_profile;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::UnitDef;

const WORKER_DEF: DefId = 7;
const TREE_DEF: DefId = 8;
const HALL_DEF: DefId = 9;

fn id(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=positive_entity_id")
}

/// 冻结判据夹具：角色 / 单位定义 / 木材资源点类别都由注入表给出。
fn truth_defs() -> FrozenDefinitions {
    let def = UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 1 << 16,
        damage: 1,
        range_raw: 1 << 16,
        supply: 1,
        train_frames: 1,
    };
    let roles: BTreeMap<DefId, FactionUnitRole> = BTreeMap::from([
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
            HALL_DEF,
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
            (WORKER_DEF, def),
            (
                TREE_DEF,
                UnitDef {
                    speed_raw: 0,
                    ..def
                },
            ),
            (
                HALL_DEF,
                UnitDef {
                    speed_raw: 0,
                    ..def
                },
            ),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_faction_unit_roles(roles)
    .with_lumber_resources(BTreeSet::from([TREE_DEF]))
}

fn input(workers: &[(u64, DefId)]) -> WorkerAssignmentInput {
    WorkerAssignmentInput {
        workers: workers
            .iter()
            .map(|&(value, def)| (id(value), def))
            .collect(),
        gold_mines: vec![id(90)],
        lumber_trees: vec![id(91), id(92)],
        damaged_buildings: Vec::new(),
        bound_gold_workers: Vec::new(),
        harvesting_workers: Vec::new(),
    }
}

fn insane_plan() -> HarvestPlan {
    let rule = difficulty_rule(AiDifficulty::Insane as u8).expect("reason=insane_rule");
    let profile = race_profile(2).expect("reason=orc_profile");
    accumulate_harvest_plan(rule, profile, 1)
}

/// 静态表精确查表、切片按调用顺序累积与良构判据。
#[test]
fn semantics_tables_and_cumulative_plan_are_stable() {
    assert_eq!(
        WORKER_SLICE_SEMANTICS
            .iter()
            .map(|row| row.code)
            .collect::<Vec<u8>>(),
        vec![1, 2, 3],
        "reason=semantics_table_is_ordered"
    );
    assert_eq!(
        worker_slice_semantics(2).map(|row| row.resource),
        Some(WorkerResource::Lumber),
        "reason=precise_lookup"
    );
    assert!(
        worker_slice_semantics(9).is_none(),
        "reason=unknown_code_does_not_fall_back"
    );
    assert_eq!(
        REPAIR_CREW_RULES
            .iter()
            .map(|row| row.difficulty_code)
            .collect::<Vec<u8>>(),
        vec![1, 2, 3],
        "reason=repair_table_is_ordered"
    );
    assert_eq!(repair_crew_limit(3), Some(3), "reason=precise_crew_lookup");
    assert!(
        repair_crew_limit(9).is_none(),
        "reason=unknown_difficulty_does_not_fall_back"
    );
    let plan = insane_plan();
    assert_eq!(plan.codes(), vec![1, 2, 3], "reason=call_order_codes");
    assert_eq!(
        plan.slices
            .iter()
            .map(|entry| entry.resource.code())
            .collect::<Vec<u8>>(),
        vec![1, 2, 1],
        "reason=gold_lumber_gold"
    );
    assert!(plan_is_wellformed(&plan), "reason=fixed_plan_must_pass");
    let mut accumulated = HarvestPlan::default();
    for entry in plan.slices.iter().copied() {
        accumulated.push(entry);
    }
    assert_eq!(accumulated, plan, "reason=push_preserves_call_order");
    accumulated.clear();
    assert!(
        accumulated.slices.is_empty(),
        "reason=clear_only_clears_plan"
    );
    assert_eq!(
        accumulate_harvest_plan(
            difficulty_rule(AiDifficulty::Newbie as u8).expect("reason=newbie_rule"),
            race_profile(2).expect("reason=orc_profile"),
            1,
        )
        .codes(),
        vec![1],
        "reason=lower_rank_is_a_prefix"
    );
}

/// 维修 crew 先占名额：同时存在受损建筑时 crew 不进切片分配。
#[test]
fn repair_crew_occupies_slots_before_slice_filling() {
    let defs = truth_defs();
    let plan = insane_plan();
    let mut input = input(&[
        (4, WORKER_DEF),
        (2, WORKER_DEF),
        (3, WORKER_DEF),
        (1, HALL_DEF),
    ]);
    input.damaged_buildings = vec![id(80), id(81)];
    let outcome = assign_workers(&defs, AiDifficulty::Insane, &plan, &input);
    assert_eq!(
        outcome.repair_pairs,
        vec![(id(2), id(80)), (id(3), id(81))],
        "reason=stable_entity_order_and_repair_first"
    );
    assert_eq!(
        outcome
            .assignments
            .iter()
            .map(|a| a.worker)
            .collect::<Vec<_>>(),
        vec![id(4)],
        "reason=remaining_worker_fills_slices"
    );
    assert_eq!(
        outcome.consumed_slices,
        plan.codes(),
        "reason=slices_in_order"
    );
    assert_eq!(outcome.filled, vec![1, 0, 0], "reason=first_slice_only");
    assert!(outcome.unassigned.is_empty(), "reason=no_free_worker_left");
    assert_eq!(
        assign_workers(&defs, AiDifficulty::Insane, &plan, &input),
        outcome,
        "reason=pure_function_is_deterministic"
    );
    let mut undamaged = input.clone();
    undamaged.damaged_buildings.clear();
    let no_crew = assign_workers(&defs, AiDifficulty::Insane, &plan, &undamaged);
    assert!(no_crew.repair_pairs.is_empty(), "reason=no_damage_no_crew");
    assert!(
        no_crew.assignments.len() > outcome.assignments.len(),
        "reason=repair_priority_defect_is_non_trivial"
    );
}

/// 稳定 `EntityId` 序与不可移动实体过滤（R1.4）。
#[test]
fn candidate_order_ignores_dictionary_order_and_immovable_defs() {
    let defs = truth_defs();
    let mixed = vec![
        (id(9), TREE_DEF),
        (id(8), HALL_DEF),
        (id(7), WORKER_DEF),
        (id(2), WORKER_DEF),
        (id(5), WORKER_DEF),
    ];
    assert_eq!(
        movable_workers(&defs, &mixed)
            .into_iter()
            .map(|(id, def)| (id.value(), def))
            .collect::<Vec<_>>(),
        vec![(2, WORKER_DEF), (5, WORKER_DEF), (7, WORKER_DEF)],
        "reason=stable_id_order_and_immovable_filtered"
    );
    assert!(
        !is_worker_candidate(&defs, TREE_DEF),
        "reason=tree_not_worker"
    );
    assert!(
        !is_worker_candidate(&defs, HALL_DEF),
        "reason=hall_not_worker"
    );
    let plan = insane_plan();
    let mut first = input(&[(5, WORKER_DEF), (2, WORKER_DEF), (7, WORKER_DEF)]);
    first.gold_mines = vec![id(90)];
    first.lumber_trees = vec![id(91)];
    let mut drifted = first.clone();
    drifted.workers.reverse();
    drifted.gold_mines = vec![id(90)];
    drifted.lumber_trees = vec![id(91)];
    assert_eq!(
        assign_workers(&defs, AiDifficulty::Insane, &plan, &first),
        assign_workers(&defs, AiDifficulty::Insane, &plan, &drifted),
        "reason=hash_order_drift_must_not_change_assignment"
    );
    let outcome = assign_workers(&defs, AiDifficulty::Insane, &plan, &first);
    assert_eq!(
        outcome
            .assignments
            .iter()
            .map(|a| a.worker.value())
            .collect::<Vec<_>>(),
        vec![2, 5, 7],
        "reason=stable_entity_id_dispatch"
    );
    assert_eq!(
        outcome.assignments[1].kind,
        GameplayCommandKind::HarvestLumber {
            worker: id(5),
            tree: id(91),
        },
        "reason=lumber_slice_lands_on_harvest_lumber"
    );
    assert_eq!(
        outcome.assignments[0].kind,
        GameplayCommandKind::Gather {
            unit: id(2),
            mine: id(90),
        },
        "reason=gold_slice_lands_on_gather"
    );
}

/// 已在岗不重派：采金 / 采木权威态只读消费，不每帧重置往返。
#[test]
fn already_working_workers_count_toward_slice_capacity() {
    let defs = truth_defs();
    let plan = insane_plan();
    let mut input = input(&[(2, WORKER_DEF), (5, WORKER_DEF), (7, WORKER_DEF)]);
    input.bound_gold_workers = vec![id(2)];
    input.harvesting_workers = vec![id(5)];
    let outcome = assign_workers(&defs, AiDifficulty::Insane, &plan, &input);
    assert_eq!(outcome.filled, vec![0, 0, 1], "reason=targets_not_orders");
    assert_eq!(outcome.assignments.len(), 1, "reason=only_one_new_worker");
    assert_eq!(
        outcome.assignments[0].worker,
        id(7),
        "reason=first_unassigned"
    );
    assert_eq!(
        outcome.unassigned,
        Vec::<EntityId>::new(),
        "reason=busy_workers_are_not_unassigned"
    );
    let mut empty_trees = input.clone();
    empty_trees.lumber_trees.clear();
    let no_tree = assign_workers(&defs, AiDifficulty::Insane, &plan, &empty_trees);
    assert_eq!(no_tree.filled, vec![0, 0, 1], "reason=no_tree_no_order");
    let no_mines = assign_workers(
        &defs,
        AiDifficulty::Insane,
        &plan,
        &WorkerAssignmentInput {
            gold_mines: Vec::new(),
            ..input.clone()
        },
    );
    assert!(
        no_mines.commands().iter().any(|kind| matches!(
            kind,
            GameplayCommandKind::Gather {
                mine,
                ..
            } if *mine == EntityId::NONE
        )),
        "reason=registered_mine_absent_uses_existing_global_approximation"
    );
}

/// 形态①反例元断言：`producers.first()` 选人与打乱切片顺序接回必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = truth_defs();
    let plan = insane_plan();
    let input = input(&[(2, WORKER_DEF), (5, WORKER_DEF), (7, WORKER_DEF)]);
    let fixed = assign_workers(&defs, AiDifficulty::Insane, &plan, &input);
    assert!(plan_is_wellformed(&plan), "reason=fixed_plan_must_pass");
    assert_eq!(
        fixed
            .assignments
            .iter()
            .map(|a| a.worker.value())
            .collect::<Vec<_>>(),
        vec![2, 5, 7],
        "reason=fixed_state_must_pass"
    );
    // 缺陷态①：形状表选人永远是 `producers.first()`，同一人重复占名额。
    let mut scrambled = input.clone();
    scrambled.workers.reverse();
    let shape_pick = scrambled.workers.first().map(|&(id, _)| id);
    assert_eq!(shape_pick, Some(id(7)), "reason=shape_first_is_non_trivial");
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
        assign_workers(&defs, AiDifficulty::Insane, &plan, &scrambled),
        fixed,
        "reason=stable_order_ignores_input_vector_order"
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
    // 缺陷态③：维修排在切片之后，crew 必与固定态名额占用相冲突。
    let mut damaged = input.clone();
    damaged.damaged_buildings = vec![id(80)];
    let with_repair = assign_workers(&defs, AiDifficulty::Insane, &plan, &damaged);
    assert!(
        !with_repair.repair_pairs.is_empty(),
        "reason=crew_really_present"
    );
    assert!(
        !with_repair.assignments.iter().any(|a| with_repair
            .repair_pairs
            .iter()
            .any(|&(worker, _)| worker == a.worker)),
        "reason=repair_crew_must_not_be_in_harvest_slices"
    );
    assert_ne!(
        with_repair.assignments.len(),
        fixed.assignments.len(),
        "reason=repair_after_harvest_defect_is_red"
    );
}
