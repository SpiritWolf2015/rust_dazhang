//! 真实导出数据驱动的可玩 Melee 窗口（方案 B「整包替换 FNV」第一批）。
//!
//! 用法：`cargo run -p w3-client --example melee_real -- <map-dir> <defs-dir>`
//!
//! 与 `melee` example 的差异：装配层改用 [`w3_client::melee::create_real_match`]，
//! 对局由本机导出的地图摆放（97 个 `Spawn`）与 16 张 SLK 表冻结出的 FNV
//! 空间定义驱动，内容身份经 `combine_content_hash` 组合，不依赖
//! `synthetic_definitions()` 的合成整数段 DefId。表现层地形 / 摆放标记经
//! `real_map::assemble_from` 从同一份 `ParsedMap` 派生，纯只读呈现。
//!
//! 路径在运行时由命令行提供，导出数据留玩家本机、绝不入库（ADR 0001）；
//! `w3-core` 零改动、不新增权威状态字段、不改三版本号 17（ADR 0002）。
//!
//! 本批边界：对局与表现层已由真实数据装配，但 AI 对手脚本、命令卡、HUD
//! 命令目标、动态实体模型绑定仍沿用合成整数段或留空，未整包重写；真窗口
//! 观察 / 打完一局验收归人工，MUST NOT 冒充已完成（p13 8.x / 验收线）。

use std::path::Path;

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
        eprintln!("usage: melee_real <map-dir> <defs-dir>");
        std::process::exit(2);
    }
    let map_dir = Path::new(&args[1]);
    let defs_dir = Path::new(&args[2]);

    // 表现层真实地图：与权威装配同源的 ParsedMap，纯只读派生。
    let parsed = load_map(map_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map load failed: error={}", error);
        panic!("melee_real: reason=load_map_failed error={error}");
    });
    let real_map = assemble_from(&parsed).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map assemble failed: error={}", error);
        panic!("melee_real: reason=assemble_from_failed error={error}");
    });

    // 权威对局：真实摆放 + FNV 冻结定义 + 组合内容身份。
    let real =
        w3_client::melee::create_real_match(map_dir, defs_dir, SEED).unwrap_or_else(|error| {
            log::error!(target: "w3_client", "real match assembly failed: error={}", error);
            panic!("melee_real: reason=create_real_match_failed error={error}");
        });
    // 只输出聚合计数与身份，绝不打印任何导出真值 / 具体条目。
    log::info!(
        target: "w3_client",
        "real match loaded: definitions={} spawns={} content_hash={:#x}",
        real.definition_count,
        real.spawn_count,
        real.content_hash,
    );

    // 动态实体模型绑定未整包重写：最小模型库只含 default 键，真实静态
    // 摆放由 markers / terrain_tiles 呈现；空键回退程序化几何。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());

    let driver = FixedStepClient::from_match(real.sim);
    ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
        .with_static_markers(real_map.markers)
        .with_terrain_tiles(real_map.terrain_tiles)
        .with_minimap_image(real_map.minimap_image)
        .with_textures(Some(real_map.textures))
        .run()
        .expect("melee_real: reason=window_run_failed");
}
