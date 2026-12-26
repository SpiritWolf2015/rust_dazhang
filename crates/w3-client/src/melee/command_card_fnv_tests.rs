//! `CommandCard` 批次 C 回归（change `p20-fnv-melee-rewrite`）：
//! FNV 单路径 12 格派生 + 键位映射 + R1.4 分层过滤 + `CODEBUDDY.md §5`
//! 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由 FNV-1a 32
//! 散列生成，MUST NOT 把 `melee::defs::*` 合成整数段常量当作可玩链路目标。
//! 键位断言真经 `InputState::apply` 唯一翻译链，R1.4 过滤真经
//! `derive_movability` / `effective_movability` / `filter_movable` 生产路径。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, DefId, EntityView, FactionSlot, FactionUnitRole, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, SCALE, UnitDef, WorldView,
};

use super::{CARD_SLOTS, CardId, CardKind, CommandCatalog};
use crate::input::{
    AimState, ClientCommand, InputAction, InputState, MovabilityMap, ScreenMapper,
    derive_movability, effective_movability, filter_movable,
};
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

/// 可移动单位实体 ID（frame-0 装配，Worker / Combat 两类）。
const UNIT_A: u64 = 1;
const UNIT_B: u64 = 2;
/// 建筑实体 ID（frame-0 装配，Producer 类、不可移动）。
const HALL: u64 = 3;

struct FnvFixture {
    defs: FrozenDefinitions,
    /// 按 `BTreeMap` 键升序的可移动单位定义（7 个）。
    movable: Vec<DefId>,
    /// 按键升序的建筑定义（5 个）。
    buildings: Vec<DefId>,
    /// 注入 `is_worker` 角色的可移动单位（选中它派生 Worker 卡）。
    worker: DefId,
}

/// 12 个 FNV 单位键：排序后最小 5 个为建筑、其余 7 个为可移动单位。
///
/// 最小键是建筑，使「按裸散列序盲取」缺陷态必然把建筑混进训练目标，
/// 而「分类登记（`speed_raw > 0`）+ 稳定序」正式态跳过它（判别力锚，
/// design D1 Risks / D5）。注入一条 `is_worker` 角色，使 FNV 目录的
/// `def_kinds` 能派生 Worker 卡，供 `B` 建造子菜单经真实键位链验证。
fn fnv_fixture() -> FnvFixture {
    let mut keys: Vec<DefId> = (0..12)
        .map(|index| fnv(&format!("fnv.card.unit.{index}")))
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
        .expect("command card tests: reason=fnv_definitions_valid")
        .with_faction_unit_roles(roles);
    FnvFixture {
        defs,
        movable,
        buildings,
        worker,
    }
}

struct FnvInputFixture {
    view: WorldView,
    mapper: ScreenMapper,
    movability: MovabilityMap,
    entity_defs: BTreeMap<u64, DefId>,
    catalog: CommandCatalog,
    defs: FrozenDefinitions,
}

/// 可移动单位（Worker / Combat）+ 建筑（Producer）混合夹具。
///
/// 三个实体视图 `speed` 都被 `max(1)` 抬成 `> 0`，故「frame-0 误用视图
/// speed / 不过滤」的退化实现会把建筑判为可移动（R1 bug）；正式映射由
/// 注入的 FNV 定义 `speed_raw` 派生（建筑 `== 0`）。
fn fnv_input_fixture() -> FnvInputFixture {
    let fx = fnv_fixture();
    let combat = fx.movable[1];
    let hall = fx.buildings[0];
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
                speed: 3 * SCALE,
                hp: 120,
                owner: 1,
                alive: true,
                has_target: false,
            },
        ],
    };
    let mut boxes = BTreeMap::new();
    boxes.insert(UNIT_A, ([100.0, 100.0], [140.0, 140.0]));
    boxes.insert(UNIT_B, ([400.0, 400.0], [440.0, 440.0]));
    boxes.insert(HALL, ([600.0, 600.0], [640.0, 640.0]));
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0).with_entity_boxes(boxes);
    let entity_defs: BTreeMap<u64, DefId> = [(UNIT_A, fx.worker), (UNIT_B, combat), (HALL, hall)]
        .into_iter()
        .collect();
    let movability = derive_movability(&fx.defs, &entity_defs);
    let catalog = CommandCatalog::from_definitions(&fx.defs)
        .expect("command card tests: reason=fnv_catalog_ok");
    FnvInputFixture {
        view,
        mapper,
        movability,
        entity_defs,
        catalog,
        defs: fx.defs,
    }
}

fn fnv_input(fx: &FnvInputFixture) -> InputState {
    InputState::new(1)
        .with_entity_defs(fx.entity_defs.clone())
        .with_catalog(fx.catalog.clone())
}

fn apply(input: &mut InputState, action: InputAction, fx: &FnvInputFixture) -> Vec<ClientCommand> {
    input
        .apply(action, &fx.view, &fx.mapper, &[], &fx.movability)
        .unwrap()
}

fn select_all(input: &mut InputState, fx: &FnvInputFixture) {
    apply(input, InputAction::SelectStart([0.0, 0.0]), fx);
    apply(input, InputAction::SelectEnd([1280.0, 720.0]), fx);
}

/// 取出命令流里地面命令（`Move` / `AttackMove` / `Patrol`）的目标实体 ID。
fn command_entities(commands: &[ClientCommand]) -> Vec<u64> {
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Simulation(Command { kind, .. }) => match kind {
                CommandKind::Move { entity, .. }
                | CommandKind::AttackMove { entity, .. }
                | CommandKind::Patrol { entity, .. } => Some(entity.value()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// 键盘 `M`：`Hotkey('m')`（表现层瞄准态、无命令）→ `AimPoint` 定点
/// （复用右键同一命令生成处与 R1.4 分层过滤）。
fn keyboard_move(
    input: &mut InputState,
    fx: &FnvInputFixture,
    point: [f64; 2],
) -> Vec<ClientCommand> {
    let aim = apply(input, InputAction::Hotkey('m'), fx);
    assert!(aim.is_empty(), "reason=move_aim_is_presentation_only");
    assert_eq!(input.aim(), AimState::Move, "reason=aim_state_set");
    apply(input, InputAction::AimPoint(point), fx)
}

// ---------------------------------------------------------------------------
// 3.1 FNV 单路径 12 格派生
// ---------------------------------------------------------------------------

#[test]
fn fnv_command_card_twelve_slots_targets_hit_definitions() {
    let fx = fnv_fixture();
    let catalog = CommandCatalog::from_definitions(&fx.defs)
        .expect("command card tests: reason=fnv_catalog_ok");
    assert_eq!(CARD_SLOTS, 12, "reason=twelve_slots");
    for id in catalog.card_ids() {
        assert_eq!(
            catalog.card(id).buttons.len(),
            12,
            "reason=twelve_slots id={id:?}"
        );
    }
    let unit_keys: BTreeSet<DefId> = fx.defs.units().keys().copied().collect();
    let trained = catalog.trained_def_ids();
    assert!(!trained.is_empty(), "reason=fnv_catalog_has_training_slots");
    assert!(
        trained.iter().all(|def_id| unit_keys.contains(def_id)),
        "reason=all_twelve_slot_targets_hit_fnv_definitions"
    );
    // 9 类训练 / 建造目标全部来自注入定义：4 个可移动单位 + 5 个建筑。
    let formal = CommandCardTargets::from_definitions(&fx.defs)
        .expect("command card tests: reason=formal_targets_ok");
    let expected: BTreeSet<DefId> = formal.train.into_iter().collect();
    assert_eq!(
        trained, expected,
        "reason=trained_ids_equal_formal_target_set"
    );
    for &def_id in &formal.train[..4] {
        assert!(
            fx.defs
                .units()
                .get(&def_id)
                .is_some_and(|unit| unit.speed_raw > 0),
            "reason=train_target_is_movable id={def_id}"
        );
    }
    for &def_id in &formal.train[4..] {
        assert!(
            fx.defs
                .units()
                .get(&def_id)
                .is_some_and(|unit| unit.speed_raw == 0),
            "reason=build_target_is_immovable id={def_id}"
        );
    }
}

#[test]
fn fnv_command_card_kind_switches_by_injected_definition() {
    let fx = fnv_fixture();
    let catalog = CommandCatalog::from_definitions(&fx.defs)
        .expect("command card tests: reason=fnv_catalog_ok");
    // `def_kinds` 由当前对局 FNV 定义派生，随选中类型切换，非合成常量白名单。
    assert_eq!(catalog.kind_of(fx.worker), CardKind::Worker);
    assert_eq!(catalog.kind_of(fx.movable[1]), CardKind::Combat);
    assert_eq!(catalog.kind_of(fx.buildings[0]), CardKind::Producer);
    assert_eq!(catalog.primary_card(&[CardKind::Worker]), CardId::Worker);
    assert_eq!(catalog.primary_card(&[CardKind::Combat]), CardId::Main);
    assert_eq!(
        catalog.primary_card(&[CardKind::Producer]),
        CardId::Producer
    );
    // 未登记 DefId 回退通用类型，仍可派生（非白名单）。
    assert_eq!(catalog.kind_of(999_999), CardKind::Combat);
}

#[test]
fn fnv_command_card_two_instances_are_identical() {
    let fx = fnv_fixture();
    let a = CommandCatalog::from_definitions(&fx.defs).expect("command card tests: reason=a_ok");
    let b = CommandCatalog::from_definitions(&fx.defs).expect("command card tests: reason=b_ok");
    assert_eq!(a, b, "reason=same_definitions_same_catalog");
    // 类别不足 MUST 显式报错、不静默回退合成默认（R12.7 / R13.1）。
    let empty = FrozenDefinitions::empty();
    let error = CommandCatalog::from_definitions(&empty)
        .err()
        .expect("command card tests: reason=must_fail");
    assert!(
        error.contains("reason=insufficient"),
        "reason=explicit_missing_definition_error error={error}"
    );
    // 元断言防退化：完整定义集合 MUST 成功，证明错误不是恒真。
    assert!(
        CommandCatalog::from_definitions(&fx.defs).is_ok(),
        "reason=complete_definitions_succeed"
    );
}

// ---------------------------------------------------------------------------
// 3.2 键位 → 命令路径（同一输入翻译链 + R1.4 分层过滤）
// ---------------------------------------------------------------------------

#[test]
fn fnv_hotkeys_b_submenu_targets_hit_definitions() {
    let fx = fnv_input_fixture();
    let mut input = fnv_input(&fx);
    select_all(&mut input, &fx);
    // `B` 开建造子菜单：入栈、当前卡切到 Build、不生成命令。
    let open = apply(&mut input, InputAction::Hotkey('b'), &fx);
    assert!(open.is_empty(), "reason=open_menu_emits_no_command");
    assert_eq!(input.current_card(), CardId::Build, "reason=build_submenu");
    assert_eq!(input.submenu_depth(), 1, "reason=stack_pushed");
    // 第二键 `A` 选祭坛：转放置态，目标 DefId 命中注入定义且为建筑。
    let pick = apply(&mut input, InputAction::Hotkey('a'), &fx);
    assert!(pick.is_empty(), "reason=placement_emits_no_command");
    let placement = input.placement().expect("reason=placement_set");
    assert!(placement.is_building, "reason=build_slot_is_building");
    assert!(
        fx.defs.units().contains_key(&placement.unit_def),
        "reason=build_target_hits_fnv_definitions id={}",
        placement.unit_def
    );
    assert!(
        fx.defs
            .units()
            .get(&placement.unit_def)
            .is_some_and(|unit| unit.speed_raw == 0),
        "reason=build_target_is_immovable"
    );
    // 左键定点产出既有 `Train { is_building: true }`，目标仍命中定义。
    let place = apply(&mut input, InputAction::AimPoint([900.0, 600.0]), &fx);
    assert_eq!(place.len(), 1, "reason=one_train_on_place");
    assert!(matches!(
        place[0],
        ClientCommand::Gameplay(GameplayCommand {
            kind: GameplayCommandKind::Train {
                unit_def,
                is_building: true,
                ..
            },
            ..
        }) if unit_def == placement.unit_def
    ));
}

#[test]
fn fnv_hotkeys_m_a_reuse_r14_filter() {
    let fx = fnv_input_fixture();
    let mut input = fnv_input(&fx);
    select_all(&mut input, &fx);
    assert_eq!(input.selection().len(), 3, "reason=all_three_selected");
    let movable: BTreeSet<u64> = [UNIT_A, UNIT_B].into_iter().collect();

    // 键盘 `M` → MoveAim（无命令）→ AimPoint 定点，只有可移动单位生成 Move。
    let moves = keyboard_move(&mut input, &fx, [900.0, 600.0]);
    let movers: BTreeSet<u64> = command_entities(&moves).into_iter().collect();
    assert_eq!(movers, movable, "reason=only_movable_units_move");
    assert!(!movers.contains(&HALL), "reason=hall_must_not_move");
    assert!(moves.iter().all(|command| matches!(
        command,
        ClientCommand::Simulation(Command {
            kind: CommandKind::Move { .. },
            ..
        })
    )));

    // 键盘 `A` 点地面 → AttackMove，同样复用 R1.4 分层过滤。
    let aim = apply(&mut input, InputAction::Hotkey('a'), &fx);
    assert!(aim.is_empty(), "reason=attack_aim_no_command");
    assert_eq!(input.aim(), AimState::Attack, "reason=attack_aim_state");
    let attacks = apply(&mut input, InputAction::AimPoint([900.0, 600.0]), &fx);
    let attack_movers: BTreeSet<u64> = command_entities(&attacks).into_iter().collect();
    assert_eq!(
        attack_movers, movable,
        "reason=only_movable_units_attack_move"
    );
    assert!(
        !attack_movers.contains(&HALL),
        "reason=hall_must_not_attack_move"
    );
    assert!(attacks.iter().all(|command| matches!(
        command,
        ClientCommand::Simulation(Command {
            kind: CommandKind::AttackMove { .. },
            ..
        })
    )));
}

#[test]
fn fnv_hotkeys_train_target_hits_definitions() {
    let fx = fnv_input_fixture();
    let mut input = fnv_input(&fx);
    // 只框选建筑实体（Producer 卡）：`T` 开训练子菜单、`F` 训练士兵。
    input
        .apply(
            InputAction::SelectStart([600.0, 600.0]),
            &fx.view,
            &fx.mapper,
            &[],
            &fx.movability,
        )
        .unwrap();
    input
        .apply(
            InputAction::SelectEnd([640.0, 640.0]),
            &fx.view,
            &fx.mapper,
            &[],
            &fx.movability,
        )
        .unwrap();
    assert_eq!(
        input.selection(),
        &[HALL].into_iter().collect::<BTreeSet<u64>>()
    );
    let open = apply(&mut input, InputAction::Hotkey('t'), &fx);
    assert!(open.is_empty(), "reason=open_train_menu_no_command");
    assert_eq!(input.current_card(), CardId::Train, "reason=train_submenu");
    let train = apply(&mut input, InputAction::Hotkey('f'), &fx);
    assert_eq!(train.len(), 1, "reason=one_train_command");
    let unit_def = match &train[0] {
        ClientCommand::Gameplay(GameplayCommand {
            kind:
                GameplayCommandKind::Train {
                    unit_def,
                    is_building: false,
                    ..
                },
            ..
        }) => *unit_def,
        other => panic!("unexpected command: {other:?}"),
    };
    assert!(
        fx.defs.units().contains_key(&unit_def),
        "reason=train_target_hits_fnv_definitions id={unit_def}"
    );
    assert!(
        fx.defs
            .units()
            .get(&unit_def)
            .is_some_and(|unit| unit.speed_raw > 0),
        "reason=train_target_is_movable"
    );
    // 12 格全部训练 / 建造目标共 9 类，逐一命中注入定义。
    assert_eq!(
        fx.catalog.trained_def_ids().len(),
        9,
        "reason=nine_training_targets"
    );
}

// ---------------------------------------------------------------------------
// 3.3 形态①反向验证（CODEBUDDY.md §5）
// ---------------------------------------------------------------------------

/// 被反向验证的判据：FNV 对局下 12 格训练 / 建造目标全部命中注入定义。
fn targets_hit_definitions(catalog: &CommandCatalog, defs: &FrozenDefinitions) -> bool {
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let trained = catalog.trained_def_ids();
    !trained.is_empty() && trained.iter().all(|def_id| unit_keys.contains(def_id))
}

/// 反向验证·缺陷态一「命令卡派生残留合成段常量」：把 9 类目标换成
/// `1 / 101 / 8101` 一类合成整数段数值，经真实 `for_race_with_targets`
/// 生产路径注入，正式态 MUST 通过、缺陷态 MUST 失败。
/// 元断言证明判据有判别力（不是恒真），且 A 组 12 格快照不退化。
#[test]
fn reverse_validation_synthetic_targets_miss_definitions() {
    let fx = fnv_fixture();
    let formal =
        CommandCatalog::from_definitions(&fx.defs).expect("command card tests: reason=formal_ok");
    assert!(
        targets_hit_definitions(&formal, &fx.defs),
        "reason=formal_targets_hit_definitions"
    );

    // 缺陷态：保留正式 `def_kinds`，只把 9 类格位目标改回合成整数段常量，
    // 经 `race_table()` → `for_race_with_targets` 真实生产路径构造目录。
    let mut degenerate = CommandCardTargets::from_definitions(&fx.defs)
        .expect("command card tests: reason=degenerate_base_ok");
    degenerate.train = [1, 101, 102, 110, 8101, 8102, 8103, 8104, 8105];
    let broken = CommandCatalog::for_race_with_targets(Race::Human, degenerate.race_table());
    assert!(
        !targets_hit_definitions(&broken, &fx.defs),
        "reason=synthetic_targets_must_miss_fnv_definitions"
    );
    // 元断言：正式态仍通过，证明缺陷被抓出而非判据失效。
    assert!(
        targets_hit_definitions(&formal, &fx.defs),
        "reason=formal_still_passes_meta_assertion"
    );
    // A 组 12 格快照不退化：标准目录逐字节等于人族装配入口。
    assert_eq!(
        CommandCatalog::standard(),
        CommandCatalog::for_race(Race::Human),
        "reason=a_group_snapshot_unchanged"
    );
}

/// 判据：混合集合只有可移动单位生成地面命令，建筑 MUST NOT 出现。
fn only_movable_moves(commands: &[ClientCommand], movable: &BTreeSet<u64>) -> bool {
    let targets: BTreeSet<u64> = command_entities(commands).into_iter().collect();
    !targets.is_empty() && targets.is_subset(movable) && !targets.contains(&HALL)
}

/// 反向验证·缺陷态二「绕过 R1.4 过滤全量放行」：空映射令
/// `effective_movability` 从只读视图 speed 补齐，而 fixture 三个实体视图
/// speed 全被 `max(1)` 抬成 `> 0`，故建筑也被判可移动。缺陷态真经
/// `InputState::apply` 键盘 `M` 路径，正式态经 `derive_movability` 过滤。
#[test]
fn reverse_validation_bypass_r14_filter_moves_buildings() {
    let fx = fnv_input_fixture();
    let movable: BTreeSet<u64> = [UNIT_A, UNIT_B].into_iter().collect();

    // 修复态：正式 R1.4 映射（由注入 FNV 定义 `speed_raw` 派生）。
    let mut formal = fnv_input(&fx);
    select_all(&mut formal, &fx);
    let fixed = keyboard_move(&mut formal, &fx, [900.0, 600.0]);
    assert!(
        only_movable_moves(&fixed, &movable),
        "reason=formal_filter_passes"
    );
    assert_eq!(
        filter_movable(formal.selection(), &fx.movability),
        vec![UNIT_A, UNIT_B],
        "reason=formal_map_filters_hall"
    );

    // 缺陷态：空映射 → 三个实体视图 speed 全 > 0 → 全部判可移动。
    let degenerate_map = MovabilityMap::new();
    let effective = effective_movability(&degenerate_map, &fx.view);
    let selection: BTreeSet<u64> = [UNIT_A, UNIT_B, HALL].into_iter().collect();
    assert_eq!(
        filter_movable(&selection, &effective),
        vec![UNIT_A, UNIT_B, HALL],
        "reason=degenerate_map_moves_buildings"
    );
    // 缺陷态经真实 InputState::apply 键盘 `M` 路径：建筑也生成 Move。
    let mut broken = InputState::new(1)
        .with_entity_defs(fx.entity_defs.clone())
        .with_catalog(fx.catalog.clone());
    broken
        .apply(
            InputAction::SelectStart([0.0, 0.0]),
            &fx.view,
            &fx.mapper,
            &[],
            &degenerate_map,
        )
        .unwrap();
    broken
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            &fx.view,
            &fx.mapper,
            &[],
            &degenerate_map,
        )
        .unwrap();
    let broken_aim = broken
        .apply(
            InputAction::Hotkey('m'),
            &fx.view,
            &fx.mapper,
            &[],
            &degenerate_map,
        )
        .unwrap();
    assert!(
        broken_aim.is_empty(),
        "reason=degenerate_move_aim_no_command"
    );
    let broken_cmds = broken
        .apply(
            InputAction::AimPoint([900.0, 600.0]),
            &fx.view,
            &fx.mapper,
            &[],
            &degenerate_map,
        )
        .unwrap();
    assert_eq!(
        command_entities(&broken_cmds)
            .into_iter()
            .collect::<BTreeSet<u64>>(),
        selection,
        "reason=degenerate_generates_move_for_all"
    );
    assert!(
        !only_movable_moves(&broken_cmds, &movable),
        "reason=degenerate_must_fail_the_same_assertion"
    );
    // 元断言：修复态仍通过同一判据，证明缺陷被抓出而非断言失效。
    assert!(
        only_movable_moves(&fixed, &movable),
        "reason=formal_still_passes_meta_assertion"
    );
}
