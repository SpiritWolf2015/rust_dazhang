//! 表现层命令卡只读定义表（change `p9-command-hotkeys` / D1 / D2）。
//!
//! 本模块把「按钮 → 既有命令面动作 + 快捷键 + 格位」组织成一张由**编译期
//! 整数 `DefId` 索引**的只读定义表：命令卡为 4 列 × 3 行 = 12 格，格位按
//! `slot = y * 4 + x` 落格，键位字母与命令语义解耦。当前卡由「选中集合类型 +
//! 表现层子菜单栈」决定，每次换卡重建「键 → action」表。
//!
//! 硬红线（ADR 0001 / ADR 0002 / C6 / P9 Q1'）：
//! - 全表为合成 / 原创编译期整数常量，零文件 IO、零真实导出 JSON、
//!   零新增依赖，**不冻结进 `FrozenDefinitions`**；具体经典键位字母一律
//!   `[待核 / 待用户拍板]`、以本机导出 SLK 命令卡热键字段或原版客户端核对，
//!   不冒充原版、不照搬 Warsmash rawcode / 暴雪 abilId / 参考项目原创单位名。
//! - 按钮标识 `def_id` 是表现层装配用的合成整数命名空间（避开冻结定义的
//!   `1xx` / `2xx` / `3xx` / `4xx` / `9xx` 段与类别内唯一 ID），**不是权威
//!   `DefId`**，MUST NOT 进入权威状态 / FNV-1a 状态哈希 /
//!   `SNAPSHOT_VERSION`（当前 30）快照；命令卡 12 格、键→action 表、
//!   子菜单栈全是 HUD 只读派生。
//! - 第二键列表由定义表记录驱动，MUST NOT 用建筑名字符串硬编码白名单
//!   （R1.2 / R13.3）；四族各类新单位 / 建筑各有定义表条目，定义表
//!   4 行 × 9 列按 [`race_row`] 单一 `match Race` 查表点分派。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{DefId, FrozenDefinitions, TownHallTier};

use super::Race;
// 装配层目标表（`p20` 批次 C / D）：A 组夹具的编译期定义表与 FNV 单路径
// 取键集中在 `command_card_targets`，本模块生产段零合成段常量引用。
// `pub use` 转出保持 A 组集成测试 `tests/p8_hud_presentation.rs` 与内联
// 夹具的 import 路径、取值逐字节不变（C11 B 组 / `tasks.md` 4.2）。
pub use super::command_card_targets::{
    CardKind, DEFAULT_COMMAND_TARGETS, RACE_ROWS, RACE_TRAIN_TARGETS, RaceTargetTable,
    TrainCategory,
};
use super::command_card_targets::{
    CommandCardTargets, command_card_def_kinds, race_row, table_target,
};

/// 命令卡列数。
pub const GRID_WIDTH: u8 = 4;
/// 命令卡行数。
pub const GRID_HEIGHT: u8 = 3;
/// 命令卡总格数（4 × 3 = 12）。
pub const CARD_SLOTS: usize = (GRID_WIDTH * GRID_HEIGHT) as usize;

/// 格位公式 `slot = y * 4 + x`：列 `x` 取 0..4、行 `y` 取 0..3。
pub const fn slot(x: u8, y: u8) -> u8 {
    y * GRID_WIDTH + x
}

// 表现层按钮标识命名空间：合成原创编译期整数常量，刻意避开冻结定义的
// `1xx` / `2xx` / `9xx` 段与技能 / 升级 / 物品类别内唯一 ID，避免与任何
// 权威 `DefId` 混淆。这些编号只用来组织定义表，不进权威状态。
/// 按钮标识基准。
pub(crate) const BTN_BASE: DefId = 70_000;
pub(crate) const BTN_MOVE: DefId = BTN_BASE + 1;
pub(crate) const BTN_ATTACK: DefId = BTN_BASE + 2;
pub(crate) const BTN_STOP: DefId = BTN_BASE + 3;
pub(crate) const BTN_GATHER: DefId = BTN_BASE + 4;
pub(crate) const BTN_BUILD_MENU: DefId = BTN_BASE + 5;
pub(crate) const BTN_TRAIN_MENU: DefId = BTN_BASE + 6;
pub(crate) const BTN_CANCEL: DefId = BTN_BASE + 7;
pub(crate) const BTN_BUILD_ALTAR: DefId = BTN_BASE + 8;
pub(crate) const BTN_BUILD_FARM: DefId = BTN_BASE + 9;
pub(crate) const BTN_BUILD_BARRACKS: DefId = BTN_BASE + 10;
pub(crate) const BTN_BUILD_SMITHY: DefId = BTN_BASE + 11;
pub(crate) const BTN_BUILD_HALL: DefId = BTN_BASE + 12;
pub(crate) const BTN_TRAIN_MELEE: DefId = BTN_BASE + 13;
pub(crate) const BTN_TRAIN_RANGED: DefId = BTN_BASE + 14;
pub(crate) const BTN_TRAIN_SIEGE: DefId = BTN_BASE + 15;
pub(crate) const BTN_TRAIN_HERO: DefId = BTN_BASE + 16;
pub(crate) const BTN_SHOP_ITEM: DefId = BTN_BASE + 17;
/// P19 三命令按钮定义（4×3 命令卡内的稳定格位，合成原创编译期整数）。
pub(crate) const BTN_PATROL: DefId = BTN_BASE + 18;
pub(crate) const BTN_HOLD_POSITION: DefId = BTN_BASE + 19;

/// 命令卡类别（当前卡 ID）。表现层局部状态，MUST NOT 进入权威状态 /
/// 状态哈希 / 快照；子菜单栈存的就是这个枚举的序列（D3）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CardId {
    /// 通用主卡：战斗单位 / 未识别实体 / 资源点。
    Main,
    /// 可建造工人主卡：含采集与建造入口。
    Worker,
    /// 生产建筑主卡：含训练入口与取消。
    Producer,
    /// 建造子卡：`B` 打开后的第二键建筑格。
    Build,
    /// 训练子卡：训练具体单位的第二键格。
    Train,
    /// 商店卡：占位（具体键位 / 购买语义 `[待核]`）。
    Shop,
}

/// 定义表里「按钮 → 既有命令面动作」的语义标识（表现层，**不是**新的
/// `CommandKind` / `GameplayCommandKind` 变体，D7 / R13.6）。
///
/// 每个变体最终都映射到 `w3-core` 既有命令面：
/// `CommandKind::{Move, Attack, Stop}` 与
/// `GameplayCommandKind::{Gather, Train, CancelTrain}`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardCommand {
    /// `M`：移动瞄准（进入表现层瞄准态，左键定点才产出 `Move`）。
    MoveAim,
    /// `A`：攻击瞄准（点敌方单位 → 既有 `Attack`；点地面 → P19
    /// `AttackMove`，R13.2:279 由 P19 承接，不再是空命令）。
    AttackAim,
    /// `P`：巡逻瞄准（定点后产出 P19 `CommandKind::Patrol`，R13.2:273）。
    PatrolAim,
    /// `S`：停止（既有 `CommandKind::Stop`；与 Hold 语义不合并）。
    Stop,
    /// `H`：保持位置（P19 `CommandKind::HoldPosition`，R13.2:272），
    /// 与 `Stop` 是不同命令面、MUST NOT 合并（R13.2:280）。
    HoldPosition,
    /// `G`：采集（既有 `GameplayCommandKind::Gather`）。
    Gather,
    /// `B`：打开建造子菜单（入表现层子菜单栈，不生成权威命令）。
    OpenBuildMenu,
    /// 打开训练子菜单（入表现层子菜单栈，不生成权威命令）。
    OpenTrainMenu,
    /// 训练 / 建造具体项：`unit_def` 是既有 `Train { unit_def, is_building }`
    /// 的参数，来自定义表记录而非建筑名白名单（R1.2 / R13.3）。
    TrainUnit { unit_def: DefId, is_building: bool },
    /// 取消（既有 `GameplayCommandKind::CancelTrain`）。
    CancelTrain,
    /// 商店购买物品（既有 `GameplayCommandKind::BuyItem`）；`item_def == 0`
    /// 表示未指定具体货品的占位格，MUST NOT 误映射为 `Gather`（R13.1 / R9.1）。
    ShopItem { item_def: DefId },
}

/// 一格定义记录：按钮 → 命令 + 快捷键 + 格位，键位与命令解耦。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonDef {
    /// 表现层按钮标识（合成原创编译期整数，非权威 `DefId`）。
    pub def_id: DefId,
    /// 格位 `slot = y * 4 + x`。
    pub slot: u8,
    /// 快捷键字母（合成原创，`[待核 / 待用户拍板]`）。
    pub hotkey: char,
    /// 该格映射到的既有命令面动作。
    pub command: CardCommand,
    /// i18n 边界标签（ASCII 文案，MUST NOT 进日志 / 权威状态 / 哈希 / 快照）。
    pub label: &'static str,
}

/// 一张命令卡 = 12 格（含空格位）。空选中由 HUD 层决定不渲染。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandCard {
    pub id: CardId,
    pub buttons: [Option<ButtonDef>; CARD_SLOTS],
}

impl CommandCard {
    /// 由卡类别与按钮条目构造 12 格：按 `slot` 落格，重复格位由后者覆盖，
    /// 越界格位忽略（显式保守，不 panic）。
    pub fn new(id: CardId, entries: &[ButtonDef]) -> Self {
        let mut buttons = [None; CARD_SLOTS];
        for button in entries {
            if let Some(cell) = buttons.get_mut(button.slot as usize) {
                *cell = Some(*button);
            }
        }
        Self { id, buttons }
    }

    /// 取指定格位的按钮定义（含空格位返回 `None`）。
    pub fn at(&self, slot: u8) -> Option<ButtonDef> {
        self.buttons.get(slot as usize).copied().flatten()
    }

    /// 该卡里全部非空按钮（稳定格位顺序）。
    pub fn filled(&self) -> Vec<ButtonDef> {
        self.buttons.iter().flatten().copied().collect()
    }
}

/// 按钮的只读展示元数据（图标路径 / 标签 / 费用 / 提示文案）。
///
/// 从本机导出真值派生，纯表现层数据，MUST NOT 进入权威状态、状态哈希
/// 或快照（ADR 0002 / ADR 0004 / R13.1）。`label` / `tooltip` 属 UI 文案、
/// MUST NOT 写入日志。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonMeta {
    /// 本机导出的图标相对路径（如 `ReplaceableTextures/CommandButtons/BTNFootman`）。
    pub icon_path: Option<String>,
    /// 按钮展示名（导出真值派生，缺项时为空）。
    pub label: String,
    /// 提示文本（含热键与费用，由展示层按 i18n 文案拼装）。
    pub tooltip: String,
    /// 黄金费用（真值缺失保持 0）。
    pub gold_cost: i64,
    /// 木材费用（真值缺失保持 0）。
    pub lumber_cost: i64,
    /// 法力费用（真值缺失保持 0）。
    pub mana_cost: i64,
}

/// 表现层只读定义表：多张卡 + 「`DefId` → 选中集合类型」查表。
///
/// 可注入 `InputState`（DIP）；反向验证通过注入退化目录（全局静态键表）
/// 经真实 `apply` 路径证明 chords 断言失败（C5 / D9）。
/// `truth_cards` / `button_meta` 为本机导出表真值派生段，纯表现层只读，
/// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002 / R13.1）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandCatalog {
    cards: BTreeMap<CardId, CommandCard>,
    pub(crate) def_kinds: BTreeMap<DefId, CardKind>,
    pub(crate) truth_cards: BTreeMap<(DefId, CardId), CommandCard>,
    pub(crate) button_meta: BTreeMap<DefId, ButtonMeta>,
}

/// 构造一格按钮的辅助函数，`slot` 用统一公式计算。
const fn btn(
    def_id: DefId,
    x: u8,
    y: u8,
    hotkey: char,
    command: CardCommand,
    label: &'static str,
) -> ButtonDef {
    ButtonDef {
        def_id,
        slot: slot(x, y),
        hotkey,
        command,
        label,
    }
}

// `TrainCategory` / `RACE_ROWS` / `RaceTargetTable` / `RACE_TRAIN_TARGETS` /
// `DEFAULT_COMMAND_TARGETS` / `race_row` / `table_target` / `CardKind` 与
// `command_card_def_kinds` 已集中在装配层 `command_card_targets`（本文件顶部
// `pub use` 转出），A 组 import 路径与取值逐字节不变。生产段零合成段常量引用。

impl CommandCatalog {
    /// 合成 / 原创标准定义表（全编译期常量，零文件 IO）。
    ///
    /// 保留为**人族装配**的兼容入口：逐字节等于
    /// [`CommandCatalog::for_race`]`(Race::Human)`，既有 12 格 / 键位 / chords
    /// 契约与人族训练目标不变（Q2「人族装配行为逐字节不变」）。
    /// 快捷键字母均为 `[待核]` 的合成配置，不冒充原版经典键位（C6）。
    pub fn standard() -> Self {
        Self::for_race(Race::Human)
    }

    /// 按本地族只读查表构造目录（Q2 / Q1' 生产入口）。
    ///
    /// 目标 `DefId` 全部来自 [`RACE_TRAIN_TARGETS`] 四行：人族 `1xx` /
    /// 兽族 `2xx` / 不死 `3xx` / 暗夜 `4xx`。卡片 12 格 /
    /// `slot = y * 4 + x` / 键位解耦 / 两级 chords / 子菜单栈 /
    /// `Esc` 取消一律原样保留（不是重做 R13 命令卡，C5 / C8）。
    pub fn for_race(race: Race) -> Self {
        Self::for_race_with_targets(race, RACE_TRAIN_TARGETS)
    }

    /// 未知族 / 未确认选族的装配入口：`None` 明确回落到人族段并以英文结构化
    /// `key=value` 日志可诊断（C8 / C9）。生产实现 MUST 传 `Some(race)`。
    pub fn for_optional_race(race: Option<Race>) -> Self {
        match race {
            Some(race) => Self::for_race(race),
            None => {
                log::warn!(
                    target: "w3_client",
                    "command card race fallback: reason=unknown_race fallback=human_segment"
                );
                Self::for_race(Race::Human)
            }
        }
    }

    /// 由「本地族 + 编译期整数 `DefId` 定义表」构造目录（装配 / 反向验证注入点）。
    ///
    /// 生产实现 MUST 用 [`CommandCatalog::for_race`]；本注入点让改坏验红可以
    /// 把定义表退化成「两行都写死 `HUMAN_*`」的旧实现，**真经本构造路径**
    /// 产出目录后，令「兽族训练产兽族目标」断言在缺陷态失败、非旁路模拟
    /// （`CODEBUDDY.md §5` / design D6）。只读派生，MUST NOT 反写权威状态。
    pub fn for_race_with_targets(race: Race, table: RaceTargetTable) -> Self {
        use CardCommand as C;
        let row = race_row(race);
        let t = |category: TrainCategory| table_target(&table, row, category);
        let main = CommandCard::new(
            CardId::Main,
            &[
                btn(BTN_MOVE, 0, 0, 'm', C::MoveAim, "Move"),
                btn(BTN_ATTACK, 1, 0, 'a', C::AttackAim, "Attack"),
                btn(BTN_STOP, 2, 0, 's', C::Stop, "Stop"),
                btn(BTN_CANCEL, 3, 0, 'c', C::CancelTrain, "Cancel"),
                // P19 / R13.2：`P` 巡逻、`H` 保持位置，与 `S` 停止分格。
                btn(BTN_PATROL, 0, 1, 'p', C::PatrolAim, "Patrol"),
                btn(
                    BTN_HOLD_POSITION,
                    1,
                    1,
                    'h',
                    C::HoldPosition,
                    "Hold Position",
                ),
            ],
        );
        let worker = CommandCard::new(
            CardId::Worker,
            &[
                btn(BTN_MOVE, 0, 0, 'm', C::MoveAim, "Move"),
                btn(BTN_ATTACK, 1, 0, 'a', C::AttackAim, "Attack"),
                btn(BTN_STOP, 2, 0, 's', C::Stop, "Stop"),
                btn(BTN_GATHER, 3, 0, 'g', C::Gather, "Gather"),
                btn(BTN_BUILD_MENU, 0, 1, 'b', C::OpenBuildMenu, "Build"),
                // P19 / R13.2：工人卡同样提供 `P` / `H`，键位与命令解耦。
                btn(BTN_PATROL, 1, 1, 'p', C::PatrolAim, "Patrol"),
                btn(
                    BTN_HOLD_POSITION,
                    2,
                    1,
                    'h',
                    C::HoldPosition,
                    "Hold Position",
                ),
                btn(BTN_CANCEL, 3, 2, 'c', C::CancelTrain, "Cancel"),
            ],
        );
        let producer = CommandCard::new(
            CardId::Producer,
            &[
                btn(BTN_TRAIN_MENU, 0, 0, 't', C::OpenTrainMenu, "Train"),
                btn(
                    BTN_TRAIN_MELEE,
                    1,
                    0,
                    'f',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Soldier),
                        is_building: false,
                    },
                    "Footman",
                ),
                btn(
                    BTN_TRAIN_RANGED,
                    2,
                    0,
                    'r',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Ranged),
                        is_building: false,
                    },
                    "Ranged",
                ),
                btn(BTN_CANCEL, 3, 2, 'c', C::CancelTrain, "Cancel"),
            ],
        );
        // 建造子卡：第二键列表全部由定义表记录驱动（TrainUnit 携带目标
        // `DefId`），MUST NOT 用建筑名字符串白名单（R1.2 / R13.3）。
        // 目标 `DefId` 按本地族只读查表：人族 `1xx` / 兽族 `2xx`（Q2）。
        let build = CommandCard::new(
            CardId::Build,
            &[
                btn(
                    BTN_BUILD_ALTAR,
                    0,
                    0,
                    'a',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Altar),
                        is_building: true,
                    },
                    "Altar",
                ),
                btn(
                    BTN_BUILD_FARM,
                    1,
                    0,
                    'f',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Farm),
                        is_building: true,
                    },
                    "Farm",
                ),
                btn(
                    BTN_BUILD_BARRACKS,
                    2,
                    0,
                    'b',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Barracks),
                        is_building: true,
                    },
                    "Barracks",
                ),
                btn(
                    BTN_BUILD_SMITHY,
                    3,
                    0,
                    'g',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Smithy),
                        is_building: true,
                    },
                    "Smithy",
                ),
                btn(
                    BTN_BUILD_HALL,
                    0,
                    1,
                    'e',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::TownHall),
                        is_building: true,
                    },
                    "Hall",
                ),
                btn(BTN_CANCEL, 3, 2, 'c', C::CancelTrain, "Cancel"),
            ],
        );
        // 训练子卡：战斗单位第二键（两族六类新 `DefId` 里的可移动单位，
        // 目标按本地族只读查表，MUST NOT 写死 `HUMAN_*`）。
        let train = CommandCard::new(
            CardId::Train,
            &[
                btn(
                    BTN_TRAIN_MELEE,
                    0,
                    0,
                    'f',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Soldier),
                        is_building: false,
                    },
                    "Footman",
                ),
                btn(
                    BTN_TRAIN_RANGED,
                    1,
                    0,
                    'r',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Ranged),
                        is_building: false,
                    },
                    "Ranged",
                ),
                btn(
                    BTN_TRAIN_SIEGE,
                    2,
                    0,
                    'k',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Siege),
                        is_building: false,
                    },
                    "Siege",
                ),
                btn(
                    BTN_TRAIN_HERO,
                    3,
                    0,
                    'h',
                    C::TrainUnit {
                        unit_def: t(TrainCategory::Hero),
                        is_building: false,
                    },
                    "Hero",
                ),
                btn(BTN_CANCEL, 3, 2, 'c', C::CancelTrain, "Cancel"),
            ],
        );
        // 商店卡：占位（`G` 在此卡复用采集语义，`[待核]` 具体购买键）。
        let shop = Self::command_card_shop();

        let mut cards = BTreeMap::new();
        for card in [main, worker, producer, build, train, shop] {
            cards.insert(card.id, card);
        }

        // `DefId → 选中集合类型` 查表：覆盖既有 6 基线、四族段、
        // P8.1 人族六类、P8.2 兽族六类与 P9 不死 `3xx` / 暗夜 `4xx`
        // 双族新定义（Q1' / Q2 按表补齐四族登记）；未登记 `DefId` 由
        // `kind_of` 回退通用类型，运行时动态实体也能按只读查表派生。
        // 表只读派生，MUST NOT 反写权威状态 / 进哈希 / 快照（ADR 0002）。
        let def_kinds = command_card_def_kinds();

        Self {
            cards,
            def_kinds,
            truth_cards: BTreeMap::new(),
            button_meta: BTreeMap::new(),
        }
    }

    /// FNV 单路径装配接缝（`p20` 批次 C）：命令卡 12 格由当前对局
    /// [`FrozenDefinitions`] 按「分类登记 + 稳定序」派生格位目标，
    /// `def_kinds` 也随注入定义派生，使选中类型切换落在同一 FNV 键集合内。
    /// MUST NOT 使用合成整数段常量；类别不足 MUST 显式报错、不静默回退
    /// 合成默认（R1.4 / R13.1 / R13.6 / ADR 0004）。
    ///
    /// 复用 [`Self::for_race_with_targets`] 的 12 格 / 键位 / chords 布局
    /// （同一输入翻译链），只把目标表与分类登记换成装配层 FNV 派生数据；
    /// A 组合成夹具入口 `standard()` / `for_race()` 逐字节不变。
    pub fn from_definitions(defs: &FrozenDefinitions) -> Result<Self, String> {
        let targets = CommandCardTargets::from_definitions(defs)?;
        let mut catalog = Self::for_race_with_targets(Race::Human, targets.race_table());
        catalog.def_kinds = targets.def_kinds;
        Ok(catalog)
    }

    /// 用现有 LAN 人族开局夹具的工人定义补足命令卡分类。经典导出表未必提供
    /// 可选的 isWorker 行；此处仅补客户端卡片，不改冻结定义或网络身份。
    pub fn for_lan_opening(defs: &FrozenDefinitions) -> Result<Self, String> {
        let mut catalog = Self::from_definitions(defs)?;
        let worker = w3_app::definition_id(super::lan_start::WORKER_ID);
        if defs.units().contains_key(&worker) {
            catalog.def_kinds.insert(worker, CardKind::Worker);
        }
        Ok(catalog)
    }

    /// 按房间选族补该族工人分类：复用 `from_definitions` 的同一目标表 /
    /// 分类登记，只把工人键换成冻结定义按族角色派生的 `DefId`。
    /// 与 `lan_start::race_start_ids` 同源，MUST NOT 静默回落人族。
    pub fn for_lan_race(defs: &FrozenDefinitions, race: Race) -> Result<Self, String> {
        let mut catalog = Self::from_definitions(defs)?;
        let (_, worker) = super::lan_start::race_start_ids(defs, race)?;
        catalog.def_kinds.insert(worker, CardKind::Worker);
        Ok(catalog)
    }

    fn command_card_shop() -> CommandCard {
        use CardCommand as C;
        CommandCard::new(
            CardId::Shop,
            &[
                // 商店格映射到既有 `BuyItem` 命令面，MUST NOT 误映射为 `Gather`（R13.1 / R9.1）。
                btn(
                    BTN_SHOP_ITEM,
                    0,
                    0,
                    'g',
                    C::ShopItem { item_def: 0 },
                    "Item",
                ),
                btn(BTN_CANCEL, 3, 2, 'c', C::CancelTrain, "Cancel"),
            ],
        )
    }

    /// 由显式卡片与 `DefId` 分类表构造目录（装配 / 反向验证注入点）。
    /// 生产实现 MUST 用 `standard()`；本构造函数供注入退化目录证明
    /// 「同一字母随卡切换」断言在全局静态映射下失败（C5 / D9）。
    pub fn from_cards(
        cards: BTreeMap<CardId, CommandCard>,
        def_kinds: BTreeMap<DefId, CardKind>,
    ) -> Self {
        Self {
            cards,
            def_kinds,
            truth_cards: BTreeMap::new(),
            button_meta: BTreeMap::new(),
        }
    }

    /// 取一张卡的 12 格定义；缺卡返回空卡（显式保守，不 panic）。
    pub fn card(&self, id: CardId) -> CommandCard {
        self.cards.get(&id).copied().unwrap_or(CommandCard {
            id,
            buttons: [None; CARD_SLOTS],
        })
    }

    /// 取指定选中实体定义 + 卡类别的 12 格真值卡；未注入该实体真值卡时
    /// 回落到按卡类别的目录卡（D3 / R13.1）。纯只读派生。
    pub fn card_for_def(&self, def_id: DefId, id: CardId) -> CommandCard {
        self.truth_cards
            .get(&(def_id, id))
            .copied()
            .or_else(|| self.truth_cards.get(&(def_id, CardId::Main)).copied())
            .unwrap_or_else(|| self.card(id))
    }

    /// 取按钮真值元数据；缺项返回 `None`（不臆造图标 / 费用）。
    pub fn button_meta(&self, def_id: DefId) -> Option<&ButtonMeta> {
        self.button_meta.get(&def_id)
    }

    /// 注入一条按钮真值元数据（表现层只读，不触碰权威状态 / 哈希 / 快照）。
    pub fn with_button_meta(mut self, def_id: DefId, meta: ButtonMeta) -> Self {
        self.button_meta.insert(def_id, meta);
        self
    }

    /// 已注入真值卡的实体定义集合（稳定 `BTreeMap` 顺序）。
    pub fn truth_card_def_ids(&self) -> Vec<DefId> {
        self.truth_cards
            .keys()
            .map(|(def_id, _)| *def_id)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// 按钮真值元数据条数（只读回归用）。
    pub fn button_meta_count(&self) -> usize {
        self.button_meta.len()
    }

    /// 由 `DefId` 查选中集合类型；未登记项回退通用 `Combat`（按只读查表
    /// 派生，不回退建筑类型白名单、不假定运行时动态实体不可派生）。
    pub fn kind_of(&self, def_id: DefId) -> CardKind {
        self.def_kinds
            .get(&def_id)
            .copied()
            .unwrap_or(CardKind::Combat)
    }

    /// 由选中集合类型定当前主卡（栈为空时）。优先级稳定、确定性：
    /// 工人 > 生产者 > 商店 > 其它（通用）。
    pub fn primary_card(&self, kinds: &[CardKind]) -> CardId {
        if kinds.contains(&CardKind::Worker) {
            CardId::Worker
        } else if kinds.contains(&CardKind::Producer) {
            CardId::Producer
        } else if kinds.contains(&CardKind::Shop) {
            CardId::Shop
        } else {
            CardId::Main
        }
    }

    /// 换卡时重建「键 → action」表：遍历该卡 12 格的非空按钮，取其
    /// `hotkey → command`。旧卡绑定随 `clear()` 一并失效（R13.2 / R13.3）。
    /// 返回 `BTreeMap` 保证跨平台迭代顺序稳定。
    pub fn key_actions(&self, id: CardId) -> BTreeMap<char, CardCommand> {
        self.card(id)
            .filled()
            .into_iter()
            .map(|button| (button.hotkey, button.command))
            .collect()
    }

    /// 建造子卡的第二键列表（由定义表 `Build` 卡记录驱动，非建筑名白名单）。
    pub fn build_buttons(&self) -> Vec<ButtonDef> {
        self.card(CardId::Build)
            .filled()
            .into_iter()
            .filter(|button| {
                matches!(
                    button.command,
                    CardCommand::TrainUnit {
                        is_building: true,
                        ..
                    }
                )
            })
            .collect()
    }

    /// 定义表里作为训练 / 建造目标出现的全部 `DefId`（用于回归核对
    /// P8.1 人族六类新 `DefId` 各有定义表条目，tasks 1.4）。
    pub fn trained_def_ids(&self) -> BTreeSet<DefId> {
        self.cards
            .values()
            .flat_map(|card| card.filled())
            .filter_map(|button| match button.command {
                CardCommand::TrainUnit { unit_def, .. } => Some(unit_def),
                _ => None,
            })
            .collect()
    }

    /// 全部卡片 ID（稳定 `BTreeMap` 顺序）。
    pub fn card_ids(&self) -> Vec<CardId> {
        self.cards.keys().copied().collect()
    }
}

impl Default for CommandCatalog {
    fn default() -> Self {
        Self::standard()
    }
}

/// 主城升级命令卡格位的只读派生（P8.5b / D6 / Q6）。
///
/// 格位出现与否只由冻结定义数据驱动：查 `FrozenDefinitions::is_town_hall`
/// 类别登记与 `tier_requirements()` 需求链，MUST NOT 用建筑名字符串白名单或
/// 硬编码 DefId（R1.2 / R13.3 / R13.7 / C15）。以非经典命名的主城 DefId 只要
/// 登记进定义层类别集合，仍按需求链判定显示格位。
///
/// 具体 `U` 键 / 命令卡第二键绑定属 B 类 `[待核]`、本期不冻结、不入库（Q6），
/// 故本函数只描述「格位是否应出现 + 目标等级」，不产出键位字母。纯只读派生，
/// MUST NOT 反写权威状态、进状态哈希 / 快照 / `first_difference()`（ADR 0002 §5）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeSlot {
    /// 选中主城实体的 DefId（来自装配层只读关联）。
    pub town_hall_def: DefId,
    /// 需求链推导的下一目标等级。
    pub target_tier: TownHallTier,
}

/// 由冻结定义只读派生主城升级格位；非主城或需求链为空返回 `None`。
///
/// 判据只查定义层类别登记与需求链：先 `is_town_hall` 确认选中实体是主城，
/// 再从 `tier_requirements()` 取高于 T1 的最小需求等级作为目标（按 tier 取需求，
/// Warsmash 语义），MUST NOT 按建筑名 / 硬编码 id 判定（R1.2 / R13.3）。
/// `BTreeMap` 稳定顺序遍历，无 `HashMap` 迭代顺序 / 墙钟 / 全局静态字典。
pub fn derive_upgrade_slot(defs: &FrozenDefinitions, town_hall_def: DefId) -> Option<UpgradeSlot> {
    if !defs.is_town_hall(town_hall_def) {
        return None;
    }
    let target_tier = defs
        .tier_requirements()
        .values()
        .copied()
        .filter(|required| *required > TownHallTier::T1)
        .min()?;
    Some(UpgradeSlot {
        town_hall_def,
        target_tier,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use w3_core::DefId;

    use crate::melee::defs::{
        HUMAN_ALTAR, HUMAN_FARM, HUMAN_HERO, HUMAN_PEASANT, HUMAN_RANGED, HUMAN_SIEGE,
        HUMAN_SMITHY, HUMAN_SOLDIER, HUMAN_TOWN_HALL, NEUTRAL_GOLD_MINE, NIGHT_ELF_SOLDIER,
        ORC_SOLDIER, Race, UNDEAD_SOLDIER,
    };

    use super::{
        ButtonDef, CARD_SLOTS, CardCommand, CardId, CardKind, CommandCatalog, GRID_HEIGHT,
        GRID_WIDTH, RACE_ROWS, RACE_TRAIN_TARGETS, RaceTargetTable, TrainCategory, slot,
    };

    /// 人族六类新 `DefId`（tasks 1.4：各有定义表条目）。
    const HUMAN_NEW: [DefId; 6] = [
        HUMAN_RANGED,
        HUMAN_SIEGE,
        HUMAN_FARM,
        HUMAN_ALTAR,
        HUMAN_SMITHY,
        HUMAN_HERO,
    ];

    #[test]
    fn grid_is_four_by_three_with_slot_formula() {
        assert_eq!(GRID_WIDTH, 4);
        assert_eq!(GRID_HEIGHT, 3);
        assert_eq!(CARD_SLOTS, 12);
        assert_eq!(slot(0, 0), 0);
        assert_eq!(slot(3, 0), 3);
        assert_eq!(slot(0, 1), 4);
        assert_eq!(slot(2, 2), 10);
        assert_eq!(slot(3, 2), 11);
        let catalog = CommandCatalog::standard();
        for id in catalog.card_ids() {
            let card = catalog.card(id);
            assert_eq!(card.buttons.len(), 12, "reason=twelve_slots id={id:?}");
            // 每格若非空，其 slot 必须等于它所在的数组下标（落格自洽）。
            for (index, button) in card.buttons.iter().enumerate() {
                if let Some(button) = button {
                    assert_eq!(button.slot as usize, index, "reason=slot_matches_index");
                }
            }
        }
    }

    #[test]
    fn hotkey_is_decoupled_from_command() {
        let catalog = CommandCatalog::standard();
        let original = catalog.card(CardId::Worker).at(slot(3, 0)).unwrap();
        assert_eq!(original.command, CardCommand::Gather);
        // 同一命令换到别的格位 / 改快捷键字母，命令语义不变、键位与命令解耦。
        // `slot(0, 2)` 在 P19 命令卡布局（Worker 第一行 4 格 + 第二行
        // Build / Patrol / Hold + 第三行 Cancel）中仍为空，用于证明定义表
        // 是单一真值源、局部构造的 ButtonDef 不写回目录。
        let moved = ButtonDef {
            slot: slot(0, 2),
            hotkey: 'z',
            ..original
        };
        assert_eq!(moved.command, original.command);
        assert_ne!(moved.hotkey, original.hotkey);
        assert_ne!(moved.slot, original.slot);
        // 定义表是单一真值源：换键不改命令，也不触碰任何冻结定义。
        assert_eq!(catalog.card(CardId::Worker).at(slot(0, 2)), None);
    }

    #[test]
    fn six_human_new_def_ids_have_catalog_entries() {
        let catalog = CommandCatalog::standard();
        let trained = catalog.trained_def_ids();
        for id in HUMAN_NEW {
            assert!(
                trained.contains(&id),
                "reason=missing_training_entry id={id}"
            );
            // 每类也都能由定义表查到选中集合类型（非白名单派生）。
            let _kind = catalog.kind_of(id);
        }
        // 建筑类为建造项、可移动类为训练项，is_building 与目标 DefId 成对出现。
        let build_targets: BTreeSet<DefId> = catalog
            .build_buttons()
            .into_iter()
            .filter_map(|button| match button.command {
                CardCommand::TrainUnit { unit_def, .. } => Some(unit_def),
                _ => None,
            })
            .collect();
        for id in [HUMAN_FARM, HUMAN_ALTAR, HUMAN_SMITHY] {
            assert!(build_targets.contains(&id), "reason=building_entry id={id}");
        }
    }

    #[test]
    fn same_letter_changes_meaning_across_cards() {
        let catalog = CommandCatalog::standard();
        let worker = catalog.key_actions(CardId::Worker);
        let build = catalog.key_actions(CardId::Build);
        let producer = catalog.key_actions(CardId::Producer);
        // `g` 在工人主卡是采集、在建造子卡是建造铁匠铺（不同既有动作）。
        assert_eq!(worker.get(&'g'), Some(&CardCommand::Gather));
        assert_eq!(
            build.get(&'g'),
            Some(&CardCommand::TrainUnit {
                unit_def: HUMAN_SMITHY,
                is_building: true,
            })
        );
        assert_ne!(worker.get(&'g'), build.get(&'g'));
        // `b` 在工人主卡开建造子菜单、在建造子卡是建造兵营。
        assert_eq!(worker.get(&'b'), Some(&CardCommand::OpenBuildMenu));
        assert_ne!(worker.get(&'b'), build.get(&'b'));
        // 换卡重建键表：旧卡独有绑定在新卡不存在。
        assert!(build.get(&'m').is_none(), "reason=old_binding_invalid");
        assert!(producer.get(&'t').is_some(), "reason=producer_rebuild");
    }

    #[test]
    fn kind_lookup_reads_definition_table_not_name_whitelist() {
        let catalog = CommandCatalog::standard();
        assert_eq!(catalog.kind_of(HUMAN_PEASANT), CardKind::Worker);
        assert_eq!(catalog.kind_of(HUMAN_TOWN_HALL), CardKind::Producer);
        assert_eq!(catalog.kind_of(NEUTRAL_GOLD_MINE), CardKind::Resource);
        // 未登记 `DefId`（含运行时动态实体）回退通用类型、仍可派生，
        // 不因名字含 hall / mine / tree 而被白名单误判。
        assert_eq!(catalog.kind_of(999_999), CardKind::Combat);
        let empty = catalog.primary_card(&[]);
        assert_eq!(empty, CardId::Main);
        assert_eq!(
            catalog.primary_card(&[CardKind::Combat, CardKind::Worker]),
            CardId::Worker
        );
        assert_eq!(
            catalog.primary_card(&[CardKind::Combat, CardKind::Producer]),
            CardId::Producer
        );
    }

    /// P9 Q1'：定义表 4 行 × 9 列，四族各自 `for_race` 查表产出本族段
    /// 训练目标；`def_kinds` 四族登记齐全（3.5）。无 `if race` 白名单。
    #[test]
    fn four_race_rows_dispatch_to_own_segment() {
        assert_eq!(RACE_ROWS, 4);
        assert_eq!(RACE_TRAIN_TARGETS.len(), 4);
        let segments: [(Race, std::ops::Range<DefId>, DefId); 4] = [
            (Race::Human, 100..200, HUMAN_SOLDIER),
            (Race::Orc, 200..300, ORC_SOLDIER),
            (Race::Undead, 300..400, UNDEAD_SOLDIER),
            (Race::NightElf, 400..500, NIGHT_ELF_SOLDIER),
        ];
        for (race, segment, soldier) in segments {
            let catalog = CommandCatalog::for_race(race);
            let targets = catalog.trained_def_ids();
            assert!(
                !targets.is_empty(),
                "reason=catalog_not_empty race={race:?}"
            );
            assert!(
                targets.iter().all(|id| segment.contains(id)),
                "reason=all_targets_in_race_segment race={race:?}"
            );
            assert!(
                targets.contains(&soldier),
                "reason=soldier_target_present race={race:?} def={soldier}"
            );
            // 定义表登记：四族工人 / 主城都能查到选中集合类型。
            assert_eq!(catalog.kind_of(race.peasant()), CardKind::Worker);
            assert_eq!(catalog.kind_of(race.town_hall()), CardKind::Producer);
            assert_eq!(catalog.kind_of(race.hero()), CardKind::Hero);
        }
        // 表四行逐行 9 列全 `Some`，且四行目标两两不相交。
        for row in RACE_TRAIN_TARGETS {
            assert!(row.iter().all(Option::is_some));
        }
        let rows: Vec<BTreeSet<DefId>> = RACE_TRAIN_TARGETS
            .iter()
            .map(|row| row.iter().filter_map(|id| *id).collect())
            .collect();
        for (index, a) in rows.iter().enumerate() {
            for b in rows.iter().skip(index + 1) {
                assert!(a.is_disjoint(b), "reason=race_rows_disjoint");
            }
        }
    }

    /// 被反向验证的断言：给定族的命令卡训练目标全部落在该族段内
    /// （四族按表分派的形式化判据）。
    fn catalog_targets_own_segment(catalog: &CommandCatalog, race: Race) -> bool {
        let (lo, hi) = match race {
            Race::Human => (100, 200),
            Race::Orc => (200, 300),
            Race::Undead => (300, 400),
            Race::NightElf => (400, 500),
            // 随机族 MUST 在装配前解析；夹具返回空段使判据必失败。
            Race::Random => (0, 0),
        };
        let targets = catalog.trained_def_ids();
        !targets.is_empty() && targets.iter().all(|id| (lo..hi).contains(id))
    }

    /// 退化定义表（缺陷态 1：「散落 `if race` 白名单」）：四行都写死
    /// 人族目标（等价旧实现「所有族都返回 `HUMAN_*`」），仍经真实
    /// [`CommandCatalog::for_race_with_targets`] 生产路径注入，非旁路模拟。
    fn degenerate_human_only_table() -> RaceTargetTable {
        [RACE_TRAIN_TARGETS[0]; RACE_ROWS]
    }

    /// 退化定义表（缺陷态 2：「`RACE_TRAIN_TARGETS` 缺行 / 回落静默」）：
    /// 不死 / 暗夜两行整行 `None`，模拟新族行缺登记且静默回落到人族段。
    fn degenerate_missing_p9_rows_table() -> RaceTargetTable {
        let mut table = RACE_TRAIN_TARGETS;
        table[2] = [None; TrainCategory::COUNT];
        table[3] = [None; TrainCategory::COUNT];
        table
    }

    /// 反向验证·修复态（形态①）：正式四族查表目录全部通过「本族段」断言。
    #[test]
    fn reverse_validation_four_race_formal_passes_own_segment() {
        for race in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
            assert!(
                catalog_targets_own_segment(&CommandCatalog::for_race(race), race),
                "reason=formal_four_race_passes race={race:?}"
            );
        }
    }

    /// 反向验证·缺陷态（形态①，元断言防退化）：退化实现「散落白名单」
    /// 与「缺行 / 回落静默」在 `for_race_with_targets` 生产路径下，令
    /// 不死 / 暗夜族的「本族段」断言必然失败；正式实现仍通过（元断言）。
    /// 退化实现须真经 `race_row()` / `table_target` 生产路径，非旁路模拟。
    #[test]
    fn reverse_validation_whitelist_and_missing_rows_degenerate_fail_the_same_assertion() {
        let white = degenerate_human_only_table();
        let missing = degenerate_missing_p9_rows_table();
        for race in [Race::Undead, Race::NightElf] {
            let degenerate_white = CommandCatalog::for_race_with_targets(race, white);
            let degenerate_missing = CommandCatalog::for_race_with_targets(race, missing);
            assert!(
                !catalog_targets_own_segment(&degenerate_white, race),
                "reason=whitelist_degenerate_must_fail race={race:?}"
            );
            assert!(
                !catalog_targets_own_segment(&degenerate_missing, race),
                "reason=missing_rows_degenerate_must_fail race={race:?}"
            );
            // 元断言：正式实现仍通过，证明缺陷被抓出而非断言失效。
            assert!(catalog_targets_own_segment(
                &CommandCatalog::for_race(race),
                race
            ));
        }
        // 人族行不受退化影响（退化只破坏新族分派，不污染人族基线）。
        assert_eq!(
            CommandCatalog::for_race_with_targets(Race::Human, white),
            CommandCatalog::standard()
        );
    }
}

#[cfg(test)]
#[path = "command_card_fnv_tests.rs"]
mod fnv_tests;
