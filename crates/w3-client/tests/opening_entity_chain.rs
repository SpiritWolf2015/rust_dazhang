//! 真窗口 `dynamic_units=true` 完整装配链的金矿 CPU 诊断回归。
//!
//! 背景：真窗口第六次反馈「还是没有金矿、镜头角度不对」，此前自测 fixture
//! 大多走 `assemble_from` / 合成地图（静态标记含金矿形状），与联机入口
//! `lan_launch.rs:308` → `assemble_for_lan`（`dynamic_units=true`）→
//! `bind_opening_entities` → `ClientApp` → `FogGrid::observe` →
//! `Scene::drawable_instances` 的真实装配链不同口径。本文件不猜断环，按
//! 六环逐项打印英文 `key=value` 事实，覆盖模型键、派生实体绑定、迷雾格、
//! 实例顶点与内容区屏幕盒。
//!
//! 本机无 `config.toml` / 导出数据时按 `real_map_e2e.rs` 口径显式跳过
//! （`skip=... reason=no_export_data`）；导出资产不全时同样显式跳过并打印
//! `assemble_for_lan` 给出的具体缺键 / glTF / 贴图原因，不冒充通过、
//! 不硬编码本机资产路径进仓库断言。全部只读装配与表现层派生，
//! 不改权威状态 / 哈希 / 快照，不改表现层常量与实现逻辑、不开 GPU 窗口。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use w3_client::camera::{CameraState, OPENING_PAN, OPENING_ZOOM};
use w3_client::faction::FactionSelection;
use w3_client::fog::{FOG_HALF_EXTENT_RAW, FOG_SIGHT_DAY_RAW, FogGrid};
use w3_client::melee::Race;
use w3_client::melee::lan_seats::SeatPlan;
use w3_client::melee::lan_setup::LanOpening;
use w3_client::real_map::{RealMap, RealMapPaths, assemble_for_lan, load_paths};
use w3_client::runtime_models::{
    DerivedPlacementSources, LAN_OPENING_SEAT_KEYS, RuntimeModelPlan, bind_opening_entities,
};
use w3_client::viewport::ViewportLayout;
use w3_core::{DefId, RtsMatch, SCALE, Snapshot, WorldView};
use w3_net::melee::{SEAT_ONE, SEAT_TWO};
use w3_render::{
    FrameInput, Model, ModelLibrary, RenderFogVisibility, Scene, ScreenProjection, StaticShape,
};

/// 联机生产入口的固定种子（与 `lan_launch.rs` 一致）。
const SEED: u64 = 0x5eed;
/// 导出坐标 → 表现层世界单位的缩放分母（与 `WORLD_SCALE=1/64` 同源）。
const COORDINATE_DIVISOR: f64 = 64.0;
/// 诊断用真窗口物理尺寸（只作视区口径，不读墙钟 / 不查本机 DPI）。
const WINDOW_WIDTH: u32 = 1600;
const WINDOW_HEIGHT: u32 = 900;
const PIXELS_PER_POINT: f32 = 1.0;
/// 金矿 FourCC。
const GOLD_MINE_ID: &str = "ngol";

/// 一整条真窗口装配链的产物，供六环诊断共享，避免重建第二套模拟。
struct Chain {
    parsed: w3_content::ParsedMap,
    map: RealMap,
    seat_plan: SeatPlan,
    opening: LanOpening,
    derived: DerivedPlacementSources,
    library: ModelLibrary,
    sim: RtsMatch,
    bound: usize,
    gold_ids: BTreeSet<u64>,
    seat: u8,
}

/// 相对 integration test crate 根定位仓库根。
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 把 gitignored `config.toml` 的相对路径按仓库根解析。
fn rooted(path: &Path, root: &Path) -> PathBuf {
    if path.is_relative() {
        root.join(path)
    } else {
        path.to_path_buf()
    }
}

fn rooted_paths(paths: RealMapPaths, root: &Path) -> RealMapPaths {
    RealMapPaths {
        map_dir: rooted(&paths.map_dir, root),
        tileset_table: paths.tileset_table.map(|p| rooted(&p, root)),
        minimap_image: paths.minimap_image.map(|p| rooted(&p, root)),
        tileset_dir: paths.tileset_dir.map(|p| rooted(&p, root)),
        models_dir: paths.models_dir.map(|p| rooted(&p, root)),
        models_source: paths.models_source,
        slk_dir: paths.slk_dir.map(|p| rooted(&p, root)),
        water_texture: paths.water_texture.map(|p| rooted(&p, root)),
        ui_texture_dir: paths.ui_texture_dir.map(|p| rooted(&p, root)),
        fdf_dir: paths.fdf_dir.map(|p| rooted(&p, root)),
        fonts_dir: paths.fonts_dir.map(|p| rooted(&p, root)),
    }
}

/// 本机资产齐备时给出 (仓库根, 绝对路径表, 冻结定义目录)；否则显式跳过。
fn local_export() -> Option<(PathBuf, RealMapPaths, PathBuf)> {
    let root = workspace_root();
    let config = root.join("config.toml");
    if !config.exists() {
        eprintln!("skip=opening_entity_chain reason=no_local_config");
        return None;
    }
    let paths = match load_paths(&config) {
        Ok(paths) => rooted_paths(paths, &root),
        Err(error) => {
            eprintln!("skip=opening_entity_chain reason=invalid_config error={error}");
            return None;
        }
    };
    let required = [
        paths.map_dir.join("terrain-heightfield.yaml"),
        paths.map_dir.join("units.yaml"),
    ];
    if required.iter().any(|path| !path.exists()) {
        eprintln!("skip=opening_entity_chain reason=no_export_data");
        return None;
    }
    if paths.models_dir.is_none() || paths.slk_dir.is_none() {
        eprintln!("skip=opening_entity_chain reason=no_export_data detail=no_model_config");
        return None;
    }
    let defs_dir = root.join("local_data/tables");
    if !defs_dir.exists() {
        eprintln!("skip=opening_entity_chain reason=no_export_data detail=no_defs_dir");
        return None;
    }
    Some((root, paths, defs_dir))
}

/// 把绝对路径表写成 `target/` 下的临时配置，供真实 `assemble_for_lan` 读取。
///
/// `assemble_for_lan` 内部 `load_paths` 之后按当前工作目录解析路径，而
/// `cargo test` 的工作目录是 crate 根；真窗口从仓库根启动。这里只把同一份
/// `config.toml` 的键值改为绝对路径后落到 gitignored `target/`，使被测入口
/// 仍是生产 `assemble_for_lan`，不改变其装配分支，也不改进程工作目录。
fn absolute_config(root: &Path, paths: &RealMapPaths) -> PathBuf {
    let mut text = String::new();
    let mut push = |key: &str, value: Option<&Path>| {
        if let Some(value) = value {
            text.push_str(&format!("{} = \"{}\"\n", key, value.display()));
        }
    };
    push("map_dir", Some(&paths.map_dir));
    push("tileset_table", paths.tileset_table.as_deref());
    push("minimap_image", paths.minimap_image.as_deref());
    push("tileset_dir", paths.tileset_dir.as_deref());
    push("models_dir", paths.models_dir.as_deref());
    push("slk_dir", paths.slk_dir.as_deref());
    push("water_texture", paths.water_texture.as_deref());
    push("ui_texture_dir", paths.ui_texture_dir.as_deref());
    let models_source = match paths.models_source {
        w3_content::Wc3ModelSource::Project => "project",
        w3_content::Wc3ModelSource::GodotStatic => "godot-static",
    };
    text.push_str(&format!("models_source = \"{models_source}\"\n"));
    let path = root.join("target/opening_chain_config.toml");
    std::fs::write(&path, text).expect("reason=temp_config_write_failed");
    path
}

/// 与 `ClientApp::presentation_entity_defs` 同口径的只读定义表。
fn presentation_entity_defs(snapshot: &Snapshot) -> BTreeMap<u64, DefId> {
    snapshot
        .positions
        .iter()
        .filter(|pos| pos.def_id != 0)
        .map(|pos| (pos.entity, pos.def_id))
        .collect()
}

/// 金矿派生实体编号：登记段索引 ↔ 实际派生 `EntityId` 配对中筛 `ngol`。
fn gold_entity_ids(
    parsed: &w3_content::ParsedMap,
    derived: &DerivedPlacementSources,
) -> BTreeSet<u64> {
    derived
        .pairs()
        .filter(|(_, index)| {
            parsed
                .units
                .get(*index)
                .is_some_and(|unit| unit.type_id == GOLD_MINE_ID)
        })
        .map(|(id, _)| id)
        .collect()
}

/// 按 `lan_launch.rs` 联机顺序构造整条链；无本机资产时返回 `None`。
fn run_chain() -> Option<Chain> {
    let (root, paths, defs_dir) = local_export()?;
    let parsed = w3_content::load_map(&paths.map_dir).expect("reason=load_map_failed");
    let config = absolute_config(&root, &paths);
    // 缺 war3 导出资源时 `assemble_for_lan` 会显式报出缺哪个 glTF / 贴图 /
    // 配置键；诊断链按既有「导出数据不全」口径打印完整原因后跳过，
    // 不静默降级成几何体、也不让 panic 掩盖排查信息。
    let map = match assemble_for_lan(&parsed, &config) {
        Ok(map) => map,
        Err(error) => {
            eprintln!("skip=opening_entity_chain reason=incomplete_export_assets error={error}");
            return None;
        }
    };
    let defs = w3_app::load_export_definitions(&defs_dir).expect("reason=load_definitions_failed");
    let injection =
        w3_app::inject_map_with_definitions(&parsed, &defs).expect("reason=inject_map_failed");
    let frozen = injection.definitions.clone();
    let seat_plan = SeatPlan::from_map(&parsed, &frozen).expect("reason=seat_plan_failed");
    // 双真人 Melee：`ai_target=None`，与 CLI 夹具的合法 Welcome 口径一致。
    let opening = LanOpening::from_melee(&injection, &parsed, &frozen, None, 0)
        .expect("reason=melee_start_commands_failed");
    let mut sim = w3_app::create_match(&injection, SEED);
    for command in &opening.commands {
        sim.submit_command(*command)
            .expect("reason=frame0_rejected");
    }
    sim.step();
    let derived = DerivedPlacementSources::new(&frozen, &sim.static_placement_state())
        .expect("reason=derived_sources_failed");
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    let plan = RuntimeModelPlan::from_faction(FactionSelection::with_races(
        Race::Human,
        Race::Human.opponent(),
    ));
    plan.bind_seats(&mut library);
    library.bind_seat(
        SEAT_ONE,
        LAN_OPENING_SEAT_KEYS.unit,
        LAN_OPENING_SEAT_KEYS.building,
    );
    library.bind_seat(
        SEAT_TWO,
        LAN_OPENING_SEAT_KEYS.unit,
        LAN_OPENING_SEAT_KEYS.building,
    );
    let (bound, _) = bind_opening_entities(
        &mut library,
        &opening.commands,
        &parsed.units,
        &map.entity_models,
        &derived,
    )
    .expect("reason=bind_opening_entities_failed");
    let gold_ids = gold_entity_ids(&parsed, &derived);
    Some(Chain {
        parsed,
        map,
        seat_plan,
        opening,
        derived,
        library,
        sim,
        bound,
        gold_ids,
        seat: SEAT_ONE,
    })
}

/// 第 1 环：`ParsedMap` 的 `ngol` 摆放数量与坐标（导出单位 / 表现层世界）。
fn diag_ring1(parsed: &w3_content::ParsedMap) -> usize {
    let gold: Vec<_> = parsed
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| unit.type_id == GOLD_MINE_ID)
        .collect();
    eprintln!(
        "ring=1 parsed_map ngol_count={} units={} doodads={} divisor={}",
        gold.len(),
        parsed.units.len(),
        parsed.doodads.len(),
        COORDINATE_DIVISOR
    );
    for (index, unit) in &gold {
        eprintln!(
            "ring=1 gold index={} export_x={} export_y={} world_x={} world_y={} owner={} creation_number={}",
            index,
            unit.position.x,
            unit.position.y,
            unit.position.x / COORDINATE_DIVISOR,
            unit.position.y / COORDINATE_DIVISOR,
            unit.owner,
            unit.creation_number
        );
    }
    gold.len()
}

/// 第 2 环：`assemble_for_lan` 后的模型键 / 静态顶点 / 标记 / 装配统计。
fn diag_ring2(map: &RealMap) {
    let key = format!("map-unit:{GOLD_MINE_ID}");
    let triangles = map
        .entity_models
        .get(&key)
        .map_or(0, |model| model.triangle_count());
    let gold_markers = map
        .markers
        .iter()
        .filter(|marker| marker.shape == StaticShape::GoldMine)
        .count();
    let gold_positions: Vec<[f32; 2]> = map
        .markers
        .iter()
        .filter(|marker| marker.shape == StaticShape::GoldMine)
        .map(|marker| [marker.x, marker.y])
        .collect();
    let stats = &map.model_stats;
    eprintln!(
        "ring=2 assemble_for_lan key={} key_present={} triangles={} entity_models={} static_model_vertices={} markers={} gold_mine_markers={} gold_marker_positions={:?}",
        key,
        map.entity_models.contains_key(&key),
        triangles,
        map.entity_models.len(),
        map.static_model_vertices.len(),
        map.markers.len(),
        gold_markers,
        gold_positions
    );
    eprintln!(
        "ring=2 model_stats placements={} resolved={} skipped={} static_vertices={} entity_models={} cache_hits={} budget_truncated={} texture_layers={}",
        stats.placements,
        stats.resolved,
        stats.skipped,
        stats.static_vertices,
        stats.entity_models,
        stats.cache_hits,
        stats.budget_truncated,
        stats.texture_layers
    );
    for (name, model) in &map.entity_models {
        if name.starts_with("map-unit:") {
            eprintln!(
                "ring=2 dynamic_key name={} triangles={} empty={}",
                name,
                model.triangle_count(),
                model.is_empty()
            );
        }
    }
}

/// 第 3 环：帧 0 命令 / 派生段 / 模型库对金矿实体 ID 的绑定。
fn diag_ring3(chain: &Chain, view: &WorldView) {
    let ids: Vec<u64> = chain.gold_ids.iter().copied().collect();
    eprintln!(
        "ring=3 opening commands={} frame={} bound={} derived_pairs={} derived_entity_ids={} placement_indices={} view_entities={} view_tick={}",
        chain.opening.commands.len(),
        chain.opening.frame,
        chain.bound,
        chain.derived.pairs().count(),
        chain.derived.entity_ids.len(),
        chain.derived.placement_indices.len(),
        view.entities.len(),
        view.tick
    );
    let ngol_indices: Vec<usize> = chain
        .parsed
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| unit.type_id == GOLD_MINE_ID)
        .map(|(index, _)| index)
        .collect();
    let paired: Vec<(u64, usize)> = chain
        .derived
        .pairs()
        .filter(|(_, index)| ngol_indices.contains(index))
        .collect();
    eprintln!(
        "ring=3 derived ngol_indices={:?} paired={:?} gold_ids={:?}",
        ngol_indices, paired, ids
    );
    for id in &ids {
        let entity = view.entities.iter().find(|e| e.id == *id);
        let key = chain.library.entity_binding(*id);
        eprintln!(
            "ring=3 gold entity={} binding={:?} in_view={} x_raw={} y_raw={} owner={} alive={} world_x={} world_y={}",
            id,
            key,
            entity.is_some(),
            entity.map_or(0, |e| e.x),
            entity.map_or(0, |e| e.y),
            entity.map_or(0, |e| e.owner),
            entity.is_some_and(|e| e.alive),
            entity.map_or(0.0, |e| e.x as f64 / SCALE as f64),
            entity.map_or(0.0, |e| e.y as f64 / SCALE as f64),
        );
    }
}

/// 第 4 环：`FogGrid::observe` 后的可见集合与金矿所在格三态。
fn diag_ring4(
    chain: &Chain,
    view: &WorldView,
    snapshot: &Snapshot,
    entity_defs: &BTreeMap<u64, DefId>,
) -> RenderFogVisibility {
    let mut grid = FogGrid::new(chain.seat);
    grid.observe(view, snapshot, &[], entity_defs, chain.seat);
    let visible = grid.visible_entity_ids(view);
    let remembered = grid.remembered_entity_ids(view);
    let counts = grid.counts();
    eprintln!(
        "ring=4 fog local_player={} phase={:?} last_tick={:?} sight_day_raw={} half_extent_raw={} visible_cells={} fogged_cells={} masked_cells={} visible_entities={} remembered_entities={}",
        chain.seat,
        grid.phase(),
        grid.last_tick(),
        FOG_SIGHT_DAY_RAW,
        FOG_HALF_EXTENT_RAW,
        counts.visible,
        counts.fogged,
        counts.masked,
        visible.len(),
        remembered.len()
    );
    let own: Vec<(u64, i64, i64)> = view
        .entities
        .iter()
        .filter(|e| e.owner == chain.seat && e.alive)
        .take(6)
        .map(|e| (e.id, e.x, e.y))
        .collect();
    eprintln!("ring=4 own_units_sample={:?}", own);
    for id in &chain.gold_ids {
        let entity = view.entities.iter().find(|e| e.id == *id);
        let (x, y) = entity.map_or((0, 0), |e| (e.x, e.y));
        let cell = grid.cell_at(x, y);
        eprintln!(
            "ring=4 gold entity={} x_raw={} y_raw={} cell={:?} is_visible={} in_visible_entity_ids={} in_remembered_entity_ids={}",
            id,
            x,
            y,
            cell,
            grid.is_visible(x, y),
            visible.contains(id),
            remembered.contains(id)
        );
    }
    RenderFogVisibility {
        visible_entity_ids: visible,
        remembered_entity_ids: remembered,
    }
}

/// 第 5 环：`Scene::consume` / 迷雾过滤 / 真实模型顶点与屏幕盒。
fn diag_ring5(
    chain: &Chain,
    view: &WorldView,
    visibility: RenderFogVisibility,
) -> (Scene, BTreeMap<u64, ([f64; 2], [f64; 2])>) {
    let mut scene = Scene::default();
    scene.set_entity_models(chain.map.entity_models.clone());
    scene.set_fog_visibility(Some(visibility.clone()));
    scene.consume(FrameInput { view, events: &[] }, &chain.library);
    let drawable = scene.presented_instances();
    eprintln!(
        "ring=5 scene instances={} drawable={} fog_visible_ids={} fallback_diagnostics={}",
        scene.len(),
        drawable.len(),
        visibility.visible_entity_ids.len(),
        scene.fallback_diagnostics().len()
    );
    let camera = true_window_camera(chain);
    let projection = true_window_projection(chain, &camera);
    let boxes = scene.entity_screen_boxes(&chain.map.terrain, &projection);
    for id in &chain.gold_ids {
        let instance = scene.instances().find(|i| i.id == *id);
        let presented = drawable.iter().find(|i| i.id == *id);
        let key = instance.and_then(|i| i.model_key.as_deref());
        let triangles = key
            .and_then(|k| chain.map.entity_models.get(k))
            .map_or(0, |m| m.triangle_count());
        eprintln!(
            "ring=5 gold entity={} in_instances={} model_key={:?} model_triangles={} instance_x={} instance_y={} in_drawable_instances={} diagnostics={:?} screen_box={:?}",
            id,
            instance.is_some(),
            key,
            triangles,
            instance.map_or(0.0, |i| i.x),
            instance.map_or(0.0, |i| i.y),
            presented.is_some(),
            scene.fallback_diagnostics().get(id),
            boxes.get(id)
        );
    }
    let vertices = scene.build_vertices_with_occlusion(&chain.map.terrain, Some(&camera));
    eprintln!(
        "ring=5 build_vertices_with_occlusion total={}",
        vertices.len()
    );
    (scene, boxes)
}

/// 真窗口相机：绝对焦点经 `opening_focus_pan` 单点换算后交给
/// `set_initial_view(OPENING_ZOOM, ...)`，yaw=0。
fn true_window_camera(chain: &Chain) -> w3_render::Camera {
    let aspect =
        ViewportLayout::from_physical(WINDOW_WIDTH, WINDOW_HEIGHT, PIXELS_PER_POINT).aspect();
    let mut state = CameraState::new(aspect);
    let focus = chain
        .seat_plan
        .camera_pan(chain.seat)
        .unwrap_or(OPENING_PAN);
    state.set_initial_view(
        OPENING_ZOOM,
        w3_client::camera::opening_focus_pan(focus, &chain.map.terrain),
    );
    state.camera()
}

/// 内容区投影：与 `ClientApp::mapper` 同一 `ViewportLayout` 口径。
fn true_window_projection(chain: &Chain, camera: &w3_render::Camera) -> ScreenProjection {
    let layout = ViewportLayout::from_physical(WINDOW_WIDTH, WINDOW_HEIGHT, PIXELS_PER_POINT);
    let [x, y, width, height] = layout.content_physical(PIXELS_PER_POINT);
    ScreenProjection::with_viewport(
        camera,
        &chain.map.terrain,
        width as f32,
        height as f32,
        [x as f32, y as f32],
    )
}

/// 第 6 环：当前相机下金矿的屏幕盒 / 理论投影点与内容区判定。
fn diag_ring6(chain: &Chain, view: &WorldView, boxes: &BTreeMap<u64, ([f64; 2], [f64; 2])>) {
    let camera = true_window_camera(chain);
    let projection = true_window_projection(chain, &camera);
    let layout = ViewportLayout::from_physical(WINDOW_WIDTH, WINDOW_HEIGHT, PIXELS_PER_POINT);
    let [x, y, width, height] = layout.content_physical(PIXELS_PER_POINT);
    let (eye, target) = camera.eye_and_target(&chain.map.terrain);
    eprintln!(
        "ring=6 camera zoom={} yaw={} horizontal={:?} pan={:?} eye={:?} target={:?} content=[{},{},{},{}] viewport_size={:?} viewport_offset={:?}",
        camera.zoom,
        camera.yaw,
        w3_render::CAMERA_HORIZONTAL,
        camera.pan,
        eye,
        target,
        x,
        y,
        width,
        height,
        projection.viewport_size(),
        projection.viewport_offset()
    );
    let in_content = |min: [f64; 2], max: [f64; 2]| {
        min[0] >= x as f64
            && max[0] <= (x + width) as f64
            && min[1] >= y as f64
            && max[1] <= (y + height) as f64
    };
    for id in &chain.gold_ids {
        let entity = view.entities.iter().find(|e| e.id == *id);
        let (raw_x, raw_y) = entity.map_or((0, 0), |e| (e.x, e.y));
        let world_x = raw_x as f64 / SCALE as f64;
        let world_y = raw_y as f64 / SCALE as f64;
        let ground = chain
            .map
            .terrain
            .height_at_world(world_x as f32, world_y as f32);
        let point = projection.project_world_point(world_x, world_y, f64::from(ground));
        let box_info = boxes.get(id);
        eprintln!(
            "ring=6 gold entity={} world_x={} world_y={} ground_z={} projected_point={:?} screen_box={:?} box_inside_content={}",
            id,
            world_x,
            world_y,
            ground,
            point,
            box_info,
            box_info.is_some_and(|(min, max)| in_content(*min, *max))
        );
    }
}

/// 六环诊断主入口：只断言诊断链本身走通，不冒充金矿已上屏。
#[test]
fn opening_gold_mine_chain_diagnostic() {
    let Some(chain) = run_chain() else {
        return;
    };
    let view = chain.sim.read_view();
    let snapshot = chain.sim.capture_snapshot();
    let entity_defs = presentation_entity_defs(&snapshot);
    let gold_count = diag_ring1(&chain.parsed);
    assert_eq!(gold_count, 4, "reason=echo_isles_has_four_gold_mines");
    assert!(
        !chain.gold_ids.is_empty(),
        "reason=gold_ids_must_be_derived"
    );
    diag_ring2(&chain.map);
    diag_ring3(&chain, &view);
    let visibility = diag_ring4(&chain, &view, &snapshot, &entity_defs);
    let (_, boxes) = diag_ring5(&chain, &view, visibility);
    diag_ring6(&chain, &view, &boxes);
    eprintln!("verdict=diagnostic_complete rings=6 scope=presentation_only");
}

/// 正式判据：金矿必须同时通过迷雾过滤、进入可绘制实例、且屏幕盒落在内容区。
///
/// 当前真窗口装配链未满足该判据，故标记 ignored；下一轮修复后再启用，
/// MUST NOT 放宽判据冒充通过。
#[test]
#[ignore = "reason=gold_mine_chain_not_yet_fixed"]
fn gold_mine_reaches_true_window_content() {
    let Some(chain) = run_chain() else {
        return;
    };
    let view = chain.sim.read_view();
    let snapshot = chain.sim.capture_snapshot();
    let entity_defs = presentation_entity_defs(&snapshot);
    let visibility = diag_ring4(&chain, &view, &snapshot, &entity_defs);
    let (_, boxes) = diag_ring5(&chain, &view, visibility.clone());
    diag_ring6(&chain, &view, &boxes);
    let layout = ViewportLayout::from_physical(WINDOW_WIDTH, WINDOW_HEIGHT, PIXELS_PER_POINT);
    let [x, y, width, height] = layout.content_physical(PIXELS_PER_POINT);
    for id in &chain.gold_ids {
        assert!(
            visibility.visible_entity_ids.contains(id),
            "reason=gold_mine_must_be_fog_visible entity={id}"
        );
        assert!(
            boxes.contains_key(id),
            "reason=gold_mine_must_have_screen_box entity={id}"
        );
        let (min, max) = boxes[id];
        assert!(
            min[0] >= x as f64
                && max[0] <= (x + width) as f64
                && min[1] >= y as f64
                && max[1] <= (y + height) as f64,
            "reason=gold_mine_box_inside_content entity={id} min={min:?} max={max:?}"
        );
    }
}
