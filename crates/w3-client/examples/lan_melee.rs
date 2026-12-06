//! 局域网联机对战真人可玩窗口（`p23-lan-playable-window` / S1）。
//!
//! 用法：`cargo run -p w3-client --example lan_melee -- <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`
//! 例（两台机器，relay 需先启动并保持运行）：
//! `cargo run -p w3-relay -- 0.0.0.0:9000 2`
//! `cargo run -p w3-client --example lan_melee -- 192.168.1.10:0 192.168.1.20:9000 1 <map-dir> <defs-dir>`
//! `cargo run -p w3-client --example lan_melee -- 192.168.1.30:0 192.168.1.20:9000 2 <map-dir> <defs-dir>`
//!
//! `<bind-address>` 与 `<relay-addr>` 由命令行提供，MUST NOT 硬编码回环
//! （`crates/w3-net/examples/lockstep_client.rs:125` 的 loopback 缺口）；
//! 两端 `<map-dir>` / `<defs-dir>` 与 seed 必须同源，否则内容身份校验显式失败。
//!
//! 装配链路：
//! - 权威对局：`inject_map_with_definitions` → `Injection`（`StaticWorld` /
//!   `FrozenDefinitions` / `content_hash` / `spawn_commands`）→
//!   `NetSessionDriver::with_definitions`，唯一推进点 `w3_net::apply_frame`。
//! - 开局夹具：`LanOpening::from_injection_with_melee_start` 由 `sloc`
//!   起始点派生双方主城 / 农民，并对全部开局 Spawn 做装配层呈现对齐投影；
//!   player 1 经 `ClientSession::submit_input` 上行同一 `CommandBatch`，
//!   各端 `apply_frame` 执行；AI 席位由 `SetAi{enabled:true}` 启用 `run_ai`。
//! - 表现层：`real_map::assemble_for_playable` 与权威装配共用同一份
//!   `ParsedMap`，本机 `config.toml` 只提供地表 / 水面贴图、小地图与真实
//!   glTF 模型路径，注入既有 builder 链上传真 GPU 纹理管线；纯只读，
//!   MUST NOT 进权威状态 / 哈希 / 快照。
//!
//! `w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动、三版本号 17 与
//! golden hash 不变；导出数据留玩家本机、绝不入库（ADR 0001 / 0004）。
//! 真窗口 / 跨机 LAN / 打完一局 1v1 Melee 验收归人工，不标通过；
//! push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

use std::net::SocketAddr;
use std::path::Path;

use w3_client::faction::FactionSelection;
use w3_client::melee::AI_PLAYER;
use w3_client::melee::command_card::CommandCatalog;
use w3_client::melee::lan_setup::LanOpening;
use w3_client::net_driver::NetSessionDriver;
use w3_client::real_map::assemble_for_playable;
use w3_client::runtime_models::{LAN_OPENING_SEAT_KEYS, RuntimeModelPlan, bind_opening_entities};
use w3_client::{ClientApp, OPENING_PAN, OPENING_ZOOM};
use w3_content::load_map;
use w3_net::transport::{Endpoint, UdpTransport};
use w3_net::{ClientSession, Transport};
use w3_render::{Model, ModelLibrary};

/// 固定种子；两端 MUST 使用同一值，与既有确定性基线一致。
const SEED: u64 = 0x5eed;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;
/// 缺输入等待上限（整数帧）；relay 帧装配超时 2 tick 会按空输入补齐广播，
/// 客户端这里放宽到 60 帧，避免真人空闲时频繁发起重同步。
const INPUT_TIMEOUT_FRAMES: u64 = 60;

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
    let player_id: u8 = args[3].parse().unwrap_or_else(|error| {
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
    let real_map =
        assemble_for_playable(&parsed, Path::new("config.toml")).unwrap_or_else(|error| {
            log::error!(target: "w3_client", "real map assets assemble failed: error={}", error);
            panic!("lan_melee: reason=assemble_for_playable_failed error={error}");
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
    log::info!(
        target: "w3_client",
        "lan match assembled: player_id={} spawns={} content_hash={:#x}",
        player_id,
        injection.spawn_commands.len(),
        injection.content_hash,
    );

    // 命令卡目录由当前对局 FrozenDefinitions 派生，类别不足显式失败。
    let catalog =
        CommandCatalog::from_definitions(&injection.definitions).unwrap_or_else(|error| {
            log::error!(target: "w3_client", "command catalog assembly failed: error={}", error);
            panic!("lan_melee: reason=command_catalog_failed error={error}");
        });

    // 参数化 UDP 绑定：跨机 LAN 可达，不回落 127.0.0.1 硬编码。
    let transport = UdpTransport::bind(bind).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "udp bind failed: bind={} error={}", bind, error);
        panic!("lan_melee: reason=udp_bind_failed error={error}");
    });
    let mut session = ClientSession::with_timeout(
        transport,
        Endpoint::Udp(relay),
        player_id,
        0,
        INPUT_TIMEOUT_FRAMES,
    );
    let hello = w3_net::packet::Packet::new(w3_net::packet::PacketKind::Hello, 0, 0, 0, vec![])
        .encode()
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "hello encode failed: error={}", error);
            panic!("lan_melee: reason=hello_encode_failed error={error}");
        });
    session
        .transport_mut()
        .send(&Endpoint::Udp(relay), &hello)
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "hello send failed: error={}", error);
            panic!("lan_melee: reason=hello_send_failed error={error}");
        });

    // 开局冻结命令夹具：只由 player 1 用主会话上行一次，relay 广播给两端。
    // player 2 空闲帧由 relay FrameAssembler 超时按空输入补齐（frame.rs:310-337）。
    let opening = LanOpening::from_injection_with_melee_start(
        &injection,
        &parsed,
        &injection.definitions,
        AI_PLAYER,
        0,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee start assembly failed: error={}", error);
        panic!("lan_melee: reason=melee_start_assembly_failed error={error}");
    });
    log::info!(
        target: "w3_client",
        "melee opening commands assembled: total={} real_placements={}",
        opening.commands.len(),
        injection.spawn_commands.len(),
    );
    if player_id == 1 {
        opening.uplink(&mut session).unwrap_or_else(|error| {
            log::error!(target: "w3_client", "opening uplink failed: error={}", error);
            panic!("lan_melee: reason=opening_uplink_failed error={error}");
        });
    }

    let driver: NetSessionDriver<UdpTransport> = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        injection.definitions.clone(),
        session,
    );

    // 装配层表现只读绑定：启动期视图为空，`entity_defs` 不预派生、不预测
    // `EntityId`（design D6 诚实边界），但 `resolve_with_reason` 必须先有
    // 席位段绑定与 18 键占位，运行时实体的 owner + speed 才能命中真实网格。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    let plan = RuntimeModelPlan::from_faction(FactionSelection::default());
    plan.bind_seats(&mut library);
    // `bind_seats` 只覆盖 LOCAL_PLAYER=1 / AI_PLAYER=2；开局命令的 PlayerId
    // 由 `sloc` owner 投影为 0 / 1，故 owner=0（相机 OPENING_PAN 对准的
    // 己方席位）显式补 `peasant` / `town-hall` 真实网格键，与 `sloc` owner
    // 投影席位对齐。纯装配层只读绑定，MUST NOT 进权威状态 / FNV-1a 状态
    // 哈希 / 快照（ADR 0002）。开局种族选取 `[待核]`：
    // `docs/references/UPSTREAM.md:109` 的 Melee 初始化动作表语义不在此
    // 固定提交内，此处只按当前开局命令的人族键装配，不冒充已确认规则。
    let keys = LAN_OPENING_SEAT_KEYS;
    library.bind_seat(0, keys.unit, keys.building);
    // frame-0 命令的 `EntityId` 由内核既有稳定排序 + `EntityStore` 从 1 递增
    // 精确推出；主城 `speed>0` 占位值会让席位段绑定误判为农民，故按精确
    // `EntityId → key` 绑定把主城绑到 `town-hall`、农民绑到 `peasant`。
    // 只覆盖装配期 frame-0 实体，运行时 Train / Build 仍走段绑定；
    // 纯表现层只读数据，不进权威状态 / 哈希 / 快照（ADR 0002）。
    let bound = bind_opening_entities(&mut library, &opening.commands).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "opening entity bindings failed: error={}", error);
        panic!("lan_melee: reason=opening_entity_bindings_failed error={error}");
    });
    log::info!(target: "w3_client", "opening entity bindings assembled: bound={}", bound);

    // 与 `melee` 共用开局取景常量：对准己方主基地、朝地图内侧偏。
    let initial_zoom = OPENING_ZOOM;
    let initial_pan = OPENING_PAN;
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
        .with_fog_local_player(0)
        // `sloc` owner 投影席位 0 / 1 与联机 `<player-id>` 1 / 2 不重合；
        // 相机对准 owner=0 己方基地，迷雾 / HUD 的本地视角须同步对齐，
        // 否则己方主城与农民被判为「非己方且不在 VISIBLE 格」而不呈现。
        .with_initial_camera(initial_zoom, initial_pan)
        .run()
        .expect("lan_melee: reason=window_run_failed");
}
