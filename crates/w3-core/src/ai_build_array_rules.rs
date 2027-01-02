//! 四族有序建造表、`census`、运行预算与 `setProduce` 四分派规则（伞 change 第 4 项子 change）。
//!
//! 只读对照（`openwar3` MIT 固定提交 `f66d2830`，用 Rust 重写等价逻辑、不复制源文件）：
//! K1 `src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、
//! `undead.ts:150-180`（四族祭坛 / 兵营 / 农民行的有序建造表）；
//! K2 `src/ai/aiPlayer.ts:311`（`buildList`）、`:860`（`runBuildLoop` 运行预算与首个
//! 买不起行 halt）、`:891-895`（`releaseStall`）、`:1110`（`setProduce` 四分派）、
//! `:1372`（`placeStructure`）、`:2550`（`censusOf` 按单位类型重建）；
//! K3 `src/ai/index.ts:248-266`（`buildPass` 稳定顺序）、`:33,35`（`BUILD_PERIOD` /
//! `ATTACK_PERIOD`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R3.2` / `R3.3` / `S1`。
//!
//! 本模块只登记编译期语义形状 + 只读冻结定义层判据：四族真实族码由
//! `census` 的角色登记派生，建造行由 `RaceProfile.build_rows` ×
//! `BUILD_ORDER_RULES` × `BUILD_ARRAY_SEMANTICS` 精确查表组合，`DefId` 一律
//! 按冻结真值（角色 / 祭坛 / 英雄 / 主城 / 造价 / 人口 / 生产选项 / tier 需求）
//! 数据驱动解析，MUST NOT 按 `rank` 取模从全部 `defs.units()` 键挑 `DefId`、
//! MUST NOT 用名字 / rawcode 白名单分派（OCP / DIP / R1.2 / R13.3）。
//! 上游浮点秒周期在此一律换算为 30 Hz 纯整数帧；合成中性周期与 census 阈值
//! `[待核]`，按 ADR 0004 运行时读本机合法导出表注入，不冻结编译期玩法真值。
//! 本模块不写 `RtsMatch`、不新增权威运行态字段 / 随机流 / 帧阶段 / 命令变体，
//! 不进 `compute_state_hash()` / `SNAPSHOT_VERSION` 快照 /
//! `first_difference()`，不 bump 三版本号（ADR 0001 / 0002 / 0004）。
//! 伞 change 第 7 项起，升级行 / `Research` / `UpgradeTownHall` 的真值准入
//! 一律转交 `ai_research_tier_rules` 的纯函数规则：真实升级 ID、费用、
//! 前置与主城 T1→T2→T3 链按冻结定义层查表，空需求链显式拒单。
//! B1 修复：升级行经 `select_research` 消费 `ResearchAdmission` 的权威态
//! 投影挑当前合格真值行，本行无合格研发只跳过（不 halt），避免首个
//! 研发入槽 / 完成后永久停在升级行、后续建造与 tier 链不可达。

use std::collections::{BTreeMap, BTreeSet};

use crate::ability_system::FactionSlot;
use crate::ai_build_order_rules::{allows_build_order, build_order_rule};
use crate::ai_difficulty_rules::AiDifficulty;
use crate::ai_economy_rules::SHAPED_LOGIC_FPS;
use crate::ai_race_profiles::race_profile;
use crate::ai_research_tier_rules::{
    ResearchAdmission, research_admission, select_research, select_town_hall_upgrade,
    tier_chain_is_registered,
};
use crate::entity::EntityId;
use crate::gameplay::{DefId, FrozenDefinitions, GameplayCommandKind, TownHallTier};

/// 合成中性建造 pass 秒周期形状（对应上游 `BUILD_PERIOD`；真值 `[待核]`）。
pub const SHAPED_BUILD_PERIOD_SECONDS: u64 = 2;
/// 合成中性攻击 pass 秒周期形状（对应上游 `ATTACK_PERIOD`；真值 `[待核]`）。
pub const SHAPED_ATTACK_PERIOD_SECONDS: u64 = 1;

/// 上游浮点秒周期换算为 30 Hz 纯整数帧；无 `f32` / `f64`、无墙钟（ADR 0002 §2）。
pub fn build_period_frames() -> u64 {
    SHAPED_BUILD_PERIOD_SECONDS
        .saturating_mul(SHAPED_LOGIC_FPS)
        .max(1)
}

/// 攻击 pass 的整数帧周期（合成中性形状，真值 `[待核]`）。
pub fn attack_period_frames() -> u32 {
    u32::try_from(
        SHAPED_ATTACK_PERIOD_SECONDS
            .saturating_mul(SHAPED_LOGIC_FPS)
            .max(1),
    )
    .unwrap_or(u32::MAX)
}

/// 建造 pass 是否在本整数帧到期；周期只由冻结形状派生，不读渲染帧率 / 墙钟。
pub fn build_pass_due(frame: u64) -> bool {
    frame % build_period_frames() == 0
}

/// `setProduce` 四类落点（训练 / 升级 / 放置 / 扩张，K2 `:1100-1132`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProduceRoute {
    /// 非建筑单位由能生产它的既有实体训练。
    Train,
    /// 科技 / 升级行走既有研发命令面。
    Research,
    /// 建筑由工人按整数格坐标放置。
    Place,
    /// 主城 tier 升级 / 新主城扩张。
    Expand,
}

impl ProduceRoute {
    /// 四分派稳定顺序。
    pub const ALL: [Self; 4] = [Self::Train, Self::Research, Self::Place, Self::Expand];

    /// 稳定单字节码（1..=4，供诊断 / 回归判据）。
    pub const fn code(self) -> u8 {
        match self {
            Self::Train => 1,
            Self::Research => 2,
            Self::Place => 3,
            Self::Expand => 4,
        }
    }
}

/// 建造行的语义选择器：只按冻结定义层数据判定，不含任何 `DefId` 白名单。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowTarget {
    /// 本族工人（角色 `is_worker` 且非建筑）。
    Worker,
    /// 祭坛（`altar_defs` 类别表）。
    Altar,
    /// 人口建筑（造价真值 `food_made > 0`）。
    Supply,
    /// 生产者建筑（`production_options` 键且建筑角色）。
    Producer,
    /// 英雄（`hero_defs` 类别表）。
    Hero,
    /// 军队单位（被某生产者列出、tier 需求不高于本行等级）。
    Army,
    /// 主城（`town_hall_defs` 类别表）。
    TownHall,
    /// 科技（`upgrade_costs` 键且前置 tier 不高于本行等级）。
    Upgrade,
}

impl RowTarget {
    /// 稳定单字节码（1..=8）。
    pub const fn code(self) -> u8 {
        match self {
            Self::Worker => 1,
            Self::Altar => 2,
            Self::Supply => 3,
            Self::Producer => 4,
            Self::Hero => 5,
            Self::Army => 6,
            Self::TownHall => 7,
            Self::Upgrade => 8,
        }
    }
}

/// 一条建造行语义记录：行码 → 语义列。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildArraySemantics {
    /// 稳定行码（与 `BUILD_ORDER_RULES.code` / `RaceProfile.build_rows` 对齐）。
    pub code: u8,
    /// 语义选择器。
    pub target: RowTarget,
    /// 四分派落点。
    pub route: ProduceRoute,
    /// `census` 的「至少拥有」阈值形状（真值 `[待核]` 按 ADR 0004 注入）。
    pub minimum_owned: u32,
}

/// 四族有序建造行的语义静态表（按行码升序、无重复）。
///
/// 前三行对齐 K1 四族共有的农民 / 祭坛 / 兵营行序；行 4–8 由四族
/// `RaceProfile.build_rows` 各自的末行分派到供给 / 生产者 / 扩张 / 英雄 /
/// 军队，保证四族建造表不同且四类落点都有真实命令面承接。
pub const BUILD_ARRAY_SEMANTICS: &[BuildArraySemantics] = &[
    BuildArraySemantics {
        code: 1,
        target: RowTarget::Worker,
        route: ProduceRoute::Train,
        minimum_owned: 1,
    },
    BuildArraySemantics {
        code: 2,
        target: RowTarget::Upgrade,
        route: ProduceRoute::Research,
        minimum_owned: 1,
    },
    BuildArraySemantics {
        code: 3,
        target: RowTarget::Altar,
        route: ProduceRoute::Place,
        minimum_owned: 1,
    },
    BuildArraySemantics {
        code: 4,
        target: RowTarget::Supply,
        route: ProduceRoute::Place,
        minimum_owned: 1,
    },
    BuildArraySemantics {
        code: 5,
        target: RowTarget::Producer,
        route: ProduceRoute::Place,
        minimum_owned: 1,
    },
    // 扩张行要求至少两处主城（合成中性阈值形状，真值 `[待核]`）；单主城时
    // 先走 `UpgradeTownHall` 的 tier 升级落点，不误判为已满足。
    BuildArraySemantics {
        code: 6,
        target: RowTarget::TownHall,
        route: ProduceRoute::Expand,
        minimum_owned: 2,
    },
    BuildArraySemantics {
        code: 7,
        target: RowTarget::Hero,
        route: ProduceRoute::Train,
        minimum_owned: 1,
    },
    BuildArraySemantics {
        code: 8,
        target: RowTarget::Army,
        route: ProduceRoute::Train,
        minimum_owned: 1,
    },
];

/// 精确查表：未知行码显式返回 `None`，不回落默认行。
pub fn build_array_semantics(code: u8) -> Option<&'static BuildArraySemantics> {
    BUILD_ARRAY_SEMANTICS
        .iter()
        .find(|semantics| semantics.code == code)
}

/// 一条展开后的有序建造行（owned，不进权威状态）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildArrayRow {
    /// 稳定行码（来自四族 `build_rows` 的声明顺序）。
    pub code: u8,
    /// 四分派落点。
    pub route: ProduceRoute,
    /// 语义选择器。
    pub target: RowTarget,
    /// 行等级形状（作 tier 需求上限，**不作键表下标**）。
    pub rank: u8,
    /// census 阈值形状。
    pub minimum_owned: u32,
}

/// 四族真实族码 × 难度 → 按 `build_rows` 声明次序展开的有序建造行。
///
/// 三张表精确查表组合，未知族码 / 未登记行 / 难度不允许的行显式剔除；
/// 返回的 `Vec` 保持四族表内稳定序，不按哈希序重排、不静默回落默认族。
pub fn build_array_rows(race_code: u8, difficulty: AiDifficulty) -> Vec<BuildArrayRow> {
    let Some(profile) = race_profile(race_code) else {
        return Vec::new();
    };
    profile
        .build_rows
        .iter()
        .filter_map(|&code| {
            let rule = build_order_rule(code)?;
            let semantics = build_array_semantics(code)?;
            if !allows_build_order(difficulty, rule) {
                return None;
            }
            Some(BuildArrayRow {
                code,
                route: semantics.route,
                target: semantics.target,
                rank: rule.rank,
                minimum_owned: semantics.minimum_owned,
            })
        })
        .collect()
}

/// 只读 census：按 `DefId` / 角色统计目标席已拥有单位（稳定 `EntityId` / `DefId` 序）。
///
/// 对应 K2 `censusOf` 的「每个 build pass 按单位类型重建」语义；全部是
/// owned 副本，不写 `RtsMatch`、不进状态哈希 / 快照 / `first_difference()`。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BuildCensus {
    /// `DefId` → 已拥有计数（稳定键序）。
    pub counts: BTreeMap<DefId, u64>,
    /// 定义层角色码 → 计数（稳定键序）。
    pub role_counts: BTreeMap<u8, u64>,
    /// 目标席实体 → 定义（稳定 `EntityId` 序）。
    pub owned: Vec<(EntityId, DefId)>,
    /// 目标席主城实体与定义（稳定 `EntityId` 序）。
    pub town_halls: Vec<(EntityId, DefId)>,
}

impl BuildCensus {
    /// 按 `DefId` 查已拥有数量；未登记显式返回 0（不伪造单位）。
    pub fn count(&self, def_id: DefId) -> u64 {
        self.counts.get(&def_id).copied().unwrap_or(0)
    }
}

/// 角色码：族别席位码 + 建筑 / 工人标志位，全部来自冻结角色登记。
pub fn census_role_code(defs: &FrozenDefinitions, def_id: DefId) -> u8 {
    let Some(role) = defs.faction_role(def_id) else {
        return 0;
    };
    role.slot.code() | (u8::from(role.is_building) << 4) | (u8::from(role.is_worker) << 5)
}

/// 按稳定 `EntityId` 序重建 census（`owned` 由调用侧以 `BTreeMap` 键序给出）。
pub fn rebuild_census(owned: &[(EntityId, DefId)], defs: &FrozenDefinitions) -> BuildCensus {
    let mut census = BuildCensus {
        owned: owned.to_vec(),
        ..BuildCensus::default()
    };
    for &(id, def_id) in owned {
        *census.counts.entry(def_id).or_insert(0) += 1;
        *census
            .role_counts
            .entry(census_role_code(defs, def_id))
            .or_insert(0) += 1;
        if defs.is_town_hall(def_id) {
            census.town_halls.push((id, def_id));
        }
    }
    census
}

/// 席位真实族码：由 census 首个已登记的非中立角色派生，不按席位号合成。
pub fn census_race_code(census: &BuildCensus, defs: &FrozenDefinitions) -> Option<u8> {
    census.owned.iter().find_map(|&(_, def_id)| {
        let role = defs.faction_role(def_id)?;
        FactionSlot::ALL
            .contains(&role.slot)
            .then_some(role.slot.code())
    })
}

/// 本族角色判据：族码必须命中冻结角色登记，MUST NOT 用名字 / rawcode 白名单。
fn matches_race(defs: &FrozenDefinitions, race_code: u8, def_id: DefId) -> bool {
    defs.faction_role(def_id)
        .is_some_and(|role| role.slot.code() == race_code)
}

/// 语义选择器命中判据：只查冻结定义层的类别 / 角色 / 造价 / 生产选项 / tier 表。
fn target_matches(
    defs: &FrozenDefinitions,
    row: BuildArrayRow,
    race_code: u8,
    def_id: DefId,
) -> bool {
    if !matches_race(defs, race_code, def_id) {
        return false;
    }
    let role = defs.faction_role(def_id);
    match row.target {
        RowTarget::Worker => role.is_some_and(|r| r.is_worker && !r.is_building),
        RowTarget::Altar => defs.is_altar(def_id),
        RowTarget::Supply => {
            defs.unit_cost(def_id)
                .is_some_and(|cost| cost.food_made > 0)
                && role.is_some_and(|r| r.is_building)
        }
        // 生产者建筑排除祭坛 / 主城类别（两者另有专属语义行），只取冻结
        // 生产选项表的数据驱动判定，MUST NOT 用建筑名 / rawcode 白名单。
        RowTarget::Producer => {
            defs.production_options().contains_key(&def_id)
                && role.is_some_and(|r| r.is_building)
                && !defs.is_altar(def_id)
                && !defs.is_town_hall(def_id)
        }
        RowTarget::Hero => defs.is_hero(def_id),
        RowTarget::Army => {
            defs.production_options()
                .values()
                .any(|options| options.contains(&def_id))
                && defs
                    .tier_requirement(def_id)
                    .is_none_or(|tier| tier.code() <= row.rank)
                && role.is_some_and(|r| !r.is_building && !r.is_worker)
        }
        RowTarget::TownHall => defs.is_town_hall(def_id),
        RowTarget::Upgrade => false,
    }
}

/// 按稳定 `DefId` 键序解析该行真正要生产的单位 / 建筑 `DefId`。
///
/// `rank` 只作 tier 需求上限，不作取模下标；未命中真值显式返回 `None`，
/// 调用侧 MUST NOT 静默回落到形状表分派（ADR 0004 / R1.2）。
/// 升级行（`RowTarget::Upgrade`）MUST NOT 走静态解析：真实升级 ID 由
/// `resolve_build_row` 消费 `ResearchAdmission` 与运行预算经
/// `select_research` 按当前合格行挑选，避免「固定首个登记 ID」退化。
pub fn resolve_row_target(
    defs: &FrozenDefinitions,
    row: BuildArrayRow,
    race_code: u8,
) -> Option<DefId> {
    if row.target == RowTarget::Upgrade {
        return None;
    }
    defs.units()
        .keys()
        .copied()
        .find(|&def_id| target_matches(defs, row, race_code, def_id))
}

/// 一行的整数费用 / 人口真值（全整数，缺省由冻结真值表显式 `None`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RowCost {
    /// 黄金造价。
    pub gold: i64,
    /// 木材造价。
    pub lumber: i64,
    /// 占用人口。
    pub food_used: i64,
    /// 提供人口。
    pub food_made: i64,
}

/// 运行预算的只读起点（`PlayerEconomy` 投影，权威态由唯一状态所有者写入）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BuildBudget {
    /// 可用黄金。
    pub gold: i64,
    /// 可用木材。
    pub lumber: i64,
    /// 已用人口。
    pub supply_used: i64,
    /// 人口上限。
    pub supply_cap: i64,
}

impl BuildBudget {
    /// 费用 / 人口三重门；全整数饱和运算，绝不半初始化权威经济。
    ///
    /// `supply_cap <= 0` 表示开局导出表无 `fmade` 提供人口真值、属
    /// `[待核]` 参考缺口，显式中性放行人口门，MUST NOT 把 0 当真实上限
    /// 静默拒单；与 `first_producer` 两表为空、`Build` ② 门真值缺列
    /// 中性放行同族口径。注入 `fmade` 真值使 `supply_cap > 0` 后严格沿用
    /// 既有 `supply_used + cost.food_used.max(0) <= supply_cap`，不冻结
    /// 编译期经典人口上限常量（ADR 0004）。金 / 木门一律保留。
    pub fn can_afford(&self, cost: &RowCost) -> bool {
        self.gold >= cost.gold.max(0)
            && self.lumber >= cost.lumber.max(0)
            && (self.supply_cap <= 0
                || self.supply_used.saturating_add(cost.food_used.max(0)) <= self.supply_cap)
    }

    /// 从运行预算中扣除该行费用（K2 `total_gold` / `total_wood` 递减语义）。
    pub fn spend(&mut self, cost: &RowCost) {
        self.gold = self.gold.saturating_sub(cost.gold.max(0));
        self.lumber = self.lumber.saturating_sub(cost.lumber.max(0));
        self.supply_used = self.supply_used.saturating_add(cost.food_used.max(0));
        self.supply_cap = self.supply_cap.saturating_add(cost.food_made.max(0));
    }
}

/// 一次建造 pass 的 owned 只读输入（不进权威状态）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BuildLoopInput {
    /// 按单位类型重建的 census。
    pub census: BuildCensus,
    /// 运行预算起点。
    pub budget: BuildBudget,
    /// 可操作实体与定义（稳定 `EntityId` 序）。
    pub producers: Vec<(EntityId, DefId)>,
    /// 由权威 `choose_building_cell` 判据筛出的整数格（稳定序）。
    pub cells: Vec<(i32, i32)>,
    /// 当前主城等级（无登记时为 T1）。
    pub town_hall_tier: TownHallTier,
    /// 研发 / tier 链既有权威态的 owned 只读投影（不新增权威字段）。
    pub research: ResearchAdmission,
}

/// 一次建造 pass 的 owned 结果（诊断 / 回归判据，不是权威状态）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BuildLoopOutcome {
    /// 按行序产出的内部命令种类（调用侧统一冻结帧 / 席位 / 序号）。
    pub commands: Vec<GameplayCommandKind>,
    /// 已消费行码（含 census 已满足的行）。
    pub consumed: Vec<u8>,
    /// 首个买不起 / 无真值行的行码（halt）。
    pub halted_at: Option<u8>,
    /// 剩余运行预算（黄金）。
    pub gold_left: i64,
    /// 剩余运行预算（木材）。
    pub lumber_left: i64,
}

/// 四分派落点 + 该落点的冻结真值费用。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ProducePlan {
    kind: GameplayCommandKind,
    cost: RowCost,
}

/// 冻结单位造价 → 行费用；未登记显式返回 `None`（ADR 0004）。
/// 英雄 / 兵营训练链共用同一真值查表入口，不另立第二套造价口径。
pub(crate) fn unit_row_cost(defs: &FrozenDefinitions, def_id: DefId) -> Option<RowCost> {
    let cost = defs.unit_cost(def_id)?;
    Some(RowCost {
        gold: cost.gold_cost,
        lumber: cost.lumber_cost,
        food_used: cost.food_used,
        food_made: cost.food_made,
    })
}

/// 挑选首个能产出该 `DefId` 且本 pass 未占用的可操作实体（稳定 `EntityId` 序）。
///
/// `Place` / `Expand`（`worker_only`）是工人 `Builds=` 建造菜单，只查
/// `build_options` / `can_build`；`Train` 是 `Trains=` 训练表，只查
/// `production_options` / `can_produce`，MUST NOT 混用查表入口
/// （ADR 0004 / R1.2 / R13.3）。两表都为空时按既有口径中性放行
/// （避免合成夹具回归挂红），各自表非空才做该表的数据驱动判定。
fn first_producer(
    defs: &FrozenDefinitions,
    input: &BuildLoopInput,
    wanted: DefId,
    used: &BTreeSet<EntityId>,
    worker_only: bool,
) -> Option<EntityId> {
    let options = if worker_only {
        defs.build_options()
    } else {
        defs.production_options()
    };
    let registered = !options.is_empty();
    input.producers.iter().find_map(|&(id, def_id)| {
        if used.contains(&id) {
            return None;
        }
        if registered {
            let capable = if worker_only {
                defs.can_build(def_id, wanted)
            } else {
                defs.can_produce(def_id, wanted)
            };
            if !capable {
                return None;
            }
        }
        if worker_only && !defs.faction_role(def_id).is_some_and(|role| role.is_worker) {
            return None;
        }
        Some(id)
    })
}

/// 按冻结顺序挑首个本 pass 未占用的整数格。
fn first_cell(cells: &[(i32, i32)], used: &BTreeSet<(i32, i32)>) -> Option<(i32, i32)> {
    cells.iter().copied().find(|cell| !used.contains(cell))
}

/// 一行的解析结果：区分「本行暂无合格研发」与预算语义的 halt。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowResolution {
    /// 解析到冻结真值登记的 `DefId`。
    Target(DefId),
    /// 升级行当前无合格研发：显式跳过本行、继续后续行（MUST NOT halt）。
    Skip,
    /// 缺真值 / 未登记行：按 `runBuildLoop` 预算语义 halt。
    Halt,
}

/// 建造行的生产解析：升级行 MUST 消费 `ResearchAdmission` 的权威态 owned
/// 投影（已完成 / 进行中）、当前 tier 与运行预算，按冻结
/// `upgrade_costs` × `tier_requirements` 的稳定 `DefId` 序挑**当前合格**
/// 的真实升级 ID；其余行沿用 `resolve_row_target` 的静态真值解析。
///
/// 空链 / 缺前置 / 缺费用 / 已完成 / 进行中一律 `Skip`（不产出研发命令、
/// 不回落形状表或 `Build` 放置），使 code 6 主城逐级升级与后续建造 /
/// 训练行仍可达；命令层若仍被尝试，由权威侧同一门显式拒单。
fn resolve_build_row(
    defs: &FrozenDefinitions,
    row: BuildArrayRow,
    race_code: u8,
    input: &BuildLoopInput,
    budget: &BuildBudget,
) -> RowResolution {
    if row.target == RowTarget::Upgrade {
        return match select_research(
            defs,
            input.town_hall_tier,
            budget.gold,
            budget.lumber,
            &input.research,
        ) {
            Some(candidate) => RowResolution::Target(candidate.upgrade),
            None => RowResolution::Skip,
        };
    }
    match resolve_row_target(defs, row, race_code) {
        Some(def_id) => RowResolution::Target(def_id),
        None => RowResolution::Halt,
    }
}

/// `setProduce` 四分派：训练 / 升级 / 放置 / 扩张各落既有命令面。
///
/// 主城 tier 升级优先于新主城放置（K2 `:1102-1108` 的「TIER 属已有建筑升级」
/// 语义）；无真值 / 无生产者 / 无格坐标时显式 `None`，不静默回落形状表。
fn set_produce(
    defs: &FrozenDefinitions,
    row: BuildArrayRow,
    def_id: DefId,
    input: &BuildLoopInput,
    budget: &BuildBudget,
    used_producers: &BTreeSet<EntityId>,
    used_cells: &BTreeSet<(i32, i32)>,
) -> Option<ProducePlan> {
    match row.route {
        ProduceRoute::Train => {
            let producer = first_producer(defs, input, def_id, used_producers, false)?;
            Some(ProducePlan {
                kind: GameplayCommandKind::Train {
                    producer,
                    unit_def: def_id,
                    is_building: false,
                },
                cost: unit_row_cost(defs, def_id)?,
            })
        }
        ProduceRoute::Research => {
            // 伞 change 第 7 项：与权威侧 `research` 共用同一真值准入门，
            // 费用取 `UpgradeCostDef` 真值、前置取 `tier_requirements` 链与
            // 当前 tier、预算取本 pass 运行预算；空链 / 缺前置 / 缺费用 /
            // 已完成显式 `None`（拒单），且由 `resolve_build_row` 的
            // `Skip` 保证不升级为整条建造循环的 halt。
            let candidate = research_admission(
                defs,
                def_id,
                input.town_hall_tier,
                budget.gold,
                budget.lumber,
                &input.research,
            )?;
            Some(ProducePlan {
                kind: GameplayCommandKind::Research {
                    upgrade: candidate.upgrade,
                },
                cost: RowCost {
                    gold: candidate.gold_cost,
                    lumber: candidate.lumber_cost,
                    ..RowCost::default()
                },
            })
        }
        ProduceRoute::Place => place_structure(defs, def_id, input, used_producers, used_cells),
        ProduceRoute::Expand => {
            // 空需求链 MUST NOT 当恒 true 放行：显式拒单，不回落放置。
            if !tier_chain_is_registered(defs) {
                return None;
            }
            if let Some(candidate) =
                select_town_hall_upgrade(defs, input.town_hall_tier, &input.research)
            {
                return Some(ProducePlan {
                    kind: GameplayCommandKind::UpgradeTownHall {
                        town_hall: candidate.town_hall,
                        town_hall_def: candidate.town_hall_def,
                        target_tier: candidate.target_tier,
                        cancel: false,
                    },
                    cost: RowCost {
                        gold: candidate.gold_cost,
                        lumber: candidate.lumber_cost,
                        ..RowCost::default()
                    },
                });
            }
            place_structure(defs, def_id, input, used_producers, used_cells)
        }
    }
}

/// `placeStructure` 落点：工人 + 权威整数格 + `Build` 命令面。
fn place_structure(
    defs: &FrozenDefinitions,
    def_id: DefId,
    input: &BuildLoopInput,
    used_producers: &BTreeSet<EntityId>,
    used_cells: &BTreeSet<(i32, i32)>,
) -> Option<ProducePlan> {
    let worker = first_producer(defs, input, def_id, used_producers, true)?;
    let (cell_x, cell_y) = first_cell(&input.cells, used_cells)?;
    Some(ProducePlan {
        kind: GameplayCommandKind::Build {
            worker,
            unit_def: def_id,
            cell_x,
            cell_y,
        },
        cost: unit_row_cost(defs, def_id)?,
    })
}

/// `runBuildLoop` 语义：按行序消费、整数运行预算、首个买不起行 halt。
///
/// 对应 K2 `:850-895`：census 已满足的行不产出命令也不占预算；首个缺真值 /
/// 缺生产者 / 缺格坐标 / 买不起的行 MUST 立即停止本 pass，**不得越过它消费
/// 后续行**；产出的命令仍只是意图，调用侧逐条经既有
/// `validate_gameplay_command` + `apply_gameplay` 同一门落地，不入队 / 不注入
/// 重放 / 不写回外部批。
pub fn run_build_loop(
    defs: &FrozenDefinitions,
    race_code: u8,
    difficulty: AiDifficulty,
    input: &BuildLoopInput,
) -> BuildLoopOutcome {
    let mut outcome = BuildLoopOutcome {
        gold_left: input.budget.gold,
        lumber_left: input.budget.lumber,
        ..BuildLoopOutcome::default()
    };
    if race_profile(race_code).is_none() {
        return outcome;
    }
    let mut budget = input.budget;
    let mut used_producers = BTreeSet::new();
    let mut used_cells = BTreeSet::new();
    for row in build_array_rows(race_code, difficulty) {
        let def_id = match resolve_build_row(defs, row, race_code, input, &budget) {
            RowResolution::Target(def_id) => def_id,
            // 本行暂无合格研发 ≠ 买不起：显式跳过并继续后续行，
            // 主城 T1→T2→T3 / 祭坛 / 人口 / 兵营 / 英雄 / 军队行仍可达。
            RowResolution::Skip => {
                outcome.consumed.push(row.code);
                continue;
            }
            RowResolution::Halt => {
                outcome.halted_at = Some(row.code);
                break;
            }
        };
        if input.census.count(def_id) >= u64::from(row.minimum_owned) {
            outcome.consumed.push(row.code);
            continue;
        }
        let Some(plan) = set_produce(
            defs,
            row,
            def_id,
            input,
            &budget,
            &used_producers,
            &used_cells,
        ) else {
            outcome.halted_at = Some(row.code);
            break;
        };
        if !budget.can_afford(&plan.cost) {
            outcome.halted_at = Some(row.code);
            break;
        }
        budget.spend(&plan.cost);
        if let GameplayCommandKind::Train { producer, .. }
        | GameplayCommandKind::Build {
            worker: producer, ..
        } = plan.kind
        {
            used_producers.insert(producer);
        }
        if let GameplayCommandKind::Build { cell_x, cell_y, .. } = plan.kind {
            used_cells.insert((cell_x, cell_y));
        }
        outcome.consumed.push(row.code);
        outcome.commands.push(plan.kind);
    }
    outcome.gold_left = budget.gold;
    outcome.lumber_left = budget.lumber;
    outcome
}

#[cfg(test)]
#[path = "ai_build_array_rules_tests.rs"]
mod tests;
