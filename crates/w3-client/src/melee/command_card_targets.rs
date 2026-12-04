//! 命令卡 12 格的装配层目标表（`p20` 批次 C）。
//!
//! 本模块把 A 组合成夹具的**编译期定义表**（`CardKind` / `TrainCategory`
//! / 四族训练目标表 / `DefId → CardKind` 登记）集中到装配层，使
//! `command_card.rs` 生产段零 `defs::*` 引用（C11 B 组 / `tasks.md` 3.1）；
//! 全部 `pub` 项由 [`super::command_card`] `pub use` 转出，A 组集成测试
//! `tests/p8_hud_presentation.rs` 与内联夹具的 import 路径、取值逐字节不变。
//!
//! 同时新增 [`CommandCardTargets::from_definitions`] 作为 FNV 单路径：格位
//! 目标 `DefId` 从当前对局 [`FrozenDefinitions`] 按「分类登记
//! （`UnitDef.speed_raw` 可移动单位 / 建筑）+ `BTreeMap` 稳定序」取键，
//! MUST NOT 使用合成整数段常量、类别不足 MUST 显式报错
//! （R1.4 / R13.1 / R13.6 / ADR 0004）。

use std::collections::BTreeMap;

use w3_core::{DefId, FrozenDefinitions};

use super::defs::{
    BARRACKS, GOLD_MINE, HUMAN_ALTAR, HUMAN_BARRACKS, HUMAN_FARM, HUMAN_HERO, HUMAN_PEASANT,
    HUMAN_RANGED, HUMAN_SIEGE, HUMAN_SMITHY, HUMAN_SOLDIER, HUMAN_TOWN_HALL, NEUTRAL_GOLD_MINE,
    NEUTRAL_TREE, NIGHT_ELF_ALTAR, NIGHT_ELF_BARRACKS, NIGHT_ELF_FARM, NIGHT_ELF_HERO,
    NIGHT_ELF_PEASANT, NIGHT_ELF_RANGED, NIGHT_ELF_SIEGE, NIGHT_ELF_SMITHY, NIGHT_ELF_SOLDIER,
    NIGHT_ELF_TOWN_HALL, ORC_ALTAR, ORC_BARRACKS, ORC_FARM, ORC_HERO, ORC_PEASANT, ORC_RANGED,
    ORC_SIEGE, ORC_SMITHY, ORC_SOLDIER, ORC_TOWN_HALL, PEASANT, Race, SOLDIER, TOWN_HALL, TREE,
    UNDEAD_ALTAR, UNDEAD_BARRACKS, UNDEAD_FARM, UNDEAD_HERO, UNDEAD_PEASANT, UNDEAD_RANGED,
    UNDEAD_SIEGE, UNDEAD_SMITHY, UNDEAD_SOLDIER, UNDEAD_TOWN_HALL,
};

/// 选中集合类型：由装配层 `EntityId → DefId` 关联查定义表得到，
/// MUST NOT 用 `EntityKind` match 或建筑名字符串白名单判定（R1.2 / D2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardKind {
    Worker,
    Producer,
    Combat,
    Hero,
    Shop,
    Resource,
    Empty,
}

/// 命令卡训练 / 建造目标的类别键（编译期整数 `DefId` 定义表的列索引）。
///
/// 纯表现层枚举，MUST NOT 进入权威状态 / 状态哈希 / 快照；键位与命令解耦，
/// 分派只经 [`super::command_card::CommandCatalog::for_race_with_targets`]
/// 的只读定义表查表（R1.2 / design D2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainCategory {
    Soldier,
    Ranged,
    Siege,
    Hero,
    Altar,
    Farm,
    Barracks,
    Smithy,
    TownHall,
}

impl TrainCategory {
    /// 定义表列数。
    pub const COUNT: usize = 9;

    /// 该类别在定义表中的列下标（编译期常量，不引入运行时分支判断）。
    pub const fn index(self) -> usize {
        match self {
            Self::Soldier => 0,
            Self::Ranged => 1,
            Self::Siege => 2,
            Self::Hero => 3,
            Self::Altar => 4,
            Self::Farm => 5,
            Self::Barracks => 6,
            Self::Smithy => 7,
            Self::TownHall => 8,
        }
    }
}

/// 定义表行数：四族各一行（人族 `1xx` / 兽族 `2xx` / 不死 `3xx` /
/// 暗夜 `4xx`，P9 / Q1' 双族全量）。
pub const RACE_ROWS: usize = 4;

/// 按族只读查表的编译期整数 `DefId` 定义表类型：行 = 种族段，列 = 目标类别。
///
/// `None` 表示该类别缺登记（由 [`table_target`] 明确回落到人族段默认并以
/// 英文结构化日志可诊断）。全部 `Some` 表项来自 `defs.rs` 的合成原创
/// 编译期整数常量，零文件 IO、不冻结进 `FrozenDefinitions`、不入库
/// （ADR 0001 / ADR 0004 / Q2 拍板 `[待核]`）。
pub type RaceTargetTable = [[Option<DefId>; TrainCategory::COUNT]; RACE_ROWS];

/// 四族训练 / 建造目标定义表（编译期常量）。
///
/// 人族行全部落在 `1xx` 段、兽族行 `2xx`、不死行 `3xx`、暗夜行 `4xx`；
/// Producer / Build / Train 卡的 `TrainUnit { unit_def, .. }` 一律经本表
/// 查表得到，MUST NOT 在卡片构造处写死某一族的 `DefId`（Q2 / R2 / R4 /
/// R13.3 / Q1'）。行序与 [`race_row`] 的查表映射一一对应。
pub const RACE_TRAIN_TARGETS: RaceTargetTable = [
    [
        Some(HUMAN_SOLDIER),
        Some(HUMAN_RANGED),
        Some(HUMAN_SIEGE),
        Some(HUMAN_HERO),
        Some(HUMAN_ALTAR),
        Some(HUMAN_FARM),
        Some(HUMAN_BARRACKS),
        Some(HUMAN_SMITHY),
        Some(HUMAN_TOWN_HALL),
    ],
    [
        Some(ORC_SOLDIER),
        Some(ORC_RANGED),
        Some(ORC_SIEGE),
        Some(ORC_HERO),
        Some(ORC_ALTAR),
        Some(ORC_FARM),
        Some(ORC_BARRACKS),
        Some(ORC_SMITHY),
        Some(ORC_TOWN_HALL),
    ],
    [
        Some(UNDEAD_SOLDIER),
        Some(UNDEAD_RANGED),
        Some(UNDEAD_SIEGE),
        Some(UNDEAD_HERO),
        Some(UNDEAD_ALTAR),
        Some(UNDEAD_FARM),
        Some(UNDEAD_BARRACKS),
        Some(UNDEAD_SMITHY),
        Some(UNDEAD_TOWN_HALL),
    ],
    [
        Some(NIGHT_ELF_SOLDIER),
        Some(NIGHT_ELF_RANGED),
        Some(NIGHT_ELF_SIEGE),
        Some(NIGHT_ELF_HERO),
        Some(NIGHT_ELF_ALTAR),
        Some(NIGHT_ELF_FARM),
        Some(NIGHT_ELF_BARRACKS),
        Some(NIGHT_ELF_SMITHY),
        Some(NIGHT_ELF_TOWN_HALL),
    ],
];

/// 缺表项 / 未知族的明确默认回落（人族段编译期整数常量）。
///
/// 不以族名 / `H`/`O` id 前缀推断机制（R1.2），只按类别列取编译期常量；
/// 回落发生时由 [`table_target`] 以英文结构化 `key=value` 日志明确报告。
pub const DEFAULT_COMMAND_TARGETS: [DefId; TrainCategory::COUNT] = [
    HUMAN_SOLDIER,
    HUMAN_RANGED,
    HUMAN_SIEGE,
    HUMAN_HERO,
    HUMAN_ALTAR,
    HUMAN_FARM,
    HUMAN_BARRACKS,
    HUMAN_SMITHY,
    HUMAN_TOWN_HALL,
];

/// 本地族 → 定义表行（**唯一一处 `match race`**，四族查表点）。
///
/// 这是表索引查表、不是玩法规则分支：卡片构造处一律通过
/// [`table_target`] 取目标，MUST NOT 散落 `if race { HUMAN_* } else { ORC_* }`
/// 白名单（R1.2 / R13.3 / D6）。
pub const fn race_row(race: Race) -> usize {
    match race {
        Race::Human => 0,
        Race::Orc => 1,
        Race::Undead => 2,
        Race::NightElf => 3,
    }
}

/// 按本地族 + 类别从定义表只读查出目标 `DefId`。
///
/// 缺表项（行 / 列越界）SHALL 明确回落到人族段默认并以英文结构化
/// `key=value` 日志可诊断，MUST NOT 静默产出错误族目标（C8 / C9）。
pub fn table_target(table: &RaceTargetTable, row: usize, category: TrainCategory) -> DefId {
    let fallback = DEFAULT_COMMAND_TARGETS[category.index()];
    let resolved = table
        .get(row)
        .and_then(|entries| entries.get(category.index()))
        .copied()
        .flatten();
    match resolved {
        Some(def_id) => def_id,
        None => {
            log::warn!(
                target: "w3_client",
                "command card target fallback: reason=table_entry_absent row={} category={:?} fallback_def_id={}",
                row, category, fallback
            );
            fallback
        }
    }
}

/// A 组合成夹具的 `DefId → 选中集合类型` 只读登记（48 条，逐字节等价于
/// 改动前 `command_card.rs::command_card_def_kinds`）。
///
/// 表只读派生，MUST NOT 反写权威状态 / 进哈希 / 快照（ADR 0002）。
pub fn command_card_def_kinds() -> BTreeMap<DefId, CardKind> {
    [
        (SOLDIER, CardKind::Combat),
        (PEASANT, CardKind::Worker),
        (TOWN_HALL, CardKind::Producer),
        (BARRACKS, CardKind::Producer),
        (GOLD_MINE, CardKind::Resource),
        (TREE, CardKind::Resource),
        (HUMAN_PEASANT, CardKind::Worker),
        (HUMAN_SOLDIER, CardKind::Combat),
        (HUMAN_TOWN_HALL, CardKind::Producer),
        (HUMAN_BARRACKS, CardKind::Producer),
        (HUMAN_RANGED, CardKind::Combat),
        (HUMAN_SIEGE, CardKind::Combat),
        (HUMAN_FARM, CardKind::Producer),
        (HUMAN_ALTAR, CardKind::Producer),
        (HUMAN_SMITHY, CardKind::Producer),
        (HUMAN_HERO, CardKind::Hero),
        (ORC_PEASANT, CardKind::Worker),
        (ORC_SOLDIER, CardKind::Combat),
        (ORC_TOWN_HALL, CardKind::Producer),
        (ORC_BARRACKS, CardKind::Producer),
        (ORC_RANGED, CardKind::Combat),
        (ORC_SIEGE, CardKind::Combat),
        (ORC_FARM, CardKind::Producer),
        (ORC_ALTAR, CardKind::Producer),
        (ORC_SMITHY, CardKind::Producer),
        (ORC_HERO, CardKind::Hero),
        (UNDEAD_PEASANT, CardKind::Worker),
        (UNDEAD_SOLDIER, CardKind::Combat),
        (UNDEAD_TOWN_HALL, CardKind::Producer),
        (UNDEAD_BARRACKS, CardKind::Producer),
        (UNDEAD_RANGED, CardKind::Combat),
        (UNDEAD_SIEGE, CardKind::Combat),
        (UNDEAD_FARM, CardKind::Producer),
        (UNDEAD_ALTAR, CardKind::Producer),
        (UNDEAD_SMITHY, CardKind::Producer),
        (UNDEAD_HERO, CardKind::Hero),
        (NIGHT_ELF_PEASANT, CardKind::Worker),
        (NIGHT_ELF_SOLDIER, CardKind::Combat),
        (NIGHT_ELF_TOWN_HALL, CardKind::Producer),
        (NIGHT_ELF_BARRACKS, CardKind::Producer),
        (NIGHT_ELF_RANGED, CardKind::Combat),
        (NIGHT_ELF_SIEGE, CardKind::Combat),
        (NIGHT_ELF_FARM, CardKind::Producer),
        (NIGHT_ELF_ALTAR, CardKind::Producer),
        (NIGHT_ELF_SMITHY, CardKind::Producer),
        (NIGHT_ELF_HERO, CardKind::Hero),
        (NEUTRAL_GOLD_MINE, CardKind::Resource),
        (NEUTRAL_TREE, CardKind::Resource),
    ]
    .into_iter()
    .collect()
}

/// FNV 单路径的命令卡目标集合（装配层只读派生，MUST NOT 进权威状态）。
///
/// `train` 按 [`TrainCategory::index`] 顺序登记 9 类格位目标；`def_kinds`
/// 由当前对局定义的分类登记派生，供 `CommandCatalog::kind_of` 随选中
/// 类型切换（`specs/command-hotkeys/spec.md`「12 格由对局定义派生」）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandCardTargets {
    pub train: [DefId; TrainCategory::COUNT],
    pub def_kinds: BTreeMap<DefId, CardKind>,
}

impl CommandCardTargets {
    /// 从当前对局冻结定义按「分类登记 + 稳定序」取键。
    ///
    /// 分类登记：前 4 类（士兵 / 远程 / 攻城 / 英雄）取 `units()` 中
    /// `speed_raw > 0` 的可移动战斗单位（R1.4 / D5 数据驱动，建筑与
    /// 资源点 MUST NOT 混进训练格）；后 5 类（祭坛 / 农场 / 兵营 /
    /// 铁匠铺 / 主城）取 `speed_raw == 0` 的建筑。各类内按
    /// `BTreeMap<DefId, _>` 键的稳定升序取前若干个，MUST NOT 把不同
    /// 类别的键混在一起按裸散列数值盲取（design D1 Risks / D5）。
    /// 任一类别数量不足 MUST 显式报错、不静默回退合成默认
    /// （ADR 0001 / 0004 / R12.7 / R13.1）。
    pub fn from_definitions(defs: &FrozenDefinitions) -> Result<Self, String> {
        let roles = defs.faction_unit_roles();
        let mut movable: Vec<DefId> = Vec::new();
        let mut buildings: Vec<DefId> = Vec::new();
        for (&def_id, unit) in defs.units() {
            if unit.speed_raw > 0 {
                movable.push(def_id);
            } else {
                buildings.push(def_id);
            }
        }
        if movable.len() < 4 {
            return Err(format!(
                "command card targets: reason=insufficient_trainable_units count={}",
                movable.len()
            ));
        }
        if buildings.len() < 5 {
            return Err(format!(
                "command card targets: reason=insufficient_buildings count={}",
                buildings.len()
            ));
        }
        let train = [
            movable[0],
            movable[1],
            movable[2],
            movable[3],
            buildings[0],
            buildings[1],
            buildings[2],
            buildings[3],
            buildings[4],
        ];
        let mut def_kinds = BTreeMap::new();
        for &def_id in &movable {
            let kind = if roles.get(&def_id).is_some_and(|role| role.is_worker) {
                CardKind::Worker
            } else {
                CardKind::Combat
            };
            def_kinds.insert(def_id, kind);
        }
        for &def_id in &buildings {
            def_kinds.insert(def_id, CardKind::Producer);
        }
        Ok(Self { train, def_kinds })
    }

    /// FNV 空间不分种族行：4 行都指向同一组当前对局定义目标，使
    /// `for_race_with_targets` 无论选中哪一族行都取到同一 FNV 键集合。
    pub fn race_table(&self) -> RaceTargetTable {
        [self.train.map(Some); RACE_ROWS]
    }
}
