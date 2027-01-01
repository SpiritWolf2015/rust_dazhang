//! `ai_build_array_rules` 同模块外置回归（守单文件代码预算）。
//!
//! 全部用合成原创整数夹具，零文件资产 / 零墙钟 / 零浮点；覆盖四族有序建造表、
//! census 按单位类型重建、整数帧周期、四分派落点、首个买不起行 halt 与
//! 形态①「按 rank 取模形状表 / 浮点秒周期」反例元断言（`CODEBUDDY.md §5`）。

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::{
    SYNTHETIC_REVIVE_CONSTANTS, TownHallConstants, UnitCostDef, UnitDef, UpgradeCostDef,
};

/// 合成定义 ID（非原版 rawcode / 非导出真值）。
const WORKER: DefId = 101;
const ALTAR: DefId = 102;
const SUPPLY: DefId = 103;
const BARRACKS: DefId = 104;
const HERO: DefId = 105;
const TOWN_HALL: DefId = 106;
const ARMY: DefId = 107;
const HALL_PRODUCER: DefId = 201;
const UPGRADE: DefId = 9001;

fn unit_def() -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 1 << 16,
        damage: 1,
        range_raw: 1 << 16,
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
    let ids = [
        WORKER,
        ALTAR,
        SUPPLY,
        BARRACKS,
        HERO,
        TOWN_HALL,
        ARMY,
        HALL_PRODUCER,
    ];
    ids.iter()
        .map(|&id| {
            let is_building = id != WORKER && id != HERO && id != ARMY;
            (id, role(slot, is_building, id == WORKER))
        })
        .collect()
}

/// 冻结定义层真值夹具：角色 / 祭坛 / 英雄 / 主城 / 造价 / 升级 / 生产选项 / tier。
fn truth_defs() -> FrozenDefinitions {
    let ids = [
        WORKER,
        ALTAR,
        SUPPLY,
        BARRACKS,
        HERO,
        TOWN_HALL,
        ARMY,
        HALL_PRODUCER,
    ];
    let units: Vec<(DefId, UnitDef)> = ids.iter().map(|&id| (id, unit_def())).collect();
    let roles = roles_for(FactionSlot::First);
    let costs: BTreeMap<DefId, UnitCostDef> = ids
        .iter()
        .map(|&id| {
            let cost = UnitCostDef {
                gold_cost: if id == WORKER { 10 } else { 1 },
                lumber_cost: 0,
                food_used: 0,
                food_made: if id == SUPPLY { 5 } else { 0 },
            };
            (id, cost)
        })
        .collect();
    let options = BTreeMap::from([
        (WORKER, BTreeSet::from([ALTAR, SUPPLY, BARRACKS, TOWN_HALL])),
        (ALTAR, BTreeSet::from([HERO])),
        (BARRACKS, BTreeSet::from([ARMY])),
        (HALL_PRODUCER, BTreeSet::from([WORKER])),
    ]);
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_hero_revive(
            SYNTHETIC_REVIVE_CONSTANTS,
            BTreeSet::from([ALTAR]),
            BTreeSet::from([HERO]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 7,
                tier2_lumber: 0,
                price_delta_gold: 1,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([TOWN_HALL]),
            // 伞 change 第 7 项：真值升级行必须登记进 tier 需求链，
            // 空链按显式拒单处理；T2 解锁项驱动主城逐级升级。
            BTreeMap::from([(UPGRADE, TownHallTier::T1), (ARMY, TownHallTier::T2)]),
        )
        .with_unit_costs(costs)
        .with_upgrade_costs(BTreeMap::from([(
            UPGRADE,
            UpgradeCostDef {
                gold_cost_base: 5,
                lumber_cost_base: 0,
                required_tier: None,
            },
        )]))
        .with_production_options(options)
}

/// 一次建造 pass 的只读输入夹具（高预算，稳定 `EntityId` / 格坐标序）。
fn input(defs: &FrozenDefinitions) -> BuildLoopInput {
    let owned = vec![
        (
            EntityId::new(1).expect("reason=positive_entity_id"),
            HALL_PRODUCER,
        ),
        (EntityId::new(2).expect("reason=positive_entity_id"), WORKER),
        (
            EntityId::new(3).expect("reason=positive_entity_id"),
            TOWN_HALL,
        ),
        (EntityId::new(4).expect("reason=positive_entity_id"), ALTAR),
    ];
    BuildLoopInput {
        census: rebuild_census(&owned, defs),
        budget: BuildBudget {
            gold: 1000,
            lumber: 1000,
            supply_used: 0,
            supply_cap: 100,
        },
        producers: owned.clone(),
        cells: vec![(2, 0), (0, 2), (-2, 0)],
        town_hall_tier: TownHallTier::T1,
        research: ResearchAdmission {
            town_halls: rebuild_census(&owned, defs).town_halls,
            ..ResearchAdmission::default()
        },
    }
}

/// 四族有序建造表：真实族码、行序、难度准入与未知族显式失败。
#[test]
fn four_race_rows_are_ordered_and_race_driven() {
    let last_rows: Vec<u8> = (1..=4)
        .map(|race| {
            build_array_rows(race, AiDifficulty::Insane)
                .last()
                .expect("reason=race_has_rows")
                .code
        })
        .collect();
    assert_eq!(
        last_rows,
        vec![4, 5, 6, 7],
        "reason=four_distinct_race_tables"
    );
    let defs = truth_defs();
    assert_eq!(
        census_race_code(&input(&defs).census, &defs),
        Some(1),
        "reason=race_from_frozen_roles"
    );
    assert!(
        build_array_rows(0, AiDifficulty::Insane).is_empty(),
        "reason=unknown_race_does_not_fall_back"
    );
    assert_eq!(
        build_array_rows(1, AiDifficulty::Newbie)
            .iter()
            .map(|row| row.code)
            .collect::<Vec<u8>>(),
        vec![1, 2],
        "reason=newbie_guard_keeps_prefix"
    );
    for race in 1..=4 {
        let rows = build_array_rows(race, AiDifficulty::Insane);
        assert_eq!(rows.len(), 4, "reason=four_rows_per_race race={race}");
        assert!(
            rows.windows(2).all(|w| w[0].code < w[1].code),
            "reason=declared_order race={race}"
        );
        assert_eq!(rows[0].code, 1, "reason=worker_first race={race}");
        assert_eq!(rows[1].code, 2, "reason=upgrade_second race={race}");
        assert_eq!(rows[2].code, 3, "reason=altar_third race={race}");
    }
    assert_eq!(
        build_array_rows(3, AiDifficulty::Insane)[3].route,
        ProduceRoute::Expand,
        "reason=elf_expansion_row"
    );
}

/// census 按 `DefId` / 角色重建，主城登记与真实族码同源。
#[test]
fn census_rebuilds_by_def_and_role() {
    let defs = truth_defs();
    let census = rebuild_census(
        &[
            (
                EntityId::new(1).expect("reason=positive_entity_id"),
                HALL_PRODUCER,
            ),
            (
                EntityId::new(2).expect("reason=positive_entity_id"),
                TOWN_HALL,
            ),
            (
                EntityId::new(3).expect("reason=positive_entity_id"),
                TOWN_HALL,
            ),
        ],
        &defs,
    );
    assert_eq!(census.count(TOWN_HALL), 2, "reason=count_by_def");
    assert_eq!(census.count(WORKER), 0, "reason=absent_def_is_zero");
    assert_eq!(census.town_halls.len(), 2, "reason=town_halls_registered");
    // 同族同建筑角色（主城与大厅生产者）共享同一角色码，故按角色计数为 3。
    assert_eq!(
        census.role_counts.get(&census_role_code(&defs, TOWN_HALL)),
        Some(&3),
        "reason=count_by_role"
    );
    assert_eq!(
        census_race_code(&census, &defs),
        Some(FactionSlot::First.code()),
        "reason=race_code_from_roles"
    );
    assert_eq!(
        census_race_code(&BuildCensus::default(), &defs),
        None,
        "reason=empty_census_has_no_race"
    );
}

/// 上游浮点秒周期 MUST 换算整数帧；「秒周期当帧用」的缺陷态元断言必判红。
#[test]
fn integer_frame_period_is_wallclock_free() {
    assert_eq!(SHAPED_LOGIC_FPS, 30, "reason=frozen_logic_fps");
    assert_eq!(build_period_frames(), 60, "reason=two_seconds_in_frames");
    assert_eq!(attack_period_frames(), 30, "reason=one_second_in_frames");
    let defect = |frame: u64| frame % SHAPED_BUILD_PERIOD_SECONDS == 0;
    for frame in 0..180u64 {
        assert_eq!(
            build_pass_due(frame),
            frame % build_period_frames() == 0,
            "reason=integer_frame_clock frame={frame}"
        );
    }
    assert!(
        !build_pass_due(2) && defect(2),
        "reason=float_second_period_defect_is_non_trivial"
    );
    assert!(
        build_pass_due(0) && build_pass_due(60) && !build_pass_due(61),
        "reason=frame_boundaries"
    );
}

/// `setProduce` 四分派落点与冻结真值一致，且不是 rank 取模形状表分派。
#[test]
fn four_way_dispatch_lands_on_frozen_truth() {
    let defs = truth_defs();
    let mut routes = BTreeSet::new();
    let mut kinds = Vec::new();
    for (index, race) in (1..=4).enumerate() {
        // 族码由冻结角色登记派生，故四族夹具各自注入本席位真值。
        let race_defs = defs
            .clone()
            .with_faction_unit_roles(roles_for(FactionSlot::ALL[index]));
        let base = input(&race_defs);
        assert_eq!(
            census_race_code(&base.census, &race_defs),
            Some(race),
            "reason=race_matches_frozen_roles race={race}"
        );
        let outcome = run_build_loop(&race_defs, race, AiDifficulty::Insane, &base);
        assert_eq!(
            outcome,
            run_build_loop(&race_defs, race, AiDifficulty::Insane, &base),
            "reason=pure_function_is_deterministic"
        );
        for row in build_array_rows(race, AiDifficulty::Insane) {
            routes.insert(row.route.code());
        }
        kinds.extend(outcome.commands);
    }
    assert_eq!(routes.len(), 4, "reason=four_routes_covered");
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
    let placed: BTreeSet<DefId> = kinds
        .iter()
        .filter_map(|kind| match kind {
            GameplayCommandKind::Build { unit_def, .. } => Some(*unit_def),
            _ => None,
        })
        .collect();
    assert!(
        placed.contains(&SUPPLY) && placed.contains(&BARRACKS),
        "reason=place_route_lands_on_frozen_truth"
    );
    assert!(
        kinds.iter().any(|kind| matches!(kind, GameplayCommandKind::UpgradeTownHall { target_tier, .. } if *target_tier == TownHallTier::T2)),
        "reason=expand_route"
    );
    // 形态①反例：按 rank 取模从全部 `defs.units()` 键挑 `DefId` 会挑到
    // WORKER，而冻结真值解析出的祭坛 / 人口 / 兵营行都不是 WORKER。
    let shape_keys: Vec<DefId> = defs.units().keys().copied().collect();
    let shape_def = |rank: u8| shape_keys[usize::from(rank.saturating_sub(1)) % shape_keys.len()];
    let place_row = *build_array_rows(1, AiDifficulty::Insane)
        .iter()
        .find(|row| row.route == ProduceRoute::Place)
        .expect("reason=place_row_exists");
    let truth_def = resolve_row_target(&defs, place_row, 1).expect("reason=truth_resolved");
    assert_eq!(truth_def, ALTAR, "reason=altar_from_category_table");
    assert_ne!(
        shape_def(place_row.rank),
        truth_def,
        "reason=rank_modulo_defect_must_differ"
    );
}

/// 真正的「买不起」行（非升级行）仍 halt 该 pass，与升级行 Skip 严格区分。
#[test]
fn unaffordable_unit_row_still_halts_the_pass() {
    let defs = truth_defs();
    let mut poor = input(&defs);
    poor.budget.gold = 0;
    poor.census.counts.remove(&WORKER);
    let outcome = run_build_loop(&defs, 1, AiDifficulty::Insane, &poor);
    assert_eq!(
        outcome.halted_at,
        Some(1),
        "reason=halt_at_first_unaffordable_row"
    );
    assert!(outcome.consumed.is_empty(), "reason=no_later_row_consumed");
    assert!(outcome.commands.is_empty(), "reason=no_later_row_commands");
}

/// 首个买不起的行 halt 该 pass，后续行 MUST NOT 被越过消费。
#[test]
fn first_unaffordable_row_halts_the_pass() {
    let defs = truth_defs();
    let full = input(&defs);
    let mut poor = full.clone();
    poor.budget.gold = 12;
    // 让农民行真正消费一次预算（census 未满足），复现「首个买不起行 halt」。
    poor.census.counts.remove(&WORKER);
    let outcome = run_build_loop(&defs, 1, AiDifficulty::Insane, &poor);
    // B1 修复：升级行「当前无合格研发」（费用 5 > 剩余 2）只跳过本行，
    // MUST NOT 永久 halt；后续祭坛 / 人口 / 主城行仍可达。真正的预算
    // halt 仍由后续买不起 / 缺生产者的行承担。
    assert_eq!(
        &outcome.consumed[..2],
        &[1, 2],
        "reason=upgrade_row_skipped"
    );
    assert_ne!(outcome.halted_at, Some(2), "reason=upgrade_row_no_halt");
    assert!(
        outcome.consumed.len() > 2,
        "reason=later_rows_still_reachable"
    );
    assert!(
        !outcome
            .commands
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Research { .. })),
        "reason=no_unaffordable_research_command"
    );
    assert!(outcome.gold_left < 12, "reason=running_budget_decremented");
    let rich = run_build_loop(&defs, 1, AiDifficulty::Insane, &full);
    assert!(
        rich.consumed.len() >= 4 && rich.commands.len() >= 2,
        "reason=halt_defect_would_be_non_trivial"
    );
    assert_ne!(
        rich.gold_left, outcome.gold_left,
        "reason=budget_tracks_consumption"
    );
    // census 已满足的行不产出命令、也不占预算。
    let mut satisfied = full.clone();
    satisfied.census.counts.insert(WORKER, 1);
    let satisfied_outcome = run_build_loop(&defs, 1, AiDifficulty::Insane, &satisfied);
    assert_eq!(
        satisfied_outcome.consumed[0], 1,
        "reason=met_row_still_consumed"
    );
    assert!(
        !satisfied_outcome
            .commands
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Train { unit_def, .. } if *unit_def == WORKER)),
        "reason=met_row_no_command"
    );
}
