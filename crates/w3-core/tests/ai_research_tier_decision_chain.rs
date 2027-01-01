//! B1 修复的真实决策链端到端回归（伞 change 第 7 项 `ai-research-and-tiers`）。
//!
//! 经 `run_decision_pass` / `decision_commands` 的既有决策编排，**不显式提交
//! 任何 `Research` / `UpgradeTownHall` 命令**，构造「升级费用 / 前置 tier /
//! 需求链真值运行时注入」态并推进多个整数帧建造 pass，证明首个研发完成后
//! 循环继续到 T2 研发与主城 `UpgradeTownHall`、T3 与后续建造行可达；
//! 断言只取真实权威态 / 逐帧哈希 / 快照 / `first_difference()`，
//! 不用形状表计数或源码级判据冒充可观测行为（ADR 0002 / `CODEBUDDY.md §5`）。
//!
//! 只读对照（固定提交 `f66d2830`）：`openwar3/src/ai/aiPlayer.ts:855-872`
//! （升级行买不起 / 无合格目标跳过而非 halt）、`:1310-1320`（单位行才 halt）、
//! `src/ai/index.ts:248-266`（`buildPass` 稳定顺序）。业务规则 `R12.7` /
//! `R4.1` / `R3.2` / `R3.3` / `S1`。全部 DefId / 费用 / 帧数为合成原创
//! 整数 `[待核]`，只模拟本机合法导出表运行时注入，不冒充经典真值、不入库资产。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ENEMY, HUMAN, config, opening};
use w3_core::ai_build_array_rules::{BuildBudget, BuildLoopInput, rebuild_census, run_build_loop};
use w3_core::ai_research_tier_rules::{ResearchAdmission, resolve_research_row};
use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommandKind, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SYNTHETIC_REVIVE_CONSTANTS, SimFixed, Snapshot, StaticWorld, TownHallConstants, TownHallTier,
    UnitCostDef, UnitDef, UpgradeCostDef, UpgradeDef,
};

/// 决策链夹具 DefId（合成原创整数 `[待核]`，非原版 rawcode / 导出真值）。
const D_WORKER: DefId = 7;
const D_TREE: DefId = 8;
const D_HALL: DefId = 9;
const D_ALTAR: DefId = 11;
const D_HERO: DefId = 12;
const D_SUPPLY: DefId = 13;
const D_BARRACKS: DefId = 14;
const D_ARMY: DefId = 15;
const D_UPG1: DefId = 9001;
const D_UPG2: DefId = 9002;
const D_UPG3: DefId = 9003;
/// 主城实体按帧 0 稳定 `PlayerId → Sequence` 序分配（真人 1 条 + 敌席第 3 条）。
const D_HALL_ID: u64 = 4;
/// 覆盖 frame 60 / 120 / 180 / 240 / 300 / 360 六次整数帧建造 pass。
const DECISION_FRAMES: u64 = 400;

fn unit_def() -> UnitDef {
    UnitDef {
        hp: 500,
        mana: 0,
        speed_raw: SimFixed::from_int(3).unwrap().raw(),
        damage: 0,
        range_raw: 0,
        supply: 1,
        train_frames: 2,
    }
}

/// 四族角色登记：树木为中立资源点，其余为本族单位 / 建筑。
fn decision_roles() -> BTreeMap<DefId, FactionUnitRole> {
    let ids = [
        D_WORKER, D_TREE, D_HALL, D_ALTAR, D_HERO, D_SUPPLY, D_BARRACKS, D_ARMY,
    ];
    ids.iter()
        .map(|&id| {
            let building = !matches!(id, D_WORKER | D_HERO | D_ARMY | D_TREE);
            // 族码取 `FactionSlot::Third`（四族 `build_rows` 中暗夜行含
            // code 6 扩张 / 主城升级行），让真值决策链能驱动 `UpgradeTownHall`。
            let slot = if id == D_TREE {
                FactionSlot::Neutral
            } else {
                FactionSlot::Third
            };
            (
                id,
                FactionUnitRole {
                    slot,
                    is_building: building || id == D_TREE,
                    requires_blight: false,
                    uprootable: false,
                    is_worker: id == D_WORKER,
                    is_undead: false,
                },
            )
        })
        .collect()
}

/// 真值注入态决策夹具：三条升级行 × T1/T2/T3 需求链 + 主城类别 + 生产选项。
fn decision_defs() -> FrozenDefinitions {
    let ids = [
        D_WORKER, D_TREE, D_HALL, D_ALTAR, D_HERO, D_SUPPLY, D_BARRACKS, D_ARMY,
    ];
    let units: Vec<(DefId, UnitDef)> = ids.iter().map(|&id| (id, unit_def())).collect();
    let costs: BTreeMap<DefId, UnitCostDef> = ids
        .iter()
        .map(|&id| {
            (
                id,
                UnitCostDef {
                    gold_cost: 0,
                    lumber_cost: 0,
                    food_used: 0,
                    food_made: if id == D_SUPPLY { 5 } else { 0 },
                },
            )
        })
        .collect();
    let upgrades = vec![
        (
            D_UPG1,
            // 首个研发跨两个整数帧建造 pass（90 帧）以复现 `in_progress`
            // 态：升级行 MUST 跳过而非 halt，让 code 6 主城升级行仍可达。
            UpgradeDef {
                damage_mod: 1,
                hp_mod: 1,
                research_frames: 90,
            },
        ),
        (
            D_UPG2,
            UpgradeDef {
                damage_mod: 2,
                hp_mod: 2,
                research_frames: 1,
            },
        ),
        (
            D_UPG3,
            UpgradeDef {
                damage_mod: 3,
                hp_mod: 3,
                research_frames: 1,
            },
        ),
    ];
    let requirements = BTreeMap::from([
        (D_UPG1, TownHallTier::T2),
        (D_UPG2, TownHallTier::T2),
        (D_UPG3, TownHallTier::T3),
        (D_BARRACKS, TownHallTier::T2),
        (D_ARMY, TownHallTier::T3),
    ]);
    let upgrade_costs = BTreeMap::from([
        (
            D_UPG1,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: Some(TownHallTier::T2),
            },
        ),
        (
            D_UPG2,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: Some(TownHallTier::T2),
            },
        ),
        (
            D_UPG3,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: Some(TownHallTier::T3),
            },
        ),
    ]);
    FrozenDefinitions::new(units, vec![], vec![], upgrades)
        .unwrap()
        .with_faction_unit_roles(decision_roles())
        .with_lumber_resources(BTreeSet::from([D_TREE]))
        .with_hero_revive(
            SYNTHETIC_REVIVE_CONSTANTS,
            BTreeSet::from([D_ALTAR]),
            BTreeSet::from([D_HERO]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([D_HALL]),
            requirements,
        )
        .with_unit_costs(costs)
        .with_upgrade_costs(upgrade_costs)
        .with_production_options(BTreeMap::from([
            (
                D_WORKER,
                BTreeSet::from([D_HALL, D_ALTAR, D_SUPPLY, D_BARRACKS]),
            ),
            (D_HALL, BTreeSet::from([D_WORKER])),
            (D_ALTAR, BTreeSet::from([D_HERO])),
            (D_BARRACKS, BTreeSet::from([D_ARMY])),
        ]))
        .with_ai_difficulty(AiDifficulty::Insane)
}

fn decision_world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::ONE)
}

fn decision_spawn(owner: u8, sequence: u32, x: i64, def_id: DefId) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: def_id,
            facing: 0,
        },
    )
}

/// 只提交开局 / 实体命令，**不显式提交任何 `Research` / `UpgradeTownHall`**；
/// 经济经快照往返注入（既有确定性生产路径，不旁路写权威状态）。
fn decision_match(defs: &FrozenDefinitions) -> RtsMatch {
    let mut sim = RtsMatch::create_with_definitions(config(defs), decision_world(), defs.clone());
    for command in [
        decision_spawn(HUMAN, 1, 0, 0),
        decision_spawn(ENEMY, 2, 1, D_WORKER),
        decision_spawn(ENEMY, 3, 2, D_TREE),
        decision_spawn(ENEMY, 4, 3, D_HALL),
        decision_spawn(ENEMY, 5, 4, D_WORKER),
        decision_spawn(ENEMY, 6, 5, D_WORKER),
        decision_spawn(ENEMY, 7, 6, D_ALTAR),
    ] {
        sim.submit_command(command).unwrap();
    }
    for command in opening() {
        sim.submit_gameplay_command(command).unwrap();
    }
    let mut snapshot = sim.capture_snapshot();
    let economy = snapshot.gameplay.players.entry(ENEMY).or_default();
    economy.gold = 1000;
    economy.lumber = 1000;
    // 人口上限真值由本机导出表注入，这里给足额度让后续建造行不被
    // `can_afford` 的人口门挡住（不改权威结算口径，只注入经济夹具）。
    economy.supply_cap = 1000;
    RtsMatch::restore_snapshot(snapshot, decision_world(), defs.content_hash()).unwrap()
}

/// 建造循环的 owned 只读输入夹具（稳定 `EntityId` / `DefId` / 整数格序）。
fn decision_input(defs: &FrozenDefinitions) -> BuildLoopInput {
    let owned = vec![
        (EntityId::new(2).unwrap(), D_WORKER),
        (EntityId::new(4).unwrap(), D_HALL),
        (EntityId::new(5).unwrap(), D_WORKER),
        (EntityId::new(6).unwrap(), D_WORKER),
        (EntityId::new(7).unwrap(), D_ALTAR),
    ];
    let census = rebuild_census(&owned, defs);
    BuildLoopInput {
        research: ResearchAdmission {
            town_halls: census.town_halls.clone(),
            ..ResearchAdmission::default()
        },
        census,
        budget: BuildBudget {
            gold: 1000,
            lumber: 1000,
            supply_cap: 100,
            ..BuildBudget::default()
        },
        producers: owned,
        cells: vec![(2, 0), (0, 2), (0, 3)],
        town_hall_tier: TownHallTier::T2,
    }
}

/// 决策 MUST NOT 进帧流（内部命令不入 `CommandBatch` / 回放字节）。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.gameplay.commands.pending().is_empty() && snapshot.pending_commands.is_empty()
}

/// B1 集成回归：首个研发完成后循环继续到 T2 研发与 `UpgradeTownHall`，
/// T3 与后续建造行可达；全程不显式提交研发 / 升级命令。
#[test]
fn decision_chain_continues_after_first_research_completes() {
    let defs = decision_defs();
    let mut left = decision_match(&defs);
    let mut right = decision_match(&defs);
    assert_eq!(left.capture_snapshot().defs_hash, defs.content_hash());
    for frame in 0..DECISION_FRAMES {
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
            "reason=interleaved_hash frame={frame}"
        );
        assert_eq!(left.first_difference(&right), None, "reason=diagnosis");
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=snapshot"
        );
    }
    let snap = left.capture_snapshot();
    let economy = snap
        .gameplay
        .players
        .get(&ENEMY)
        .expect("reason=ai_seat_economy");
    assert_eq!(
        economy.upgrades.get(&D_UPG1),
        Some(&true),
        "reason=first_research_completed"
    );
    assert_eq!(
        economy.upgrades.get(&D_UPG2),
        Some(&true),
        "reason=t2_research_after_completion"
    );
    assert_eq!(
        economy.upgrades.get(&D_UPG3),
        Some(&true),
        "reason=t3_research_reachable"
    );
    assert_eq!(
        snap.town_hall.tiers.get(&EntityId::new(D_HALL_ID).unwrap()),
        Some(&TownHallTier::T3),
        "reason=town_hall_reached_t3_through_decision_chain"
    );
    assert!(
        !snap.gameplay.building_placements.active.is_empty()
            || !snap.gameplay.building_placements.occupied_cells.is_empty(),
        "reason=later_build_rows_are_reachable"
    );
    assert!(
        stream_is_clean(&snap),
        "reason=decisions_not_in_frame_stream"
    );
    assert_eq!(snap.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snap.sim_version, SIM_VERSION, "reason=sim_version");
    let restored = RtsMatch::restore_snapshot(snap, decision_world(), defs.content_hash()).unwrap();
    assert_eq!(left.first_difference(&restored), None, "reason=restored");
}

/// B1 形态①反例元断言：`completed` / `in_progress` / 空链下升级行只跳过，
/// 后续行可达、不产出研发命令、不回落 `Build` 放置。
#[test]
fn decision_loop_skips_upgrade_row_without_halting_later_rows() {
    let defs = decision_defs();
    let input = decision_input(&defs);
    let baseline = run_build_loop(&defs, 3, AiDifficulty::Insane, &input);
    assert!(
        baseline.commands.iter().any(|kind| matches!(kind,
            GameplayCommandKind::Research { upgrade } if *upgrade == D_UPG1)),
        "reason=baseline_first_real_research"
    );
    let mut done = input.clone();
    done.research.completed = BTreeSet::from([D_UPG1, D_UPG2, D_UPG3]);
    let first_done = run_build_loop(&defs, 3, AiDifficulty::Insane, &done);
    assert!(
        first_done.consumed.len() >= 3 && first_done.halted_at != Some(2),
        "reason=completed_row_does_not_halt"
    );
    assert!(
        !first_done
            .commands
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Research { .. })),
        "reason=completed_row_no_research_command"
    );
    assert!(
        first_done.commands.iter().any(|kind| matches!(kind,
            GameplayCommandKind::UpgradeTownHall { target_tier, .. }
                if *target_tier == TownHallTier::T3)),
        "reason=expand_row_still_reachable_after_skip"
    );
    let mut busy = input.clone();
    busy.research.in_progress = Some(D_UPG1);
    let in_slot = run_build_loop(&defs, 3, AiDifficulty::Insane, &busy);
    assert!(
        in_slot.consumed.len() >= 3 && in_slot.halted_at != Some(2),
        "reason=in_progress_row_does_not_halt"
    );
    assert_eq!(
        in_slot.consumed, first_done.consumed,
        "reason=skip_is_stable"
    );
    let empty = decision_defs().with_town_hall_upgrade(
        TownHallConstants {
            tier2_gold: 0,
            tier2_lumber: 0,
            price_delta_gold: 0,
            price_delta_lumber: 0,
            frames: 1,
        },
        BTreeSet::from([D_HALL]),
        BTreeMap::new(),
    );
    let empty_outcome = run_build_loop(&empty, 3, AiDifficulty::Insane, &input);
    assert!(
        empty_outcome.consumed.contains(&2),
        "reason=empty_chain_skipped"
    );
    assert!(
        empty_outcome.consumed.len() > 2,
        "reason=empty_chain_other_rows_still_reachable"
    );
    assert!(
        !empty_outcome
            .commands
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Research { .. })),
        "reason=empty_chain_no_shape_research"
    );
    // 缺陷态反例：固定首个登记 ID + 完成后 halt 会让后续行全部挨饿。
    let shape_def = resolve_research_row(&defs).expect("reason=static_row_probe");
    assert_eq!(shape_def, D_UPG1, "reason=shape_probe_is_first_key");
    assert_ne!(
        first_done.consumed.len(),
        2,
        "reason=halt_defect_is_non_trivial"
    );
}
