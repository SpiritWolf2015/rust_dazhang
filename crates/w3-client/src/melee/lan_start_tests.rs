//! 联机 Melee 开局装配层零资产回归（不读本机导出）。
//!
//! 覆盖命令数与席位、独立固定 `Sequence` 段、FNV `DefId` 键集合、冻结坐标
//! 确定性、显式失败，以及 `CODEBUDDY.md §5` 形态①「改坏验红」元断言：
//! 缺陷态（`unit_def=0` / `Sequence` 撞既有段 / 坐标篡改 / 退回导出尺度
//! 或二次投影）必使判据失败；冻结边界投影后坐标落静态世界冻结范围
//! （`WORLD_SCALE` 推导 ±129）。

use std::collections::BTreeSet;

use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{Command, CommandKind, EntityView, Frame, FrozenDefinitions, SimFixed, UnitDef};
use w3_render::{Model, ModelLibrary};

use crate::faction::FactionSelection;
use crate::runtime_models::{
    DerivedPlacementSources, ENTITY_MODEL_KEYS, LAN_OPENING_SEAT_KEYS, RuntimeModelPlan,
    bind_opening_entities,
};

use super::*;

/// 静态世界冻结范围：`129` 格 × 2 世界单位（`WORLD_SCALE` 推导），Q47.16 raw。
const STATIC_WORLD_BOUND_RAW: i64 = 129 * w3_core::SCALE;

fn within_static_world(value: SimFixed) -> bool {
    value.raw().saturating_abs() <= STATIC_WORLD_BOUND_RAW
}

/// 动态实体在世界单位下的保守水平半跨度（`[待核]` 表现层参数）。
///
/// 由本机导出 glTF 的实体 geoset 跨度离线量测：当前动态单位总放大
/// `MODEL_DISPLAY_SCALE × ENTITY_DISPLAY_SCALE = 1.2`（FOV35 联动校准后的
/// `MODEL_DISPLAY_SCALE`），即 `s = MODEL_WORLD_SCALE × 1.2 = 3/160`；
/// `peasant` 水平足迹约 `2.4 × 1.3` → 保守 `(2, 1)`；`town-hall`
/// 主体水平足迹约 `6.8 × 6.9` → `(4, 4)`。旧 `(3, 2)` / `(6, 6)` 是
/// `MODEL_DISPLAY_SCALE=2` 时代的量测，随 FOV 联动已失效，须同步重标。
/// 只作表现层不重叠判据，MUST NOT 进权威状态 / 哈希 / 快照。
const WORKER_HALF_EXTENT: (i64, i64) = (2, 1);
const HALL_HALF_EXTENT: (i64, i64) = (4, 4);

/// `WORKER_OFFSETS` 经 `COORDINATE_DIVISOR` 投影后的世界单位中心（纯整数）。
fn offset_world_centers(offsets: &[(i64, i64); 5]) -> Vec<(i64, i64)> {
    offsets
        .iter()
        .map(|&(dx, dy)| (dx / COORDINATE_DIVISOR, dy / COORDINATE_DIVISOR))
        .collect()
}

/// AABB 判据：主城 + 5 农民任意两者至少在一个轴上**严格**分离（不重叠）。
fn cluster_not_overlapping(centers: &[(i64, i64)]) -> bool {
    if centers.len() != WORKER_OFFSETS.len() {
        return false;
    }
    let mut boxes = vec![((0, 0), HALL_HALF_EXTENT)];
    boxes.extend(centers.iter().map(|&center| (center, WORKER_HALF_EXTENT)));
    boxes.iter().enumerate().all(|(i, (a, ha))| {
        boxes.iter().enumerate().all(|(j, (b, hb))| {
            i == j || (a.0 - b.0).abs() >= ha.0 + hb.0 || (a.1 - b.1).abs() >= ha.1 + hb.1
        })
    })
}

/// 投影判据：全部开局 Spawn 坐标 MUST 与静态世界 / 相机 / 鼠标同一空间。
fn projected_space_criterion(commands: &[Command]) -> bool {
    !commands.is_empty()
        && commands.iter().all(|command| match command.kind {
            CommandKind::Spawn { x, y, .. } => within_static_world(x) && within_static_world(y),
            _ => false,
        })
}

fn placement(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
    UnitPlacement {
        type_id: type_id.to_string(),
        variation: 0,
        position: Position3 { x, y, z: 0.0 },
        angle: 0.0,
        owner,
        flags: 0,
        creation_number,
    }
}

fn fixture_map(units: Vec<UnitPlacement>) -> ParsedMap {
    ParsedMap {
        heightfield: TerrainHeightfield {
            tilepoint_width: 2,
            tilepoint_height: 2,
            map_width: 1,
            map_height: 1,
            center_offset: None,
            main_tileset: None,
            main_tileset_name: None,
            ground_tilesets: Vec::new(),
            cliff_tilesets: Vec::new(),
            tile_size: None,
            heights: vec![0.0; 4],
            ground_textures: Vec::new(),
            ground_variations: Vec::new(),
            cliff_textures: Vec::new(),
            cliff_variations: Vec::new(),
            layer_heights: Vec::new(),
            water_heights: Vec::new(),
            flags_packed: Vec::new(),
        },
        units,
        doodads: Vec::new(),
    }
}

/// 模拟真实导出 schema 的两个 `sloc`；摆放顺序刻意打乱以验稳定序。
fn start_map() -> ParsedMap {
    fixture_map(vec![
        placement("sloc", 1, 4672.0, 2944.0, 48),
        placement("ngol", 12, -5632.0, 2944.0, 9),
        placement("sloc", 0, -5184.0, 2944.0, 7),
    ])
}

fn unit_def(speed_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

/// 当前对局 FNV 定义键集合（`p20` 方案 B：`definition_id("htow")` / `("hpea")`）。
fn fnv_definitions() -> FrozenDefinitions {
    FrozenDefinitions::new(
        vec![
            (w3_app::definition_id(TOWN_HALL_ID), unit_def(0)),
            (w3_app::definition_id(WORKER_ID), unit_def(2)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("lan_start tests: reason=valid_definitions")
}

fn frozen(export: f64) -> SimFixed {
    SimFixed::from_raw(
        w3_app::freeze_f64(export)
            .expect("lan_start tests: reason=valid_frozen_coordinate")
            .raw()
            / COORDINATE_DIVISOR,
    )
}

fn bounds() -> (SimFixed, SimFixed) {
    (
        SimFixed::from_int(3).expect("lan_start tests: reason=bounded_speed"),
        SimFixed::from_int(10).expect("lan_start tests: reason=bounded_range"),
    )
}

/// 独立构造的判据真值（不调用被测函数），用于形态①元断言与 A-B 对照。
fn expected_commands() -> Vec<Command> {
    let (speed, attack_range) = bounds();
    let hall = w3_app::definition_id(TOWN_HALL_ID);
    let worker = w3_app::definition_id(WORKER_ID);
    let mut commands = Vec::new();
    for (index, (player, x, y)) in [(1u8, -5184.0, 2944.0), (2u8, 4672.0, 2944.0)]
        .into_iter()
        .enumerate()
    {
        let base = MELEE_START_SEQUENCE_BASE + index as u32 * COMMANDS_PER_SEAT;
        let hx = frozen(x);
        let hy = frozen(y);
        commands.push(Command::new(
            Frame::new(0),
            player,
            base,
            CommandKind::Spawn {
                x: hx,
                y: hy,
                hp: 100,
                speed,
                attack_damage: 10,
                attack_range,
                unit_def: hall,
                facing: 0,
            },
        ));
        for (slot, &(dx, dy)) in WORKER_OFFSETS.iter().enumerate() {
            let ox = SimFixed::from_int(dx / COORDINATE_DIVISOR)
                .expect("lan_start tests: reason=bounded_offset_x");
            let oy = SimFixed::from_int(dy / COORDINATE_DIVISOR)
                .expect("lan_start tests: reason=bounded_offset_y");
            commands.push(Command::new(
                Frame::new(0),
                player,
                base + 1 + slot as u32,
                CommandKind::Spawn {
                    x: hx
                        .checked_add(ox)
                        .expect("lan_start tests: reason=bounded_sum_x"),
                    y: hy
                        .checked_add(oy)
                        .expect("lan_start tests: reason=bounded_sum_y"),
                    hp: 100,
                    speed,
                    attack_damage: 10,
                    attack_range,
                    unit_def: worker,
                    facing: 0,
                },
            ));
        }
    }
    commands
}

fn injection_sequences() -> BTreeSet<(u8, u32)> {
    w3_app::inject_map(&start_map())
        .expect("lan_start tests: reason=valid_injection")
        .spawn_commands
        .iter()
        .map(|command| (command.player_id, command.sequence))
        .collect()
}

/// 正式态判据：逐字节等于独立真值 + 固定段 / FNV 键 / 席位 / 命令形态守卫。
fn criterion(
    commands: &[Command],
    defs: &FrozenDefinitions,
    injection: &BTreeSet<(u8, u32)>,
) -> bool {
    let mut seen = BTreeSet::new();
    let players: BTreeSet<u8> = commands.iter().map(|command| command.player_id).collect();
    commands == expected_commands().as_slice()
        && players == BTreeSet::from([1, 2])
        && commands
            .iter()
            .all(|command| command.execute_frame == Frame::new(0))
        && commands.iter().all(|command| {
            command.sequence >= MELEE_START_SEQUENCE_BASE
                && command.sequence < crate::melee::lan_setup::SET_AI_SEQUENCE
        })
        && commands
            .iter()
            .all(|command| !injection.contains(&(command.player_id, command.sequence)))
        && commands
            .iter()
            .all(|command| seen.insert((command.player_id, command.sequence)))
        && commands.iter().all(|command| match command.kind {
            CommandKind::Spawn { x, y, unit_def, .. } => {
                defs.units().contains_key(&unit_def)
                    && within_static_world(x)
                    && within_static_world(y)
            }
            _ => false,
        })
}

#[test]
fn melee_start_commands_cover_two_seats_with_fnv_defs_and_fixed_segment() {
    let defs = fnv_definitions();
    let injection = injection_sequences();
    let commands = melee_start_commands(&start_map(), &defs)
        .expect("lan_start tests: reason=valid_start_commands");
    assert!(criterion(&commands, &defs, &injection));
    assert_eq!(commands.len(), 2 * COMMANDS_PER_SEAT as usize);
    let halls = commands
        .iter()
        .filter(|command| matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == w3_app::definition_id(TOWN_HALL_ID)))
        .count();
    assert_eq!(halls, 2);
    for player in [1u8, 2u8] {
        assert_eq!(
            commands
                .iter()
                .filter(|command| command.player_id == player)
                .count(),
            COMMANDS_PER_SEAT as usize
        );
    }
    // 不生成 `Move`；`R1.4` 可移动性过滤仍由内核既有分发路径承担。
    assert!(
        commands
            .iter()
            .all(|command| matches!(command.kind, CommandKind::Spawn { .. }))
    );
}

#[test]
fn melee_start_commands_are_deterministic_and_order_independent() {
    let defs = fnv_definitions();
    let mut reordered = start_map();
    reordered.units.reverse();
    let first =
        melee_start_commands(&start_map(), &defs).expect("lan_start tests: reason=first_valid");
    let second =
        melee_start_commands(&start_map(), &defs).expect("lan_start tests: reason=second_valid");
    let third =
        melee_start_commands(&reordered, &defs).expect("lan_start tests: reason=reordered_valid");
    assert_eq!(first, second);
    assert_eq!(first, third);
    assert_eq!(first, expected_commands());
    // 冻结坐标与 `inject_map` 同边界（整数投影只由装配层常量决定）。
    assert_eq!(
        frozen(-5184.0).raw(),
        -5184 * w3_core::SCALE / COORDINATE_DIVISOR
    );
}

#[test]
fn melee_start_commands_reject_missing_sloc() {
    let error = melee_start_commands(&fixture_map(vec![]), &fnv_definitions())
        .expect_err("lan_start tests: reason=missing_sloc_must_fail");
    assert!(error.contains("reason=start_location_count_invalid"));
    assert!(error.contains("count=0"));
}

#[test]
fn melee_start_commands_reject_missing_definition() {
    let error = melee_start_commands(&start_map(), &FrozenDefinitions::empty())
        .expect_err("lan_start tests: reason=missing_definition_must_fail");
    assert!(error.contains("reason=unit_def_not_in_definitions"));
    assert!(error.contains("key=htow"));
    assert!(error.contains(&format!("def_id={}", w3_app::definition_id(TOWN_HALL_ID))));
}

#[test]
fn melee_start_commands_reject_invalid_frozen_coordinate() {
    let map = fixture_map(vec![placement("sloc", 0, f64::NAN, 2944.0, 7)]);
    let error = melee_start_commands(&map, &fnv_definitions())
        .expect_err("lan_start tests: reason=invalid_coordinate_must_fail");
    assert!(error.contains("reason=invalid_start_x"));
    assert!(error.contains("index=0"));
}

#[test]
fn melee_start_commands_reject_duplicate_seat() {
    let map = fixture_map(vec![
        placement("sloc", 0, -5184.0, 2944.0, 7),
        placement("sloc", 0, -5000.0, 2944.0, 8),
    ]);
    let error = melee_start_commands(&map, &fnv_definitions())
        .expect_err("lan_start tests: reason=duplicate_seat_must_fail");
    assert!(error.contains("reason=duplicate_start_slot"));
    assert!(error.contains("slot=0"));
}

#[test]
fn defect_state_fails_start_criterion() {
    let defs = fnv_definitions();
    let injection = injection_sequences();
    let formal = melee_start_commands(&start_map(), &defs)
        .expect("lan_start tests: reason=valid_start_commands");
    assert!(criterion(&formal, &defs, &injection));
    // 元断言：判据非恒真。
    assert!(!criterion(&[], &defs, &injection));

    // 缺陷态 1：`unit_def` 改成合成整数 0（p20 方案 B 前的旧口径）。
    let mut zero_def = formal.clone();
    if let CommandKind::Spawn { unit_def, .. } = &mut zero_def[0].kind {
        *unit_def = 0;
    }
    assert_ne!(zero_def, formal);
    assert!(
        !criterion(&zero_def, &defs, &injection),
        "reason=synthetic_def_id_must_fail_criterion"
    );

    // 缺陷态 2：`Sequence` 撞 `injection.spawn_commands` 的 `index+1` 段。
    let mut collided = formal.clone();
    collided[0].sequence = 1;
    assert_ne!(collided, formal);
    assert!(
        !criterion(&collided, &defs, &injection),
        "reason=sequence_collision_must_fail_criterion"
    );

    // 缺陷态 3：坐标偏离冻结真值（非确定性偏移）。
    let mut shifted = formal.clone();
    if let CommandKind::Spawn { x, .. } = &mut shifted[1].kind {
        *x = x
            .checked_add(SimFixed::from_int(1).expect("bounded shift"))
            .expect("bounded shift");
    }
    assert_ne!(shifted, formal);
    assert!(
        !criterion(&shifted, &defs, &injection),
        "reason=coordinate_tamper_must_fail_criterion"
    );

    // 正式态仍通过（元断言防退化）。
    assert!(criterion(&formal, &defs, &injection));
}

/// 显式构造「未投影的导出尺度」缺陷态：摆放坐标放大 64 倍。
fn unprojected_placements(commands: &[Command]) -> Vec<Command> {
    commands
        .iter()
        .map(|command| {
            let mut defect = *command;
            if let CommandKind::Spawn { x, y, .. } = &mut defect.kind {
                *x = SimFixed::from_raw(x.raw() * COORDINATE_DIVISOR);
                *y = SimFixed::from_raw(y.raw() * COORDINATE_DIVISOR);
            }
            defect
        })
        .collect()
}

#[test]
fn injected_placements_are_already_in_static_world_space() {
    let injection =
        w3_app::inject_map(&start_map()).expect("lan_start tests: reason=valid_injection");
    // 正式态：注入批已在冻结边界投影，与静态世界 / 相机 / 鼠标同尺度。
    assert!(projected_space_criterion(&injection.spawn_commands));
    assert!(!projected_space_criterion(&[]));
    // 元断言：缺陷态「退回导出尺度」确实落在静态世界之外，判据非恒真。
    let defect = unprojected_placements(&injection.spawn_commands);
    assert_ne!(defect, injection.spawn_commands);
    assert!(!projected_space_criterion(&defect));

    let validated = validate_opening_placements(&injection.spawn_commands)
        .expect("lan_start tests: reason=valid_placements");
    assert_eq!(validated.len(), injection.spawn_commands.len());
    assert!(projected_space_criterion(&validated));
    for (before, after) in injection.spawn_commands.iter().zip(validated.iter()) {
        assert_eq!(before.execute_frame, after.execute_frame);
        assert_eq!(before.player_id, after.player_id);
        assert_eq!(before.sequence, after.sequence);
        assert_eq!(before.arrival(), after.arrival());
        let (
            CommandKind::Spawn {
                x: before_x,
                y: before_y,
                ..
            },
            CommandKind::Spawn {
                x: after_x,
                y: after_y,
                ..
            },
        ) = (before.kind, after.kind)
        else {
            panic!("lan_start tests: reason=spawn_kind_expected");
        };
        // 装配层 MUST NOT 二次投影：坐标与冻结初值、`unit_def` 一字不动。
        assert_eq!(after_x.raw(), before_x.raw());
        assert_eq!(after_y.raw(), before_y.raw());
        assert_eq!(after, before, "reason=no_second_projection");
    }
    // 正式态与新增开局命令在同一空间，且不与独立固定 `Sequence` 段相撞。
    let defs = fnv_definitions();
    let start = melee_start_commands(&start_map(), &defs)
        .expect("lan_start tests: reason=valid_start_commands");
    assert!(projected_space_criterion(&start));
    assert!(criterion(&start, &defs, &injection_sequences()));
    let injected: BTreeSet<(u8, u32)> = validated
        .iter()
        .map(|command| (command.player_id, command.sequence))
        .collect();
    assert!(
        start
            .iter()
            .all(|command| !injected.contains(&(command.player_id, command.sequence)))
    );
}

/// 零资产烘焙键集合：与 `model_assembly.rs` 烘焙 `entity_models` 同一张键表
/// （`w3_content::ENTITY_MODEL_FILES`），不读本机导出、不入库任何资产。
fn entity_model_key_set() -> BTreeSet<String> {
    w3_content::ENTITY_MODEL_FILES
        .iter()
        .map(|(key, _)| (*key).to_string())
        .collect()
}

/// 与 `examples/lan_melee.rs` 相同的装配层只读绑定（零资产 fixture）：
/// `default` 兜底 + 18 键占位 + 两席位段绑定 + owner=0 开局席位补齐。
fn lan_model_library() -> ModelLibrary {
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    let plan = RuntimeModelPlan::from_faction(FactionSelection::default());
    plan.bind_seats(&mut library);
    let keys = LAN_OPENING_SEAT_KEYS;
    library.bind_seat(0, keys.unit, keys.building);
    library
}

/// 只读实体视图：`owner` 与 `speed` 是段模型键解析的两个只读特征。
fn seat_entity(owner: u8, speed: i64) -> EntityView {
    EntityView {
        id: u64::from(owner) * 16 + 1,
        x: 0,
        y: 0,
        facing: 0,
        speed,
        hp: 100,
        owner,
        alive: true,
        has_target: false,
    }
}

/// 判据：owner=0 / owner=1 与 `speed==0`（建筑）/ `speed!=0`（单位）四类
/// 都命中非 `"default"` 的真实段键、无显式回退原因，且键同时落在
/// `ENTITY_MODEL_KEYS` 与烘焙 `entity_models` 键集合内。
fn lan_binding_criterion(library: &ModelLibrary, baked: &BTreeSet<String>) -> bool {
    [0u8, 1u8].into_iter().all(|owner| {
        [0i64, 2i64].into_iter().all(|speed| {
            let resolution = library.resolve_with_reason(&seat_entity(owner, speed));
            let Some(key) = resolution.key.as_deref() else {
                return false;
            };
            resolution.reason.is_none()
                && key != "default"
                && ENTITY_MODEL_KEYS.contains(&key)
                && baked.contains(key)
        })
    })
}

/// 联机入口必须装配席位段绑定与本席精确开局绑定、不弹选族 overlay、
/// 不改 FNV 单路径目录，且真实烘焙网格仍注入同一呈现管线；握手只走
/// 唯一合法路径，本席视角由本席派生而非固定 owner=0。
fn lan_example_binds_segments(src: &str) -> bool {
    src.contains("RuntimeModelPlan::from_faction(")
        && src.contains(".bind_seats(&mut library)")
        && src.contains("library.bind_seat(SEAT_ONE, one.unit, one.building)")
        && src.contains("library.bind_seat(SEAT_TWO, two.unit, two.building)")
        && src.contains("bind_classic_opening_entities(")
        && src.contains(".with_start_locations(start_locations)")
        && src.contains(".with_entity_models(real_map.entity_models)")
        && src.contains(".with_command_catalog(catalog)")
        && src.contains(".with_classic_binding_source(")
        && src.contains("ClientSession::with_melee(")
        && src.contains("send_melee_hello()")
        && src.contains("ReadyClaim::new(")
        && src.contains("verify_opening(")
        && src.contains(".with_local_seat(seat, Some(focus))")
        && !src.contains("with_faction_selection")
        && !src.contains("with_fog_local_player(0)")
}

#[test]
fn lan_opening_model_bindings_resolve_real_segment_keys() {
    let library = lan_model_library();
    let baked = entity_model_key_set();
    assert!(lan_binding_criterion(&library, &baked));
    // owner=0 是 `sloc` owner 投影席位（相机 OPENING_PAN 对准己方），
    // `speed==0` 主城 / `speed!=0` 农民分别命中真实 glTF 网格键。
    assert_eq!(
        library
            .resolve_with_reason(&seat_entity(0, 0))
            .key
            .as_deref(),
        Some(LAN_OPENING_SEAT_KEYS.building)
    );
    assert_eq!(
        library
            .resolve_with_reason(&seat_entity(0, 2))
            .key
            .as_deref(),
        Some(LAN_OPENING_SEAT_KEYS.unit)
    );
    assert!(ENTITY_MODEL_KEYS.contains(&LAN_OPENING_SEAT_KEYS.unit));
    assert!(ENTITY_MODEL_KEYS.contains(&LAN_OPENING_SEAT_KEYS.building));
    assert!(baked.contains(LAN_OPENING_SEAT_KEYS.unit));
    assert!(baked.contains(LAN_OPENING_SEAT_KEYS.building));
    // owner=1 由 `bind_seats` 覆盖，段代表键同样在两张键表内。
    let plan = RuntimeModelPlan::from_faction(FactionSelection::default());
    let keys = plan.seat_keys(1).expect("lan model tests: reason=seat_one");
    assert_eq!(
        library
            .resolve_with_reason(&seat_entity(1, 0))
            .key
            .as_deref(),
        Some(keys.building)
    );
    assert_eq!(
        library
            .resolve_with_reason(&seat_entity(1, 2))
            .key
            .as_deref(),
        Some(keys.unit)
    );
    assert!(ENTITY_MODEL_KEYS.contains(&keys.unit));
    assert!(ENTITY_MODEL_KEYS.contains(&keys.building));
    // 生产入口本身带同一装配，源码判据经 `include_str!` 只读复核。
    assert!(lan_example_binds_segments(include_str!("lan_launch.rs")));
}

#[test]
fn lan_defect_state_fails_model_binding_criterion() {
    let baked = entity_model_key_set();
    let formal = lan_model_library();
    assert!(lan_binding_criterion(&formal, &baked));

    // 缺陷态 1：不调 `bind_seats`（旧入口只有 default 程序化几何），
    // 两类席位四类实体全部回落 `"default"` 且带可诊断原因。
    let mut no_seats = ModelLibrary::default();
    no_seats.insert("default", Model::default());
    assert!(
        !lan_binding_criterion(&no_seats, &baked),
        "reason=missing_bind_seats_must_fail"
    );
    assert_eq!(
        no_seats
            .resolve_with_reason(&seat_entity(0, 0))
            .key
            .as_deref(),
        Some("default")
    );

    // 缺陷态 2：只调 `bind_seats`，漏掉席 1 / 2 的人族开局键补齐；
    // 旧 owner=0 固定席位补齐已由 `with_local_seat` 的本席派生取代。
    let mut no_opening_seat = ModelLibrary::default();
    no_opening_seat.insert("default", Model::default());
    RuntimeModelPlan::from_faction(FactionSelection::default()).bind_seats(&mut no_opening_seat);
    assert_ne!(
        no_opening_seat.seat(0).map(|seat| seat.unit_key.as_str()),
        formal.seat(0).map(|seat| seat.unit_key.as_str())
    );
    assert!(
        !lan_binding_criterion(&no_opening_seat, &baked),
        "reason=missing_opening_seat_binding_must_fail"
    );

    // 缺陷态 3 / 4：生产入口去掉任一绑定，或改走会弹选族 overlay 的入口。
    let src = include_str!("lan_launch.rs");
    assert!(lan_example_binds_segments(src));
    let no_bind = src.replace(".bind_seats(&mut library)", "");
    assert!(!lan_example_binds_segments(&no_bind));
    let no_seat_two = src.replace("library.bind_seat(SEAT_TWO, two.unit, two.building)", "");
    assert!(!lan_example_binds_segments(&no_seat_two));
    // 缺陷态 3'：去掉本席派生，退回旧的固定 owner=0 迷雾视角（C1）。
    let no_local_seat = src.replace(
        ".with_local_seat(seat, Some(focus))",
        ".with_fog_local_player(0)",
    );
    assert_ne!(no_local_seat, src, "替换必须真的改到源码");
    assert!(
        !lan_example_binds_segments(&no_local_seat),
        "reason=fixed_owner_zero_defect_must_fail"
    );
    // 缺陷态 3''：去掉 `bind_classic_opening_entities` 的 frame-0 精确
    // `EntityId → key` 绑定，主城会按 `speed>0` 被段绑定误判成农民。
    let no_exact = src.replace("bind_classic_opening_entities(", "");
    assert_ne!(no_exact, src, "替换必须真的改到源码");
    assert!(!lan_example_binds_segments(&no_exact));
    let overlay = src.replace(
        ".with_entity_models(real_map.entity_models)",
        ".with_faction_selection(FactionSelection::default())",
    );
    assert!(!lan_example_binds_segments(&overlay));

    // 正式态仍通过（元断言防退化）。
    assert!(lan_example_binds_segments(src));
    assert!(lan_binding_criterion(&formal, &baked));
}

/// 旧偏移（退回改动前）仅隔 4–6 世界单位，是本批要修的「一团碎片」。
const LEGACY_WORKER_OFFSETS: [(i64, i64); 5] =
    [(256, 0), (256, 128), (256, -128), (384, 128), (384, -128)];

#[test]
fn opening_cluster_centers_clear_measured_model_footprints() {
    let centers = offset_world_centers(&WORKER_OFFSETS);
    // 现偏移按 `64 导出单位 = 1 世界单位` 落成两列三行的经典量级簇
    // （3–5 tile，相对主城 +6~+10 世界单位）。
    assert_eq!(centers, vec![(6, -3), (6, 0), (6, 3), (10, -3), (10, 3)]);
    assert!(
        cluster_not_overlapping(&centers),
        "reason=worker_centers_must_clear_hall_and_each_other"
    );
    // 形态①元断言：旧偏移 / 全堆原点 / 空簇三种缺陷态判据必失败。
    assert!(
        !cluster_not_overlapping(&offset_world_centers(&LEGACY_WORKER_OFFSETS)),
        "reason=legacy_offsets_must_fail_overlap_criterion"
    );
    assert!(!cluster_not_overlapping(&[(0, 0); 5]));
    assert!(!cluster_not_overlapping(&[]));
    // 拉开间距后其余冻结契约一字不动：命令形态① / 固定段 / FNV DefId /
    // `Frame::new(0)` / `raw/64` 投影与静态世界边界。
    let defs = fnv_definitions();
    let commands = melee_start_commands(&start_map(), &defs)
        .expect("lan_start tests: reason=valid_start_commands");
    assert!(criterion(&commands, &defs, &injection_sequences()));
    assert!(projected_space_criterion(&commands));
    assert_eq!(commands, expected_commands());
    assert_eq!(commands.len(), 2 * COMMANDS_PER_SEAT as usize);
    // 实算世界间距证据：`peasant` 保守半跨度 `(2,1)`，主城 `(4,4)`；
    // 第一列与主城横距 `6`、同列纵距 `3`、两列横距 `4` 逐一不小于
    // 对应半跨度之和，且全部落在约 21 世界单位的水平视野半宽内。
    assert!(6 >= HALL_HALF_EXTENT.0 + WORKER_HALF_EXTENT.0);
    assert!(3 >= 2 * WORKER_HALF_EXTENT.1);
    assert!(4 >= 2 * WORKER_HALF_EXTENT.0);
    let pad = opening_view_pad();
    assert_eq!(pad, [3, 0], "reason=pad_from_same_worker_cluster");
    assert!(
        centers
            .iter()
            .all(|&(x, y)| (x - pad[0]).abs() <= 21 && (y - pad[1]).abs() <= 21),
        "reason=cluster_stays_within_opening_horizontal_half_width"
    );
}

/// 与 `LanOpening::from_injection_with_melee_start` 同构的 frame-0 命令流：
/// 冻结边界已投影的真实摆放 + 派生开局单位，命令序按内核稳定键复排后即
/// `EntityId - 1`（`w3-core` 的 `EntityStore` 从 1 递增分配）。
fn opening_command_stream() -> Vec<Command> {
    let injection =
        w3_app::inject_map(&start_map()).expect("lan_start tests: reason=valid_injection");
    let mut commands =
        validate_opening_placements(&injection.spawn_commands).expect("reason=valid_placements");
    commands.extend(
        melee_start_commands(&start_map(), &fnv_definitions())
            .expect("lan_start tests: reason=valid_start_commands"),
    );
    commands
}

fn opening_bound_entity(id: u64, owner: u8) -> EntityView {
    EntityView {
        id,
        x: 0,
        y: 0,
        facing: 0,
        // frame-0 主城沿用 `inject_map` 的 `speed>0` 占位值，故段绑定会误判。
        speed: 3 * w3_core::SCALE,
        hp: 100,
        owner,
        alive: true,
        has_target: false,
    }
}

/// 主城精确绑定判据：两席位主城命中 `town-hall`、10 个农民命中
/// `peasant`，均无显式回退原因；`EntityId` 按「同一冻结批稳定顺序」与
/// 真实应用后的实体序对齐（P25 由 `sloc` 槽升序映射到席 1 / 2）。
fn opening_exact_binding_criterion(library: &ModelLibrary) -> bool {
    let halls = [
        (3u64, 1u8, LAN_OPENING_SEAT_KEYS.building),
        (9, 2, LAN_OPENING_SEAT_KEYS.building),
    ];
    let mut workers = Vec::new();
    for id in 4..=8u64 {
        workers.push((id, 1u8, LAN_OPENING_SEAT_KEYS.unit));
    }
    for id in 10..=14u64 {
        workers.push((id, 2u8, LAN_OPENING_SEAT_KEYS.unit));
    }
    halls.into_iter().chain(workers).all(|(id, owner, key)| {
        let resolution = library.resolve_with_reason(&opening_bound_entity(id, owner));
        resolution.reason.is_none() && resolution.key.as_deref() == Some(key)
    })
}

#[test]
fn opening_entities_bind_exact_hall_and_worker_keys() {
    let commands = opening_command_stream();
    let mut library = lan_model_library();
    assert_eq!(
        bind_opening_entities(
            &mut library,
            &commands,
            &start_map().units,
            &Default::default(),
            &DerivedPlacementSources::default()
        )
        .expect("lan_start tests: reason=valid_opening_bindings"),
        (12, BTreeSet::from([1, 2]))
    );
    assert!(opening_exact_binding_criterion(&library));
    assert!(lan_binding_criterion(&library, &entity_model_key_set()));

    // 形态①缺陷态：不调 `bind_opening_entities`，主城按 `speed>0` 命中
    // 席位段的单位键（席 1 → `soldier`，席 2 → `orc-grunt`）。
    let mut unbound = lan_model_library();
    assert!(
        !opening_exact_binding_criterion(&unbound),
        "reason=missing_exact_bindings_must_fail_criterion"
    );
    assert_eq!(
        unbound
            .resolve_with_reason(&opening_bound_entity(3, 1))
            .key
            .as_deref(),
        Some("soldier")
    );
    assert_eq!(
        unbound
            .resolve_with_reason(&opening_bound_entity(9, 2))
            .key
            .as_deref(),
        Some("orc-grunt")
    );
    // 显式失败不静默降级：空命令流 / 缺主城命令 MUST 返回英文错误。
    assert!(
        bind_opening_entities(
            &mut unbound,
            &[],
            &[],
            &Default::default(),
            &DerivedPlacementSources::default()
        )
        .expect_err("reason=empty_stream_must_fail")
        .contains("reason=incomplete_opening_bindings")
    );
    let no_hall: Vec<Command> = commands
        .iter()
        .copied()
        .filter(|command| !matches!(command.kind, CommandKind::Spawn { unit_def, .. } if unit_def == w3_app::definition_id(TOWN_HALL_ID)))
        .collect();
    assert!(
        bind_opening_entities(
            &mut unbound,
            &no_hall,
            &[],
            &Default::default(),
            &DerivedPlacementSources::default()
        )
        .expect_err("reason=missing_hall_must_fail")
        .contains("reason=incomplete_opening_bindings")
    );
    // 正式态仍通过（元断言防退化）。
    assert!(opening_exact_binding_criterion(&library));
}

// ---------------------------------------------------------------------------
// 按族开局派生（房间权威槽位 → 冻结定义角色 → 帧 0 批）
// ---------------------------------------------------------------------------

/// 四族角色登记的合成冻结定义：每族一个主城（`is_building`）与一个工人
/// （`is_worker`），`FactionSlot::ALL` 与 `Race` 枚举序一一对应。
/// 纯合成 DefId、零资产，不冒充导出真值（ADR 0001 / 0004）。
fn race_definitions() -> FrozenDefinitions {
    let ids: Vec<w3_core::DefId> = (0..8).map(|index| 1000 + index).collect();
    let units = ids
        .iter()
        .enumerate()
        .map(|(index, &id)| (id, unit_def(if index % 2 == 0 { 0 } else { 2 })))
        .collect();
    let mut roles = std::collections::BTreeMap::new();
    let mut halls = BTreeSet::new();
    for (index, slot) in w3_core::FactionSlot::ALL.iter().enumerate() {
        let hall = ids[index * 2];
        let worker = ids[index * 2 + 1];
        roles.insert(
            hall,
            w3_core::FactionUnitRole {
                slot: *slot,
                is_building: true,
                requires_blight: false,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        );
        roles.insert(
            worker,
            w3_core::FactionUnitRole {
                slot: *slot,
                is_building: false,
                requires_blight: false,
                uprootable: false,
                is_worker: true,
                is_undead: false,
            },
        );
        halls.insert(hall);
    }
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("lan_start tests: reason=valid_race_definitions")
        .with_faction_unit_roles(roles)
        .with_town_hall_upgrade(
            w3_core::TownHallConstants::default(),
            halls,
            std::collections::BTreeMap::new(),
        )
}

/// 四族按角色派生互不相同的 `(主城, 农民)` 键，且都落在定义表内。
#[test]
fn race_start_ids_are_distinct_for_four_races() {
    let defs = race_definitions();
    let mut seen = BTreeSet::new();
    for race in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
        let (hall, worker) = race_start_ids(&defs, race).unwrap();
        assert_ne!(hall, worker, "reason=hall_worker_must_differ race={race:?}");
        assert!(defs.units().contains_key(&hall), "reason=hall_not_in_units");
        assert!(
            defs.units().contains_key(&worker),
            "reason=worker_not_in_units"
        );
        assert!(
            defs.faction_unit_roles()[&worker].is_worker,
            "reason=worker_role_missing"
        );
        assert!(
            seen.insert((hall, worker)),
            "reason=race_ids_must_be_distinct"
        );
    }
    assert_eq!(seen.len(), 4);
}

/// 去掉某族工人角色 / 主城登记 MUST 显式失败，不静默回落人族（改坏验红）。
#[test]
fn missing_race_role_or_hall_fails_explicitly() {
    let defs = race_definitions();
    let (_, orc_worker) = race_start_ids(&defs, Race::Orc).unwrap();
    let mut no_worker = defs.clone();
    let mut roles = no_worker.faction_unit_roles().clone();
    roles.get_mut(&orc_worker).unwrap().is_worker = false;
    no_worker = no_worker.with_faction_unit_roles(roles);
    let error = race_start_ids(&no_worker, Race::Orc).unwrap_err();
    assert!(
        error.contains("reason=race_worker_missing"),
        "error={error}"
    );

    let (human_hall, _) = race_start_ids(&defs, Race::Human).unwrap();
    let mut no_hall = defs.clone();
    let halls: BTreeSet<w3_core::DefId> = no_hall
        .town_hall_defs()
        .iter()
        .copied()
        .filter(|id| *id != human_hall)
        .collect();
    no_hall = no_hall.with_town_hall_upgrade(
        w3_core::TownHallConstants::default(),
        halls,
        std::collections::BTreeMap::new(),
    );
    let error = race_start_ids(&no_hall, Race::Human).unwrap_err();
    assert!(
        error.contains("reason=race_town_hall_missing"),
        "error={error}"
    );
}

/// 按族帧 0 批只换 `unit_def`，席位 / 序号 / 坐标 / 数量口径不变，
/// 且同输入两次派生逐字节一致（两端同源）。
#[test]
fn with_races_frame_zero_keeps_shape_and_is_deterministic() {
    let defs = race_definitions();
    let map = start_map();
    let races = [Race::NightElf, Race::Orc];
    let first = melee_start_commands_with_races(&map, &defs, &races, &[100, 100]).unwrap();
    let second = melee_start_commands_with_races(&map, &defs, &races, &[100, 100]).unwrap();
    assert_eq!(first, second, "reason=two_endpoints_must_match");
    assert_eq!(first.len(), 2 * COMMANDS_PER_SEAT as usize);

    let (hall_a, worker_a) = race_start_ids(&defs, races[0]).unwrap();
    let (hall_b, worker_b) = race_start_ids(&defs, races[1]).unwrap();
    let mut def_ids: BTreeSet<w3_core::DefId> = BTreeSet::new();
    for (index, command) in first.iter().enumerate() {
        match command.kind {
            CommandKind::Spawn { x, y, unit_def, .. } => {
                assert!(within_static_world(x) && within_static_world(y));
                def_ids.insert(unit_def);
                let per_seat = COMMANDS_PER_SEAT as usize;
                let within = index % per_seat;
                let seat = index / per_seat;
                let expected = if within == 0 {
                    if seat == 0 { hall_a } else { hall_b }
                } else if seat == 0 {
                    worker_a
                } else {
                    worker_b
                };
                assert_eq!(unit_def, expected, "reason=race_def_mismatch index={index}");
            }
            _ => panic!("reason=non_spawn_command"),
        }
    }
    assert_eq!(def_ids.len(), 4, "reason=four_race_defs_expected");
    // 形态①元断言：换族后帧 0 批必须变化，防止判据恒真。
    let changed =
        melee_start_commands_with_races(&map, &defs, &[Race::Human, Race::Orc], &[100, 100])
            .unwrap();
    assert_ne!(
        first, changed,
        "reason=changing_race_must_change_frame_zero"
    );
}

/// 房间 handicap 接线到帧 0 权威 `Spawn` 血量初值（形态①改坏验红）。
///
/// 只缩放本席开局实体 `hp`，坐标 / 序号 / 数量 / 定义键逐项不变；
/// 未知档位显式失败，去掉 hp 接线或换错档位必使断言失败。
#[test]
fn handicap_scales_frame_zero_spawn_hp() {
    let defs = race_definitions();
    let map = start_map();
    let races = [Race::Human, Race::Orc];
    let full = melee_start_commands_with_races(&map, &defs, &races, &[100, 100]).unwrap();
    let mixed = melee_start_commands_with_races(&map, &defs, &races, &[100, 75]).unwrap();
    assert_eq!(full.len(), mixed.len());
    let per_seat = COMMANDS_PER_SEAT as usize;
    for (index, (baseline, scaled)) in full.iter().zip(mixed.iter()).enumerate() {
        assert_eq!(baseline.execute_frame, scaled.execute_frame);
        assert_eq!(baseline.player_id, scaled.player_id);
        assert_eq!(baseline.sequence, scaled.sequence);
        let (CommandKind::Spawn { hp: base_hp, .. }, CommandKind::Spawn { hp: scaled_hp, .. }) =
            (baseline.kind, scaled.kind)
        else {
            panic!("reason=non_spawn_command");
        };
        assert_eq!(base_hp, BASE_SPAWN_HP);
        let expected = if index < per_seat { 100 } else { 75 };
        assert_eq!(
            scaled_hp, expected,
            "reason=handicap_seat_mismatch index={index}"
        );
        // 元断言：75% 档必须真的改变权威血量初值。
        if index >= per_seat {
            assert_ne!(base_hp, scaled_hp);
        }
    }
    assert_ne!(
        full, mixed,
        "reason=changing_handicap_must_change_frame_zero"
    );
    assert_eq!(handicap_spawn_hp(&[100, 50]).unwrap(), [100, 50]);
    let error = handicap_spawn_hp(&[100, 60]).unwrap_err();
    assert!(
        error.contains("reason=unknown_handicap_percent"),
        "error={error}"
    );
}
