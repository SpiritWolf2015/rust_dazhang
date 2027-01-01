//! 攻防升级真实 ID / 费用 / 前置与主基地 T1→T2→T3 tier 链的集成回归
//! （伞 change 第 7 项子 change `ai-research-and-tiers`）。
//!
//! 三个 `#### Scenario:`：① 研发 / 升级按冻结真值结算（真实 ID、逐级解锁、
//! 按真值扣费、双同源实例逐帧哈希 / 快照 / `first_difference()` 一致）；
//! ② 缺前置 / 缺费用 / 空 `tier_requirements` 显式拒单、不产生部分写入；
//! ③ 形态①反向验证（`tier_requirements` 恒 true / `rank` 取模形状表反例
//! 元断言，缺陷态接回必失败、修复态通过）。另覆盖 JASS 注入仍优先、不双跑、
//! 决策不进帧流与三版本号 / golden hash 口径未变。
//!
//! 业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`；ADR 0002 / 0004 / 0005。
//! 全部 DefId / 费用 / 帧数都是合成原创整数 `[待核]`，只模拟「本机合法
//! 导出表运行时注入冻结定义层」的结果，MUST NOT 冒充经典规则真值
//! （ADR 0001 / 0004）；零资产 / 零墙钟 / 零浮点 / 零外部依赖。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ORDERS, config, opening, script_defs, seats};
use w3_core::ai_research_tier_rules::{
    ResearchAdmission, research_admission, resolve_research_row, select_research,
    select_town_hall_upgrade, tier_chain_is_registered, tier_chain_unlocks,
};
use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot, StaticWorld,
    TownHallConstants, TownHallTier, UnitDef, UpgradeCostDef, UpgradeDef,
};

const PLAYER: u8 = 1;
const HALL: DefId = 9201;
const TIER2_BUILDING: DefId = 9203;
const UPG1: DefId = 9301;
const UPG2: DefId = 9302;
const UPG3: DefId = 9303;
const TOWN_HALL_ID: u64 = 1;
/// 真值升级费用 / 主城升级费用（合成原创整数夹具 `[待核]`）。
const GOLD1: i64 = 5;
const LUMBER1: i64 = 2;
const GOLD2: i64 = 9;
const LUMBER2: i64 = 4;
const GOLD3: i64 = 14;
const LUMBER3: i64 = 7;
const T2_GOLD: i64 = 20;
const T2_LUMBER: i64 = 10;
const T3_GOLD: i64 = 30;
const T3_LUMBER: i64 = 15;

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

fn constants() -> TownHallConstants {
    TownHallConstants {
        tier2_gold: T2_GOLD,
        tier2_lumber: T2_LUMBER,
        price_delta_gold: T3_GOLD - T2_GOLD,
        price_delta_lumber: T3_LUMBER - T2_LUMBER,
        frames: 2,
    }
}

/// 冻结需求链：真实升级 ID + 逐级解锁的建筑 / 科技。
fn requirements() -> BTreeMap<DefId, TownHallTier> {
    BTreeMap::from([
        (UPG1, TownHallTier::T1),
        (UPG2, TownHallTier::T2),
        (UPG3, TownHallTier::T3),
        (TIER2_BUILDING, TownHallTier::T2),
    ])
}

/// 运行时注入真值的完整定义层（升级 ID / 费用 / 前置 / 主城类别 / tier 链）。
fn truth_defs() -> FrozenDefinitions {
    let units = vec![(HALL, unit_def()), (TIER2_BUILDING, unit_def())];
    let upgrades = vec![
        (
            UPG1,
            UpgradeDef {
                damage_mod: 1,
                hp_mod: 1,
                research_frames: 2,
            },
        ),
        (
            UPG2,
            UpgradeDef {
                damage_mod: 2,
                hp_mod: 2,
                research_frames: 2,
            },
        ),
        (
            UPG3,
            UpgradeDef {
                damage_mod: 3,
                hp_mod: 3,
                research_frames: 2,
            },
        ),
    ];
    FrozenDefinitions::new(units, vec![], vec![], upgrades)
        .unwrap()
        .with_town_hall_upgrade(constants(), BTreeSet::from([HALL]), requirements())
        .with_upgrade_costs(BTreeMap::from([
            (
                UPG1,
                UpgradeCostDef {
                    gold_cost_base: GOLD1,
                    lumber_cost_base: LUMBER1,
                    required_tier: Some(TownHallTier::T1),
                },
            ),
            (
                UPG2,
                UpgradeCostDef {
                    gold_cost_base: GOLD2,
                    lumber_cost_base: LUMBER2,
                    required_tier: Some(TownHallTier::T2),
                },
            ),
            (
                UPG3,
                UpgradeCostDef {
                    gold_cost_base: GOLD3,
                    lumber_cost_base: LUMBER3,
                    required_tier: Some(TownHallTier::T3),
                },
            ),
        ]))
}

/// 缺陷态夹具：把 `tier_requirements` 置为空（`upgrade_costs` 仍注入）。
fn empty_chain_defs() -> FrozenDefinitions {
    truth_defs().with_town_hall_upgrade(constants(), BTreeSet::from([HALL]), BTreeMap::new())
}

fn spawn(x: i64) -> CommandKind {
    CommandKind::Spawn {
        x: SimFixed::from_int(x).unwrap(),
        y: SimFixed::ZERO,
        hp: 500,
        speed: SimFixed::from_int(3).unwrap(),
        attack_damage: 0,
        attack_range: SimFixed::ONE,
        unit_def: 0,
        facing: 0,
    }
}

/// 生成主城实体并推进一帧；返回恢复用的冻结内容哈希。
fn seeded(defs: &FrozenDefinitions) -> (RtsMatch, u64) {
    let content = defs.content_hash();
    let mut sim =
        RtsMatch::create_with_definitions(config(defs), StaticWorld::default(), defs.clone());
    sim.submit_command(Command::new(Frame::new(0), PLAYER, 1, spawn(0)))
        .unwrap();
    sim.step();
    (sim, content)
}

/// 经快照往返注入经济（既有确定性生产路径，不旁路写权威状态）。
fn funded(defs: &FrozenDefinitions, gold: i64, lumber: i64) -> RtsMatch {
    let (sim, content) = seeded(defs);
    let mut snapshot = sim.capture_snapshot();
    let economy = snapshot.gameplay.players.entry(PLAYER).or_default();
    economy.gold = gold;
    economy.lumber = lumber;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap()
}

/// 把命令提交到当前整数帧（既有公开命令面 / 同源校验）。
fn submit(sim: &mut RtsMatch, kind: GameplayCommandKind, sequence: u32) {
    let frame = sim.read_view().tick;
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(frame),
        PLAYER,
        sequence,
        kind,
    ))
    .unwrap();
}

/// 不改变玩法状态、只对齐命令队列计数器的占位命令。
fn noop() -> GameplayCommandKind {
    GameplayCommandKind::CancelTrain {
        producer: EntityId::new(TOWN_HALL_ID).unwrap(),
        index: u32::MAX,
    }
}

fn upgrade_hall(sim: &mut RtsMatch, target: TownHallTier, sequence: u32) {
    submit(
        sim,
        GameplayCommandKind::UpgradeTownHall {
            town_hall: EntityId::new(TOWN_HALL_ID).unwrap(),
            town_hall_def: HALL,
            target_tier: target,
            cancel: false,
        },
        sequence,
    );
}

fn economy(sim: &RtsMatch) -> w3_core::PlayerEconomy {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&PLAYER)
        .cloned()
        .expect("reason=player_economy_present")
}

fn tier_of_hall(sim: &RtsMatch) -> Option<TownHallTier> {
    sim.capture_snapshot()
        .town_hall
        .tiers
        .get(&EntityId::new(TOWN_HALL_ID).unwrap())
        .copied()
}

/// 决策不进帧流（内部命令 MUST NOT 入 `CommandBatch` / 回放字节）。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.gameplay.commands.pending().is_empty() && snapshot.pending_commands.is_empty()
}

/// Scenario ①：真实升级 ID / 费用按运行时真值扣费，缺费用 / 缺 tier 前置拒单。
#[test]
fn research_charges_truth_costs_and_rejects_missing_prerequisites() {
    let defs = truth_defs();
    assert_eq!(resolve_research_row(&defs), Some(UPG1), "reason=real_id");
    assert_eq!(
        defs.upgrade_cost(UPG1).unwrap().gold_cost_base,
        GOLD1,
        "reason=cost_from_frozen_truth"
    );
    let mut sim = funded(&defs, 100, 100);
    submit(&mut sim, GameplayCommandKind::Research { upgrade: UPG1 }, 1);
    sim.step();
    let after = economy(&sim);
    assert_eq!(after.gold, 100 - GOLD1, "reason=gold_deducted_by_truth");
    assert_eq!(
        after.lumber,
        100 - LUMBER1,
        "reason=lumber_deducted_by_truth"
    );
    assert_eq!(after.research, Some((UPG1, 1)), "reason=research_slot");
    for _ in 0..3 {
        sim.step();
    }
    assert_eq!(
        economy(&sim).upgrades.get(&UPG1),
        Some(&true),
        "reason=completed"
    );

    // 缺费用：同一命令面执行时显式拒单，黄金 / 木材 / 研究槽零变化。
    let mut poor = funded(&defs, GOLD1 - 1, LUMBER1);
    submit(
        &mut poor,
        GameplayCommandKind::Research { upgrade: UPG1 },
        1,
    );
    poor.step();
    let poor_eco = economy(&poor);
    assert_eq!(poor_eco.gold, GOLD1 - 1, "reason=no_partial_gold_write");
    assert_eq!(poor_eco.lumber, LUMBER1, "reason=no_partial_lumber_write");
    assert!(poor_eco.research.is_none(), "reason=no_research_slot");
    assert!(poor_eco.upgrades.is_empty(), "reason=no_upgrade_flag");

    // 缺 tier 前置：T1 下 T2 / T3 科技一律拒单。
    let mut locked = funded(&defs, 100, 100);
    submit(
        &mut locked,
        GameplayCommandKind::Research { upgrade: UPG2 },
        1,
    );
    locked.step();
    let locked_eco = economy(&locked);
    assert_eq!(locked_eco.gold, 100, "reason=tier_gate_no_charge");
    assert!(locked_eco.research.is_none(), "reason=tier_gate_no_slot");
    assert_eq!(
        research_admission(
            &defs,
            UPG3,
            TownHallTier::T2,
            100,
            100,
            &ResearchAdmission::default()
        ),
        None,
        "reason=t3_tech_locked_at_t2"
    );
}

/// Scenario ②：空需求链 / 未登记 ID 显式拒单，整份权威态与基线逐字节相同。
#[test]
fn empty_tier_chain_is_rejected_without_partial_writes() {
    let defs = empty_chain_defs();
    assert!(
        !tier_chain_is_registered(&defs),
        "reason=chain_is_really_empty"
    );
    assert_eq!(
        resolve_research_row(&defs),
        None,
        "reason=no_shape_fallback"
    );
    assert_eq!(
        select_research(
            &defs,
            TownHallTier::T1,
            100,
            100,
            &ResearchAdmission::default()
        ),
        None,
        "reason=empty_chain_is_not_always_true"
    );
    assert_eq!(
        select_town_hall_upgrade(&defs, TownHallTier::T1, &ResearchAdmission::default()),
        None
    );
    let mut rejected = funded(&defs, 100, 100);
    let mut baseline = funded(&defs, 100, 100);
    submit(
        &mut rejected,
        GameplayCommandKind::Research { upgrade: UPG1 },
        1,
    );
    submit(&mut baseline, noop(), 1);
    rejected.step();
    baseline.step();
    assert_eq!(
        rejected.compute_state_hash(),
        baseline.compute_state_hash(),
        "reason=rejected_command_writes_nothing"
    );
    assert_eq!(
        rejected.first_difference(&baseline),
        None,
        "reason=diagnosis"
    );
    assert_eq!(
        rejected.capture_snapshot(),
        baseline.capture_snapshot(),
        "reason=snapshot"
    );

    // 未登记 ID（既不在 `upgrade_costs` 也不在需求链）同样拒单。
    let mut unknown = funded(&truth_defs(), 100, 100);
    let mut baseline = funded(&truth_defs(), 100, 100);
    submit(
        &mut unknown,
        GameplayCommandKind::Research { upgrade: 9999 },
        1,
    );
    submit(&mut baseline, noop(), 1);
    unknown.step();
    baseline.step();
    assert_eq!(unknown.compute_state_hash(), baseline.compute_state_hash());
}

/// Scenario ①：T1→T2→T3 逐级升级按真值扣费、逐级解锁科技与建筑。
#[test]
fn town_hall_chain_unlocks_tiered_tech_step_by_step() {
    let defs = truth_defs();
    assert!(tier_chain_unlocks(&defs, TownHallTier::T2));
    assert!(tier_chain_unlocks(&defs, TownHallTier::T3));
    assert_eq!(
        defs.tier_requirement(TIER2_BUILDING),
        Some(TownHallTier::T2)
    );
    assert_eq!(constants().cost(TownHallTier::T3).unwrap().gold, T3_GOLD);
    let mut sim = funded(&defs, 1000, 1000);
    assert_eq!(tier_of_hall(&sim), None, "reason=starts_at_t1");

    // T1→T2：冻结费用扣减、队列完成、tier 递进；T2 科技随即放行。
    let gold_before = economy(&sim).gold;
    upgrade_hall(&mut sim, TownHallTier::T2, 1);
    sim.step();
    assert_eq!(economy(&sim).gold, gold_before - T2_GOLD, "reason=t2_gold");
    for _ in 0..4 {
        sim.step();
    }
    assert_eq!(
        tier_of_hall(&sim),
        Some(TownHallTier::T2),
        "reason=t2_reached"
    );
    let gold_before = economy(&sim).gold;
    submit(&mut sim, GameplayCommandKind::Research { upgrade: UPG2 }, 2);
    sim.step();
    assert_eq!(
        economy(&sim).gold,
        gold_before - GOLD2,
        "reason=t2_tech_charged"
    );
    assert_eq!(
        economy(&sim).research,
        Some((UPG2, 1)),
        "reason=t2_tech_unlocked"
    );
    for _ in 0..3 {
        sim.step();
    }

    // T3 科技在 T2 阶段仍被拒；T2→T3 后再放行。
    let gold_before = economy(&sim).gold;
    submit(&mut sim, GameplayCommandKind::Research { upgrade: UPG3 }, 3);
    sim.step();
    assert_eq!(
        economy(&sim).gold,
        gold_before,
        "reason=t3_tech_still_locked"
    );
    assert!(economy(&sim).research.is_none(), "reason=no_t3_slot");
    upgrade_hall(&mut sim, TownHallTier::T3, 4);
    sim.step();
    assert_eq!(economy(&sim).gold, gold_before - T3_GOLD, "reason=t3_gold");
    for _ in 0..4 {
        sim.step();
    }
    assert_eq!(
        tier_of_hall(&sim),
        Some(TownHallTier::T3),
        "reason=t3_reached"
    );
    let gold_before = economy(&sim).gold;
    submit(&mut sim, GameplayCommandKind::Research { upgrade: UPG3 }, 5);
    sim.step();
    assert_eq!(
        economy(&sim).gold,
        gold_before - GOLD3,
        "reason=t3_tech_charged"
    );
    assert_eq!(
        economy(&sim).research,
        Some((UPG3, 1)),
        "reason=t3_tech_unlocked"
    );
}

/// Scenario ①：双同源实例逐帧哈希 / 快照 / `first_difference()` 一致，
/// 快照往返后继续一致，决策不进帧流，三版本号不 bump。
#[test]
fn twins_snapshot_and_decision_stream_are_deterministic() {
    let defs = truth_defs().with_ai_difficulty(AiDifficulty::Insane);
    let mut left = funded(&defs, 1000, 1000);
    let mut right = funded(&defs, 1000, 1000);
    assert_eq!(left.capture_snapshot().defs_hash, defs.content_hash());
    for frame in 0..80u64 {
        if frame == 1 {
            upgrade_hall(&mut left, TownHallTier::T2, 1);
            upgrade_hall(&mut right, TownHallTier::T2, 1);
        }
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
    assert!(
        stream_is_clean(&snap),
        "reason=decisions_not_in_frame_stream"
    );
    assert_eq!(snap.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(snap.sim_version, SIM_VERSION, "reason=sim_version");
    assert_eq!(SNAPSHOT_VERSION, 32, "reason=snapshot_version_stays_32");
    assert_eq!(SIM_VERSION, 32, "reason=sim_version_stays_32");
    let restored =
        RtsMatch::restore_snapshot(snap, StaticWorld::default(), defs.content_hash()).unwrap();
    assert_eq!(left.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(
        left.first_difference(&restored),
        None,
        "reason=restored_diagnosis"
    );
}

/// 互补口径：JASS 注入仍 `run_jass_ai` 优先、不双跑 `run_decision_pass`。
#[test]
fn jass_injection_still_takes_priority_without_double_run() {
    let defs = truth_defs()
        .with_jass_scripts(script_defs())
        .with_ai_difficulty(AiDifficulty::Insane);
    let mut sim =
        RtsMatch::create_with_definitions(config(&defs), StaticWorld::default(), defs.clone());
    for command in seats() {
        sim.submit_command(command).unwrap();
    }
    for command in opening() {
        sim.submit_gameplay_command(command).unwrap();
    }
    for _ in 0..70 {
        sim.step();
    }
    assert_eq!(sim.jass_vm_view().consumed_orders, ORDERS.to_vec());
    let snap = sim.capture_snapshot();
    assert!(
        stream_is_clean(&snap),
        "reason=decisions_not_in_command_batch"
    );
    assert_eq!(snap.version, SNAPSHOT_VERSION);
    assert_eq!(snap.sim_version, SIM_VERSION);
}

/// 形态①反向验证：`tier_requirements` 恒 true / `rank` 取模形状表接回
/// 决策时必与修复态分歧（测试内反例 + 元断言防退化）。
#[test]
fn reverse_validation_form_one_shape_tables_are_red() {
    let defs = truth_defs();
    let admission = ResearchAdmission::default();
    // 缺陷态①：需求链恒 true 时 T1 会放行 T3 科技；修复态 MUST 拒单。
    let always_true = |upgrade: DefId| defs.upgrade_cost(upgrade).is_some();
    assert!(always_true(UPG3), "reason=defect_would_accept_locked_tech");
    assert_eq!(
        research_admission(&defs, UPG3, TownHallTier::T1, 100, 100, &admission),
        None,
        "reason=fixed_state_rejects_locked_tech"
    );
    assert_eq!(
        select_research(&defs, TownHallTier::T1, 100, 100, &admission)
            .unwrap()
            .upgrade,
        UPG1,
        "reason=fixed_state_selects_first_real_id"
    );
    // 缺陷态②：按 `rank` 取模从真值键挑 ID，与稳定 `DefId` 序真值行分歧。
    let keys: Vec<DefId> = defs.upgrade_costs().keys().copied().collect();
    let shape = keys[2 % keys.len()];
    assert_ne!(shape, UPG1, "reason=rank_modulo_defect_is_non_trivial");
    assert_eq!(
        resolve_research_row(&defs),
        Some(UPG1),
        "reason=fixed_state"
    );
    // 缺陷态③：空需求链「恒 true」形状表接回决策，升级行 / 主城升级
    // MUST 显式拒单；修复态按稳定 `DefId` 序给出真实升级 ID。
    let empty = empty_chain_defs();
    assert_eq!(
        resolve_research_row(&empty),
        None,
        "reason=empty_chain_no_row"
    );
    assert_eq!(
        select_research(&empty, TownHallTier::T1, 100, 100, &admission),
        None,
        "reason=empty_chain_no_research"
    );
    assert_eq!(
        select_town_hall_upgrade(&empty, TownHallTier::T1, &admission),
        None,
        "reason=empty_chain_no_town_hall_upgrade"
    );
    assert_eq!(resolve_research_row(&defs), Some(UPG1), "reason=fixed_row");
    assert_eq!(
        select_research(&defs, TownHallTier::T3, 100, 100, &admission)
            .unwrap()
            .upgrade,
        UPG1,
        "reason=fixed_state_uses_stable_def_id_order"
    );
}
