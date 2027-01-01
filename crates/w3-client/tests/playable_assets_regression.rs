//! 可玩入口真 GPU 纹理管线装配回归（零资产也可跑）。
//!
//! 修复背景：`melee` / `lan_melee` 曾只调 `real_map::assemble_from`，这是不读
//! 文件的纯函数，返回的贴图数组为空、资产字段全为 `None`，窗口因此退化成
//! 纯色块 / 程序化三角形。可玩入口 MUST 走 `assemble_for_playable`，与权威
//! 装配共用同一份 `ParsedMap`，只从本机 `config.toml` 读取资产路径。
//!
//! 本文件含两类证据：① 源码级入口判据与形态①元断言（不依赖本机资产，
//! CI 必跑）；② 本机资产端到端装配（无导出数据时跳过，不冒充已验收）。
//! 另含「缺 war3 导出资源 MUST 显式报错、不静默降级成几何体」的源码回归。

use std::path::{Path, PathBuf};

use w3_client::real_map::{RealMapPaths, assemble_with_assets, load_paths};

/// 相对 integration test crate 根定位仓库根目录。
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `config.toml` 的相对路径按仓库根解析；`cargo test` 的 CWD 是 crate 根，
/// 这里显式归一，避免把「测试工作目录」误判成资产缺失。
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

/// 入口是否把资产装配与全部 builder 接缝接上。
fn asset_aware_entry(src: &str) -> bool {
    let required = [
        ".with_static_markers(real_map.markers)",
        ".with_terrain_tiles(real_map.terrain_tiles)",
        ".with_terrain_texture_layers(real_map.terrain_texture_layers)",
        ".with_minimap_image(real_map.minimap_image)",
        ".with_static_model_vertices(real_map.static_model_vertices)",
        ".with_entity_models(real_map.entity_models)",
        ".with_textures(Some(real_map.textures))",
        ".with_hud_skin_images(real_map.hud_skin_images)",
    ];
    let config = "(&parsed, Path::new(\"config.toml\"))";
    (src.contains(&format!("assemble_for_playable{config}"))
        || src.contains(&format!("assemble_for_lan{config}")))
        && required.iter().all(|token| src.contains(token))
        && !src.contains("assemble_from(&parsed)")
}

const MELEE_SRC: &str = include_str!("../examples/melee.rs");
/// 联机装配入口（`lan_melee` example 主体已抽到 lib，菜单入口共用）。
const LAN_MELEE_SRC: &str = include_str!("../src/melee/lan_launch.rs");
/// 可玩表现层装配源码（缺资产口径的单一事实源）。
const REAL_MAP_SRC: &str = include_str!("../src/real_map.rs");

/// 缺 war3 导出资源 MUST 以英文结构化错误显式报出，并给出补导提示；
/// 静默降级到顶点色几何的旧口径一律判失败。
fn explicit_asset_failure_criterion(src: &str) -> bool {
    src.contains("log::error!")
        && src.contains("reason=missing_opening_models")
        && src.contains("w3-export --assets-dir")
        && src.contains("fallback=none")
        && !src.contains("fallback=vertex_color")
        && !src.contains("return assemble_map_geometry(parsed, dynamic_units)")
}

#[test]
fn playable_assembly_reports_missing_assets_explicitly() {
    assert!(
        explicit_asset_failure_criterion(REAL_MAP_SRC),
        "reason=explicit_failure_required"
    );
    // 形态①元断言：退回静默降级 / 删掉开局键校验 / 删掉补导提示必失败。
    let silent = REAL_MAP_SRC.replace("fallback=none", "fallback=vertex_color");
    assert_ne!(silent, REAL_MAP_SRC, "替换必须真的改到源码");
    assert!(
        !explicit_asset_failure_criterion(&silent),
        "reason=silent_geometry_fallback_must_fail"
    );
    let no_validation =
        REAL_MAP_SRC.replace("reason=missing_opening_models", "reason=models_loaded");
    assert_ne!(no_validation, REAL_MAP_SRC, "替换必须真的改到源码");
    assert!(
        !explicit_asset_failure_criterion(&no_validation),
        "reason=missing_opening_model_validation_must_fail"
    );
    // 源码内联 `mod tests` 也含该命令字符串，反例须替换所有出现才算删净提示。
    let no_hint = REAL_MAP_SRC.replace("w3-export --assets-dir", "w3-export");
    assert_ne!(no_hint, REAL_MAP_SRC, "替换必须真的改到源码");
    assert!(
        !explicit_asset_failure_criterion(&no_hint),
        "reason=missing_reexport_hint_must_fail"
    );
}

#[test]
fn playable_entries_use_asset_aware_assembly() {
    assert!(asset_aware_entry(MELEE_SRC), "melee 入口必须装配本机资产");
    assert!(
        asset_aware_entry(LAN_MELEE_SRC),
        "lan_melee 入口必须装配本机资产"
    );
}

/// 配置中的资产路径行，不把来源声明当作路径。
fn config_paths(src: &str) -> impl Iterator<Item = &str> {
    src.lines().filter(|line| {
        line.split_once('=').is_some_and(|(key, _)| {
            matches!(
                key.trim(),
                "map_dir"
                    | "tileset_table"
                    | "minimap_image"
                    | "tileset_dir"
                    | "models_dir"
                    | "slk_dir"
                    | "water_texture"
                    | "ui_texture_dir"
            )
        })
    })
}

/// 所有资产路径必须来自自研导出产物 `local_data/`，不指向只读参考项目
/// `dev-setup` 的 `asset-converted` / `slk-exported` / `map-parsed` 目录。
fn self_exported_only(src: &str) -> bool {
    let upstream = [
        "godot_warcraft3",
        "asset-converted",
        "slk-exported",
        "map-parsed",
    ];
    config_paths(src).next().is_some()
        && config_paths(src).all(|line| {
            line.contains("local_data/") && upstream.iter().all(|token| !line.contains(token))
        })
}

#[test]
fn models_source_is_not_an_asset_path() {
    assert!(self_exported_only(
        "map_dir = local_data/maps
models_source = godot-static
"
    ));
    assert!(!self_exported_only(
        "map_dir = map-parsed/EchoIsles
models_source = godot-static
"
    ));
}

#[test]
fn config_uses_only_self_exported_local_data() {
    let config = workspace_root().join("config.toml");
    if !config.exists() {
        eprintln!("skip=playable_assets_regression reason=no_local_config");
        return;
    }
    let src = std::fs::read_to_string(&config).expect("config must be readable");
    assert!(
        self_exported_only(&src),
        "config.toml 必须全指向 local_data"
    );
    let paths = load_paths(&config).expect("config must parse");
    let values = [
        Some(paths.map_dir),
        paths.tileset_table,
        paths.minimap_image,
        paths.tileset_dir,
        paths.models_dir,
        paths.slk_dir,
        paths.water_texture,
        paths.ui_texture_dir,
    ];
    for value in values.into_iter().flatten() {
        assert!(value.starts_with("local_data"), "path={}", value.display());
    }
    // 形态①：把自研路径改回上游导出目录，判据必失败。
    let reverted = src.replace("local_data/", "C:/open_rts/godot_warcraft3/assets/");
    assert_ne!(reverted, src, "替换必须真的改到配置");
    assert!(!self_exported_only(&reverted), "回退上游数据必失败");
}

#[test]
fn defect_states_fail_asset_aware_criterion() {
    // 形态①：构造缺陷态并加元断言防退化，证明判据不是恒真。
    let reverted = MELEE_SRC.replace(
        "assemble_for_lan(&parsed, Path::new(\"config.toml\"))",
        "assemble_from(&parsed)",
    );
    assert_ne!(reverted, MELEE_SRC, "替换必须真的改到源码");
    assert!(!asset_aware_entry(&reverted), "回退纯装配必失败");

    let missing_textures = LAN_MELEE_SRC.replace(".with_textures(Some(real_map.textures))", "");
    assert_ne!(missing_textures, LAN_MELEE_SRC, "删除必须真的改到源码");
    assert!(
        !asset_aware_entry(&missing_textures),
        "缺贴图上传接缝必失败"
    );

    let missing_layers = LAN_MELEE_SRC.replace(
        ".with_terrain_texture_layers(real_map.terrain_texture_layers)",
        "",
    );
    assert_ne!(missing_layers, LAN_MELEE_SRC, "删除必须真的改到源码");
    assert!(
        !asset_aware_entry(&missing_layers),
        "缺地形贴图层接缝必失败"
    );

    // HUD 皮肤注入是同一条装配链上的新接缝：去掉即必失败（形态①）。
    let missing_skin = MELEE_SRC.replace(".with_hud_skin_images(real_map.hud_skin_images)", "");
    assert_ne!(missing_skin, MELEE_SRC, "删除必须真的改到源码");
    assert!(!asset_aware_entry(&missing_skin), "缺 HUD 皮肤接缝必失败");
}

#[test]
fn local_assets_produce_nonempty_texture_array() {
    let root = workspace_root();
    let config = root.join("config.toml");
    let map_dir = root.join("local_data/maps/echoisles");
    if !config.exists() || !map_dir.join("terrain-heightfield.yaml").is_file() {
        eprintln!("skip=playable_assets_regression reason=no_local_export");
        return;
    }
    let paths = match load_paths(&config) {
        Ok(paths) => rooted_paths(paths, &root),
        Err(error) => {
            eprintln!("skip=playable_assets_regression reason=invalid_config error={error}");
            return;
        }
    };
    let parsed = match w3_content::load_map(&map_dir) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("skip=playable_assets_regression reason=map_load_failed error={error}");
            return;
        }
    };
    // 与可玩入口完全相同的装配：命令行 YAML 地图 + config.toml 资产路径。
    let map = assemble_with_assets(&parsed, &paths).expect("local assets must assemble");
    assert!(
        map.textures.layer_count >= 7,
        "6 张地表 + 1 张水贴图必须进统一贴图数组"
    );
    assert!(!map.textures.pixels.is_empty(), "贴图数组必须有像素数据");
    assert!(
        map.terrain_texture_layers.is_some(),
        "地形 GPU 平铺贴图层必须生成"
    );
    assert!(map.terrain_tiles.is_some(), "6 张地表贴图必须加载");
    // `minimap_image` 是可选键：自研导出器目前不产 war3mapMap.png（地图
    // 内嵌 MPQ 无该 BLP），未配置时小地图用纯色底，属已知限制、不冒充已加载。
    if paths.minimap_image.is_some() {
        assert!(map.minimap_image.is_some(), "已配置小地图底图必须加载");
    }
    assert!(
        !map.static_model_vertices.is_empty(),
        "真实 glTF 静态摆放必须装配"
    );
    // 纯表现层：装配不触碰权威状态字段。
    assert_eq!(map.terrain.columns, 129);

    // CPU 顶点流级证据：贴图真的进入 `tex_mode` / `tex_layer`，而不是纯色块。
    // 与可玩入口 `ClientApp` builder 链同一组装配，不开 GPU 窗口。
    let view = w3_core::WorldView {
        tick: 0,
        rng: 0,
        entities: Vec::new(),
    };
    let mut library = w3_render::ModelLibrary::default();
    library.insert("default", w3_render::Model::default());
    let mut scene = w3_render::Scene::default();
    scene.set_terrain_tiles(map.terrain_tiles.clone());
    scene.set_terrain_texture_layers(map.terrain_texture_layers);
    scene.set_static_markers(map.markers.clone());
    scene.set_static_model_vertices(map.static_model_vertices.clone());
    scene.set_entity_models(map.entity_models.clone());
    scene.consume(
        w3_render::FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    let vertices = scene.build_vertices(&map.terrain);
    let textured = vertices
        .iter()
        .filter(|v| v.tex_mode >= w3_render::TEX_MODE_TEXTURE && v.tex_layer >= 0.0)
        .count();
    assert!(
        textured > 1000,
        "地形与真实模型必须有足量纹理采样顶点，实测 textured={textured}"
    );
    // 模型顶点（`surface < 0`）单独统计：地形贴图正常但模型白色是两回事
    // （可替换树贴图 replaceableId=31 未解析时会出现后者）。
    let model_textured = vertices
        .iter()
        .filter(|v| {
            v.surface < 0.0 && v.tex_mode >= w3_render::TEX_MODE_TEXTURE && v.tex_layer >= 0.0
        })
        .count();
    assert!(
        model_textured > 100,
        "真实模型（含树木）必须有纹理采样顶点，实测 model_textured={model_textured}"
    );

    // 直接验证自研树模型 glTF 带可解码贴图，而非只有白色 baseColorFactor。
    let tree = root.join("local_data/models/Doodads/Terrain/LordaeronTree/LordaeronTree0.gltf");
    if tree.is_file() {
        let mesh = w3_content::load_gltf(&tree).expect("self-exported tree model must load");
        assert!(
            mesh.submeshes.iter().any(|sub| sub.texture.is_some()),
            "树木模型必须带真实贴图"
        );
        // UVAS 层数标记被误当 UV 数据时 UV 全 0，树冠会被 alpha test 全部
        // discard / 退化为白色纸片；这里锁定 UV 非全 0 防退化。
        assert!(
            mesh.submeshes
                .iter()
                .any(|sub| sub.uvs.iter().any(|uv| uv[0] > 0.0 || uv[1] > 0.0)),
            "树木模型 UV 必须非全 0"
        );
    }
}

#[test]
fn lan_opening_models_fit_both_content_viewports() {
    use w3_client::melee::lan_setup::LanOpening;
    use w3_client::runtime_models::{DerivedPlacementSources, bind_opening_entities};
    use w3_core::{MatchConfig, RtsMatch};
    use w3_render::{FrameInput, Model, ModelLibrary, Scene};

    let root = workspace_root();
    let config = root.join("config.toml");
    let map_dir = root.join("local_data/maps/echoisles");
    let table_dir = root.join("local_data/tables");
    if !config.is_file()
        || !map_dir.join("terrain-heightfield.yaml").is_file()
        || !table_dir.is_dir()
    {
        eprintln!("skip=lan_opening_models_fit_both_content_viewports reason=no_local_export");
        return;
    }
    let parsed = w3_content::load_map(&map_dir).expect("load opening map");
    let paths = rooted_paths(load_paths(&config).expect("read asset paths"), &root);
    let assets = assemble_with_assets(&parsed, &paths).expect("assemble opening map");
    for key in ["peasant", "town-hall"] {
        assert!(
            !assets.entity_models[key].is_empty(),
            "missing model: key={key}"
        );
    }
    let defs = w3_app::load_export_definitions(&table_dir).expect("load definitions");
    let injected = w3_app::inject_map_with_definitions(&parsed, &defs).expect("inject map");
    let opening = LanOpening::from_injection_with_melee_start(
        &injected,
        &parsed,
        &injected.definitions,
        2,
        0,
    )
    .expect("assemble frame zero");
    // p26 真数据单包预算：登记段派生后帧 0 只剩开局实体与可玩预放，
    // 静态摆放不经帧流、本地静默注入无第二份 `Spawn` 来源（ADR 0005 §4）。
    assert!(
        injected.spawn_commands.is_empty(),
        "reason=static_placements_not_in_frame_stream"
    );
    assert_eq!(opening.commands.len(), 12, "reason=only_opening_entities");
    let batch = opening.canonical_batch().expect("canonical opening batch");
    assert!(
        batch.len() <= w3_net::melee::MAX_OPENING_PAYLOAD,
        "reason=frame_zero_single_packet payload={}",
        batch.len()
    );
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: injected.content_hash,
        },
        injected.world.clone(),
        injected.definitions.clone(),
    );
    // 派生静态摆放先占 `EntityId` 1..=N；呈现绑定按登记段 / 实际生成
    // 实体 ID 同序配对，帧 0 命令从 `N+1` 起绑定（p26 / D1 / ADR 0002 §5）。
    let derived_sources =
        DerivedPlacementSources::new(&injected.definitions, &sim.static_placement_state())
            .expect("derive presentation sources");
    w3_net::apply_frame(&mut sim, &opening.commands, &opening.gameplay).expect("apply frame zero");
    let mut library = ModelLibrary::default();
    for key in ["peasant", "town-hall"] {
        library.insert(key, Model::default());
    }
    let (_, start_locations) = bind_opening_entities(
        &mut library,
        &opening.commands,
        &parsed.units,
        &assets.entity_models,
        &derived_sources,
    )
    .expect("bind opening models");
    let mut view = sim.read_view();
    view.entities
        .retain(|entity| entity.owner == 1 && !start_locations.contains(&entity.id));
    assert_eq!(
        view.entities.len(),
        6,
        "opening needs one hall and five workers"
    );
    let mut scene = Scene::default();
    scene.set_entity_models(assets.entity_models);
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    // 联机真窗口镜头：`with_local_seat(seat, seat_plan.camera_pan(seat))`
    // 只覆盖 pan / zoom，yaw 保持默认 0；与单机夹具的 `OPENING_PAN`
    // 共用 `opening_view_pad()` 同一派生式。
    let seat_plan = w3_client::melee::lan_seats::SeatPlan::from_map(&parsed, &injected.definitions)
        .expect("derive seat plan");
    let true_window_pan = seat_plan.camera_pan(1).expect("seat one pan");
    assert_eq!(
        true_window_pan,
        w3_client::OPENING_PAN,
        "reason=lan_window_and_opening_pan_share_single_source"
    );

    // 金矿可见性与 6 盒入镜两条严格判据外置成同文件 helper，语义不改；
    // 只把主测试函数压在 `check_code_budget.py` 的 200 行函数阈值内。
    assert_start_mine_visible_in_opening_day_sight(&sim, &parsed, &derived_sources, &seat_plan);
    assert_six_opening_boxes_fit_content_viewports(&view, &scene, &assets.terrain, true_window_pan);
    assert_opening_selection_cards(sim, &assets.terrain, &start_locations);
}

/// 真窗口「没有金矿」的表现层根因判据：帧 0 只读视图同时含动态开局
/// 实体与派生中立静态预放。登记段派生实体保留导出中立归属（本机
/// `ngol` owner=15），帧 0 重映射的中立预放用内核哨兵 0，两者都
/// 不等于本席 1，故 MUST 靠昼视野揭示格才能进 `visible_entity_ids`；
/// 否则 Scene 会因 MASKED 把金矿从可绘制实例里剔除。半径退回 12 时
/// `distance_sq` 元断言与 `visible_entity_ids` 两条真实判据都必红。
fn assert_start_mine_visible_in_opening_day_sight(
    sim: &w3_core::RtsMatch,
    parsed: &w3_content::ParsedMap,
    derived_sources: &w3_client::runtime_models::DerivedPlacementSources,
    seat_plan: &w3_client::melee::lan_seats::SeatPlan,
) {
    let full_view = sim.read_view();
    let (focus_x, focus_y) = seat_plan.focus(1).expect("seat one focus");
    let hall = [
        focus_x.raw() as f64 / w3_core::SCALE as f64,
        focus_y.raw() as f64 / w3_core::SCALE as f64,
    ];
    let mut mine: Option<(u64, [f64; 2], f64)> = None;
    for (id, index) in derived_sources.pairs() {
        // `w3-app` 的 doodads 静态摆放段索引恒 `>= parsed.units.len()`，
        // 属树木 / 装饰物权威实体，只读表现层由 `map.doodads` 标记消费；
        // 金矿判据只遍历 `map.units` 段，不把越界索引当合法摆放。
        let Some(unit) = parsed.units.get(index) else {
            continue;
        };
        if unit.type_id != "ngol" {
            continue;
        }
        // 与 `COORDINATE_DIVISOR=64` 同口径的只读投影，只用于判据比较。
        let point = [unit.position.x / 64.0, unit.position.y / 64.0];
        let distance_sq = (point[0] - hall[0]).powi(2) + (point[1] - hall[1]).powi(2);
        if mine.map_or(true, |(_, _, best)| distance_sq < best) {
            mine = Some((id, point, distance_sq));
        }
    }
    let (mine_id, mine_point, distance_sq) =
        mine.expect("reason=ei_start_mine_in_derived_placements");
    assert_eq!(mine_point, [-88.0, 56.0], "reason=ei_start_mine_projection");
    assert!(
        distance_sq > 144.0 && distance_sq < 256.0,
        "reason=start_mine_needs_relaxed_day_sight distance_sq={distance_sq}"
    );
    assert!(
        full_view.entities.iter().filter(|e| e.owner == 1).count() >= 6,
        "reason=dynamic_opening_entities_present"
    );
    // 派生静态预放的权威 raw 已在 `inject_map` 冻结边界按
    // `WORLD_SCALE=1/64` 整数投影到世界单位，与静态标记 / 静态模型顶点
    // 同尺度；判据只读视图拷贝上不再做第二次投影，MUST NOT 反写
    // `RtsMatch`（否则金矿会被迷雾 / 视锥再次剔除）。
    let derived_ids: std::collections::BTreeSet<u64> =
        derived_sources.entity_ids.iter().copied().collect();
    let presentation_view = full_view.clone();
    assert!(
        presentation_view
            .entities
            .iter()
            .any(|entity| derived_ids.contains(&entity.id)),
        "reason=derived_placements_in_read_view"
    );
    let mine_entity = presentation_view
        .entities
        .iter()
        .find(|entity| entity.id == mine_id)
        .expect("reason=mine_in_read_view");
    assert!(
        mine_entity.owner != 1 && mine_entity.owner != 2,
        "reason=neutral_static_placement_not_a_seat owner={}",
        mine_entity.owner
    );
    // 元断言：未观察的网格必为 MASKED，判据不是恒真。
    assert!(
        !w3_client::FogGrid::new(1).is_visible(mine_entity.x, mine_entity.y),
        "reason=unobserved_mine_cell_is_masked"
    );
    let mut fog = w3_client::FogGrid::new(1);
    fog.observe(
        &presentation_view,
        &sim.capture_snapshot(),
        &[],
        &std::collections::BTreeMap::new(),
        1,
    );
    assert!(
        fog.is_visible(mine_entity.x, mine_entity.y),
        "reason=start_mine_cell_visible id={} x={} y={} cell={:?} hall={:?} point={:?}",
        mine_id,
        mine_entity.x,
        mine_entity.y,
        fog.cell_at(mine_entity.x, mine_entity.y),
        hall,
        mine_point
    );
    assert!(
        fog.visible_entity_ids(&presentation_view)
            .contains(&mine_id),
        "reason=start_mine_entity_presented"
    );
}

/// 内容区 4% 边距的 `[待核]` 严格判据：6 个开局实体（主城 + 5 农民）
/// 屏幕盒 MUST 全部完整入镜，且真窗口 yaw=0 相机再跑一遍同一判据。
/// `render_probe.rs` 只渲静态摆放 / 地形、不构造动态实体，离屏 probe
/// 结构上测不出农民出画，故本 CPU 屏幕盒判据是「5 农民入镜」核心自测；
/// 上一轮放宽成「≥4 完整可见 + 1% 正边距」等于把缺陷放行，此处保持
/// 严格口径、不放宽来迁就相机方位变化。
fn assert_six_opening_boxes_fit_content_viewports(
    view: &w3_core::WorldView,
    scene: &w3_render::Scene,
    terrain: &w3_render::TerrainMesh,
    true_window_pan: [f32; 2],
) {
    use w3_client::CameraState;
    use w3_client::viewport::ViewportLayout;
    use w3_render::ScreenProjection;

    for (w, h) in [(1920.0, 1080.0), (1440.0, 1080.0)] {
        let [x, y, width, height] = ViewportLayout::new(w, h).content_physical(1.0);
        let mut state = CameraState::new(width as f32 / height as f32);
        state.set_opening_view(terrain);
        let (_, fixture_target) = state.camera().eye_and_target(terrain);
        assert!(
            (fixture_target[0] - true_window_pan[0]).abs() < 1.0e-3
                && (fixture_target[1] - true_window_pan[1]).abs() < 1.0e-3,
            "reason=opening_view_target_equals_absolute_focus target={fixture_target:?} focus={true_window_pan:?}"
        );
        let projection = ScreenProjection::with_viewport(
            &state.camera(),
            terrain,
            width as f32,
            height as f32,
            [x as f32, y as f32],
        );
        let (eye, _) = state.camera().eye_and_target(terrain);
        assert!(eye[2] > 20.0 + w3_render::CAMERA_NEAR_PLANE);
        // 平面边界是快速几何判据，地形遮挡仍由真窗口核对。
        for corner in [
            [x, y],
            [x + width, y],
            [x, y + height],
            [x + width, y + height],
        ] {
            let world = projection.screen_to_world(corner.map(f64::from)).unwrap();
            for (axis, samples) in [terrain.columns, terrain.rows].into_iter().enumerate() {
                let low = f64::from(terrain.origin[axis]);
                let high = low + f64::from(terrain.cell_size) * f64::from(samples - 1);
                assert!(
                    (low..=high).contains(&world[axis]),
                    "ground-plane corner crosses map: viewport={w}:{h} corner={corner:?} world={world:?}"
                );
            }
        }
        let boxes = scene.entity_screen_boxes(terrain, &projection);
        assert_eq!(boxes.len(), 6, "content aspect {w}:{h}");
        let pad = f64::from(height) * 0.04;
        let fits = |min: [f64; 2], max: [f64; 2]| {
            min[0] >= f64::from(x) + pad
                && min[1] >= f64::from(y) + pad
                && max[0] <= f64::from(x + width) - pad
                && max[1] <= f64::from(y + height) - pad
        };
        // 元断言：判据可真可假，越界盒仍必被拒（防重标退化成恒真）。
        assert!(pad > 0.0, "reason=pad_must_stay_positive");
        assert!(fits(
            [f64::from(x) + pad * 2.0, f64::from(y) + pad * 2.0],
            [f64::from(x) + pad * 3.0, f64::from(y) + pad * 3.0]
        ));
        assert!(
            !fits(
                [f64::from(x), f64::from(y)],
                [f64::from(x) + pad, f64::from(y) + pad]
            ),
            "reason=edge_box_must_fail"
        );
        let mut fully_visible = 0usize;
        for entity in &view.entities {
            let (min, max) = boxes[&entity.id];
            assert!(
                min.iter().chain(max.iter()).all(|v| v.is_finite())
                    && max[0] > min[0]
                    && max[1] > min[1],
                "degenerate projection box: viewport={w}:{h} id={} min={min:?} max={max:?}",
                entity.id,
            );
            assert!(
                fits(min, max),
                "opening entity outside content viewport: viewport={w}:{h} id={} min={min:?} max={max:?} pad={pad}",
                entity.id
            );
            fully_visible += 1;
        }
        assert_eq!(
            fully_visible, 6,
            "six opening entities must fit both content viewports: viewport={w}:{h}"
        );

        // 同一严格判据再跑一次联机真窗口相机（yaw=0 + `camera_pan` pad）：
        // 真窗口看不到 5 个农民的根因正在这条路径，夹具相机不能替它背书。
        // 绝对焦点经 `opening_focus_pan` 同一接缝换算，实际 target 与夹具一致。
        let mut window_state = CameraState::new(width as f32 / height as f32);
        window_state.set_initial_view(
            w3_client::OPENING_ZOOM,
            w3_client::camera::opening_focus_pan(true_window_pan, terrain),
        );
        let (_, window_target) = window_state.camera().eye_and_target(terrain);
        assert!(
            (window_target[0] - fixture_target[0]).abs() < 1.0e-3
                && (window_target[1] - fixture_target[1]).abs() < 1.0e-3,
            "reason=true_window_and_fixture_share_target window={window_target:?} fixture={fixture_target:?}"
        );
        assert_eq!(
            window_state.camera().yaw,
            0.0,
            "reason=true_window_yaw_zero"
        );
        let window_projection = ScreenProjection::with_viewport(
            &window_state.camera(),
            terrain,
            width as f32,
            height as f32,
            [x as f32, y as f32],
        );
        let window_boxes = scene.entity_screen_boxes(terrain, &window_projection);
        assert_eq!(window_boxes.len(), 6, "true window content {w}:{h}");
        for entity in &view.entities {
            let (min, max) = window_boxes[&entity.id];
            assert!(
                fits(min, max),
                "true window entity outside content viewport: viewport={w}:{h} id={} min={min:?} max={max:?} pad={pad}",
                entity.id
            );
        }
    }
}

/// 用 LAN 首帧快照直接装配 HUD 和输入，故意不提供预测的实体关联。
fn assert_opening_selection_cards(
    sim: w3_core::RtsMatch,
    terrain: &w3_render::TerrainMesh,
    start_locations: &std::collections::BTreeSet<u64>,
) {
    use w3_client::app::StepDriver;
    use w3_client::{CardId, ClientApp, CommandCatalog, FixedStepClient, InputAction};
    use w3_core::SCALE;
    use w3_render::ModelLibrary;

    let snapshot = sim.capture_snapshot();
    let catalog = CommandCatalog::for_lan_opening(sim.definitions()).expect("command catalog");
    let mut app = ClientApp::new(
        FixedStepClient::from_match(sim),
        terrain.clone(),
        ModelLibrary::default(),
        0,
    )
    .with_command_catalog(catalog)
    .with_start_locations(start_locations.clone())
    .with_local_seat(1, None);

    for (key, label, main, hotkey, submenu) in [
        ("htow", "Town Hall", CardId::Producer, 't', CardId::Train),
        ("hpea", "Peasant", CardId::Worker, 'b', CardId::Build),
    ] {
        let def = w3_app::definition_id(key);
        let position = snapshot
            .positions
            .iter()
            .find(|pos| pos.owner == 1 && pos.def_id == def)
            .expect("opening unit");
        let point = app.screen_mapper().entity_screen_center(
            position.entity,
            [
                position.x as f64 / SCALE as f64,
                position.y as f64 / SCALE as f64,
            ],
        );
        app.apply_input(InputAction::SelectStart(point))
            .expect("start selection");
        app.apply_input(InputAction::SelectEnd(point))
            .expect("finish selection");
        assert!(app.input().selection().contains(&position.entity));
        let model = app.hud_model();
        assert_eq!(model.command_card.unwrap().id, main, "key={key}");
        assert_eq!(model.selection_panel.unwrap().label, label);
        let commands = app
            .apply_input(InputAction::Hotkey(hotkey))
            .expect("open submenu");
        assert!(
            commands.is_empty(),
            "submenu must not submit gameplay commands"
        );
        assert_eq!(
            app.hud_model().command_card.unwrap().id,
            submenu,
            "key={key}"
        );
        // 不按 Esc：下一次改选应自动离开上一个单位的子菜单。
    }
    assert_eq!(app.driver().snapshot(), snapshot);
}

const APP_SRC: &str = include_str!("../src/app.rs");

/// 联机开局镜头 / 迷雾 / HUD / 输入身份 MUST 从 Welcome 本席派生（P25 / D2）。
///
/// 本席焦点由 `classic.focus(seat)` 派生，`with_local_seat` 只配置一次；
/// 旧 `owner=0` 固定视角已封闭。纯表现层口径，不进权威状态 / 哈希 / 快照。
#[test]
fn lan_window_aligns_fog_local_player_to_opening_seat() {
    assert!(
        LAN_MELEE_SRC.contains(".with_local_seat(seat, Some(focus))"),
        "reason=local_seat_must_come_from_welcome_and_classic_focus"
    );
    assert!(
        !LAN_MELEE_SRC.contains(".with_fog_local_player(0)"),
        "reason=fixed_owner_zero_is_closed"
    );
    assert_eq!(
        APP_SRC.matches("self.fog_local_player").count(),
        4,
        "reason=fog_and_hud_share_single_seat_derived_local_player"
    );
    assert!(
        APP_SRC.contains("self.fog_grid = RefCell::new(FogGrid::new(seat));"),
        "reason=fog_grid_is_rebuilt_from_bound_seat"
    );
    // 元断言：反例退回旧的固定 owner=0 视角，其余装配链保持完整。
    let legacy = LAN_MELEE_SRC.replace(
        ".with_local_seat(seat, Some(focus))",
        ".with_fog_local_player(0)",
    );
    assert!(
        legacy.contains(".with_fog_local_player(0)")
            && legacy.contains("ClientSession::with_melee(")
            && legacy.contains("classic.focus(seat)"),
        "reason=counterexample_has_discriminating_power"
    );
}
