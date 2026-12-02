//! 真实 Echo Isles 地图上的一局 1v1 Melee（对齐 `godot_warcraft3` 水位）。
//!
//! 用法：`cargo run -p w3-client --example melee`（在本仓库根目录执行）。
//!
//! 本 example 只做**装配**，把三条既有链路串起来：
//!
//! - 真实地图：读取本机 `map-parsed/echoisles/` 导出数据，经
//!   [`w3_client::real_map`] 缩放到玩法世界尺度，生成真实高度场地形
//!   （129×97 网格、Lordaeron Summer 地表分区、悬崖 / 水体、97 个单位摆放
//!   与 2491 个装饰物摆放）。路径由 gitignored 的本机 `config.toml` 提供
//!   （ADR 0001）；缺配置或导出数据无效时**显式失败**，MUST NOT 静默回落到
//!   合成 demo。仓库不含任何导出资产。
//! - 玩法闭环：`w3_client::melee` 的合成冻结定义、开局 `Spawn` 脚本、
//!   确定性外部 AI 命令源与既有 `ClientApp` 原样保留（玩法坐标 -96..96
//!   落在真实地形范围内，相机 / 拾取 / `StaticWorld` 均无需改动）。
//! - `w3-core` 零改动；真实导出坐标、`StaticMarker`、类型标签全部是表现层
//!   数据，MUST NOT 进入权威状态、状态哈希或 `SNAPSHOT_VERSION`（当前 15）
//!   定义的快照（ADR 0002）。
//!
//! 阶段 2 接入真实 BLP→PNG 地表贴图（CPU 采样进地形顶点色）与
//! `war3mapMap.png` 小地图底图（CPU 降采样颜色网格）；阶段 3 把 2588 个
//! 静态摆放与 6 类动态单位全部替换为真实 glTF WC3 模型（bind pose 静态网格
//! + 逐顶点 UV 采样贴图，程序化几何仅在无本机资产 / 缺键时回退）。真实模型
//! 由 [`w3_client::model_assembly`] 装配、经 `ClientApp` builder 注入 `Scene`。
//! 逐帧骨骼动画蒙皮与逐像素 GPU 纹理过滤留后续阶段。以上全部是表现层数据，
//! MUST NOT 进入权威状态、状态哈希或快照（ADR 0002）。

use std::path::Path;

use w3_client::faction::{FactionSelection, assemble_from_selection};
use w3_client::melee::{MeleeDriver, MeleeSetup, synthetic_definitions, synthetic_world};
use w3_client::runtime_models::RuntimeModelPlan;
use w3_client::{ClientApp, FixedStepClient};
use w3_core::{MatchConfig, RtsMatch};
use w3_render::{Model, ModelLibrary};

/// 固定种子，与既有确定性基线一致。
const SEED: u64 = 0x5eed;
/// 固定内容哈希。
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 冻结的逻辑帧率，与 `FixedStepClient` 的 `LOGIC_FPS` 一致。
const LOGIC_FPS: u32 = 30;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;
/// AI 外部命令脚本的预生成帧数上限。
const AI_HORIZON: u64 = 3600;

/// 纯内存模型库：为每种动态实体类型插入一个空模型键，并按开局实体 ID
/// 绑定类型标签。`Scene` 用该 key 匹配 [`Scene::set_entity_models`] 注入的
/// 真实 glTF 模型；无真实模型时回退到程序化几何。本库本身零资产读取，
/// 真实网格由 `real_map::assemble` 从本机 glTF 装配后单独注入。
///
/// Q3：再按开局选族派生 [`RuntimeModelPlan`]，把 14 个真实模型键占位与
/// 两席位的段模型键绑定注入，使运行时 `Train` / `Build` 新实体按
/// `owner` 席位段 + 只读 `speed` 命中真实 glTF 网格而非四面体（D3）。
/// 纯表现层只读派生，MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002）。
fn synthetic_library(setup: &MeleeSetup, faction: FactionSelection) -> ModelLibrary {
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    // Q3：14 键占位 + 本地 / AI 席位段绑定（编译期整数 DefId 段定义表）。
    RuntimeModelPlan::from_faction(faction).bind_seats(&mut library);
    // frame-0 的 12 个实体保留既有精确 `EntityId → key` 类型绑定（R13.1）。
    for (id, key) in setup.model_keys() {
        library.bind_entity(id, key);
    }
    library
}

fn main() {
    // 装配既有 stderr 日志后端，让库内英文结构化 key=value 日志可观测。
    w3_net::init_logging();

    // 真实地图：缺 config.toml / 导出数据无效 → 显式失败，不回落合成 demo。
    let (real_map, _paths) = w3_client::real_map::assemble(Path::new("config.toml")).unwrap_or_else(
        |error| {
            log::error!(
                target: "w3_client",
                "real map unavailable: error={} hint=create gitignored config.toml with map_dir pointing to the local Echo Isles export",
                error
            );
            panic!("melee example: reason=real_map_unavailable error={error}");
        },
    );
    log::info!(
        target: "w3_client",
        "real map loaded: vertices={} static_markers={} columns={} terrain_tiles={} minimap={} model_vertices={} entity_models={} models_resolved={}/{}",
        real_map.terrain.vertices.len(),
        real_map.markers.len(),
        real_map.terrain.columns,
        real_map.terrain_tiles.as_ref().map_or(0, |tiles| tiles.len()),
        real_map.minimap_image.is_some(),
        real_map.static_model_vertices.len(),
        real_map.entity_models.len(),
        real_map.model_stats.resolved,
        real_map.model_stats.placements,
    );

    // 开局前选族（Q1）：表现层本地只读状态，默认回落本地人族 / AI 兽族，
    // 与既有 `MeleeSetup::new()` 逐字节一致。装配期把 `(local_race,
    // ai_race)` 经既有 `MeleeSetup::with_races` 派生开局，同一份选族再注入
    // `ClientApp` 供窗口内 egui overlay 显示与调整；MUST NOT 新增
    // `Player.race` 权威状态、不改 `Spawn` 命令字节（ADR 0002 / P8.0）。
    let faction = FactionSelection::default();
    let setup = assemble_from_selection(faction, MeleeSetup::with_races);
    let defs = synthetic_definitions();
    // 装配期由 client 侧冻结定义 `speed_raw` 派生只读可移动性映射，
    // 注入输入翻译层；表现层专属，不进权威状态 / 哈希 / 快照（design D1）。
    let movability = setup.movability(&defs);
    let config = MatchConfig {
        seed: SEED,
        logic_fps: LOGIC_FPS,
        content_hash: CONTENT_HASH,
    };
    let mut sim = RtsMatch::create_with_definitions(config, synthetic_world(), defs);
    for command in &setup.commands {
        sim.submit_command(*command)
            .expect("melee example: reason=spawn_command_rejected");
    }
    for command in &setup.gameplay_commands {
        sim.submit_gameplay_command(*command)
            .expect("melee example: reason=opening_gameplay_rejected");
    }
    // 对手行为全部由 `MeleeDriver` 的外部确定性命令源提供；不开启内核
    // 既有 `SetAi` 开关，避免内部 AI 对玩家空闲单位额外发出采集命令
    // （design D3：单一外部命令源）。
    let driver = MeleeDriver::new(FixedStepClient::from_match(sim), &setup, AI_HORIZON);
    let kinds = setup.kinds.clone();
    let library = synthetic_library(&setup, faction);

    // 初始相机对准玩家主城的 RTS 常规开局视角：主城落在真实 EI 出生区的
    // 无树空地 `LOCAL_START=(-74,38)`，相机 target 略偏右下让主城完整居中、
    // 留出下方开阔草地供框选 / 操作，农民簇在主城前方清晰可辨。`zoom=7` 时
    // 视野约 100×56 世界单位，主城完整不裁切、能看到周边陆地 / 树林 / 水面、
    // 看不到地图边界虚空（对齐参考项目 `godot_warcraft3` 的近距离俯视开局）。
    // 玩家仍可用滚轮 / WASD 缩放平移查看全图。纯表现层初始状态，不改确定性。
    let initial_zoom = 7.0;
    let initial_pan = [-72.0, 34.0];
    ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
        .with_static_markers(real_map.markers)
        .with_terrain_tiles(real_map.terrain_tiles)
        .with_terrain_texture_layers(real_map.terrain_texture_layers)
        .with_minimap_image(real_map.minimap_image)
        .with_static_model_vertices(real_map.static_model_vertices)
        .with_entity_models(real_map.entity_models)
        .with_textures(Some(real_map.textures))
        .with_entity_kinds(kinds)
        .with_movability(movability)
        // 装配层 `EntityId → DefId` 只读关联：HUD 命令卡据此按定义表
        // 派生 12 格并随选中类型切换（tasks 1.4 / R13.1）。表现层专属。
        .with_entity_defs(setup.def_ids().clone())
        // 本地席位 frame-0 已 `Spawn` 的真实金矿实体：注入输入翻译层，
        // 使真人交互 `Gather` 的 `mine` 指向真实矿、块二十一的单矿上限 /
        // 储量耗尽在交互路径生效（R3.3 / R1.5）。装配期只读、不进权威状态。
        .with_local_mine(setup.local_mine)
        // 开局前选族 overlay（Q1）：同一份表现层本地只读状态注入
        // ClientApp，窗口内 egui 可见；按本地族只读查表刷新命令卡（Q2）。
        // 纯表现层派生，MUST NOT 反写模拟状态 / 进哈希 / 快照（ADR 0002）。
        .with_faction_selection(faction)
        .with_initial_camera(initial_zoom, initial_pan)
        .run()
        .expect("melee example: reason=window_run_failed");
}
