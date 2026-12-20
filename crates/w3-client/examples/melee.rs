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
//! - 表现层：`real_map::assemble_for_playable` 从同一份 `ParsedMap` 派生真实
//!   高度场地形 / 静态摆放标记，并从本机 `config.toml` 注入地表 / 水面贴图、
//!   小地图底图与真实 glTF 模型，走真 GPU 纹理管线；纯只读呈现，
//!   MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
//! - 命令卡 / HUD：`CommandCatalog::from_definitions(sim.definitions())`
//!   经 `ClientApp::with_command_catalog` 注入，12 格目标全部命中当前对局
//!   FNV 定义（批次 D 4.1 / R13.1）；输入翻译层同源刷新（B1 接线）。
//! - AI / 胜负：`ClosureLayout` 按真实摆放 + 提交后 `read_view()` 派生双方
//!   主城 / 农民 / 金矿与 `entity_defs`，`AiScript::from_definitions` 产帧冻结
//!   外部命令脚本，`MeleeDriver::from_real_match` 逐帧检测敌方主城、消失即
//!   提交 `Leave` 由既有 `resolve_victory` 结算（D1 / D2 / D3 / R11.1 /
//!   R12.7）；只做本地开发夹具窗口，AI 脚本 MUST NOT 进联机 `CommandBatch`
//!   （C9 / `ai-player-lockstep` 主 spec）。
//!
//! 路径在运行时由命令行提供，导出数据留玩家本机、绝不入库（ADR 0001）；
//! 缺表 / 解析失败 / 定义类别不足 MUST 显式报错，MUST NOT 静默回退合成默认
//! （ADR 0001 / 0004）。`w3-core` 零改动、不新增权威状态字段、不改三版本号
//! 17 与 golden hash（ADR 0002）。
//!
//! 真窗口观察 / 打完一局 1v1 Melee 验收归人工，CPU 装配不冒充已完成；
//! push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

use std::path::Path;

use w3_client::faction::FactionSelection;
use w3_client::melee::classic_opening;
use w3_client::melee::closure_layout::ClosureLayout;
use w3_client::melee::command_card::CommandCatalog;
use w3_client::melee::setup::LOCAL_PLAYER;
use w3_client::melee::{AiScript, MeleeDriver, Race};
use w3_client::real_map::{assemble_for_lan, load_paths};
use w3_client::runtime_models::{
    DerivedPlacementSources, RuntimeModelPlan, bind_classic_opening_entities,
};
use w3_client::{ClientApp, FixedStepClient};
use w3_content::load_map;
use w3_render::{Model, ModelLibrary};

/// 固定种子；与既有确定性基线一致，可复现。
const SEED: u64 = 0x5eed;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;
/// AI 外部命令脚本的冻结帧规划窗口（30 分钟逻辑帧，纯装配层参数）。
/// 末尾确定性 `Leave` 提供结算兜底，中途摧毁敌方主城由 `MeleeDriver`
/// 逐帧检测提前结算（D1 / D3）。
const AI_HORIZON_FRAMES: u64 = 30 * 60 * 30;

fn main() {
    w3_net::init_logging();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: melee <map-dir> <defs-dir> [human|orc|undead|nightelf]");
        std::process::exit(2);
    }
    let map_dir = Path::new(&args[1]);
    let defs_dir = Path::new(&args[2]);

    // 表现层真实地图：与权威装配同源的 ParsedMap，纯只读派生。
    let parsed = load_map(map_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map load failed: error={}", error);
        panic!("melee example: reason=load_map_failed error={error}");
    });
    // 贴图 / 模型 / 小地图从本机 config.toml 注入，地图几何与权威层同源。
    let real_map = assemble_for_lan(&parsed, Path::new("config.toml")).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map assets assemble failed: error={}", error);
        panic!("melee example: reason=assemble_for_playable_failed error={error}");
    });

    let race = match args.get(3).map(String::as_str) {
        None | Some("human") => Race::Human,
        Some("orc") => Race::Orc,
        Some("undead") => Race::Undead,
        Some("nightelf") => Race::NightElf,
        Some(_) => panic!("melee example: reason=unknown_race"),
    };
    let races = [race, Race::Human];
    let injection = w3_app::real_melee::inject_real_melee(&parsed, defs_dir, [0; 2])
        .unwrap_or_else(|error| {
            panic!("melee example: reason=real_melee_injection_failed error={error}")
        });
    let params = w3_content::melee_opening::load(defs_dir).unwrap_or_else(|error| {
        panic!("melee example: reason=opening_parameters_failed error={error}")
    });
    let classic = classic_opening::assemble(&parsed, &injection, &params, races, [100; 2], None)
        .unwrap_or_else(|error| {
            panic!("melee example: reason=opening_assembly_failed error={error}")
        });
    let opening = &classic.batch;
    let mut sim = w3_core::RtsMatch::create_with_definitions(
        w3_core::MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: injection.content_hash,
        },
        injection.world.clone(),
        injection.definitions.clone(),
    );
    w3_net::apply_frame(&mut sim, &opening.commands, &opening.gameplay).unwrap_or_else(|error| {
        panic!("melee example: reason=opening_command_failed error={error}")
    });
    let view = sim.read_view();
    let layout = ClosureLayout::derive_with_opening(
        &parsed,
        &view.entities,
        sim.definitions(),
        &opening.commands,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "closure layout assembly failed: error={}", error);
        panic!("melee example: reason=closure_layout_failed error={error}");
    });
    // 只输出聚合计数与身份，绝不打印任何导出真值 / 具体条目。
    log::info!(
        target: "w3_client",
        "real match loaded: definitions={} spawns={} content_hash={:#x}",
        sim.definitions().units().len(),
        opening.commands.len(),
        injection.content_hash,
    );

    // 4.1 FNV 单路径：命令卡目录由当前对局 FrozenDefinitions 派生，类别不足
    // 显式失败、不静默回退合成默认（R12.7 / R13.1 / ADR 0004）。
    let catalog = CommandCatalog::from_definitions(sim.definitions()).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "command catalog assembly failed: error={}", error);
        panic!("melee example: reason=command_catalog_failed error={error}");
    });

    // D3：帧冻结 AI 外部命令脚本，目标 DefId 全部落在当前对局
    // FrozenDefinitions 键集合内；开局一次性入队、带固定
    // ExecuteFrame / PlayerId / Sequence，SetAi{false} 关内核 run_ai。
    let ai_commands = AiScript::from_definitions(
        sim.definitions(),
        layout.clone().into_ai_layout(),
        AI_HORIZON_FRAMES,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ai script assembly failed: error={}", error);
        panic!("melee example: reason=ai_script_failed error={error}");
    })
    .commands;

    // 动态实体模型绑定：与联机入口同源，把真实 glTF 网格键逐项绑定到
    // 静态摆放派生实体与帧 0 开局实体；缺资产时才沿用 default 回退。
    // entity_defs 是真实摆放 FourCC → FNV DefId 的只读关联，供 HUD /
    // 输入翻译动态实体分类查表（D2 / R10.5），纯表现层。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    RuntimeModelPlan::from_faction(FactionSelection::with_races(races[0], races[1]))
        .bind_seats(&mut library);
    let derived = DerivedPlacementSources::new(sim.definitions(), &sim.static_placement_state())
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "derived placement sources failed: error={}", error);
            panic!("melee example: reason=derived_placement_sources_failed error={error}");
        });
    let (bound, start_locations) = bind_classic_opening_entities(
        &mut library,
        &classic,
        &parsed.units,
        &real_map.entity_models,
        &derived,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "opening entity bindings failed: error={}", error);
        panic!("melee example: reason=opening_entity_bindings_failed error={error}");
    });
    log::info!(
        target: "w3_client",
        "opening entity bindings assembled: bound={}",
        bound,
    );

    let focus = classic.focus(LOCAL_PLAYER);
    let driver = MeleeDriver::from_real_match(
        FixedStepClient::from_match(sim),
        layout.enemy_hall,
        ai_commands,
    );
    ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
        .with_static_markers(real_map.markers)
        .with_terrain_tiles(real_map.terrain_tiles)
        .with_terrain_texture_layers(real_map.terrain_texture_layers)
        .with_minimap_image(real_map.minimap_image)
        .with_minimap_icon_specs(real_map.minimap_icon_specs)
        .with_static_model_vertices(real_map.static_model_vertices)
        .with_billboard_node_groups(real_map.billboard_node_groups)
        .with_entity_models(real_map.entity_models)
        .with_textures(Some(real_map.textures))
        .with_hud_skin_images(real_map.hud_skin_images)
        // CJK 字体目录由 gitignored 本机配置提供，缺源中性回落 default_fonts + ASCII。
        .with_cjk_font_dir(
            load_paths(Path::new("config.toml"))
                .ok()
                .and_then(|paths| paths.fonts_dir),
        )
        // FDF 布局目录与前置菜单同一配置键，缺源由 HUD 中性回落程序化皮肤。
        .with_fdf_dir(
            load_paths(Path::new("config.toml"))
                .ok()
                .and_then(|paths| paths.fdf_dir),
        )
        .with_command_catalog(catalog)
        .with_entity_defs(layout.entity_defs)
        .with_start_locations(start_locations)
        .with_classic_binding_source(classic, parsed.units, derived)
        .with_local_seat(LOCAL_PLAYER, Some(focus))
        .run()
        .expect("melee example: reason=window_run_failed");
}
