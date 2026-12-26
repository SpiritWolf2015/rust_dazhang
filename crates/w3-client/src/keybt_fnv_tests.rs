//! `p21-keybt-fnv-normalization` 回归（A 组内联合成 fixture、零资产、CI 可复现）：
//! 四处输入映射归一到 `InputAction::Hotkey` 键表 + FNV 单路径目标命中 +
//! D3 两级 chords / `Main` 卡空命令 + `CODEBUDDY.md §5` 形态①改坏验红 +
//! R1.4 分层过滤不退化。不读本机导出数据；`FrozenDefinitions` 键由
//! FNV-1a 32 生成，MUST NOT 把合成整数段常量当作可玩链路目标。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, DefId, EntityView, FactionSlot, FactionUnitRole, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, SCALE, UnitDef, WorldView,
};

use crate::input::{
    ClientCommand, InputAction, InputState, MovabilityMap, ScreenMapper, derive_movability,
};
use crate::melee::command_card::{CardCommand, CardId, CommandCatalog};

/// 生产源码级静态断言（tasks 1.1 正向断言）：四处映射点归一化为 `Hotkey`。
/// HUD 兼容回退两臂在 `app.rs` 的 `command_hotkey` 优先臂下当前生产不可达，
/// 故以源码断言覆盖「4 处」而如实标注不冒充运行时触达两臂；可运行的键位
/// 链路由后续行为回归真经 `InputState::apply` 验证。
const APP_SRC: &str = include_str!("app.rs");

/// 可移动的工人单位（注入 `is_worker` 角色，派生 `Worker` 卡）。
const UNIT_A: u64 = 1;
/// 可移动的普通战斗单位（派生 `Main` 卡）。
const UNIT_B: u64 = 2;
/// 不可移动的建筑（派生 `Producer` 卡，R1.4 不得响应 `Move`）。
const HALL: u64 = 3;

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

/// 可移动单位（`speed_raw > 0`，R1.4 可响应 `Move`）。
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

/// 建筑 / 资源点（`speed_raw == 0`，MUST NOT 响应 `Move`）。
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

struct Fixture {
    defs: FrozenDefinitions,
    view: WorldView,
    mapper: ScreenMapper,
    movability: MovabilityMap,
    entity_defs: BTreeMap<u64, DefId>,
    catalog: CommandCatalog,
}

/// 12 个 FNV 单位键：排序后最小 5 个为建筑、其余 7 个为可移动单位；注入
/// 一条 `is_worker` 角色使 FNV 目录能派生 `Worker` 卡（沿用
/// `command_card_fnv_tests.rs` 已验证的构造口径）。
fn fixture() -> Fixture {
    let mut keys: Vec<DefId> = (0..12)
        .map(|index| fnv(&format!("keybt.unit.{index}")))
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
    let combat = movable[1];
    let hall = buildings[0];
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
        .expect("keybt tests: reason=fnv_definitions_valid")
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
                // 视图 speed 被抬成 `> 0`：若 R1.4 过滤退化会误判建筑可移动。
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
    let entity_defs: BTreeMap<u64, DefId> = [(UNIT_A, worker), (UNIT_B, combat), (HALL, hall)]
        .into_iter()
        .collect();
    let movability = derive_movability(&defs, &entity_defs);
    let catalog =
        CommandCatalog::from_definitions(&defs).expect("keybt tests: reason=fnv_catalog_ok");
    Fixture {
        defs,
        view,
        mapper,
        movability,
        entity_defs,
        catalog,
    }
}

fn input(fx: &Fixture) -> InputState {
    InputState::new(1)
        .with_entity_defs(fx.entity_defs.clone())
        .with_catalog(fx.catalog.clone())
}

fn apply(input: &mut InputState, action: InputAction, fx: &Fixture) -> Vec<ClientCommand> {
    input
        .apply(action, &fx.view, &fx.mapper, &[], &fx.movability)
        .unwrap()
}

/// 框选全部三个实体（`Worker` 优先，派生 `Worker` 卡）。
fn select_all(input: &mut InputState, fx: &Fixture) {
    apply(input, InputAction::SelectStart([0.0, 0.0]), fx);
    apply(input, InputAction::SelectEnd([1280.0, 720.0]), fx);
}

/// 框选单个实体的包围盒（精确控制当前卡）。
fn select_only(input: &mut InputState, fx: &Fixture, start: [f64; 2], end: [f64; 2]) {
    apply(input, InputAction::SelectStart(start), fx);
    apply(input, InputAction::SelectEnd(end), fx);
}

/// 取出命令流里所有 `Train` 的 `unit_def`。
fn train_unit_defs(commands: &[ClientCommand]) -> Vec<DefId> {
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Gameplay(GameplayCommand {
                kind: GameplayCommandKind::Train { unit_def, .. },
                ..
            }) => Some(*unit_def),
            _ => None,
        })
        .collect()
}

/// 取出命令流里地面命令（`Move` / `AttackMove` / `Patrol`）的目标实体 ID。
fn ground_command_entities(commands: &[ClientCommand]) -> Vec<u64> {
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

/// 被反向验证的判据：命令流非空含 `Train`，且每条目标命中当前对局定义。
fn train_targets_hit_definitions(commands: &[ClientCommand], defs: &FrozenDefinitions) -> bool {
    let unit_defs = train_unit_defs(commands);
    !unit_defs.is_empty()
        && unit_defs
            .iter()
            .all(|def_id| defs.units().contains_key(def_id))
}

// ---------------------------------------------------------------------------
// 1.1 四处映射归一（源码级正向断言）
// ---------------------------------------------------------------------------

#[test]
fn app_four_mapping_points_normalized_to_hotkeys() {
    // 物理键 `KeyT` / `KeyB`：真窗口活的旁路，归一后确产 `Hotkey('t')`/`('b')`。
    assert!(
        APP_SRC.contains("PhysicalKey::Code(KeyCode::KeyT) => {"),
        "reason=key_t_mapping_point_exists"
    );
    assert!(
        APP_SRC.contains("PhysicalKey::Code(KeyCode::KeyB) => {"),
        "reason=key_b_mapping_point_exists"
    );
    assert_eq!(
        APP_SRC
            .matches("self.report_input(InputAction::Hotkey('t'));")
            .count(),
        1,
        "reason=key_t_produces_hotkey_t"
    );
    assert_eq!(
        APP_SRC
            .matches("self.report_input(InputAction::Hotkey('b'));")
            .count(),
        1,
        "reason=key_b_produces_hotkey_b"
    );
    // HUD 兼容回退两臂：防御性归一，当前被 `command_hotkey` 优先臂遮蔽。
    assert!(
        APP_SRC.contains("hud::CommandAction::Build => InputAction::Hotkey('b'),"),
        "reason=hud_build_compat_normalized"
    );
    assert!(
        APP_SRC.contains("hud::CommandAction::Train => InputAction::Hotkey('t'),"),
        "reason=hud_train_compat_normalized"
    );
    // 四处不得再直连合成段动作（A 组夹具变体仅保留在 `input.rs`）。
    assert!(
        !APP_SRC.contains("report_input(InputAction::Train)"),
        "reason=no_direct_train_report"
    );
    assert!(
        !APP_SRC.contains("report_input(InputAction::Build)"),
        "reason=no_direct_build_report"
    );
    assert!(
        !APP_SRC.contains("=> InputAction::Train,") && !APP_SRC.contains("=> InputAction::Build,"),
        "reason=no_direct_compat_action_mapping"
    );
    // 元断言：既有 `KeyM` 归一形态仍在，证明源码断言针对真实映射表而非空文本。
    assert!(
        APP_SRC.contains("self.report_input(InputAction::Hotkey('m'));"),
        "reason=existing_keym_hotkey_unchanged"
    );
}

// ---------------------------------------------------------------------------
// 1.2 / D3：B/T 归一链路目标命中 FNV 定义、两级 chords、Main 卡空命令
// ---------------------------------------------------------------------------

#[test]
fn hotkey_b_opens_build_submenu_and_build_targets_hit_definitions() {
    let fx = fixture();
    let mut state = input(&fx);
    select_all(&mut state, &fx);
    // `B` 打开建造子菜单：入栈、当前卡切到 `Build`、不生成命令（R13.3）。
    let open = apply(&mut state, InputAction::Hotkey('b'), &fx);
    assert!(open.is_empty(), "reason=open_build_menu_emits_no_command");
    assert_eq!(state.current_card(), CardId::Build, "reason=build_submenu");
    assert_eq!(state.submenu_depth(), 1, "reason=stack_pushed");
    // 第二键列表全部命中注入定义且为建筑（`is_building: true`）。
    let unit_keys: BTreeSet<DefId> = fx.defs.units().keys().copied().collect();
    let build_targets: Vec<DefId> = fx
        .catalog
        .key_actions(CardId::Build)
        .into_values()
        .filter_map(|command| match command {
            CardCommand::TrainUnit {
                unit_def,
                is_building: true,
            } => Some(unit_def),
            _ => None,
        })
        .collect();
    assert!(!build_targets.is_empty(), "reason=build_menu_has_targets");
    assert!(
        build_targets
            .iter()
            .all(|def_id| unit_keys.contains(def_id)),
        "reason=all_build_targets_hit_fnv_definitions"
    );
    // 第二键 `A` 选祭坛：转放置态、目标命中定义且为建筑。
    let pick = apply(&mut state, InputAction::Hotkey('a'), &fx);
    assert!(pick.is_empty(), "reason=placement_emits_no_command");
    let placement = state.placement().expect("reason=placement_set");
    assert!(placement.is_building, "reason=build_slot_is_building");
    assert!(
        fx.defs.units().contains_key(&placement.unit_def),
        "reason=placement_target_hits_fnv_definitions id={}",
        placement.unit_def
    );
    // 左键定点才产出既有 `Train { is_building: true }`，目标仍命中定义。
    let place = apply(&mut state, InputAction::AimPoint([900.0, 600.0]), &fx);
    assert_eq!(place.len(), 1, "reason=one_train_on_place");
    assert!(train_targets_hit_definitions(&place, &fx.defs));
    // `trained_def_ids()` 非空且为键子集（12 格目标全部来自注入定义）。
    let trained = fx.catalog.trained_def_ids();
    assert!(!trained.is_empty(), "reason=trained_ids_non_empty");
    assert!(
        trained.iter().all(|def_id| unit_keys.contains(def_id)),
        "reason=trained_ids_are_definition_subset"
    );
}

#[test]
fn hotkey_t_opens_train_submenu_and_train_target_hits_definitions() {
    let fx = fixture();
    let mut state = input(&fx);
    // 只框选建筑实体（Producer 卡）：`T` 开训练子菜单、`F` 训练士兵。
    select_only(&mut state, &fx, [600.0, 600.0], [640.0, 640.0]);
    let open = apply(&mut state, InputAction::Hotkey('t'), &fx);
    assert!(open.is_empty(), "reason=open_train_menu_no_command");
    assert_eq!(state.current_card(), CardId::Train, "reason=train_submenu");
    let train = apply(&mut state, InputAction::Hotkey('f'), &fx);
    assert_eq!(train.len(), 1, "reason=one_train_command");
    let unit_def = train_unit_defs(&train)
        .into_iter()
        .next()
        .expect("reason=train_command_has_target");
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
}

/// D3 专属断言（spec「未绑定字母显式不生成命令」）：`Main` 卡键表无
/// `b`/`t` 绑定，归一后按 B/T 显式返回空命令、不静默降级、不产 `Train`。
#[test]
fn main_card_b_t_emit_no_commands() {
    let fx = fixture();
    let mut state = input(&fx);
    // 只框选普通战斗单位，派生 `Main` 卡。
    select_only(&mut state, &fx, [400.0, 400.0], [440.0, 440.0]);
    assert_eq!(state.current_card(), CardId::Main, "reason=main_card");
    let keys = state.key_actions();
    assert!(!keys.contains_key(&'b'), "reason=main_card_has_no_b");
    assert!(!keys.contains_key(&'t'), "reason=main_card_has_no_t");
    for key in ['b', 't'] {
        let commands = apply(&mut state, InputAction::Hotkey(key), &fx);
        assert!(
            commands.is_empty(),
            "reason=main_card_hotkey_emits_no_command key={key}"
        );
        assert!(
            train_unit_defs(&commands).is_empty(),
            "reason=main_card_hotkey_emits_no_train key={key}"
        );
        assert!(
            state.placement().is_none(),
            "reason=main_card_hotkey_emits_no_placement key={key}"
        );
    }
    assert_eq!(
        state.current_card(),
        CardId::Main,
        "reason=card_unchanged_after_unbound_keys"
    );
}

#[test]
fn keybt_chain_two_instances_are_identical() {
    let fx = fixture();
    let run = || {
        let mut state = input(&fx);
        select_all(&mut state, &fx);
        apply(&mut state, InputAction::Hotkey('b'), &fx);
        apply(&mut state, InputAction::Hotkey('a'), &fx);
        apply(&mut state, InputAction::AimPoint([900.0, 600.0]), &fx)
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "reason=same_inputs_same_commands");
    assert!(
        train_targets_hit_definitions(&a, &fx.defs),
        "reason=commands_hit_fnv_definitions"
    );
}

// ---------------------------------------------------------------------------
// 1.3 形态①反向验证（CODEBUDDY.md §5）：缺陷态回退直连动作必失败
// ---------------------------------------------------------------------------

/// 缺陷态：把物理键映射回退为直连 `InputAction::Build`，真经
/// `InputState::apply` 产出 `unit_def: 4` 合成段常量（`input.rs` 兼容
/// 动作分支），判据「目标命中当前对局定义」必失败；正式归一态必通过。
/// 元断言证明缺陷态目标确为外来合成段键、判据非恒真。
#[test]
fn reverse_validation_direct_build_action_misses_fnv_definitions() {
    let fx = fixture();
    // 元断言：合成段常量 `4` 不在 FNV 键集合内，缺陷态目标确为外来键。
    assert!(
        !fx.defs.units().contains_key(&4),
        "reason=synthetic_def_not_in_fnv_definitions"
    );

    // 正式态：`Hotkey('b')` 两级 chords → 放置 → 定点，目标命中定义。
    let mut formal = input(&fx);
    select_all(&mut formal, &fx);
    apply(&mut formal, InputAction::Hotkey('b'), &fx);
    apply(&mut formal, InputAction::Hotkey('a'), &fx);
    let placed = apply(&mut formal, InputAction::AimPoint([900.0, 600.0]), &fx);
    assert!(
        train_targets_hit_definitions(&placed, &fx.defs),
        "reason=formal_normalized_chain_hits_definitions"
    );

    // 缺陷态：直连 `InputAction::Build`，经同一 `apply` 真实路径产命令。
    let mut broken = input(&fx);
    select_all(&mut broken, &fx);
    let defect = apply(&mut broken, InputAction::Build, &fx);
    let defect_targets = train_unit_defs(&defect);
    assert_eq!(
        defect_targets,
        vec![4],
        "reason=defect_state_produces_synthetic_def_4"
    );
    assert!(
        !train_targets_hit_definitions(&defect, &fx.defs),
        "reason=defect_state_must_fail_the_same_assertion"
    );
    // 元断言：正式态仍通过同一判据，证明缺陷被抓出而非判据失效。
    assert!(
        train_targets_hit_definitions(&placed, &fx.defs),
        "reason=formal_still_passes_meta_assertion"
    );
}

// ---------------------------------------------------------------------------
// 1.4 R1.4 分层过滤不退化
// ---------------------------------------------------------------------------

#[test]
fn keybt_chain_emits_no_move_and_r14_filter_survives() {
    let fx = fixture();
    let mut state = input(&fx);
    select_all(&mut state, &fx);
    // `b`/`t` 归一链路只产训练 / 建造 / 子菜单命令，命令面不含 `Move`。
    let mut chained = apply(&mut state, InputAction::Hotkey('b'), &fx);
    chained.extend(apply(&mut state, InputAction::Hotkey('a'), &fx));
    chained.extend(apply(
        &mut state,
        InputAction::AimPoint([900.0, 600.0]),
        &fx,
    ));
    assert!(
        chained.iter().all(|command| !matches!(
            command,
            ClientCommand::Simulation(Command {
                kind: CommandKind::Move { .. },
                ..
            })
        )),
        "reason=keybt_chain_emits_no_move"
    );
    // 键盘 `M` 仍经 R1.4 过滤：用全新状态（`b`/`t` 已把上一状态推入
    // `Build` 子卡，其键表无 `m` 绑定），只有可移动单位生成 `Move`，建筑不生成。
    let mut fresh = input(&fx);
    select_all(&mut fresh, &fx);
    let aim = apply(&mut fresh, InputAction::Hotkey('m'), &fx);
    assert!(aim.is_empty(), "reason=move_aim_is_presentation_only");
    let moves = apply(&mut fresh, InputAction::AimPoint([900.0, 600.0]), &fx);
    let movers: BTreeSet<u64> = ground_command_entities(&moves).into_iter().collect();
    let movable: BTreeSet<u64> = [UNIT_A, UNIT_B].into_iter().collect();
    assert_eq!(movers, movable, "reason=only_movable_units_move");
    assert!(!movers.contains(&HALL), "reason=hall_must_not_move");
}
