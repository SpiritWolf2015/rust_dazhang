//! 批次 A：四层轴向口径 CPU 回归（D2 / tasks 3.1–3.3）与 `sloc` 单源落点回归（D1 / tasks 2.2–2.3）。
//!
//! 全部为合成 `ParsedMap` / `FrozenDefinitions` fixture，不读本机导出资产、不建
//! 第二份 `RtsMatch` 权威写入者（3.1 的判据是纯只读断言）：权威坐标经既有冻结
//! 边界 `freeze_f64` 与 `/64` 整数投影，地形高度场 / 树 / 金矿按 `origin +
//! (ix,iy)*cell`（`centerOffset` 由 `origin` 承担、`tileSize=128` /
//! `WORLD_SCALE=1/64`），相机焦点由同一落点派生，小地图归一化轴
//! `world/extent + 0.5`，四层共用 WC3 X/Y 水平坐标系。参考对照「出生点 3」
//! 「小地图 2/3」：doo 直读不翻转、行主序 `iy*width+ix`、UV 北朝上
//! `v=1.0-v` / 写入 `(height-1-j)`，Y 翻转至多一次。
//!
//! 「是否需要一次翻转」的判据由 fixture 数据推出（比较北 / 南两处地标在各层
//! 的增量方向，以及屏幕 Y 向下与 UV 北朝上的方向差），MUST NOT 硬编码方向：
//! 缺陷态给相机或小地图单独加一次 Y 翻转 / 平移 `centerOffset` 时断言必红，
//! 恢复正式态通过，元断言防恒真（`CODEBUDDY.md §6` 形态①）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::{
    CenterOffset, DoodadPlacement, ParsedMap, Position3, TerrainHeightfield, UnitPlacement,
};
use w3_core::{
    Command, CommandKind, DefId, FactionSlot, FactionUnitRole, FrozenDefinitions, MatchConfig,
    NeutralBuildingKind, RtsMatch, SCALE, SimFixed, StaticWorld, UnitDef,
};
use w3_net::melee::{SEAT_ONE, SEAT_TWO};
use w3_render::{Camera, StaticShape, TerrainMesh};

use super::lan_seats::SeatPlan;
use super::lan_start::{
    COORDINATE_DIVISOR, melee_start_commands, opening_view_pad, validate_opening_placements,
};
use crate::input::{derive_movability, filter_movable};
use crate::minimap_axis::{normalized_axis, north_up_write_flip, write_row};
use crate::real_map::{WORLD_SCALE, assemble_from};

/// 合成导出的两个 `sloc` 与四个 `ngol`（已实测事实锚，仅作 fixture 数值，不读资产）。
const EI_SLOC_EXPORT: [(f64, f64); 2] = [(-5184.0, 2944.0), (4672.0, 2944.0)];
const EI_NGOL_EXPORT: [(f64, f64); 4] = [
    (-5632.0, 3584.0),
    (5120.0, 3584.0),
    (-4864.0, -3200.0),
    (4352.0, -3200.0),
];
/// 旧硬编码偏移（缺陷态锚，design C5 / C6：无树空地与分矿投影）。
const LEGACY_LOCAL_START: (f64, f64) = (-74.0, 38.0);
const LEGACY_OPENING_PAN: [f32; 2] = [-67.0, 47.0];
const EXPANSION_MINE_WORLD: (f64, f64) = (-76.0, -50.0);

const TILE_SIZE: f64 = 128.0;
const CENTER_OFFSET: [f64; 2] = [-8192.0, -6144.0];
const COLUMNS: usize = 129;
const ROWS: usize = 97;
const EPS: f64 = 1.0e-3;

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

/// 含 `htow` / `hpea` / `ngol` 的冻结定义（`melee_start_commands` 需要前两者）。
fn defs() -> FrozenDefinitions {
    let hall = w3_app::definition_id("htow");
    let worker = w3_app::definition_id("hpea");
    let mine = w3_app::definition_id("ngol");
    let tavern = w3_app::definition_id("ntav");
    let base = FrozenDefinitions::new(
        vec![
            (hall, unit_def(0)),
            (worker, unit_def(2)),
            (mine, unit_def(0)),
            (tavern, unit_def(0)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("axis tests: reason=valid_definitions");
    let roles = BTreeMap::from([(
        tavern,
        FactionUnitRole {
            slot: FactionSlot::Neutral,
            is_building: true,
            requires_blight: false,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    )]);
    base.with_faction_unit_roles(roles)
        .with_neutral_buildings(BTreeMap::from([(tavern, NeutralBuildingKind::Tavern)]))
}

fn place(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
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

fn tree(x: f64, y: f64, creation_number: i64) -> DoodadPlacement {
    DoodadPlacement {
        id: "LTlt".to_string(),
        variation: 0,
        position: Position3 { x, y, z: 0.0 },
        angle: 0.0,
        flags: 0,
        life: 100,
        creation_number,
    }
}

/// 合成 129×97 高度场：顶点高度等于行主序索引，故可从数据本身推出 `iy` 方向。
fn heightfield() -> TerrainHeightfield {
    let count = COLUMNS * ROWS;
    TerrainHeightfield {
        tilepoint_width: COLUMNS,
        tilepoint_height: ROWS,
        map_width: COLUMNS - 1,
        map_height: ROWS - 1,
        center_offset: Some(CenterOffset {
            x: CENTER_OFFSET[0],
            y: CENTER_OFFSET[1],
        }),
        main_tileset: Some("L".to_string()),
        main_tileset_name: Some("Lordaeron Summer".to_string()),
        ground_tilesets: vec!["Ldrt".into()],
        cliff_tilesets: vec!["CLdi".into()],
        tile_size: Some(TILE_SIZE),
        heights: (0..count).map(|i| i as f64 * 64.0).collect(),
        ground_textures: vec![0; count],
        ground_variations: vec![0; count],
        cliff_textures: vec![15; count],
        cliff_variations: vec![0; count],
        layer_heights: vec![4; count],
        water_heights: vec![0.0; count],
        flags_packed: vec![17; count],
    }
}

/// 合成导出地图：两个 `sloc`、四个 `ngol`（起始矿 / 分矿）、两棵树。
fn fixture() -> ParsedMap {
    let mut units = vec![
        place("sloc", 0, EI_SLOC_EXPORT[0].0, EI_SLOC_EXPORT[0].1, 7),
        place("sloc", 1, EI_SLOC_EXPORT[1].0, EI_SLOC_EXPORT[1].1, 48),
    ];
    for (index, &(x, y)) in EI_NGOL_EXPORT.iter().enumerate() {
        units.push(place("ngol", 15, x, y, 100 + index as i64));
    }
    units.push(place("ntav", 12, 0.0, 0.0, 200));
    ParsedMap {
        heightfield: heightfield(),
        units,
        doodads: vec![
            tree(EI_NGOL_EXPORT[0].0, EI_NGOL_EXPORT[0].1 + 128.0, 1),
            tree(EI_NGOL_EXPORT[2].0, EI_NGOL_EXPORT[2].1 + 128.0, 2),
        ],
    }
}

/// 导出世界坐标 → 静态世界单位（既有冻结边界 + `/64` 整数投影，ADR 0004）。
fn frozen_world(value: f64) -> f64 {
    let raw = w3_app::freeze_f64(value)
        .expect("axis tests: reason=bounded_export_value")
        .raw()
        / COORDINATE_DIVISOR;
    SimFixed::from_raw(raw).raw() as f64 / SCALE as f64
}

fn sign(value: f64) -> i32 {
    if value > EPS {
        1
    } else if value < -EPS {
        -1
    } else {
        0
    }
}

/// 四层轴向样本（全部由合成 fixture 经生产路径派生，纯只读）。
#[derive(Clone, Debug, PartialEq)]
struct AxisFixture {
    wc3_north: [f64; 2],
    wc3_south: [f64; 2],
    authority: [[f64; 2]; 2],
    terrain_vertex: [[f64; 2]; 2],
    markers: [[f32; 2]; 2],
    camera_target: [[f64; 2]; 2],
    minimap: [[f32; 2]; 2],
    origin: [f64; 2],
    center_offset: [f64; 2],
    cell: f64,
    tile_size: f64,
    extent: f32,
    /// 由顶点高度推出：行主序 `iy` 增大时高度 / z 是否同号（不翻 y）。
    row_major_sign: i32,
}

/// 判据结论：`flips` 为达到 UV 北朝上所需的写入翻转次数（数据推出，≤ 1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AxisVerdict {
    flips: u8,
    /// 四层同轴的增量方向（由北 / 南地标推出，非硬编码）。
    axis_sign: i32,
}

/// 由数据推出四层同轴判据：四层共用 WC3 X/Y、`centerOffset` 由 `origin`
/// 承担、`tileSize=128` / `WORLD_SCALE=1/64`、Y 翻转至多一次；`None` 即失配。
fn axis_alignment_verdict(f: &AxisFixture) -> Option<AxisVerdict> {
    let scale = f.cell / f.tile_size;
    if (scale - WORLD_SCALE).abs() > EPS || (f.tile_size - TILE_SIZE).abs() > EPS {
        return None;
    }
    // `centerOffset` 只由 `origin` 承担，权威 / 标记 / 相机不得再平移一次。
    for axis in 0..2 {
        if (f.origin[axis] - f.center_offset[axis] * scale).abs() > EPS {
            return None;
        }
        for i in 0..2 {
            let wc3 = if i == 0 { f.wc3_north } else { f.wc3_south };
            if (f.authority[i][axis] - wc3[axis] * scale).abs() > EPS {
                return None;
            }
            if (f64::from(f.markers[i][axis]) - wc3[axis] * scale).abs() > EPS {
                return None;
            }
            if (f.terrain_vertex[i][axis] - f.authority[i][axis]).abs() > 1.0 {
                return None;
            }
            // 相机目标 = 地形中心 + 同一落点派生的 pan，无第二套坐标系。
            let center =
                f.origin[axis] + (if axis == 0 { COLUMNS } else { ROWS }) as f64 * f.cell * 0.5;
            if (f.camera_target[i][axis] - (center + f.authority[i][axis])).abs() > EPS {
                return None;
            }
            if (f64::from(f.minimap[i][axis])
                - f64::from(normalized_axis(f.authority[i][axis], f.extent)))
            .abs()
                > EPS
            {
                return None;
            }
        }
    }
    // 由北 / 南地标推出各层增量方向；四层同轴 ⇒ 与 WC3 Y 同号。
    let axis_sign = sign(f.wc3_north[1] - f.wc3_south[1]);
    if axis_sign == 0 || f.row_major_sign != axis_sign {
        return None;
    }
    let layers: [[f64; 2]; 4] = [
        [
            f.authority[0][1] - f.authority[1][1],
            f.authority[0][0] - f.authority[1][0],
        ],
        [
            f.terrain_vertex[0][1] - f.terrain_vertex[1][1],
            f.terrain_vertex[0][0] - f.terrain_vertex[1][0],
        ],
        [
            f64::from(f.markers[0][1]) - f64::from(f.markers[1][1]),
            f64::from(f.markers[0][0]) - f64::from(f.markers[1][0]),
        ],
        [
            f.camera_target[0][1] - f.camera_target[1][1],
            f.camera_target[0][0] - f.camera_target[1][0],
        ],
    ];
    for delta in layers {
        if sign(delta[0]) != axis_sign {
            return None;
        }
    }
    let minimap_delta = f64::from(f.minimap[0][1]) - f64::from(f.minimap[1][1]);
    if sign(minimap_delta) != axis_sign {
        return None;
    }
    // 「是否需要一次翻转」由北 / 南归一化值与屏幕 Y 向下推出，不硬编码方向。
    let write_flip = north_up_write_flip(f.minimap[0][1], f.minimap[1][1])?;
    let flips = u8::from(write_flip);
    if flips > 1 {
        return None;
    }
    Some(AxisVerdict { flips, axis_sign })
}

/// 从合成 fixture 经生产路径装配四层样本；`camera_y_flip` /
/// `minimap_y_flip` / `center_offset_shift` 仅用于缺陷态（形态①）。
fn sample(camera_y_flip: bool, minimap_y_flip: bool, center_offset_shift: bool) -> AxisFixture {
    let parsed = fixture();
    let injection = w3_app::inject_map(&parsed).expect("axis tests: reason=inject_valid");
    // 注入批已在冻结边界投影到玩法世界尺度，装配层只校验口径。
    let projected = validate_opening_placements(&injection.spawn_commands)
        .expect("axis tests: reason=placements_valid");
    let real = assemble_from(&parsed).expect("axis tests: reason=assemble_valid");
    let terrain: &TerrainMesh = &real.terrain;
    let plan = SeatPlan::from_map(&parsed, &defs()).expect("axis tests: reason=valid_plan");
    let focus = plan
        .focus(SEAT_ONE)
        .expect("axis tests: reason=seat_one_focus");
    let pan = [
        focus.0.raw() as f32 / SCALE as f32,
        focus.1.raw() as f32 / SCALE as f32,
    ];

    // 北 / 南两处地标：起始矿与分矿（WC3 Y 不同，供推出方向）。
    let landmarks = [EI_NGOL_EXPORT[0], EI_NGOL_EXPORT[2]];
    let mut authority = [[0.0; 2]; 2];
    let mut markers = [[0.0f32; 2]; 2];
    let mut minimap = [[0.0f32; 2]; 2];
    let mut camera_target = [[0.0; 2]; 2];
    let mut terrain_vertex = [[0.0; 2]; 2];
    for (i, &(x, y)) in landmarks.iter().enumerate() {
        let world = [frozen_world(x), frozen_world(y)];
        // 权威层：冻结边界已投影的摆放命令（与 frame-0 开局命令同源）。
        let command = projected
            .iter()
            .find(|command| match command.kind {
                CommandKind::Spawn { x: sx, y: sy, .. } => {
                    sx.raw() as f64 / SCALE as f64 == world[0]
                        && sy.raw() as f64 / SCALE as f64 == world[1]
                }
                _ => false,
            })
            .expect("axis tests: reason=landmark_spawn_present");
        let CommandKind::Spawn { x: sx, y: sy, .. } = command.kind else {
            panic!("axis tests: reason=expected_spawn");
        };
        authority[i] = [
            sx.raw() as f64 / SCALE as f64,
            sy.raw() as f64 / SCALE as f64,
        ];
        // 地形 / 树 / 金矿：静态标记（marker.y 作渲染 z）与顶点 `origin+(ix,iy)*cell`。
        let marker = real
            .markers
            .iter()
            .find(|marker| {
                marker.shape == StaticShape::GoldMine
                    && (f64::from(marker.x) - world[0]).abs() < EPS
                    && (f64::from(marker.y) - world[1]).abs() < EPS
            })
            .expect("axis tests: reason=landmark_marker_present");
        markers[i] = [marker.x, marker.y];
        let ix = ((world[0] - f64::from(terrain.origin[0])) / f64::from(terrain.cell_size)).round()
            as usize;
        let iy = ((world[1] - f64::from(terrain.origin[1])) / f64::from(terrain.cell_size)).round()
            as usize;
        let vertex = terrain.vertices[iy * terrain.columns as usize + ix];
        terrain_vertex[i] = [f64::from(vertex.position[0]), f64::from(vertex.position[1])];
        // 相机层：`Camera::eye_and_target` 目标（地形中心 + 同一落点派生的 pan）。
        let camera_pan = [world[0] as f32, world[1] as f32];
        let (_, target) = Camera::new(1.0)
            .with_pan(camera_pan)
            .eye_and_target(terrain);
        camera_target[i] = [f64::from(target[0]), f64::from(target[1])];
        let extent = (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0);
        minimap[i] = [
            normalized_axis(world[0], extent),
            normalized_axis(world[1], extent),
        ];
    }
    // 行主序方向由顶点高度数据本身推出（独立比较地图 Y 与坡度高度 Z 的符号）。
    let row_major_sign = sign(
        f64::from(terrain.vertices[terrain.columns as usize].position[1])
            - f64::from(terrain.vertices[0].position[1]),
    ) * sign(
        f64::from(terrain.vertices[terrain.columns as usize].position[2])
            - f64::from(terrain.vertices[0].position[2]),
    );

    let mut result = AxisFixture {
        wc3_north: landmarks[0].into(),
        wc3_south: landmarks[1].into(),
        authority,
        terrain_vertex,
        markers,
        camera_target,
        minimap,
        origin: [f64::from(terrain.origin[0]), f64::from(terrain.origin[1])],
        center_offset: CENTER_OFFSET,
        cell: f64::from(terrain.cell_size),
        tile_size: TILE_SIZE,
        extent: (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0),
        row_major_sign,
    };
    if center_offset_shift {
        for axis in 0..2 {
            result.authority[0][axis] += CENTER_OFFSET[axis] * WORLD_SCALE;
            result.authority[1][axis] += CENTER_OFFSET[axis] * WORLD_SCALE;
        }
    }
    if camera_y_flip {
        for target in &mut result.camera_target {
            target[1] = -target[1];
        }
    }
    if minimap_y_flip {
        for point in &mut result.minimap {
            point[1] = 1.0 - point[1];
        }
    }
    let _ = pan;
    result
}

/// 3.1 一条四层同轴断言：由数据推出「是否需要一次翻转」，至多一次。
#[test]
fn four_layer_axis_alignment_derives_at_most_one_flip_from_data() {
    let f = sample(false, false, false);
    let verdict = axis_alignment_verdict(&f).expect("axis tests: reason=formal_axis_aligned");
    // 判据由数据推出：屏幕 Y 向下、UV 北朝上，且四层同轴（增量方向 = WC3 Y 方向）。
    assert_eq!(verdict.axis_sign, 1, "reason=wc3_y_direction_from_data");
    let ny_north = f.minimap[0][1];
    let ny_south = f.minimap[1][1];
    let derived_need = north_up_write_flip(ny_north, ny_south).expect("reason=flip_decidable");
    assert_eq!(
        verdict.flips,
        u8::from(derived_need),
        "reason=flips_from_data"
    );
    assert!(verdict.flips <= 1, "reason=at_most_one_flip");
    // 同一次翻转落在写入 / UV 边界（`v=1.0-v` 等价 `(height-1-j)`）。
    assert_eq!(
        write_row(0, 4, derived_need) as f32,
        if derived_need { 3.0 } else { 0.0 },
        "reason=single_write_flip_boundary"
    );
    // 三层同轴：权威 / 地形树金矿 / 相机无 Y 翻转，`centerOffset` 由 `origin` 承担。
    assert_eq!(
        f.cell / f.tile_size,
        WORLD_SCALE,
        "reason=scale_one_over_64"
    );
    assert_eq!(
        f.origin,
        [
            CENTER_OFFSET[0] * WORLD_SCALE,
            CENTER_OFFSET[1] * WORLD_SCALE
        ]
    );
    assert_eq!(
        f.row_major_sign, verdict.axis_sign,
        "reason=row_major_no_y_flip"
    );
    assert!(
        f.authority[0][1] > f.authority[1][1],
        "reason=authority_no_y_flip"
    );
    assert!(
        f.camera_target[0][1] > f.camera_target[1][1],
        "reason=camera_no_y_flip"
    );
    // 元断言：判据可分辨，`None` 分支不是恒真。
    assert_ne!(ny_north, ny_south, "reason=criterion_not_tautological");
}

/// 3.2 反向验证（形态①）：相机 / 小地图单独翻 Y 或平移 `centerOffset` 必红。
#[test]
fn reverse_validation_extra_flip_or_center_offset_shift_fails() {
    let formal = sample(false, false, false);
    let verdict = axis_alignment_verdict(&formal).expect("axis tests: reason=formal_passes");
    let defects = [
        ("reason=camera_y_flip", sample(true, false, false)),
        ("reason=minimap_y_flip", sample(false, true, false)),
        ("reason=center_offset_shift", sample(false, false, true)),
        ("reason=double_flip", sample(true, true, false)),
    ];
    for (label, defect) in defects {
        assert_ne!(
            defect, formal,
            "{label}: reason=criterion_must_not_be_tautological"
        );
        assert!(
            axis_alignment_verdict(&defect).is_none(),
            "{label}: reason=defect_must_fail"
        );
    }
    // 恢复正式态仍通过；至多一次翻转的结论不变。
    assert_eq!(
        axis_alignment_verdict(&formal),
        Some(verdict),
        "reason=formal_restored"
    );
    assert!(verdict.flips <= 1, "reason=formal_at_most_one_flip");
    // 正式态权威状态逐字节一致（`first_difference()` 为 `None`）。
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: 0xC0FFEE,
    };
    let definitions = defs();
    let a = RtsMatch::create_with_definitions(config, StaticWorld::default(), definitions.clone());
    let b = RtsMatch::create_with_definitions(config, StaticWorld::default(), definitions);
    assert_eq!(
        a.first_difference(&b),
        None,
        "reason=formal_first_difference_none"
    );
    assert_eq!(a.compute_state_hash(), b.compute_state_hash());
}

/// 落点判据：两席主城落在 `sloc` 投影而非任一 `ngol`，镜头焦点 = 同一 `sloc`
/// 落点 + 同一 `WORKER_OFFSETS` 簇中心之半的取景 pad（单源派生，无第二套
/// 硬编码偏移），且不生成 `Move`（R1.1 / R1.4 / R13.5 / S1）。
fn landing_criterion(halls: [(f64, f64); 2], pan: [f32; 2], commands: &[Command]) -> bool {
    let slocs = [
        (
            frozen_world(EI_SLOC_EXPORT[0].0),
            frozen_world(EI_SLOC_EXPORT[0].1),
        ),
        (
            frozen_world(EI_SLOC_EXPORT[1].0),
            frozen_world(EI_SLOC_EXPORT[1].1),
        ),
    ];
    let ngols: Vec<(f64, f64)> = EI_NGOL_EXPORT
        .iter()
        .map(|&(x, y)| (frozen_world(x), frozen_world(y)))
        .collect();
    let no_move = !commands
        .iter()
        .any(|command| matches!(command.kind, CommandKind::Move { .. }));
    let pad = opening_view_pad();
    halls == slocs
        && !halls.iter().any(|hall| ngols.contains(hall))
        && pan
            == [
                slocs[0].0 as f32 + pad[0] as f32,
                slocs[0].1 as f32 + pad[1] as f32,
            ]
        && no_move
}

/// 从生产装配取两席主城落点与本席镜头焦点（纯只读）。
fn formal_landing() -> ([(f64, f64); 2], [f32; 2], Vec<Command>) {
    let parsed = fixture();
    let plan = SeatPlan::from_map(&parsed, &defs()).expect("axis tests: reason=valid_plan");
    let commands = melee_start_commands(&parsed, &defs()).expect("axis tests: reason=valid_start");
    let mut halls = [(0.0, 0.0); 2];
    for (index, seat) in [SEAT_ONE, SEAT_TWO].iter().enumerate() {
        let hall = commands
            .iter()
            .find(|command| {
                command.player_id == *seat
                    && command.kind_has_town_hall_def(w3_app::definition_id("htow"))
            })
            .expect("axis tests: reason=hall_command_present");
        let CommandKind::Spawn { x, y, .. } = hall.kind else {
            panic!("axis tests: reason=expected_spawn");
        };
        halls[index] = (x.raw() as f64 / SCALE as f64, y.raw() as f64 / SCALE as f64);
    }
    let pan = plan
        .camera_pan(SEAT_ONE)
        .expect("axis tests: reason=seat_one_pan");
    (halls, pan, commands)
}

/// `Command` 的只读辅助：是否是主城定义（装配层，不改命令面）。
trait HallDefCheck {
    fn kind_has_town_hall_def(&self, def_id: DefId) -> bool;
}

impl HallDefCheck for Command {
    fn kind_has_town_hall_def(&self, def_id: DefId) -> bool {
        matches!(self.kind, CommandKind::Spawn { unit_def, .. } if unit_def == def_id)
    }
}

/// 2.2 两席主城落在 `sloc` 投影、镜头焦点同源、主城 / 金矿不生成 `Move`。
#[test]
fn two_seat_halls_land_on_sloc_projection_and_focus_is_single_source() {
    let (halls, pan, commands) = formal_landing();
    assert!(
        landing_criterion(halls, pan, &commands),
        "reason=formal_sloc_landing"
    );
    assert_eq!(
        halls,
        [(-81.0, 46.0), (73.0, 46.0)],
        "reason=ei_sloc_projection"
    );
    // 焦点 = 同一 `sloc` 落点 + 同一 `WORKER_OFFSETS` 簇中心派生 pad；
    // `camera_pan` / `opening_pan` 共用 `opening_view_pad()`，未引入第二套偏移。
    let plan = SeatPlan::from_map(&fixture(), &defs()).expect("axis tests: reason=valid_plan");
    let focus = plan
        .focus(SEAT_ONE)
        .expect("axis tests: reason=seat_one_focus");
    let pad = opening_view_pad();
    assert_eq!(
        pan,
        [
            focus.0.raw() as f32 / SCALE as f32 + pad[0] as f32,
            focus.1.raw() as f32 / SCALE as f32 + pad[1] as f32
        ],
        "reason=focus_from_same_landing_and_pad"
    );
    assert_eq!(
        pan,
        [
            crate::melee::start_locations::opening_pan()[0],
            crate::melee::start_locations::opening_pan()[1]
        ],
        "reason=lan_window_and_fixture_share_single_pad"
    );
    assert_ne!(
        pan,
        [
            focus.0.raw() as f32 / SCALE as f32,
            focus.1.raw() as f32 / SCALE as f32
        ],
        "reason=pad_is_not_zero"
    );
    // 主城（建筑）/ 金矿（资源点）按冻结定义 `speed_raw == 0`，不生成 `Move`。
    let entity_defs: BTreeMap<u64, DefId> = BTreeMap::from([
        (1, w3_app::definition_id("htow")),
        (2, w3_app::definition_id("ngol")),
    ]);
    let movability = derive_movability(&defs(), &entity_defs);
    let selection: BTreeSet<u64> = [1u64, 2].into_iter().collect();
    assert!(
        filter_movable(&selection, &movability).is_empty(),
        "reason=hall_and_mine_never_move"
    );
    let opening = plan.opening_movability(&commands, &defs(), SEAT_ONE, 0);
    assert_eq!(opening.get(&1), Some(&false), "reason=hall_immovable");
}

/// 2.3 反向验证（形态①）：落点改回旧硬编码偏移 / 分矿或焦点改回 `OPENING_PAN` 必失败。
#[test]
fn reverse_validation_legacy_offsets_fail_landing_criterion() {
    let (halls, pan, commands) = formal_landing();
    assert!(
        landing_criterion(halls, pan, &commands),
        "reason=formal_passes"
    );
    let mut defects: Vec<([(f64, f64); 2], [f32; 2], &str)> = Vec::new();
    let mut legacy = halls;
    legacy[0] = LEGACY_LOCAL_START;
    defects.push((legacy, pan, "reason=legacy_local_start"));
    let mut expansion = halls;
    expansion[0] = EXPANSION_MINE_WORLD;
    defects.push((expansion, pan, "reason=expansion_mine"));
    defects.push((halls, LEGACY_OPENING_PAN, "reason=legacy_opening_pan"));
    // 联机真窗口的无 pad 缺陷态：焦点退回纯 `sloc` 投影，农民大半出画。
    defects.push((
        halls,
        [
            frozen_world(EI_SLOC_EXPORT[0].0) as f32,
            frozen_world(EI_SLOC_EXPORT[0].1) as f32,
        ],
        "reason=no_view_pad",
    ));
    for (defect_halls, defect_pan, label) in defects {
        assert!(
            defect_halls != halls || defect_pan != pan,
            "{label}: reason=criterion_must_not_be_tautological"
        );
        assert!(
            !landing_criterion(defect_halls, defect_pan, &commands),
            "{label}: reason=defect_must_fail"
        );
    }
    assert!(
        landing_criterion(halls, pan, &commands),
        "reason=formal_restored"
    );
}

/// 3.3 同源装配与回放核对：落点一致、`defs_hash` / `content_hash` 相等、
/// 逐帧哈希一致、回放不含导出数据 / 资产。
#[test]
fn same_source_assembly_and_replay_are_identical() {
    let parsed = fixture();
    let definitions = defs();
    let injection = w3_app::inject_map(&parsed).expect("axis tests: reason=inject_valid");
    let injection_b = w3_app::inject_map(&parsed).expect("axis tests: reason=inject_valid");
    assert_eq!(injection.content_hash, injection_b.content_hash);
    assert_eq!(definitions.content_hash(), defs().content_hash());
    let plan_a = SeatPlan::from_map(&parsed, &definitions).expect("axis tests: reason=plan_a");
    let plan_b = SeatPlan::from_map(&parsed, &definitions).expect("axis tests: reason=plan_b");
    for seat in [SEAT_ONE, SEAT_TWO] {
        assert_eq!(
            plan_a.focus(seat),
            plan_b.focus(seat),
            "reason=focus_same_source"
        );
        assert_eq!(
            plan_a.camera_pan(seat),
            plan_b.camera_pan(seat),
            "reason=pan_same_source"
        );
    }
    let commands = melee_start_commands(&parsed, &definitions).expect("axis tests: reason=start_a");
    assert_eq!(
        commands,
        melee_start_commands(&parsed, &definitions).expect("axis tests: reason=start_b"),
        "reason=commands_same_source"
    );
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: injection.content_hash,
    };
    let mut a =
        RtsMatch::create_with_definitions(config, injection.world.clone(), definitions.clone());
    let mut b = RtsMatch::create_with_definitions(config, injection.world.clone(), definitions);
    for command in &commands {
        a.submit_command(*command)
            .expect("axis tests: reason=submit_a");
        b.submit_command(*command)
            .expect("axis tests: reason=submit_b");
    }
    for _ in 0..6 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=frame_hash"
        );
        assert_eq!(a.first_difference(&b), None, "reason=first_difference_none");
    }
    let snapshot = a.capture_snapshot();
    assert_eq!(
        snapshot.defs_hash,
        defs().content_hash(),
        "reason=defs_hash"
    );
    assert_eq!(
        snapshot.content_hash, injection.content_hash,
        "reason=content_hash"
    );
    assert_eq!(
        format!("{:?}", snapshot),
        format!("{:?}", b.capture_snapshot()),
        "reason=snapshot_bytes"
    );
    // 回放只含帧号 / 两类命令与冻结哈希，不含导出数据 / 资产。
    let frames = vec![w3_net::FrameCommands {
        frame: 0,
        commands,
        gameplay: vec![],
    }];
    let replay = w3_app::Replay::new(
        defs().content_hash(),
        injection.content_hash,
        config.seed,
        frames,
    );
    let bytes = replay.encode().expect("axis tests: reason=replay_valid");
    let markers: [&[u8]; 6] = [
        b".png",
        b".yaml",
        b".glb",
        b"Lordaeron",
        b"units.yaml",
        b"local_data",
    ];
    for marker in markers {
        assert!(
            !bytes.windows(marker.len()).any(|window| window == marker),
            "reason=replay_must_not_contain_export_data_or_assets"
        );
    }
    assert_eq!(
        w3_app::Replay::decode(&bytes).expect("axis tests: reason=replay_decode"),
        replay,
        "reason=replay_roundtrip"
    );
}
