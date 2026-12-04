//! 真实导出数据驱动的一局 1v1 Melee 窗口（方案 B「整包替换 FNV」单路径）。
//!
//! 用法：`cargo run -p w3-client --example melee -- <map-dir> <defs-dir>`
//! （在仓库根目录执行）。本 example 是**唯一** Melee 可玩入口：合并了此前
//! `melee_real` 的装配，对局由本机导出的地图摆放与 16 张 SLK 表冻结出的
//! FNV 空间定义驱动，内容身份经 `combine_content_hash` 组合。
//!
//! 装配链路：
//! - 权威对局：`create_real_match` → `load_map` → `load_export_definitions`
//!   → `inject_map_with_definitions` → `create_match`，真实摆放 `Spawn` 与
//!   FNV 冻结定义同源（ADR 0001 / 0002）。
//! - 表现层：`real_map::assemble_from` 从同一份 `ParsedMap` 派生真实高度场
//!   地形 / 地表贴图 / 静态摆放标记 / 小地图底图 / 真实 glTF 模型，纯只读
//!   呈现，MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
//! - 命令卡 / HUD：`CommandCatalog::from_definitions(real.sim.definitions())`
//!   经 `ClientApp::with_command_catalog` 注入，12 格目标全部命中当前对局
//!   FNV 定义（批次 D 4.1 / R13.1）；输入翻译层同源刷新（B1 接线）。
//!
//! 路径在运行时由命令行提供，导出数据留玩家本机、绝不入库（ADR 0001）；
//! 缺表 / 解析失败 / 定义类别不足 MUST 显式报错，MUST NOT 静默回退合成默认
//! （ADR 0001 / 0004）。`w3-core` 零改动、不新增权威状态字段、不改三版本号
//! 17 与 golden hash（ADR 0002）。
//!
//! 真窗口观察 / 打完一局 1v1 Melee 验收归人工，CPU 装配不冒充已完成；
//! push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

use std::path::Path;

use w3_client::melee::command_card::CommandCatalog;
use w3_client::melee::create_real_match;
use w3_client::real_map::assemble_from;
use w3_client::{ClientApp, FixedStepClient};
use w3_content::load_map;
use w3_render::{Model, ModelLibrary};

/// 固定种子；与既有确定性基线一致，可复现。
const SEED: u64 = 0x5eed;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;

fn main() {
    w3_net::init_logging();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: melee <map-dir> <defs-dir>");
        std::process::exit(2);
    }
    let map_dir = Path::new(&args[1]);
    let defs_dir = Path::new(&args[2]);

    // 表现层真实地图：与权威装配同源的 ParsedMap，纯只读派生。
    let parsed = load_map(map_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map load failed: error={}", error);
        panic!("melee example: reason=load_map_failed error={error}");
    });
    let real_map = assemble_from(&parsed).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map assemble failed: error={}", error);
        panic!("melee example: reason=assemble_from_failed error={error}");
    });

    // 权威对局：真实摆放 + FNV 冻结定义 + 组合内容身份。
    let real = create_real_match(map_dir, defs_dir, SEED).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real match assembly failed: error={}", error);
        panic!("melee example: reason=create_real_match_failed error={error}");
    });
    // 只输出聚合计数与身份，绝不打印任何导出真值 / 具体条目。
    log::info!(
        target: "w3_client",
        "real match loaded: definitions={} spawns={} content_hash={:#x}",
        real.definition_count,
        real.spawn_count,
        real.content_hash,
    );

    // 4.1 FNV 单路径：命令卡目录由当前对局 FrozenDefinitions 派生，类别不足
    // 显式失败、不静默回退合成默认（R12.7 / R13.1 / ADR 0004）。
    let catalog =
        CommandCatalog::from_definitions(real.sim.definitions()).unwrap_or_else(|error| {
            log::error!(target: "w3_client", "command catalog assembly failed: error={}", error);
            panic!("melee example: reason=command_catalog_failed error={error}");
        });

    // 动态实体模型绑定未整包重写：最小模型库只含 default 键，真实静态
    // 摆放由 markers / terrain_tiles 呈现；空键回退程序化几何。纯表现层。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());

    // 初始相机对准玩家主城的 RTS 常规开局视角（表现层初始状态，不改确定性）。
    let initial_zoom = 7.0;
    let initial_pan = [-72.0, 34.0];
    let driver = FixedStepClient::from_match(real.sim);
    ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
        .with_static_markers(real_map.markers)
        .with_terrain_tiles(real_map.terrain_tiles)
        .with_terrain_texture_layers(real_map.terrain_texture_layers)
        .with_minimap_image(real_map.minimap_image)
        .with_static_model_vertices(real_map.static_model_vertices)
        .with_entity_models(real_map.entity_models)
        .with_textures(Some(real_map.textures))
        .with_command_catalog(catalog)
        .with_initial_camera(initial_zoom, initial_pan)
        .run()
        .expect("melee example: reason=window_run_failed");
}
