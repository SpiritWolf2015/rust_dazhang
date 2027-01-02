//! `behavior_evidence` 的外置回归（配 `#[path]` 同模块，继续访问私有项）。
//!
//! 全部夹具都经真实 `RtsMatch::create_with_definitions` / `capture_snapshot()`
//! 构造 owned 只读快照拷贝，再只改这份拷贝的 `pub` 字段合成四类权威状态
//! 变化；不建旁路模拟、不反写 `RtsMatch`、不新增权威状态字段。

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use w3_core::{
    BuildingPlacement, CaptainGroup, EntityId, FactionSlot, FactionUnitRole, LumberWorker,
    MatchConfig, OrderRecord, PositionRecord, ReviveConstants, RtsMatch, SNAPSHOT_VERSION,
    StaticWorld, TownHallConstants, UnitDef, UnitGameplayState,
};

/// 合成夹具的基准定义编号（仅测试夹具使用；观察层不硬编码任何 `DefId`）。
const BASE: DefId = 101;

/// `definitions(offset)` 产出的一组定义编号，`offset` 用于验证分类不依赖数值。
#[derive(Clone, Copy, Debug)]
struct Ids {
    altar: DefId,
    barracks: DefId,
    hero: DefId,
    footman: DefId,
    ranged: DefId,
    hall: DefId,
    worker: DefId,
    tree: DefId,
}

fn ids(offset: DefId) -> Ids {
    Ids {
        altar: offset + BASE,
        barracks: offset + BASE + 1,
        hero: offset + BASE + 2,
        footman: offset + BASE + 3,
        ranged: offset + BASE + 4,
        hall: offset + BASE + 5,
        worker: offset + BASE + 6,
        tree: offset + BASE + 7,
    }
}

/// 冻结定义夹具的降级底座：只有单位定义 / 造价列同级的角色表。
/// 对应本机导出表尚无祭坛类别 / 训练清单列时的显式空表降级态。
fn base_definitions(offset: DefId) -> (FrozenDefinitions, Ids) {
    let id = ids(offset);
    let mut units = BTreeMap::new();
    for def_id in [
        id.altar,
        id.barracks,
        id.hero,
        id.footman,
        id.ranged,
        id.hall,
        id.worker,
        id.tree,
    ] {
        // 近战 / 远程只由冻结 `range_raw` 与 `SCALE` 的整数比较区分。
        let range_raw = if def_id == id.ranged {
            SCALE.saturating_mul(2)
        } else {
            SCALE
        };
        units.insert(
            def_id,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: SCALE,
                damage: 10,
                range_raw,
                supply: 1,
                train_frames: 30,
            },
        );
    }
    let role = |is_building: bool, is_worker: bool| FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker,
        is_undead: false,
    };
    let roles = BTreeMap::from([
        (id.altar, role(true, false)),
        (id.barracks, role(true, false)),
        (id.hero, role(false, false)),
        (id.footman, role(false, false)),
        (id.ranged, role(false, false)),
        (id.hall, role(true, false)),
        (id.worker, role(false, true)),
        (id.tree, role(true, false)),
    ]);
    let defs = FrozenDefinitions::new(units.into_iter().collect(), vec![], vec![], vec![])
        .expect("synthetic definitions are always valid")
        .with_faction_unit_roles(roles);
    (defs, id)
}

/// 真值注入态：在降级底座上追加类别表 / 主城表 / 生产者表。
fn definitions(offset: DefId) -> (FrozenDefinitions, Ids) {
    let (defs, id) = base_definitions(offset);
    let options = BTreeMap::from([
        (id.altar, BTreeSet::from([id.hero])),
        (
            id.barracks,
            BTreeSet::from([id.hero, id.footman, id.ranged]),
        ),
        (id.hall, BTreeSet::from([id.worker])),
    ]);
    let defs = defs
        .with_hero_revive(
            ReviveConstants::default(),
            BTreeSet::from([id.altar]),
            BTreeSet::from([id.hero]),
        )
        .with_town_hall_upgrade(
            TownHallConstants::default(),
            BTreeSet::from([id.hall]),
            BTreeMap::new(),
        )
        .with_production_options(options);
    (defs, id)
}

/// 真实内核 + 冻结定义装配，取一份 owned 只读快照拷贝作基线。
fn baseline(offset: DefId) -> (RtsMatch, Snapshot, FrozenDefinitions, Ids) {
    let (defs, id) = definitions(offset);
    baseline_with(defs, id)
}

/// 用给定冻结定义装配内核并取基线快照（供降级态夹具复用）。
fn baseline_with(defs: FrozenDefinitions, id: Ids) -> (RtsMatch, Snapshot, FrozenDefinitions, Ids) {
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), defs.clone());
    let snapshot = sim.capture_snapshot();
    (sim, snapshot, defs, id)
}

/// 构造一条只读实体投影；全部字段与 `PositionRecord` 定义一一对应。
fn position(entity: u64, def_id: DefId, owner: u8) -> PositionRecord {
    PositionRecord {
        entity,
        def_id,
        x: 0,
        y: 0,
        facing: 0,
        speed: SCALE,
        hp: 100,
        max_hp: 100,
        owner,
        attack_damage: 10,
        attack_range: SCALE,
        turn_rate: 0,
        alive: true,
        order: OrderRecord::Idle,
        pending: Vec::new(),
        goal: None,
        path: Vec::new(),
        path_index: 0,
        blocked_frames: 0,
        group: 0,
        gameplay: UnitGameplayState::default(),
    }
}

/// 施工占位阶段：上一帧 `active` 自带 `unit_def` / `owner`，供完工解析。
fn placing_snapshot(base: &Snapshot, id: Ids) -> Snapshot {
    let mut snapshot = base.clone();
    let worker = EntityId::new(16).expect("non-zero worker id");
    snapshot.gameplay.building_placements.active.insert(
        (4, 4),
        BuildingPlacement {
            unit_def: id.altar,
            worker,
            owner: 1,
            cell_x: 4,
            cell_y: 4,
            remaining_frames: 10,
        },
    );
    snapshot.gameplay.building_placements.active.insert(
        (6, 4),
        BuildingPlacement {
            unit_def: id.barracks,
            worker,
            owner: 1,
            cell_x: 6,
            cell_y: 6,
            remaining_frames: 12,
        },
    );
    snapshot
}

/// 四类权威状态同时变化的合成只读视图（只改 owned 拷贝，不碰 `RtsMatch`）。
fn changed_snapshot(base: &Snapshot, id: Ids, frame: u64) -> Snapshot {
    let mut snapshot = base.clone();
    snapshot.tick = frame;
    snapshot
        .gameplay
        .building_placements
        .occupied_cells
        .insert((4, 4));
    snapshot
        .gameplay
        .building_placements
        .occupied_cells
        .insert((6, 4));
    for (entity, def_id) in [
        (11, id.altar),
        (12, id.barracks),
        (13, id.hero),
        (14, id.footman),
        (15, id.ranged),
        (16, id.worker),
        (20, id.tree),
    ] {
        snapshot.positions.push(position(entity, def_id, 1));
    }
    snapshot.gameplay.lumber_harvest.workers.insert(
        EntityId::new(16).expect("non-zero worker id"),
        LumberWorker {
            tree: EntityId::new(20).expect("non-zero tree id"),
            carried_lumber: 0,
            remaining_frames: 20,
            phase: LumberPhase::ToTree,
            dropoff: EntityId::NONE,
            carried_gold: 0,
            is_gold: false,
        },
    );
    let mut group = CaptainGroup::new(1, 0, 0);
    group.phase = CaptainPhase::Attack;
    group.target = EntityId::new(15);
    group.ladder_step = 3;
    group
        .members
        .insert(EntityId::new(14).expect("non-zero member id"));
    group.waves = 1;
    snapshot.gameplay.captains.groups.insert(1, group);
    snapshot
}

/// 四类事件都能从合成只读视图派生，`kind` 四值与 `category` 分类稳定。
#[test]
fn four_kinds_derive_from_authoritative_snapshot() {
    let (_sim, base, _defs, id) = baseline(0);
    let mut observer = BehaviorEvidence::new();
    assert!(observer.observe(&base).is_empty());
    assert!(observer.observe(&placing_snapshot(&base, id)).is_empty());
    let events = observer.observe(&changed_snapshot(&base, id, 420));
    // 2 处完工占地 + 4 个新非建筑实体 + 1 个采木工人 + 1 次 captain 出动。
    assert_eq!(events.len(), 8, "events={events:?}");
    let kinds: BTreeSet<&str> = events.iter().map(BehaviorEvent::kind).collect();
    assert_eq!(kinds, KINDS.iter().copied().collect());

    assert!(
        events
            .iter()
            .all(|event| event.frame() == 420 && event.player() == 1)
    );
    assert!(events.contains(&BehaviorEvent::BuildingComplete {
        frame: 420,
        player: 1,
        unit_def: id.altar,
        category: BuildingCategory::Altar,
    }));
    assert!(events.contains(&BehaviorEvent::BuildingComplete {
        frame: 420,
        player: 1,
        unit_def: id.barracks,
        category: BuildingCategory::Barracks,
    }));
    assert!(events.contains(&BehaviorEvent::UnitTrained {
        frame: 420,
        player: 1,
        unit_def: id.hero,
        category: UnitCategory::Hero,
    }));
    assert!(events.contains(&BehaviorEvent::UnitTrained {
        frame: 420,
        player: 1,
        unit_def: id.footman,
        category: UnitCategory::Melee,
    }));
    // 远程兵 / 工人未命中冻结分类时显式 `unclassified`，不静默丢弃事件。
    assert!(events.contains(&BehaviorEvent::UnitTrained {
        frame: 420,
        player: 1,
        unit_def: id.ranged,
        category: UnitCategory::Unclassified,
    }));
    assert!(events.contains(&BehaviorEvent::LumberWorker {
        frame: 420,
        player: 1,
        worker: 16,
        tree: 20,
        phase: LumberPhase::ToTree,
    }));
    assert!(events.contains(&BehaviorEvent::ArmyAttack {
        frame: 420,
        player: 1,
        group: 1,
        target: Some(15),
        ladder_step: 3,
        members: 1,
        waves: 1,
    }));
    for event in &events {
        let line = event.log_line();
        assert!(line.starts_with(EVIDENCE_LOG_PREFIX));
        assert!(line.contains(&format!("kind={}", event.kind())));
        assert!(line.contains("frame=420"));
        assert!(line.contains("player=1"));
    }
    let categories: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            BehaviorEvent::BuildingComplete { category, .. } => Some(category.as_str()),
            BehaviorEvent::UnitTrained { category, .. } => Some(category.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        categories,
        [
            "altar",
            "barracks",
            "hero",
            "melee",
            "unclassified",
            "unclassified",
        ]
    );
}

/// 状态不变不重复输出；相位变化只新增对应一类事件。
#[test]
fn unchanged_state_emits_no_duplicate() {
    let (_sim, base, _defs, id) = baseline(0);
    let mut observer = BehaviorEvidence::new();
    assert!(observer.observe(&base).is_empty());
    assert!(observer.observe(&placing_snapshot(&base, id)).is_empty());
    let changed = changed_snapshot(&base, id, 100);
    assert_eq!(observer.observe(&changed).len(), 8);
    assert!(
        observer.observe(&changed).is_empty(),
        "same state must be quiet"
    );
    let mut next_frame = changed.clone();
    next_frame.tick += 1;
    assert!(
        observer.observe(&next_frame).is_empty(),
        "render frame tick alone must be quiet"
    );
    assert_eq!(observer.reported_cells(), 2);

    let mut returning = changed.clone();
    returning.tick += 2;
    returning
        .gameplay
        .lumber_harvest
        .workers
        .get_mut(&EntityId::new(16).expect("non-zero worker id"))
        .expect("fixture worker")
        .phase = LumberPhase::Returning;
    let events = observer.observe(&returning);
    assert_eq!(events.len(), 1, "events={events:?}");
    assert_eq!(events[0].kind(), "lumber_worker");
    assert!(events[0].log_line().contains("phase=returning"));
    assert!(observer.observe(&returning).is_empty());
}

/// 观察层不反写权威状态：前后 `compute_state_hash()` 与快照拷贝一致。
#[test]
fn observation_does_not_write_authority() {
    let (sim, base, _defs, id) = baseline(0);
    let hash_before = sim.compute_state_hash();
    let snapshot_before = base.clone();
    let mut observer = BehaviorEvidence::new();
    observer.observe(&base);
    observer.observe(&placing_snapshot(&base, id));
    observer.observe(&changed_snapshot(&base, id, 900));
    assert_eq!(sim.compute_state_hash(), hash_before);
    assert_eq!(base, snapshot_before, "snapshot copy must stay read-only");
    assert_eq!(sim.capture_snapshot(), snapshot_before);
    assert_eq!(snapshot_before.version, SNAPSHOT_VERSION);
    assert_eq!(sim.read_view().tick, snapshot_before.tick);
}

/// 分类由冻结定义表 / 四族建造表语义决定，不依赖 `DefId` 数值白名单。
#[test]
fn classification_is_definition_driven() {
    let (defs, id) = definitions(0);
    assert_eq!(
        building_category(&defs, id.altar),
        Some(BuildingCategory::Altar)
    );
    assert_eq!(
        building_category(&defs, id.barracks),
        Some(BuildingCategory::Barracks)
    );
    assert_eq!(building_category(&defs, id.hall), None);
    assert_eq!(building_category(&defs, id.tree), None);
    assert_eq!(unit_category(&defs, id.hero), Some(UnitCategory::Hero));
    assert_eq!(unit_category(&defs, id.footman), Some(UnitCategory::Melee));
    assert_eq!(unit_category(&defs, id.ranged), None);
    assert_eq!(unit_category(&defs, id.worker), None);
    assert_eq!(unit_category(&defs, id.hall), None);

    // 缺陷态反向验证：空定义表不得凭数值 / 名字判出任何分类。
    let empty = FrozenDefinitions::empty();
    assert_eq!(building_category(&empty, id.altar), None);
    assert_eq!(building_category(&empty, id.barracks), None);
    assert_eq!(unit_category(&empty, id.hero), None);
    assert_eq!(unit_category(&empty, id.footman), None);

    // 换一组完全不同的 `DefId` 数值，只要类别 / 角色 / 生产者登记相同，
    // 四类语义保持不变（证明不是数值白名单分派）。
    let (shifted, shifted_ids) = definitions(1000);
    assert_eq!(
        building_category(&shifted, shifted_ids.altar),
        Some(BuildingCategory::Altar)
    );
    assert_eq!(
        building_category(&shifted, shifted_ids.barracks),
        Some(BuildingCategory::Barracks)
    );
    assert_eq!(
        unit_category(&shifted, shifted_ids.hero),
        Some(UnitCategory::Hero)
    );
    assert_eq!(
        unit_category(&shifted, shifted_ids.footman),
        Some(UnitCategory::Melee)
    );
    assert_eq!(unit_category(&shifted, shifted_ids.ranged), None);
}

/// 回落到只读实体投影的完工路径也能派生建筑完工事件。
#[test]
fn completed_cells_fall_back_to_entity_projection() {
    let (_sim, base, _defs, id) = baseline(0);
    let mut observer = BehaviorEvidence::new();
    assert!(observer.observe(&base).is_empty());
    let mut changed = changed_snapshot(&base, id, 30);
    // 只保留祭坛完工格与实体，去掉 `previous_active` 摘要路径。
    changed.gameplay.building_placements.occupied_cells = BTreeSet::from([(4, 4)]);
    changed.positions = vec![position(11, id.altar, 1), position(12, id.barracks, 1)];
    changed.gameplay.lumber_harvest.workers.clear();
    changed.gameplay.captains.groups.clear();
    let events = observer.observe(&changed);
    let buildings: Vec<&BehaviorEvent> = events
        .iter()
        .filter(|event| event.kind() == "building_complete")
        .collect();
    assert_eq!(buildings.len(), 1, "events={events:?}");
    assert!(buildings[0].log_line().contains("category=altar"));
}

/// 冻结类别表 / 生产者表缺列的降级态下四类事件仍由权威状态派生，
/// `category` 显式 `unclassified`（不伪造分类、不静默降级）。
#[test]
fn degraded_truth_tables_still_report_four_kinds() {
    let (defs, id) = base_definitions(0);
    assert_eq!(building_category(&defs, id.altar), None);
    assert_eq!(unit_category(&defs, id.hero), None);
    let (_sim, base, _injected, ids) = baseline_with(defs, id);
    let mut observer = BehaviorEvidence::new();
    assert!(observer.observe(&base).is_empty());
    assert!(observer.observe(&placing_snapshot(&base, ids)).is_empty());
    let events = observer.observe(&changed_snapshot(&base, ids, 77));
    assert_eq!(events.len(), 8, "events={events:?}");
    let kinds: BTreeSet<&str> = events.iter().map(BehaviorEvent::kind).collect();
    assert_eq!(kinds, KINDS.iter().copied().collect());
    let unclassified = events
        .iter()
        .filter(|event| event.log_line().contains("category=unclassified"))
        .count();
    assert_eq!(unclassified, 6);
    for kind in KINDS {
        assert!(
            events
                .iter()
                .any(|event| event.kind() == kind && event.log_line().contains("frame=77"))
        );
    }
}
