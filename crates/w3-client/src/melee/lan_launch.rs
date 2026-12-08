//! 局域网 Melee 联机对局的唯一装配入口（`p25` / S1 / `p26` D4 / 菜单入口）。
//!
//! `lan_melee` 例子把 CLI 参数折成 [`LaunchConfig`]，`war3_lan` 例子把菜单
//! 房间设置折成同一份配置，两者共用这里的装配链路，不复制握手 / 帧 0 /
//! 呈现接线。地址 / 导出目录 MUST 由配置提供，不硬编码回环（ADR 0004）；
//! `label` 只作非权威标签，本席由合法 v19 Melee Welcome 授予。两端
//! `ParsedMap` / 冻结定义 / seed MUST 同源，否则 Ready 摘要逐项显式失败。
//!
//! 启动次序（p26 / D4）：先在资产装配前发 Melee Hello 并等有效 Welcome
//! 绑定本席；装配完成后才由席位 1 提交帧 0。装配耗时因此不与 Relay 的
//! 独立启动期限竞争，墙钟仍只作失败上界、不驱动 30 Hz 累加器、不空补帧。
//!
//! 装配链路（同一 `ClientApp` 呈现管线、同一份 `RtsMatch`）：
//! - 权威对局：`inject_map_with_definitions` → `NetSessionDriver::with_definitions`，
//!   唯一推进点 `w3_net::apply_frame`；成功后 `confirm_applied` 提交游标。
//!   静态摆放由冻结登记段在创建时各端派生，装配层只为帧 0 保留开局实体
//!   与可玩预放，MUST NOT 再产出静态 `Spawn` 或本地静默注入（p26 / D1）。
//! - 席位 / 命令：`SeatPlan::from_map` 由两条合法 `sloc` 槽升序映射 1/2，
//!   菜单路径按房间权威槽位选族走 `LanOpening::from_melee_with_races`，
//!   CLI 夹具走 `LanOpening::from_melee`；`send_melee_hello` → Welcome
//!   绑定 → `ReadyClaim` + `verify_opening` → 仅席 1 `uplink_canonical`。
//! - 呈现：`with_local_seat` 从本席统一配置输入身份、迷雾 / 小地图 / HUD
//!   资源与命令卡、一次性开局镜头；派生实体按登记段 / 实际实体 ID 绑定
//!   真实模型键（P24 视口不退化）。复用 P24 视口 / 投影与既有 builder 链，
//!   MUST NOT 反写权威状态 / 状态哈希 / 快照（ADR 0002）。
//!
//! 导出数据留玩家本机、绝不入库（ADR 0001）；三版本号 19。
//! 真窗口 / 跨机 LAN / 打完整一局验收归人工，不标通过；push / CI 双平台
//! 门禁与归档归人工（`CODEBUDDY.md §4`）。

use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;

use crate::ClientApp;
use crate::faction::FactionSelection;
use crate::melee::command_card::CommandCatalog;
use crate::melee::lan_seats::SeatPlan;
use crate::melee::lan_setup::LanOpening;
use crate::menu::state::LaunchConfig;
use crate::net_driver::NetSessionDriver;
use crate::real_map::assemble_for_lan;
use crate::runtime_models::{
    DerivedPlacementSources, LAN_OPENING_SEAT_KEYS, RuntimeModelPlan, bind_opening_entities,
    faction_model_keys,
};
use w3_content::load_map;
use w3_net::ClientSession;
use w3_net::melee::{MeleeConfig, MeleeOpening, ReadyClaim, SEAT_ONE, SEAT_TWO};
use w3_net::transport::{Endpoint, Transport, UdpTransport};
use w3_render::{Model, ModelLibrary};

/// 固定种子；两端 MUST 使用同一值，与既有确定性基线一致。
const SEED: u64 = 0x5eed;
/// 呈现帧上限：不限帧数，由人工关闭窗口退出（表现层参数）。
const MAX_FRAMES: u32 = u32::MAX;
/// 缺输入等待上限（整数帧）；relay 按空输入补齐广播，客户端放宽到 60 帧。
const INPUT_TIMEOUT_FRAMES: u64 = 60;
/// 等待 Welcome 的有界轮询次数（整数 poll / tick，不驱动模拟、不补帧）。
const WELCOME_POLL_LIMIT: u64 = 256;
/// 每次握手轮询之间的固定间隔；与 Relay 每次 `poll()` / `tick()` 的 33 ms
/// 节拍对齐，只用于启动握手的传输层往返。`UdpTransport::recv` 是非阻塞的，
/// 无此间隔时 256 次 `poll()` 会在几毫秒内耗尽、Welcome 根本来不及回来。
const WELCOME_POLL_INTERVAL: Duration = Duration::from_millis(33);
/// 幂等重发 Hello 的轮询间隔次数（10 × 33 ms ≈ 330 ms），覆盖 UDP 丢包；
/// Relay 对同端点重复 Hello 返回同一席位并重发等同 Welcome，客户端
/// `MeleeSeatBinding::accept_welcome` 对等同 Welcome 不覆盖已绑定身份。
const WELCOME_HELLO_RESEND_POLLS: u64 = 10;

/// 资产装配前的启动握手：参数化 UDP 绑定 → Hello → 有效 Welcome 绑定本席。
///
/// 只读传输层整数 tick / poll，不加载地图 / 模型 / HUD 贴图；轮询之间按
/// 固定间隔等待传输层往返并按固定间隔幂等重发 Hello。无效 Welcome / 非真人
/// 席位 / 配置失配一律以英文 `key=value` 显式失败，墙钟只作失败上界，
/// MUST NOT 驱动 30 Hz 累加器、不改每帧 `step()` 次数、不按墙钟补帧 / 空补
/// （p26 / D4 / D5 / ADR 0002）。CLI 启动期限是 Relay 侧传输 / 会话参数，
/// 不进权威状态 / 哈希 / 快照。
fn bind_welcome(
    bind: &str,
    relay: SocketAddr,
    label: u8,
) -> (ClientSession<UdpTransport>, u8, MeleeConfig) {
    let transport = UdpTransport::bind(bind).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "udp bind failed: bind={} error={}", bind, error);
        panic!("lan_melee: reason=udp_bind_failed error={error}");
    });
    log::info!(target: "w3_client", "udp transport bound: local={:?} relay={}", transport.local(), relay);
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
    // 有界整数轮询，直到配置 Relay 的合法 Welcome 绑定本席；每次 poll 之间
    // 固定等待一个传输层往返间隔，避免非阻塞 recv 下的 busy-wait 瞬间耗尽
    // 256 次预算。等待只作用于启动握手，不推进模拟、不补帧。
    let mut polls = 0u64;
    let seat = loop {
        if let Some(seat) = session.melee().and_then(|binding| binding.seat()) {
            break seat;
        }
        std::thread::sleep(WELCOME_POLL_INTERVAL);
        if polls > 0 && polls % WELCOME_HELLO_RESEND_POLLS == 0 {
            // 等同重传幂等：重复 Hello 不新增席位、不覆盖已接受候选（D5）。
            session.send_melee_hello().unwrap_or_else(|error| {
                log::error!(target: "w3_client", "melee hello retransmit failed: error={}", error);
                panic!("lan_melee: reason=melee_hello_retransmit_failed error={error}");
            });
            log::info!(target: "w3_client", "melee hello retransmit: polls={} action=idempotent", polls);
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
    config.validate().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "welcome config invalid: error={}", error);
        panic!("lan_melee: reason=welcome_config_invalid error={error}");
    });
    if !config.is_human(seat) {
        log::error!(target: "w3_client", "welcome seat not human: seat={}", seat);
        panic!("lan_melee: reason=welcome_seat_not_human seat={seat}");
    }
    log::info!(
        target: "w3_client",
        "welcome bound seat: label={} seat={} human_count={} scope=identity_only",
        label,
        seat,
        config.human_count,
    );
    (session, seat, config)
}

/// 房间选族 → 装配层席位网格键；人族保留既有真网格键不变。
fn seat_model_keys(race: crate::melee::Race) -> &'static crate::runtime_models::FactionModelKeys {
    if race == crate::melee::Race::Human {
        &LAN_OPENING_SEAT_KEYS
    } else {
        faction_model_keys(race)
    }
}

/// 会话票据与席位绑定核对（纯函数，可 CPU 回归）。
///
/// 菜单路径带房主票据，本席房间槽位下标 MUST 与非权威 `label` 一致
/// （slot 0 → label 1、slot 1 → label 2），且权威槽位表必须完整；
/// CLI 开发夹具 `session_id == 0` 不适用该核对。核对失败以英文
/// `key=value` 明确返回，不静默降级；核对结果不进权威状态 / 哈希 / 快照。
pub fn validate_launch_identity(launch: &LaunchConfig) -> Result<(), String> {
    if launch.session_id == 0 {
        return Ok(());
    }
    let expected_label = launch.room_slot.saturating_add(1);
    if expected_label != launch.label {
        return Err(format!(
            "lan_launch: reason=room_slot_label_mismatch room_slot={} expected_label={expected_label} label={}",
            launch.room_slot, launch.label
        ));
    }
    if launch.slots.len() != crate::menu::ROOM_SLOTS {
        return Err(format!(
            "lan_launch: reason=room_slots_missing count={} expected={}",
            launch.slots.len(),
            crate::menu::ROOM_SLOTS
        ));
    }
    Ok(())
}

/// 按一份 [`LaunchConfig`] 装配并运行联机对局窗口（唯一生产入口）。
///
/// 房间设置里只有表现层可承接的部分在此生效：选族决定席位模型键、
/// Map Revealed 决定迷雾全亮；颜色 / 队伍 / 血量百分比是会话参数，当前
/// 权威结算不消费，MUST NOT 冒充已实现（ADR 0002）。
pub fn run_match(launch: &LaunchConfig) {
    // 菜单路径带房主会话票据；CLI 开发夹具（无票据）沿用默认人族开局键，
    // 两种入口 MUST NOT 混用于同一对局（帧 0 批派生口径不同）。
    let menu_path = launch.session_id != 0;
    validate_launch_identity(launch).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "launch identity rejected: error={}", error);
        panic!("lan_melee: reason=launch_identity_rejected error={error}");
    });
    let races = if launch.slots.len() == crate::menu::ROOM_SLOTS {
        [launch.slots[0].race, launch.slots[1].race]
    } else {
        [crate::melee::Race::Human; 2]
    };
    log::info!(
        target: "w3_client",
        "room session bound: session_id={:#x} room_slot={} label={} races={:?} scope=session_only",
        launch.session_id,
        launch.room_slot,
        launch.label,
        races,
    );
    let relay: SocketAddr = launch.relay.parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "relay address parse failed: error={}", error);
        panic!("lan_melee: reason=relay_address_invalid error={error}");
    });
    let map_dir = Path::new(&launch.map_dir);
    let defs_dir = Path::new(&launch.defs_dir);

    // 启动握手先于资产装配：参数化 UDP 绑定 → Hello → 有效 Welcome 本席。
    // 此段只读传输层整数 tick / poll，不加载地图 / 模型 / HUD 贴图。
    let (mut session, seat, config) = bind_welcome(&launch.bind, relay, launch.label);

    // 资产装配在 Welcome 之后才开始：地图 / 模型 / HUD 贴图与冻结定义同源。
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

    // 权威注入：FNV 冻结定义 + 组合内容身份 + 冻结静态摆放登记段，两端同源。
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
        "lan match assembled: label={} derived_placements={} static_spawn_commands={} content_hash={:#x}",
        launch.label,
        injection.definitions.static_placements().len(),
        injection.spawn_commands.len(),
        injection.content_hash,
    );

    // 命令卡目录由当前对局 FrozenDefinitions 派生，类别不足显式失败；
    // 菜单路径按本席选族补该族工人分类，CLI 夹具沿用默认人族补位。
    let catalog_result = if menu_path {
        CommandCatalog::for_lan_race(&injection.definitions, launch.local_race)
    } else {
        CommandCatalog::for_lan_opening(&injection.definitions)
    };
    let catalog = catalog_result.unwrap_or_else(|error| {
        log::error!(target: "w3_client", "command catalog assembly failed: error={}", error);
        panic!("lan_melee: reason=command_catalog_failed error={error}");
    });

    // 帧 0 冻结批：装配完成后只由席 1 上行；双真人无 SetAi，真人对 AI
    // 仅一条目标席 2。静态摆放不经帧流、无本地静默注入（p26 / D1）。
    // 菜单路径按房间权威槽位的两席选族派生，两端同源；CLI 夹具保持默认。
    let opening_result = if menu_path {
        LanOpening::from_melee_with_races(
            &injection,
            &parsed,
            &injection.definitions,
            config.ai_target(),
            0,
            &races,
        )
    } else {
        LanOpening::from_melee(
            &injection,
            &parsed,
            &injection.definitions,
            config.ai_target(),
            0,
        )
    };
    let opening = opening_result.unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee start assembly failed: error={}", error);
        panic!("lan_melee: reason=melee_start_assembly_failed error={error}");
    });
    let batch = opening.canonical_batch().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "canonical opening batch failed: error={}", error);
        panic!("lan_melee: reason=canonical_batch_failed error={error}");
    });
    log::info!(
        target: "w3_client",
        "melee opening batch ready: commands={} payload_bytes={} max_payload={} scope=single_packet",
        opening.commands.len(),
        batch.len(),
        w3_net::melee::MAX_OPENING_PAYLOAD,
    );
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

    // 创建接缝只收同一冻结输入：`injection.world` / `definitions` / `SEED` /
    // `content_hash`。静态摆放由 `RtsMatch::create_with_definitions` 按登记段
    // 派生，装配层不再产出第二份命令来源、不本地注入（p26 / D1）。
    let driver: NetSessionDriver<UdpTransport> = NetSessionDriver::with_definitions(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        injection.definitions.clone(),
        session,
    );
    // 派生段呈现投影：登记段索引 ↔ 内核实际生成的实体 ID（纯只读）。
    let derived = DerivedPlacementSources::new(
        &injection.definitions,
        &driver.sim().static_placement_state(),
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "derived placement sources failed: error={}", error);
        panic!("lan_melee: reason=derived_placement_sources_failed error={error}");
    });

    // 装配层表现只读绑定：派生实体先占 `1..=N`，帧 0 命令从 `N+1` 起按
    // 同一冻结批的稳定顺序登记；帧 0 应用后由 `ClientApp` 用实际实体复核。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    // 房间选族只驱动表现层模型键 / 命令卡计划：默认人族沿用既有
    // `peasant` / `town-hall` 真网格键，非人族切到该段代表键。开局命令的
    // `DefId` 仍由 `melee_start_commands` 的同一冻结口径给出，权威层按族
    // 派生开局单位尚未接线（如实边界，不冒充已实现）。
    let opponent_race = launch.local_race.opponent();
    let plan = RuntimeModelPlan::from_faction(FactionSelection::with_races(
        launch.local_race,
        opponent_race,
    ));
    plan.bind_seats(&mut library);
    // 席位由 Welcome 与槽映射给出，不再固定 owner=0；本席用房间选族，
    // 对手席用确定性对合映射。纯装配层只读绑定，不进权威状态 / 哈希。
    let local_keys = seat_model_keys(launch.local_race);
    let opponent_keys = seat_model_keys(opponent_race);
    let (keys_one, keys_two) = if seat == SEAT_ONE {
        (local_keys, opponent_keys)
    } else {
        (opponent_keys, local_keys)
    };
    library.bind_seat(SEAT_ONE, keys_one.unit, keys_one.building);
    library.bind_seat(SEAT_TWO, keys_two.unit, keys_two.building);
    let (bound, start_locations) = bind_opening_entities(
        &mut library,
        &opening.commands,
        &parsed.units,
        &real_map.entity_models,
        &derived,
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
        .with_movability(seat_plan.opening_movability(
            &opening.commands,
            &injection.definitions,
            seat,
            derived.entity_ids.len(),
        ))
        .with_start_locations(start_locations)
        .with_opening_binding_source(
            opening.commands.clone(),
            parsed.units.clone(),
            derived.clone(),
        )
        // 从 Welcome 本席统一配置输入身份 / 迷雾 / 小地图 / HUD 资源与
        // 命令卡 / 一次性开局镜头；重复 Welcome 不 rebase、不改镜头。
        .with_local_seat(seat, seat_plan.camera_pan(seat))
        // Map Revealed：只在表现层迷雾重算后强制全 VISIBLE，不进权威状态。
        .with_revealed_map(launch.revealed_map)
        .run()
        .expect("lan_melee: reason=window_run_failed");
}

#[cfg(test)]
#[path = "lan_launch_tests.rs"]
mod tests;
