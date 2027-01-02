use super::*;
use crate::model_geometry::expand_model;
use w3_core::EntityView;

fn entity(id: u64, owner: u8, x: i64) -> EntityView {
    EntityView {
        id,
        x,
        y: 0,
        facing: 0,
        speed: 3 * SCALE,
        hp: 100,
        owner,
        alive: true,
        has_target: false,
    }
}

fn view(tick: u64, entities: Vec<EntityView>) -> WorldView {
    WorldView {
        tick,
        rng: 0,
        entities,
    }
}

fn event(sequence: u64, entity: u64, kind: EventKind) -> Event {
    Event {
        frame: 0,
        sequence,
        entity,
        kind,
    }
}

fn terrain() -> TerrainMesh {
    let hf: w3_content::TerrainHeightfield = serde_yml::from_str(
        r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,
            "heights":[0,0,0,0]}"#,
    )
    .unwrap();
    TerrainMesh::from_heightfield(&hf).unwrap()
}

#[test]
fn consume_builds_instances_from_read_only_view() {
    let mut scene = Scene::default();
    let view = view(1, vec![entity(1, 2, 65536), entity(2, 3, -131072)]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    assert_eq!(scene.len(), 2);
    assert_eq!(scene.last_tick(), 1);
    let ids: Vec<u64> = scene.instances().map(|i| i.id).collect();
    assert_eq!(ids, vec![1, 2]);
    let first = scene.instances().next().unwrap();
    assert!((first.target_x - 1.0).abs() < 1e-6);
    assert_eq!(first.team, 2);
    // 空模型库 → 资源缺失，单位不显示。
    assert_eq!(first.model_key, None);
}

#[test]
fn despawned_entities_are_removed() {
    let mut scene = Scene::default();
    let library = ModelLibrary::default();
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 0, 0), entity(2, 0, 0)]),
            events: &[],
        },
        &library,
    );
    assert_eq!(scene.len(), 2);
    scene.consume(
        FrameInput {
            view: &view(2, vec![entity(1, 0, 0)]),
            events: &[],
        },
        &library,
    );
    assert_eq!(scene.len(), 1);
}

#[test]
fn events_are_deduplicated_by_sequence() {
    let mut scene = Scene::default();
    let view = view(1, vec![entity(1, 0, 0)]);
    let events = vec![
        event(1, 1, EventKind::AttackHit),
        event(2, 1, EventKind::Arrived),
    ];
    let library = ModelLibrary::default();
    scene.consume(
        FrameInput {
            view: &view,
            events: &events,
        },
        &library,
    );
    assert_eq!(scene.applied_events(), 2);
    assert_eq!(scene.max_sequence(), Some(2));

    // 重复投递同一批：全部被去重。
    scene.consume(
        FrameInput {
            view: &view,
            events: &events,
        },
        &library,
    );
    assert_eq!(scene.applied_events(), 2);

    // 新 sequence 才被应用。
    scene.consume(
        FrameInput {
            view: &view,
            events: &[event(3, 1, EventKind::Died)],
        },
        &library,
    );
    assert_eq!(scene.applied_events(), 3);
    assert_eq!(scene.max_sequence(), Some(3));
}

#[test]
fn interpolation_only_moves_visual_position() {
    let mut scene = Scene::default();
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 0, 0)]),
            events: &[],
        },
        &ModelLibrary::default(),
    );
    // 制造一次位置推进。
    scene.consume(
        FrameInput {
            view: &view(2, vec![entity(1, 0, 131072)]),
            events: &[],
        },
        &ModelLibrary::default(),
    );
    let instance = scene.instances().next().unwrap();
    assert_eq!(instance.prev_x, 0.0);
    assert_eq!(instance.target_x, 2.0);
    scene.interpolate_all(0.5);
    let instance = scene.instances().next().unwrap();
    assert!((instance.x - 1.0).abs() < 1e-6);
    // 逻辑目标不受插值影响。
    assert_eq!(instance.target_x, 2.0);
    assert_eq!(instance.prev_x, 0.0);
}

#[test]
fn build_vertices_is_deterministic_and_skips_missing_models() {
    let mut library = ModelLibrary::default();
    library.insert("default", crate::model::Model::default());
    let mut scene = Scene::default();
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 0, 65536)]),
            events: &[],
        },
        &library,
    );
    let mesh = terrain();
    let a = scene.build_vertices(&mesh);
    let b = scene.build_vertices(&mesh);
    assert_eq!(a, b, "顶点生成必须可复现");
    // 缺真实模型时必须显式跳过几何，不再降级程序化四面体。
    assert_eq!(a.len(), mesh.indices.len());
    assert_eq!(
        scene.fallback_diagnostics().get(&1),
        Some(&REASON_MODEL_KEY_MISSING)
    );
}

fn test_instance(key: &str, team: u8) -> Instance {
    Instance {
        id: 1,
        x: 0.0,
        y: 0.0,
        prev_x: 0.0,
        prev_y: 0.0,
        target_x: 0.0,
        target_y: 0.0,
        facing: 0.0,
        team,
        hp: 100,
        alive: true,
        model_key: Some(key.to_string()),
        sequence: 0,
    }
}

#[test]
fn typed_markers_produce_distinct_geometry() {
    let mesh = terrain();
    let keys = [
        "default",
        "peasant",
        "soldier",
        "town-hall",
        "barracks",
        "gold-mine",
        "tree",
    ];
    let mut counts = Vec::new();
    for key in keys {
        let instance = test_instance(key, 1);
        let mut vertices = Vec::new();
        append_typed_marker(&mut vertices, &instance, &mesh, key);
        assert!(!vertices.is_empty());
        assert!(vertices.iter().all(|v| v.surface < 0.0));
        counts.push(vertices.len());
    }
    let distinct: std::collections::BTreeSet<usize> = counts.iter().copied().collect();
    assert!(distinct.len() >= 3, "不同实体类型必须呈现不同几何");
    assert_ne!(counts[3], counts[5], "主城与金矿几何必须不同");
    assert_ne!(counts[1], counts[3], "农民与主城几何必须不同");
}

#[test]
fn display_hints_derive_team_color_ring_and_hp() {
    let red = display_hints(1, 50, 100, false);
    let blue = display_hints(2, 50, 100, false);
    assert_ne!(red.team_color, blue.team_color, "敌我队伍色必须不同");
    assert_eq!(red.selection_ring, None);
    let selected = display_hints(1, 50, 100, true);
    assert!(selected.selection_ring.is_some());
    assert!((selected.hp_fraction - 0.5).abs() < 1.0e-6);
    assert_eq!(display_hints(1, 200, 100, false).hp_fraction, 1.0);
}

#[test]
fn entity_binding_takes_priority_in_resolve() {
    let mut library = ModelLibrary::default();
    for key in ["default", "town-hall", "peasant"] {
        library.insert(key, crate::model::Model::default());
    }
    library.bind_team(1, "default");
    library.bind_entity(1, "town-hall");
    assert_eq!(
        library.resolve(&entity(1, 1, 0)).as_deref(),
        Some("town-hall")
    );
    assert_eq!(
        library.resolve(&entity(2, 1, 0)).as_deref(),
        Some("default")
    );
}

fn terrain_vertex(height: f32, surface: f32, cliff: f32, water: f32) -> TerrainVertex {
    TerrainVertex {
        position: [0.0, 0.0, height],
        normal: [0.0, 0.0, 1.0],
        surface,
        ground_variation: 0,
        cliff,
        layer: 4.0,
        water,
    }
}

#[test]
fn surface_color_water_requires_water_above_ground() {
    // 真实导出 waterHeights 恒为正；只有水面高于地面顶点才是水。
    let dry = surface_color(&terrain_vertex(722.0, 0.0, 15.0, 384.0));
    let wet = surface_color(&terrain_vertex(226.0, 0.0, 15.0, 384.0));
    assert_ne!(dry, wet, "同一 waterHeights 下陆地与水下必须不同");
    // dry 走地表调色板（非蓝），wet 走水体蓝。
    assert!(dry[1] > dry[2], "陆地偏绿而非水蓝");
    assert!(wet[2] > wet[1], "水下偏蓝");
}

#[test]
fn surface_color_cliff_sentinel_is_not_a_cliff() {
    // cliffTextures=15 是「无悬崖」哨兵，不能刷成崖色。
    let no_cliff = surface_color(&terrain_vertex(500.0, 0.0, 15.0, 0.0));
    let real_cliff = surface_color(&terrain_vertex(500.0, 0.0, 1.0, 0.0));
    assert_ne!(no_cliff, real_cliff);
}

#[test]
fn ground_tileset_indices_produce_distinct_colors() {
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..6 {
        let color = surface_color(&terrain_vertex(500.0, index as f32, 15.0, 0.0));
        let key = color.map(|c| (c * 1000.0) as i64);
        seen.insert(key);
    }
    assert_eq!(seen.len(), 6, "6 种地表 tileset 必须呈现 6 种可区分颜色");
}

#[test]
fn static_markers_render_and_survive_consume() {
    let mesh = terrain();
    let mut scene = Scene::default();
    let markers = vec![
        StaticMarker {
            x: 0.0,
            y: 0.0,
            size: 6.0,
            color: [0.1, 0.5, 0.2, 1.0],
            shape: StaticShape::Tree,
        },
        StaticMarker {
            x: 1.0,
            y: 0.0,
            size: 6.0,
            color: [0.9, 0.8, 0.1, 1.0],
            shape: StaticShape::GoldMine,
        },
    ];
    scene.set_static_markers(markers);
    assert_eq!(scene.static_marker_count(), 2);

    let before = scene.build_vertices(&mesh);
    assert!(before.len() > mesh.indices.len(), "静态摆放必须进入顶点");

    // consume 只同步动态实例，不清除静态摆放。
    let empty_view = view(2, vec![]);
    scene.consume(
        FrameInput {
            view: &empty_view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    assert_eq!(scene.static_marker_count(), 2);
    let after = scene.build_vertices(&mesh);
    assert_eq!(before, after, "静态摆放顶点必须稳定可复现");
    assert!(after.iter().any(|v| v.color[1] > 0.4 && v.surface < 0.0));
}

#[test]
fn static_shapes_produce_distinct_geometry() {
    let mesh = terrain();
    let shapes = [
        StaticShape::Tree,
        StaticShape::GoldMine,
        StaticShape::Building,
        StaticShape::Rock,
        StaticShape::StartLocation,
        StaticShape::Generic,
    ];
    let mut counts = Vec::new();
    for shape in shapes {
        let marker = StaticMarker {
            x: 0.0,
            y: 0.0,
            size: 6.0,
            color: [0.5, 0.5, 0.5, 1.0],
            shape,
        };
        let mut vertices = Vec::new();
        append_static_marker(&mut vertices, &marker, &mesh);
        assert!(!vertices.is_empty());
        counts.push(vertices.len());
    }
    let distinct: std::collections::BTreeSet<usize> = counts.iter().copied().collect();
    assert!(distinct.len() >= 3, "静态摆放形状必须可区分");
}

fn solid_tile(color: [u8; 4]) -> RgbaImage {
    RgbaImage {
        width: 2,
        height: 2,
        pixels: color.repeat(4),
    }
}

#[test]
fn terrain_color_uses_real_tile_pixels_not_palette() {
    let vertex = terrain_vertex(500.0, 2.0, 15.0, 0.0);
    // 无贴图：走 6 色调色板（index 2）。
    let palette = terrain_color(&vertex, None);
    // 有 6 层贴图：index 2 是纯红，采样结果应接近红色而非调色板绿。
    let tiles: Vec<RgbaImage> = (0..6).map(|_| solid_tile([40, 200, 40, 255])).collect();
    let mut red_tiles = tiles.clone();
    red_tiles[2] = solid_tile([220, 30, 30, 255]);
    let sampled = terrain_color(&vertex, Some(&red_tiles));
    assert_ne!(sampled, palette, "贴图路径必须与调色板路径不同");
    assert!(
        sampled[0] > sampled[1],
        "采样应取到红色 tile，红通道大于绿通道"
    );
}

#[test]
fn sample_tile_is_deterministic_and_oob_safe() {
    let image = solid_tile([100, 150, 200, 255]);
    let a = sample_tile(&image, 3.0, 7.0);
    let b = sample_tile(&image, 3.0, 7.0);
    assert_eq!(a, b);
    // 任意世界坐标（含负 / 越界）都落在 [0,1]，不 panic。
    for (x, z) in [(-130.0, -97.0), (0.0, 0.0), (1.0e6, -1.0e6)] {
        let c = sample_tile(&image, x, z);
        assert!(c.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
    }
}

#[test]
fn build_vertices_real_tiles_survive_consume_and_are_stable() {
    let mesh = terrain();
    let mut scene = Scene::default();
    let tiles: Vec<RgbaImage> = (0..6).map(|_| solid_tile([90, 120, 60, 255])).collect();
    scene.set_terrain_tiles(Some(tiles));
    let before = scene.build_vertices(&mesh);
    let view = view(3, vec![]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    let after = scene.build_vertices(&mesh);
    assert_eq!(before, after, "真实贴图采样可复现、consume 不改地形顶点色");
}

/// 构造一个多三角形的真实模型（顶点数远超程序化标记的 12）。
fn baked_model(triangles: usize) -> BakedModel {
    let mut list = Vec::with_capacity(triangles);
    for i in 0..triangles {
        let h = i as f32 * 0.1;
        list.push(crate::model_geometry::BakedTriangle::colored(
            [[0.0, h, 0.0], [2.0, h, 0.0], [0.0, h + 1.0, 0.0]],
            [[0.0, 1.0, 0.0]; 3],
            [[0.2, 0.6, 0.3, 1.0]; 3],
        ));
    }
    BakedModel { triangles: list }
}

#[test]
fn static_real_models_replace_programmatic_markers() {
    let mesh = terrain();
    let mut scene = Scene::default();
    scene.set_static_markers(vec![StaticMarker {
        x: 1.0,
        y: 2.0,
        size: 6.0,
        color: [0.1, 0.5, 0.2, 1.0],
        shape: StaticShape::Tree,
    }]);
    let programmatic = scene.build_vertices(&mesh).len();

    let model = baked_model(40);
    let vertices = expand_model(
        &model,
        &ModelTransform {
            origin: [1.0, 0.0, 2.0],
            ..Default::default()
        },
    );
    scene.set_static_model_vertices(vertices.clone());
    assert_eq!(scene.static_model_vertex_count(), 120);
    let with_real = scene.build_vertices(&mesh);
    // 真实模型 120 顶点 >> 单个圆锥标记，且静态程序化几何被替换。
    assert!(with_real.len() > programmatic);
    assert_eq!(
        with_real.iter().filter(|v| v.surface < 0.0).count(),
        120,
        "静态摆放应全部来自真实模型顶点"
    );
    // 确定性 + consume 不清除。
    assert_eq!(with_real, scene.build_vertices(&mesh));
    let empty_view = view(4, vec![]);
    scene.consume(
        FrameInput {
            view: &empty_view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    assert_eq!(scene.static_model_vertex_count(), 120);
}

#[test]
fn dynamic_real_models_replace_typed_markers_and_are_stable() {
    let mut library = ModelLibrary::default();
    library.insert("peasant", crate::model::Model::default());
    library.bind_entity(1, "peasant");
    let mut scene = Scene::default();
    let view = view(1, vec![entity(1, 0, 0)]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    let mesh = terrain();
    let before = scene.build_vertices(&mesh);
    // 缺真实模型时顶点流里只有地形，不生成程序化几何。
    assert_eq!(before.iter().filter(|v| v.surface < 0.0).count(), 0);

    let mut models = BTreeMap::new();
    models.insert("peasant".to_string(), baked_model(30));
    scene.set_entity_models(models);
    assert_eq!(scene.entity_model_count(), 1);
    let after = scene.build_vertices(&mesh);
    assert_eq!(
        after.iter().filter(|v| v.surface < 0.0).count(),
        90,
        "动态单位应由真实网格的 30 三角形展开"
    );
    assert!(after.len() > before.len());
    assert_eq!(after, scene.build_vertices(&mesh), "逐帧展开可复现");
}

#[test]
fn missing_entity_model_is_skipped_without_geometry() {
    let mut library = ModelLibrary::default();
    library.insert("peasant", crate::model::Model::default());
    library.bind_entity(1, "peasant");
    let mut scene = Scene::default();
    let view = view(1, vec![entity(1, 0, 0)]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    // 注入了其它键的模型，peasant 无真实网格 → 显式跳过，不画几何体。
    let mut models = BTreeMap::new();
    models.insert("soldier".to_string(), baked_model(10));
    scene.set_entity_models(models);
    let mesh = terrain();
    let vertices = scene.build_vertices(&mesh);
    assert_eq!(vertices.len(), mesh.indices.len());
    assert_eq!(
        scene.fallback_diagnostics().get(&1),
        Some(&REASON_ASSET_MISSING)
    );
}

fn test_layers() -> TerrainTextureLayers {
    TerrainTextureLayers {
        ground: [10.0, 11.0, 12.0, 13.0, 14.0, 15.0],
        water: 20.0,
    }
}

#[test]
fn water_visible_margin_keeps_seabed_filters_shallows() {
    // 缩放后水位 6.0、裕量 1.6：海床 water-ground>1.6 判水，浅滩 <1.6 判陆。
    let seabed = terrain_vertex(3.0, 0.0, 15.0, 6.0);
    assert!(is_water_vertex(&seabed), "明显低于水位的海床应为可见水");
    let shallow = terrain_vertex(5.0, 0.0, 15.0, 6.0);
    assert!(
        !is_water_vertex(&shallow),
        "水位线附近的浅滩不应判为水（避免绿地锯齿水面）"
    );
    let dry = terrain_vertex(9.0, 0.0, 15.0, 6.0);
    assert!(!is_water_vertex(&dry), "高于水位的陆地不是水");
}

#[test]
fn gpu_terrain_split_routes_land_and_water_to_different_layers() {
    let layers = test_layers();
    // 陆地顶点：地表层 3，白色调制，UV 按世界 XY 平铺。
    let land_vertex = TerrainVertex {
        position: [32.0, 16.0, 9.0],
        normal: [0.0, 0.0, 1.0],
        surface: 3.0,
        ground_variation: 0,
        cliff: 15.0,
        layer: 4.0,
        water: 6.0,
    };
    let land = build_terrain_vertex(&land_vertex, None, Some(&layers));
    assert_eq!(land.tex_mode, TEX_MODE_TEXTURE);
    assert_eq!(land.tex_layer, 13.0, "surface=3 应取 ground[3]");
    assert_eq!(
        land.uv,
        [32.0 / TILE_REPEAT_WORLD, 16.0 / TILE_REPEAT_WORLD],
        "uv = world coordinate / TILE_REPEAT_WORLD"
    );
    assert_eq!(land.color, [1.0, 1.0, 1.0, 1.0], "陆地调制色为白色");

    // 水顶点：水层，浅蓝调制。
    let water_vertex = TerrainVertex {
        position: [0.0, 0.0, 3.0],
        normal: [0.0, 0.0, 1.0],
        surface: 0.0,
        ground_variation: 0,
        cliff: 15.0,
        layer: 4.0,
        water: 6.0,
    };
    let water = build_terrain_vertex(&water_vertex, None, Some(&layers));
    assert_eq!(water.tex_mode, TEX_MODE_TEXTURE);
    assert_eq!(water.tex_layer, 20.0, "水顶点应取 water 层");
    assert!(water.color[2] > water.color[0], "水调制色偏蓝");
}

/// 形态①反向验证：FOV35 联动口径下地表平铺周期 MUST 与 2×2 地形格对齐
/// 且细于改造前 8.0（4×4 格）的放大块。
///
/// 零资产 CPU 回归，只复算常量与 `camera_opening_visible_width` 同源公式：
/// 改造前 8.0 作为反例，FOV35 + 眼距联动后可视宽度约 39.32 世界单位，
/// 单周期约 260px 超出上界；修复态 4.0 对应 2×2 格、约 130px。上界防
/// 纹理显粗，下界防过度细化产生摩尔纹，元断言保证反例确有新态差异。
/// 判据是本机组图量级、`[待核]`，不进权威状态 / 哈希 / 快照。
#[test]
fn tile_repeat_world_aligns_cells_and_refines_ground_detail() {
    const LEGACY_TILE_REPEAT_WORLD: f32 = 8.0;
    const TERRAIN_CELL_SIZE: f32 = 2.0;
    const CELLS_PER_REPEAT: f32 = 2.0;
    const PROBE_CONTENT_WIDTH_PX: f32 = 1280.0;
    const OPENING_TERRAIN_EXTENT: f32 = 258.0;
    const OPENING_ZOOM: f32 = 15.0;
    const PROBE_ASPECT: f32 = 2.5;
    /// 单周期屏幕像素区间：下限防摩尔纹，上限防旧的放大土路块。
    const REPEAT_PX_RANGE: std::ops::RangeInclusive<f32> = 120.0..=200.0;

    let width = crate::gpu::camera_opening_visible_width(
        OPENING_TERRAIN_EXTENT,
        OPENING_ZOOM,
        PROBE_ASPECT,
    );
    let repeat_px = PROBE_CONTENT_WIDTH_PX * TILE_REPEAT_WORLD / width;
    let legacy_px = PROBE_CONTENT_WIDTH_PX * LEGACY_TILE_REPEAT_WORLD / width;
    assert_eq!(
        TILE_REPEAT_WORLD / TERRAIN_CELL_SIZE,
        CELLS_PER_REPEAT,
        "reason=repeat_must_span_four_by_four_cells repeat={TILE_REPEAT_WORLD} cell={TERRAIN_CELL_SIZE}"
    );
    assert_eq!(
        LEGACY_TILE_REPEAT_WORLD / TILE_REPEAT_WORLD,
        2.0,
        "reason=detail_must_double_vs_legacy legacy={LEGACY_TILE_REPEAT_WORLD} repeat={TILE_REPEAT_WORLD}"
    );
    assert!(
        !REPEAT_PX_RANGE.contains(&legacy_px),
        "reason=legacy_repeat_must_fail legacy_repeat_px={legacy_px}"
    );
    assert!(
        REPEAT_PX_RANGE.contains(&repeat_px),
        "reason=opening_repeat_must_pass repeat_px={repeat_px} width={width}"
    );
    assert!(
        legacy_px - repeat_px > 100.0,
        "reason=counterexample_must_differ legacy_repeat_px={legacy_px} repeat_px={repeat_px}"
    );
    // CPU 顶点色回退与 GPU 平铺共用同一常量：两个不同位置采到不同贴图位。
    let image = w3_content::RgbaImage {
        width: 2,
        height: 2,
        pixels: vec![
            10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 100, 110, 120, 255,
        ],
    };
    let near = sample_tile(&image, 0.0, 0.0);
    let offset = sample_tile(&image, TILE_REPEAT_WORLD * 0.5, 0.0);
    assert_ne!(near, offset, "reason=cpu_sampling_shares_repeat_period");
    let land = build_terrain_vertex(
        &TerrainVertex {
            position: [TILE_REPEAT_WORLD, 0.0, 0.0],
            ..TerrainVertex::default()
        },
        None,
        Some(&test_layers()),
    );
    assert_eq!(land.uv[0], 1.0, "reason=one_uv_period_per_repeat_world");
}

/// 35° 允许下界 + 眼距 / 模型 / 纹理尺度联动口径的 CPU 回归（2.1 / 2.2）。
///
/// 判据读取具名常量、经 `camera_visible_width` 的同一条真实公式复算；把改造前
/// 的 FOV 50° / 眼距 1.58429795 / 模型 2.0 / 平铺 8.0 作为缺陷态注入同一
/// 闭包，证明「水平视野与经典内容区同量级、模型不过度放大、纹理不显粗」
/// 必失败、正式态必通过，并加元断言防判据退化成恒真（形态①改坏验红）。
/// `LEGACY_TO_CLASSIC_RATIO=1.79` 是本机离屏 A-B 量级、不是数据源数值或
/// 经典事实；全部为纯表现层常量，不进权威状态 / 哈希 / 快照。
#[test]
fn fov35_lower_bound_and_linkage_scales_keep_classic_field_of_view() {
    use crate::gpu::{CAMERA_EYE_SPAN_RATIO, CAMERA_VERTICAL_FOV_DEGREES, camera_visible_width};
    use crate::model_geometry::MODEL_DISPLAY_SCALE;

    const FOV_RANGE: std::ops::RangeInclusive<f32> = 35.0..=70.0;
    const LEGACY_FOV_DEGREES: f32 = 50.0;
    const LEGACY_FOV_LOWER_BOUND: f32 = 50.0;
    const LEGACY_EYE_SPAN_RATIO: f32 = 1.58429795;
    const LEGACY_MODEL_DISPLAY_SCALE: f32 = 2.0;
    const LEGACY_TILE_REPEAT_WORLD: f32 = 8.0;
    const LEGACY_TO_CLASSIC_RATIO: f32 = 1.79;
    const EXTENT: f32 = 258.0;
    const ZOOM: f32 = 15.0;
    const PROBE_ASPECT: f32 = 2.5;
    /// 水平视野相对经典内容区的允许倍率（同量级，主要剩 aspect 差异）。
    const FIELD_RATIO_RANGE: std::ops::RangeInclusive<f32> = 0.95..=1.15;
    /// 模型 / 平铺尺度相对视野收缩倍率的联动容差。
    const LINKAGE_RANGE: std::ops::RangeInclusive<f32> = 0.75..=1.15;

    // 四项判据：35° 下界、水平视野同量级、模型不过度放大、纹理不显粗。
    let criterion = |fov: f32, eye: f32, model: f32, tile: f32| {
        let legacy_width = camera_visible_width(
            LEGACY_FOV_DEGREES,
            LEGACY_EYE_SPAN_RATIO,
            EXTENT,
            ZOOM,
            PROBE_ASPECT,
        );
        let width = camera_visible_width(fov, eye, EXTENT, ZOOM, PROBE_ASPECT);
        let field_scale = width / legacy_width;
        let field_ratio = width / (legacy_width / LEGACY_TO_CLASSIC_RATIO);
        [
            FOV_RANGE.contains(&fov) && (fov - 35.0).abs() < 1.0e-3,
            FIELD_RATIO_RANGE.contains(&field_ratio),
            LINKAGE_RANGE.contains(&((model / LEGACY_MODEL_DISPLAY_SCALE) / field_scale)),
            LINKAGE_RANGE.contains(&((tile / LEGACY_TILE_REPEAT_WORLD) / field_scale)),
        ]
    };
    let formal = criterion(
        CAMERA_VERTICAL_FOV_DEGREES,
        CAMERA_EYE_SPAN_RATIO,
        MODEL_DISPLAY_SCALE,
        TILE_REPEAT_WORLD,
    );
    assert!(
        formal.iter().all(|ok| *ok),
        "reason=formal_linkage_must_pass report={formal:?}"
    );
    // 区间下界退回 50° 即拒绝正式常量，元断言证明判据可真可假。
    assert!(
        !(LEGACY_FOV_LOWER_BOUND..=70.0).contains(&CAMERA_VERTICAL_FOV_DEGREES),
        "reason=legacy_lower_bound_must_reject_35_degrees"
    );
    // 缺陷态经同一判据路径注入：FOV 退回 50°、FOV35 单独态、尺度单独退回。
    let fov50 = criterion(
        LEGACY_FOV_DEGREES,
        CAMERA_EYE_SPAN_RATIO,
        MODEL_DISPLAY_SCALE,
        TILE_REPEAT_WORLD,
    );
    let fov35_only = criterion(
        CAMERA_VERTICAL_FOV_DEGREES,
        LEGACY_EYE_SPAN_RATIO,
        LEGACY_MODEL_DISPLAY_SCALE,
        LEGACY_TILE_REPEAT_WORLD,
    );
    let model_legacy = criterion(
        CAMERA_VERTICAL_FOV_DEGREES,
        CAMERA_EYE_SPAN_RATIO,
        LEGACY_MODEL_DISPLAY_SCALE,
        TILE_REPEAT_WORLD,
    );
    let tile_legacy = criterion(
        CAMERA_VERTICAL_FOV_DEGREES,
        CAMERA_EYE_SPAN_RATIO,
        MODEL_DISPLAY_SCALE,
        LEGACY_TILE_REPEAT_WORLD,
    );
    assert!(
        !fov50[0] && !fov50[1],
        "reason=legacy_fov_must_fail report={fov50:?}"
    );
    assert!(
        !fov35_only[1] && !fov35_only[2] && !fov35_only[3],
        "reason=fov_only_must_fail report={fov35_only:?}"
    );
    assert!(
        !model_legacy[2],
        "reason=legacy_model_must_fail report={model_legacy:?}"
    );
    assert!(
        !tile_legacy[3],
        "reason=legacy_tile_must_fail report={tile_legacy:?}"
    );
    // 全旧态作反例：区间与视野判据必假，而联动比值为 1（元断言防恒假）。
    let legacy = criterion(
        LEGACY_FOV_DEGREES,
        LEGACY_EYE_SPAN_RATIO,
        LEGACY_MODEL_DISPLAY_SCALE,
        LEGACY_TILE_REPEAT_WORLD,
    );
    assert!(
        !legacy[0] && !legacy[1] && legacy[2] && legacy[3],
        "reason=criterion_must_not_be_constant report={legacy:?}"
    );
}

#[test]
fn gpu_terrain_without_layers_falls_back_to_colored() {
    let vertex = terrain_vertex(500.0, 2.0, 15.0, 0.0);
    let result = build_terrain_vertex(&vertex, None, None);
    assert_eq!(result.tex_mode, TEX_MODE_COLOR, "无 layers 回退 CPU 顶点色");
    assert_eq!(result.tex_layer, -1.0);
}

#[test]
fn gpu_terrain_missing_layer_falls_back_to_solid_color() {
    let mut layers = test_layers();
    layers.ground[0] = -1.0;
    layers.water = -1.0;
    let vertex = terrain_vertex(9.0, 0.0, 15.0, 6.0);
    let land = build_terrain_vertex(&vertex, None, Some(&layers));
    assert_eq!(land.tex_mode, TEX_MODE_COLOR, "层缺失回退纯色，不花屏");
    let seabed = terrain_vertex(3.0, 0.0, 15.0, 6.0);
    let water = build_terrain_vertex(&seabed, None, Some(&layers));
    assert_eq!(water.tex_mode, TEX_MODE_COLOR);
}

#[test]
fn terrain_quad_uses_one_atlas_selection_for_both_triangles() {
    let hf = serde_yml::from_str(
        r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,
        "heights":[4,4,4,4],"groundTextures":[0,1,1,0],"groundVariations":[3,0,0,0]}"#,
    )
    .unwrap();
    let terrain = TerrainMesh::from_heightfield(&hf).unwrap();
    let mut scene = Scene::default();
    scene.set_terrain_texture_layers(Some(test_layers()));
    let atlas = w3_content::RgbaImage {
        width: 512,
        height: 256,
        pixels: Vec::new(),
    };
    scene.set_terrain_tiles(Some(vec![atlas; 6]));
    let vertices = scene.build_vertices(&terrain);
    assert_eq!(vertices.len(), 6);
    assert!(
        vertices
            .iter()
            .all(|v| v.tex_mode == TEX_MODE_TERRAIN_ATLAS)
    );
    assert!(vertices.iter().all(|v| v.color
        == [
            10.0 * 64.0 + 32.0 + 19.0,
            11.0 * 64.0 + 32.0 + 9.0,
            -1.0,
            -1.0
        ]));
    assert_eq!(
        vertices.iter().map(|v| v.uv).collect::<Vec<_>>(),
        [
            [0.0, 1.0],
            [1.0, 1.0],
            [0.0, 0.0],
            [1.0, 1.0],
            [1.0, 0.0],
            [0.0, 0.0]
        ]
    );
}

#[test]
fn terrain_texture_layers_build_vertices_is_deterministic() {
    let mesh = terrain();
    let mut scene = Scene::default();
    scene.set_terrain_texture_layers(Some(test_layers()));
    let a = scene.build_vertices(&mesh);
    let b = scene.build_vertices(&mesh);
    assert_eq!(a, b, "GPU 地形顶点逐帧可复现");
    assert!(
        a.iter()
            .filter(|v| v.surface >= 0.0)
            .all(|v| v.tex_mode == TEX_MODE_TEXTURE),
        "有 layers 时地形全部走 GPU 纹理采样"
    );
    // consume 不触碰 layers。
    let view = view(5, vec![]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    assert_eq!(a, scene.build_vertices(&mesh));
}

/// 构造一个带真实烘焙模型的 Scene：单个实体绑定 `peasant`，模型为
/// `baked_model(n)` 的已知三角形集合。供 `entity_screen_boxes` 单测用。
fn scene_with_real_model(triangles: usize) -> Scene {
    let mut library = ModelLibrary::default();
    library.insert("peasant", crate::model::Model::default());
    library.bind_entity(1, "peasant");
    let mut scene = Scene::default();
    let view = view(1, vec![entity(1, 1, 0)]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    let mut models = BTreeMap::new();
    models.insert("peasant".to_string(), baked_model(triangles));
    scene.set_entity_models(models);
    scene
}

#[test]
fn entity_screen_boxes_match_real_model_vertices() {
    use crate::Camera;
    use crate::gpu::ScreenProjection;
    let scene = scene_with_real_model(40);
    let mesh = terrain();
    let camera = Camera::new(16.0 / 9.0);
    let width = 1280.0f32;
    let height = 720.0f32;
    let projection = ScreenProjection::new(&camera, &mesh, width, height);
    // 重标后的投影基线：视区铺满整窗，俯角 / FOV 由具名常量给出。
    assert_eq!(projection.viewport_size(), [width, height]);
    assert_eq!(projection.viewport_offset(), [0.0, 0.0]);
    assert!(
        (crate::camera_opening_pitch_degrees() - crate::CAMERA_OPENING_PITCH_DEGREES).abs()
            < 1.0e-3
    );
    let boxes = scene.entity_screen_boxes(&mesh, &projection);
    let (min, max) = boxes.get(&1).expect("entity 1 should have a screen box");

    // ① box 有限、落在视口内、尺寸合理（非旧 24 单位四面体的近全屏巨框）。
    assert!(min.iter().chain(max.iter()).all(|v| v.is_finite()));
    let w = max[0] - min[0];
    let h = max[1] - min[1];
    assert!(w > 0.0 && h > 0.0, "包围盒应有正尺寸，实际 {w}x{h}");
    assert!(
        w < f64::from(width) && h < f64::from(height),
        "包围盒不应超过视口，实际 {w}x{h}"
    );

    // ② box 精确等于该实体真实模型顶点投影的 AABB（单一真值源自洽）。
    let mut vmin = [f64::INFINITY, f64::INFINITY];
    let mut vmax = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    for v in &scene.instance_vertices(scene.instances.get(&1).unwrap(), &mesh) {
        let p = projection.project_world_point(
            f64::from(v.position[0]),
            f64::from(v.position[1]),
            f64::from(v.position[2]),
        );
        for a in 0..2 {
            vmin[a] = vmin[a].min(p[a]);
            vmax[a] = vmax[a].max(p[a]);
        }
    }
    for a in 0..2 {
        assert!((min[a] - vmin[a]).abs() < 1.0e-6);
        assert!((max[a] - vmax[a]).abs() < 1.0e-6);
    }

    // ③ box 中心与旧 `world_to_screen`（低空四面体平面）明显不同，
    // 证明 HUD / 框选确实换了真值源、不再用错位的旧口径。
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let old = projection.world_to_screen([0.0, 0.0]);
    assert!(
        (center[1] - old[1]).abs() > 1.0,
        "真实模型中心不应等于旧低空平面投影点，center={center:?} old={old:?}"
    );
}

#[test]
fn entity_screen_boxes_are_deterministic_and_skip_dead() {
    use crate::Camera;
    use crate::gpu::ScreenProjection;
    let mut scene = scene_with_real_model(20);
    let mesh = terrain();
    let camera = Camera::new(1.0);
    let projection = ScreenProjection::new(&camera, &mesh, 640.0, 480.0);
    let a = scene.entity_screen_boxes(&mesh, &projection);
    let b = scene.entity_screen_boxes(&mesh, &projection);
    assert_eq!(a, b, "逐帧投影可复现");
    assert!(a.contains_key(&1));
    // 死亡实体不产出 box：消费一个该实体 alive=false 的视图。
    let mut dead = entity(1, 1, 0);
    dead.alive = false;
    let view = view(2, vec![dead]);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &ModelLibrary::default(),
    );
    assert!(
        !scene
            .entity_screen_boxes(&mesh, &projection)
            .contains_key(&1),
        "死亡实体不应有屏幕包围盒"
    );
}

/// 合成一帧只读迷雾可见性输入；集合按键稳定、无 `HashMap` 顺序。
fn fog_visibility(visible: &[u64], remembered: &[u64]) -> RenderFogVisibility {
    RenderFogVisibility {
        visible_entity_ids: visible.iter().copied().collect(),
        remembered_entity_ids: remembered.iter().copied().collect(),
    }
}

#[test]
fn fog_visibility_freezes_fogged_and_rebuilds_on_reentry() {
    let mut scene = Scene::default();
    let library = ModelLibrary::default();
    // 帧 1：己方与敌方都 VISIBLE，缓存敌方上一已知态 x=20。
    scene.set_fog_visibility(Some(fog_visibility(&[1, 2], &[])));
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 1, 0), entity(2, 2, 20)]),
            events: &[],
        },
        &library,
    );
    assert_eq!(
        scene.presented_instance_ids(),
        vec![1, 2],
        "reason=visible_entities_are_presented"
    );

    // 帧 2：敌方移到 x=40 但格状态为 FOGGED；呈现仍冻结 x=20。
    scene.set_fog_visibility(Some(fog_visibility(&[1], &[2])));
    scene.consume(
        FrameInput {
            view: &view(2, vec![entity(1, 1, 0), entity(2, 2, 40)]),
            events: &[],
        },
        &library,
    );
    let frozen = scene.presented_instances();
    assert_eq!(
        frozen
            .iter()
            .map(|instance| instance.id)
            .collect::<Vec<_>>(),
        vec![1, 2],
        "reason=fogged_entity_uses_last_known_state"
    );
    assert_eq!(
        frozen[1].target_x,
        world_to_f32(20),
        "reason=fogged_position_does_not_follow_hidden_change"
    );

    // 帧 3：重新进入 VISIBLE 后按本帧只读视图重建到 x=40。
    scene.set_fog_visibility(Some(fog_visibility(&[1, 2], &[])));
    scene.consume(
        FrameInput {
            view: &view(3, vec![entity(1, 1, 0), entity(2, 2, 40)]),
            events: &[],
        },
        &library,
    );
    let rebuilt = scene.presented_instances();
    assert_eq!(
        rebuilt[1].target_x,
        world_to_f32(40),
        "reason=reentered_entity_rebuilds_from_current_view"
    );
}

#[test]
fn fog_visibility_none_degrades_without_filter() {
    let mut scene = Scene::default();
    let library = ModelLibrary::default();
    // `None` 是资源缺失显式降级：旧入口仍按在场性呈现，不套用迷雾过滤。
    scene.set_fog_visibility(None);
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 1, 0), entity(2, 2, 20)]),
            events: &[],
        },
        &library,
    );
    assert_eq!(
        scene.presented_instance_ids(),
        vec![1, 2],
        "reason=missing_fog_resource_skips_visibility_filter"
    );
    assert_eq!(
        scene.fog_visibility(),
        None,
        "reason=missing_fog_resource_is_explicit"
    );
}

/// 遮挡剔除回归用的合成地形：2×2 格、格距 10，眼到焦点约 31.7 世界单位。
fn occlusion_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 10.0,
        origin: [0.0; 2],
        cliff_layers: 1,
        water_level: 0.0,
    }
}

/// 以指定重心构造一个可辨识三角形，`surface` 作稳定标签。
fn occlusion_triangle(centroid: [f32; 3], surface: f32) -> Vec<SceneVertex> {
    [[0.2, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.2]]
        .iter()
        .map(|offset| {
            SceneVertex::colored(
                [
                    centroid[0] + offset[0],
                    centroid[1] + offset[1],
                    centroid[2] + offset[2],
                ],
                [0.0, 1.0, 0.0],
                [0.2, 0.6, 0.3, 1.0],
                surface,
            )
        })
        .collect()
}

#[test]
fn build_vertices_with_occlusion_culls_only_sightline_static_triangles() {
    let mesh = occlusion_terrain();
    let camera = Camera::new(1.0);
    let (eye, target) = camera.eye_and_target(&mesh);
    let direction = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    // 与视线正交的水平单位方向，用于构造通道外的反例。
    let raw = [direction[2], 0.0, -direction[0]];
    let len = raw[0].hypot(raw[2]);
    let sideways = [raw[0] / len, 0.0, raw[2] / len];
    let at = |t: f32, offset: f32| {
        [
            eye[0] + t * direction[0] + offset * sideways[0],
            eye[1] + t * direction[1] + offset * sideways[1],
            eye[2] + t * direction[2] + offset * sideways[2],
        ]
    };
    let channel = at(0.5, 0.0);
    let outside = at(0.5, OCCLUSION_RADIUS * 3.0);
    let near_target = at(0.95, 0.0);
    let past_target = at(1.2, 0.0);
    // 元断言：判据可真可假，防恒真 / 恒假退化。
    assert!(
        triangle_occludes_sightline(channel, eye, target),
        "reason=channel_triangle_must_occlude"
    );
    assert!(
        !triangle_occludes_sightline(outside, eye, target),
        "reason=outside_triangle_must_survive"
    );
    assert!(
        !triangle_occludes_sightline(near_target, eye, target),
        "reason=near_target_triangle_must_survive"
    );
    assert!(
        !triangle_occludes_sightline(past_target, eye, target),
        "reason=past_target_triangle_must_survive"
    );
    let mut models = Vec::new();
    for (centroid, surface) in [
        (channel, -101.0),
        (outside, -202.0),
        (near_target, -303.0),
        (past_target, -404.0),
    ] {
        models.extend(occlusion_triangle(centroid, surface));
    }
    let mut scene = Scene::default();
    scene.set_static_model_vertices(models);
    let labels = |vertices: &[SceneVertex]| -> Vec<i32> {
        vertices
            .iter()
            .filter(|v| v.surface < 0.0)
            .map(|v| v.surface as i32)
            .collect()
    };
    let baseline = scene.build_vertices(&mesh);
    assert_eq!(
        baseline,
        scene.build_vertices_with_occlusion(&mesh, None),
        "reason=old_entry_matches_none"
    );
    assert_eq!(
        labels(&baseline),
        vec![
            -101, -101, -101, -202, -202, -202, -303, -303, -303, -404, -404, -404
        ],
        "reason=baseline_keeps_all_static_triangles"
    );
    let culled = scene.build_vertices_with_occlusion(&mesh, Some(&camera));
    assert_eq!(
        labels(&culled),
        vec![-202, -202, -202, -303, -303, -303, -404, -404, -404],
        "reason=only_channel_triangle_is_culled"
    );
    assert_eq!(
        culled.len(),
        baseline.len() - 3,
        "reason=whole_triangle_culled"
    );
    assert_eq!(
        culled.iter().filter(|v| v.surface >= 0.0).count(),
        mesh.indices.len(),
        "reason=terrain_vertices_never_culled"
    );
    assert_eq!(
        culled,
        scene.build_vertices_with_occlusion(&mesh, Some(&camera)),
        "reason=occlusion_is_reproducible"
    );
}

#[test]
fn build_vertices_with_occlusion_keeps_markers_and_dynamic_vertices() {
    let mesh = occlusion_terrain();
    let camera = Camera::new(1.0);
    let mut library = ModelLibrary::default();
    library.insert("default", crate::model::Model::default());
    let mut scene = Scene::default();
    scene.set_static_markers(vec![StaticMarker {
        x: 1.0,
        y: 2.0,
        size: 6.0,
        color: [0.1, 0.5, 0.2, 1.0],
        shape: StaticShape::Tree,
    }]);
    scene.consume(
        FrameInput {
            view: &view(1, vec![entity(1, 0, 65536)]),
            events: &[],
        },
        &library,
    );
    let baseline = scene.build_vertices_with_occlusion(&mesh, None);
    assert!(
        baseline.iter().filter(|v| v.surface < 0.0).count() > 12,
        "reason=markers_and_dynamic_vertices_present"
    );
    assert_eq!(
        scene.build_vertices_with_occlusion(&mesh, Some(&camera)),
        baseline,
        "reason=non_real_model_vertices_never_culled"
    );
}

/// 大跨度地形使眼距远大于顶点组尺度，遮挡剔除不误删判据顶点。
fn billboard_terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 100.0,
        origin: [0.0; 2],
        cliff_layers: 1,
        water_level: 0.0,
    }
}

/// 逐帧 billboard 判据夹具：pivot 附近一个三角形 + 一个非组顶点。
fn billboard_fixture() -> (Vec<SceneVertex>, Vec<BillboardNodeGroup>) {
    let pivot = [100.0, 0.0, 100.0];
    let group = vec![
        SceneVertex::colored(pivot, [0.0, 0.0, 1.0], [0.2; 4], -7.0),
        SceneVertex::colored(
            [pivot[0], pivot[1] + 10.0, pivot[2]],
            [0.0, 0.0, 1.0],
            [0.2; 4],
            -7.0,
        ),
        SceneVertex::colored(
            [pivot[0] + 2.0, pivot[1] + 10.0, pivot[2]],
            [0.0, 0.0, 1.0],
            [0.2; 4],
            -7.0,
        ),
    ];
    let mut vertices = vec![SceneVertex::colored(
        [90.0, 0.0, 90.0],
        [0.0, 1.0, 0.0],
        [0.0; 4],
        -9.0,
    )];
    let mut groups = Vec::new();
    groups.push(BillboardNodeGroup {
        pivot,
        parent_yaw: 0.0,
        start: vertices.len(),
        len: group.len(),
    });
    vertices.extend(group);
    (vertices, groups)
}

/// 相机变化前后顶点组位置与法线可复算，且稳定顺序不退化（tasks 2.1）。
#[test]
fn billboard_groups_expand_per_frame_from_camera_ray() {
    let mesh = billboard_terrain();
    let (vertices, groups) = billboard_fixture();
    let mut scene = Scene::default();
    scene.set_static_model_vertices(vertices.clone());
    scene.set_billboard_node_groups(groups.clone());
    let cameras = [
        Camera::new(2.505),
        Camera::new(2.505).with_yaw(0.7).with_zoom(1.5),
    ];
    let mut observed = Vec::new();
    for camera in cameras {
        let ray = billboard_camera_ray(&camera, &mesh).unwrap();
        let world = billboard_world_rotation(ray).unwrap();
        let local = billboard_local_rotation(world, groups[0].parent_yaw);
        let expected = apply_rotation(local, [0.0, 10.0, 0.0]);
        let frame = scene.build_vertices_with_occlusion(&mesh, Some(&camera));
        let tagged: Vec<_> = frame
            .iter()
            .filter(|v| (v.surface + 7.0).abs() < 1.0e-3)
            .collect();
        assert_eq!(tagged.len(), 3, "reason=group_vertices_must_survive");
        let direction = [
            tagged[1].position[0] - tagged[0].position[0],
            tagged[1].position[1] - tagged[0].position[1],
            tagged[1].position[2] - tagged[0].position[2],
        ];
        assert!(
            (direction[0] - expected[0]).abs() < 1.0e-3
                && (direction[1] - expected[1]).abs() < 1.0e-3
                && (direction[2] - expected[2]).abs() < 1.0e-3,
            "reason=position_must_match_recomputed_local_rotation"
        );
        assert!(
            (tagged[1].normal[0] - apply_rotation(local, [0.0, 0.0, 1.0])[0]).abs() < 1.0e-3,
            "reason=normal_must_rotate_with_local_rotation"
        );
        assert_eq!(frame.len(), scene.build_vertices(&mesh).len());
        assert_eq!(
            frame,
            scene.build_vertices_with_occlusion(&mesh, Some(&camera)),
            "reason=stable_order_and_reproducible"
        );
        observed.push(direction);
    }
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    assert!(
        dot(observed[0], observed[1]) / 100.0 < 0.999,
        "reason=camera_change_must_update_orientation"
    );
    // 元断言：无相机入口保持装配期顶点流逐位不变，判据非恒真。
    let no_camera = scene.build_vertices_with_occlusion(&mesh, None);
    let tagged: Vec<_> = no_camera
        .iter()
        .filter(|v| (v.surface + 7.0).abs() < 1.0e-3)
        .collect();
    assert_eq!(tagged[1].position, [100.0, 10.0, 100.0]);
}

/// 顶点组范围异常时显式报告并跳过该组，不 panic、不静默改权威状态。
#[test]
fn billboard_group_range_overflow_is_reported_and_skipped() {
    let mesh = billboard_terrain();
    let (vertices, _) = billboard_fixture();
    let mut scene = Scene::default();
    scene.set_static_model_vertices(vertices.clone());
    scene.set_billboard_node_groups(vec![
        BillboardNodeGroup {
            pivot: [100.0, 0.0, 100.0],
            parent_yaw: 0.0,
            start: usize::MAX,
            len: 3,
        },
        BillboardNodeGroup {
            pivot: [100.0, 0.0, 100.0],
            parent_yaw: 0.0,
            start: 100,
            len: 3,
        },
    ]);
    let mut baseline = Scene::default();
    baseline.set_static_model_vertices(vertices);
    let camera = Camera::new(1.0);
    assert_eq!(
        scene.build_vertices_with_occlusion(&mesh, Some(&camera)),
        baseline.build_vertices_with_occlusion(&mesh, Some(&camera)),
        "reason=invalid_groups_must_not_change_vertex_stream"
    );
}

/// 源码级判据：地表 / 水面不透明贴图 MUST 强制 alpha=1.0。
///
/// 自研 BLP→PNG 导出的地表图集含 7.48%–16.86% 的 alpha=0 未填充块；若
/// `tex_mode=1` 沿用 `sampled.a`，`ALPHA_BLENDING` 会保留 `CLEAR_COLOR` 并随
/// 世界平铺形成周期性 `(25,25,29)` 黑色菱形缺块。只有 `tex_mode>1` 的树叶 /
/// 旗帜 alpha test 材质才需要贴图 alpha。
const SCENE_WGSL_SRC: &str = include_str!("shaders/scene.wgsl");

#[test]
fn opaque_texture_ignores_atlas_alpha() {
    assert!(
        SCENE_WGSL_SRC
            .contains("let alpha = select(1.0, input.color.a * sampled.a, input.tex_mode > 1);"),
        "reason=opaque_tex_mode_must_force_alpha_one"
    );
    let legacy = "albedo = vec4<f32>(input.color.rgb * sampled.rgb, input.color.a * sampled.a);";
    assert!(
        !SCENE_WGSL_SRC.contains(legacy),
        "reason=legacy_alpha_blending_must_not_remain"
    );
    assert!(
        legacy.contains("input.color.a * sampled.a"),
        "reason=counterexample_has_discriminating_power"
    );
}
