//! 批次 B：256×256 真小地图栅格化 / 显式降级 / 归一化轴 / 改坏验红回归。
//!
//! 全部为合成 fixture（不依赖本机真实导出资产、不写磁盘）；产物只留内存
//! （ADR 0001）。判据与批次 A `axis_alignment_tests.rs` 的「四层同轴、
//! Y 翻转至多一次」逐项对齐：权威坐标 ↔ 地形 / 树 / 金矿 ↔ 相机 ↔ 小地图
//! 归一化轴共用 WC3 X/Y、`centerOffset` 由 `origin` 承担、`tileSize=128` /
//! `WORLD_SCALE=1/64`，翻转只发生在写入 / UV 边界（`v=1.0-v` /
//! `(height-1-j)`）。

use std::collections::{BTreeMap, BTreeSet};

use w3_content::{
    CenterOffset, ParsedMap, Position3, RgbaImage, TerrainHeightfield, UnitPlacement,
};
use w3_core::{EntityView, MatchConfig, RtsMatch, SCALE, StaticWorld, WorldView};
use w3_render::{Camera, ScreenProjection, TerrainMesh, TerrainVertex};

use super::*;
use crate::fog::{FOG_GRID_SIDE, FogGrid};
use crate::hud::{HudModel, MinimapIcon, MinimapIconKind, minimap_backdrop};
use crate::input::ScreenMapper;
use crate::minimap_axis::{normalized_axis, north_up_write_flip, write_row};

const WIDTH: usize = 5;
const HEIGHT: usize = 3;
const CELLS: usize = WIDTH * HEIGHT;
const EXTENT: f32 = 10.0;

fn solid_tile(r: u8, g: u8, b: u8) -> RgbaImage {
    RgbaImage {
        width: 2,
        height: 2,
        pixels: vec![r, g, b, 255].repeat(4),
    }
}

fn unit(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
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

/// 合成高度场：全部平行数组齐备，可逐项打开地形层判据（不读本机资产）。
fn heightfield(
    ground: Vec<i64>,
    layers: Vec<i64>,
    flags: Vec<i64>,
    heights: Vec<f64>,
    water: Vec<f64>,
) -> TerrainHeightfield {
    TerrainHeightfield {
        tilepoint_width: WIDTH,
        tilepoint_height: HEIGHT,
        map_width: WIDTH - 1,
        map_height: HEIGHT - 1,
        center_offset: Some(CenterOffset {
            x: -8192.0,
            y: -6144.0,
        }),
        main_tileset: Some("L".to_string()),
        main_tileset_name: Some("Lordaeron Summer".to_string()),
        ground_tilesets: vec!["Ldrt".into(), "Ldro".into()],
        cliff_tilesets: vec!["CLdi".into()],
        tile_size: Some(128.0),
        heights,
        ground_textures: ground,
        ground_variations: vec![0; CELLS],
        cliff_textures: vec![15; CELLS],
        cliff_variations: vec![0; CELLS],
        layer_heights: layers,
        water_heights: water,
        flags_packed: flags,
    }
}

fn parsed(hf: TerrainHeightfield, units: Vec<UnitPlacement>) -> ParsedMap {
    ParsedMap {
        heightfield: hf,
        units,
        doodads: Vec::new(),
    }
}

fn basic_fixture() -> (ParsedMap, Vec<RgbaImage>) {
    let mut ground = vec![0i64; CELLS];
    // 北行 (j=2) 用第二张地表贴图，南行 (j=0) 用第一张，供 Y 翻转判据分辨。
    for i in 0..WIDTH {
        ground[2 * WIDTH + i] = 1;
    }
    let hf = heightfield(
        ground,
        vec![4; CELLS],
        vec![0; CELLS],
        vec![230.0; CELLS],
        vec![230.0; CELLS],
    );
    (
        parsed(hf, Vec::new()),
        vec![solid_tile(40, 80, 40), solid_tile(180, 140, 60)],
    )
}

fn pixel(image: &RgbaImage, x: usize, y: usize) -> [u8; 4] {
    let offset = (y * image.width as usize + x) * 4;
    image.pixels[offset..offset + 4]
        .try_into()
        .expect("rgba pixel")
}

/// Nearest 放大后第 `i` 个工作列的画布中心列。
fn scaled_column(i: usize) -> usize {
    (i * 256 + 128) / WIDTH
}

/// Nearest 放大后第 `row` 个工作行的画布中心行（含居中 pad）。
fn scaled_row(row: usize, nh: usize, oy: usize) -> usize {
    oy + (row * 2 + 1) * nh / (2 * HEIGHT)
}

/// 4.1：256×256 画布、Nearest contain + 居中 pad、写入 Y 翻转、崖灰 / 地表色 /
/// 水深浅 / 不可玩区暗化，经既有 `minimap_backdrop(image, 256)` 接缝进 HUD。
#[test]
fn rasterize_is_256_square_nearest_contain_pad_and_write_y_flip() {
    let (map, tiles) = basic_fixture();
    let image = rasterize_minimap(&map, &tiles).expect("reason=raster_inputs_present");
    assert_eq!(image.width, MINIMAP_RASTER_SIZE as u32);
    assert_eq!(image.height, MINIMAP_RASTER_SIZE as u32);
    assert_eq!(
        image.pixels.len(),
        MINIMAP_RASTER_SIZE * MINIMAP_RASTER_SIZE * 4
    );
    assert_eq!(
        image,
        rasterize_minimap(&map, &tiles).expect("reason=deterministic"),
        "reason=pure_integer_stable_row_major"
    );
    // 5×3 非方图：较长边缩到 256、短边 nh=round(3*256/5)=154，居中透明 pad。
    let nh = ((HEIGHT as f64 * 256.0 / WIDTH as f64).round()) as usize;
    let oy = (256 - nh) / 2;
    assert_eq!(nh, 154);
    assert_eq!(oy, 51);
    assert_eq!(
        pixel(&image, 0, 0),
        [0, 0, 0, 0],
        "reason=transparent_top_pad"
    );
    assert_eq!(
        pixel(&image, 255, 255),
        [0, 0, 0, 0],
        "reason=transparent_bottom_pad"
    );
    // 写入 Y 翻转 `(height-1-j)`：北行 (j=2) 落在画布上方、南行 (j=0) 在下方。
    let (north, south) = (pixel(&image, 128, oy), pixel(&image, 128, oy + nh - 1));
    assert_eq!(north, [180, 140, 60, 255], "reason=north_ground_at_top");
    assert_eq!(south, [40, 80, 40, 255], "reason=south_ground_at_bottom");
    // 判据由高度场数据推出是否需要一次翻转，与批次 A 归一化轴接口一致。
    let flip = write_flip(&map.heightfield).expect("reason=flip_decidable");
    assert_eq!(flip, true, "reason=screen_y_down_uv_north_up");
    assert_eq!(write_row(0, HEIGHT, flip), HEIGHT - 1);
    assert_eq!(write_row(HEIGHT - 1, HEIGHT, flip), 0);
    let center = map.heightfield.center_offset.expect("reason=center_offset");
    let tile = map.heightfield.tile_size.expect("reason=tile_size");
    let extent = (WIDTH.max(HEIGHT) as f64 * tile * WORLD_SCALE).max(1.0) as f32;
    let north_axis = normalized_axis(
        (center.y + (HEIGHT - 1) as f64 * tile) * WORLD_SCALE,
        extent,
    );
    let south_axis = normalized_axis(center.y * WORLD_SCALE, extent);
    assert_eq!(north_up_write_flip(north_axis, south_axis), Some(true));
    assert_eq!(north_up_write_flip(north_axis, north_axis), None);
    // 既有接缝：256×256 真底图降采样为 256×256 颜色网格，非 32×32 模糊底。
    let backdrop = minimap_backdrop(&image, MINIMAP_RASTER_SIZE);
    assert_eq!(backdrop.grid, 256);
    assert_eq!(backdrop.colors.len(), 256 * 256);
    assert_eq!(backdrop, minimap_backdrop(&image, MINIMAP_RASTER_SIZE));
}

/// 4.1 着色规则：崖灰 / 地表块平均色 / 水深浅 / 不可玩区暗化。
#[test]
fn rasterize_applies_cliff_water_and_unplayable_shading() {
    let (base, tiles) = basic_fixture();
    let mut hf = base.heightfield.clone();
    // 第 0 格：层高与右邻不同 ⇒ 崖灰；第 1 格：深水；第 2 格：浅水；
    // 第 3 格：不可玩区（FLAG_MAP_EDGE）；其余保持地表色。
    hf.layer_heights[1] = 6;
    hf.flags_packed[1] = FLAG_WATER;
    hf.water_heights[1] = 400.0;
    hf.flags_packed[2] = FLAG_WATER;
    hf.water_heights[2] = 250.0;
    hf.flags_packed[3] = FLAG_MAP_EDGE;
    let map = parsed(hf, Vec::new());
    let image = rasterize_minimap(&map, &tiles).expect("reason=raster_inputs_present");
    let nh = ((HEIGHT as f64 * 256.0 / WIDTH as f64).round()) as usize;
    let oy = (256 - nh) / 2;
    // 工作图行主序：南行 j=0 经翻转写在 row=2，缩放后落于画布下段。
    let south_row = scaled_row(HEIGHT - 1, nh, oy);
    let colors = ground_minimap_colors(&tiles);
    assert_eq!(colors, vec![[40, 80, 40, 255], [180, 140, 60, 255]]);
    assert_eq!(
        pixel(&image, scaled_column(0), south_row),
        CLIFF_COLOR,
        "reason=cliff_gray"
    );
    let deep = pixel(&image, scaled_column(1), south_row);
    let shallow = pixel(&image, scaled_column(2), south_row);
    assert!(
        deep[2] > deep[0] && deep[2] > shallow[2],
        "reason=deep_water_tint"
    );
    assert!(shallow[2] > shallow[0], "reason=shallow_water_tint");
    let edge = pixel(&image, scaled_column(3), south_row);
    assert_eq!(
        u32::from(edge[0]),
        40u32 * 45 / 100,
        "reason=unplayable_darkened_055"
    );
    assert!(edge[0] < colors[0][0], "reason=darkened_is_darker");
}

/// 4.1 / 4.3 图标：`icon_specs` 分类 / 合并，`normalize_icons` 与单位点同轴。
#[test]
fn icon_specs_and_normalized_icons_share_the_single_axis() {
    let (base, _) = basic_fixture();
    let units = vec![
        unit("sloc", 0, -256.0, 128.0, 7),
        unit("ngol", 15, 256.0, -128.0, 48),
        unit("ngol", 15, 264.0, -128.0, 49), // 4 世界单位内合并
        unit("ntav", 12, 0.0, 0.0, 50),
        unit("hpea", 1, 64.0, 64.0, 51),   // 玩家单位不产静态图标
        unit("hfoo", 12, 320.0, 64.0, 52), // owner=12 野怪
    ];
    let map = parsed(base.heightfield, units);
    let specs = icon_specs(&map);
    // 6 个摆放：2 个 ngol 4 世界单位内合并、玩家单位不产图标 ⇒ 4 类规格。
    assert_eq!(specs.len(), 4, "reason=classify_and_merge");
    assert!(
        specs
            .iter()
            .any(|s| s.kind == MinimapIconKind::StartLocation)
    );
    assert_eq!(
        specs
            .iter()
            .filter(|s| s.kind == MinimapIconKind::GoldMine)
            .count(),
        1,
        "reason=gold_mine_merged_within_256_units"
    );
    let icons = normalize_icons(&specs, EXTENT);
    assert_eq!(icons.len(), specs.len());
    let flip = north_up_axis_flip(EXTENT).expect("reason=flip_decidable");
    assert_eq!(flip, true, "reason=screen_y_down_uv_north_up");
    for (icon, spec) in icons.iter().zip(&specs) {
        assert_eq!(icon.nx, presentation_x(f64::from(spec.x), EXTENT));
        assert_eq!(icon.ny, presentation_y(f64::from(spec.y), EXTENT));
        assert!(icon.nx >= 0.0 && icon.nx <= 1.0 && icon.ny >= 0.0 && icon.ny <= 1.0);
    }
    // 北地标翻转后 ny 更小（画布上方），与栅格北侧色在同一北朝上轴。
    let north = normalize_icons(
        &[MinimapIconSpec {
            x: 0.0,
            y: 4.0,
            kind: MinimapIconKind::GoldMine,
        }],
        EXTENT,
    );
    let south = normalize_icons(
        &[MinimapIconSpec {
            x: 0.0,
            y: -4.0,
            kind: MinimapIconKind::GoldMine,
        }],
        EXTENT,
    );
    assert!(
        north[0].ny < south[0].ny,
        "reason=icons_share_raster_north_up_axis"
    );
}

/// 4.2 显式降级：输入缺失返回 `None`、结构化英文日志、程序化底不冒充真图，
/// 且底图注入与点击都不改 `compute_state_hash()` / `capture_snapshot()`。
#[test]
fn degrade_path_is_explicit_and_keeps_state_hash() {
    let (map, tiles) = basic_fixture();
    assert_eq!(rasterize_minimap(&map, &[]), None, "reason=missing_tileset");
    let mut broken = map.clone();
    broken.heightfield.ground_textures.pop();
    assert_eq!(
        rasterize_minimap(&broken, &tiles),
        None,
        "reason=array_length_mismatch"
    );
    let empty = RgbaImage {
        width: 0,
        height: 0,
        pixels: Vec::new(),
    };
    assert_eq!(
        nearest_contain_pad(&empty, 256),
        None,
        "reason=degenerate_source"
    );
    // 结构化日志：装配期缺真图 / 栅格化输入缺失 / 空底图三层均显式 `reason=`。
    let app_src = include_str!("app.rs");
    let map_src = include_str!("real_map.rs");
    let skin_src = include_str!("hud_skin.rs");
    assert!(app_src.contains("reason=export_has_no_war3mapMap_png"));
    assert!(app_src.contains("fallback=procedural_backdrop"));
    assert!(map_src.contains("reason=missing_tileset_or_heightfield"));
    assert!(map_src.contains("fallback=procedural_backdrop"));
    assert!(skin_src.contains("fallback=colored_checker"));
    assert!(app_src.contains("MINIMAP_RASTER_GRID"));
    // 点击只平移表现层相机，MUST NOT 生成权威命令（R1.4 / R13.4）。
    assert!(app_src.contains("CameraAction::Pan"));
    let click = &app_src[app_src
        .find("if let Some(click) = interaction.minimap_click")
        .unwrap()
        ..app_src
            .find("let pending = if let Some(key) = interaction.command_hotkey")
            .unwrap()];
    assert!(!click.contains("CommandKind::Move"));
    // 零权威状态改动基线：两端同种子同定义逐帧哈希一致。
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: 0xC0FFEE,
    };
    let a = RtsMatch::create_with_world(config, StaticWorld::default());
    let b = RtsMatch::create_with_world(config, StaticWorld::default());
    assert_eq!(a.compute_state_hash(), b.compute_state_hash());
    assert_eq!(a.first_difference(&b), None);
    assert_eq!(
        format!("{:?}", a.capture_snapshot()),
        format!("{:?}", b.capture_snapshot())
    );
}

/// 4.3 / 4.4 判据：底图 / 单位点 / 图标 / 视口框 / 迷雾遮罩共用同一归一化轴。
#[derive(Clone, Debug, PartialEq)]
struct AxisFrame {
    backdrop_grid: usize,
    fog_grid: usize,
    icons: Vec<MinimapIcon>,
    specs: Vec<MinimapIconSpec>,
    points: Vec<(f32, f32, u8)>,
    viewport: Option<[[f32; 2]; 4]>,
    corners: Vec<[f64; 2]>,
    extent: f32,
}

fn axis_alignment(frame: &AxisFrame) -> Option<()> {
    if frame.backdrop_grid != MINIMAP_RASTER_SIZE || frame.fog_grid != FOG_GRID_SIDE {
        return None;
    }
    if frame.icons.len() != frame.specs.len() {
        return None;
    }
    let flip = north_up_axis_flip(frame.extent)?;
    // 只翻 v（`Vector2(u, 1.0-v)`），u 不翻；与栅格 `(height-1-j)` 同源。
    let axis = |world: f64, flipped: bool| {
        if flipped {
            north_up_axis(normalized_axis(world, frame.extent), flip)
        } else {
            normalized_axis(world, frame.extent)
        }
    };
    for (icon, spec) in frame.icons.iter().zip(&frame.specs) {
        let nx = axis(f64::from(spec.x), false).clamp(0.0, 1.0);
        let ny = axis(f64::from(spec.y), true).clamp(0.0, 1.0);
        if icon.nx != nx || icon.ny != ny {
            return None;
        }
    }
    for (nx, ny, _) in &frame.points {
        if *nx < 0.0 || *nx > 1.0 || *ny < 0.0 || *ny > 1.0 {
            return None;
        }
    }
    let viewport = frame.viewport?;
    if viewport.len() != frame.corners.len() {
        return None;
    }
    for (point, corner) in viewport.iter().zip(&frame.corners) {
        let expected = presentation_viewport(*corner, frame.extent);
        if point[0] != expected[0] || point[1] != expected[1] {
            return None;
        }
    }
    Some(())
}

fn synthetic_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 2.0,
        origin: [-1.0, -1.0],
        cliff_layers: 1,
        water_level: 0.0,
    }
}

fn mapper(extent: f32) -> ScreenMapper {
    let terrain = synthetic_terrain();
    let camera = Camera::new(1.0).with_pan([0.0, 0.0]).with_zoom(1.0);
    let projection = ScreenProjection::with_viewport(&camera, &terrain, 256.0, 256.0, [0.0, 0.0]);
    ScreenMapper::new(256.0, 256.0, f64::from(extent), [0.0, 0.0], 1.0).with_projection(projection)
}

/// 4.3：只有 VISIBLE 格敌方单位点进入 `points`，迷雾网格不进权威快照。
#[test]
fn normalized_axis_is_shared_and_fog_stays_presentation_only() {
    let (base, tiles) = basic_fixture();
    let specs = icon_specs(&parsed(
        base.heightfield.clone(),
        vec![
            unit("sloc", 0, -256.0, 128.0, 7),
            unit("ngol", 15, 256.0, -128.0, 48),
        ],
    ));
    let view = WorldView {
        tick: 1,
        rng: 0,
        entities: vec![
            EntityView {
                id: 1,
                x: -8 * SCALE / 64,
                y: 8 * SCALE / 64,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: 1,
                alive: true,
                has_target: false,
            },
            EntityView {
                id: 2,
                x: 0,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: 2,
                alive: true,
                has_target: false,
            },
            EntityView {
                id: 3,
                x: 40 * SCALE / 64,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: 2,
                alive: true,
                has_target: false,
            },
        ],
    };
    let sim = RtsMatch::create_with_world(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: 0xC0FFEE,
        },
        StaticWorld::default(),
    );
    let snapshot = sim.capture_snapshot();
    let hash_before = sim.compute_state_hash();
    let mut fog = FogGrid::new(1);
    fog.observe(&view, &snapshot, &[], &BTreeMap::new(), 1);
    let sm = mapper(EXTENT);
    let corners = sm
        .viewport_ground_corners()
        .expect("reason=projection_present")
        .to_vec();
    let image = rasterize_minimap(&parsed(base.heightfield, Vec::new()), &tiles)
        .expect("reason=raster_inputs_present");
    let model = HudModel::collect_with_fog(&view, &snapshot, &BTreeSet::new(), &[], &sm, 1, &fog)
        .with_minimap_backdrop(Some(minimap_backdrop(&image, MINIMAP_RASTER_SIZE)))
        .with_minimap_icons(normalize_icons(&specs, EXTENT));
    let frame = AxisFrame {
        backdrop_grid: model.minimap.backdrop.as_ref().map_or(0, |b| b.grid),
        fog_grid: model.minimap.fog.as_ref().map_or(0, |f| f.grid),
        icons: model.minimap.icons.clone(),
        specs: specs.clone(),
        points: model
            .minimap
            .points
            .iter()
            .map(|p| (p.nx, p.ny, p.owner))
            .collect(),
        viewport: model.minimap.viewport,
        corners: corners.clone(),
        extent: EXTENT,
    };
    axis_alignment(&frame).expect("reason=formal_axis_aligned");
    assert_eq!(model.minimap.extent, EXTENT);
    assert!(
        !model
            .minimap
            .points
            .iter()
            .any(|p| p.owner == 2 && p.nx > 0.9),
        "reason=only_visible_enemy_points"
    );
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=fog_is_read_only"
    );
    assert_eq!(
        format!("{:?}", sim.capture_snapshot()),
        format!("{:?}", snapshot)
    );
    // M3 起迷雾是 `w3-core` 分槽权威态、MUST 进 `Snapshot` 顶层字段；
    // 表现层 `FogGrid` 只是 owned 只读投影，MUST NOT 被塞进快照。
    let snapshot_src = include_str!("../../w3-core/src/snapshot.rs");
    assert!(!snapshot_src.contains("FogGrid"));
    assert!(snapshot_src.contains("pub fog_of_war: FogOfWarState"));
}

/// 4.4 反向验证（形态①）：单独翻图标 Y / 视口框改用另一套缩放 /
/// 迷雾网格塞进 Snapshot，断言必红、恢复正式态通过，元断言防恒真。
#[test]
fn reverse_validation_axis_defects_fail_the_same_criterion() {
    let (base, _) = basic_fixture();
    let specs = icon_specs(&parsed(
        base.heightfield,
        vec![
            unit("sloc", 0, -256.0, 128.0, 7),
            unit("ngol", 15, 256.0, -128.0, 48),
        ],
    ));
    let sm = mapper(EXTENT);
    let corners = sm
        .viewport_ground_corners()
        .expect("reason=projection_present")
        .to_vec();
    let flip = north_up_axis_flip(EXTENT).expect("reason=flip_decidable");
    assert_eq!(flip, true);
    let viewport = corners
        .iter()
        .map(|c| presentation_viewport(*c, EXTENT))
        .collect::<Vec<_>>();
    let formal = AxisFrame {
        backdrop_grid: MINIMAP_RASTER_SIZE,
        fog_grid: FOG_GRID_SIDE,
        icons: normalize_icons(&specs, EXTENT),
        specs: specs.clone(),
        points: vec![(0.5, 0.5, 1), (0.3, 0.3, 2)],
        viewport: Some(viewport.try_into().expect("reason=four_corners")),
        corners: corners.clone(),
        extent: EXTENT,
    };
    axis_alignment(&formal).expect("reason=formal_passes");
    let mut icon_flip = formal.clone();
    for icon in &mut icon_flip.icons {
        icon.ny = 1.0 - icon.ny;
    }
    let mut viewport_scale = formal.clone();
    viewport_scale.viewport = Some(
        corners
            .iter()
            .map(|c| {
                [
                    normalized_axis(c[0], EXTENT * 2.0),
                    presentation_viewport(*c, EXTENT)[1],
                ]
            })
            .collect::<Vec<_>>()
            .try_into()
            .expect("reason=four_corners"),
    );
    let mut fog_in_snapshot = formal.clone();
    fog_in_snapshot.fog_grid = 0;
    let mut backdrop_grid = formal.clone();
    backdrop_grid.backdrop_grid = 32;
    let defects = [
        ("reason=icon_y_flip", icon_flip),
        ("reason=viewport_other_scale", viewport_scale),
        ("reason=fog_grid_in_snapshot", fog_in_snapshot),
        ("reason=procedural_grid_as_real_backdrop", backdrop_grid),
    ];
    for (label, defect) in defects {
        assert_ne!(
            defect, formal,
            "{label}: reason=criterion_must_not_be_tautological"
        );
        assert!(
            axis_alignment(&defect).is_none(),
            "{label}: reason=defect_must_fail"
        );
    }
    axis_alignment(&formal).expect("reason=formal_restored");
}
