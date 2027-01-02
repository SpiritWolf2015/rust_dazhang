//! 前置菜单状态机 CPU 回归（纯状态、零 GPU / 网络 / 权威状态）。

/// 源码级静态断言：房间 Map Revealed 选项确实接到表现层迷雾重算之后，
/// 不冒充真窗口运行时触达（与 `keybt_fnv_tests` 的 APP_SRC 同口径）。
const APP_SRC: &str = include_str!("../app.rs");

use super::map_identity::MapIdentity;
use super::state::*;
use crate::melee::Race;

fn room(host: &str) -> LanRoom {
    LanRoom {
        game_name: "Test Game".into(),
        map_name: "Echo Isles".into(),
        relay: format!("{host}:9000"),
        host: host.into(),
        players: 1,
        capacity: ROOM_SLOTS as u8,
        options: MapOptions {
            revealed: true,
            teams_together: true,
            ..MapOptions::default()
        },
    }
}

/// 主菜单 → 局域网 → 新建 → 房间 → Start Game，按 War3 交互序列产出配置。
#[test]
fn war3_navigation_from_main_menu_to_launch() {
    let mut state = MenuState::default();
    assert_eq!(state.screen, MenuScreen::Main);
    assert_eq!(state.apply(MenuAction::OpenLan), MenuOutcome::None);
    assert_eq!(state.screen, MenuScreen::Lan);
    assert_eq!(state.apply(MenuAction::CreateGame), MenuOutcome::None);
    assert_eq!(state.screen, MenuScreen::CreateGame);
    assert!(state.host);
    assert_eq!(state.apply(MenuAction::EnterRoom), MenuOutcome::None);
    assert_eq!(state.screen, MenuScreen::Room);
    assert!(state.can_start());
    // Start Game 先进入会话层倒计时 / 载入预检，不立即跳出菜单。
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    assert_eq!(state.countdown, COUNTDOWN_SECONDS);
    state.apply(MenuAction::MarkLoaded(0));
    state.apply(MenuAction::SetCountdown(0));
    let MenuOutcome::Launch(config) = state.apply(MenuAction::LaunchNow) else {
        panic!("countdown completion must produce a launch config");
    };
    assert_eq!(config.label, 1);
    assert_eq!(config.relay, DEFAULT_RELAY);
    assert_eq!(config.map_dir, DEFAULT_MAP_DIR);
    assert_eq!(config.local_race, Race::Human);
    assert!(!config.revealed_map);
}

/// 非房主（加入房间）不能点 Start Game，且带回房主广播的房间选项。
#[test]
fn join_room_syncs_options_and_blocks_start_game() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    assert_eq!(state.apply(MenuAction::SelectRoom(0)), MenuOutcome::None);
    assert_eq!(state.selected_room, Some(0));
    assert_eq!(state.apply(MenuAction::JoinRoom(0)), MenuOutcome::None);
    assert_eq!(state.screen, MenuScreen::Room);
    assert!(!state.host);
    assert_eq!(state.local_slot, 1);
    assert_eq!(state.settings.game_name, "Test Game");
    assert_eq!(state.settings.relay, "192.168.1.20:9000");
    assert!(state.settings.options.revealed);
    assert!(state.settings.options.teams_together);
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    assert!(!state.can_start());
}

/// 越界 / 不存在的房间索引不导航、不改设置。
#[test]
fn invalid_room_index_is_rejected() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    let before = state.clone();
    assert_eq!(state.apply(MenuAction::JoinRoom(7)), MenuOutcome::None);
    assert_eq!(state.apply(MenuAction::SelectRoom(7)), MenuOutcome::None);
    assert_eq!(state.screen, MenuScreen::Lan);
    assert_eq!(state.settings, before.settings);
    assert_eq!(state.selected_room, None);
}

/// 槽位设置（选族 / 颜色 / 队伍 / 血量 / 类型）逐项回写并投影到启动配置。
#[test]
fn room_slot_settings_reach_launch_config() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    state.apply(MenuAction::SetSlotRace(0, Race::NightElf));
    state.apply(MenuAction::SetSlotColor(0, PlayerColor::LightBlue));
    state.apply(MenuAction::SetSlotTeam(0, 9));
    state.apply(MenuAction::SetSlotHandicap(0, Handicap::Fifty));
    // 电脑槽 MUST 先带难度；选难度即确认 Computer 槽（不变量无中间态）。
    state.apply(MenuAction::SetSlotDifficulty(
        0,
        w3_core::AiDifficulty::Insane,
    ));
    state.apply(MenuAction::SetSlotKind(0, SlotKind::Computer));
    state.apply(MenuAction::SetRevealed(true));
    state.apply(MenuAction::SetTeamsTogether(true));
    assert_eq!(state.settings.slots[0].race, Race::NightElf);
    assert_eq!(state.settings.slots[0].color, PlayerColor::LightBlue);
    assert_eq!(state.settings.slots[0].team, 4);
    assert_eq!(state.settings.slots[0].handicap, Handicap::Fifty);
    assert_eq!(state.settings.slots[0].kind, SlotKind::Computer);
    // 本席槽位为 Computer 时不可开始（改坏验红元断言：去掉该守卫即失衡）。
    assert!(!state.can_start());
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    state.apply(MenuAction::SetSlotKind(0, SlotKind::Open));
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    state.apply(MenuAction::SetCountdown(0));
    let MenuOutcome::Launch(config) = state.apply(MenuAction::LaunchNow) else {
        panic!("reopened host slot must launch after countdown");
    };
    assert_eq!(config.local_race, Race::NightElf);
    assert_eq!(config.color, PlayerColor::LightBlue);
    assert_eq!(config.team, 4);
    assert_eq!(config.handicap.percent(), 50);
    assert!(config.revealed_map);
}

/// 越界槽位设置被忽略，不 panic、不改其它槽位。
#[test]
fn out_of_range_slot_actions_are_ignored() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    let before = state.settings.slots.clone();
    state.apply(MenuAction::SetSlotRace(99, Race::Orc));
    state.apply(MenuAction::SetSlotColor(99, PlayerColor::Brown));
    state.apply(MenuAction::SetSlotTeam(99, 3));
    state.apply(MenuAction::SetSlotHandicap(99, Handicap::Fifty));
    state.apply(MenuAction::SetSlotKind(99, SlotKind::Closed));
    assert_eq!(state.settings.slots, before);
}

/// 返回键按屏回退：房间 → 大厅 → 主菜单；刷新列表会清选中。
#[test]
fn back_navigation_and_room_refresh() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("host-a")]));
    state.apply(MenuAction::SelectRoom(0));
    state.apply(MenuAction::JoinRoom(0));
    assert_eq!(state.screen, MenuScreen::Room);
    state.apply(MenuAction::Back);
    assert_eq!(state.screen, MenuScreen::Lan);
    state.apply(MenuAction::SetRooms(vec![room("host-b"), room("host-a")]));
    assert_eq!(state.selected_room, None);
    state.apply(MenuAction::Back);
    assert_eq!(state.screen, MenuScreen::Main);
}

/// 退出动作与关闭窗口等价：只产出 Quit，不产出 Launch。
#[test]
fn quit_is_explicit() {
    let mut state = MenuState::default();
    assert_eq!(state.apply(MenuAction::Quit), MenuOutcome::Quit);
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
}

/// 房主 Start Game 广播到达加入方后，加入方按自己的会话配置进入同一对局。
#[test]
fn host_start_signal_launches_joined_client() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    state.apply(MenuAction::JoinRoom(0));
    state.apply(MenuAction::SetBind("192.168.1.30:0".into()));
    state.apply(MenuAction::SetSlotRace(1, Race::Undead));
    assert!(!state.host);
    let MenuOutcome::Launch(config) = state.apply(MenuAction::HostStarted) else {
        panic!("joined client must follow host start");
    };
    assert_eq!(config.label, 2);
    assert_eq!(config.relay, "192.168.1.20:9000");
    assert_eq!(config.bind, "192.168.1.30:0");
    assert_eq!(config.local_race, Race::Undead);
    assert!(config.revealed_map);
}

/// 房间权限：加入方只能改本席槽位，不能改房主槽位或槽位类型。
#[test]
fn joined_client_can_only_edit_its_own_slot() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    state.apply(MenuAction::JoinRoom(0));
    assert_eq!(state.local_slot, 1);
    state.apply(MenuAction::SetSlotRace(0, Race::Orc));
    state.apply(MenuAction::SetSlotKind(1, SlotKind::Computer));
    assert_eq!(state.settings.slots[0].race, Race::Human);
    assert_eq!(state.settings.slots[1].kind, SlotKind::Open);
    state.apply(MenuAction::SetSlotRace(1, Race::Undead));
    assert_eq!(state.settings.slots[1].race, Race::Undead);
    let before = state.settings.slots.clone();
    // 非房间屏（大厅）的槽位动作同样不生效。
    state.apply(MenuAction::Back);
    state.apply(MenuAction::SetSlotColor(1, PlayerColor::Pink));
    assert_eq!(state.settings.slots, before);
}

/// 房主不受远端 Start 信号驱动（只有自己的 Start Game 按钮能启动）。
#[test]
fn host_ignores_remote_start_signal() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    assert_eq!(state.apply(MenuAction::HostStarted), MenuOutcome::None);
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    state.apply(MenuAction::SetCountdown(0));
    // 房主只由自己的倒计时收齐裁决启动，不受远端信号驱动。
    assert_eq!(state.apply(MenuAction::HostStarted), MenuOutcome::None);
    assert!(matches!(
        state.apply(MenuAction::LaunchNow),
        MenuOutcome::Launch(_)
    ));
}

/// 房主权威房间快照同步：加入方槽位 / 选项 / 本席下标一次对齐，
/// `LaunchConfig` 从此取同一份权威槽位（按族开局两端同源的前提）。
#[test]
fn room_snapshot_syncs_authoritative_slots() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    state.apply(MenuAction::JoinRoom(0));
    let mut authoritative = RoomSlot::for_index(1);
    authoritative.race = Race::Orc;
    authoritative.handicap = Handicap::Fifty;
    state.apply(MenuAction::ApplyRoomSnapshot {
        slot: 1,
        game_name: "Host Game".into(),
        map_name: "Echo Isles".into(),
        relay: "192.168.1.20:9000".into(),
        options: MapOptions {
            revealed: true,
            teams_together: true,
            ..MapOptions::default()
        },
        slots: vec![RoomSlot::for_index(0), authoritative],
        session_id: 0x5eed,
        identity: MapIdentity {
            map_hash: 0x1111,
            defs_hash: 0x2222,
        },
    });
    assert_eq!(state.local_slot, 1);
    assert_eq!(state.settings.game_name, "Host Game");
    assert_eq!(state.settings.slots[1].race, Race::Orc);
    assert!(state.settings.options.revealed);
    let MenuOutcome::Launch(config) = state.apply(MenuAction::HostStarted) else {
        panic!("host start must launch joined client");
    };
    assert_eq!(config.local_race, Race::Orc);
    assert_eq!(config.handicap, Handicap::Fifty);
    assert!(config.revealed_map);
    // 会话票据 / 席位下标 / 完整权威槽位表随快照进入启动配置。
    assert_eq!(config.session_id, 0x5eed);
    assert_eq!(config.room_slot, 1);
    assert_eq!(config.slots, state.settings.slots);
    assert!(crate::melee::lan_launch::validate_launch_identity(&config).is_ok());
}

/// 房主裁决 / 远端广播的槽位写入权限不越界、不互相污染。
#[test]
fn host_and_remote_slot_writes_respect_roles() {
    let mut host = MenuState::default();
    host.apply(MenuAction::OpenLan);
    host.apply(MenuAction::CreateGame);
    host.apply(MenuAction::EnterRoom);
    let mut slot = RoomSlot::for_index(1);
    slot.race = Race::Undead;
    host.apply(MenuAction::ApplyHostSlot { index: 1, slot });
    assert_eq!(host.settings.slots[1].race, Race::Undead);
    host.apply(MenuAction::ApplyRemoteSlot {
        index: 1,
        slot: RoomSlot::for_index(1),
    });
    assert_eq!(
        host.settings.slots[1].race,
        Race::Undead,
        "host ignores remote slot"
    );
    let mut guest = MenuState::default();
    guest.apply(MenuAction::OpenLan);
    guest.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    guest.apply(MenuAction::JoinRoom(0));
    guest.apply(MenuAction::ApplyHostSlot { index: 1, slot });
    assert_eq!(
        guest.settings.slots[1].race,
        Race::Human,
        "guest ignores host-only slot"
    );
    guest.apply(MenuAction::ApplyRemoteSlot { index: 1, slot });
    assert_eq!(guest.settings.slots[1].race, Race::Undead);
}

/// 聊天记录追加 / 上限 / 提交后清草稿，且不进权威状态。
#[test]
fn chat_log_appends_caps_and_clears_draft() {
    let mut state = MenuState::default();
    state.apply(MenuAction::SetChatDraft("gl hf".into()));
    assert_eq!(state.chat_draft, "gl hf");
    state.apply(MenuAction::SendChat("gl hf".into()));
    assert!(state.chat_draft.is_empty());
    for index in 0..80 {
        state.apply(MenuAction::AppendChat(ChatLine {
            sender: "P1".into(),
            text: format!("line {index}"),
        }));
    }
    assert_eq!(state.chat_log.len(), 64);
    assert_eq!(state.chat_log[0].text, "line 16");
    assert_eq!(state.chat_log[63].text, "line 79");
}

/// 房主会话地址是可配置会话参数，默认地址不硬编码进权威状态。
#[test]
fn session_address_is_a_configurable_setting() {
    let mut state = MenuState::default();
    assert_eq!(state.settings.session, DEFAULT_SESSION);
    state.apply(MenuAction::SetSession("192.168.1.20:9132".into()));
    assert_eq!(state.settings.session, "192.168.1.20:9132");
}

/// 地图全亮接线：builder 存在，且 `observe_fog` 在 `observe()` 之后调用
/// `reveal_all()`（去掉任一段都会让断言失败，防止只做 UI 开关不接线）。
#[test]
fn revealed_map_option_is_wired_to_fog_recomputation() {
    assert!(APP_SRC.contains("pub fn with_revealed_map(mut self, revealed: bool)"));
    let observe = APP_SRC
        .split("fn observe_fog(")
        .nth(1)
        .expect("observe_fog must exist")
        .split("fn render_fog_visibility")
        .next()
        .expect("observe_fog body must end before render_fog_visibility");
    let observe_at = observe.find("grid.observe(").unwrap();
    let reveal_at = observe.find("grid.reveal_all();").unwrap();
    assert!(reveal_at > observe_at);
    assert!(observe.contains("if self.revealed_map"));
}

/// 经典档位 / 队伍 / 颜色枚举稳定，默认值不变（防退化）。
#[test]
fn classic_option_tables_are_stable() {
    assert_eq!(PlayerColor::ALL.len(), 12);
    assert_eq!(PlayerColor::default(), PlayerColor::Red);
    assert_eq!(Handicap::ALL.len(), 3);
    assert_eq!(Handicap::from_percent(75), Some(Handicap::SeventyFive));
    assert_eq!(Handicap::from_percent(60), None);
    assert_eq!(RoomSlot::for_index(1).color, PlayerColor::Blue);
    assert_eq!(RoomSlot::for_index(0).team, 1);
    assert_eq!(RoomSettings::default().slots.len(), ROOM_SLOTS);
}

/// 倒计时 / 载入预检确认门禁：只有收齐且倒计时归零的房主能 LaunchNow。
#[test]
fn countdown_and_loaded_slots_gate_launch() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    assert_eq!(state.countdown, COUNTDOWN_SECONDS);
    assert!(state.loaded_slots.is_empty());
    // 未收齐 / 倒计时未归零都不启动（漏掉任一守卫断言会失败）。
    assert!(!state.all_loaded(&[0, 1]));
    assert_eq!(state.apply(MenuAction::LaunchNow), MenuOutcome::None);
    state.apply(MenuAction::MarkLoaded(1));
    state.apply(MenuAction::MarkLoaded(0));
    state.apply(MenuAction::MarkLoaded(1));
    assert_eq!(state.loaded_slots, vec![0, 1]);
    assert!(state.all_loaded(&[0, 1]));
    assert_eq!(state.apply(MenuAction::LaunchNow), MenuOutcome::None);
    state.apply(MenuAction::SetCountdown(0));
    assert!(matches!(
        state.apply(MenuAction::LaunchNow),
        MenuOutcome::Launch(_)
    ));
    // 取消倒计时清空载入状态。
    state.apply(MenuAction::BeginCountdown(3));
    assert_eq!(state.countdown, 3);
    state.apply(MenuAction::CancelCountdown);
    assert_eq!(state.countdown, 0);
    assert!(state.loaded_slots.is_empty());
}

/// 非房主不得用 LaunchNow 启动；只有 HostStarted 让加入方跟随。
#[test]
fn guest_launch_requires_host_started() {
    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    state.apply(MenuAction::JoinRoom(0));
    state.apply(MenuAction::BeginCountdown(5));
    state.apply(MenuAction::SetCountdown(0));
    assert_eq!(state.apply(MenuAction::LaunchNow), MenuOutcome::None);
    assert!(matches!(
        state.apply(MenuAction::HostStarted),
        MenuOutcome::Launch(_)
    ));
}

/// Lock Teams 接线：加入方本席编辑被禁，房主编辑不受影响。
#[test]
fn lock_teams_restricts_guest_slot_edits() {
    let mut guest = MenuState::default();
    guest.apply(MenuAction::OpenLan);
    guest.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    guest.apply(MenuAction::JoinRoom(0));
    guest.apply(MenuAction::SetSlotRace(1, Race::Undead));
    assert_eq!(guest.settings.slots[1].race, Race::Undead);
    guest.apply(MenuAction::SetLockTeams(true));
    guest.apply(MenuAction::SetSlotRace(1, Race::Orc));
    assert_eq!(guest.settings.slots[1].race, Race::Undead);

    let mut host = MenuState::default();
    host.apply(MenuAction::OpenLan);
    host.apply(MenuAction::CreateGame);
    host.apply(MenuAction::EnterRoom);
    host.apply(MenuAction::SetLockTeams(true));
    host.apply(MenuAction::SetSlotRace(1, Race::Orc));
    assert_eq!(host.settings.slots[1].race, Race::Orc);
}

/// 权威导出摘要只由房主产生 / 由加入方同步，并投影进 LaunchConfig。
#[test]
fn remote_identity_syncs_to_guest_launch_config() {
    let identity = MapIdentity {
        map_hash: 0xaaaa,
        defs_hash: 0xbbbb,
    };
    let mut host = MenuState::default();
    host.apply(MenuAction::OpenLan);
    host.apply(MenuAction::CreateGame);
    host.expected_identity = identity;
    host.apply(MenuAction::ApplyRemoteIdentity(MapIdentity::default()));
    assert_eq!(host.expected_identity, identity);

    let mut guest = MenuState::default();
    guest.apply(MenuAction::OpenLan);
    guest.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    guest.apply(MenuAction::JoinRoom(0));
    guest.apply(MenuAction::ApplyRemoteIdentity(identity));
    assert_eq!(guest.expected_identity, identity);
    let MenuOutcome::Launch(config) = guest.apply(MenuAction::HostStarted) else {
        panic!("guest must launch on host started");
    };
    assert_eq!(config.expected_identity, identity);
}

/// 结构化房间选项档位稳定，默认值不变（防退化）。
#[test]
fn structured_option_enums_are_stable() {
    assert_eq!(ResourceLevel::from_code(1), Some(ResourceLevel::Low));
    assert_eq!(GameSpeed::from_code(9), None);
    assert_eq!(ObserverMode::default(), ObserverMode::None);
    let options = MapOptions::default();
    assert!(!options.revealed);
    assert!(!options.lock_teams);
    assert_eq!(options.starting_resources, ResourceLevel::Default);
    assert_eq!(options.game_speed, GameSpeed::Normal);
}

/// 电脑槽难度不变量：Computer 必有难度、非 Computer 必无难度。
#[test]
fn computer_slot_difficulty_invariant_is_guarded() {
    use w3_core::AiDifficulty;

    assert!(
        RoomSlot::validate_kind_difficulty(SlotKind::Computer, Some(AiDifficulty::Insane)).is_ok()
    );
    assert!(RoomSlot::validate_kind_difficulty(SlotKind::Open, None).is_ok());
    let missing = RoomSlot::validate_kind_difficulty(SlotKind::Computer, None).unwrap_err();
    assert!(
        missing.contains("reason=difficulty_required"),
        "error={missing}"
    );
    let forbidden =
        RoomSlot::validate_kind_difficulty(SlotKind::Closed, Some(AiDifficulty::Newbie))
            .unwrap_err();
    assert!(
        forbidden.contains("reason=difficulty_forbidden"),
        "error={forbidden}"
    );

    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    // 缺陷态：无难度直接切 Computer MUST 显式失败、不改槽位。
    state.apply(MenuAction::SetSlotKind(0, SlotKind::Computer));
    assert_eq!(state.settings.slots[0].kind, SlotKind::Open);
    assert_eq!(state.settings.slots[0].difficulty, None);
    // 选难度即确认 Computer 槽并带上难度；改档仍保持 Computer。
    state.apply(MenuAction::SetSlotDifficulty(0, AiDifficulty::Normal));
    assert_eq!(state.settings.slots[0].kind, SlotKind::Computer);
    assert_eq!(
        state.settings.slots[0].difficulty,
        Some(AiDifficulty::Normal)
    );
    state.apply(MenuAction::SetSlotDifficulty(0, AiDifficulty::Insane));
    assert_eq!(
        state.settings.slots[0].difficulty,
        Some(AiDifficulty::Insane)
    );
    // 切回非 Computer 时清掉难度，杜绝非法组合进入会话描述符。
    state.apply(MenuAction::SetSlotKind(0, SlotKind::Closed));
    assert_eq!(state.settings.slots[0].kind, SlotKind::Closed);
    assert_eq!(state.settings.slots[0].difficulty, None);
    // 加入方无权改槽位类型 / 难度（房主专属）。
    let mut guest = MenuState::default();
    guest.apply(MenuAction::OpenLan);
    guest.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    guest.apply(MenuAction::JoinRoom(0));
    guest.apply(MenuAction::SetSlotDifficulty(1, AiDifficulty::Insane));
    assert_eq!(guest.settings.slots[1].kind, SlotKind::Open);
    assert_eq!(guest.settings.slots[1].difficulty, None);
}

/// 裁判形态放宽 `can_start`：房主本席不必为 Open；非裁判判据不变。
#[test]
fn referee_mode_relaxes_can_start_only_for_host() {
    use w3_core::AiDifficulty;

    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    assert!(!state.local_is_referee());
    state.apply(MenuAction::SetSlotDifficulty(0, AiDifficulty::Insane));
    assert!(
        !state.can_start(),
        "reason=non_referee_computer_slot_blocks_start"
    );
    state.apply(MenuAction::SetObserverMode(ObserverMode::Referees));
    assert!(state.local_is_referee());
    assert!(
        state.can_start(),
        "reason=referee_seat_does_not_need_open_slot"
    );
    assert_eq!(state.apply(MenuAction::StartGame), MenuOutcome::None);
    assert_eq!(state.countdown, COUNTDOWN_SECONDS);
    // 非裁判形态回退后立刻恢复既有判据。
    state.apply(MenuAction::SetObserverMode(ObserverMode::None));
    assert!(!state.can_start());
    // 加入方即使同步到 Referees 也不得自行开始。
    let mut guest = MenuState::default();
    guest.apply(MenuAction::OpenLan);
    guest.apply(MenuAction::SetRooms(vec![room("192.168.1.20")]));
    guest.apply(MenuAction::JoinRoom(0));
    guest.apply(MenuAction::SetObserverMode(ObserverMode::Referees));
    assert!(!guest.local_is_referee());
    assert!(!guest.can_start());
}

/// 房间两电脑槽难度 / 观察者档折进 `LaunchConfig`，同档才取全对局难度。
#[test]
fn launch_config_folds_computer_difficulties_and_referee() {
    use w3_core::AiDifficulty;

    let mut state = MenuState::default();
    state.apply(MenuAction::OpenLan);
    state.apply(MenuAction::CreateGame);
    state.apply(MenuAction::EnterRoom);
    state.apply(MenuAction::SetSlotDifficulty(0, AiDifficulty::Insane));
    state.apply(MenuAction::SetSlotDifficulty(1, AiDifficulty::Insane));
    state.apply(MenuAction::SetCountdown(0));
    let MenuOutcome::Launch(same) = state.apply(MenuAction::LaunchNow) else {
        panic!("host must launch after countdown");
    };
    assert_eq!(same.computer_difficulties, [Some(AiDifficulty::Insane); 2]);
    assert_eq!(same.ai_difficulty, Some(AiDifficulty::Insane));
    assert!(!same.referee);
    assert_eq!(same.seed, crate::melee::lan_launch::SEED);
    // 两电脑不同档：不折成全对局难度档，避免伪造跨端同源冻结输入。
    state.apply(MenuAction::SetSlotDifficulty(1, AiDifficulty::Newbie));
    let MenuOutcome::Launch(mixed) = state.apply(MenuAction::LaunchNow) else {
        panic!("host must launch after countdown");
    };
    assert_eq!(
        mixed.computer_difficulties,
        [Some(AiDifficulty::Insane), Some(AiDifficulty::Newbie)]
    );
    assert_eq!(mixed.ai_difficulty, None);
    // 裁判档折进 `referee`，其余字段不受影响。
    state.apply(MenuAction::SetObserverMode(ObserverMode::Referees));
    let MenuOutcome::Launch(referee) = state.apply(MenuAction::LaunchNow) else {
        panic!("host must launch after countdown");
    };
    assert!(referee.referee);
    assert_eq!(referee.computer_difficulties, mixed.computer_difficulties);
    assert_eq!(referee.seed, same.seed);
}
