//! HUD 批次 D 回归（change `p20-fnv-melee-rewrite`）：
//! 4.1 FNV 单路径命令卡目录注入 + 选中面板 / 生产队列 / `entity_defs`
//! 命中当前对局 `FrozenDefinitions`，以及 `CODEBUDDY.md §5` 形态①反向验证
//! （「HUD 派生表残留合成段 DefId」缺陷态必失败）。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由 FNV-1a 32
//! 散列生成。A 组 `collect` 未注入目录时行为逐字节不变，注入后 12 格目标
//! 全部命中对局定义。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    DefId, EntityView, FactionSlot, FactionUnitRole, FrozenDefinitions, MatchConfig, RtsMatch,
    SCALE, SimFixed, Snapshot, StaticWorld, UnitDef, WorldView,
};

use super::{HudModel, HudQueueItem, derive_command_card};
use crate::input::ScreenMapper;
use crate::melee::EntityKind;
use crate::melee::command_card::CommandCatalog;
use crate::melee::command_card_targets::CommandCardTargets;
use crate::melee::defs::Race;

/// 与 `w3_app::definition_id` 同算法的 FNV-1a 32（测试内自足）。
fn fnv(key: &str) -> DefId {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in key.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// 可移动战斗单位（`speed_raw > 0`，分类登记命中，R1.4 / D5）。
fn movable_unit(speed: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: speed,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

/// 建筑 / 资源点（`speed_raw == 0`，MUST NOT 成为训练格可移动目标，R1.4）。
fn immovable_unit() -> UnitDef {
    UnitDef {
        hp: 500,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 0,
    }
}

/// 选中容器实体（Worker / Combat）、建筑实体（Producer）。
const UNIT_A: u64 = 1;
const UNIT_B: u64 = 2;
const HALL: u64 = 3;

struct FnvHudFixture {
    defs: FrozenDefinitions,
    movable: Vec<DefId>,
    view: WorldView,
    mapper: ScreenMapper,
    snapshot: Snapshot,
    selection: BTreeSet<u64>,
    entity_defs: BTreeMap<u64, DefId>,
    catalog: CommandCatalog,
}

/// 12 个 FNV 单位键：排序后最小 5 个为建筑、其余 7 个为可移动单位。
/// 注入一条 `is_worker` 角色，使 FNV 目录能派生 Worker 卡。
fn fnv_fixture() -> FnvHudFixture {
    let mut keys: Vec<DefId> = (0..12)
        .map(|index| fnv(&format!("fnv.hud.unit.{index}")))
        .collect();
    keys.sort_unstable();
    keys.dedup();
    assert!(
        keys.len() >= 9,
        "reason=fixture_needs_nine_distinct_unit_keys"
    );
    let buildings: Vec<DefId> = keys[..5].to_vec();
    let movable: Vec<DefId> = keys[5..].to_vec();
    let mut units: Vec<(DefId, UnitDef)> = buildings
        .iter()
        .map(|&def_id| (def_id, immovable_unit()))
        .collect();
    units.extend(
        movable
            .iter()
            .enumerate()
            .map(|(index, &def_id)| (def_id, movable_unit(3 + index as i64))),
    );
    let worker = movable[0];
    let mut roles = BTreeMap::new();
    roles.insert(
        worker,
        FactionUnitRole {
            slot: FactionSlot::ALL[0],
            is_building: false,
            requires_blight: false,
            uprootable: false,
            is_worker: true,
            is_undead: false,
        },
    );
    let defs = FrozenDefinitions::new(units, Vec::new(), Vec::new(), Vec::new())
        .expect("hud tests: reason=fnv_definitions_valid")
        .with_faction_unit_roles(roles);

    let view = WorldView {
        tick: 4,
        rng: 0,
        entities: vec![
            EntityView {
                id: UNIT_A,
                x: 0,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: 1,
                alive: true,
                has_target: false,
            },
            EntityView {
                id: UNIT_B,
                x: 10 * SCALE,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: 1,
                alive: true,
                has_target: false,
            },
            EntityView {
                id: HALL,
                x: -10 * SCALE,
                y: 0,
                facing: 0,
                speed: 0,
                hp: 120,
                owner: 1,
                alive: true,
                has_target: false,
            },
        ],
    };
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0);
    // 由真实 `RtsMatch` 取得 owned 空快照，避免手写伪造 `Snapshot`。
    let world = StaticWorld::open_world(
        16,
        16,
        SimFixed::from_int(8).expect("hud tests: reason=world_fixed_failed"),
    );
    let snapshot = RtsMatch::create_with_world(
        MatchConfig {
            seed: 0xFEE,
            logic_fps: 30,
            content_hash: 0xC0_FF_EE,
        },
        world,
    )
    .capture_snapshot();
    let mut selection = BTreeSet::new();
    selection.insert(UNIT_A);
    let entity_defs: BTreeMap<u64, DefId> =
        [(UNIT_A, worker), (UNIT_B, movable[1]), (HALL, buildings[0])]
            .into_iter()
            .collect();
    let catalog =
        CommandCatalog::from_definitions(&defs).expect("hud tests: reason=fnv_catalog_ok");
    FnvHudFixture {
        defs,
        movable,
        view,
        mapper,
        snapshot,
        selection,
        entity_defs,
        catalog,
    }
}

/// 走真实 `HudModel::collect` + 装配层 builder 派生；`catalog=None` 即 A 组
/// 未注入入口（按本地族回落 A 组夹具目录）。
fn collect_hud(fx: &FnvHudFixture, catalog: Option<CommandCatalog>) -> HudModel {
    let mut kinds = BTreeMap::new();
    kinds.insert(UNIT_A, EntityKind::Peasant);
    kinds.insert(UNIT_B, EntityKind::Barracks);
    kinds.insert(HALL, EntityKind::TownHall);
    let mut model = HudModel::collect(&fx.view, &fx.snapshot, &fx.selection, &[], &fx.mapper, 1)
        .with_entity_defs(fx.entity_defs.clone())
        .with_kinds(kinds);
    if let Some(catalog) = catalog {
        model = model.with_catalog(catalog);
    }
    model
}

/// 判据：注入目录的 12 格训练 / 建造目标全部命中当前对局 `units()`。
fn hud_card_targets_hit(model: &HudModel, defs: &FrozenDefinitions) -> bool {
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    match &model.catalog {
        Some(catalog) => {
            let trained = catalog.trained_def_ids();
            !trained.is_empty() && trained.iter().all(|def_id| unit_keys.contains(def_id))
        }
        None => false,
    }
}

/// 判据：`entity_defs` 关联 / 主选择面板 / 生产队列条目类型命中对局定义。
fn hud_selection_and_queue_hit(model: &HudModel, defs: &FrozenDefinitions) -> bool {
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let entity_defs_hit = !model.entity_defs.is_empty()
        && model
            .entity_defs
            .values()
            .all(|def_id| unit_keys.contains(def_id));
    let queue_hit = model
        .queue
        .iter()
        .all(|item| unit_keys.contains(&item.unit_def));
    let panel_hit = model.selection_panel.as_ref().is_some_and(|panel| {
        model
            .entity_defs
            .get(&panel.id)
            .is_some_and(|def_id| unit_keys.contains(def_id))
    });
    entity_defs_hit && queue_hit && panel_hit
}

/// 4.1 正向：注入 FNV 目录后 12 格目标全部命中当前对局定义。
#[test]
fn fnv_hud_command_card_targets_hit_definitions() {
    let fx = fnv_fixture();
    let model = collect_hud(&fx, Some(fx.catalog.clone()));
    assert!(model.catalog.is_some(), "reason=fnv_catalog_injected");
    let unit_keys: BTreeSet<DefId> = fx.defs.units().keys().copied().collect();
    let trained = model.catalog.as_ref().unwrap().trained_def_ids();
    assert!(!trained.is_empty(), "reason=twelve_slots_have_targets");
    assert!(
        trained.iter().all(|def_id| unit_keys.contains(def_id)),
        "reason=all_targets_hit_definitions"
    );
    assert!(model.command_card.is_some(), "reason=selection_is_nonempty");
    assert!(hud_card_targets_hit(&model, &fx.defs));
}

/// 4.1 正向：选中面板 / `entity_defs` 关联 / 生产队列条目命中对局定义。
#[test]
fn fnv_hud_selection_and_queue_hit_definitions() {
    let fx = fnv_fixture();
    let mut model = collect_hud(&fx, Some(fx.catalog.clone()));
    // 空快照无生产队列；显式注入一条命中定义的队列项，使判据覆盖队列。
    model.queue.push(HudQueueItem {
        unit_def: fx.movable[0],
        remaining_frames: 5,
    });
    assert!(
        model.selection_panel.is_some(),
        "reason=selection_panel_derived"
    );
    assert!(hud_selection_and_queue_hit(&model, &fx.defs));
}

/// 4.1 确定性：同一 fixture / 同一目录两次派生 HUD 模型逐字节相等。
#[test]
fn fnv_hud_two_instances_are_identical() {
    let fx = fnv_fixture();
    let a = collect_hud(&fx, Some(fx.catalog.clone()));
    let b = collect_hud(&fx, Some(fx.catalog.clone()));
    assert_eq!(a, b, "reason=fnv_hud_deterministic");
}

/// 4.1 A 组零退化：未注入目录时 `catalog=None`、命令卡按本地族回落 A 组
/// 夹具目录；注入 FNV 目录后命令卡改为命中对局定义的另一套目标。
#[test]
fn fnv_hud_without_catalog_keeps_a_fixture_behavior() {
    let fx = fnv_fixture();
    let plain = collect_hud(&fx, None);
    assert!(plain.catalog.is_none(), "reason=a_fixture_catalog_is_none");
    let expected = derive_command_card(
        &plain.units,
        &plain.entity_defs,
        plain.active_card,
        &CommandCatalog::standard(),
    );
    assert_eq!(
        plain.command_card, expected,
        "reason=a_fixture_catalog_fallback"
    );
    let injected = collect_hud(&fx, Some(fx.catalog.clone()));
    assert_ne!(
        plain.command_card, injected.command_card,
        "reason=injection_changes_card_targets"
    );
}

/// 4.3 形态①反向验证（命令卡目录残留合成段 DefId）：
/// 缺陷态把 9 类格位目标换回 `1 / 101 / 102 / 110 / 8101…` 合成整数段常量，
/// 经真实 `CommandCardTargets::race_table()` → `for_race_with_targets` 生产
/// 路径注入 HUD，判据必失败；正式 FNV 目录通过。元断言证明判据非恒真。
#[test]
fn reverse_validation_hud_card_synthetic_targets_miss_definitions() {
    let fx = fnv_fixture();
    let formal = collect_hud(&fx, Some(fx.catalog.clone()));
    assert!(
        hud_card_targets_hit(&formal, &fx.defs),
        "reason=formal_passes"
    );

    let synthetic: [DefId; 9] = [1, 101, 102, 110, 8101, 104, 108, 109, 103];
    let degenerate = CommandCardTargets {
        train: synthetic,
        def_kinds: BTreeMap::new(),
    };
    let broken_catalog =
        CommandCatalog::for_race_with_targets(Race::Human, degenerate.race_table());
    let broken = collect_hud(&fx, Some(broken_catalog));
    assert!(
        !hud_card_targets_hit(&broken, &fx.defs),
        "reason=defect_state_fails"
    );

    // 元断言：缺陷态目录确实含不命中当前对局定义的合成段键。
    let unit_keys: BTreeSet<DefId> = fx.defs.units().keys().copied().collect();
    let broken_trained = broken.catalog.as_ref().unwrap().trained_def_ids();
    assert!(!broken_trained.is_empty(), "reason=defect_has_targets");
    assert!(
        broken_trained
            .iter()
            .any(|def_id| !unit_keys.contains(def_id)),
        "reason=meta_defect_has_foreign_keys"
    );
}

/// 4.3 形态①反向验证（生产队列条目残留合成段 DefId）：
/// 缺陷态把队列项 `unit_def` 换成合成段 `8101`，判据必失败；正式队列项
/// 命中对局定义则通过。元断言证明 `8101` 不在定义集合、正式项在集合内。
#[test]
fn reverse_validation_hud_queue_synthetic_def_miss_definitions() {
    let fx = fnv_fixture();
    let mut formal = collect_hud(&fx, Some(fx.catalog.clone()));
    formal.queue.push(HudQueueItem {
        unit_def: fx.movable[0],
        remaining_frames: 5,
    });
    assert!(
        hud_selection_and_queue_hit(&formal, &fx.defs),
        "reason=formal_passes"
    );

    let mut broken = collect_hud(&fx, Some(fx.catalog.clone()));
    broken.queue.push(HudQueueItem {
        unit_def: 8101,
        remaining_frames: 5,
    });
    assert!(
        !hud_selection_and_queue_hit(&broken, &fx.defs),
        "reason=defect_state_fails"
    );

    let unit_keys: BTreeSet<DefId> = fx.defs.units().keys().copied().collect();
    assert!(
        !unit_keys.contains(&8101),
        "reason=synthetic_def_not_in_defs"
    );
    assert!(
        unit_keys.contains(&fx.movable[0]),
        "reason=formal_queue_item_hits"
    );
}
