//! UI 文案（i18n）。文案只存在于表现层。
//!
//! 硬红线：本模块所有文案 MUST NOT 进入任何 `log` 记录、权威状态或状态哈希
//! （CODEBUDDY.md §3、`playable-client` spec）。日志一律英文结构化 `key=value`，
//! 不引用这些常量。字体使用 egui 内置开源默认字体（`default_fonts`），
//! 不加载任何资产文件（ADR 0001）；内置字体不含 CJK 字形，故第一版文案
//! 使用 ASCII 保证可见，中文上屏留后续独立 change。

/// HUD、窗口标题与输入提示文案集合；纯展示数据，不参与确定性计算。
#[derive(Clone, Copy, Debug)]
pub struct Texts {
    /// 操作系统窗口标题（由宿主创建窗口时读取，只存在于表现层）。
    pub window_title: &'static str,
    pub hud_title: &'static str,
    pub selection: &'static str,
    pub resources: &'static str,
    pub gold: &'static str,
    pub lumber: &'static str,
    pub supply: &'static str,
    pub production: &'static str,
    pub hp: &'static str,
    pub tick: &'static str,
    pub no_selection: &'static str,
    pub empty_queue: &'static str,
    pub font_unavailable: &'static str,
    pub action_hint: &'static str,
    /// 命令卡标题。
    pub commands: &'static str,
    /// 选择面板标题。
    pub selection_panel: &'static str,
    /// 小地图标题。
    pub minimap: &'static str,
    /// 胜者标签。
    pub winner: &'static str,
    /// 胜负结算标题。
    pub victory: &'static str,
    /// 开局前选族 overlay 标题（Q1）。
    pub faction_title: &'static str,
    /// 本地族标签。
    pub faction_local: &'static str,
    /// AI 族标签。
    pub faction_ai: &'static str,
    /// 人族选项标签。
    pub faction_human: &'static str,
    /// 兽族选项标签。
    pub faction_orc: &'static str,
    /// 不死族选项标签（P9 / Q1' 双族全量，走 i18n 边界）。
    pub faction_undead: &'static str,
    /// 暗夜精灵选项标签（P9 / Q1' 双族全量，走 i18n 边界）。
    pub faction_night_elf: &'static str,
    /// 确认按钮标签。
    pub faction_confirm: &'static str,
    /// 已选族只读状态提示。
    pub faction_status: &'static str,
    /// 祭坛复活队列标题（P8.5a / tasks 6.2）。
    pub revive_queue: &'static str,
    /// 复活队列条目主体标签。
    pub revive_hero: &'static str,
    /// 复活剩余 / 总帧标签。
    pub revive_remaining: &'static str,
    /// 复活费用标签。
    pub revive_cost: &'static str,
    /// 空复活队列提示。
    pub revive_empty: &'static str,
    /// 死亡登记条数标签。
    pub revive_deaths: &'static str,
    /// 冻结扣费登记条数标签。
    pub revive_charges: &'static str,
    /// 英雄阵亡事实事件标签。
    pub hero_died: &'static str,
    /// 英雄复活完成事实事件标签。
    pub hero_revived: &'static str,
    /// 主城升级队列标题（P8.5b / tasks 6.2）。
    pub town_hall_queue: &'static str,
    /// 主城升级条目主体标签。
    pub town_hall: &'static str,
    /// 主城等级标签。
    pub town_hall_tier: &'static str,
    /// 主城升级剩余 / 总帧标签。
    pub town_hall_remaining: &'static str,
    /// 主城升级费用标签。
    pub town_hall_cost: &'static str,
    /// 空升级队列提示。
    pub town_hall_empty: &'static str,
    /// 升级冻结扣费登记条数标签。
    pub town_hall_charges: &'static str,
    /// 升级开始事实事件标签。
    pub town_hall_started: &'static str,
    /// 升级完成事实事件标签。
    pub town_hall_completed: &'static str,
    /// 升级取消 / 中止事实事件标签。
    pub town_hall_cancelled: &'static str,
    /// 已登记主城等级条数标签。
    pub town_hall_tier_count: &'static str,
    /// 野怪营地 HUD 标题 / 计数标签（P8.5c / tasks 7.2）。
    pub creep_camps: &'static str,
    /// 无野怪营地数据提示。
    pub creep_empty: &'static str,
    /// 已全清营地标签。
    pub creep_cleared: &'static str,
    /// 存活野怪标签。
    pub creep_alive: &'static str,
    /// 野怪血条标签。
    pub creep_hp: &'static str,
    /// leash 阶段标签。
    pub creep_phase: &'static str,
    /// 掉落标记标签。
    pub creep_drops: &'static str,
    /// 击杀收益标签。
    pub creep_rewards: &'static str,
    /// 经验收益标签。
    pub creep_xp: &'static str,
    /// 金币收益标签。
    pub creep_gold: &'static str,
    /// 事实事件计数标签。
    pub creep_events: &'static str,
    /// 营地装配事实事件标签。
    pub creep_seeded: &'static str,
    /// 野怪索敌事实事件标签。
    pub creep_engaged: &'static str,
    /// 野怪归巢开始事实事件标签。
    pub creep_leash_returning: &'static str,
    /// 野怪归巢完成事实事件标签。
    pub creep_leash_returned: &'static str,
    /// 野怪死亡事实事件标签。
    pub creep_died: &'static str,
    /// 道具掉落事实事件标签。
    pub item_dropped: &'static str,
    /// 物品 / 商店 / 回城 HUD 标题（P8.5d / tasks 6.2）。
    pub item_shop: &'static str,
    /// 六格背包标签。
    pub item_shop_bag: &'static str,
    /// 背包槽位标签。
    pub item_shop_slot: &'static str,
    /// 货架库存标签。
    pub item_shop_stock: &'static str,
    /// 回城施法条标签。
    pub item_shop_casts: &'static str,
    /// 权威事实计数标签。
    pub item_shop_facts: &'static str,
    /// 本批次事实事件计数标签。
    pub item_shop_events: &'static str,
    /// 无物品 / 商店数据提示。
    pub item_shop_empty: &'static str,
    /// 拾取事实事件标签。
    pub item_shop_picked_up: &'static str,
    /// 购买事实事件标签。
    pub item_shop_purchased: &'static str,
    /// 使用道具事实事件标签。
    pub item_shop_used: &'static str,
    /// 丢弃道具事实事件标签。
    pub item_shop_discarded: &'static str,
    /// 移交道具事实事件标签。
    pub item_shop_transferred: &'static str,
    /// 售卖道具事实事件标签。
    pub item_shop_sold: &'static str,
    /// 回城施法开始事实事件标签。
    pub item_shop_portal_started: &'static str,
    /// 回城传送完成事实事件标签。
    pub item_shop_portal_completed: &'static str,
    /// 回城施法中断事实事件标签。
    pub item_shop_portal_cancelled: &'static str,
    /// 市场刷新事实事件标签。
    pub item_shop_refreshed: &'static str,
    /// 物品商店命令拒单事实事件标签。
    pub item_shop_rejected: &'static str,
    /// 战争迷雾 HUD 标题（P8.5e / R10.1）。
    pub fog_of_war: &'static str,
    /// 未探索格标签。
    pub fog_masked: &'static str,
    /// 已探索但当前不可见格标签。
    pub fog_fogged: &'static str,
    /// 当前可见格标签。
    pub fog_visible: &'static str,
    /// 已探索层标签。
    pub fog_explored: &'static str,
    /// 昼夜相位标签。
    pub fog_phase: &'static str,
    /// 白昼相位值标签。
    pub fog_day: &'static str,
    /// 夜晚相位值标签。
    pub fog_night: &'static str,
    /// 当前可见中立标记标签。
    pub fog_markers: &'static str,
}

/// 第一版本地化：ASCII 文案，保证内置开源字体可显示。
/// 常量名沿用 i18n 层既有导出，避免改动既有公开签名。
pub const ZH: Texts = Texts {
    window_title: "w3-client",
    hud_title: "Status",
    selection: "Selected",
    resources: "Resources",
    gold: "Gold",
    lumber: "Lumber",
    supply: "Supply",
    production: "Production",
    hp: "HP",
    tick: "Tick",
    no_selection: "none",
    empty_queue: "queue empty",
    font_unavailable: "font unavailable, text hidden",
    action_hint: "LMB drag: select | RMB: move/attack | G: gather | B: build | T: train | C: cancel | H: stop | Q: cast | F1..F9: group | 1..9: select group | WASD: pan | Wheel: zoom | Z/X: rotate",
    commands: "Commands",
    selection_panel: "Selection",
    minimap: "Minimap",
    winner: "Winner",
    victory: "VICTORY",
    faction_title: "Faction (pre-match)",
    faction_local: "Local",
    faction_ai: "AI",
    faction_human: "Human",
    faction_orc: "Orc",
    faction_undead: "Undead",
    faction_night_elf: "Night Elf",
    faction_confirm: "Confirm",
    faction_status: "Selected",
    revive_queue: "Revive Queue",
    revive_hero: "Hero",
    revive_remaining: "Frames",
    revive_cost: "Cost",
    revive_empty: "queue empty",
    revive_deaths: "Fallen",
    revive_charges: "Charges",
    hero_died: "Hero fell",
    hero_revived: "Hero revived",
    town_hall_queue: "Town Hall Upgrade",
    town_hall: "Hall",
    town_hall_tier: "Tier",
    town_hall_remaining: "Frames",
    town_hall_cost: "Cost",
    town_hall_empty: "no upgrade in progress",
    town_hall_charges: "Charges",
    town_hall_started: "Started",
    town_hall_completed: "Completed",
    town_hall_cancelled: "Cancelled",
    town_hall_tier_count: "Tiers",
    creep_camps: "Creep Camps",
    creep_empty: "no camp data",
    creep_cleared: "Cleared",
    creep_alive: "Alive",
    creep_hp: "Creep",
    creep_phase: "Phase",
    creep_drops: "Drops",
    creep_rewards: "Rewards",
    creep_xp: "XP",
    creep_gold: "Gold",
    creep_events: "Draws",
    creep_seeded: "Seeded",
    creep_engaged: "Engaged",
    creep_leash_returning: "Returning",
    creep_leash_returned: "Returned",
    creep_died: "Died",
    item_dropped: "Dropped",
    item_shop: "Item Shop",
    item_shop_bag: "Bag",
    item_shop_slot: "Slot",
    item_shop_stock: "Stock",
    item_shop_casts: "Town Portal",
    item_shop_facts: "Facts",
    item_shop_events: "Events",
    item_shop_empty: "no item data",
    item_shop_picked_up: "Picked",
    item_shop_purchased: "Bought",
    item_shop_used: "Used",
    item_shop_discarded: "Dropped",
    item_shop_transferred: "Moved",
    item_shop_sold: "Sold",
    item_shop_portal_started: "Portal Started",
    item_shop_portal_completed: "Portal Done",
    item_shop_portal_cancelled: "Portal Cancelled",
    item_shop_refreshed: "Refreshed",
    item_shop_rejected: "Rejected",
    fog_of_war: "Fog of War",
    fog_masked: "Masked",
    fog_fogged: "Fogged",
    fog_visible: "Visible",
    fog_explored: "Explored",
    fog_phase: "Phase",
    fog_day: "Day",
    fog_night: "Night",
    fog_markers: "Markers",
};

/// 前置菜单 / 大厅 / 房间文案（i18n，纯展示数据）。
///
/// 与 [`Texts`] 同一边界：MUST NOT 进日志、权威状态或状态哈希；egui 内置
/// 字体无 CJK 字形，故沿用 ASCII 文案（中文上屏属既有已知限制）。
#[derive(Clone, Copy, Debug)]
pub struct MenuTexts {
    pub window_title: &'static str,
    pub main_title: &'static str,
    pub main_single_player: &'static str,
    pub main_lan: &'static str,
    pub main_options: &'static str,
    pub main_exit: &'static str,
    pub main_single_player_hint: &'static str,
    pub player_name: &'static str,
    pub lan_title: &'static str,
    pub lan_games: &'static str,
    pub lan_create: &'static str,
    pub lan_join: &'static str,
    pub lan_refresh: &'static str,
    pub lan_no_games: &'static str,
    pub lan_column_game: &'static str,
    pub lan_column_map: &'static str,
    pub lan_column_host: &'static str,
    pub lan_column_slots: &'static str,
    pub create_title: &'static str,
    pub game_name: &'static str,
    pub map: &'static str,
    pub map_dir: &'static str,
    pub defs_dir: &'static str,
    pub relay: &'static str,
    pub bind: &'static str,
    pub session: &'static str,
    pub map_options: &'static str,
    pub option_revealed: &'static str,
    pub option_teams_together: &'static str,
    pub option_lock_teams: &'static str,
    pub option_resources: &'static str,
    pub option_speed: &'static str,
    pub option_observers: &'static str,
    /// 未接线档位的显式提示（不冒充已实现）。
    pub option_not_wired: &'static str,
    pub countdown: &'static str,
    pub loading: &'static str,
    pub room_title: &'static str,
    pub room_slots: &'static str,
    pub slot_race: &'static str,
    pub slot_color: &'static str,
    pub slot_team: &'static str,
    pub slot_handicap: &'static str,
    pub slot_kind: &'static str,
    pub slot_open: &'static str,
    pub slot_closed: &'static str,
    pub slot_computer: &'static str,
    pub team_none: &'static str,
    pub start_game: &'static str,
    pub waiting_host: &'static str,
    pub chat: &'static str,
    pub chat_send: &'static str,
    pub chat_hint: &'static str,
    pub chat_joined: &'static str,
    pub chat_left: &'static str,
    pub chat_starting: &'static str,
    pub chat_disconnected: &'static str,
    pub chat_rejected: &'static str,
    pub chat_preflight_failed: &'static str,
    pub chat_load_incomplete: &'static str,
    pub back: &'static str,
    pub quit: &'static str,
    pub host_hint: &'static str,
}

/// 经典英文版菜单文案（ASCII，不加载字体资产）。
pub const MENU: MenuTexts = MenuTexts {
    window_title: "Warcraft III - LAN Menu",
    main_title: "WARCRAFT III",
    main_single_player: "Single Player",
    main_lan: "Local Area Network",
    main_options: "Options",
    main_exit: "Exit",
    main_single_player_hint: "Single player is not part of 1.0 scope",
    player_name: "Player Name",
    lan_title: "LOCAL AREA NETWORK",
    lan_games: "Games",
    lan_create: "Create Game",
    lan_join: "Join Game",
    lan_refresh: "Refresh",
    lan_no_games: "No games found on the local network",
    lan_column_game: "Game Name",
    lan_column_map: "Map",
    lan_column_host: "Host",
    lan_column_slots: "Slots",
    create_title: "CREATE GAME",
    game_name: "Game Name",
    map: "Map",
    map_dir: "Map Directory",
    defs_dir: "Tables Directory",
    relay: "Relay Address",
    bind: "Local Bind",
    session: "Room Session",
    map_options: "Map Options",
    option_revealed: "Map Revealed",
    option_teams_together: "Teams Together",
    option_lock_teams: "Lock Teams",
    option_resources: "Starting Resources",
    option_speed: "Game Speed",
    option_observers: "Observers",
    option_not_wired: "Session option only; not wired into the authoritative settlement",
    countdown: "Starting in",
    loading: "Loaded",
    room_title: "GAME ROOM",
    room_slots: "Player Slots",
    slot_race: "Race",
    slot_color: "Color",
    slot_team: "Team",
    slot_handicap: "Handicap",
    slot_kind: "Slot",
    slot_open: "Open",
    slot_closed: "Closed",
    slot_computer: "Computer",
    team_none: "None",
    start_game: "Start Game",
    waiting_host: "Waiting for the host to start the game",
    chat: "Chat",
    chat_send: "Send",
    chat_hint: "Type a message",
    chat_joined: "joined the game",
    chat_left: "left the game",
    chat_starting: "Starting game",
    chat_disconnected: "Room connection lost",
    chat_rejected: "Join rejected",
    chat_preflight_failed: "Local export data does not match the host; check map/tables directories",
    chat_load_incomplete: "Start aborted: not every player finished the export check",
    back: "Back",
    quit: "Quit",
    host_hint: "Start w3-relay with --melee on the host before starting the game",
};
