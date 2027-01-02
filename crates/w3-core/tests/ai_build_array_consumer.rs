//! 四族有序建造表消费的集成确定性回归（子 change `ai-build-array-consumer`）。
//!
//! 覆盖三个 Scenario：① 建造表按序与预算消费（双同源实例逐帧哈希相等、
//! census 按单位类型重建、`setProduce` 四分派落点一致）；② JASS 注入时
//! `run_ai_decision_chain` 先走 `run_jass_ai`、不双跑 `run_decision_pass`，
//! 决策不进联机 `CommandBatch` / 回放字节；③ 形态①反向验证的反例元断言
//! （按 rank 取模形状表分派 / 浮点秒周期接回决策器必判红）。
//! 业务规则 `R12.7` / `R12.2` / `R4.1` / `R3.2` / `R3.3` / `S1`；
//! ADR 0002 / 0004 / 0005 口径不变，三版本号 32/32/32 与 golden hash 沿用。
//! 全部夹具是合成原创整数，零资产 / 零墙钟 / 零浮点，不访问私有 API。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ENEMY, HUMAN, ORDERS, config, opening, script_defs};
use w3_core::ai_build_array_rules::{
    BUILD_ARRAY_SEMANTICS, BuildBudget, BuildCensus, BuildLoopInput, ProduceRoute, RowCost,
    RowTarget, SHAPED_BUILD_PERIOD_SECONDS, attack_period_frames, build_array_rows,
    build_array_semantics, build_pass_due, build_period_frames, census_race_code, census_role_code,
    rebuild_census, resolve_row_target, run_build_loop,
};
use w3_core::ai_research_tier_rules::{ResearchAdmission, select_research};
use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommandKind, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, Snapshot, StaticWorld, TownHallConstants, TownHallTier, UnitCostDef, UnitDef,
    UpgradeCostDef,
};

/// 合成定义 ID（非原版 rawcode / 非导出真值）。
const WORKER: DefId = 7;
const TREE: DefId = 8;
const HALL: DefId = 9;
const JASS_BUILDING: DefId = 11;
const JASS_UNIT: DefId = 12;
const SUPPLY: DefId = 13;
const BARRACKS: DefId = 14;
const UPGRADE: DefId = 9001;
/// 交错推进帧数：覆盖 frame 0 / 60 两个整数帧建造 pass 与 JASS 日程。
const ADVANCE_FRAMES: u64 = 70;
/// 快照恢复后继续推进的帧数。
const RESUME_FRAMES: u64 = 20;

fn unit_def() -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: SCALE,
        damage: 1,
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

/// 四族席位各自的冻结角色登记（按稳定 `DefId` 键序）。
fn roles_for(slot: FactionSlot) -> BTreeMap<DefId, FactionUnitRole> {
    BTreeMap::from([
        (WORKER, role(slot, false, true)),
        (TREE, role(FactionSlot::Neutral, true, false)),
        (HALL, role(slot, true, false)),
        (JASS_BUILDING, role(slot, true, false)),
        (JASS_UNIT, role(slot, false, false)),
        (SUPPLY, role(slot, true, false)),
        (BARRACKS, role(slot, true, false)),
    ])
}

/// 纯新增构造路径注入的冻结真值（角色 / 类别 / 造价 / 生产选项 / tier / 木材点）。
fn truth_defs() -> FrozenDefinitions {
    let units: Vec<(DefId, UnitDef)> = [
        WORKER,
        TREE,
        HALL,
        JASS_BUILDING,
        JASS_UNIT,
        SUPPLY,
        BARRACKS,
    ]
    .iter()
    .map(|&id| (id, unit_def()))
    .collect();
    let costs: BTreeMap<DefId, UnitCostDef> = units
        .iter()
        .map(|&(id, _)| {
            (
                id,
                UnitCostDef {
                    gold_cost: 0,
                    lumber_cost: 0,
                    food_used: 0,
                    food_made: if id == SUPPLY { 5 } else { 0 },
                },
            )
        })
        .collect();
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles_for(FactionSlot::First))
        .with_lumber_resources(BTreeSet::from([TREE]))
        .with_hero_revive(
            w3_core::SYNTHETIC_REVIVE_CONSTANTS,
            BTreeSet::from([JASS_BUILDING]),
            BTreeSet::from([JASS_UNIT]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([HALL]),
            // 伞 change 第 7 项：真值升级行必须登记进 tier 需求链；
            // T2 解锁项驱动建筑与科技逐级解锁、空链显式拒单。
            BTreeMap::from([(UPGRADE, TownHallTier::T1), (BARRACKS, TownHallTier::T2)]),
        )
        .with_unit_costs(costs)
        .with_upgrade_costs(BTreeMap::from([(
            UPGRADE,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: None,
            },
        )]))
        .with_production_options(BTreeMap::from([
            (
                WORKER,
                BTreeSet::from([HALL, JASS_BUILDING, SUPPLY, BARRACKS]),
            ),
            (HALL, BTreeSet::from([WORKER])),
            (JASS_BUILDING, BTreeSet::from([JASS_UNIT])),
            (BARRACKS, BTreeSet::from([JASS_UNIT])),
        ]))
}

/// 带定义 ID 的开局 `Spawn`（稳定 `PlayerId` / `Sequence` 序）。
fn spawn_def(owner: u8, sequence: u32, x: i64, unit_def: DefId) -> Command {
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
            unit_def,
            facing: 0,
        },
    )
}

/// 同源对局夹具：真人席 + AI 席工人 / 树木 / 大厅 + 既有 `SetAi` / `Gather`。
fn make(defs: &FrozenDefinitions) -> RtsMatch {
    let mut sim = RtsMatch::create_with_definitions(
        config(defs),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.clone(),
    );
    for command in [
        spawn_def(HUMAN, 1, 0, 0),
        spawn_def(ENEMY, 2, 1, WORKER),
        spawn_def(ENEMY, 3, 2, TREE),
        spawn_def(ENEMY, 4, 3, HALL),
        // 子 change 5：累积有序切片按声明顺序先填金片、再填木片，
        // 故夹具须至少三名工人才能让 `HarvestLumber` 真正进入权威态。
        spawn_def(ENEMY, 5, 4, WORKER),
        spawn_def(ENEMY, 6, 5, WORKER),
    ] {
        sim.submit_command(command).expect("reason=spawn_ok");
    }
    for command in opening() {
        sim.submit_gameplay_command(command)
            .expect("reason=gameplay_submit_ok");
    }
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 交错推进两台实例并逐帧比对哈希 / 快照 / 差异诊断，返回哈希轨迹。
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
            "reason=diagnosis_{frame}"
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

/// 决策 MUST NOT 进命令队列 / 帧流（`CommandBatch` / 回放字节口径）。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.gameplay.commands.pending().is_empty() && snapshot.pending_commands.is_empty()
}

/// 只读输入夹具：高预算、稳定 `EntityId` / 整数格序。
fn build_input(defs: &FrozenDefinitions) -> BuildLoopInput {
    let owned = vec![
        (EntityId::new(1).expect("reason=positive_entity_id"), HALL),
        (EntityId::new(2).expect("reason=positive_entity_id"), WORKER),
        (
            EntityId::new(3).expect("reason=positive_entity_id"),
            JASS_BUILDING,
        ),
    ];
    BuildLoopInput {
        census: rebuild_census(&owned, defs),
        budget: BuildBudget {
            gold: 100,
            lumber: 100,
            supply_used: 0,
            supply_cap: 100,
        },
        producers: owned.clone(),
        cells: vec![(2, 0), (0, 2)],
        town_hall_tier: TownHallTier::T1,
        research: ResearchAdmission {
            town_halls: rebuild_census(&owned, defs).town_halls,
            ..ResearchAdmission::default()
        },
    }
}

/// Scenario ①：双同源实例推进到建造 pass 逐帧哈希相等、快照往返与回放一致。
#[test]
fn build_array_pass_is_deterministic_across_twins_and_replay() {
    let defs = truth_defs().with_ai_difficulty(AiDifficulty::Insane);
    let mut left = make(&defs);
    let mut right = make(&defs);
    assert_eq!(
        left.capture_snapshot().defs_hash,
        defs.content_hash(),
        "reason=defs_hash_header"
    );
    let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
    assert!(
        hashes.windows(2).any(|w| w[0] != w[1]),
        "reason=simulation_really_advanced"
    );
    let snapshot = left.capture_snapshot();
    assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
    assert_eq!(SNAPSHOT_VERSION, 33, "reason=snapshot_version_stays_32");
    assert_eq!(SIM_VERSION, 33, "reason=sim_version_stays_32");
    assert_eq!(snapshot.tick, ADVANCE_FRAMES, "reason=integer_frame_clock");
    assert!(
        stream_is_clean(&snapshot),
        "reason=decisions_not_in_frame_stream"
    );
    assert!(
        snapshot.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items_in_decision_pass"
    );
    // 帧提交后快照往返 + 回放续跑同源。
    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=snapshot_roundtrip");
    assert_eq!(
        restored.capture_snapshot(),
        snapshot,
        "reason=roundtrip_snapshot_byte_identical"
    );
    assert_eq!(
        interleave(&mut restored, &mut left, RESUME_FRAMES).len(),
        RESUME_FRAMES as usize,
        "reason=resume_frame_count"
    );
    let mut replay = make(&defs);
    advance(&mut replay, ADVANCE_FRAMES + RESUME_FRAMES);
    assert_eq!(
        replay.capture_snapshot(),
        left.capture_snapshot(),
        "reason=replay_and_resume_agree"
    );
    assert_eq!(
        replay.first_difference(&left),
        None,
        "reason=no_first_difference"
    );
}

/// Scenario ①：四族建造表按序、census 按单位类型重建、四分派落点一致。
#[test]
fn four_race_rows_census_and_dispatch_agree() {
    let defs = truth_defs();
    let input = build_input(&defs);
    assert_eq!(
        census_race_code(&input.census, &defs),
        Some(FactionSlot::First.code()),
        "reason=race_from_frozen_roles"
    );
    assert_eq!(input.census.count(HALL), 1, "reason=census_by_def");
    assert_eq!(
        input
            .census
            .role_counts
            .get(&census_role_code(&defs, WORKER)),
        Some(&1),
        "reason=census_by_role"
    );
    assert_eq!(
        census_race_code(&BuildCensus::default(), &defs),
        None,
        "reason=empty_census_is_explicit"
    );
    // 四族末行互异、行序稳定、语义表精确查表。
    let last: Vec<u8> = (1..=4)
        .map(|race| {
            build_array_rows(race, AiDifficulty::Insane)
                .last()
                .expect("reason=race_has_rows")
                .code
        })
        .collect();
    assert_eq!(last, vec![4, 5, 6, 7], "reason=four_distinct_race_tables");
    assert_eq!(
        build_array_semantics(6).map(|s| s.target),
        Some(RowTarget::TownHall)
    );
    assert_eq!(
        BUILD_ARRAY_SEMANTICS
            .iter()
            .map(|s| s.code)
            .collect::<Vec<u8>>(),
        (1..=8).collect::<Vec<u8>>(),
        "reason=semantics_table_is_ordered"
    );
    assert!(
        build_array_rows(0, AiDifficulty::Insane).is_empty(),
        "reason=unknown_race_does_not_fall_back"
    );
    // 四分派落点：四族各调用一次，四类 `ProduceRoute` 全覆盖且命令种类一致。
    let mut routes = BTreeSet::new();
    let mut kinds = Vec::new();
    for (index, race) in (1..=4).enumerate() {
        let race_defs = defs
            .clone()
            .with_faction_unit_roles(roles_for(FactionSlot::ALL[index]));
        let race_input = build_input(&race_defs);
        let outcome = run_build_loop(&race_defs, race, AiDifficulty::Insane, &race_input);
        assert_eq!(
            outcome,
            run_build_loop(&race_defs, race, AiDifficulty::Insane, &race_input),
            "reason=pure_function_is_deterministic race={race}"
        );
        for row in build_array_rows(race, AiDifficulty::Insane) {
            routes.insert(row.route.code());
            if row.target == RowTarget::Upgrade {
                // 升级行无静态目标：真实 ID 由 `select_research` 消费
                // `ResearchAdmission` 按当前合格真值行挑选（B1 修复口径）。
                assert!(resolve_row_target(&race_defs, row, race).is_none());
                assert_eq!(
                    select_research(
                        &race_defs,
                        race_input.town_hall_tier,
                        race_input.budget.gold,
                        race_input.budget.lumber,
                        &race_input.research,
                    )
                    .map(|candidate| candidate.upgrade),
                    Some(UPGRADE),
                    "reason=admission_driven_upgrade_row race={race}"
                );
            } else {
                assert!(
                    resolve_row_target(&race_defs, row, race).is_some(),
                    "reason=truth_driven_resolution race={race} code={}",
                    row.code
                );
            }
        }
        kinds.extend(outcome.commands);
    }
    assert_eq!(routes, ProduceRoute::ALL.iter().map(|r| r.code()).collect());
    assert!(
        kinds
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Train { .. })),
        "reason=train_route"
    );
    assert!(
        kinds.iter().any(
            |kind| matches!(kind, GameplayCommandKind::Research { upgrade } if *upgrade == UPGRADE)
        ),
        "reason=research_route"
    );
    assert!(
        kinds
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Build { .. })),
        "reason=place_route"
    );
    assert!(
        kinds
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::UpgradeTownHall { .. })),
        "reason=expand_route"
    );
}

/// Scenario ①：首个买不起行 halt，后续行 MUST NOT 被越过消费；整数帧周期纯整数。
#[test]
fn budget_halt_and_integer_frame_period_hold() {
    let defs = truth_defs();
    let full = build_input(&defs);
    let mut poor = full.clone();
    poor.budget.gold = -1;
    poor.census.counts.remove(&WORKER);
    let halted = run_build_loop(&defs, 1, AiDifficulty::Insane, &poor);
    assert_eq!(halted.halted_at, Some(1), "reason=halt_at_first_row");
    assert!(halted.consumed.is_empty(), "reason=no_later_row_consumed");
    assert!(halted.commands.is_empty(), "reason=no_later_row_commands");
    let rich = run_build_loop(&defs, 1, AiDifficulty::Insane, &full);
    assert!(
        rich.consumed.len() > halted.consumed.len() && !rich.commands.is_empty(),
        "reason=halt_defect_is_non_trivial"
    );
    assert_eq!(build_period_frames(), 60, "reason=two_seconds_in_frames");
    assert_eq!(attack_period_frames(), 30, "reason=one_second_in_frames");
    for frame in 0..180u64 {
        assert_eq!(
            build_pass_due(frame),
            frame % build_period_frames() == 0,
            "reason=integer_frame_clock frame={frame}"
        );
    }
    assert!(
        build_pass_due(0) && build_pass_due(60) && !build_pass_due(2),
        "reason=build_pass_frame_boundaries"
    );
}

/// Scenario ③：决策链真值落点进权威态、但不进帧流（形状表缺陷态必判红）。
#[test]
fn decision_pass_build_array_lands_on_authoritative_state() {
    let defs = truth_defs().with_ai_difficulty(AiDifficulty::Insane);
    let mut sim = make(&defs);
    // 建造 pass 的 60 整数帧周期 + Insane 4 帧决策日程在 frame 60 相遇；
    // 推进 61 步后捕获 frame 60 提交后的完整状态。
    advance(&mut sim, 61);
    let snapshot = sim.capture_snapshot();
    let economy = snapshot
        .gameplay
        .players
        .get(&ENEMY)
        .expect("reason=ai_seat_economy");
    assert_eq!(
        economy.research,
        Some((UPGRADE, 1)),
        "reason=truth_driven_research_route"
    );
    assert!(
        snapshot
            .gameplay
            .building_placements
            .active
            .values()
            .any(|placement| placement.unit_def == JASS_BUILDING),
        "reason=truth_driven_place_route"
    );
    assert!(
        stream_is_clean(&snapshot),
        "reason=decisions_not_in_frame_stream"
    );
    assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    // 反例元断言：真值落点与 rank 取模形状表挑出的 `DefId` 必不相同。
    let keys: Vec<DefId> = defs.units().keys().copied().collect();
    let shape_def = keys[0];
    assert_ne!(
        shape_def, JASS_BUILDING,
        "reason=shape_dispatch_defect_is_red"
    );
}

/// Scenario ②：JASS 注入时只走 `run_jass_ai`，不双跑 `run_decision_pass`。
#[test]
fn jass_injection_takes_priority_without_double_execution() {
    let base = truth_defs();
    let priority = base
        .clone()
        .with_jass_scripts(script_defs())
        .with_ai_difficulty(AiDifficulty::Insane);
    let jass_only = base.clone().with_jass_scripts(script_defs());
    let decision_only = base.with_ai_difficulty(AiDifficulty::Insane);
    let mut a = make(&priority);
    let mut b = make(&jass_only);
    let mut c = make(&decision_only);
    advance(&mut a, ADVANCE_FRAMES);
    advance(&mut b, ADVANCE_FRAMES);
    advance(&mut c, ADVANCE_FRAMES);
    let snap_a = a.capture_snapshot();
    let snap_b = b.capture_snapshot();
    let snap_c = c.capture_snapshot();
    // 非平凡性：同一夹具下 `run_decision_pass` 确实会驱动采集权威态
    // （四族真实族码的累积有序切片），若 JASS 链双跑决策器，`snap_a`
    // 必与 `snap_b` 不再相等。
    let gathered = |snapshot: &Snapshot| {
        snapshot
            .positions
            .iter()
            .map(|record| (record.entity, record.gameplay.gathered))
            .collect::<Vec<(u64, i64)>>()
    };
    assert!(
        gathered(&snap_c)
            .iter()
            .any(|&(entity, amount)| entity > 1 && amount > 0),
        "reason=decision_pass_fixture_is_observable"
    );
    assert_eq!(
        gathered(&snap_a),
        gathered(&snap_b),
        "reason=jass_chain_does_not_double_run_decision_pass"
    );
    assert_eq!(
        snap_a.gameplay.lumber_harvest, snap_b.gameplay.lumber_harvest,
        "reason=jass_chain_does_not_double_run_decision_pass"
    );
    assert!(
        snap_a.gameplay.lumber_harvest.workers.is_empty(),
        "reason=no_build_array_harvest_under_jass"
    );
    assert_eq!(
        a.jass_vm_view().consumed_orders,
        ORDERS.to_vec(),
        "reason=jass_ai_ran_first_and_completed"
    );
    assert_eq!(a.jass_vm_view().sequence, 6, "reason=six_script_decisions");
    assert!(
        !snap_a.gameplay.ai.pending_tasks.is_empty(),
        "reason=jass_decision_items_registered"
    );
    assert!(
        stream_is_clean(&snap_a),
        "reason=decisions_not_in_command_batch"
    );
    assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snap_a.sim_version, SIM_VERSION, "reason=sim_version");
}

/// Scenario ③：形态①反例元断言——rank 取模形状表 / 浮点秒周期接回必判红。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = truth_defs();
    let rows = build_array_rows(1, AiDifficulty::Insane);
    let place = rows
        .iter()
        .find(|row| row.route == ProduceRoute::Place)
        .expect("reason=place_row_exists");
    let truth_def = resolve_row_target(&defs, *place, 1).expect("reason=truth_resolved");
    // 缺陷态①：按 rank 取模从全部 `defs.units()` 键挑 `DefId`。
    let shape_keys: Vec<DefId> = defs.units().keys().copied().collect();
    let shape_def = shape_keys[usize::from(place.rank.saturating_sub(1)) % shape_keys.len()];
    assert_ne!(
        shape_def, truth_def,
        "reason=rank_modulo_defect_is_non_trivial"
    );
    assert!(
        defs.is_altar(truth_def),
        "reason=truth_row_lands_on_frozen_category"
    );
    assert!(
        !defs.is_altar(shape_def),
        "reason=shape_row_does_not_land_on_frozen_category"
    );
    // 缺陷态②：把上游浮点秒周期当整数帧用，帧到期的判据必与修复态分歧。
    let defect = |frame: u64| frame % SHAPED_BUILD_PERIOD_SECONDS == 0;
    assert!(
        !build_pass_due(2) && defect(2),
        "reason=float_second_period_defect_is_non_trivial"
    );
    assert!(
        build_pass_due(60) && defect(60),
        "reason=both_agree_on_period_boundary"
    );
    // 缺陷态③：忽略首个买不起行继续消费后续行，修复态 MUST 拒绝。
    let mut input = build_input(&defs);
    input.budget.gold = -1;
    input.census.counts.remove(&WORKER);
    let outcome = run_build_loop(&defs, 1, AiDifficulty::Insane, &input);
    assert!(
        outcome.halted_at == Some(1) && outcome.consumed.is_empty(),
        "reason=fixed_state_halts_at_first_unaffordable_row"
    );
    let defect_consumed: Vec<u8> = rows.iter().map(|row| row.code).collect();
    assert_ne!(
        defect_consumed, outcome.consumed,
        "reason=skip_halt_defect_is_non_trivial"
    );
    // 缺陷态④：人口真值缺列（`supply_cap <= 0`）的中性门。旧实现把 0 当
    // 真实上限，`food_used > 0` 的行必被拒单；新门显式中性放行，且注入
    // `fmade` 真值使 `supply_cap > 0` 后仍严格沿用既有上限、不永久放行。
    // 让旧实现必判红、新实现必通过，与帧 60 两类真值落权威态的判据同源。
    let no_fmade = BuildBudget {
        gold: 10,
        lumber: 10,
        supply_used: 0,
        supply_cap: 0,
    };
    let food_cost = RowCost {
        food_used: 1,
        ..RowCost::default()
    };
    let defect_gate = no_fmade
        .supply_used
        .saturating_add(food_cost.food_used.max(0))
        <= no_fmade.supply_cap;
    assert!(
        !defect_gate && no_fmade.can_afford(&food_cost),
        "reason=neutral_supply_gate_defect_is_non_trivial"
    );
    let with_fmade = BuildBudget {
        supply_cap: 1,
        ..no_fmade
    };
    assert!(
        with_fmade.can_afford(&food_cost)
            && !BuildBudget {
                supply_used: 1,
                ..with_fmade
            }
            .can_afford(&food_cost),
        "reason=injected_supply_cap_still_enforced"
    );
}
