//! 骨架 API 接入表现层可移动性过滤的 CPU 回归（change `wire-gameplay-skeleton-to-input-filter`）。
//!
//! 全部为合成 CPU 夹具：冻结定义、中立建筑类别 / 四族角色登记、`EntityId → DefId`
//! 关联、只读 `WorldView` 与屏幕包围盒都在测试内构造，不读本机导出资产、不开
//! GPU 窗口、不引入墙钟；`speed_raw` 等数值只作合成夹具取值、`[待核]`、MUST NOT
//! 冻结进权威定义 / 状态哈希 / 快照（R1.2 / ADR 0001 / ADR 0004）。
//! 判据真经生产路径：`derive_movability` → `effective_movability` →
//! `filter_movable` → `InputState::apply` 群体 `Move`，非旁路模拟；元断言证明
//! 三层判据、登记判据与视图 speed 分层补齐均非恒真。

use std::collections::{BTreeMap, BTreeSet};

use w3_client::melee::synthetic_definitions;
use w3_client::{
    ClientCommand, FixedStepClient, InputAction, InputState, MovabilityMap, ScreenMapper,
    derive_movability, effective_movability, filter_movable,
};
use w3_core::{
    Command, CommandKind, DefId, DefinitionTables, EntityView, FactionSlot, FactionUnitRole,
    FrozenDefinitions, NeutralBuildingKind, SCALE, SNAPSHOT_VERSION, StaticWorld, UnitDef,
    WorldView,
};

/// 合成夹具的 `DefId` 编号：刻意避开生产装配段，仅作 CPU 判据取值。
const D_WORKER: DefId = 7_000_001;
const D_SOLDIER: DefId = 7_000_002;
const D_HALL: DefId = 7_000_003;
const D_ANCIENT: DefId = 7_000_004;
const D_NEUTRAL: DefId = 7_000_005;
const D_STATIC: DefId = 7_000_006;
const D_ROLE_BUILDING: DefId = 7_000_007;
/// 未登记 `DefId`：内核 `is_movable_def` 的 `None => true` 由表现层保守拦截。
const UNREGISTERED_DEF: DefId = 999_999;

/// 装配期关联的实体编号（稳定 `EntityId` 顺序）。
const E_WORKER: u64 = 1;
const E_SOLDIER: u64 = 2;
const E_HALL: u64 = 3;
const E_ANCIENT: u64 = 4;
const E_NEUTRAL: u64 = 5;
const E_STATIC: u64 = 6;
const E_ROLE_BUILDING: u64 = 7;
const E_UNKNOWN: u64 = 8;
/// 运行时动态实体（不在装配期 `def_ids` 关联中）。
const E_RUNTIME_BUILDING: u64 = 9;
const E_RUNTIME_UNIT: u64 = 10;

const ALL_ENTITIES: [u64; 10] = [
    E_WORKER,
    E_SOLDIER,
    E_HALL,
    E_ANCIENT,
    E_NEUTRAL,
    E_STATIC,
    E_ROLE_BUILDING,
    E_UNKNOWN,
    E_RUNTIME_BUILDING,
    E_RUNTIME_UNIT,
];
/// 正式实现下可生成地面命令的实体（稳定 `EntityId` 顺序）。
const EXPECTED_MOVERS: [u64; 4] = [E_WORKER, E_SOLDIER, E_ANCIENT, E_RUNTIME_UNIT];

/// 右键 / 瞄准定点共同使用的地面点：不落在任何实体包围盒内。
const GROUND_POINT: [f64; 2] = [900.0, 600.0];
/// 合成夹具的固定帧号，命令执行帧由冻结帧号推导、与墙钟无关。
const FIXTURE_TICK: u64 = 4;

/// 只有一个可变字段的合成单位定义；其余字段与判据无关、不冒充导出真值。
fn unit(speed_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 0,
    }
}

/// 四族角色登记（数据驱动，不用建筑名 / `DefId` 数值白名单）。
fn role(is_building: bool, uprootable: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable,
        is_worker: false,
        is_undead: false,
    }
}

/// 三层判据的合成冻结定义：中立建筑类别、四族建筑角色 / 可拔根例外、
/// `speed_raw` 三类数据互不替代，`[待核]` 数值只作夹具取值。
fn fixture_defs() -> FrozenDefinitions {
    let units = vec![
        (D_WORKER, unit(3)),
        (D_SOLDIER, unit(4)),
        (D_HALL, unit(0)),
        (D_ANCIENT, unit(2)),
        (D_NEUTRAL, unit(5)),
        (D_STATIC, unit(0)),
        (D_ROLE_BUILDING, unit(6)),
    ];
    let roles = BTreeMap::from([
        (D_HALL, role(true, false)),
        (D_ANCIENT, role(true, true)),
        (D_ROLE_BUILDING, role(true, false)),
    ]);
    let categories = BTreeMap::from([(D_NEUTRAL, NeutralBuildingKind::Tavern)]);
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("input filter tests: reason=valid_definitions")
        .with_faction_unit_roles(roles)
        .with_neutral_buildings(categories)
}

/// 装配层 `EntityId → DefId` 关联（含一个未登记 `DefId`）。
fn entity_defs() -> BTreeMap<u64, DefId> {
    BTreeMap::from([
        (E_WORKER, D_WORKER),
        (E_SOLDIER, D_SOLDIER),
        (E_HALL, D_HALL),
        (E_ANCIENT, D_ANCIENT),
        (E_NEUTRAL, D_NEUTRAL),
        (E_STATIC, D_STATIC),
        (E_ROLE_BUILDING, D_ROLE_BUILDING),
        (E_UNKNOWN, UNREGISTERED_DEF),
    ])
}

/// 构造「frame-0 视图 speed 全被 `max(1)` 抬过 + 两条运行时动态实体」的夹具。
fn fixture() -> (FrozenDefinitions, WorldView, ScreenMapper, MovabilityMap) {
    let defs = fixture_defs();
    let map = derive_movability(&defs, &entity_defs());
    let entities: Vec<EntityView> = ALL_ENTITIES
        .iter()
        .enumerate()
        .map(|(index, &id)| EntityView {
            id,
            x: index as i64 * SCALE,
            y: 0,
            facing: 0,
            // frame-0 建筑 / 资源点的视图 speed 被抬成 > 0，无法区分建筑；
            // 运行时动态实体按真实视图 speed 补齐（建筑 0、单位 > 0）。
            speed: match id {
                E_RUNTIME_BUILDING => 0,
                E_RUNTIME_UNIT => 3 * SCALE,
                _ => SCALE,
            },
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        })
        .collect();
    let view = WorldView {
        tick: FIXTURE_TICK,
        rng: 0,
        entities,
    };
    let boxes: BTreeMap<u64, ([f64; 2], [f64; 2])> = ALL_ENTITIES
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let x = 60.0 + index as f64 * 100.0;
            (id, ([x, 200.0], [x + 30.0, 230.0]))
        })
        .collect();
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0).with_entity_boxes(boxes);
    (defs, view, mapper, map)
}

/// 全屏拖框：把视图内全部本席实体纳入表现层选中集合，不生成命令。
fn select_all(
    input: &mut InputState,
    view: &WorldView,
    mapper: &ScreenMapper,
    map: &MovabilityMap,
) {
    input
        .apply(InputAction::SelectStart([0.0, 0.0]), view, mapper, &[], map)
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            view,
            mapper,
            &[],
            map,
        )
        .unwrap();
}

/// 经 `InputState::apply` 生产路径下达一次右键地面群体 `Move`。
fn group_move(view: &WorldView, mapper: &ScreenMapper, map: &MovabilityMap) -> Vec<ClientCommand> {
    let mut input = InputState::new(1);
    select_all(&mut input, view, mapper, map);
    input
        .apply(
            InputAction::ContextAction(GROUND_POINT),
            view,
            mapper,
            &[],
            map,
        )
        .unwrap()
}

/// 取出命令流里的 `Move` 目标实体（按生成顺序，即稳定 `EntityId` 顺序）。
fn move_targets(commands: &[ClientCommand]) -> Vec<u64> {
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(Command {
                kind: CommandKind::Move { entity, .. },
                ..
            }) => Some(entity.value()),
            _ => None,
        })
        .collect()
}

/// 取出命令流里全部地面命令（`Move` / `AttackMove` / `Patrol`）的目标实体。
fn ground_targets(commands: &[ClientCommand]) -> Vec<u64> {
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(Command {
                kind: CommandKind::Move { entity, .. },
                ..
            })
            | ClientCommand::Simulation(Command {
                kind: CommandKind::AttackMove { entity, .. },
                ..
            })
            | ClientCommand::Simulation(Command {
                kind: CommandKind::Patrol { entity, .. },
                ..
            }) => Some(entity.value()),
            _ => None,
        })
        .collect()
}

/// 全选中集合（表现层只读，稳定 `EntityId` 顺序）。
fn full_selection() -> BTreeSet<u64> {
    ALL_ENTITIES.into_iter().collect()
}

/// Scenario：三层判据与内核口径一致（限已登记 `DefId`）。
#[test]
fn registered_defs_match_kernel_three_layer_criteria() {
    let defs = fixture_defs();
    let def_ids = entity_defs();
    let map = derive_movability(&defs, &def_ids);
    let tables = DefinitionTables::new(&defs);
    let registered: Vec<(DefId, bool)> = def_ids
        .iter()
        .filter(|&(_, &def_id)| defs.units().contains_key(&def_id))
        .map(|(_, &def_id)| (def_id, tables.is_movable_def(def_id)))
        .collect();

    // 元断言防恒真：夹具同时含 true / false，且存在「speed_raw != 0 但三层
    // 判据为 false」的反例，另立 speed_raw 单判据 / 数值白名单无法恒真通过。
    assert!(registered.iter().any(|&(_, movable)| movable));
    assert!(registered.iter().any(|&(_, movable)| !movable));
    assert!(
        registered
            .iter()
            .any(|&(def_id, movable)| { defs.units()[&def_id].speed_raw != 0 && !movable })
    );
    assert_eq!(map.len(), def_ids.len(), "reason=one_entry_per_entity");
    assert_eq!(
        tables.units().len(),
        registered.len(),
        "reason=registered_def_count"
    );
    // 内核既有语义：未登记 DefId 返回 true，故表现层登记判据不是恒真摆设。
    assert!(
        tables.is_movable_def(UNREGISTERED_DEF),
        "reason=kernel_none_returns_true"
    );
    assert!(!defs.units().contains_key(&UNREGISTERED_DEF));

    for (&id, &def_id) in &def_ids {
        let expected = if defs.units().contains_key(&def_id) {
            tables.is_movable_def(def_id)
        } else {
            false
        };
        assert_eq!(
            map.get(&id),
            Some(&expected),
            "reason=three_layer_criteria_must_match_kernel def_id={def_id}"
        );
    }
    // 三层数据各自有独立证据：中立建筑类别 / 建筑角色 / 可拔根例外 / speed_raw。
    assert!(
        !tables.is_movable_def(D_NEUTRAL),
        "reason=neutral_building_category"
    );
    assert!(
        !tables.is_movable_def(D_ROLE_BUILDING),
        "reason=faction_building_role"
    );
    assert!(
        tables.is_movable_def(D_ANCIENT),
        "reason=uprootable_exception"
    );
    assert!(
        !tables.is_movable_def(D_STATIC),
        "reason=speed_raw_zero_unit"
    );
    assert_eq!(
        map,
        derive_movability(&defs, &def_ids),
        "reason=derivation_is_pure"
    );
}

/// 生产装配的合成冻结定义也逐已登记 `DefId` 与三层判据一致。
#[test]
fn production_synthetic_definitions_match_kernel_criteria() {
    let defs = synthetic_definitions();
    let tables = DefinitionTables::new(&defs);
    // 每个已登记 DefId 关联一个合成实体编号，另注入一个未登记 DefId。
    let mut def_ids: BTreeMap<u64, DefId> = defs
        .units()
        .keys()
        .enumerate()
        .map(|(index, &def_id)| (index as u64 + 1, def_id))
        .collect();
    def_ids.insert(def_ids.len() as u64 + 1, UNREGISTERED_DEF);
    let map = derive_movability(&defs, &def_ids);
    // 元断言：生产定义同时含可移动 / 不可移动两类，比对不是恒真。
    assert!(
        def_ids
            .values()
            .any(|&def_id| tables.is_movable_def(def_id)),
        "reason=production_defs_have_movable_entries"
    );
    assert!(
        def_ids
            .values()
            .any(|&def_id| !tables.is_movable_def(def_id)),
        "reason=production_defs_have_immovable_entries"
    );
    for (&id, &def_id) in &def_ids {
        let expected = defs.units().contains_key(&def_id) && tables.is_movable_def(def_id);
        assert_eq!(
            map.get(&id),
            Some(&expected),
            "reason=production_assembly_matches_kernel def_id={def_id}"
        );
    }
}

/// Scenario：未登记 `DefId` 保守 `false`、不生成 `Move`（既有断言不退化）。
#[test]
fn unregistered_def_is_conservatively_blocked_on_production_path() {
    let (defs, view, mapper, map) = fixture();
    // 与既有 `movability.rs` 未登记 DefId 断言同口径，不经旁路模拟。
    let missing = derive_movability(&defs, &[(9, UNREGISTERED_DEF)].into_iter().collect());
    assert_eq!(missing.get(&9), Some(&false));
    let effective = effective_movability(&map, &view);
    assert_eq!(effective.get(&E_UNKNOWN), Some(&false));
    assert!(!filter_movable(&[E_UNKNOWN].into_iter().collect(), &effective).contains(&E_UNKNOWN));

    // 单击未登记实体的包围盒中心：走 `commit_selection` 的单击分支。
    let center = [(60.0 + 7.0 * 100.0 + 90.0 + 7.0 * 100.0) * 0.5, 215.0];
    let mut input = InputState::new(1);
    input
        .apply(InputAction::SelectStart(center), &view, &mapper, &[], &map)
        .unwrap();
    input
        .apply(InputAction::SelectEnd(center), &view, &mapper, &[], &map)
        .unwrap();
    assert_eq!(
        input.selection(),
        &[E_UNKNOWN].into_iter().collect::<BTreeSet<u64>>(),
        "reason=single_click_selects_unregistered_entity"
    );
    let commands = input
        .apply(
            InputAction::ContextAction(GROUND_POINT),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    assert!(
        commands.is_empty(),
        "reason=unregistered_def_generates_no_move"
    );
    assert!(
        input.no_movable_target(),
        "reason=explicit_feedback_surface"
    );
}

/// Scenario：混选含建筑只给可移动单位生成 `Move`，落点与「只含可移动单位」逐条相同。
#[test]
fn mixed_selection_moves_only_movable_units_with_identical_destinations() {
    let (_, view, mapper, map) = fixture();
    let commands = group_move(&view, &mapper, &map);
    assert_eq!(move_targets(&commands), EXPECTED_MOVERS.to_vec());
    assert_eq!(
        commands.len(),
        EXPECTED_MOVERS.len(),
        "reason=one_ground_command_per_mover"
    );
    // 元断言：建筑 / 资源点 / 中立建筑 / 未登记 DefId 均无地面命令。
    for id in [
        E_HALL,
        E_NEUTRAL,
        E_STATIC,
        E_ROLE_BUILDING,
        E_UNKNOWN,
        E_RUNTIME_BUILDING,
    ] {
        assert!(
            !ground_targets(&commands).contains(&id),
            "reason=immovable_entity_must_not_move id={id}"
        );
    }
    // 建筑 / 资源点位置不变：输入翻译层没有反写只读视图。
    let hall_x = view.entities.iter().find(|e| e.id == E_HALL).unwrap().x;
    let mine_x = view.entities.iter().find(|e| e.id == E_NEUTRAL).unwrap().x;
    assert_eq!(
        view.entities.iter().find(|e| e.id == E_HALL).unwrap().x,
        hall_x
    );
    assert_eq!(
        view.entities.iter().find(|e| e.id == E_NEUTRAL).unwrap().x,
        mine_x
    );

    // 等效脚本：视图只含可移动单位，同一 mapper / 同一地面点，命令逐条相同。
    let movable_only = WorldView {
        tick: view.tick,
        rng: view.rng,
        entities: view
            .entities
            .iter()
            .filter(|entity| EXPECTED_MOVERS.contains(&entity.id))
            .cloned()
            .collect(),
    };
    let only_movers = group_move(&movable_only, &mapper, &map);
    assert_eq!(
        commands, only_movers,
        "reason=destinations_identical_to_movable_only_script"
    );
}

/// Scenario：视图 speed 不覆盖装配期已登记项（frame-0 建筑被 `max(1)` 抬过）。
#[test]
fn view_speed_must_not_override_registered_frame_zero_entries() {
    let (_, view, _, map) = fixture();
    // 元断言：frame-0 全部实体的视图 speed > 0，故用视图覆盖已登记项必然
    // 令建筑 / 中立建筑被误判可移动（R1 bug 从 frame-0 路径复发）。
    assert!(
        view.entities
            .iter()
            .filter(|entity| entity.id != E_RUNTIME_BUILDING)
            .all(|entity| entity.speed > 0),
        "reason=frame_zero_view_speed_is_lifted"
    );
    let effective = effective_movability(&map, &view);
    for (&id, &registered) in &map {
        assert_eq!(
            effective.get(&id),
            Some(&registered),
            "reason=registered_entry_must_be_preserved id={id}"
        );
    }
    for id in [E_HALL, E_NEUTRAL, E_STATIC, E_ROLE_BUILDING, E_UNKNOWN] {
        assert_eq!(
            effective.get(&id),
            Some(&false),
            "reason=immovable_registered_entry id={id}"
        );
    }
    assert_eq!(
        filter_movable(&full_selection(), &effective),
        EXPECTED_MOVERS.to_vec(),
        "reason=layered_filter_matches_expected_movers"
    );
}

/// Scenario：运行时动态实体分层补齐不变、两条来源不互相替代。
#[test]
fn runtime_dynamic_entities_keep_view_speed_fallback() {
    let (_, view, mapper, map) = fixture();
    let effective = effective_movability(&map, &view);
    assert_eq!(
        effective.len(),
        map.len() + 2,
        "reason=only_runtime_entities_are_appended"
    );
    assert!(!map.contains_key(&E_RUNTIME_BUILDING));
    assert!(!map.contains_key(&E_RUNTIME_UNIT));
    assert_eq!(effective.get(&E_RUNTIME_BUILDING), Some(&false));
    assert_eq!(effective.get(&E_RUNTIME_UNIT), Some(&true));
    assert_eq!(
        move_targets(&group_move(&view, &mapper, &map)),
        EXPECTED_MOVERS.to_vec()
    );

    // 元断言：把运行时单位的视图 speed 改成 0 后它不再生成 `Move`，证明
    // 运行时判据不是恒真，也没有被装配期映射替代。
    let mut muted = view.clone();
    muted
        .entities
        .iter_mut()
        .find(|entity| entity.id == E_RUNTIME_UNIT)
        .unwrap()
        .speed = 0;
    let muted_commands = group_move(&muted, &mapper, &map);
    assert!(
        !ground_targets(&muted_commands).contains(&E_RUNTIME_UNIT),
        "reason=runtime_view_speed_is_the_only_runtime_criterion"
    );
    assert_eq!(
        ground_targets(&muted_commands),
        vec![E_WORKER, E_SOLDIER, E_ANCIENT]
    );
}

/// Scenario：键盘 `M` / `A` 瞄准路径继续复用 R1.4 过滤（R13.6）。
#[test]
fn keyboard_m_and_a_paths_reuse_r14_filter() {
    let (_, view, mapper, map) = fixture();
    let mut move_input = InputState::new(1);
    select_all(&mut move_input, &view, &mapper, &map);
    assert!(
        move_input
            .apply(InputAction::MoveAim, &view, &mapper, &[], &map)
            .unwrap()
            .is_empty()
    );
    let move_commands = move_input
        .apply(
            InputAction::AimPoint(GROUND_POINT),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    assert_eq!(move_targets(&move_commands), EXPECTED_MOVERS.to_vec());

    let mut attack_input = InputState::new(1);
    select_all(&mut attack_input, &view, &mapper, &map);
    assert!(
        attack_input
            .apply(InputAction::AttackAim, &view, &mapper, &[], &map)
            .unwrap()
            .is_empty()
    );
    let attack_commands = attack_input
        .apply(
            InputAction::AimPoint(GROUND_POINT),
            &view,
            &mapper,
            &[],
            &map,
        )
        .unwrap();
    assert_eq!(ground_targets(&attack_commands), EXPECTED_MOVERS.to_vec());
    assert!(attack_commands.iter().all(|command| matches!(
        command,
        ClientCommand::Simulation(Command {
            kind: CommandKind::AttackMove { .. },
            ..
        })
    )));
}

/// Scenario：内核零 diff / `SNAPSHOT_VERSION` 不变、表现层只读派生不改哈希。
#[test]
fn presentation_mapping_does_not_change_state_hash_or_snapshot() {
    let (defs, view, mapper, _map) = fixture();
    assert_eq!(SNAPSHOT_VERSION, 24, "reason=snapshot_version_unchanged");
    let driver = FixedStepClient::new(0x5eed, 0xC0FFEE, StaticWorld::default());
    let hash_before = driver.sim().compute_state_hash();
    let snapshot_before = driver.sim().capture_snapshot();
    let rotated = derive_movability(&defs, &entity_defs());
    let effective = effective_movability(&rotated, &view);
    let _ = filter_movable(&full_selection(), &effective);
    let _ = group_move(&view, &mapper, &rotated);
    assert_eq!(
        driver.sim().compute_state_hash(),
        hash_before,
        "reason=presentation_mapping_must_not_change_state_hash"
    );
    assert_eq!(
        driver.sim().capture_snapshot(),
        snapshot_before,
        "reason=presentation_mapping_must_not_change_snapshot"
    );
}

/// Scenario：`[待核]` 夹具数值不冻结进权威定义、不入库。
#[test]
fn pending_fixture_values_are_not_frozen_into_authoritative_definitions() {
    let formal = synthetic_definitions();
    let fixture = fixture_defs();
    let tables = DefinitionTables::new(&fixture);
    for def_id in [
        D_WORKER,
        D_SOLDIER,
        D_HALL,
        D_ANCIENT,
        D_NEUTRAL,
        D_STATIC,
        D_ROLE_BUILDING,
    ] {
        assert!(
            !formal.units().contains_key(&def_id),
            "reason=fixture_def_ids_are_test_only def_id={def_id}"
        );
    }
    assert_ne!(
        fixture.content_hash(),
        formal.content_hash(),
        "reason=fixture_is_not_authoritative_definitions"
    );
    // 元断言：三类定义层数据各自压过 `speed_raw` 单判据，数值不冒充真值。
    assert!(fixture.units()[&D_NEUTRAL].speed_raw != 0);
    assert!(!tables.is_movable_def(D_NEUTRAL));
    assert!(fixture.units()[&D_ROLE_BUILDING].speed_raw != 0);
    assert!(!tables.is_movable_def(D_ROLE_BUILDING));
    assert_eq!(
        fixture.neutral_building_categories().len(),
        1,
        "reason=category_table_is_fixture_only"
    );
    assert_eq!(
        fixture.faction_unit_roles().len(),
        3,
        "reason=role_table_is_fixture_only"
    );
}
