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
//! 三档电脑 AI 难度由跨端同源的显式启动参数折进 [`LaunchConfig`]，只经
//! `w3_app::real_melee::inject_real_melee_with_difficulty` 注入冻结定义；
//! 菜单路径恒为 `None` 时完整委托旧注入器，内容身份逐字节不变，且后续
//! `frozen` / `content_hash` / 创建接缝全部取同一份 `Injection`。难度是冻结
//! 输入，不进权威运行态 / 状态哈希 / 快照，不改 `w3-net` 协议、不 bump
//! 三版本号（ADR 0002 / ADR 0004 / ADR 0005）。
//!
//! 导出数据留玩家本机、绝不入库（ADR 0001）；三版本号 19。
//! 真窗口 / 跨机 LAN / 打完整一局验收归人工，不标通过；push / CI 双平台
//! 门禁与归档归人工（`CODEBUDDY.md §4`）。

use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;

use crate::ClientApp;
use crate::faction::FactionSelection;
use crate::input::ResourceTargets;
use crate::melee::Race;
use crate::melee::classic_opening;
use crate::melee::command_card::CommandCatalog;
use crate::melee::random_race::resolve_random_races;
use crate::menu::map_identity::{compute_identity, verify_identity};
use crate::menu::state::{LaunchConfig, PlayerColor};
use crate::net_driver::NetSessionDriver;
use crate::real_map::{assemble_for_lan, load_paths};
use crate::runtime_models::{
    DerivedPlacementSources, LAN_OPENING_SEAT_KEYS, RuntimeModelPlan,
    bind_classic_opening_entities, faction_model_keys,
};
use w3_content::load_map;
use w3_core::{AiDifficulty, EntityId, Snapshot};
use w3_net::ClientSession;
use w3_net::melee::{MeleeConfig, MeleeOpening, OBSERVER_SEAT, ReadyClaim, SEAT_ONE, SEAT_TWO};
use w3_net::transport::{Endpoint, Transport, UdpTransport};
use w3_render::{Model, ModelLibrary, TeamPalette};

/// 固定种子；两端 MUST 使用同一值，与既有确定性基线一致。
///
/// 同时是随机种族装配前确定性解析的冻结输入，菜单 / CLI 两个入口共用。
pub const SEED: u64 = 0x5eed;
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
/// 三档 AI 难度的显式启动参数名；跨端同源、不放 gitignored 本机配置，
/// 避免两端内容身份因单机配置分叉（ADR 0001 / ADR 0004）。
pub const AI_DIFFICULTY_ENV: &str = "W3_AI_DIFFICULTY";
/// 裁判观战启动参数名（只在 CLI 夹具侧折进 `LaunchConfig::referee`）。
pub const REFEREE_ENV: &str = "W3_REFEREE";
/// 房间电脑槽位难度启动参数名（三档，与 `W3_AI_DIFFICULTY` 同口径）。
pub const COMPUTER_DIFFICULTY_ENV: &str = "W3_COMPUTER_DIFFICULTY";
/// 房间电脑槽位选族启动参数名（含 `random`，装配前冻结解析）。
pub const COMPUTER_RACE_ENV: &str = "W3_COMPUTER_RACE";

/// 把跨端同源的显式启动参数解析成三档 AI 难度（纯函数，可 CPU 回归）。
///
/// `None` 表示未注入，装配链路完整委托既有中性回落；`newbie` / `normal` /
/// `insane` 大小写不敏感精确映射，不做裁剪或前缀匹配。任何其它取值 MUST
/// 以英文 `key=value` 显式失败，不静默回落中性档；解析结果只作冻结输入，
/// 不进权威运行态 / 状态哈希 / 快照，不改 `w3-net` 协议、`MeleeConfig`
/// 与三版本号（ADR 0002 / ADR 0005）。
pub fn parse_launch_difficulty(value: Option<&str>) -> Result<Option<AiDifficulty>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let difficulty = match value.to_ascii_lowercase().as_str() {
        "newbie" => AiDifficulty::Newbie,
        "normal" => AiDifficulty::Normal,
        "insane" => AiDifficulty::Insane,
        _ => {
            return Err(format!(
                "reason=invalid_ai_difficulty value={value} expected=newbie|normal|insane"
            ));
        }
    };
    Ok(Some(difficulty))
}

/// 解析裁判观战启动开关（纯函数，可 CPU 回归）。
///
/// `None` / `0` 表示普通形态，`1` 表示裁判只读观战；其余取值 MUST
/// 以英文 `key=value` 显式失败，不静默回落普通形态。
pub fn parse_referee_flag(value: Option<&str>) -> Result<bool, String> {
    match value {
        None => Ok(false),
        Some("0") => Ok(false),
        Some("1") => Ok(true),
        Some(other) => Err(format!(
            "reason=invalid_referee_flag value={other} expected=0|1"
        )),
    }
}

/// 解析房间电脑槽位选族（纯函数，可 CPU 回归）。
///
/// `None` 表示未注入；`random` 只作会话参数，装配前经
/// [`resolve_random_races`] 解析成四族。其余取值 MUST 以英文
/// `key=value` 显式失败，不静默回落人族。
pub fn parse_computer_race(value: Option<&str>) -> Result<Option<Race>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let race = match value.to_ascii_lowercase().as_str() {
        "human" => Race::Human,
        "orc" => Race::Orc,
        "undead" => Race::Undead,
        "nightelf" => Race::NightElf,
        "random" => Race::Random,
        _ => {
            return Err(format!(
                "reason=invalid_computer_race value={value} expected=human|orc|undead|nightelf|random"
            ));
        }
    };
    Ok(Some(race))
}

/// 由只读开局快照与本席镜头焦点派生本席最近金矿（表现层只读接缝）。
///
/// 镜头焦点是表现层 `f32`，经既有冻结边界 [`w3_app::freeze_f64`] 转成整数
/// 坐标后只用于**选择已有实体编号**，不构造权威坐标、不进状态哈希 / 快照
/// （ADR 0004 / R3.3）。平局按稳定 `EntityId` 序，确保两端逐字节一致。
pub fn local_mine_for_seat(snapshot: &Snapshot, seat: u8, focus: [f32; 2]) -> EntityId {
    let fx = w3_app::freeze_f64(f64::from(focus[0])).map_or(0, |v| v.raw());
    let fy = w3_app::freeze_f64(f64::from(focus[1])).map_or(0, |v| v.raw());
    let distance = |x: i64, y: i64, tx: i64, ty: i64| {
        x.saturating_sub(tx)
            .saturating_abs()
            .saturating_add(y.saturating_sub(ty).saturating_abs())
    };
    // 本席主城：己方存活实体中离焦点最近者。
    let hall = snapshot
        .positions
        .iter()
        .filter(|position| position.alive && position.owner == seat)
        .min_by_key(|position| (distance(position.x, position.y, fx, fy), position.entity));
    let Some(hall) = hall else {
        return EntityId::NONE;
    };
    let targets = ResourceTargets::from_snapshot(snapshot);
    let mine = targets
        .mines
        .iter()
        .filter_map(|&id| {
            snapshot
                .positions
                .iter()
                .find(|position| position.entity == id && position.alive)
        })
        .min_by_key(|position| {
            (
                distance(position.x, position.y, hall.x, hall.y),
                position.entity,
            )
        });
    mine.and_then(|position| EntityId::new(position.entity))
        .unwrap_or(EntityId::NONE)
}

/// 由只读开局快照绑定本席采集目标与右键资源点集合（表现层只读接缝）。
fn bind_resource_targets(
    driver: &NetSessionDriver<UdpTransport>,
    seat: u8,
    focus: [f32; 2],
    referee: bool,
) -> (EntityId, ResourceTargets) {
    let opening_snapshot = driver.sim().capture_snapshot();
    let resource_targets = ResourceTargets::from_snapshot(&opening_snapshot);
    let local_mine = if referee {
        EntityId::NONE
    } else {
        local_mine_for_seat(&opening_snapshot, seat, focus)
    };
    log::info!(
        target: "w3_client",
        "resource targets bound: seat={} mines={} trees={} local_mine={} scope=presentation_only",
        seat,
        resource_targets.mines.len(),
        resource_targets.trees.len(),
        local_mine.value(),
    );
    (local_mine, resource_targets)
}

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
    let observer = config.human_count == 0 && config.is_observer(seat);
    if !config.is_human(seat) && !observer {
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
    // 裁判观战席不占权威槽位，票据 / label 一致性核对不适用，
    // 但权威槽位表完整性仍逐项校验（显式豁免，不静默放宽其它形态）。
    if !launch.referee && expected_label != launch.label {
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

/// 由权威房间槽位派生的装配期冻结 / 表现参数（纯函数结果，可 CPU 回归）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomAssembly {
    /// 席位序选族（帧 0 按族 `DefId` 派生）。
    pub races: [crate::melee::Race; 2],
    /// 席位序 handicap 百分比（帧 0 `Spawn` 权威血量初值）。
    pub handicaps: [u8; 2],
    /// 席位序队伍编号（定义层常量段，0 = 独立阵营）。
    pub teams: [u8; 2],
    /// 房间颜色覆盖（表现层，默认恒等）。
    pub palette: TeamPalette,
}

/// 经典 12 色枚举序 → `TEAM_COLORS` 索引（两者同序）。
fn color_index(color: PlayerColor) -> u8 {
    PlayerColor::ALL
        .iter()
        .position(|candidate| *candidate == color)
        .unwrap_or(0) as u8
}

/// 从一份 [`LaunchConfig`] 派生装配期参数；菜单路径取权威槽位，
/// CLI 开发夹具保持默认人族 / 100% / 独立阵营 / 恒等调色板逐字节不变。
pub fn room_assembly(launch: &LaunchConfig, menu_path: bool) -> Result<RoomAssembly, String> {
    if !menu_path {
        return Ok(RoomAssembly {
            races: [crate::melee::Race::Human; 2],
            handicaps: [100, 100],
            teams: [0, 0],
            palette: TeamPalette::default(),
        });
    }
    if launch.slots.len() != crate::menu::ROOM_SLOTS {
        return Err(format!(
            "lan_launch: reason=room_slots_missing count={} expected={}",
            launch.slots.len(),
            crate::menu::ROOM_SLOTS
        ));
    }
    let palette = TeamPalette::default()
        .with_owner(SEAT_ONE, color_index(launch.slots[0].color))
        .and_then(|palette| palette.with_owner(SEAT_TWO, color_index(launch.slots[1].color)))?;
    // 随机种族在装配前按冻结 seed + 席位号解析：各端同源、不进每帧状态哈希。
    let races = resolve_random_races(
        launch.seed,
        [SEAT_ONE, SEAT_TWO],
        [launch.slots[0].race, launch.slots[1].race],
    );
    Ok(RoomAssembly {
        races,
        handicaps: [
            launch.slots[0].handicap.percent(),
            launch.slots[1].handicap.percent(),
        ],
        teams: [launch.slots[0].team.min(4), launch.slots[1].team.min(4)],
        palette,
    })
}

/// 装配前同源校验：房主权威摘要 MUST 与本机导出数据逐项一致，不一致在
/// 握手 / 帧 0 之前显式失败；CLI 开发夹具（空摘要）豁免。
fn verify_export_identity(launch: &LaunchConfig, map_dir: &Path, defs_dir: &Path) {
    if launch.expected_identity.is_empty() {
        return;
    }
    let actual = compute_identity(map_dir, defs_dir).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "export identity compute failed: error={}", error);
        panic!("lan_melee: reason=export_identity_failed error={error}");
    });
    verify_identity(&launch.expected_identity, &actual).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "export identity mismatch: error={}", error);
        panic!("lan_melee: reason=export_identity_mismatch error={error}");
    });
}

/// 按一份 [`LaunchConfig`] 装配并运行联机对局窗口（唯一生产入口）。
///
/// 房间权威槽位在此逐项接线：选族决定席位模型键与帧 0 按族 `DefId`、
/// Map Revealed 决定迷雾全亮、颜色覆盖表现层队伍色、handicap 缩放帧 0
/// 开局实体权威血量、team 冻结进定义层常量段供胜负 / 索敌只读消费
/// （经 `defs_hash` / Ready 摘要同源核对，不新增权威运行态字段、不 bump
/// 三版本号）。装配前还核对房主权威导出身份摘要。
/// [`LaunchConfig::ai_difficulty`] 只作跨端同源的显式启动冻结输入，经
/// `inject_real_melee_with_difficulty` 进同一份 `Injection`；菜单路径缺省
/// `None` 时中性回落逐字节不变。起始资源 / 游戏速度两档仍为未接线会话
/// 参数，UI 显式禁用；观察者档位已接线到裁判观战只读形态。
/// 跨机 LAN / 完整一局 / 真窗口人工验收未做，不冒充已通过（ADR 0002）。
/// 裁判观战形态（零真人双 AI）下本席为 `OBSERVER_SEAT`，不调用
/// `with_local_seat`、不提交对局输入，只经同一帧流只读消费视图与事件；
/// 帧 0 开局批由观战客户端经 `ReadyClaim::observer_ready` 上行，
/// MUST NOT 夹带任何 AI 决策命令（R12.7 / ADR 0005 §4）。
pub fn run_match(launch: &LaunchConfig) {
    // 菜单路径带房主会话票据；裁判观战夹具同样取权威槽位参数，
    // 两种入口共用经典布局，选族来源不同；relay 仍校验完整开局批。
    let menu_path = launch.session_id != 0 || launch.referee;
    validate_launch_identity(launch).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "launch identity rejected: error={}", error);
        panic!("lan_melee: reason=launch_identity_rejected error={error}");
    });
    let assembly = room_assembly(launch, menu_path).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "room assembly failed: error={}", error);
        panic!("lan_melee: reason=room_assembly_failed error={error}");
    });
    log::info!(
        target: "w3_client",
        "room session bound: session_id={:#x} room_slot={} label={} races={:?} handicaps={:?} teams={:?} scope=session_only",
        launch.session_id,
        launch.room_slot,
        launch.label,
        assembly.races,
        assembly.handicaps,
        assembly.teams,
    );
    let relay: SocketAddr = launch.relay.parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "relay address parse failed: error={}", error);
        panic!("lan_melee: reason=relay_address_invalid error={error}");
    });
    let map_dir = Path::new(&launch.map_dir);
    let defs_dir = Path::new(&launch.defs_dir);
    verify_export_identity(launch, map_dir, defs_dir);

    // 启动握手先于资产装配：参数化 UDP 绑定 → Hello → 有效 Welcome 本席。
    // 此段只读传输层整数 tick / poll，不加载地图 / 模型 / HUD 贴图。
    let (mut session, seat, config) = bind_welcome(&launch.bind, relay, launch.label);
    // 观战身份只由合法 Welcome 描述符授予；启动参数只是夹具侧接线标志。
    let referee = launch.referee || (config.human_count == 0 && config.is_observer(seat));
    if referee {
        if config.human_count != 0 || !config.is_observer(seat) || seat != OBSERVER_SEAT {
            log::error!(
                target: "w3_client",
                "referee observer rejected: seat={} human_count={} reason=invalid_observer_binding",
                seat,
                config.human_count,
            );
            panic!("lan_melee: reason=referee_observer_invalid seat={seat}");
        }
        log::info!(
            target: "w3_client",
            "referee observer bound: seat={} human_count={} scope=read_only",
            seat,
            config.human_count,
        );
    }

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
    // 三档 AI 难度只在这里作为可选冻结输入注入；`None` 时 `w3-app` 完整
    // 委托 `inject_real_melee`，`defs_hash` / `content_hash` 逐字节不变。
    log::info!(
        target: "w3_client",
        "ai difficulty injection: difficulty={:?} scope=frozen_definitions_only",
        launch.ai_difficulty,
    );
    let injection = w3_app::real_melee::inject_real_melee_with_difficulty(
        &parsed,
        defs_dir,
        assembly.teams,
        launch.ai_difficulty,
    )
    .unwrap_or_else(|error| panic!("lan_melee: reason=real_melee_injection_failed error={error}"));
    let frozen = &injection.definitions;
    let params = w3_content::melee_opening::load(defs_dir).unwrap_or_else(|error| {
        panic!("lan_melee: reason=opening_parameters_failed error={error}")
    });
    let classic = classic_opening::assemble(
        &parsed,
        &injection,
        &params,
        assembly.races,
        assembly.handicaps,
        &config.ai_targets(),
    )
    .unwrap_or_else(|error| panic!("lan_melee: reason=melee_start_assembly_failed error={error}"));
    let opening = &classic.batch;
    let (command_truth, catalog) = build_truth_command_catalog(defs_dir, frozen);

    submit_opening_and_ready(
        &mut session,
        seat,
        referee,
        &config,
        frozen,
        injection.content_hash,
        opening,
    );
    log::info!(
        target: "w3_client",
        "melee opening commands assembled: total={} real_placements={} seat={}",
        opening.commands.len(),
        injection.spawn_commands.len(),
        seat,
    );

    // 创建接缝只收同一冻结输入：`injection.world` / `definitions` / `SEED` /
    // `content_hash`，随后取登记段 ↔ 实际实体 ID 的只读派生投影。
    // 实体构造放在本函数之后的辅助段，保持「开局装配 → 席 1 上行帧 0 →
    // 创建接缝 → 派生投影」的源码文本次序（p26 / D1）。
    let (driver, derived) = create_driver_with_derived(
        SEED,
        injection.content_hash,
        injection.world.clone(),
        frozen,
        session,
    );
    // 数据驱动真实 glTF 目录：DefId → unitUI.yaml file → 本机 glTF，
    // 供运行期新完工建筑 / 英雄 / 单位懒烘焙，不落合成段代表键。
    let (runtime_catalog, paths) = load_runtime_catalog(&parsed);

    // 装配层表现只读绑定：派生实体先占 `1..=N`，帧 0 命令从 `N+1` 起按
    // 同一冻结批的稳定顺序登记；帧 0 应用后由 `ClientApp` 用实际实体复核。
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    let [race_one, race_two] = assembly.races;
    RuntimeModelPlan::from_faction(FactionSelection::with_races(race_one, race_two))
        .bind_seats(&mut library);
    bind_seat_models(&mut library, race_one, race_two);
    let start_locations = bind_classic_opening_entities_with_logging(
        &mut library,
        &classic,
        &parsed,
        &real_map,
        &derived,
    );

    // 裁判席 0 不是权威席，镜头焦点取席 1 的只读开局布阵，不绑定本席。
    let focus = if referee {
        classic.focus(SEAT_ONE)
    } else {
        classic.focus(seat)
    };
    // 只读资源点绑定：本席最近金矿供 `G` 键采集，金矿 / 树木集合供右键拾取。
    let (local_mine, resource_targets) = bind_resource_targets(&driver, seat, focus, referee);
    let mut app = ClientApp::new(driver, real_map.terrain, library, MAX_FRAMES)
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
        .with_runtime_model_catalog(
            runtime_catalog,
            paths.models_dir.clone(),
            real_map.texture_builder,
        )
        // CJK 字体目录与 FDF 布局目录由 gitignored 本机配置提供；缺项显式报错。
        .with_cjk_font_dir(paths.fonts_dir)
        .with_fdf_dir(paths.fdf_dir)
        .with_command_catalog(catalog)
        .with_command_icon_sources(
            &command_truth,
            paths
                .ui_texture_dir
                .as_ref()
                .and_then(|dir| dir.parent())
                .unwrap_or(std::path::Path::new("local_data/textures")),
        )
        .with_local_icon_fallbacks(
            paths
                .ui_texture_dir
                .as_ref()
                .and_then(|dir| dir.parent())
                .unwrap_or(std::path::Path::new("local_data/textures")),
        )
        .with_unit_info_dir(paths.slk_dir.as_deref())
        .with_local_mine(local_mine)
        .with_resource_targets(resource_targets)
        .with_start_locations(start_locations)
        .with_classic_binding_source(classic, parsed.units.clone(), derived)
        // Map Revealed 与裁判观战：只在表现层迷雾重算后强制全 VISIBLE，
        // 不进权威状态；裁判只读形态不调用 `with_local_seat`。
        .with_revealed_map(launch.revealed_map || referee)
        // 房间颜色：只覆盖 Scene 实例队伍色与 HUD 只读派生，默认恒等。
        .with_team_palette(assembly.palette);
    if !referee {
        app = app.with_local_seat(seat, Some(focus));
    }
    app.with_read_only_view(referee)
        .run()
        .expect("lan_melee: reason=window_run_failed");
}

/// 由本机导出真值装配命令卡目录（D3 / R13.1 / ADR 0004）。
///
/// 失败显式报错，不静默回落编译期 `1xx–4xx` 常量表。
fn build_truth_command_catalog(
    defs_dir: &Path,
    frozen: &w3_core::FrozenDefinitions,
) -> (w3_content::CommandCardTruth, CommandCatalog) {
    let truth = w3_app::real_melee::load_command_card_truth(defs_dir).unwrap_or_else(|error| {
        panic!("lan_melee: reason=command_card_truth_failed error={error}")
    });
    let costs = crate::melee::truth_command_card::load_production_costs(defs_dir);
    let catalog = CommandCatalog::from_truth(frozen, &truth, &costs)
        .unwrap_or_else(|error| panic!("lan_melee: reason=command_catalog_failed error={error}"));
    log::info!(
        target: "w3_client",
        "command card truth loaded: producers={} workers={} icons={} scope=presentation_only",
        truth.producer_trains.len(),
        truth.worker_builds.len(),
        truth.icon_paths.len(),
    );
    (truth, catalog)
}

/// 按房间选族绑定两席表现层模型键（纯表现层，不触碰权威开局命令）。
fn bind_seat_models(library: &mut w3_render::ModelLibrary, race_one: Race, race_two: Race) {
    let one = seat_model_keys(race_one);
    let two = seat_model_keys(race_two);
    library.bind_seat(SEAT_ONE, one.unit, one.building);
    library.bind_seat(SEAT_TWO, two.unit, two.building);
}

/// 开局实体与只读模型的表现层绑定（纯表现层，不触碰权威开局命令）。
fn bind_classic_opening_entities_with_logging(
    library: &mut w3_render::ModelLibrary,
    classic: &crate::melee::classic_opening::ClassicOpening,
    parsed: &w3_content::ParsedMap,
    real_map: &crate::real_map::RealMap,
    derived: &crate::runtime_models::DerivedPlacementSources,
) -> std::collections::BTreeSet<u64> {
    let (bound, start_locations) = bind_classic_opening_entities(
        library,
        classic,
        &parsed.units,
        &real_map.entity_models,
        derived,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "opening entity bindings failed: error={}", error);
        panic!("lan_melee: reason=opening_entity_bindings_failed error={error}");
    });
    log::info!(target: "w3_client", "opening entity bindings assembled: bound={}", bound);
    start_locations
}

/// Ready 摘要核对与 `ReadyClaim` 上行（唯一合法握手路径，p26 / D4）。
/// 帧 0 批仍由装配入口按 `if seat == SEAT_ONE` 单独上行，不在这里重复；
/// 裁判观战形态改由 `ReadyClaim::observer_ready` 给出零真人观战就绪。
fn submit_ready_claim(
    session: &mut ClientSession<UdpTransport>,
    seat: u8,
    melee_opening: MeleeOpening,
    referee: bool,
) {
    session
        .verify_opening(&melee_opening)
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "opening verification failed: error={}", error);
            panic!("lan_melee: reason=verify_opening_failed error={error}");
        });
    let claim = if referee {
        ReadyClaim::observer_ready(melee_opening)
    } else {
        ReadyClaim::new(seat, melee_opening)
    }
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ready claim failed: error={}", error);
        panic!("lan_melee: reason=ready_claim_failed error={error}");
    });
    session.send_ready(&claim).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ready send failed: error={}", error);
        panic!("lan_melee: reason=send_ready_failed error={error}");
    });
}

/// 开局批 canonical 化、Ready 摘要核对与帧 0 上行（唯一合法开局握手段）。
///
/// 席位 1 与零真人观战席分别上行同一份帧 0 批次；观战 `ReadyClaim` 只表达
/// 只读观战就绪，AI 决策仍由各端 `run_ai` 重算，MUST NOT 写入 CommandBatch
/// （R12.7 / ADR 0005 §4）。本段只操作传输层会话，不触碰权威状态。
fn submit_opening_and_ready(
    mut session: &mut ClientSession<UdpTransport>,
    seat: u8,
    referee: bool,
    config: &MeleeConfig,
    frozen: &w3_core::FrozenDefinitions,
    content_hash: u64,
    opening: &crate::melee::lan_setup::LanOpening,
) {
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
        frozen.content_hash(),
        content_hash,
        SEED,
        config.clone(),
        batch,
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "melee opening failed: error={}", error);
        panic!("lan_melee: reason=melee_opening_failed error={error}");
    });
    submit_ready_claim(session, seat, melee_opening, referee);
    if seat == SEAT_ONE {
        opening
            .uplink_canonical(&mut session)
            .unwrap_or_else(|error| {
                log::error!(target: "w3_client", "opening uplink failed: error={}", error);
                panic!("lan_melee: reason=opening_uplink_failed error={error}");
            });
    } else if referee {
        // 零真人形态：观战客户端上行同一份帧 0 批（确认的开局控制），
        // AI 决策仍由各端 `run_ai` 重算，MUST NOT 写入 CommandBatch。
        opening
            .uplink_canonical(&mut session)
            .unwrap_or_else(|error| {
                log::error!(target: "w3_client", "observer opening uplink failed: error={}", error);
                panic!("lan_melee: reason=observer_opening_uplink_failed error={error}");
            });
    }
}

/// 权威创建接缝与派生呈现投影（唯一 `NetSessionDriver` 构造点，p26 / D1）。
///
/// 只接收同一冻结输入：`seed` / `content_hash` / `world` / `definitions` /
/// `session`。静态摆放由 `RtsMatch::create_with_definitions` 按登记段派生，
/// 装配层不产出第二份命令来源、不本地注入；派生段索引与内核实际实体 ID
/// 的映射纯只读，不触碰权威状态。
fn create_driver_with_derived(
    seed: u64,
    content_hash: u64,
    world: w3_core::StaticWorld,
    frozen: &w3_core::FrozenDefinitions,
    session: ClientSession<UdpTransport>,
) -> (NetSessionDriver<UdpTransport>, DerivedPlacementSources) {
    let driver: NetSessionDriver<UdpTransport> =
        NetSessionDriver::with_definitions(seed, content_hash, world, frozen.clone(), session);
    let derived = DerivedPlacementSources::new(frozen, &driver.sim().static_placement_state())
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "derived placement sources failed: error={}", error);
            panic!("lan_melee: reason=derived_placement_sources_failed error={error}");
        });
    (driver, derived)
}

/// 读取本机 config.toml 并构造数据驱动运行时模型目录（纯表现层只读）。
fn load_runtime_catalog(
    parsed: &w3_content::ParsedMap,
) -> (
    crate::runtime_model_catalog::RuntimeModelCatalog,
    crate::real_map::RealMapPaths,
) {
    let paths = load_paths(Path::new("config.toml")).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "runtime model config failed: error={}", error);
        panic!("lan_melee: reason=runtime_model_config_failed error={error}");
    });
    let catalog = crate::runtime_model_catalog::RuntimeModelCatalog::load(
        paths
            .models_dir
            .as_deref()
            .unwrap_or(Path::new("local_data/models")),
        paths
            .slk_dir
            .as_deref()
            .unwrap_or(Path::new("local_data/tables")),
        paths.tileset_dir.as_deref(),
        parsed.heightfield.main_tileset_name.as_deref(),
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "runtime model catalog failed: error={}", error);
        panic!("lan_melee: reason=runtime_model_catalog_failed error={error}");
    });
    (catalog, paths)
}

#[cfg(test)]
#[path = "lan_launch_tests.rs"]
mod tests;
