//! UI 文案（i18n）。文案只存在于表现层。
//!
//! 硬红线：本模块所有文案 MUST NOT 进入任何 `log` 记录、权威状态或状态哈希
//! （CODEBUDDY.md §3、`playable-client` spec）。日志一律英文结构化 `key=value`，
//! 不引用这些常量。中文文案由玩家本机合法导出的运行时字体提供 CJK 字形，
//! 字体路径由 gitignored `config.toml` 提供、MUST NOT 入库或冻结进编译期
//! 常量（ADR 0001 / ADR 0004）；缺字体中性回落到 `default_fonts` 内置开源
//! 字体与 [`ASCII`] / [`MENU_ASCII`] 文案，并以英文结构化日志明确报告。

/// HUD、窗口标题与输入提示文案集合；纯展示数据，不参与确定性计算。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// 攻击力标签（底栏状态区）。
    pub attack: &'static str,
    /// 护甲标签（底栏状态区）。
    pub armor: &'static str,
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
    /// 随机种族选项标签（会话参数，装配前解析）。
    pub faction_random: &'static str,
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
    /// 顶栏任务按钮标签。
    pub quests_button: &'static str,
    /// 顶栏菜单按钮标签。
    pub menu_button: &'static str,
    /// 顶栏盟友按钮标签。
    pub allies_button: &'static str,
    /// 顶栏聊天按钮标签。
    pub chat_button: &'static str,
    /// 维护费三档标签（无 / 低 / 高）。
    pub upkeep_none: &'static str,
    pub upkeep_low: &'static str,
    pub upkeep_high: &'static str,
    /// 英雄等级 / 魔法标签。
    pub level: &'static str,
    pub mana: &'static str,
    /// 顶栏只读面板标题与提示。
    pub quests_panel: &'static str,
    pub menu_panel: &'static str,
    pub allies_panel: &'static str,
    pub chat_panel: &'static str,
    pub read_only_hint: &'static str,
    /// 训练进度条标题（`Training (Ns)`）。
    pub training: &'static str,
    /// 英雄独立六格背包标题。
    pub inventory: &'static str,
    /// 英雄技能网格标题。
    pub abilities: &'static str,
    /// 黄金不足禁用提示。
    pub insufficient_gold: &'static str,
    /// 木材不足禁用提示。
    pub insufficient_lumber: &'static str,
    /// 人口不足禁用提示。
    pub insufficient_supply: &'static str,
    /// 法力不足禁用提示。
    pub insufficient_mana: &'static str,
    /// 冷却中禁用提示。
    pub on_cooldown: &'static str,
    /// 英雄面板标题。
    pub hero: &'static str,
    /// 队列标题。
    pub queue: &'static str,
    /// 禁用态标签。
    pub disabled: &'static str,
}

/// 文案档位（表现层只读，不进权威状态 / 哈希 / 快照）。
///
/// `Ascii` 是显式 ASCII 基线，`Cjk` 是本机字体可用时的中文文案，
/// `Fallback` 是缺源中性回落（与 `Ascii` 共用常量、字体走 `default_fonts`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiLocale {
    Ascii,
    Cjk,
    Fallback,
}

/// 按档位选 HUD 文案；三路径共用同一输入翻译链，不新增命令来源标记。
pub const fn texts(locale: UiLocale) -> &'static Texts {
    match locale {
        UiLocale::Ascii | UiLocale::Fallback => &ASCII,
        UiLocale::Cjk => &ZH,
    }
}

/// 按档位选菜单文案。
pub const fn menu_texts(locale: UiLocale) -> &'static MenuTexts {
    match locale {
        UiLocale::Ascii | UiLocale::Fallback => &MENU_ASCII,
        UiLocale::Cjk => &MENU,
    }
}

/// 中文 HUD 文案（由运行时本机导出字体提供 CJK 字形）。
/// 常量名沿用 i18n 层既有导出，避免改动既有公开签名。
pub const ZH: Texts = Texts {
    window_title: "w3-client",
    hud_title: "状态",
    selection: "已选中",
    resources: "资源",
    gold: "金币",
    lumber: "木材",
    supply: "人口",
    production: "生产",
    hp: "生命",
    attack: "攻击",
    armor: "护甲",
    tick: "帧",
    no_selection: "无",
    empty_queue: "队列为空",
    font_unavailable: "字体不可用，文字隐藏",
    action_hint: "左键拖框：选择 | 右键：移动/攻击 | G：采集 | B：建造 | T：训练 | C：取消 | H：停止 | Q：施法 | F1..F9：编组 | 1..9：选组 | WASD：平移 | 滚轮：缩放 | Z/X：旋转",
    commands: "命令",
    selection_panel: "选择",
    minimap: "小地图",
    winner: "胜者",
    victory: "胜利",
    faction_title: "开局前选族",
    faction_local: "本地",
    faction_ai: "电脑",
    faction_human: "人族",
    faction_orc: "兽族",
    faction_undead: "不死族",
    faction_night_elf: "暗夜精灵",
    faction_random: "随机",
    faction_confirm: "确认",
    faction_status: "已选",
    revive_queue: "英雄复活队列",
    revive_hero: "英雄",
    revive_remaining: "剩余帧",
    revive_cost: "费用",
    revive_empty: "复活队列为空",
    revive_deaths: "阵亡",
    revive_charges: "扣费",
    hero_died: "英雄阵亡",
    hero_revived: "英雄复活",
    town_hall_queue: "主城升级",
    town_hall: "主城",
    town_hall_tier: "等级",
    town_hall_remaining: "剩余帧",
    town_hall_cost: "费用",
    town_hall_empty: "无升级进行中",
    town_hall_charges: "扣费",
    town_hall_started: "开始",
    town_hall_completed: "完成",
    town_hall_cancelled: "取消",
    town_hall_tier_count: "等级数",
    creep_camps: "野怪营地",
    creep_empty: "无营地数据",
    creep_cleared: "已清",
    creep_alive: "存活",
    creep_hp: "野怪",
    creep_phase: "阶段",
    creep_drops: "掉落",
    creep_rewards: "收益",
    creep_xp: "经验",
    creep_gold: "金币",
    creep_events: "事件",
    creep_seeded: "已布置",
    creep_engaged: "索敌",
    creep_leash_returning: "归巢中",
    creep_leash_returned: "已归巢",
    creep_died: "死亡",
    item_dropped: "掉落",
    item_shop: "物品商店",
    item_shop_bag: "背包",
    item_shop_slot: "槽位",
    item_shop_stock: "库存",
    item_shop_casts: "回城",
    item_shop_facts: "事实",
    item_shop_events: "事件",
    item_shop_empty: "无物品数据",
    item_shop_picked_up: "拾取",
    item_shop_purchased: "购买",
    item_shop_used: "使用",
    item_shop_discarded: "丢弃",
    item_shop_transferred: "移交",
    item_shop_sold: "售卖",
    item_shop_portal_started: "回城开始",
    item_shop_portal_completed: "回城完成",
    item_shop_portal_cancelled: "回城中断",
    item_shop_refreshed: "刷新",
    item_shop_rejected: "拒单",
    fog_of_war: "战争迷雾",
    fog_masked: "未探索",
    fog_fogged: "已探索不可见",
    fog_visible: "可见",
    fog_explored: "已探索",
    fog_phase: "相位",
    fog_day: "白昼",
    fog_night: "夜晚",
    fog_markers: "标记",
    quests_button: "任务",
    menu_button: "菜单(F10)",
    allies_button: "盟友(F11)",
    chat_button: "聊天(F12)",
    upkeep_none: "无维护费",
    upkeep_low: "低维护费",
    upkeep_high: "高维护费",
    level: "等级",
    mana: "魔法",
    quests_panel: "任务（只读）",
    menu_panel: "菜单（只读）",
    allies_panel: "盟友（只读）",
    chat_panel: "聊天（只读）",
    read_only_hint: "只读信息，不生成权威命令",
    training: "训练中",
    inventory: "物品栏",
    abilities: "技能",
    insufficient_gold: "黄金不足",
    insufficient_lumber: "木材不足",
    insufficient_supply: "人口不足",
    insufficient_mana: "法力不足",
    on_cooldown: "冷却中",
    hero: "英雄",
    queue: "队列",
    disabled: "不可用",
};

/// ASCII 基线 HUD 文案：缺字体中性回落与显式 ASCII 路径共用。
pub const ASCII: Texts = Texts {
    window_title: "w3-client",
    hud_title: "Status",
    selection: "Selected",
    resources: "Resources",
    gold: "Gold",
    lumber: "Lumber",
    supply: "Supply",
    production: "Production",
    hp: "HP",
    attack: "ATK",
    armor: "ARM",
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
    faction_random: "Random",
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
    quests_button: "Quests",
    menu_button: "Menu(F10)",
    allies_button: "Allies(F11)",
    chat_button: "Chat(F12)",
    upkeep_none: "No Upkeep",
    upkeep_low: "Low Upkeep",
    upkeep_high: "High Upkeep",
    level: "Level",
    mana: "Mana",
    quests_panel: "Quests (read-only)",
    menu_panel: "Menu (read-only)",
    allies_panel: "Allies (read-only)",
    chat_panel: "Chat (read-only)",
    read_only_hint: "Read-only info; no authoritative command",
    training: "Training",
    inventory: "Inventory",
    abilities: "Abilities",
    insufficient_gold: "Not enough gold",
    insufficient_lumber: "Not enough lumber",
    insufficient_supply: "Not enough supply",
    insufficient_mana: "Not enough mana",
    on_cooldown: "Cooldown",
    hero: "Hero",
    queue: "Queue",
    disabled: "Disabled",
};

/// 前置菜单 / 大厅 / 房间文案（i18n，纯展示数据）。
///
/// 与 [`Texts`] 同一边界：MUST NOT 进日志、权威状态或状态哈希；中文文案
/// 由运行时本机导出字体上屏，缺字体中性回落到 [`MENU_ASCII`]。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// 观察者档位已接线的显式标注。
    pub option_observers_wired: &'static str,
    /// 电脑槽位难度下拉标签。
    pub slot_difficulty: &'static str,
    /// 新手难度标签。
    pub difficulty_newbie: &'static str,
    /// 普通难度标签。
    pub difficulty_normal: &'static str,
    /// 疯狂难度标签。
    pub difficulty_insane: &'static str,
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

/// 中文菜单文案（由运行时本机导出字体上屏）。
pub const MENU: MenuTexts = MenuTexts {
    window_title: "魔兽争霸 III - 局域网菜单",
    main_title: "魔兽争霸 III",
    main_single_player: "单人游戏",
    main_lan: "局域网",
    main_options: "选项",
    main_exit: "退出",
    main_single_player_hint: "单人游戏不属于 1.0 范围",
    player_name: "玩家名",
    lan_title: "局域网",
    lan_games: "游戏列表",
    lan_create: "创建游戏",
    lan_join: "加入游戏",
    lan_refresh: "刷新",
    lan_no_games: "局域网中未发现游戏",
    lan_column_game: "游戏名",
    lan_column_map: "地图",
    lan_column_host: "主机",
    lan_column_slots: "席位",
    create_title: "创建游戏",
    game_name: "游戏名",
    map: "地图",
    map_dir: "地图目录",
    defs_dir: "表目录",
    relay: "中继地址",
    bind: "本地绑定",
    session: "房间会话",
    map_options: "地图选项",
    option_revealed: "地图全亮",
    option_teams_together: "队伍相邻",
    option_lock_teams: "锁定队伍",
    option_resources: "起始资源",
    option_speed: "游戏速度",
    option_observers: "观察者",
    option_not_wired: "仅会话选项，未接入权威结算",
    option_observers_wired: "观察者档位已接线（裁判位为只读观战）",
    slot_difficulty: "难度",
    difficulty_newbie: "新手",
    difficulty_normal: "普通",
    difficulty_insane: "令人发狂",
    countdown: "开始倒计时",
    loading: "已载入",
    room_title: "游戏房间",
    room_slots: "玩家席位",
    slot_race: "种族",
    slot_color: "颜色",
    slot_team: "队伍",
    slot_handicap: "血量百分比",
    slot_kind: "席位",
    slot_open: "开放",
    slot_closed: "关闭",
    slot_computer: "电脑",
    team_none: "无",
    start_game: "开始游戏",
    waiting_host: "等待房主开始游戏",
    chat: "聊天",
    chat_send: "发送",
    chat_hint: "输入消息",
    chat_joined: "加入了游戏",
    chat_left: "离开了游戏",
    chat_starting: "游戏开始",
    chat_disconnected: "房间连接中断",
    chat_rejected: "加入被拒绝",
    chat_preflight_failed: "本机导出数据与房主不一致；请检查地图/表目录",
    chat_load_incomplete: "开始中止：并非所有玩家完成导出核对",
    back: "返回",
    quit: "退出",
    host_hint: "开始游戏前请在房主启动 w3-relay 的 --melee 模式",
};

/// ASCII 基线菜单文案：缺字体中性回落与显式 ASCII 路径共用。
pub const MENU_ASCII: MenuTexts = MenuTexts {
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
    option_observers_wired: "Observers wired (referee seat is read-only)",
    slot_difficulty: "Difficulty",
    difficulty_newbie: "Newbie",
    difficulty_normal: "Normal",
    difficulty_insane: "Insane",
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
