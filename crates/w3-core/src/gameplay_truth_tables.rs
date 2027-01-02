//! AI 定义层真值表：造价 / 人口 / 生产选项的冻结登记、只读查询与哈希尾段。
//!
//! 本模块是 `gameplay` 的子模块，可访问 [`FrozenDefinitions`] 的私有字段，
//! 只承载**冻结定义层内容**，不持有任何每帧权威运行态、不新增命令面、
//! 不改 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`
//! （ADR 0002 §6-8）。三张表运行时由本机合法导出表冻结进内核，数值一律
//! `[待核]`，MUST NOT 用编译期默认常量伪造原版真值（ADR 0001 / 0004）。
//!
//! 与 `UnitDef` / `UpgradeDef` 的既有七字段 / 三字段结构体分开登记，是为了
//! 让 `w3-client` / `w3-relay` / `w3-app` 中既有的全字段字面量构造夹具
//! 零改动即可编译；真值表按 `DefId` 稳定键序独立查表，不静默回落常量。
//! 本模块同时承接定义哈希**尾部**的统一外置入口（沿用
//! `gameplay_meta_slots.rs` 先例）：既有 `0xA1` 难度段、`0xA2` 真值段、
//! `0xA3` 采木资源点段与 `0xA4` 三档倍率 / 波次帧段按原顺序编码，字节链
//! 一字不改、各段空表逐字节不变；末尾再追加 `0xA5` 「工人 → 可建造建筑」
//! 独立真值段（同样空表不写字节），既有段编码与合成夹具 / golden hash
//! 逐字节不变。

use std::collections::{BTreeMap, BTreeSet};

use crate::gameplay::{DefId, FrozenDefinitions, TownHallTier};
use crate::state_hash::StateHasher;

/// 定义哈希真值尾段的稳定 tag；与既有 `0xA1` AI 难度段不冲突
/// （既有段均以长度 / 结构字段起头，无 `0xA2` 前缀）。
pub const DEFS_TRUTH_TAIL_TAG: u8 = 0xA2;

/// 定义哈希采木资源点段的稳定 tag（追加在 `0xA2` 之后，空表不写字节）。
pub const DEFS_LUMBER_TAIL_TAG: u8 = 0xA3;

/// 定义哈希三档难度倍率 / 波次帧段的稳定 tag（追加在 `0xA3` 之后，空表不写字节）。
///
/// 段内只登记运行时注入的纯整数 `[待核]` 真值，不冻结编译期玩法常量；
/// 非空才于字节链末尾追加，空表与既有 golden hash 逐字节不变（ADR 0004）。
pub const DEFS_DIFFICULTY_TAIL_TAG: u8 = 0xA4;

/// 定义哈希「工人 → 可建造建筑」独立真值段的稳定 tag（追加在 `0xA4` 之后，
/// 空表不写字节）。
///
/// 语义来自本机合法导出表 `Builds=` 菜单，与 `Trains=` 训练表派生的
/// `production_options` 严格分开：建造菜单的键是工人 `DefId`、值是可建造
/// 建筑 `DefId` 集合，训练表的键是建筑 / 生产者 `DefId`、值是可训练单位
/// `DefId` 集合，两表 MUST NOT 混用查表入口（ADR 0004 / R1.2）。
pub const DEFS_BUILD_OPTIONS_TAIL_TAG: u8 = 0xA5;

/// 单档难度的冻结倍率 / 波次帧真值（全整数，运行时由本机合法导出表注入）。
///
/// `deposit_bonus_numerator` 只在 DEPOSIT 入账乘一次且仍穿 `upkeepShare` /
/// 税收；`first_wave_delay_frames` / `wave_gap_frames` 是冻结 30 Hz 整数帧。
/// `Default` 全 0 只表示「该档未注入」的中性夹具，MUST NOT 冒充经典三档 /
/// Computer+ 原创数值当经典真值（ADR 0001 / 0004 / R12.7）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct DifficultyBonusDef {
    /// DEPOSIT 端一次性入账倍率分子（1 表示中性不改收益）。
    pub deposit_bonus_numerator: u32,
    /// 首波延迟整数帧（Easy 延迟首波，真值 `[待核]` 运行时注入）。
    pub first_wave_delay_frames: u64,
    /// 波间隔整数帧（真值 `[待核]` 运行时注入）。
    pub wave_gap_frames: u64,
}

/// 单位 / 建筑的冻结造价与人口真值（全整数，运行时注入）。
///
/// 由本机合法导出表 `goldcost` / `lumbercost` / `fused` / `fmade` 列
/// 冻结，缺省全 0 只表示「未注入」的中性夹具，MUST NOT 冒充经典规则数值、
/// 不得编译期默认常量（ADR 0004）。后续决策器的费用校验 / 人口门控
/// 只查本结构，未登记 `DefId` 由 [`FrozenDefinitions::unit_cost`] 显式
/// 返回 `None`，不回落伪造常量。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct UnitCostDef {
    /// 黄金造价。
    pub gold_cost: i64,
    /// 木材造价。
    pub lumber_cost: i64,
    /// 占用人口。
    pub food_used: i64,
    /// 提供人口。
    pub food_made: i64,
}

/// 升级 / 科技的冻结基础造价与前置 tier（全整数，运行时注入）。
///
/// 由本机合法导出表 `goldbase` / `lumberbase` 基础价冻结，缺省全 0 /
/// `None` 只表示「未注入」的中性夹具，不得编译期默认常量（ADR 0004）。
/// `required_tier` 是定义层需求链，与主城升级的权威运行态
/// `TownHallUpgradeState.tiers` 严格区分；当前导出表无对应真值列，
/// 缺源显式降级 `None`（`[取舍]`），MUST NOT 从合成键推导假真值。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct UpgradeCostDef {
    /// 一级升级黄金基础价。
    pub gold_cost_base: i64,
    /// 一级升级木材基础价。
    pub lumber_cost_base: i64,
    /// 研发所需最低主城等级；`None` 表示无 tier 门槛或缺源未注入。
    pub required_tier: Option<TownHallTier>,
}

/// AI 定义层三张真值表的唯一冻结容器（全部按稳定 `DefId` 顺序）。
///
/// 运行时由本机合法导出表冻结进内核，缺省全空表只表示「未注入」的中性
/// 夹具，数值 `[待核]`、不得编译期默认常量（ADR 0001 / 0004）。非空才
/// 经 `compute_defs_hash` 末尾 `0xA2` 独立编码段进入 `defs_hash` /
/// `content_hash` 快照头，空表逐字节不变、既有四参数
/// [`FrozenDefinitions::new`] 与 golden hash 不受影响。联机两端不一致
/// 按既有内容身份校验显式拒绝。这是**冻结定义层内容**，MUST NOT 进每帧
/// `compute_state_hash()` 运行态 / 快照字段集合 / `first_difference()`
/// （ADR 0002 §6-8，沿用 `jass_scripts` / `static_placements` 先例）。
/// 当前导出表无「训练清单 / 前置 tier」真值列的两张槽位按缺源显式降级
/// 为空表 / `None`（`[取舍]`），MUST NOT 从合成键或名字白名单推导假真值；
/// 若后续需要真值列，属内容层 schema 变更，需单独 change 与规格门。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct AiTruthDefinitions {
    /// 单位 / 建筑 `DefId` → 造价与人口真值。
    pub unit_costs: BTreeMap<DefId, UnitCostDef>,
    /// 科技 `DefId` → 基础造价与前置 tier。
    pub upgrade_costs: BTreeMap<DefId, UpgradeCostDef>,
    /// 生产者 `DefId` → 可生产 / 训练单位 `DefId` 集合。
    ///
    /// 后续决策器按本表数据驱动判定「谁能生产谁」，MUST NOT 用建筑名 /
    /// rawcode / `DefId` 数值白名单（R1.2 / R13.3）；导出表无对应真值列时
    /// 显式降级为空表（`[取舍]`），不从合成键推导假真值。
    pub production_options: BTreeMap<DefId, BTreeSet<DefId>>,
}

impl AiTruthDefinitions {
    /// 三张表是否全空（空表不追加定义哈希字节）。
    pub fn is_empty(&self) -> bool {
        self.unit_costs.is_empty()
            && self.upgrade_costs.is_empty()
            && self.production_options.is_empty()
    }
}

impl FrozenDefinitions {
    /// 纯新增构造路径：注入「单位 / 建筑 `DefId` → 造价与人口真值」表，
    /// 重算内容哈希。既有四参数 [`FrozenDefinitions::new`] 签名与
    /// `UnitDef` 字面量构造路径零改动；空表时 `compute_defs_hash` 不追加
    /// 字节、既有 `defs_hash` / `content_hash` 逐字节不变（ADR 0004）。
    pub fn with_unit_costs(mut self, costs: BTreeMap<DefId, UnitCostDef>) -> Self {
        self.truth.unit_costs = costs;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「科技 `DefId` → 基础造价与前置 tier」表，
    /// 重算内容哈希；空表路径逐字节不变（ADR 0004）。
    pub fn with_upgrade_costs(mut self, costs: BTreeMap<DefId, UpgradeCostDef>) -> Self {
        self.truth.upgrade_costs = costs;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 纯新增构造路径：注入「生产者 `DefId` → 可生产 / 训练单位 `DefId`
    /// 集合」表，重算内容哈希；空表路径逐字节不变（ADR 0004）。
    pub fn with_production_options(mut self, options: BTreeMap<DefId, BTreeSet<DefId>>) -> Self {
        self.truth.production_options = options;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 单位造价 / 人口真值表（只读，稳定 `DefId` 顺序）。
    pub fn unit_costs(&self) -> &BTreeMap<DefId, UnitCostDef> {
        &self.truth.unit_costs
    }

    /// 按 `DefId` 查单位造价与人口真值；未登记显式返回 `None`
    /// （不静默回落全 0 常量，ADR 0004）。
    pub fn unit_cost(&self, def_id: DefId) -> Option<UnitCostDef> {
        self.truth.unit_costs.get(&def_id).copied()
    }

    /// 科技基础造价 / 前置 tier 表（只读，稳定 `DefId` 顺序）。
    pub fn upgrade_costs(&self) -> &BTreeMap<DefId, UpgradeCostDef> {
        &self.truth.upgrade_costs
    }

    /// 按 `DefId` 查科技基础造价与前置 tier；未登记显式返回 `None`。
    pub fn upgrade_cost(&self, def_id: DefId) -> Option<UpgradeCostDef> {
        self.truth.upgrade_costs.get(&def_id).copied()
    }

    /// 生产选项表（只读，稳定生产者 `DefId` 顺序与集合内顺序）。
    pub fn production_options(&self) -> &BTreeMap<DefId, BTreeSet<DefId>> {
        &self.truth.production_options
    }

    /// 按生产者 `DefId` 查可生产集合；未登记显式返回 `None`。
    pub fn produced_units(&self, producer: DefId) -> Option<&BTreeSet<DefId>> {
        self.truth.production_options.get(&producer)
    }

    /// 定义层驱动：该生产者能否生产该单位（数据驱动，不用白名单）。
    pub fn can_produce(&self, producer: DefId, unit: DefId) -> bool {
        self.truth
            .production_options
            .get(&producer)
            .is_some_and(|options| options.contains(&unit))
    }

    /// 纯新增构造路径：注入「树木 / 木材资源点 `DefId`」类别表，重算内容
    /// 哈希。空表不追加定义哈希字节，既有构造路径逐字节不变（ADR 0004）。
    pub fn with_lumber_resources(mut self, defs: BTreeSet<DefId>) -> Self {
        self.lumber_resources = defs;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 冻结的树木 / 木材资源点类别表（只读，稳定 `DefId` 序）。
    pub fn lumber_resources(&self) -> &BTreeSet<DefId> {
        &self.lumber_resources
    }

    /// 定义层驱动：该 `DefId` 是否为可采集的树木 / 木材资源点。
    /// MUST NOT 用名字 / rawcode / 数值白名单（R1.2 / R1.5）。
    pub fn is_lumber_resource(&self, def_id: DefId) -> bool {
        self.lumber_resources.contains(&def_id)
    }

    /// 纯新增构造路径：注入「难度码 → 冻结倍率 / 波次帧真值」表，重算内容
    /// 哈希。难度码取 [`crate::ai_difficulty_rules::AiDifficulty`] 的判别式，
    /// 空表时 `compute_defs_hash` 不追加 `0xA4` 字节、既有 `defs_hash` /
    /// `content_hash` 逐字节不变（ADR 0004，沿用 `0xA2` / `0xA3` 先例）。
    pub fn with_difficulty_bonuses(mut self, bonuses: BTreeMap<u8, DifficultyBonusDef>) -> Self {
        self.difficulty_bonuses = bonuses;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 三档难度倍率 / 波次帧表（只读，稳定难度码升序）。
    pub fn difficulty_bonuses(&self) -> &BTreeMap<u8, DifficultyBonusDef> {
        &self.difficulty_bonuses
    }

    /// 按难度码精确查冻结真值；未登记档显式返回 `None`，不回落编译期常量。
    pub fn difficulty_bonus(&self, code: u8) -> Option<&DifficultyBonusDef> {
        self.difficulty_bonuses.get(&code)
    }

    /// 纯新增构造路径：注入「工人 `DefId` → 可建造建筑 `DefId` 集合」表，
    /// 重算内容哈希。沿用 [`FrozenDefinitions::with_difficulty_bonuses`]
    /// 形态；空表不追加 `0xA5` 字节，既有构造路径逐字节不变（ADR 0004）。
    ///
    /// 本表由本机合法导出表 `Builds=` 列运行时注入；与 `Trains=` 派生的
    /// `production_options` 语义分工固定：`Place` / `Expand` 建造菜单只查
    /// 本表，`Train` 训练只查生产选项表，MUST NOT 混用（ADR 0004 / R1.2）。
    pub fn with_build_options(mut self, options: BTreeMap<DefId, BTreeSet<DefId>>) -> Self {
        self.build_options = options;
        self.hash = crate::gameplay::compute_defs_hash(&self);
        self
    }

    /// 建造菜单表（只读，稳定工人 `DefId` 顺序与集合内顺序）。
    pub fn build_options(&self) -> &BTreeMap<DefId, BTreeSet<DefId>> {
        &self.build_options
    }

    /// 按工人 `DefId` 查可建造建筑集合；未登记显式返回 `None`
    /// （不静默回落训练表 / 全 0 常量，ADR 0004）。
    pub fn buildable_units(&self, producer: DefId) -> Option<&BTreeSet<DefId>> {
        self.build_options.get(&producer)
    }

    /// 定义层驱动：该工人能否建造该建筑（只查 `Builds=` 建造菜单，
    /// 不用名字 / rawcode / `DefId` 数值白名单，R1.2 / R13.3）。
    pub fn can_build(&self, producer: DefId, building: DefId) -> bool {
        self.build_options
            .get(&producer)
            .is_some_and(|options| options.contains(&building))
    }
}

/// 定义哈希尾部统一外置入口：按既有字节链顺序调用 C3 / C10 两段、
/// `0xA1` AI 难度段、`0xA2` AI 定义层真值段、`0xA3` 采木资源点段、
/// `0xA4` 三档倍率 / 波次帧段，末尾再追加 `0xA5` 建造菜单段。既有段
/// 编码一字不改，各新段在对应表非空时才追加（ADR 0004）。
pub fn hash_defs_tail(hasher: &mut StateHasher, defs: &FrozenDefinitions) {
    crate::gameplay::meta_slots::hash_defs_tail(
        hasher,
        &defs.ability_behaviors,
        &defs.ability_meta_slots,
    );
    if let Some(difficulty) = defs.ai_difficulty {
        hasher.write_u8(0xA1);
        hasher.write_u8(difficulty as u8);
    }
    hash_defs_truth_tail(hasher, &defs.truth);
    hash_defs_lumber_tail(hasher, &defs.lumber_resources);
    hash_defs_difficulty_tail(hasher, &defs.difficulty_bonuses);
    hash_defs_build_options_tail(hasher, &defs.build_options);
    // v34：末尾再追加 `0xA6` 开局经济真值段（非空才写），既有
    // `0xA1`–`0xA5` 编码与空段 golden hash 逐字节不变（ADR 0004）。
    crate::opening_economy::hash_defs_opening_tail(hasher, defs.opening_economy());
}

/// 定义哈希建造菜单尾段：仅在「工人 → 可建造建筑」表非空时于字节链末尾
/// 追加独立 `0xA5` 段，按稳定 `DefId` 键序与集合内序显式小端编码
/// （tag → 表长度 → 逐键 `u32` + 集合长度 + 各成员 `u32`）。
///
/// 空表一个字节都不追加，既有 `0xA2` / `0xA3` / `0xA4` 契约编码与
/// 合成夹具 / golden hash 逐字节不变；注入变化即改变定义层内容身份，
/// 联机两端不一致按既有内容身份校验显式拒绝（ADR 0004）。这是**冻结
/// 定义层内容**，MUST NOT 进 `compute_state_hash()` / 快照字段集合 /
/// `first_difference()`，不 bump 三版本号（ADR 0002 §6-8）。
pub fn hash_defs_build_options_tail(
    hasher: &mut StateHasher,
    options: &BTreeMap<DefId, BTreeSet<DefId>>,
) {
    if options.is_empty() {
        return;
    }
    hasher.write_u8(DEFS_BUILD_OPTIONS_TAIL_TAG);
    hasher.write_u64(options.len() as u64);
    for (&producer, buildings) in options {
        hasher.write_u32(producer);
        hasher.write_u64(buildings.len() as u64);
        for &building in buildings {
            hasher.write_u32(building);
        }
    }
}

/// 定义哈希三档难度倍率 / 波次帧尾段：仅在表非空时于字节链末尾追加独立
/// `0xA4` 段，按稳定难度码升序显式小端编码。空表逐字节不变、既有 `0xA2` /
/// `0xA3` 契约编码与 golden hash 不受影响；注入变化即改变内容身份，联机
/// 两端不一致按既有内容身份校验显式拒绝（ADR 0004）。
pub fn hash_defs_difficulty_tail(
    hasher: &mut StateHasher,
    bonuses: &BTreeMap<u8, DifficultyBonusDef>,
) {
    if bonuses.is_empty() {
        return;
    }
    hasher.write_u8(DEFS_DIFFICULTY_TAIL_TAG);
    hasher.write_u64(bonuses.len() as u64);
    for (&code, bonus) in bonuses {
        hasher.write_u8(code);
        hasher.write_u32(bonus.deposit_bonus_numerator);
        hasher.write_u64(bonus.first_wave_delay_frames);
        hasher.write_u64(bonus.wave_gap_frames);
    }
}

/// 定义哈希采木资源点尾段（v32）：仅在类别表非空时于字节链末尾追加
/// 独立 `0xA3` 段，按稳定 `DefId` 序显式小端编码；空表逐字节不变、
/// 既有 `0xA2` 契约编码与 golden hash 不受影响（ADR 0004）。
pub fn hash_defs_lumber_tail(hasher: &mut StateHasher, resources: &BTreeSet<DefId>) {
    if resources.is_empty() {
        return;
    }
    hasher.write_u8(DEFS_LUMBER_TAIL_TAG);
    hasher.write_u64(resources.len() as u64);
    for &def_id in resources {
        hasher.write_u32(def_id);
    }
}

/// 定义哈希真值尾段：三张表**只在至少一个非空时**于字节链末尾追加独立
/// 编码，空表 / 中性夹具的既有 `defs_hash` / `content_hash` 逐字节不变；
/// 非空才追加、注入变化即改变内容身份、联机两端不一致显式拒绝
/// （ADR 0004，沿用 `static_placements` / `jass_scripts` /
/// `meta_slots::hash_defs_tail` 先例）。
///
/// 编码按稳定 `DefId` 序、显式小端：`0xA2` tag → 单位造价表长度与
/// 逐项四整数 → 科技造价表长度与逐项两整数加 tier 单字节码 →
/// 生产选项表长度与逐生产者集合长度 / 成员。不递增
/// `CONTENT_HASH_SCHEMA`、不改三版本号（沿用既有追加口径）。

pub fn hash_defs_truth_tail(hasher: &mut StateHasher, truth: &AiTruthDefinitions) {
    if truth.is_empty() {
        return;
    }
    hasher.write_u8(DEFS_TRUTH_TAIL_TAG);
    hasher.write_u64(truth.unit_costs.len() as u64);
    for (&def_id, cost) in &truth.unit_costs {
        hasher.write_u32(def_id);
        hasher.write_i64(cost.gold_cost);
        hasher.write_i64(cost.lumber_cost);
        hasher.write_i64(cost.food_used);
        hasher.write_i64(cost.food_made);
    }
    hasher.write_u64(truth.upgrade_costs.len() as u64);
    for (&def_id, cost) in &truth.upgrade_costs {
        hasher.write_u32(def_id);
        hasher.write_i64(cost.gold_cost_base);
        hasher.write_i64(cost.lumber_cost_base);
        // tier 单字节码 1 / 2 / 3，`None` 用 0 显式表示，不与合法码冲突。
        hasher.write_u8(cost.required_tier.map_or(0, TownHallTier::code));
    }
    hasher.write_u64(truth.production_options.len() as u64);
    for (&producer, options) in &truth.production_options {
        hasher.write_u32(producer);
        hasher.write_u64(options.len() as u64);
        for &unit in options {
            hasher.write_u32(unit);
        }
    }
}
