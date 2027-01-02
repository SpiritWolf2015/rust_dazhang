//! `ai_hero_training_rules` 同模块外置回归（守单文件代码预算）。
//!
//! 只测纯函数分派：冻结定义层真值 → 稳定 `DefId` 序 → 既有命令面意图；
//! 不碰 `RtsMatch` 权威态、不新增帧阶段 / 随机流，全部为合成原创整数
//! 夹具 `[待核]`（ADR 0002 / ADR 0004 / R4.1 / R4.2 / R6.3）。

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::ability_system::FactionSlot;
use crate::ai_build_array_rules::rebuild_census;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::{
    ReviveConstants, SYNTHETIC_REVIVE_CONSTANTS, TownHallConstants, UnitCostDef, UnitDef,
    UpgradeCostDef,
};

const WORKER: DefId = 7;
const TREE: DefId = 8;
const HALL: DefId = 9;
const ALTAR: DefId = 11;
const HERO: DefId = 12;
const SUPPLY: DefId = 13;
const BARRACKS: DefId = 14;
const MELEE: DefId = 15;
const RANGED: DefId = 16;
const UPGRADE: DefId = 9001;
fn id(value: u64) -> EntityId {
    EntityId::new(value).expect("reason=positive_entity_id")
}

fn altar_id() -> EntityId {
    id(30)
}

fn barracks_id() -> EntityId {
    id(31)
}

fn hero_id() -> EntityId {
    id(40)
}

fn dead_hero_id() -> EntityId {
    id(41)
}

/// 合成原创复活真值段（运行时 `with_hero_revive` 注入，非编译期玩法真值）。
fn revive_constants() -> ReviveConstants {
    ReviveConstants {
        gold_base: 40,
        gold_per_level: 10,
        frames_base: 3,
        frames_per_level: 1,
        ..SYNTHETIC_REVIVE_CONSTANTS
    }
}

fn unit_def(speed_raw: i64, range_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 20,
        speed_raw,
        damage: 2,
        range_raw,
        supply: 1,
        train_frames: 2,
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

/// 冻结定义层真值表：类别 / 角色 / 造价 / 生产选项 / tier / 木材点。
fn truth_defs() -> FrozenDefinitions {
    let units: Vec<(DefId, UnitDef)> = vec![
        (WORKER, unit_def(SCALE, SCALE)),
        (TREE, unit_def(0, 0)),
        (HALL, unit_def(0, 0)),
        (ALTAR, unit_def(0, 0)),
        (HERO, unit_def(SCALE, SCALE)),
        (SUPPLY, unit_def(0, 0)),
        (BARRACKS, unit_def(0, 0)),
        // 射程真值决定近战 / 远程两类兵的数据结构，不用名字白名单。
        (MELEE, unit_def(SCALE, SCALE)),
        (RANGED, unit_def(SCALE, 2 * SCALE)),
    ];
    let costs: BTreeMap<DefId, UnitCostDef> = units
        .iter()
        .map(|&(id, _)| {
            (
                id,
                UnitCostDef {
                    gold_cost: 10,
                    lumber_cost: 2,
                    food_used: 1,
                    food_made: if id == SUPPLY { 5 } else { 0 },
                },
            )
        })
        .collect();
    let roles: BTreeMap<DefId, FactionUnitRole> = units
        .iter()
        .map(|&(id, _)| {
            let building = matches!(id, TREE | HALL | ALTAR | SUPPLY | BARRACKS);
            let slot = if id == TREE {
                FactionSlot::Neutral
            } else {
                FactionSlot::First
            };
            (id, role(slot, building, id == WORKER))
        })
        .collect();
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_lumber_resources(BTreeSet::from([TREE]))
        .with_hero_revive(
            revive_constants(),
            BTreeSet::from([ALTAR]),
            BTreeSet::from([HERO]),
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
            BTreeMap::from([(RANGED, TownHallTier::T2)]),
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
            (WORKER, BTreeSet::from([HALL, ALTAR, SUPPLY, BARRACKS])),
            (HALL, BTreeSet::from([WORKER])),
            (ALTAR, BTreeSet::from([HERO])),
            (BARRACKS, BTreeSet::from([MELEE, RANGED])),
        ]))
}

fn input(defs: &FrozenDefinitions, tier: TownHallTier) -> BuildLoopInput {
    let owned = vec![(altar_id(), ALTAR), (barracks_id(), BARRACKS)];
    BuildLoopInput {
        census: rebuild_census(&owned, defs),
        budget: BuildBudget {
            gold: 1000,
            lumber: 1000,
            supply_used: 0,
            supply_cap: 100,
        },
        producers: owned,
        cells: Vec::new(),
        town_hall_tier: tier,
        research: Default::default(),
    }
}

fn view() -> TrainingView {
    TrainingView {
        heroes: vec![(hero_id(), HERO, 1)],
        altars: vec![(altar_id(), ALTAR)],
        barracks: vec![(barracks_id(), BARRACKS)],
        dead_heroes: vec![(dead_hero_id(), 2)],
        skill_points: BTreeMap::from([(hero_id(), 2)]),
        ..TrainingView::default()
    }
}

fn train_defs(commands: &[GameplayCommandKind]) -> Vec<(EntityId, DefId)> {
    commands
        .iter()
        .filter_map(|kind| match *kind {
            GameplayCommandKind::Train {
                producer, unit_def, ..
            } => Some((producer, unit_def)),
            _ => None,
        })
        .collect()
}

/// 稳定四段：英雄 / 近战 / 技能点 / 复活全落冻结真值；纯函数重复调用一致。
#[test]
fn four_segments_resolve_frozen_truth_in_stable_order() {
    let defs = truth_defs();
    let input = input(&defs, TownHallTier::T1);
    let view = view();
    assert_eq!(
        TRAINING_SEGMENTS,
        [
            TrainingSegment::Hero,
            TrainingSegment::Army,
            TrainingSegment::Skill,
            TrainingSegment::Revive
        ],
        "reason=four_stable_segments"
    );
    let commands = hero_training_commands(&defs, &input, &view, 1);
    assert_eq!(
        commands,
        hero_training_commands(&defs, &input, &view, 1),
        "reason=pure_function_is_deterministic"
    );
    assert_eq!(
        train_defs(&commands),
        vec![(altar_id(), HERO), (barracks_id(), MELEE)],
        "reason=hero_and_melee_from_frozen_truth"
    );
    let learned: Vec<DefId> = commands
        .iter()
        .filter_map(|kind| match *kind {
            GameplayCommandKind::LearnAbility { ability, .. } => Some(ability),
            _ => None,
        })
        .collect();
    assert_eq!(learned.len(), 2, "reason=two_skill_points");
    assert!(
        learned.iter().all(|ability| {
            defs.ability_system()
                .abilities
                .get(*ability)
                .is_some_and(|entry| entry.faction == FactionSlot::First)
        }),
        "reason=ability_ids_from_frozen_catalog"
    );
    assert!(
        learned.windows(2).all(|w| w[0] <= w[1]),
        "reason=stable_def_id_order"
    );
    assert!(
        commands.iter().any(|kind| match *kind {
            GameplayCommandKind::ReviveHero {
                hero,
                altar,
                altar_def,
            } => hero == dead_hero_id() && altar == altar_id() && altar_def == ALTAR,
            _ => false,
        }),
        "reason=revive_through_existing_command_surface"
    );
    assert!(
        train_defs(&commands)
            .iter()
            .all(|(_, def_id)| defs.units().contains_key(def_id)),
        "reason=train_targets_are_real_def_ids"
    );
}

/// tier 前置 / 未完工 / 买不起三类门控显式不产出，不静默降级。
#[test]
fn tier_construction_and_budget_gates_are_explicit() {
    let defs = truth_defs();
    let t2 = input(&defs, TownHallTier::T2);
    assert_eq!(
        train_defs(&hero_training_commands(&defs, &t2, &view(), 1)),
        vec![
            (altar_id(), HERO),
            (barracks_id(), MELEE),
            (barracks_id(), RANGED)
        ],
        "reason=tier2_unlocks_ranged"
    );
    let mut unfinished = view();
    unfinished.under_construction = BTreeSet::from([altar_id(), barracks_id()]);
    let blocked = hero_training_commands(&defs, &t2, &unfinished, 1);
    assert!(
        train_defs(&blocked).is_empty(),
        "reason=unfinished_building_rejects_train"
    );
    assert!(
        !blocked
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::ReviveHero { .. })),
        "reason=unfinished_altar_rejects_revive"
    );
    let mut poor = t2;
    poor.budget.gold = 0;
    let empty = hero_training_commands(&defs, &poor, &view(), 1);
    assert!(train_defs(&empty).is_empty(), "reason=cost_gate");
    assert!(
        !empty
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::ReviveHero { .. })),
        "reason=revive_cost_gate"
    );
}

/// 形态①反例元断言：合成 / 随机 `DefId` 与真值解析必不相同。
#[test]
fn shape_or_synthetic_def_ids_never_land_in_training_commands() {
    let defs = truth_defs();
    let keys: Vec<DefId> = defs.units().keys().copied().collect();
    let shape_def = keys[3];
    let synthetic = u32::MAX;
    let real = train_defs(&hero_training_commands(
        &defs,
        &input(&defs, TownHallTier::T1),
        &view(),
        1,
    ));
    assert_ne!(shape_def, HERO, "reason=rank_index_shape_is_non_trivial");
    assert!(
        !defs.units().contains_key(&synthetic),
        "reason=synthetic_id_not_registered"
    );
    assert!(
        real.iter()
            .all(|(_, def_id)| *def_id != shape_def && *def_id != synthetic),
        "reason=fixed_state_rejects_shape_and_synthetic_ids"
    );
    // 换族码后角色登记不匹配，真值解析 MUST 不发任何 `Train`。
    let foreign = hero_training_commands(&defs, &input(&defs, TownHallTier::T1), &view(), 4);
    assert!(
        train_defs(&foreign).is_empty(),
        "reason=race_is_from_frozen_roles"
    );
}

/// 伞 change 第 10 项 EI 实证根因复现：`supply_cap == 0`（开局导出表
/// `fmade` 全是占位、无提供人口真值）时旧人口门让英雄 / 步兵训练恒返回
/// `[]`；显式中性放行后祭坛必出英雄、兵营必出步兵，而注入真值使
/// `supply_cap > 0` 且不足时人口门恢复严格（ADR 0004 `[待核]` 缺口）。
#[test]
fn missing_cap_truth_no_longer_blocks_hero_and_army_training() {
    let defs = truth_defs();
    let mut no_cap = input(&defs, TownHallTier::T1);
    // EI 实跑 `budget=(..., ..., 0, 0)` 形态：无 `fmade` 真值注入。
    no_cap.budget.supply_cap = 0;
    let commands = hero_training_commands(&defs, &no_cap, &view(), 1);
    assert_eq!(
        train_defs(&commands),
        vec![(altar_id(), HERO), (barracks_id(), MELEE)],
        "reason=hero_and_melee_when_cap_truth_is_missing"
    );
    // 形态①反例元断言：撤掉中性放行的旧门把 0 当真实上限，在同一份
    // 冻结真值费用下必失败，正式态必通过（缺陷态定义换边、断言不弱化）。
    let hero_cost = unit_row_cost(&defs, HERO).expect("reason=hero_cost_truth");
    let defect_can_afford = |budget: &BuildBudget, row: &RowCost| {
        budget.gold >= row.gold.max(0)
            && budget.lumber >= row.lumber.max(0)
            && budget.supply_used.saturating_add(row.food_used.max(0)) <= budget.supply_cap
    };
    assert!(
        !defect_can_afford(&no_cap.budget, &hero_cost),
        "reason=legacy_gate_would_block_hero_training"
    );
    assert!(
        no_cap.budget.can_afford(&hero_cost),
        "reason=neutral_gate_admits_hero_training"
    );
    // 注入 `fmade` 真值使 `supply_cap > 0` 后严格检查：
    // `supply_used + food_used = 1 + 1 > 1` 时英雄 / 步兵训练必拒单。
    let mut strict = input(&defs, TownHallTier::T1);
    strict.budget.supply_used = 1;
    strict.budget.supply_cap = 1;
    assert!(
        !strict.budget.can_afford(&hero_cost),
        "reason=injected_cap_restores_strict_population_gate"
    );
    assert!(
        train_defs(&hero_training_commands(&defs, &strict, &view(), 1)).is_empty(),
        "reason=strict_cap_blocks_all_training"
    );
    assert_ne!(
        train_defs(&commands).len(),
        train_defs(&hero_training_commands(&defs, &strict, &view(), 1)).len(),
        "reason=neutral_and_strict_states_are_distinguishable"
    );
}
