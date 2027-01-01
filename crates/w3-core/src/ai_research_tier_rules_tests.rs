//! `ai_research_tier_rules` 同模块外置单测（可访问私有项，守单文件代码预算）。
//!
//! 夹具全为合成原创整数 `[待核]`，只模拟「本机合法导出表运行时注入」的
//! 冻结真值，不冒充经典规则数值；零文件 IO / 零资产 / 零浮点。

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::gameplay::{TownHallConstants, UpgradeCostDef};

const UPG1: DefId = 9101;
const UPG2: DefId = 9102;
const UPG3: DefId = 9103;
const HALL: DefId = 9110;
const TIER2_BUILDING: DefId = 9120;

/// 冻结真值注入夹具：三条升级行 + 逐级解锁的 tier 需求链。
fn defs() -> FrozenDefinitions {
    FrozenDefinitions::empty()
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 20,
                tier2_lumber: 10,
                price_delta_gold: 10,
                price_delta_lumber: 5,
                frames: 1,
            },
            BTreeSet::from([HALL]),
            BTreeMap::from([
                (UPG1, TownHallTier::T1),
                (UPG2, TownHallTier::T2),
                (UPG3, TownHallTier::T3),
                (TIER2_BUILDING, TownHallTier::T2),
            ]),
        )
        .with_upgrade_costs(BTreeMap::from([
            (
                UPG1,
                UpgradeCostDef {
                    gold_cost_base: 5,
                    lumber_cost_base: 2,
                    required_tier: Some(TownHallTier::T1),
                },
            ),
            (
                UPG2,
                UpgradeCostDef {
                    gold_cost_base: 9,
                    lumber_cost_base: 4,
                    required_tier: Some(TownHallTier::T2),
                },
            ),
            (
                UPG3,
                UpgradeCostDef {
                    gold_cost_base: 14,
                    lumber_cost_base: 7,
                    required_tier: Some(TownHallTier::T3),
                },
            ),
        ]))
}

fn admission() -> ResearchAdmission {
    ResearchAdmission {
        town_halls: vec![(EntityId::new(1).expect("reason=positive_entity_id"), HALL)],
        ..ResearchAdmission::default()
    }
}

/// 稳定 `DefId` 序 + 逐级真值：费用 / 前置 / 当前 tier 同源结算。
#[test]
fn truth_rows_resolve_in_stable_def_id_order_and_tier_order() {
    let defs = defs();
    assert!(tier_chain_is_registered(&defs), "reason=chain_injected");
    assert_eq!(resolve_research_row(&defs), Some(UPG1), "reason=first_key");
    assert!(tier_chain_unlocks(&defs, TownHallTier::T2));
    assert!(tier_chain_unlocks(&defs, TownHallTier::T3));
    let base = admission();
    let first = select_research(&defs, TownHallTier::T1, 100, 100, &base)
        .expect("reason=t1_upgrade_admitted");
    assert_eq!(first.upgrade, UPG1, "reason=stable_def_id_order");
    assert_eq!((first.gold_cost, first.lumber_cost), (5, 2));
    assert_eq!(first.required_tier, TownHallTier::T1);
    let mut done = base.clone();
    done.completed.insert(UPG1);
    let second = select_research(&defs, TownHallTier::T2, 100, 100, &done)
        .expect("reason=t2_upgrade_admitted");
    assert_eq!(second.upgrade, UPG2, "reason=t2_unlocks_next_row");
    assert_eq!((second.gold_cost, second.lumber_cost), (9, 4));
    done.completed.insert(UPG2);
    let third = select_research(&defs, TownHallTier::T3, 100, 100, &done)
        .expect("reason=t3_upgrade_admitted");
    assert_eq!(third.upgrade, UPG3, "reason=t3_unlocks_next_row");
    assert_eq!(
        research_admission(&defs, UPG1, TownHallTier::T3, 100, 100, &done),
        None,
        "reason=completed_row_is_not_reselected"
    );
}

/// 六道门缺一即显式拒单：空链 / 缺登记 / 缺费用 / tier 不足 / 钱不足 / 进行中。
#[test]
fn rejection_gates_are_explicit_and_do_not_fall_back() {
    let defs = defs();
    let base = admission();
    let empty_chain = FrozenDefinitions::empty().with_upgrade_costs(
        defs.upgrade_costs()
            .iter()
            .map(|(&id, &cost)| (id, cost))
            .collect(),
    );
    assert_eq!(
        resolve_research_row(&empty_chain),
        None,
        "reason=empty_chain_rejected"
    );
    assert_eq!(
        select_research(&empty_chain, TownHallTier::T1, 100, 100, &base),
        None,
        "reason=empty_chain_is_not_always_true"
    );
    assert_eq!(
        research_admission(&defs, UPG3, TownHallTier::T1, 100, 100, &base),
        None,
        "reason=tier_prerequisite"
    );
    assert_eq!(
        research_admission(&defs, UPG1, TownHallTier::T1, 4, 100, &base),
        None,
        "reason=gold_cost"
    );
    assert_eq!(
        research_admission(&defs, UPG1, TownHallTier::T1, 100, 1, &base),
        None,
        "reason=lumber_cost"
    );
    let mut busy = base.clone();
    busy.in_progress = Some(UPG2);
    assert_eq!(
        select_research(&defs, TownHallTier::T3, 100, 100, &busy),
        None,
        "reason=single_research_slot"
    );
    let mut done = base;
    done.completed.insert(UPG1);
    assert_eq!(
        research_admission(&defs, UPG1, TownHallTier::T3, 100, 100, &done),
        None,
        "reason=no_repeat_charge"
    );
    assert_eq!(
        research_admission(&defs, 9999, TownHallTier::T3, 100, 100, &done),
        None,
        "reason=unregistered_id"
    );
}

/// 主城升级逐级递进、真值费用、队列幂等与稳定主城序。
#[test]
fn town_hall_chain_is_stepwise_and_truth_driven() {
    let defs = defs();
    let base = admission();
    let t2 =
        select_town_hall_upgrade(&defs, TownHallTier::T1, &base).expect("reason=t1_to_t2_admitted");
    assert_eq!(t2.target_tier, TownHallTier::T2, "reason=successor_only");
    assert_eq!(t2.town_hall_def, HALL, "reason=category_registration");
    assert_eq!((t2.gold_cost, t2.lumber_cost), (20, 10));
    let t3 =
        select_town_hall_upgrade(&defs, TownHallTier::T2, &base).expect("reason=t2_to_t3_admitted");
    assert_eq!(t3.target_tier, TownHallTier::T3);
    assert_eq!(
        (t3.gold_cost, t3.lumber_cost),
        (30, 15),
        "reason=price_delta"
    );
    assert_eq!(
        select_town_hall_upgrade(&defs, TownHallTier::T3, &base),
        None
    );
    let mut busy = base.clone();
    busy.town_hall_queue.insert(t2.town_hall);
    assert_eq!(
        select_town_hall_upgrade(&defs, TownHallTier::T1, &busy),
        None,
        "reason=queue_idempotence"
    );
    let empty_chain = FrozenDefinitions::empty();
    assert_eq!(
        select_town_hall_upgrade(&empty_chain, TownHallTier::T1, &base),
        None,
        "reason=empty_chain_rejects_upgrade"
    );
}

/// 形态①反例元断言：需求链恒 true / `rank` 取模接回决策必与修复态分歧。
#[test]
fn shape_one_counterexamples_are_red_against_the_fixed_state() {
    let defs = defs();
    let base = admission();
    // 缺陷态①：把 tier 需求链当恒 true，未登记 ID 也能拿到费用真值。
    let always_true = |upgrade: DefId| defs.upgrade_cost(upgrade).map(|c| c.gold_cost_base);
    assert_eq!(
        always_true(9999),
        None,
        "reason=defect_still_needs_truth_table"
    );
    assert_eq!(
        research_admission(&defs, UPG3, TownHallTier::T1, 100, 100, &base),
        None,
        "reason=fixed_state_rejects_locked_tier"
    );
    assert!(
        defs.upgrade_cost(UPG3).is_some(),
        "reason=defect_would_accept_given_always_true_gate"
    );
    // 缺陷态②：按 rank 取模从全部真值键挑 `DefId`，与稳定键序真值行分歧。
    let keys: Vec<DefId> = defs.upgrade_costs().keys().copied().collect();
    let rank = 2u8;
    let shape = keys[usize::from(rank) % keys.len()];
    assert_ne!(shape, UPG1, "reason=rank_modulo_defect_is_non_trivial");
    assert_eq!(
        resolve_research_row(&defs),
        Some(UPG1),
        "reason=fixed_state"
    );
}
