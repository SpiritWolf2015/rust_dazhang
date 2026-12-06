//! 局域网 Melee 联机真人可玩窗口（`p25-lan-seat-ownership` / S1）。
//!
//! 用法：`cargo run -p w3-client --example lan_melee -- <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`
//! Relay（显式 Melee 模式，`<player-count>` 为真人人数 1 或 2）：
//! `cargo run -p w3-relay -- 0.0.0.0:9000 2 --melee`
//! 客户端（两台机器各自绑定 LAN 地址，标签反序或相同都不决定席位）：
//! `cargo run -p w3-client --example lan_melee -- 192.168.1.10:0 192.168.1.20:9000 2 <map-dir> <defs-dir>`
//! `cargo run -p w3-client --example lan_melee -- 192.168.1.30:0 192.168.1.20:9000 1 <map-dir> <defs-dir>`
//!
//! `<bind-address>` / `<relay-addr>` / 导出目录 MUST 由参数提供，不硬编码
//! 回环（ADR 0004）；`<player-id>` 只作非权威 CLI 标签，本席由配置 Relay
//! 的合法 v18 Melee Welcome 授予（D1）。两端 `ParsedMap` / 冻结定义 / seed
//! MUST 同源，否则 Ready 摘要逐项显式失败。
//!
//! 装配链路（同一 `ClientApp` 呈现管线、同一份 `RtsMatch`）：
//! - 权威对局：`inject_map_with_definitions` → `NetSessionDriver::with_definitions`，
//!   唯一推进点 `w3_net::apply_frame`；成功后 `confirm_applied` 提交游标。
//! - 席位 / 命令：`SeatPlan::from_map` 由两条合法 `sloc` 槽升序映射 1/2，
//!   `LanOpening::from_melee` 装配帧 0 批；`send_melee_hello` → Welcome
//!   绑定 → `ReadyClaim` + `verify_opening` → 仅席 1 `uplink_canonical`。
//! - 呈现：`with_local_seat` 从本席统一配置输入身份、迷雾 / 小地图 / HUD
//!   资源与命令卡、一次性开局镜头；复用 P24 视口 / 投影与既有 builder 链，
//!   MUST NOT 反写权威状态 / 状态哈希 / 快照（ADR 0002）。
//!
//! 导出数据留玩家本机、绝不入库（ADR 0001）；三版本号 18。
//! 真窗口 / 跨机 LAN / 打完整一局验收归人工，不标通过；push / CI 双平台
//! 门禁与归档归人工（`CODEBUDDY.md §4`）。

use std::net::SocketAddr;
use std::path::Path;

use w3_client::ClientApp;
use w3_client::faction::FactionSelection;
use w3_client::melee::command_card::CommandCatalog;
use w3_client::melee::lan_seats::SeatPlan;
use w3_client::melee::lan_setup::LanOpening;
use w3_client::net_driver::NetSessionDriver;
use w3_client::real_map::assemble_for_lan;
use w3_client::runtime_models::{LAN_OPENING_SEAT_KEYS, RuntimeModelPlan, bind_opening_entities};
use w3_content::load_map;
use w3_net::ClientSession;
use w3_net::melee::{MeleeOpening, ReadyClaim, SEAT_ONE, SEAT_TWO};
use w3_net::transport::{Endpoint, UdpTransport};
use w3_render::{Model, ModelLibrary};

/// 固定种子；两端 MUST 使用同一值，与既有确定性基线一致。
const SEED: u64 = 0x5eed;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;
/// 缺输入等待上限（整数帧）；relay 按空输入补齐广播，客户端放宽到 60 帧。
const INPUT_TIMEOUT_FRAMES: u64 = 60;
/// 等待 Welcome 的有界轮询次数（整数 poll / tick，不读墙钟、不补帧）。
const WELCOME_POLL_LIMIT: u64 = 256;

fn main() {
    w3_net::init_logging();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: lan_melee <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>");
        std::process::exit(2);
    }
    let bind = &args[1];
    let relay: SocketAddr = args[2].parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "relay address parse failed: error={}", error);
        panic!("lan_melee: reason=relay_address_invalid error={error}");
    });
    // CLI 标签：只保留参数位置与日志标签语义，不参与席号 / 开局发送者判定。
    let label: u8 = args[3].parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "player id parse failed: error={}", error);
        panic!("lan_melee: reason=player_id_invalid error={error}");
    });
    let map_dir = Path::new(&args[4]);
    let defs_dir = Path::new(&args[5]);

    // 表现层真实地图：与权威装配同源的 ParsedMap，纯只读派生。
    let parsed = load_map(map_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map load failed: error={}", error);
        panic!("lan_melee: reason=load_map_failed error={error}");
    });
    // 贴图 / 模型 / 小地图从本机 config.toml 注入，地图几何与权威层同源。
    let real_map = assemble_for_lan(&parsed, Path::new("config.toml")).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "real map assets assemble failed: error={}", error);
        panic!("lan_melee: reason=assemble_for_lan_failed error={error}");
    });

    // 权威注入：真实摆放 + FNV 冻结定义 + 组合内容身份，两端同源。
    let defs = w3_app::load_export_definitions(defs_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "export definitions load failed: error={}", error);
        panic!("lan_melee: reason=load_export_definitions_failed error={error}");
    });
    let injection = w3_app::inject_map_with_definitions(&parsed, &defs).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "map injection failed: error={}", error);
        panic!("lan_melee: reason=inject_map_with_definitions_failed error={error}");
    });
    // 席位计划：两合法 `sloc` 槽升序映射 1/2，派生本席开局镜头焦点。
    let seat_plan = SeatPlan::from_map(&parsed, &injection.definitions).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "seat plan failed: error={}", error);
        panic!("lan_melee: reason=seat_plan_failed error={error}");
    });
    log::info!(
        target: "w3_client",
        "lan match assembled: label={} spawns={} content_hash={:#x}",
        label,
        injection.spawn_commands.len(),
        injection.content_hash,
    );

    // 命令卡目录由当前对局 FrozenDefinitions 派生，类别不足显式失败。
    let catalog = CommandCatalog::for_lan_opening(&injection.definitions).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "command catalog assembly failed: error={}", error);
        panic!("lan_melee: reason=command_catalog_failed error={error}");
    });

    // 参数化 UDP 绑定：跨机 LAN 可达，不回落 127.0.0.1 硬编码。
    let transport = UdpTransport::bind(bind).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "udp bind failed: bind={} error={}", bind, error);
        panic!("lan_melee: reason=udp_bind_failed error={error}");
    });
    let mut session = ClientSession::with_melee(
        transport,
        Endpoint::Udp(relay),
        label,
        0,
        INPUT_TIMEOUT_FRAMES,
    );
    session.send_melee_hello().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee hello failed: error={}", error);
        panic!("lan_melee: reason=melee_hello_failed error={error}");
    });
    // 有界整数轮询，直到配置 Relay 的合法 Welcome 绑定本席；不按墙钟补帧。
    let mut polls = 0u64;
    let seat = loop {
        if let Some(seat) = session.melee().and_then(|binding| binding.seat()) {
            break seat;
        }
        session.poll().unwrap_or_else(|error| {
            log::error!(target: "w3_client", "welcome poll failed: error={}", error);
            panic!("lan_melee: reason=welcome_poll_failed error={error}");
        });
        session.tick().unwrap_or_else(|error| {
            log::error!(target: "w3_client", "welcome tick failed: error={}", error);
            panic!("lan_melee: reason=welcome_tick_failed error={error}");
        });
        polls += 1;
        if polls >= WELCOME_POLL_LIMIT {
            log::error!(target: "w3_client", "welcome timeout: polls={}", polls);
            panic!("lan_melee: reason=welcome_timeout polls={polls}");
        }
    };
    let config = session
        .melee_config()
        .expect("lan_melee: reason=melee_config_missing")
        .clone();
    log::info!(
        target: "w3_client",
        "welcome bound seat: label={} seat={} human_count={} scope=identity_only",
        label,
        seat,
        config.human_count,
    );

    // 帧 0 冻结批：只由席 1 上行；双真人无 SetAi，真人对 AI 仅一条目标席 2。
    let opening = LanOpening::from_melee(
        &injection,
        &parsed,
        &injection.definitions,
        config.ai_target(),
        0,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee start assembly failed: error={}", error);
        panic!("lan_melee: reason=melee_start_assembly_failed error={error}");
    });
    let batch = opening.canonical_batch().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "canonical opening batch failed: error={}", error);
        panic!("lan_melee: reason=canonical_batch_failed error={error}");
    });
    let melee_opening = MeleeOpening::new(
        injection.definitions.content_hash(),
        injection.content_hash,
        SEED,
        config.clone(),
        batch,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee opening failed: error={}", error);
        panic!("lan_melee: reason=melee_opening_failed error={error}");
    });
    session
        .verify_opening(&melee_opening)
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "opening verification failed: error={}", error);
            panic!("lan_melee: reason=verify_opening_failed error={error}");
        });
    let claim = ReadyClaim::new(seat, melee_opening).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ready claim failed: error={}", error);
        panic!("lan_melee: reason=ready_claim_failed error={error}");
    });
    session.send_ready(&claim).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ready send failed: error={}", error);
        panic!("lan_melee: reason=send_ready_failed error={error}");
    });
    if seat == SEAT_ONE {
        opening
            .uplink_canonical(&mut session)
            .unwrap_or_else(|error| {
                log::error!(target: "w3_client", "opening uplink failed: error={}", error);
                panic!("lan_melee: reason=opening_uplink_failed error={error}");
            });
    }
    log::info!(
        target: "w3_client",
        "melee opening commands assembled: total={} real_placements={} seat={}",
        opening.commands.len(),
        injection.spawn_commands.len(),
        seat,
    );

    let driver: NetSessionDriver<UdpTransport> = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        injection.definitions.clone(),
        session,
    );

    // 装配层表现只读绑定：启动期视图为空，不预测 `EntityId` 起始值；
    // `bind_opening_entities` 只按同一冻结批的稳定顺序登记，帧 0 应用后由
    // `ClientApp` 用实际已生成实体复核（design D2 / D6 诚实边界）。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    let plan = RuntimeModelPlan::from_faction(FactionSelection::default());
    plan.bind_seats(&mut library);
    // 两席沿用当前最小人族开局，均补齐 `peasant` / `town-hall` 真实网格键；
    // 席位由 Welcome 与槽映射给出，不再固定 owner=0。纯装配层只读绑定。
    let keys = LAN_OPENING_SEAT_KEYS;
    library.bind_seat(SEAT_ONE, keys.unit, keys.building);
    library.bind_seat(SEAT_TWO, keys.unit, keys.building);
    let (bound, start_locations) = bind_opening_entities(
        &mut library,
        &opening.commands,
        &parsed.units,
        &real_map.entity_models,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "opening entity bindings failed: error={}", error);
        panic!("lan_melee: reason=opening_entity_bindings_failed error={error}");
    });
    log::info!(target: "w3_client", "opening entity bindings assembled: bound={}", bound);

    ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
        .with_static_markers(real_map.markers)
        .with_terrain_tiles(real_map.terrain_tiles)
        .with_terrain_texture_layers(real_map.terrain_texture_layers)
        .with_minimap_image(real_map.minimap_image)
        .with_static_model_vertices(real_map.static_model_vertices)
        .with_entity_models(real_map.entity_models)
        .with_textures(Some(real_map.textures))
        .with_hud_skin_images(real_map.hud_skin_images)
        .with_command_catalog(catalog)
        .with_start_locations(start_locations)
        .with_opening_binding_source(opening.commands.clone(), parsed.units.clone())
        // 从 Welcome 本席统一配置输入身份 / 迷雾 / 小地图 / HUD 资源与
        // 命令卡 / 一次性开局镜头；重复 Welcome 不 rebase、不改镜头。
        .with_local_seat(seat, seat_plan.camera_pan(seat))
        .run()
        .expect("lan_melee: reason=window_run_failed");
}
