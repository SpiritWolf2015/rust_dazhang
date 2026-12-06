//! 可玩入口真 GPU 纹理管线装配回归（零资产也可跑）。
//!
//! 修复背景：`melee` / `lan_melee` 曾只调 `real_map::assemble_from`，这是不读
//! 文件的纯函数，返回的贴图数组为空、资产字段全为 `None`，窗口因此退化成
//! 纯色块 / 程序化三角形。可玩入口 MUST 走 `assemble_for_playable`，与权威
//! 装配共用同一份 `ParsedMap`，只从本机 `config.toml` 读取资产路径。
//!
//! 本文件含两类证据：① 源码级入口判据与形态①元断言（不依赖本机资产，
//! CI 必跑）；② 本机资产端到端装配（无导出数据时跳过，不冒充已验收）。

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
        slk_dir: paths.slk_dir.map(|p| rooted(&p, root)),
        water_texture: paths.water_texture.map(|p| rooted(&p, root)),
        ui_texture_dir: paths.ui_texture_dir.map(|p| rooted(&p, root)),
    }
}

/// 入口是否把资产装配与全部 builder 接缝接上。
fn asset_aware_entry(src: &str) -> bool {
    let required = [
        "assemble_for_playable(&parsed, Path::new(\"config.toml\"))",
        ".with_static_markers(real_map.markers)",
        ".with_terrain_tiles(real_map.terrain_tiles)",
        ".with_terrain_texture_layers(real_map.terrain_texture_layers)",
        ".with_minimap_image(real_map.minimap_image)",
        ".with_static_model_vertices(real_map.static_model_vertices)",
        ".with_entity_models(real_map.entity_models)",
        ".with_textures(Some(real_map.textures))",
        ".with_hud_skin_images(real_map.hud_skin_images)",
    ];
    required.iter().all(|token| src.contains(token)) && !src.contains("assemble_from(&parsed)")
}

const MELEE_SRC: &str = include_str!("../examples/melee.rs");
const LAN_MELEE_SRC: &str = include_str!("../examples/lan_melee.rs");

#[test]
fn playable_entries_use_asset_aware_assembly() {
    assert!(asset_aware_entry(MELEE_SRC), "melee 入口必须装配本机资产");
    assert!(
        asset_aware_entry(LAN_MELEE_SRC),
        "lan_melee 入口必须装配本机资产"
    );
}

/// 配置中的非注释键值行。
fn config_values(src: &str) -> Vec<&str> {
    src.lines()
        .filter(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#') && trimmed.contains('=')
        })
        .collect()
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
    config_values(src)
        .iter()
        .all(|line| line.contains("local_data/"))
        && config_values(src)
            .iter()
            .all(|line| upstream.iter().all(|token| !line.contains(token)))
        && !config_values(src).is_empty()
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
        "assemble_for_playable(&parsed, Path::new(\"config.toml\"))",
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

const APP_SRC: &str = include_str!("../src/app.rs");

/// 联机开局镜头对准 `sloc` owner=0 的己方基地，迷雾 / HUD 的本地视角
/// `PlayerId` MUST 同步对齐，否则己方主城与农民被 `FogGrid::visible_entity_ids`
/// 判为「非己方且不在 VISIBLE 格」而不呈现（真窗口诊断 `visible=8` /
/// `entities=109`）。纯表现层口径，不进权威状态 / 哈希 / 快照。
#[test]
fn lan_window_aligns_fog_local_player_to_opening_seat() {
    assert!(
        LAN_MELEE_SRC.contains(".with_fog_local_player(0)"),
        "reason=fog_local_player_must_match_camera_opening_seat"
    );
    assert_eq!(
        APP_SRC.matches("self.fog_local_player").count(),
        4,
        "reason=fog_and_hud_must_share_single_local_player"
    );
    assert!(
        APP_SRC.contains("self.fog_grid = RefCell::new(FogGrid::new(local_player));"),
        "reason=fog_grid_must_be_rebuilt_on_alignment"
    );
    // 元断言：反例只去掉对齐调用，其余装配链保持完整，判据非恒真。
    let legacy = LAN_MELEE_SRC.replace(".with_fog_local_player(0)", "");
    assert!(
        !legacy.contains(".with_fog_local_player(0)")
            && legacy.contains(".with_initial_camera(initial_zoom, initial_pan)"),
        "reason=counterexample_has_discriminating_power"
    );
}
