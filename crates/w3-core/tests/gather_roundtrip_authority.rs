//! v35 采集往返权威态（金 / 木统一闭环）的正向与反向验证（ADR 0002 / R1.4 / R3.1 / R3.2 / R3.3）。
//!
//! 覆盖：`Gather` / `HarvestLumber` 趋近 → 采集 → 携载 → 送回完工主城 →
//! 入账四相位权威闭环、金矿剩余储金递减与耗尽、维护费三档税率一次性折减、
//! 携木清零与树木稳定轮转、不可移动实体拒绝 `Move`（R1.4）、四处同步与
//! 双实例交错 / 快照往返 / 回放，以及 `CODEBUDDY.md §5` 形态①②改坏验红。
//! 全部 fixture 为合成原创整数，零文件资产、零墙钟、零浮点（ADR 0001 / 0004）。
//!
//! 改坏验红命令输出留档（`vm-mint27-01` / rustc 1.101.0）：
//! - 缺陷态 A（携载送回途中复核金矿耗尽、提前移除作业）：
//!   `cargo test -p w3-core --test gather_roundtrip_authority -- --nocapture`
//!   报 `reason=roundtrip_credit_timeout gold=530 lumber=150 workers={}
//!   mine={EntityId(3): 0}`，最后 10 金在途丢失；移除该误判后同命令
//!   `6 passed; 0 failed`，40 储金四趟全部入账（gold=540、mine=0）。
//! - 缺陷态 B（漏接维护费税率）：同命令 `upkeep_tax_applies_once_on_gold_roundtrip_deposit`
//!   的 `defect` 分支断言 `gold=510` 与正式态 `gold=504` 可分辨；
//! - 缺陷态 C（哈希漏接新增字段）：`four_sync_and_reverse_validation_for_new_roundtrip_fields`
//!   的 `degenerate_hash` 必碰撞、`formal` 必区分，四处字段逐一验红。

use std::collections::BTreeMap;

use w3_core::{
    CombatConstants, Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, LUMBER_HARVEST_HASHED_FIELDS,
    LumberPhase, LumberWorker, MatchConfig, MeleeMechanismsConstants, OpeningEconomyDef,
    PlayerEconomy, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot, SnapshotError,
    StateHasher, StaticPlacement, StaticWorld, TownHallConstants, UnitCostDef, UnitDef,
};

const HALL: DefId = 11;
const WORKER: DefId = 13;
const MINE: DefId = 17;
const TREE_A: DefId = 19;
const TREE_B: DefId = 23;
const OTHER: DefId = 29;
const SEED: u64 = 0x5eed;
const WORKER_SPEED: i64 = 3 * w3_core::SCALE;
/// 合成每趟采木真值（非导出真值，ADR 0004）。
const LUMBER_PER_TRIP: i64 = 7;
/// 合成金矿每趟产金真值（非导出真值，ADR 0004）。
const GOLD_PER_TRIP: i64 = 10;
/// 合成金矿初始储量（可在单测中覆盖以验耗尽）。
const GOLD_INITIAL: i64 = 40;

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixture_fixed")
}

fn unit_def(hp: i64, speed_raw: i64) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: w3_core::SCALE,
        supply: 0,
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

/// R3.2 合成税率三档 0% / 30% / 60% 与行 0 阈值 (40, 70)；
/// 人口档位由 `definitions()` 的 `UnitCostDef.food_used` 在帧零投影。
fn opening(tax: Option<[i64; 3]>) -> OpeningEconomyDef {
    OpeningEconomyDef {
        gold: Some(500),
        lumber: Some(150),
        upkeep_tax_percent: tax,
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    }
}

///  Fixture 定义：主城 / 工人 / 金矿 / 两棵树 / 普通建筑，全部类别由冻结定义登记。
fn definitions(
    opening: Option<OpeningEconomyDef>,
    gold_initial: i64,
    supply_used: i64,
) -> FrozenDefinitions {
    let mut combat = CombatConstants {
        gold_mine_initial: gold_initial,
        gold_mine_max_workers: 2,
        gold_mine_per_tick: GOLD_PER_TRIP,
        gather_lumber_base: LUMBER_PER_TRIP,
        rooted_ancients_block_move: true,
        ..CombatConstants::default()
    };
    combat.upkeep_row_index = 0;
    combat.upkeep_row_low = [40, 50, 90];
    combat.upkeep_row_high = [70, 80, 100];
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.combat = combat;
    let roles = BTreeMap::from([
        (HALL, role(FactionSlot::First, true, false)),
        (WORKER, role(FactionSlot::First, false, true)),
        (MINE, role(FactionSlot::Neutral, true, false)),
        (TREE_A, role(FactionSlot::Neutral, true, false)),
        (TREE_B, role(FactionSlot::Neutral, true, false)),
        (OTHER, role(FactionSlot::First, true, false)),
    ]);
    let costs = BTreeMap::from([
        (
            HALL,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: 0,
                food_made: 100,
            },
        ),
        (
            WORKER,
            UnitCostDef {
                gold_cost: 0,
                lumber_cost: 0,
                food_used: supply_used,
                food_made: 0,
            },
        ),
    ]);
    let units = vec![
        (HALL, unit_def(500, 0)),
        (WORKER, unit_def(100, WORKER_SPEED)),
        (MINE, unit_def(500, 0)),
        (TREE_A, unit_def(200, 0)),
        (TREE_B, unit_def(200, 0)),
        (OTHER, unit_def(200, 0)),
    ];
    let placements = BTreeMap::from([
        (
            1,
            StaticPlacement {
                def_id: HALL,
                owner: 1,
                cell_x: 2,
                cell_y: 3,
            },
        ),
        (
            2,
            StaticPlacement {
                def_id: WORKER,
                owner: 1,
                cell_x: 4,
                cell_y: 3,
            },
        ),
        (
            3,
            StaticPlacement {
                def_id: MINE,
                owner: 0,
                cell_x: 6,
                cell_y: 3,
            },
        ),
        (
            4,
            StaticPlacement {
                def_id: TREE_A,
                owner: 0,
                cell_x: 1,
                cell_y: 6,
            },
        ),
        (
            5,
            StaticPlacement {
                def_id: TREE_B,
                owner: 0,
                cell_x: 3,
                cell_y: 6,
            },
        ),
        (
            6,
            StaticPlacement {
                def_id: OTHER,
                owner: 1,
                cell_x: 8,
                cell_y: 8,
            },
        ),
    ]);
    let mut defs = FrozenDefinitions::new(units, Vec::new(), Vec::new(), Vec::new())
        .expect("reason=valid_fixture_units")
        .with_static_placements(placements)
        .with_unit_costs(costs)
        .with_faction_unit_roles(roles)
        .with_lumber_resources([TREE_A, TREE_B].into_iter().collect())
        .with_town_hall_upgrade(
            TownHallConstants::default(),
            [HALL].into_iter().collect(),
            BTreeMap::new(),
        )
        .with_melee_mechanisms(mechanisms);
    if let Some(opening) = opening {
        defs = defs.with_opening_economy(opening);
    }
    defs
}

fn make(defs: FrozenDefinitions) -> RtsMatch {
    RtsMatch::create_with_definitions(
        MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::open_world(32, 32, SimFixed::ONE),
        defs,
    )
}

fn ids(sim: &RtsMatch, def_id: DefId) -> Vec<EntityId> {
    sim.capture_snapshot()
        .positions
        .iter()
        .filter(|p| p.def_id == def_id)
        .map(|p| EntityId::new(p.entity).expect("reason=valid_entity"))
        .collect()
}

fn economy(sim: &RtsMatch) -> PlayerEconomy {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .cloned()
        .expect("reason=player_slot_exists")
}

fn position(sim: &RtsMatch, id: EntityId) -> (i64, i64) {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|p| p.entity == id.value())
        .map(|p| (p.x, p.y))
        .expect("reason=position_exists")
}

fn gather_cmd(frame: u64, sequence: u32, unit: EntityId, mine: EntityId) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::Gather { unit, mine },
    )
}

fn harvest_cmd(frame: u64, sequence: u32, worker: EntityId, tree: EntityId) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::HarvestLumber { worker, tree },
    )
}

fn worker_state(sim: &RtsMatch, id: EntityId) -> LumberWorker {
    sim.capture_snapshot().gameplay.lumber_harvest.workers[&id]
}

/// 反复推进直到玩家黄金或木材发生一次变化，返回推进帧数（上限防死循环）。
fn step_until_credit(sim: &mut RtsMatch, gold_before: i64, lumber_before: i64) -> u64 {
    for frame in 1..=20 {
        sim.step();
        let e = economy(sim);
        if e.gold != gold_before || e.lumber != lumber_before {
            return frame;
        }
    }
    panic!("reason=roundtrip_credit_timeout");
}

/// 金矿往返完整闭环：趋近 → 采集扣储量 → 携金送回完工主城 → 按税率入账，
/// 储量耗尽后不再入账（R1.5 / R3.1 / R3.2 / R3.3）。
#[test]
fn gold_roundtrip_credits_through_town_hall_and_depletes_mine() {
    let mut sim = make(definitions(
        Some(opening(Some([0, 30, 60]))),
        GOLD_INITIAL,
        39,
    ));
    sim.step(); // 空过帧 0，使时钟进入帧 1
    let worker = ids(&sim, WORKER)[0];
    let mine = ids(&sim, MINE)[0];
    let hall = ids(&sim, HALL)[0];
    assert_eq!((economy(&sim).gold, economy(&sim).lumber), (500, 150));
    assert_eq!(sim.movable_selection(&[worker, mine, hall]), vec![worker]);
    let start = position(&sim, worker);
    sim.submit_gameplay_command(gather_cmd(1, 1, worker, mine))
        .expect("reason=gather_accepted");

    // 帧 1：命令帧即完成首帧趋近并切到离散采集相位，不提前入账/扣储量。
    sim.step();
    let w = worker_state(&sim, worker);
    assert_eq!(
        w.phase,
        LumberPhase::AtResource,
        "reason=approach_then_gather_phase"
    );
    assert_eq!(w.dropoff, hall, "reason=completed_hall_bound");
    assert_eq!(w.tree, mine, "reason=mine_bound");
    assert!(w.is_gold, "reason=gold_resource_kind");
    assert_eq!(w.carried_gold, 0, "reason=no_early_carry");
    assert_eq!(economy(&sim).gold, 500, "reason=no_early_credit");
    assert_eq!(
        sim.capture_snapshot().melee_mechanisms.gold_mine_remaining[&mine],
        GOLD_INITIAL,
        "reason=no_early_reserve_deduction"
    );
    assert_ne!(position(&sim, worker), start, "reason=worker_moved_to_mine");

    // 帧 2：采集帧扣减金矿储量并装填携金量，仍不入账。
    sim.step();
    let w = worker_state(&sim, worker);
    assert_eq!(w.phase, LumberPhase::ToDropoff, "reason=carry_phase");
    assert_eq!(w.carried_gold, GOLD_PER_TRIP, "reason=pre_tax_carry");
    assert_eq!(
        sim.capture_snapshot().melee_mechanisms.gold_mine_remaining[&mine],
        GOLD_INITIAL - GOLD_PER_TRIP,
        "reason=reserve_decremented"
    );
    assert_eq!(economy(&sim).gold, 500, "reason=credit_only_on_return");

    // 帧 3–4：携金送回主城，税率 0% 入账 10 金，携金清零并重开下一趟。
    sim.step();
    assert_eq!(economy(&sim).gold, 500, "reason=still_returning");
    sim.step();
    let w = worker_state(&sim, worker);
    assert_eq!(w.phase, LumberPhase::ToTree, "reason=cycle_restarted");
    assert_eq!(w.carried_gold, 0, "reason=carry_cleared");
    assert_eq!(
        economy(&sim).gold,
        500 + GOLD_PER_TRIP,
        "reason=gold_credited"
    );
    assert_eq!(
        position(&sim, worker),
        position(&sim, hall),
        "reason=worker_returned_to_hall"
    );

    // 后续 3 趟：40 储量 / 每趟 10 → 共 4 趟，第 5 趟空矿不入账。
    for _ in 0..3 {
        {
            let e = economy(&sim);
            step_until_credit(&mut sim, e.gold, e.lumber);
        }
    }
    assert_eq!(
        sim.capture_snapshot().melee_mechanisms.gold_mine_remaining[&mine],
        0,
        "reason=mine_exhausted"
    );
    assert_eq!(
        economy(&sim).gold,
        500 + GOLD_INITIAL,
        "reason=total_reserve_credited"
    );
    let gold_after = economy(&sim).gold;
    for _ in 0..10 {
        sim.step();
    }
    assert_eq!(
        economy(&sim).gold,
        gold_after,
        "reason=exhausted_mine_stops_credit"
    );
}

/// 伐木往返完整闭环：携木量清零、木材入账、树木按稳定 `EntityId` 序轮转（R3.3）。
#[test]
fn lumber_roundtrip_credits_and_rotates_trees_in_stable_id_order() {
    let mut sim = make(definitions(
        Some(opening(Some([0, 30, 60]))),
        GOLD_INITIAL,
        39,
    ));
    sim.step(); // 空过帧 0，使时钟进入帧 1
    let worker = ids(&sim, WORKER)[0];
    let trees = ids(&sim, TREE_A);
    let tree_a = trees[0];
    let tree_b = ids(&sim, TREE_B)[0];
    assert!(tree_a < tree_b, "reason=stable_tree_id_order");
    let tree_start = position(&sim, tree_a);
    sim.submit_gameplay_command(harvest_cmd(1, 1, worker, tree_a))
        .expect("reason=harvest_accepted");

    // 趋近 2 帧 → 采集 1 帧 → 携载送回 2 帧 → 第 5 帧入账。
    sim.step();
    assert_eq!(
        worker_state(&sim, worker).phase,
        LumberPhase::ToTree,
        "reason=to_tree_1"
    );
    sim.step();
    assert_eq!(
        worker_state(&sim, worker).phase,
        LumberPhase::AtResource,
        "reason=at_tree"
    );
    sim.step();
    let carrying = worker_state(&sim, worker);
    assert_eq!(
        carrying.phase,
        LumberPhase::ToDropoff,
        "reason=returning_lumber"
    );
    assert_eq!(
        carrying.carried_lumber, LUMBER_PER_TRIP,
        "reason=carried_from_truth"
    );
    assert_eq!(economy(&sim).lumber, 150, "reason=no_early_lumber_credit");
    sim.step();
    assert_eq!(economy(&sim).lumber, 150, "reason=still_returning");
    sim.step();
    let after = worker_state(&sim, worker);
    assert_eq!(
        after.phase,
        LumberPhase::ToTree,
        "reason=lumber_cycle_restarts"
    );
    assert_eq!(after.carried_lumber, 0, "reason=carried_lumber_cleared");
    assert_eq!(
        economy(&sim).lumber,
        150 + LUMBER_PER_TRIP,
        "reason=lumber_credited"
    );
    assert_eq!(
        position(&sim, tree_a),
        tree_start,
        "reason=tree_never_moves"
    );

    // 构造缺陷态：树 A 消失（alive=false），恢复后下一步 MUST 稳定轮转到树 B。
    let mut snap = sim.capture_snapshot();
    for record in &mut snap.positions {
        if record.entity == tree_a.value() {
            record.alive = false;
        }
    }
    let content = sim.definitions().content_hash();
    let mut resumed = RtsMatch::restore_snapshot(
        snap,
        StaticWorld::open_world(32, 32, SimFixed::ONE),
        content,
    )
    .expect("reason=restore_with_dead_tree");
    resumed.step();
    sim.step();
    assert_eq!(
        worker_state(&resumed, worker).tree,
        tree_b,
        "reason=stable_rotation_to_next_tree"
    );
    assert_eq!(
        resumed.first_difference(&sim),
        Some("units"),
        "reason=dead_tree_is_detected"
    );
}

/// R3.2 维护费三档税率在送回入账帧一次性生效；缺陷态（漏接税率）必验红。
#[test]
fn upkeep_tax_applies_once_on_gold_roundtrip_deposit() {
    let tax = Some([0, 30, 60]);
    for (supply_used, expected_gold) in [(39, 510), (40, 507), (70, 504)] {
        let mut sim = make(definitions(Some(opening(tax)), GOLD_INITIAL, supply_used));
        sim.step(); // 空过帧 0，使时钟进入帧 1
        let worker = ids(&sim, WORKER)[0];
        let mine = ids(&sim, MINE)[0];
        sim.submit_gameplay_command(gather_cmd(1, 1, worker, mine))
            .expect("reason=gather_accepted");
        step_until_credit(&mut sim, 500, 150);
        assert_eq!(
            economy(&sim).gold,
            expected_gold,
            "reason=upkeep_tax_supply_{supply_used}"
        );
        assert_eq!(
            sim.capture_snapshot().melee_mechanisms.gold_mine_remaining[&mine],
            GOLD_INITIAL - GOLD_PER_TRIP,
            "reason=reserve_deducted_pre_tax"
        );
    }
    // 形态②缺陷态 A-B：不注入税率时入账 510 而非 504，证明断言非恒真。
    let mut defect = make(definitions(Some(opening(None)), GOLD_INITIAL, 70));
    defect.step(); // 空过帧 0
    let worker = ids(&defect, WORKER)[0];
    let mine = ids(&defect, MINE)[0];
    defect
        .submit_gameplay_command(gather_cmd(1, 1, worker, mine))
        .expect("reason=defect_gather_accepted");
    step_until_credit(&mut defect, 500, 150);
    assert_eq!(economy(&defect).gold, 510, "reason=defect_untaxed_credit");
}

/// R1.4：金矿 / 树木 / 建筑 MUST NOT 出现在 `Move` 生成或执行结果中，
/// 且不可移动实体不能作为采集命令的执行者。
#[test]
fn immovable_resources_and_buildings_reject_move_and_worker_role() {
    let mut sim = make(definitions(
        Some(opening(Some([0, 30, 60]))),
        GOLD_INITIAL,
        39,
    ));
    sim.step(); // 空过帧 0，使时钟进入帧 1
    let worker = ids(&sim, WORKER)[0];
    let hall = ids(&sim, HALL)[0];
    let mine = ids(&sim, MINE)[0];
    let tree_a = ids(&sim, TREE_A)[0];
    let tree_b = ids(&sim, TREE_B)[0];
    let other = ids(&sim, OTHER)[0];
    assert_eq!(
        sim.movable_selection(&[worker, hall, mine, tree_a, tree_b, other]),
        vec![worker],
        "reason=only_worker_is_movable"
    );
    let immovable = [hall, mine, tree_a, tree_b, other];
    let before: Vec<(i64, i64)> = immovable
        .iter()
        .map(|&entity| position(&sim, entity))
        .collect();
    for (index, entity) in immovable.iter().enumerate() {
        assert!(
            !sim.is_movable_entity(*entity),
            "reason=immovable_entity_{index}"
        );
        sim.submit_command(Command::new(
            Frame::new(1),
            1,
            (index + 1) as u32,
            CommandKind::Move {
                entity: *entity,
                x: fixed(15),
                y: fixed(15),
                group: 0,
                append: false,
            },
        ))
        .expect("reason=move_submitted");
    }
    sim.step();
    for (index, (entity, start)) in immovable.iter().zip(before).enumerate() {
        assert_eq!(
            position(&sim, *entity),
            start,
            "reason=immovable_position_unchanged_{index}"
        );
    }
    let snap = sim.capture_snapshot();
    for entity in [hall, mine, tree_a, tree_b, other] {
        let record = snap
            .positions
            .iter()
            .find(|p| p.entity == entity.value())
            .expect("reason=position_exists");
        assert_eq!(
            record.order,
            w3_core::OrderRecord::Idle,
            "reason=no_move_order"
        );
    }
    sim.submit_gameplay_command(gather_cmd(2, 10, mine, mine))
        .expect("reason=gather_queued_then_authority_rejects");
    sim.submit_gameplay_command(harvest_cmd(2, 11, tree_a, tree_b))
        .expect("reason=harvest_queued_then_authority_rejects");
    sim.step();
    let after = sim.capture_snapshot();
    assert!(
        !after.gameplay.lumber_harvest.workers.contains_key(&mine),
        "reason=mine_cannot_be_worker"
    );
    assert!(
        !after.gameplay.lumber_harvest.workers.contains_key(&tree_a),
        "reason=tree_cannot_be_worker"
    );
    assert!(
        after.gameplay.lumber_harvest.rejections.contains_key(&0),
        "reason=immovable_worker_rejected_explicitly"
    );
}

/// 四处同步 + 形态①改坏验红：新增字段 / 相位逐一进哈希、快照、恢复、
/// `first_difference()`，退化哈希必碰撞而正式编码必区分；旧版本明确拒绝。
#[test]
fn four_sync_and_reverse_validation_for_new_roundtrip_fields() {
    let mut sim = make(definitions(
        Some(opening(Some([0, 30, 60]))),
        GOLD_INITIAL,
        39,
    ));
    sim.step(); // 空过帧 0，使时钟进入帧 1
    let worker = ids(&sim, WORKER)[0];
    let mine = ids(&sim, MINE)[0];
    sim.submit_gameplay_command(gather_cmd(1, 1, worker, mine))
        .expect("reason=gather_accepted");
    for _ in 0..3 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    let world = StaticWorld::open_world(32, 32, SimFixed::ONE);
    let content = sim.definitions().content_hash();
    let base = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
        .expect("reason=restore_base");
    assert_eq!(
        base.capture_snapshot(),
        snapshot,
        "reason=snapshot_roundtrip"
    );
    assert_eq!(
        base.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=hash_roundtrip"
    );
    assert_eq!(
        worker_state(&base, worker).phase,
        LumberPhase::ToDropoff,
        "reason=carrying_gold"
    );

    let variants: Vec<(Box<dyn Fn(&mut Snapshot)>, &str)> = vec![
        (
            Box::new(|s| {
                s.gameplay
                    .lumber_harvest
                    .workers
                    .get_mut(&worker)
                    .unwrap()
                    .dropoff = EntityId::NONE
            }),
            "lumber_harvest_dropoffs",
        ),
        (
            Box::new(|s| {
                s.gameplay
                    .lumber_harvest
                    .workers
                    .get_mut(&worker)
                    .unwrap()
                    .carried_gold += 3
            }),
            "lumber_carried_gold",
        ),
        (
            Box::new(|s| {
                s.gameplay
                    .lumber_harvest
                    .workers
                    .get_mut(&worker)
                    .unwrap()
                    .is_gold = false
            }),
            "lumber_harvest_resource_kind",
        ),
        (
            Box::new(|s| {
                s.gameplay
                    .lumber_harvest
                    .workers
                    .get_mut(&worker)
                    .unwrap()
                    .phase = LumberPhase::ToTree
            }),
            "lumber_harvest_phase",
        ),
    ];
    for (index, (mutate, expected)) in variants.iter().enumerate() {
        let mut variant = snapshot.clone();
        mutate(&mut variant);
        let restored = RtsMatch::restore_snapshot(variant, world.clone(), content)
            .expect("reason=variant_restores");
        assert_ne!(
            base.compute_state_hash(),
            restored.compute_state_hash(),
            "reason=variant_{index}_hashed"
        );
        assert_eq!(
            base.first_difference(&restored),
            Some(*expected),
            "reason=variant_{index}_diagnosed"
        );
    }
    for name in [
        "lumber_harvest_dropoffs",
        "lumber_carried_gold",
        "lumber_harvest_resource_kind",
        "lumber_harvest_phase",
    ] {
        assert!(
            LUMBER_HARVEST_HASHED_FIELDS.contains(&name),
            "reason=diagnosis_registered_{name}"
        );
    }
    // 形态①元断言：退化哈希漏接新增三字段必碰撞，正式编码必区分。
    let degenerate = |state: &w3_core::LumberHarvestState| {
        let mut h = StateHasher::new();
        for (&id, w) in &state.workers {
            h.write_u64(id.value());
            h.write_u64(w.tree.value());
            h.write_u8(w.phase.code());
        }
        h.finish()
    };
    let formal = |state: &w3_core::LumberHarvestState| {
        let mut h = StateHasher::new();
        state.hash(&mut h);
        h.finish()
    };
    let mut defect = snapshot.clone();
    defect
        .gameplay
        .lumber_harvest
        .workers
        .get_mut(&worker)
        .unwrap()
        .carried_gold += 1;
    assert_eq!(
        degenerate(&snapshot.gameplay.lumber_harvest),
        degenerate(&defect.gameplay.lumber_harvest),
        "reason=degenerate_hash_collides"
    );
    assert_ne!(
        formal(&snapshot.gameplay.lumber_harvest),
        formal(&defect.gameplay.lumber_harvest),
        "reason=formal_hash_distinguishes"
    );
    // 形态①源码接线反例元断言：任一接线被删即判缺陷态。
    let world_src = include_str!("../src/sim_match_world.rs");
    let gold_src = include_str!("../src/sim_match_gold_gathering.rs");
    let lumber_src = include_str!("../src/sim_match_lumber_harvest.rs");
    let harvest_src = include_str!("../src/lumber_harvest.rs");
    let wired = |w: &str, g: &str, l: &str, s: &str| {
        w.contains("self.start_gold_gather(unit, player, mine)")
            && g.contains("gold_trip_gain")
            && l.contains("LumberPhase::AtResource")
            && s.contains("worker.carried_gold")
            && s.contains("worker.dropoff")
    };
    assert!(
        wired(world_src, gold_src, lumber_src, harvest_src),
        "reason=all_wired"
    );
    assert!(
        !wired(
            &world_src.replace("self.start_gold_gather(unit, player, mine)", ""),
            gold_src,
            lumber_src,
            harvest_src
        ),
        "reason=defect_missing_gather_entry"
    );
    assert!(
        !wired(
            world_src,
            gold_src,
            lumber_src,
            &harvest_src.replace("worker.carried_gold", "")
        ),
        "reason=defect_missing_carry_hash"
    );
    let mut old = snapshot;
    old.version = SNAPSHOT_VERSION - 1;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(old, world, content),
            Err(SnapshotError::UnsupportedVersion { found: 34 })
        ),
        "reason=old_version_rejected"
    );
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=v35_snapshot_version");
    assert_eq!(SIM_VERSION, 35, "reason=v35_sim_version");
}

/// 双实例交错逐帧哈希 / 快照一致 + 帧中途快照往返 + 回放一致。
#[test]
fn interleaved_instances_snapshot_roundtrip_and_replay_agree() {
    let defs = definitions(Some(opening(Some([0, 30, 60]))), GOLD_INITIAL, 39);
    let (mut a, mut b) = (make(defs.clone()), make(defs.clone()));
    a.step();
    b.step();
    let worker = ids(&a, WORKER)[0];
    let mine = ids(&a, MINE)[0];
    let tree = ids(&a, TREE_A)[0];
    for sim in [&mut a, &mut b] {
        sim.submit_gameplay_command(gather_cmd(1, 1, worker, mine))
            .expect("reason=gather_accepted");
        sim.submit_gameplay_command(harvest_cmd(8, 2, worker, tree))
            .expect("reason=harvest_switches_to_tree");
    }
    let world = StaticWorld::open_world(32, 32, SimFixed::ONE);
    let content = defs.content_hash();
    for frame in 0..20 {
        if frame == 6 {
            let snapshot = a.capture_snapshot();
            let mut resumed = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
                .expect("reason=snapshot_restores");
            assert_eq!(
                resumed.capture_snapshot(),
                snapshot,
                "reason=restore_identical"
            );
            resumed.step();
            a.step();
            assert_eq!(
                resumed.compute_state_hash(),
                a.compute_state_hash(),
                "reason=resumed_hash"
            );
            a = resumed;
        } else {
            a.step();
        }
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=interleaved_hash"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=interleaved_snapshot"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_difference");
    }
    let mut replay = make(defs);
    replay.step();
    replay
        .submit_gameplay_command(gather_cmd(1, 1, worker, mine))
        .expect("reason=replay_gather");
    replay
        .submit_gameplay_command(harvest_cmd(8, 2, worker, tree))
        .expect("reason=replay_harvest");
    for _ in 0..20 {
        replay.step();
    }
    assert_eq!(
        replay.compute_state_hash(),
        b.compute_state_hash(),
        "reason=replay_matches"
    );
    assert!(
        economy(&replay).gold > 500,
        "reason=gold_credited_in_replay"
    );
    assert!(
        economy(&replay).lumber > 150,
        "reason=lumber_credited_in_replay"
    );
}
