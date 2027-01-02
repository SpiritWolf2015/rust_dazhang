//! War3 风格前置菜单状态机（主菜单 → 局域网大厅 → 新建 / 加入 → 房间）。
//!
//! 纯 CPU 表现层状态：不持有 `RtsMatch`、不发送 lockstep 命令、不引用 GPU
//! 或网络句柄，因此结构上无法反写权威状态（ADR 0002 §5）。房间槽位的
//! 选族 / 颜色 / 队伍 / 血量百分比与地图选项都是会话参数，只在装配期
//! 由联机入口冻结进同源的帧 0 批 / 定义层常量段 / 表现层只读配置；
//! 本模块自身 MUST NOT 进 FNV-1a 状态哈希或快照。

use crate::melee::Race;
use crate::menu::map_identity::MapIdentity;
use w3_core::AiDifficulty;

/// 房间槽位数：1.0 联机 Melee 的 Relay 只接纳 1 或 2 名真人，故经典
/// 多槽房间收敛为两席，不冒充支持更多真人席位。
pub const ROOM_SLOTS: usize = 2;
/// 默认本机绑定地址（端口 0 由系统分配）；菜单里可改。
pub const DEFAULT_BIND: &str = "0.0.0.0:0";
/// 默认 Relay 地址（房主在本机启动显式 Melee Relay 时的回环地址）。
pub const DEFAULT_RELAY: &str = "127.0.0.1:9000";
/// 默认房间 TCP 会话监听地址（跨机时房主在菜单里填本机 LAN 地址）。
pub const DEFAULT_SESSION: &str = "127.0.0.1:9132";
/// 开局倒计时长（秒，会话层表现参数；墙钟只驱动房间握手，不驱动模拟）。
pub const COUNTDOWN_SECONDS: u8 = 5;
/// 默认玩家名（纯展示，不进权威状态）。
pub const DEFAULT_PLAYER_NAME: &str = "Player";
/// 默认房间名。
pub const DEFAULT_GAME_NAME: &str = "Local Game";
/// 本机导出数据目录（gitignored，ADR 0001）；菜单里可改。
pub const DEFAULT_MAP_DIR: &str = "local_data/maps/echoisles";
pub const DEFAULT_DEFS_DIR: &str = "local_data/tables";
pub const DEFAULT_MAP_NAME: &str = "Echo Isles";

/// 经典 12 色（纯展示参数，不进权威状态）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayerColor {
    #[default]
    Red,
    Blue,
    Teal,
    Purple,
    Yellow,
    Orange,
    Green,
    Pink,
    Gray,
    LightBlue,
    DarkGreen,
    Brown,
}

impl PlayerColor {
    /// 全部候选，供 egui 下拉按稳定序枚举。
    pub const ALL: [Self; 12] = [
        Self::Red,
        Self::Blue,
        Self::Teal,
        Self::Purple,
        Self::Yellow,
        Self::Orange,
        Self::Green,
        Self::Pink,
        Self::Gray,
        Self::LightBlue,
        Self::DarkGreen,
        Self::Brown,
    ];

    /// ASCII 标签（不进日志、权威状态或哈希）。
    pub const fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Blue => "Blue",
            Self::Teal => "Teal",
            Self::Purple => "Purple",
            Self::Yellow => "Yellow",
            Self::Orange => "Orange",
            Self::Green => "Green",
            Self::Pink => "Pink",
            Self::Gray => "Gray",
            Self::LightBlue => "Light Blue",
            Self::DarkGreen => "Dark Green",
            Self::Brown => "Brown",
        }
    }
}

/// 血量百分比（经典 handicap 档位），纯会话参数。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Handicap {
    #[default]
    Full,
    SeventyFive,
    Fifty,
}

impl Handicap {
    pub const ALL: [Self; 3] = [Self::Full, Self::SeventyFive, Self::Fifty];

    pub const fn percent(self) -> u8 {
        match self {
            Self::Full => 100,
            Self::SeventyFive => 75,
            Self::Fifty => 50,
        }
    }

    pub const fn from_percent(percent: u8) -> Option<Self> {
        match percent {
            100 => Some(Self::Full),
            75 => Some(Self::SeventyFive),
            50 => Some(Self::Fifty),
            _ => None,
        }
    }
}

/// 房主对槽位的开关（经典 Open / Closed / Computer）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlotKind {
    #[default]
    Open,
    Closed,
    Computer,
}

/// 单个房间槽位的设置。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomSlot {
    pub race: Race,
    pub color: PlayerColor,
    /// 0 表示无队伍；1..=4 为经典队伍编号。
    pub team: u8,
    pub handicap: Handicap,
    pub kind: SlotKind,
    /// 电脑槽位的三档难度；非电脑槽位 MUST 为 `None`（会话参数）。
    pub difficulty: Option<AiDifficulty>,
}

impl RoomSlot {
    /// 按槽位序号给出互不冲突的默认颜色 / 队伍；默认非电脑槽无难度。
    pub fn for_index(index: usize) -> Self {
        let color = PlayerColor::ALL.get(index).copied().unwrap_or_default();
        Self {
            race: Race::default(),
            color,
            team: (index as u8).saturating_add(1).min(4),
            handicap: Handicap::default(),
            kind: SlotKind::Open,
            difficulty: None,
        }
    }

    /// 槽位类型与难度的组合不变量：电脑槽 MUST 有难度，非电脑槽 MUST 无难度。
    ///
    /// 纯函数，供状态机守卫、会话解码与回归共用，非法组合以英文
    /// `key=value` 显式失败，MUST NOT 静默回落默认难度。
    pub fn validate_kind_difficulty(
        kind: SlotKind,
        difficulty: Option<AiDifficulty>,
    ) -> Result<(), String> {
        match (kind, difficulty) {
            (SlotKind::Computer, Some(_)) | (SlotKind::Open | SlotKind::Closed, None) => Ok(()),
            (SlotKind::Computer, None) => {
                Err("room slot: reason=difficulty_required kind=computer difficulty=none".into())
            }
            (SlotKind::Open | SlotKind::Closed, Some(_)) => {
                Err("room slot: reason=difficulty_forbidden kind=human_or_closed".into())
            }
        }
    }

    /// 切换槽位类型：先校验组合，再从非电脑槽清掉难度，保持不变量。
    pub fn with_kind(self, kind: SlotKind) -> Result<Self, String> {
        let difficulty = if kind == SlotKind::Computer {
            self.difficulty
        } else {
            None
        };
        Self::validate_kind_difficulty(kind, difficulty)?;
        Ok(Self {
            kind,
            difficulty,
            ..self
        })
    }
}

/// 起始资源档（会话参数）。
///
/// 当前权威结算不消费：帧 0 经济初值由冻结定义给出，接线需新增权威命令面
/// 并同步状态哈希 / 快照，故 UI 显式禁用、不冒充已实现。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResourceLevel {
    Low,
    #[default]
    Default,
    High,
}

impl ResourceLevel {
    pub const ALL: [Self; 3] = [Self::Low, Self::Default, Self::High];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Default => "Default",
            Self::High => "High",
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::Low => 1,
            Self::Default => 2,
            Self::High => 3,
        }
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Low),
            2 => Some(Self::Default),
            3 => Some(Self::High),
            _ => None,
        }
    }
}

/// 游戏速度档（会话参数）。
///
/// ADR 0002 固定 30 Hz 冻结核，改速度会改变每帧 `step()` 次数与确定性契约，
/// 故显式禁用、不接线、不冒充已实现。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl GameSpeed {
    pub const ALL: [Self; 3] = [Self::Slow, Self::Normal, Self::Fast];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Slow => "Slow",
            Self::Normal => "Normal",
            Self::Fast => "Fast",
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::Slow => 1,
            Self::Normal => 2,
            Self::Fast => 3,
        }
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::Slow),
            2 => Some(Self::Normal),
            3 => Some(Self::Fast),
            _ => None,
        }
    }
}

/// 观察者档（会话参数）。
///
/// `Referees` 已接线：零真人形态下房主本席为裁判、只经合法 Melee
/// Welcome 授予只读观战身份，不占权威席、不提交对局输入；
/// 其余两档仍为会话参数，当前权威结算不消费。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObserverMode {
    #[default]
    None,
    FullObservers,
    Referees,
}

impl ObserverMode {
    pub const ALL: [Self; 3] = [Self::None, Self::FullObservers, Self::Referees];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::FullObservers => "Full Observers",
            Self::Referees => "Referees",
        }
    }

    pub const fn code(self) -> u8 {
        match self {
            Self::None => 1,
            Self::FullObservers => 2,
            Self::Referees => 3,
        }
    }

    pub const fn from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::None),
            2 => Some(Self::FullObservers),
            3 => Some(Self::Referees),
            _ => None,
        }
    }
}

/// 地图选项（会话参数）。
///
/// 会话层固定 4 字节编码（见 `menu/session.rs`）：不再只是两个布尔位。
/// 只有 `revealed` 接线到表现层迷雾、`lock_teams` 接线到房间编辑权；
/// 其余档位如实登记为会话参数、当前权威结算不消费，UI 显式禁用。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapOptions {
    /// 地图全亮：表现层迷雾强制全可见，MUST NOT 改权威状态 / 哈希 / 快照。
    pub revealed: bool,
    /// 队伍同起点（会话参数；当前 1v1 两席无同队组合）。
    pub teams_together: bool,
    /// 队伍锁定：加入方不得改本席槽位设置（会话层编辑权，已接线）。
    pub lock_teams: bool,
    pub starting_resources: ResourceLevel,
    pub game_speed: GameSpeed,
    pub observers: ObserverMode,
}

impl MapOptions {
    /// 固定 4 字节编码：位开关 / 起始资源档 / 游戏速度档 / 观察者档。
    /// TCP 会话与 UDP 发现层共用同一函数，避免两处口径漂移。
    pub fn encode_bytes(self) -> [u8; 4] {
        let mut bits = 0u8;
        if self.revealed {
            bits |= 1;
        }
        if self.teams_together {
            bits |= 2;
        }
        if self.lock_teams {
            bits |= 4;
        }
        [
            bits,
            self.starting_resources.code(),
            self.game_speed.code(),
            self.observers.code(),
        ]
    }

    /// 严格解码：未知开关位 / 未知档位码一律显式拒绝，不静默回落默认值。
    pub fn decode_bytes(bytes: [u8; 4]) -> Result<Self, String> {
        let bits = bytes[0];
        if bits & !7 != 0 {
            return Err(format!(
                "map_options: reason=unknown_option_bits bits={bits}"
            ));
        }
        Ok(Self {
            revealed: bits & 1 != 0,
            teams_together: bits & 2 != 0,
            lock_teams: bits & 4 != 0,
            starting_resources: ResourceLevel::from_code(bytes[1])
                .ok_or("map_options: reason=unknown_resource_level")?,
            game_speed: GameSpeed::from_code(bytes[2])
                .ok_or("map_options: reason=unknown_game_speed")?,
            observers: ObserverMode::from_code(bytes[3])
                .ok_or("map_options: reason=unknown_observer_mode")?,
        })
    }
}

/// 房主创建 / 加入房间后共用的设置集合。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomSettings {
    pub game_name: String,
    pub map_name: String,
    pub map_dir: String,
    pub defs_dir: String,
    pub relay: String,
    pub bind: String,
    /// 房主 TCP 房间会话监听地址；发现层广播给加入方用于 connect。
    pub session: String,
    pub options: MapOptions,
    pub slots: Vec<RoomSlot>,
}

impl Default for RoomSettings {
    fn default() -> Self {
        Self {
            game_name: DEFAULT_GAME_NAME.into(),
            map_name: DEFAULT_MAP_NAME.into(),
            map_dir: DEFAULT_MAP_DIR.into(),
            defs_dir: DEFAULT_DEFS_DIR.into(),
            relay: DEFAULT_RELAY.into(),
            bind: DEFAULT_BIND.into(),
            session: DEFAULT_SESSION.into(),
            options: MapOptions::default(),
            slots: (0..ROOM_SLOTS).map(RoomSlot::for_index).collect(),
        }
    }
}

/// 大厅里发现到的房间（由发现层填充，纯展示数据）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanRoom {
    pub game_name: String,
    pub map_name: String,
    pub relay: String,
    pub host: String,
    pub players: u8,
    pub capacity: u8,
    /// 房主广播的设置摘要，加入方据此同步房间选项。
    pub options: MapOptions,
}

/// 房间聊天的一行（纯展示数据，不进日志 / 权威状态 / 哈希）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLine {
    pub sender: String,
    pub text: String,
}

/// 菜单四屏，按 War3 总入口 → 局域网 → 新建 / 加入 → 房间导航。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuScreen {
    #[default]
    Main,
    Lan,
    CreateGame,
    Room,
}

/// 玩家在菜单里的动作（UI 只产出动作，不直接改状态）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuAction {
    OpenLan,
    Back,
    CreateGame,
    /// 从「新建游戏」屏确认并进入房间。
    EnterRoom,
    SelectRoom(usize),
    JoinRoom(usize),
    StartGame,
    /// 加入方收到房主 Start Game 广播（会话层信号，不是权威命令）。
    HostStarted,
    Quit,
    SetPlayerName(String),
    SetGameName(String),
    SetMapName(String),
    SetMapDir(String),
    SetDefsDir(String),
    SetRelay(String),
    SetBind(String),
    SetSession(String),
    SetRevealed(bool),
    SetTeamsTogether(bool),
    SetLockTeams(bool),
    /// 未接线档位（UI 显式禁用），状态机仍严格编解码以便会话同源。
    SetStartingResources(ResourceLevel),
    SetGameSpeed(GameSpeed),
    SetObserverMode(ObserverMode),
    SetSlotRace(usize, Race),
    SetSlotColor(usize, PlayerColor),
    SetSlotTeam(usize, u8),
    SetSlotHandicap(usize, Handicap),
    SetSlotKind(usize, SlotKind),
    /// 电脑槽位的三档难度（与 `w3_core::AiDifficulty` 同口径）。
    SetSlotDifficulty(usize, AiDifficulty),
    /// 发现层刷新房间列表（稳定序由发现层保证）。
    SetRooms(Vec<LanRoom>),
    /// 用户点 Refresh：重新广播一次搜索请求（不改现有列表）。
    RefreshRooms,
    /// 聊天框草稿（纯展示状态，每帧由状态机回写）。
    SetChatDraft(String),
    /// 玩家在房间聊天框提交一行（宿主转成 TCP Chat 消息）。
    SendChat(String),
    /// 会话层收到（或房主本地产生）的一行聊天，统一进聊天记录。
    AppendChat(ChatLine),
    /// 加入方收到房主 `JoinAccept` 的完整权威房间快照。
    ApplyRoomSnapshot {
        slot: u8,
        game_name: String,
        map_name: String,
        relay: String,
        options: MapOptions,
        slots: Vec<RoomSlot>,
        session_id: u64,
        identity: MapIdentity,
    },
    /// 房主导出目录变更后广播的权威身份摘要。
    ApplyRemoteIdentity(MapIdentity),
    /// 房主权威槽位广播（加入方同步，房主自身忽略）。
    ApplyRemoteSlot {
        index: u8,
        slot: RoomSlot,
    },
    /// 房主裁决加入方的槽位变更请求后写入自己的权威槽位表。
    ApplyHostSlot {
        index: u8,
        slot: RoomSlot,
    },
    /// 房主地图选项广播。
    ApplyRemoteOptions(MapOptions),
    /// 房主点 Start Game：进入会话层倒计时并清空载入预检状态。
    BeginCountdown(u8),
    /// 每帧刷新倒计时显示（表现层，墙钟只作会话层参数）。
    SetCountdown(u8),
    /// 倒计时收不齐载入确认：取消并留在房间。
    CancelCountdown,
    /// 某槽位完成装配前同源预检（房主收集，加入方只标自己）。
    MarkLoaded(u8),
    /// 房主确认全部在场席位已完成预检后本地启动。
    LaunchNow,
}

/// 状态机的一次输出。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuOutcome {
    None,
    Quit,
    Launch(LaunchConfig),
}

/// 开始游戏时交给联机装配层的表现层 / 会话配置。
///
/// `label` 只为 CLI 非权威标签，本席仍由合法 Welcome 授予；`race` /
/// `color` / `team` / `handicap` 是会话参数，由 `run_match` 冻结进帧 0
/// 批 / 定义层常量段 / 表现层只读配置后才在对局内生效（ADR 0002）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchConfig {
    pub bind: String,
    pub relay: String,
    pub label: u8,
    pub map_dir: String,
    pub defs_dir: String,
    pub player_name: String,
    pub local_race: Race,
    pub color: PlayerColor,
    pub team: u8,
    pub handicap: Handicap,
    pub revealed_map: bool,
    /// 房主权威房间槽位快照（两端经 TCP 同步；帧 0 按族派生由此取键）。
    pub slots: Vec<RoomSlot>,
    /// 房主会话票据（稳定派生，仅会话层日志 / 一致性留痕，不进权威状态）。
    pub session_id: u64,
    /// 本席在权威槽位表中的下标（`slot` ↔ 非权威 `label` 一致性核对用）。
    pub room_slot: u8,
    /// 房主权威导出身份摘要；装配前与本机导出数据逐项核对，CLI 夹具为 0。
    pub expected_identity: MapIdentity,
    /// 三档 AI 难度的显式启动参数（跨端同源冻结输入）；双电脑同档时取该值，
    /// 不改 `w3-net` 协议 / `MeleeConfig` 与三版本号。
    pub ai_difficulty: Option<AiDifficulty>,
    /// 房间两个电脑槽位的难度（按槽位稳定序；非电脑槽为 `None`）。
    pub computer_difficulties: [Option<AiDifficulty>; 2],
    /// 房主本席为裁判（不参战、只观战）；CLI 夹具默认 `false`。
    pub referee: bool,
    /// 冻结对局种子：随机种族装配前确定性解析的唯一输入之一。
    pub seed: u64,
}

/// 菜单状态机：所有字段都是表现层 / 会话参数。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuState {
    pub screen: MenuScreen,
    pub player_name: String,
    pub rooms: Vec<LanRoom>,
    pub selected_room: Option<usize>,
    pub settings: RoomSettings,
    /// 当前客户端是否是房主（只有房主能点 Start Game / 改槽位）。
    pub host: bool,
    /// 本席在房间槽位中的下标（房主 0，加入方 1）。
    pub local_slot: usize,
    /// 房间聊天记录（表现层，最多保留最近 64 行）。
    pub chat_log: Vec<ChatLine>,
    /// 聊天输入草稿（表现层，提交后清空）。
    pub chat_draft: String,
    /// 房主会话票据（加入方由 `JoinAccept` 同步，房主由宿主稳定派生）。
    pub session_id: u64,
    /// 房主权威导出身份摘要（加入方由 `JoinAccept` 同步，房主由本机计算）。
    pub expected_identity: MapIdentity,
    /// 倒计时剩余显示秒数（表现层；0 表示未在倒计时）。
    pub countdown: u8,
    /// 已完成装配前同源预检的槽位（稳定升序，房主收集）。
    pub loaded_slots: Vec<u8>,
}

impl Default for MenuState {
    fn default() -> Self {
        Self {
            screen: MenuScreen::Main,
            player_name: DEFAULT_PLAYER_NAME.into(),
            rooms: Vec::new(),
            selected_room: None,
            settings: RoomSettings::default(),
            host: false,
            local_slot: 0,
            chat_log: Vec::new(),
            chat_draft: String::new(),
            session_id: 0,
            expected_identity: MapIdentity::default(),
            countdown: 0,
            loaded_slots: Vec::new(),
        }
    }
}

impl MenuState {
    /// 会话层动作与未接线档位：`Some` 表示已处理，`None` 交回主 match。
    ///
    /// 倒计时只作会话层墙钟显示；`LaunchNow` 由房主收齐 `LoadComplete`
    /// 后触发，不受远端开始信号驱动。
    fn apply_session_action(&mut self, action: &MenuAction) -> Option<MenuOutcome> {
        match action {
            MenuAction::StartGame => {
                if self.can_start() {
                    self.begin_countdown(COUNTDOWN_SECONDS);
                }
            }
            MenuAction::LaunchNow => {
                return Some(if self.host && self.countdown == 0 {
                    MenuOutcome::Launch(self.launch_config())
                } else {
                    MenuOutcome::None
                });
            }
            MenuAction::ApplyRemoteIdentity(identity) => {
                if !self.host {
                    self.expected_identity = *identity;
                }
            }
            MenuAction::BeginCountdown(seconds) => self.begin_countdown(*seconds),
            MenuAction::SetCountdown(seconds) => self.countdown = *seconds,
            MenuAction::CancelCountdown => {
                self.countdown = 0;
                self.loaded_slots.clear();
            }
            MenuAction::MarkLoaded(slot) => {
                if !self.loaded_slots.contains(slot) {
                    self.loaded_slots.push(*slot);
                    self.loaded_slots.sort_unstable();
                }
            }
            // 起始资源 / 游戏速度两档当前权威结算不消费：状态机仍严格
            // 回写以便会话同源，UI 显式禁用（不冒充已实现）；观察者档
            // 已接线到裁判观战，状态机同样严格回写并投影进启动配置。
            MenuAction::SetStartingResources(value) => {
                self.settings.options.starting_resources = *value;
            }
            MenuAction::SetGameSpeed(value) => self.settings.options.game_speed = *value,
            MenuAction::SetObserverMode(value) => self.settings.options.observers = *value,
            _ => return None,
        }
        Some(MenuOutcome::None)
    }

    /// 房间槽位动作单独收口（控制 `apply` 函数规模，语义不变）。
    ///
    /// `Some` 表示已处理；守卫失败以英文结构化日志显式报告，不改槽位。
    fn apply_slot_action(&mut self, action: &MenuAction) -> Option<MenuOutcome> {
        match action {
            MenuAction::SetSlotRace(index, race) => {
                self.with_slot(*index, |slot| slot.race = *race);
            }
            MenuAction::SetSlotColor(index, color) => {
                self.with_slot(*index, |slot| slot.color = *color);
            }
            MenuAction::SetSlotTeam(index, team) => {
                self.with_slot(*index, |slot| slot.team = (*team).min(4));
            }
            MenuAction::SetSlotHandicap(index, handicap) => {
                self.with_slot(*index, |slot| slot.handicap = *handicap);
            }
            MenuAction::SetSlotKind(index, kind) => {
                // Open / Closed / Computer 是房主专属权限（War3 房间口径）；
                // 电脑槽 MUST 先选难度，非法组合英文显式失败、不静默回落。
                if self.host {
                    self.with_slot(*index, |slot| match slot.with_kind(*kind) {
                        Ok(next) => *slot = next,
                        Err(error) => {
                            log::warn!(
                                target: "w3_client",
                                "room slot kind rejected: index={} error={}",
                                index,
                                error,
                            );
                        }
                    });
                }
            }
            MenuAction::SetSlotDifficulty(index, difficulty) => {
                // 选电脑难度即显式把槽位确认为 Computer 并带上难度：
                // 这样「Computer 必有难度」与「非 Computer 必无难度」
                // 的不变量在每一步都成立，不出现无难度的中间态。
                if self.host {
                    self.with_slot(*index, |slot| {
                        slot.kind = SlotKind::Computer;
                        slot.difficulty = Some(*difficulty);
                    });
                }
            }
            _ => return None,
        }
        Some(MenuOutcome::None)
    }

    /// 应用一个动作；返回菜单是否需要退出或启动对局。
    ///
    /// 导航约束与 War3 一致：主菜单只能进局域网；局域网能新建或加入；
    /// 房间内只有房主能开始游戏；返回总是回到上一屏。
    pub fn apply(&mut self, action: MenuAction) -> MenuOutcome {
        // 会话层倒计时 / 载入预检与未接线档位单独收口，控制本函数规模。
        if let Some(outcome) = self.apply_session_action(&action) {
            return outcome;
        }
        if let Some(outcome) = self.apply_slot_action(&action) {
            return outcome;
        }
        match action {
            MenuAction::OpenLan => {
                self.screen = MenuScreen::Lan;
                MenuOutcome::None
            }
            MenuAction::Back => {
                self.screen = match self.screen {
                    MenuScreen::Main => MenuScreen::Main,
                    MenuScreen::Lan | MenuScreen::CreateGame => MenuScreen::Main,
                    MenuScreen::Room => MenuScreen::Lan,
                };
                MenuOutcome::None
            }
            MenuAction::CreateGame => {
                self.host = true;
                self.local_slot = 0;
                self.screen = MenuScreen::CreateGame;
                MenuOutcome::None
            }
            MenuAction::EnterRoom => {
                self.enter_room();
                MenuOutcome::None
            }
            MenuAction::SelectRoom(index) => {
                if index < self.rooms.len() {
                    self.selected_room = Some(index);
                }
                MenuOutcome::None
            }
            MenuAction::JoinRoom(index) => {
                let Some(room) = self.rooms.get(index).cloned() else {
                    return MenuOutcome::None;
                };
                self.host = false;
                self.local_slot = 1;
                self.selected_room = Some(index);
                self.settings.game_name = room.game_name;
                self.settings.map_name = room.map_name;
                self.settings.relay = room.relay;
                self.settings.options = room.options;
                self.screen = MenuScreen::Room;
                MenuOutcome::None
            }
            MenuAction::HostStarted => {
                // 只有加入方在房间里才跟随房主启动；房主不受远端信号驱动。
                if !self.host && self.screen == MenuScreen::Room {
                    MenuOutcome::Launch(self.launch_config())
                } else {
                    MenuOutcome::None
                }
            }
            MenuAction::Quit => MenuOutcome::Quit,
            MenuAction::SetPlayerName(value) => {
                self.player_name = value;
                MenuOutcome::None
            }
            MenuAction::SetGameName(value) => {
                self.settings.game_name = value;
                MenuOutcome::None
            }
            MenuAction::SetMapName(value) => {
                self.settings.map_name = value;
                MenuOutcome::None
            }
            MenuAction::SetMapDir(value) => {
                self.settings.map_dir = value;
                MenuOutcome::None
            }
            MenuAction::SetDefsDir(value) => {
                self.settings.defs_dir = value;
                MenuOutcome::None
            }
            MenuAction::SetRelay(value) => {
                self.settings.relay = value;
                MenuOutcome::None
            }
            MenuAction::SetBind(value) => {
                self.settings.bind = value;
                MenuOutcome::None
            }
            MenuAction::SetSession(value) => {
                self.settings.session = value;
                MenuOutcome::None
            }
            MenuAction::SetRevealed(value) => {
                self.settings.options.revealed = value;
                MenuOutcome::None
            }
            MenuAction::SetTeamsTogether(value) => {
                self.settings.options.teams_together = value;
                MenuOutcome::None
            }
            MenuAction::SetLockTeams(value) => {
                self.settings.options.lock_teams = value;
                MenuOutcome::None
            }
            MenuAction::SetRooms(rooms) => {
                self.rooms = rooms;
                self.selected_room = None;
                MenuOutcome::None
            }
            MenuAction::RefreshRooms => MenuOutcome::None,
            // 提交聊天只由宿主转成会话消息；记录统一经 AppendChat 落地，
            // 避免本地与广播各写一次导致重复行。
            MenuAction::AppendChat(line) => {
                self.chat_log.push(line);
                if self.chat_log.len() > 64 {
                    self.chat_log.remove(0);
                }
                MenuOutcome::None
            }
            MenuAction::ApplyRoomSnapshot {
                slot,
                game_name,
                map_name,
                relay,
                options,
                slots,
                session_id,
                identity,
            } => {
                self.local_slot = slot as usize;
                self.settings.game_name = game_name;
                self.settings.map_name = map_name;
                self.settings.relay = relay;
                self.settings.options = options;
                self.settings.slots = slots;
                self.session_id = session_id;
                self.expected_identity = identity;
                MenuOutcome::None
            }
            MenuAction::ApplyRemoteSlot { index, slot } => {
                if !self.host {
                    if let Some(target) = self.settings.slots.get_mut(index as usize) {
                        *target = slot;
                    }
                }
                MenuOutcome::None
            }
            MenuAction::ApplyHostSlot { index, slot } => {
                if self.host {
                    if let Some(target) = self.settings.slots.get_mut(index as usize) {
                        *target = slot;
                    }
                }
                MenuOutcome::None
            }
            MenuAction::ApplyRemoteOptions(options) => {
                if !self.host {
                    self.settings.options = options;
                }
                MenuOutcome::None
            }
            MenuAction::SetChatDraft(value) => {
                self.chat_draft = value;
                MenuOutcome::None
            }
            MenuAction::SendChat(text) => {
                if !text.trim().is_empty() {
                    self.chat_draft.clear();
                }
                MenuOutcome::None
            }
            // 会话层动作由 `apply_session_action` 先行返回；落到此处即
            // 两处都漏接线，英文显式失败，不静默吞掉动作。
            _ => unreachable!("menu: reason=unhandled_menu_action"),
        }
    }

    /// 从「新建游戏」屏进入房间（War3 的 Create 按钮语义）。
    pub fn enter_room(&mut self) {
        if self.screen == MenuScreen::CreateGame && self.host {
            self.screen = MenuScreen::Room;
        }
    }

    /// 房主本席是否为裁判：`ObserverMode::Referees` 时房主不参战、只观战。
    ///
    /// 由权威房间选项派生，不新增会话字段；裁判席不占权威席，
    /// 只由合法 Melee Welcome 授予只读观战身份（ADR 0002 §5）。
    pub fn local_is_referee(&self) -> bool {
        self.host && self.settings.options.observers == ObserverMode::Referees
    }

    /// 房间设置是否允许开始游戏：至少两席且本席槽位为 Open；
    /// 裁判观战形态下房主本席不必为 Open，既有非裁判判据逐字节不变。
    pub fn can_start(&self) -> bool {
        self.host
            && self.screen == MenuScreen::Room
            && self.settings.slots.len() == ROOM_SLOTS
            && (self.local_is_referee()
                || self.settings.slots[self.local_slot.min(ROOM_SLOTS - 1)].kind == SlotKind::Open)
    }

    /// 进入倒计时：重置载入预检状态，倒计时只作会话层墙钟显示。
    pub fn begin_countdown(&mut self, seconds: u8) {
        self.countdown = seconds;
        self.loaded_slots.clear();
    }

    /// 在场席位是否都已完成装配前同源预检（房主裁决 StartGame 的判据）。
    pub fn all_loaded(&self, present_slots: &[u8]) -> bool {
        present_slots
            .iter()
            .all(|slot| self.loaded_slots.contains(slot))
    }

    /// 装配期使用的启动配置；`label` 按房主 1 / 加入方 2 给非权威标签。
    fn launch_config(&self) -> LaunchConfig {
        let slot = self
            .settings
            .slots
            .get(self.local_slot)
            .copied()
            .unwrap_or_else(|| RoomSlot::for_index(self.local_slot));
        let computer_difficulties = [
            self.settings
                .slots
                .first()
                .and_then(|entry| entry.difficulty),
            self.settings
                .slots
                .get(1)
                .and_then(|entry| entry.difficulty),
        ];
        LaunchConfig {
            bind: self.settings.bind.clone(),
            relay: self.settings.relay.clone(),
            label: if self.host { 1 } else { 2 },
            map_dir: self.settings.map_dir.clone(),
            defs_dir: self.settings.defs_dir.clone(),
            player_name: self.player_name.clone(),
            local_race: slot.race,
            color: slot.color,
            team: slot.team,
            handicap: slot.handicap,
            revealed_map: self.settings.options.revealed,
            slots: self.settings.slots.clone(),
            session_id: self.session_id,
            room_slot: self.local_slot as u8,
            expected_identity: self.expected_identity,
            // 双电脑同档才折成全对局难度档；否则保持未注入态内容身份不变。
            ai_difficulty: match computer_difficulties {
                [Some(one), Some(two)] if one == two => Some(one),
                _ => None,
            },
            computer_difficulties,
            referee: self.local_is_referee(),
            seed: crate::melee::lan_launch::SEED,
        }
    }

    /// 房间屏的槽位编辑权：房主可改全部槽位，加入方只能改本席；
    /// `lock_teams` 开启后加入方不得再改族 / 颜色 / 队伍（会话层权限）。
    fn can_edit_slot(&self, index: usize) -> bool {
        if self.screen != MenuScreen::Room {
            return false;
        }
        if self.host {
            return true;
        }
        index == self.local_slot && !self.settings.options.lock_teams
    }

    fn with_slot<F: FnOnce(&mut RoomSlot)>(&mut self, index: usize, update: F) {
        if !self.can_edit_slot(index) {
            return;
        }
        if let Some(slot) = self.settings.slots.get_mut(index) {
            update(slot);
        }
    }
}
