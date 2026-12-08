//! P18 全量 Melee 机制：编译期合成占位常量与权威运行态容器。
//!
//! 本模块只提供纯整数的数据结构与确定性编码，不读取文件、不依赖
//! `w3-content` / 渲染 / 网络，也不持有闭包、活动对象、墙钟或浮点。
//! 分两层，MUST NOT 混淆（ADR 0002 §6-8 / `design.md` D1）：
//! - **冻结占位层**：全部为编译期合成原创整数常量 `[待核]`，不编入
//!   `compute_defs_hash()`、不改写 `content_hash()`、不冒充经典规则真值；
//!   与 p17 `creep.rs` 底部三类经验机制常量同一体例。
//! - **权威运行态层**：`MeleeMechanismsState` 及其成员，每帧由 `RtsMatch`
//!   独占写入，MUST 同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的
//!   快照与 `first_difference()`（四处同步，`CODEBUDDY.md §5`）。
//!
//! 业务规则：R5.3（攻击 × 护甲克制矩阵）/ R6.1（经验阈值分档）/
//! R6.3（祭坛复活与酒馆买活参数分离）/ R6.5（经验两环节分离）/
//! R7.4（固定回购比例 + 交互距离）/ R8.5（三级 leash 归巢）/
//! R1.4（定义层可移动性过滤）。数值一律 `[待核]` 合成占位整数，
//! 不冻结原版真值、不引入原版字段名 / rawcode / 技能名（§14 / ADR 0001 / 0004）。

use std::collections::BTreeMap;

use crate::creep::MECHANISM_HERO_LEVEL_XP_TIERS;
use crate::entity::EntityId;
use crate::fixed::SCALE;
use crate::state_hash::StateHasher;

// ---------------------------------------------------------------------------
// 冻结占位层：编译期合成原创整数常量 `[待核]`
// ---------------------------------------------------------------------------

/// 攻击类型维度数（R5.3，用户 2026-12-01 拍板 7 行，对应本机导出表物理
/// 行数）。语义分类 6 类由上层概念保留，维度按导出表物理结构取 7，便于
/// 真值表直接落进矩阵（规则编号 R5.3 / §15 拍板行）。
pub const ATTACK_TYPE_COUNT: usize = 7;
/// 护甲类型维度数（R5.3，用户 2026-12-01 拍板 8 列，对应本机导出表物理
/// 列数 SMALL/MEDIUM/LARGE/FORT/NORMAL/HERO/DIVINE/NONE）。
pub const ARMOR_TYPE_COUNT: usize = 8;
/// 回落稳定派生的既有基数：未注入定义层「单位 DefId → 类型码」表时，
/// 类型码仍按 `EntityId % LEGACY_TYPE_DERIVE_BASE` 派生，命中的是
/// `SYNTHETIC_DAMAGE_MATRIX` 前 4×4 原值，保证既有结算逐字节不变。
/// 维度扩展 MUST NOT 静默改动既有派生语义（ADR 0002 §3）。
pub const LEGACY_TYPE_DERIVE_BASE: usize = 4;

/// 「攻击类型 × 护甲类型」二维克制倍率表（百分比整数，编译期合成 `[待核]`）。
///
/// 行 = 攻击类型码、列 = 护甲类型码；数值全为合成原创结构占位、非原版倍率
/// 真值。矩阵只作二维查表结构对齐登记，MUST NOT 冒充倍率已核实
/// （R5.3 / `design.md` G4 / D1）；不编入 `compute_defs_hash()`。
/// 前 4×4 沿用块三十之前的历史值；7×8 扩展出的行列一律填合成中性 100
/// `[待核]`，未注入真值 / 回落派生（码 0..3）时逐字节不变。
pub const SYNTHETIC_DAMAGE_MATRIX: [[i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT] = [
    [100, 90, 80, 70, 100, 100, 100, 100],
    [105, 100, 90, 80, 100, 100, 100, 100],
    [110, 105, 100, 90, 100, 100, 100, 100],
    [115, 110, 105, 100, 100, 100, 100, 100],
    [100, 100, 100, 100, 100, 100, 100, 100],
    [100, 100, 100, 100, 100, 100, 100, 100],
    [100, 100, 100, 100, 100, 100, 100, 100],
];

/// 按二维坐标查克制倍率（纯整数、越界钳到末行 / 末列，不引入浮点）。
///
/// 类型码由稳定 `EntityId` 确定性派生或以权威运行态注入，MUST NOT 出现
/// 原版攻击 / 护甲类型名或 rawcode（R5.3 / R1.2 数据驱动）。
pub fn synthetic_damage_ratio(attack_code: usize, armor_code: usize) -> i64 {
    let row = attack_code.min(ATTACK_TYPE_COUNT - 1);
    let col = armor_code.min(ARMOR_TYPE_COUNT - 1);
    SYNTHETIC_DAMAGE_MATRIX[row][col]
}

/// 按克制倍率缩放伤害得到二维查表的结构占位产出（`i128` 中间量、整数截断、
/// 无浮点，ADR 0002 §1）。仅供权威运行态登记查表产出，MUST NOT 反写实际
/// 伤害结算（倍率 `[待核]`、不冒充已核实真值）。
pub fn scale_damage_by_ratio(base_damage: i64, ratio_percent: i64) -> i64 {
    let scaled = i128::from(base_damage.max(0)) * i128::from(ratio_percent.max(0)) / 100;
    scaled.clamp(0, i128::from(i64::MAX)) as i64
}

/// 英雄经验阈值分档表（编译期合成整数 `[待核]`；递推公式族的基数档）。
///
/// 下标对应「等级减一」档位的累计经验门槛；数值全为合成原创占位、非原版
/// 经验阈值真值。表驱动结构不编入 `compute_defs_hash()`（R6.1 / `design.md` G4）。
pub const SYNTHETIC_HERO_XP_THRESHOLDS: [i64; 4] = [0, 8, 24, 48];

/// 按等级推该档累计经验阈值（递推公式族结构，`[待核]` 合成占位）。
///
/// 表内档直接查表；超出表长按末两档的递推步长整数线性外延，越界与负增长
/// 均由饱和运算兜底，全整数、无浮点、无分支不确定性。
pub fn synthetic_xp_threshold(level: u32) -> i64 {
    threshold_from(&SYNTHETIC_HERO_XP_THRESHOLDS, level)
}

/// 按累计经验查分档表确定档位（表驱动；升级按冻结 `[待核]` 分档常量确定
/// 发生）。档位封顶到表长，纯整数、无浮点，越界经验不会病态循环。
pub fn synthetic_level_tier(xp: i64) -> u32 {
    level_tier_from(&SYNTHETIC_HERO_XP_THRESHOLDS, xp)
}

/// 酒馆买活的冻结常量集合（全为合成原创编译期整数常量 `[待核]`）。
///
/// 与祭坛复活的 [`crate::gameplay::ReviveConstants`] 是**两套独立参数**：
/// 买活费用更高、入场半血无蓝；祭坛复活的恢复百分比 / 费用 MUST NOT 被
/// 本集合串用（R6.3 / `design.md` G4）。费用按「基数 + 等级系数 → 绝对
/// 上限」表驱动，不编入 `compute_defs_hash()`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuybackConstants {
    /// 买活黄金基数 `[待核]`。
    pub gold_base: i64,
    /// 每英雄等级的黄金系数 `[待核]`。
    pub gold_per_level: i64,
    /// 黄金绝对上限 `[待核]`。
    pub gold_cap: i64,
    /// 买活木材基数 `[待核]`。
    pub lumber_base: i64,
    /// 每英雄等级的木材系数 `[待核]`。
    pub lumber_per_level: i64,
    /// 木材绝对上限 `[待核]`。
    pub lumber_cap: i64,
    /// 买活时间基数（30 Hz 整数帧 `[待核]`）。
    pub frames_base: u32,
    /// 每英雄等级的时间系数（整数帧 `[待核]`）。
    pub frames_per_level: u32,
    /// 买活时间绝对上限（整数帧 `[待核]`）。
    pub frames_cap: u32,
}

/// 合成原创的买活冻结常量 `[待核]`；数值不冒充经典规则、不来自任何资产。
pub const SYNTHETIC_BUYBACK_CONSTANTS: BuybackConstants = BuybackConstants {
    gold_base: 200,
    gold_per_level: 40,
    gold_cap: 900,
    lumber_base: 0,
    lumber_per_level: 0,
    lumber_cap: 0,
    frames_base: 1,
    frames_per_level: 1,
    frames_cap: 60,
};

/// 一次买活按英雄等级确定性结算出的费用与时间（全整数）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuybackCost {
    pub gold: i64,
    pub lumber: i64,
    pub frames: u32,
}

/// 「基数 + 等级系数 → 绝对上限」表驱动计算买活费用 / 时间。
///
/// `i128` 中间量防溢出、整数除法向零截断、在绝对上限处截断不越界无负值、
/// 绝不引入浮点（R6.3 / R9.3 / ADR 0002 §1）。与祭坛
/// [`crate::gameplay::ReviveConstants::cost`] 参数完全分离。
pub fn buyback_cost(level: u32) -> BuybackCost {
    buyback_cost_from(&SYNTHETIC_BUYBACK_CONSTANTS, level)
}

/// 酒馆买活入场生命百分比（半血 `[待核]`；祭坛复活 MUST NOT 受此影响）。
pub const SYNTHETIC_BUYBACK_HP_PERCENT: i64 = 50;
/// 酒馆买活入场法力百分比（无蓝 `[待核]`；祭坛复活 MUST NOT 受此影响）。
pub const SYNTHETIC_BUYBACK_MANA_PERCENT: i64 = 0;

/// 固定回购比例百分比（编译期合成整数 `[待核]`；显著低于购入价）。
pub const SYNTHETIC_REPURCHASE_RATIO_PERCENT: i64 = 40;
/// 回购交互距离（Q47.16 raw，编译期合成整数 `[待核]`）。
pub const SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW: i64 = 8 * SCALE;

// ---------------------------------------------------------------------------
// 可注入机制冻结常量层：注入优先、未注入回落 SYNTHETIC_*
// ---------------------------------------------------------------------------

/// 可由 `FrozenDefinitions` 注入的 Melee 机制冻结常量集合。
///
/// 与 [`MeleeMechanismsState`]（每帧权威运行态）严格区分：本结构是**定义层
/// 内容**，对局创建时冻结、经 `compute_defs_hash` 进 `defs_hash` /
/// `content_hash` 快照头部（ADR 0004），联机两端不一致按既有机制显式拒绝。
///
/// 取值来源优先以本机导出注入为准；未注入时 [`Default`] 取上面各
/// `SYNTHETIC_*` 编译期合成占位常量（经验 / 买活 / 回购 / 分档因子）。这些
/// SYNTHETIC 值**非真值、非原版事实**（`[待核]`），只作无本机数据时的默认
/// fallback，MUST NOT 冒充真值或在有注入时覆盖真值（§14 / ADR 0001 / 0004）。
///
/// 唯一例外是克制倍率矩阵：未注入时取**中性 100%**，而不是
/// `SYNTHETIC_DAMAGE_MATRIX`。理由：`SYNTHETIC_DAMAGE_MATRIX` 只是二维查表
/// 结构占位（`[待核]`），若把它乘进真实伤害，等于用占位数值冒充真值改变
/// 既有攻击结算；p18 的 `damage_outcomes` 结构登记仍由
/// `synthetic_damage_ratio()` 表达。只有注入真值后，倍率才乘入实际伤害。
// ---------------------------------------------------------------------------
// 块二（1.0 迭代）：R3.2 / R5.4 / R5.6 / R4.5 可注入战斗机制常量
// ---------------------------------------------------------------------------

/// 普通攻击的攻击方式（R5.4 溅射 / 弹射）。
///
/// 由「攻击类型码」（稳定 `EntityId` 派生，与 R5.3 克制矩阵同源）查
/// [`CombatConstants::attack_modes`] 得到；默认全 `Normal`（无副伤害），
/// 只有注入本机导出真值后才出现 Splash / Bounce。枚举码为合成结构码、
/// 非原版字段名 / rawcode（ADR 0001 / 0004）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttackMode {
    Normal,
    Splash,
    Bounce,
}

impl AttackMode {
    /// 从注入的整数码还原（0=Normal / 1=Splash / 2=Bounce，越界回落 Normal）。
    pub fn from_code(code: i64) -> Self {
        match code {
            1 => Self::Splash,
            2 => Self::Bounce,
            _ => Self::Normal,
        }
    }

    fn code(self) -> i64 {
        match self {
            Self::Normal => 0,
            Self::Splash => 1,
            Self::Bounce => 2,
        }
    }
}

/// 四个已核 Melee 机制的可注入冻结常量集合（默认中性）。
///
/// **默认中性**：无本机导出 misc 补丁时，全部字段取「不改变既有行为」的值
/// （采金基数 1 / 维护费阈值 `i64::MAX` 且倍率 100% / 攻击方式全 Normal /
/// 溅射半径 0 / 弹射目标 0 / 非空中 / 防御建筑不自动索敌），故
/// `compute_state_hash()` 逐帧取值与 P19 逐字节一致、golden hash 同值、
/// 不 bump 三版本号。注入真值后机制真正生效，且本段经
/// [`MeleeMechanismsConstants::hash`] 进 `defs_hash` / `content_hash`
/// 锚定回放身份（ADR 0002 / ADR 0004）。
///
/// 数值一律 `[待核]`、由本机导出数据运行时注入、不入库、不冒充原版真值
/// （ADR 0001 / 0004 / §14）。R3.5 资源共享 / R5.5 高地加成是「1.0 是否
/// 纳入待拍板」项，MUST NOT 静默纳入本段。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct CombatConstants {
    /// R3.2：单次采集基础收益（默认 1，保持既有 `gather()` 行为）。
    pub gather_gold_base: i64,
    /// R3.2：低 / 高维护费人口阈值（`supply_used` 超过即进入该档）。
    pub upkeep_low_threshold: i64,
    pub upkeep_high_threshold: i64,
    /// R3.2：低 / 高维护费采金倍率（百分比整数）。
    pub upkeep_low_percent: i64,
    pub upkeep_high_percent: i64,
    /// R5.4：按攻击类型码查攻击方式（`ATTACK_TYPE_COUNT` 定长）。
    pub attack_modes: [AttackMode; ATTACK_TYPE_COUNT],
    /// R5.4：溅射作用半径（Q47.16 raw）与后续目标伤害递减比例。
    pub splash_radius_raw: i64,
    pub splash_falloff_percent: i64,
    /// R5.4：弹射顺延目标数与逐级递减比例。
    pub bounce_targets: u32,
    pub bounce_falloff_percent: i64,
    /// R5.6：按攻击类型码判空中单位（穿越地形障碍）。
    pub flying_by_attack_type: [bool; ATTACK_TYPE_COUNT],
    /// R4.5：防御建筑是否自动索敌与索敌半径（Q47.16 raw）。
    pub defense_auto_engage: bool,
    pub defense_acquisition_range_raw: i64,
    /// R6.1：经验阈值自动升级开关（默认关闭，保持既有「仅显式
    /// `LevelUpHero` 命令升级」行为；注入开启后按 `hero_tiers` 抬等级）。
    pub hero_auto_level: bool,
    /// R6.1：英雄等级上限（默认 `u32::MAX` 无上限；注入 10 即经典 1–10 级）。
    pub hero_level_cap: u32,
    /// R6.4：每级属性成长（作用于既有权威字段 `max_hp` / `hp` /
    /// `attack_damage` / `mana` / `max_mana`，不新增 `UnitState` 槽）。
    pub hero_hp_per_level: i64,
    pub hero_damage_per_level: i64,
    pub hero_mana_per_level: i64,
    /// R6.4 三属性：力量 / 敏捷 / 智力按英雄等级**纯派生**（每级成长），
    /// MUST NOT 新增权威状态字段——属性是 `HeroState.level` 的确定性函数，
    /// 输入 level 已进哈希 / 快照（ADR 0002）。默认全 0 即中性。
    pub hero_str_per_level: i64,
    pub hero_agi_per_level: i64,
    pub hero_int_per_level: i64,
    /// R6.4：每点属性换算系数（力量→生命上限、智力→法力上限、
    /// 敏捷→护甲值）；护甲值再按每点减伤百分比参与攻击结算。
    pub hp_per_str: i64,
    pub mana_per_int: i64,
    pub armor_per_agi: i64,
    pub armor_reduction_percent_per_point: i64,
    /// R4.6：建造占位校验开关（默认关闭，保持既有腐地-only 行为）。
    /// 开启后目标格 MUST 地形可走且未被动态占地覆盖，否则真拒绝生产。
    pub build_placement_check: bool,
    /// R8.2：营地分级收益——每高一档对经验 / 金币的加成百分比
    /// （默认 0，即中性、既有 `script.xp` / `script.gold` 逐字节不变）。
    pub tier_xp_percent: i64,
    pub tier_gold_percent: i64,
    /// R8.4：野怪夜间睡眠是否抑制主动索敌 / 攻击（默认关闭，保持既有
    /// 「睡眠只登记进权威状态、不影响行为」口径）；开启后
    /// `sleeping_creeps` 集合内野怪 MUST NOT 主动索敌或下发攻击对。
    pub creep_sleep_blocks_attacks: bool,
    /// R6.1：击杀敌方（非野怪）单位授予击杀方英雄的基础经验（默认 0，
    /// 中性、既有行为逐字节不变）；野怪经验仍由 `settle_creep_deaths`
    /// 单独结算，MUST NOT 在此重复授予。
    pub kill_unit_xp: i64,
    /// R3.1：采集同时产出的木材基数（默认 0，中性、既有只产黄金行为
    /// 逐字节不变）；木材落在既有权威字段 `PlayerEconomy.lumber`。
    pub gather_lumber_base: i64,
    /// R3.3：并行采集工人数上限（默认 0 表示不限，中性）。开启后按稳定
    /// `EntityId` 顺序，只有前 N 个活跃采集者获得收益，其余为 0——总
    /// 收益封顶、超过上限不再提升效率（全局近似，单个金矿分组未承接）。
    pub max_parallel_gatherers: i64,
    /// R11.1：开启后按「摧毁对手全部建筑」判胜（默认关闭，保持既有
    /// 「仅剩一个活跃玩家」判胜行为）；按稳定玩家序统计存活建筑
    /// （运行时 `speed == 0` 实体），无建筑玩家被淘汰、恰有一名玩家
    /// 仍有建筑时判其胜。
    pub victory_requires_buildings: bool,
    /// R10.4：开启后隐身且未被反隐揭示的目标 MUST NOT 被攻击（默认关闭、
    /// 既有行为不变）；复用既有 `faction_mechanics.stealth` / `detected`
    /// 权威集合，被 `detected` 揭示的目标仍可被攻击。
    pub stealth_blocks_attacks: bool,
    /// R1.5：诅咒 / 缠绕金矿每次采集结算授予金矿拥有者的黄金（默认 0，
    /// 中性、既有 `MineSettled` 只登记事实行为逐字节不变）；资源落在
    /// 既有权威字段 `PlayerEconomy.gold`。
    pub mine_gold_per_settle: i64,
    /// R10.3：回血条件本帧生效时恢复的生命值（默认 0，中性、既有
    /// `RegenRecord.accumulated` 只登记行为逐字节不变）；恢复落在既有
    /// 权威字段 `UnitState.hp`，封顶 `max_hp`。
    pub regen_hp_per_tick: i64,
    /// R1.5：食尸成功消费尸体时给 consumer 恢复的生命值（默认 0，中性、
    /// 既有只累计 `corpse_consumptions` 行为逐字节不变）；恢复落在既有
    /// 权威字段 `UnitState.hp`，封顶 `max_hp`。
    pub corpse_consume_hp: i64,
    /// R3.4 / R10.3：月亮井绑定时是否按既有 `moon_wells` 登记量给井
    /// owner 的存活友方单位恢复生命（默认关闭、既有只登记行为逐字节
    /// 不变）；恢复落在既有 `UnitState.hp`，封顶 `max_hp`。使用命令面 /
    /// 存量消耗未承接，属绑定触发一次的结构接线。
    pub moon_well_auto_restore: bool,
    /// R1.2：开启后扎根古树（`rooted_ancients[id] == true`）MUST NOT
    /// 响应 `Move`（默认关闭、既有行为逐字节不变）；复用既有权威集合，
    /// 拔根（`false`）后恢复可移动，判据落在既有 R1.4 过滤之后。
    pub rooted_ancients_block_move: bool,
    /// R5.6 / R10.5：视线阻挡半径（Q47.16 raw，默认 0 表示不启用）；
    /// 开启后按整数椭圆判定（阻挡实体到攻守双方距离之和 <= 双方距离
    /// + 半径）跳过被阻挡的攻击。属结构近似、非原版视线射线算法。
    pub sight_blocker_radius_raw: i64,
    /// R6.1：开启后 `xp_settlements` 登记的机制调整后经验池
    /// （建筑击杀布尔开关 + 召唤物击杀折减因子，即 `adjusted_xp_total`）
    /// MUST 作为经验入账基数，而非只登记进权威状态（默认关闭、既有独立
    /// `total` 入账路径逐字节不变）。
    pub xp_settlement_gate: bool,
    /// R6.5：开启后每个英雄按其自身等级的分档递减因子（`tier_factors`）
    /// 乘入各自 share，而非统一首档因子均分（默认关闭、既有均分逐字节
    /// 不变）；开启后不再是均分，属注入真值后的分档语义。
    pub xp_per_hero_tier_factor: bool,
    /// R7.1 / R6：光环受益集 `aura_beneficiaries` 此前只登记进权威状态 /
    /// 哈希 / 快照、从未被结算消费。注入开启后按稳定 `EntityId` 顺序给
    /// 受益单位每帧恢复生命（默认 0 中性、既有行为逐字节不变）；写既有
    /// `UnitState.hp` 并封顶 `max_hp`，不新增权威字段。
    pub aura_regen_hp_per_tick: i64,
    /// R7.1 / R6：同上，给光环受益单位每帧恢复法力（默认 0 中性）；写
    /// 既有 `UnitGameplayState.mana` 并封顶 `max_mana`。数值一律 `[待核]`
    /// 由本机导出注入、不入库、不冒充经典光环真值（ADR 0001 / 0004）。
    pub aura_regen_mana_per_tick: i64,
    /// R5 / R6：区域状态 `zones` 此前只由施法登记进权威状态 / 哈希 /
    /// 快照、逐帧只做过期移除，从未对受益单位产生持续效果。注入开启后
    /// 按稳定 `EntityId` 顺序给 `zone.beneficiaries` 单位每帧扣除生命
    /// （默认 0 中性、既有行为逐字节不变）；写既有 `UnitState.hp` 并
    /// 封底 1，避免绕过 `notify_creep_death` 单一死亡登记，属结构接线。
    pub zone_damage_per_tick: i64,
    /// R5 / R6：同上，给区域受益单位每帧恢复生命（默认 0 中性）；写既有
    /// `UnitState.hp` 并封顶 `max_hp`。两开关分别对应伤害型 / 治疗型
    /// 区域效果，由注入数据决定启用哪一类；数值一律 `[待核]`、运行时读
    /// 本机导出数据、不入库、不冒充原版区域法术（ADR 0001 / 0004）。
    pub zone_regen_hp_per_tick: i64,
    /// 查漏补缺 R3.2：木材维护费低 / 高人口档采木倍率（百分比整数，
    /// 默认 100 中性、既有木材不折减行为逐字节不变）。维护费对黄金 /
    /// 木材分别配置税率，木材 MUST 按同一人口档位查表折减；数值
    /// `[待核]` 由本机导出注入、不入库（ADR 0001 / 0004）。
    pub upkeep_lumber_low_percent: i64,
    pub upkeep_lumber_high_percent: i64,
    /// 查漏补缺 R6.5：建筑击杀是否授予经验的开关（默认 1 沿用既有合成
    /// 中性值、逐字节不变）；0 表示不授予。此前是编译期常量、本机导出
    /// 真值进不来，现由 `ConstantsPatch` 注入后参与结算。
    pub building_kill_xp_switch: i64,
    /// 查漏补缺 R6.5：召唤物击杀经验折减因子百分比（默认 50 沿用既有
    /// 合成中性值、逐字节不变）；同上也由编译期常量改为可注入。
    pub summon_kill_xp_factor: i64,
    /// 块十五 R6.4：每点力量换算的攻击伤害（默认 0 中性、既有属性成长
    /// 只落生命 / 法力的行为逐字节不变）；力量成长经此系数在升级时落
    /// 进既有权威字段 `attack_damage`，数值 `[待核]` 由本机导出注入、
    /// 不入库（ADR 0001 / 0004）。
    pub damage_per_str: i64,
    /// 块十七 R8.2：营地等级 → 掉落梯度解锁步长（默认 0 中性、既有
    /// 「所有互斥 set 都参与抽取」行为逐字节不变）。注入 >0 时按冻结
    /// 营地脚本的 `tier` 决定本次击杀参与抽取的互斥组数量：只取
    /// `set_id` 稳定键序最前的 `tier × step` 个组，低档营地跳过高
    /// 梯度组（经典规则颜色 / 分级掉落梯度的 `[取舍]` 近似，绿 / 黄 /
    /// 红阈值数值 `[待核]`）。数值运行时读本机合法导出数据、不入库
    /// （ADR 0001 / 0004）；不新增权威字段 / 帧阶段 / 不改快照形状。
    pub tier_drop_unlock_step: i64,
    /// 块十八 R3.2：维护费阈值 fallback 三行的选行索引（默认 -1 中性，
    /// 表示「不启用选行、沿用既有 `upkeep_low_threshold` /
    /// `upkeep_high_threshold` 两标量阈值」，既有行为逐字节不变）。
    /// 经典客户端维护三行候选阈值（低 / 高人口档各一对），按全局索引
    /// 0..2 选一行作为当前生效档位；`0..=2` 时由
    /// [`CombatConstants::effective_upkeep_thresholds`] 选中对应行，
    /// 越界（含默认 -1）回退既有两标量、完全兼容既有注入路径。
    /// 数值 `[待核]` 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
    pub upkeep_row_index: i64,
    /// 块十八 R3.2：三行候选阈值的低人口档（行 0..2）。仅在
    /// `upkeep_row_index` 为 0..=2 时由选行读取，默认全 0 中性。
    pub upkeep_row_low: [i64; 3],
    /// 块十八 R3.2：三行候选阈值的高人口档（行 0..2）。仅在
    /// `upkeep_row_index` 为 0..=2 时由选行读取，默认全 0 中性。
    pub upkeep_row_high: [i64; 3],
    /// 块二十一 R1.5 / R3.3：单个金矿初始储量（默认 0 中性、不启用）。
    /// 仅当 `gold_mine_max_workers > 0` 且 `Gather` 带 `mine` 目标时生效；
    /// 数值 `[待核]` 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
    pub gold_mine_initial: i64,
    /// 块二十一 R3.3：单个金矿并行工人上限（默认 0 = 不启用、回落既有
    /// 全局近似）。超过上限的采集者 0 收益，按稳定 `EntityId` 序分组判定。
    pub gold_mine_max_workers: i64,
    /// 块二十一 R1.5：每次带 `mine` 目标的采集扣减储量（默认 0 表示用
    /// `gather_gold_base`）；储量耗尽后该矿不再产金。
    pub gold_mine_per_tick: i64,
    /// 块二十三 R5 / R6：链式弹跳 `chains` 登记集合每帧对 `chain.target`
    /// 的伤害量（默认 0 中性、不启用）。数值 `[待核]`、运行时读本机合法
    /// 导出数据、不入库（ADR 0001 / 0004）。
    pub chain_bounce_damage_per_tick: i64,
    /// 块二十三 R5 / R6：点 / 范围 / 方向目标 `point_targets` 登记集合每帧
    /// 对命中单位的伤害量（默认 0 中性、不启用）。
    pub point_target_damage_per_tick: i64,
    /// 块二十三 R5 / R6：点 / 方向目标结算的默认半径（Q47.16 原始值，
    /// 默认 0 中性）；`Area` 目标自带的 `radius_raw` 优先于此回落值。
    pub point_target_radius_raw: i64,
    /// 块二十四 R6：变身状态 `transformations` 每帧形态伤害的比例系数
    /// （伤害 = `state_code × 本字段`，默认 0 中性、不启用）；按形态码
    /// 分档属结构近似 `[取舍]`。数值 `[待核]`、运行时读本机合法导出
    /// 数据、不入库（ADR 0001 / 0004）。
    pub transform_damage_per_state_code: i64,
    /// 块二十四 R6：变身状态 `transformations` 每帧形态恢复的比例系数
    /// （恢复 = `state_code × 本字段`，默认 0 中性、不启用）。
    pub transform_regen_hp_per_state_code: i64,
    /// 块二十八 R6：确定性被动 proc 订阅 `passive_procs` 每帧对订阅
    /// 单位的伤害量（默认 0 中性、不启用）；按 `random` 布尔分档属
    /// 结构近似 `[取舍]`、非原版被动 proc 触发语义。数值 `[待核]`、
    /// 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
    pub passive_proc_damage_per_tick: i64,
    /// 块二十八 R6：随机被动 proc 订阅（`random == true`）每帧对订阅
    /// 单位的恢复量（默认 0 中性、不启用）。
    pub passive_proc_random_regen_hp_per_tick: i64,
    /// 块二十八 R6：Buff 分类登记 `buff_categories` 按有效分类数缩放
    /// 的每帧伤害量（伤害 = `有效分类数 × 本字段`，默认 0 中性）。
    pub buff_category_damage_per_tick: i64,
    /// 块二十八 R6：Buff 分类登记按有效分类数缩放的每帧恢复量
    /// （恢复 = `有效分类数 × 本字段`，默认 0 中性）。
    pub buff_category_regen_hp_per_tick: i64,
    /// 块三十一 R10.3：月亮井存量份数（默认 0 中性、不启用存量消耗）。
    /// 开启后 `BindMoonWell` 把既有 `FactionMechanicsState.moon_wells` 值
    /// 登记为剩余存量份数（不再绑定时一次性恢复），`advance_faction_mechanics`
    /// 末尾按稳定 `EntityId` 序逐帧消耗一份、给井 owner 受伤存活友方恢复
    /// 既有 `moon_well_restore` 量（封顶 `max_hp`），存量归零后不再恢复。
    /// 默认 0 回落既有（含 `moon_well_auto_restore`）行为逐字节不变；消除
    /// 「使用命令面 / 存量消耗未承接」边界。数值 `[待核]` 运行时读本机
    /// 合法导出数据、不入库、不冒充原版月亮井存量（ADR 0001 / 0004）；
    /// 不新增权威字段 / 命令面 / proto / 快照形状 / 版本号。
    pub moon_well_charges: i64,
    /// R6.4 / 块三十三：攻击间隔基准整数帧（默认 0 = 中性、不启用攻速
    /// 冷却门控，攻击每帧结算、既有行为逐字节不变）。注入 > 0 时按
    /// [`Self::agi_attack_speed_percent_per_point`] 与敏捷（等级派生 +
    /// `StatMods.bonus_agi`）缩短间隔。数值 `[待核]` 合成原创整数、
    /// 运行时读本机合法导出数据、不入库（ADR 0001 / 0004）。
    pub base_attack_interval_frames: u32,
    /// 每点敏捷提供的攻击加速百分比（默认 0 中性）。整数百分比，
    /// `interval = max(1, base*100/(100 + agility*percent))`，封顶防除零。
    pub agi_attack_speed_percent_per_point: i64,
}

impl Default for CombatConstants {
    /// 默认中性：无导出真值时既有行为逐字节不变（见结构注释）。
    fn default() -> Self {
        Self {
            gather_gold_base: 1,
            upkeep_low_threshold: i64::MAX,
            upkeep_high_threshold: i64::MAX,
            upkeep_low_percent: 100,
            upkeep_high_percent: 100,
            attack_modes: [AttackMode::Normal; ATTACK_TYPE_COUNT],
            splash_radius_raw: 0,
            splash_falloff_percent: 100,
            bounce_targets: 0,
            bounce_falloff_percent: 100,
            flying_by_attack_type: [false; ATTACK_TYPE_COUNT],
            defense_auto_engage: false,
            defense_acquisition_range_raw: 0,
            hero_auto_level: false,
            hero_level_cap: u32::MAX,
            hero_hp_per_level: 0,
            hero_damage_per_level: 0,
            hero_mana_per_level: 0,
            hero_str_per_level: 0,
            hero_agi_per_level: 0,
            hero_int_per_level: 0,
            hp_per_str: 0,
            mana_per_int: 0,
            armor_per_agi: 0,
            armor_reduction_percent_per_point: 0,
            build_placement_check: false,
            tier_xp_percent: 0,
            tier_gold_percent: 0,
            creep_sleep_blocks_attacks: false,
            kill_unit_xp: 0,
            gather_lumber_base: 0,
            max_parallel_gatherers: 0,
            victory_requires_buildings: false,
            stealth_blocks_attacks: false,
            mine_gold_per_settle: 0,
            regen_hp_per_tick: 0,
            corpse_consume_hp: 0,
            moon_well_auto_restore: false,
            rooted_ancients_block_move: false,
            sight_blocker_radius_raw: 0,
            xp_settlement_gate: false,
            xp_per_hero_tier_factor: false,
            aura_regen_hp_per_tick: 0,
            aura_regen_mana_per_tick: 0,
            zone_damage_per_tick: 0,
            zone_regen_hp_per_tick: 0,
            upkeep_lumber_low_percent: 100,
            upkeep_lumber_high_percent: 100,
            building_kill_xp_switch: 1,
            summon_kill_xp_factor: 50,
            damage_per_str: 0,
            tier_drop_unlock_step: 0,
            upkeep_row_index: -1,
            upkeep_row_low: [0; 3],
            upkeep_row_high: [0; 3],
            gold_mine_initial: 0,
            gold_mine_max_workers: 0,
            gold_mine_per_tick: 0,
            chain_bounce_damage_per_tick: 0,
            point_target_damage_per_tick: 0,
            point_target_radius_raw: 0,
            transform_damage_per_state_code: 0,
            transform_regen_hp_per_state_code: 0,
            passive_proc_damage_per_tick: 0,
            passive_proc_random_regen_hp_per_tick: 0,
            buff_category_damage_per_tick: 0,
            buff_category_regen_hp_per_tick: 0,
            moon_well_charges: 0,
            base_attack_interval_frames: 0,
            agi_attack_speed_percent_per_point: 0,
        }
    }
}

impl CombatConstants {
    /// 块十八 R3.2：按选行索引返回当前生效的 (低, 高) 维护费人口阈值。
    ///
    /// `upkeep_row_index` 在 0..=2 时取三行候选的对应行；其它值（含默认
    /// -1 与越界）回退既有 `upkeep_low_threshold` / `upkeep_high_threshold`
    /// 两标量阈值，既有行为逐字节不变、完全兼容既有注入路径。全整数、
    /// 确定性；三行候选数值 `[待核]` 运行时读本机合法导出数据、不入库
    /// （ADR 0001 / 0004）。
    pub fn effective_upkeep_thresholds(&self) -> (i64, i64) {
        match self.upkeep_row_index {
            0..=2 => {
                let row = self.upkeep_row_index as usize;
                (self.upkeep_row_low[row], self.upkeep_row_high[row])
            }
            _ => (self.upkeep_low_threshold, self.upkeep_high_threshold),
        }
    }

    /// R3.2 按当前人口查档返回采金倍率（高维护费优先）。档位阈值由
    /// [`Self::effective_upkeep_thresholds`] 给出（默认中性回退既有两标量）。
    pub fn upkeep_percent(&self, supply_used: i64) -> i64 {
        let (low, high) = self.effective_upkeep_thresholds();
        if supply_used >= high {
            self.upkeep_high_percent
        } else if supply_used >= low {
            self.upkeep_low_percent
        } else {
            100
        }
    }

    /// 查漏补缺 R3.2：按当前人口查档返回木材采集倍率（默认恒 100，
    /// 既有木材不折减行为逐字节不变）；档位阈值沿用黄金维护费人口档，
    /// 木材税率是独立注入列、与黄金税率 MUST NOT 串用。
    pub fn upkeep_lumber_percent(&self, supply_used: i64) -> i64 {
        let (low, high) = self.effective_upkeep_thresholds();
        if supply_used >= high {
            self.upkeep_lumber_high_percent
        } else if supply_used >= low {
            self.upkeep_lumber_low_percent
        } else {
            100
        }
    }

    /// R5.4 按攻击类型码查攻击方式（越界钳到末类）。
    pub fn attack_mode(&self, attack_code: usize) -> AttackMode {
        let index = attack_code.min(ATTACK_TYPE_COUNT - 1);
        self.attack_modes[index]
    }

    /// R5.6 按攻击类型码判空中单位（穿越障碍）。
    pub fn is_flying(&self, attack_code: usize) -> bool {
        let index = attack_code.min(ATTACK_TYPE_COUNT - 1);
        self.flying_by_attack_type[index]
    }

    /// R6.4：按英雄等级纯派生三属性 `(力量, 敏捷, 智力)`。
    /// 每级一份成长、等级钳到 64 防极端注入；默认成长 0 即恒 (0,0,0)。
    /// 属性 MUST NOT 单独进权威状态——`HeroState.level` 已是哈希 / 快照
    /// 的唯一输入（ADR 0002 §6）。
    pub fn hero_attributes(&self, level: u32) -> (i64, i64, i64) {
        let steps = i64::from(level.min(64));
        (
            steps.saturating_mul(self.hero_str_per_level),
            steps.saturating_mul(self.hero_agi_per_level),
            steps.saturating_mul(self.hero_int_per_level),
        )
    }

    /// R6.4：敏捷派生护甲值 → 伤害倍率（100 - 减伤百分比）。
    /// 减伤封顶 80% 防止免伤；默认全 0 恒返回 100（中性、行为不变）。
    pub fn armor_damage_ratio(&self, level: u32) -> i64 {
        self.armor_damage_ratio_with_bonus(level, 0)
    }

    /// R6.4 / 块三十二：等级派生敏捷叠加属性书永久敏捷加成后换算护甲减伤。
    /// `bonus_agi` 来自英雄 `UnitGameplayState.stat_mods.bonus_agi` 权威账本；
    /// 默认 0 时与 [`Self::armor_damage_ratio`] 逐字节一致（中性、行为不变）。
    pub fn armor_damage_ratio_with_bonus(&self, level: u32, bonus_agi: i64) -> i64 {
        let (_, agility, _) = self.hero_attributes(level);
        let agility = agility.saturating_add(bonus_agi);
        let armor = agility.saturating_mul(self.armor_per_agi).max(0);
        let reduction = armor
            .saturating_mul(self.armor_reduction_percent_per_point.max(0))
            .min(80);
        100 - reduction
    }

    /// R6.4 / 块三十三：按敏捷把攻击间隔基准整数帧缩短为实际间隔（纯函数、
    /// 不写权威状态）。`base == 0` 恒返回 0 表示不启用攻速门控；默认
    /// `percent == 0` 时恒返回 `base`，与既有「每帧结算」中性一致。
    /// 整数百分比 + `saturating_*`，无 f64 / 墙钟 / 除零（ADR 0002）。
    pub fn attack_interval(&self, agility: i64) -> u32 {
        let base = self.base_attack_interval_frames;
        if base == 0 {
            return 0;
        }
        let percent = agility.saturating_mul(self.agi_attack_speed_percent_per_point.max(0));
        let denom = 100i64.saturating_add(percent).max(1);
        i64::from(base)
            .saturating_mul(100)
            .saturating_div(denom)
            .max(1) as u32
    }

    /// R6.4：单级属性成长换算到既有权威字段的生命 / 法力增量。
    /// 与 [`Self::hero_attributes`] 同源（每级一份成长），护甲不落权威状态、
    /// 由等级在结算时派生；默认全 0 恒返回 (0, 0)。
    pub fn attribute_growth_per_level(&self) -> (i64, i64) {
        (
            self.hero_str_per_level
                .saturating_mul(self.hp_per_str)
                .max(0),
            self.hero_int_per_level
                .saturating_mul(self.mana_per_int)
                .max(0),
        )
    }

    /// 块十五 R6.4：单级力量成长换算到既有权威字段的攻击伤害增量。
    /// 与 [`Self::attribute_growth_per_level`] 同源（每级一份力量成长），
    /// 默认 `damage_per_str == 0` 恒返回 0（中性、行为不变）。
    pub fn strength_damage_per_level(&self) -> i64 {
        self.hero_str_per_level
            .saturating_mul(self.damage_per_str)
            .max(0)
    }

    /// R8.2：按营地档位缩放野怪击杀经验 / 金币（默认中性逐字节不变）。
    /// `tier=1` 为基准档无加成，每高一档叠加一份注入的每档加成百分比；
    /// 缩放落到「经验入账 / 登记」与「金币入账」两端，注入生效时确实改变
    /// 权威状态（不新增字段、不改快照形状，ADR 0002）。
    pub fn tier_reward(&self, tier: u8, xp: i64, gold: i64) -> (i64, i64) {
        let extra = i64::from(tier.saturating_sub(1));
        let xp_percent = 100_i64.saturating_add(extra.saturating_mul(self.tier_xp_percent.max(0)));
        let gold_percent =
            100_i64.saturating_add(extra.saturating_mul(self.tier_gold_percent.max(0)));
        (
            scale_damage_by_ratio(xp, xp_percent),
            scale_damage_by_ratio(gold, gold_percent),
        )
    }

    /// 块十七 R8.2：按营地等级返回本次击杀参与抽取的互斥组数量上限。
    ///
    /// 返回 `None` 表示不限制（默认中性 `tier_drop_unlock_step == 0`，
    /// 既有「所有互斥 set 都参与抽取」行为逐字节不变）；注入 >0 时返回
    /// `Some(tier × step)`，结算层只取 `set_id` 稳定键序最前的该数量组，
    /// 低档营地跳过高梯度组。全整数、`i64` 域、确定性；数值 `[待核]`
    /// 由本机合法导出数据运行时注入、不入库（ADR 0001 / 0004）。
    pub fn tier_drop_set_limit(&self, tier: u8) -> Option<usize> {
        let step = self.tier_drop_unlock_step;
        if step <= 0 {
            return None;
        }
        let limit = i64::from(tier).saturating_mul(step);
        // 钳到 u32::MAX 再转 usize，跨平台安全且远超实际 set 数量。
        Some(limit.min(i64::from(u32::MAX)) as usize)
    }

    /// 显式小端编码进 `compute_defs_hash`；任一常量变化都改变内容哈希。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_i64(self.gather_gold_base);
        hasher.write_i64(self.upkeep_low_threshold);
        hasher.write_i64(self.upkeep_high_threshold);
        hasher.write_i64(self.upkeep_low_percent);
        hasher.write_i64(self.upkeep_high_percent);
        hasher.write_u64(self.attack_modes.len() as u64);
        for mode in &self.attack_modes {
            hasher.write_i64(mode.code());
        }
        hasher.write_i64(self.splash_radius_raw);
        hasher.write_i64(self.splash_falloff_percent);
        hasher.write_u32(self.bounce_targets);
        hasher.write_i64(self.bounce_falloff_percent);
        hasher.write_u64(self.flying_by_attack_type.len() as u64);
        for &flying in &self.flying_by_attack_type {
            hasher.write_u8(u8::from(flying));
        }
        hasher.write_u8(u8::from(self.defense_auto_engage));
        hasher.write_i64(self.defense_acquisition_range_raw);
        hasher.write_u8(u8::from(self.hero_auto_level));
        hasher.write_u32(self.hero_level_cap);
        hasher.write_i64(self.hero_hp_per_level);
        hasher.write_i64(self.hero_damage_per_level);
        hasher.write_i64(self.hero_mana_per_level);
        hasher.write_i64(self.hero_str_per_level);
        hasher.write_i64(self.hero_agi_per_level);
        hasher.write_i64(self.hero_int_per_level);
        hasher.write_i64(self.hp_per_str);
        hasher.write_i64(self.mana_per_int);
        hasher.write_i64(self.armor_per_agi);
        hasher.write_i64(self.armor_reduction_percent_per_point);
        hasher.write_u8(u8::from(self.build_placement_check));
        hasher.write_i64(self.tier_xp_percent);
        hasher.write_i64(self.tier_gold_percent);
        hasher.write_u8(u8::from(self.creep_sleep_blocks_attacks));
        hasher.write_i64(self.kill_unit_xp);
        hasher.write_i64(self.gather_lumber_base);
        hasher.write_i64(self.max_parallel_gatherers);
        hasher.write_u8(u8::from(self.victory_requires_buildings));
        hasher.write_u8(u8::from(self.stealth_blocks_attacks));
        hasher.write_i64(self.mine_gold_per_settle);
        hasher.write_i64(self.regen_hp_per_tick);
        hasher.write_i64(self.corpse_consume_hp);
        hasher.write_u8(u8::from(self.moon_well_auto_restore));
        hasher.write_u8(u8::from(self.rooted_ancients_block_move));
        hasher.write_i64(self.sight_blocker_radius_raw);
        hasher.write_u8(u8::from(self.xp_settlement_gate));
        hasher.write_u8(u8::from(self.xp_per_hero_tier_factor));
        hasher.write_i64(self.aura_regen_hp_per_tick);
        hasher.write_i64(self.aura_regen_mana_per_tick);
        hasher.write_i64(self.zone_damage_per_tick);
        hasher.write_i64(self.zone_regen_hp_per_tick);
        hasher.write_i64(self.upkeep_lumber_low_percent);
        hasher.write_i64(self.upkeep_lumber_high_percent);
        hasher.write_i64(self.building_kill_xp_switch);
        hasher.write_i64(self.summon_kill_xp_factor);
        hasher.write_i64(self.damage_per_str);
        hasher.write_i64(self.tier_drop_unlock_step);
        hasher.write_i64(self.upkeep_row_index);
        hasher.write_u64(self.upkeep_row_low.len() as u64);
        for &value in &self.upkeep_row_low {
            hasher.write_i64(value);
        }
        hasher.write_u64(self.upkeep_row_high.len() as u64);
        for &value in &self.upkeep_row_high {
            hasher.write_i64(value);
        }
        hasher.write_i64(self.gold_mine_initial);
        hasher.write_i64(self.gold_mine_max_workers);
        hasher.write_i64(self.gold_mine_per_tick);
        hasher.write_i64(self.chain_bounce_damage_per_tick);
        hasher.write_i64(self.point_target_damage_per_tick);
        hasher.write_i64(self.point_target_radius_raw);
        hasher.write_i64(self.transform_damage_per_state_code);
        hasher.write_i64(self.transform_regen_hp_per_state_code);
        hasher.write_i64(self.passive_proc_damage_per_tick);
        hasher.write_i64(self.passive_proc_random_regen_hp_per_tick);
        hasher.write_i64(self.buff_category_damage_per_tick);
        hasher.write_i64(self.buff_category_regen_hp_per_tick);
        hasher.write_i64(self.moon_well_charges);
        hasher.write_u32(self.base_attack_interval_frames);
        hasher.write_i64(self.agi_attack_speed_percent_per_point);
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MeleeMechanismsConstants {
    /// 「攻击类型 × 护甲类型」克制倍率表（百分比整数）。
    pub damage_matrix: [[i64; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT],
    /// 英雄经验阈值分档（累计经验门槛，递增）。
    pub hero_xp_thresholds: Vec<i64>,
    /// 按英雄等级分档递减的经验因子（百分比整数）。
    pub xp_tier_factors: Vec<i64>,
    /// 酒馆买活费用 / 时间公式族常量。
    pub buyback: BuybackConstants,
    /// 买活入场生命百分比。
    pub buyback_hp_percent: i64,
    /// 买活入场法力百分比。
    pub buyback_mana_percent: i64,
    /// 回购比例百分比。
    pub repurchase_ratio_percent: i64,
    /// 回购交互距离（Q47.16 raw）。
    pub repurchase_interact_radius_raw: i64,
    /// 块二：R3.2 / R5.4 / R5.6 / R4.5 可注入战斗机制常量（默认中性）。
    pub combat: CombatConstants,
    /// 房间队伍归属冻结常量段：席位 1 / 2 的经典队伍编号（1..=4，
    /// `0` 表示独立阵营）。由装配层把房间权威槽位冻结进定义层内容，
    /// 经 `defs_hash` / `content_hash` 快照头与 Ready 摘要同源核对，
    /// 权威结算（胜负 / 索敌）只读消费；运行期无热更新入口。
    /// 默认 `[0, 0]` 使每名玩家自成阵营，既有逐帧行为逐字节不变。
    pub player_teams: [u8; 2],
}

impl Default for MeleeMechanismsConstants {
    /// 未注入定义时的默认 fallback：经验 / 买活 / 回购 / 分档因子取
    /// `SYNTHETIC_*` 编译期合成占位常量 `[待核]`；克制倍率取中性 100%，
    /// 让 `[待核]` 占位倍率不冒充真值改变真实伤害结算。
    fn default() -> Self {
        Self {
            damage_matrix: [[100; ARMOR_TYPE_COUNT]; ATTACK_TYPE_COUNT],
            hero_xp_thresholds: SYNTHETIC_HERO_XP_THRESHOLDS.to_vec(),
            xp_tier_factors: MECHANISM_HERO_LEVEL_XP_TIERS.to_vec(),
            buyback: SYNTHETIC_BUYBACK_CONSTANTS,
            buyback_hp_percent: SYNTHETIC_BUYBACK_HP_PERCENT,
            buyback_mana_percent: SYNTHETIC_BUYBACK_MANA_PERCENT,
            repurchase_ratio_percent: SYNTHETIC_REPURCHASE_RATIO_PERCENT,
            repurchase_interact_radius_raw: SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW,
            combat: CombatConstants::default(),
            player_teams: [0, 0],
        }
    }
}

/// 按二维坐标查克制倍率（纯整数、越界钳到末行 / 末列）。
impl MeleeMechanismsConstants {
    pub fn damage_ratio(&self, attack_code: usize, armor_code: usize) -> i64 {
        let row = attack_code.min(ATTACK_TYPE_COUNT - 1);
        let col = armor_code.min(ARMOR_TYPE_COUNT - 1);
        self.damage_matrix[row][col]
    }

    /// 按等级推该档累计经验阈值（表内直接查，超出按末两档递推步长整数外延）。
    pub fn xp_threshold(&self, level: u32) -> i64 {
        if self.hero_xp_thresholds.len() >= 2 {
            threshold_from(&self.hero_xp_thresholds, level)
        } else {
            threshold_from(&SYNTHETIC_HERO_XP_THRESHOLDS, level)
        }
    }

    /// 按累计经验查分档表确定档位（表驱动、纯整数、档位封顶到表长）。
    pub fn level_tier(&self, xp: i64) -> u32 {
        if self.hero_xp_thresholds.len() >= 2 {
            level_tier_from(&self.hero_xp_thresholds, xp)
        } else {
            level_tier_from(&SYNTHETIC_HERO_XP_THRESHOLDS, xp)
        }
    }

    /// 按英雄等级查分档递减经验因子（越界钳到末档）。
    pub fn hero_level_xp_factor(&self, level: u32) -> i64 {
        let table: &[i64] = if self.xp_tier_factors.is_empty() {
            &MECHANISM_HERO_LEVEL_XP_TIERS
        } else {
            &self.xp_tier_factors
        };
        let last = (table.len() - 1) as u32;
        let index = level.saturating_sub(1).min(last) as usize;
        table[index]
    }

    /// 一次买活按英雄等级确定性结算出的费用与时间（全整数）。
    pub fn buyback_cost(&self, level: u32) -> BuybackCost {
        buyback_cost_from(&self.buyback, level)
    }

    /// 显式小端编码进 `compute_defs_hash`；任一常量变化都改变内容哈希。
    pub fn hash(&self, hasher: &mut StateHasher) {
        for row in &self.damage_matrix {
            for &value in row {
                hasher.write_i64(value);
            }
        }
        hasher.write_u64(self.hero_xp_thresholds.len() as u64);
        for &value in &self.hero_xp_thresholds {
            hasher.write_i64(value);
        }
        hasher.write_u64(self.xp_tier_factors.len() as u64);
        for &value in &self.xp_tier_factors {
            hasher.write_i64(value);
        }
        let c = self.buyback;
        hasher.write_i64(c.gold_base);
        hasher.write_i64(c.gold_per_level);
        hasher.write_i64(c.gold_cap);
        hasher.write_i64(c.lumber_base);
        hasher.write_i64(c.lumber_per_level);
        hasher.write_i64(c.lumber_cap);
        hasher.write_u32(c.frames_base);
        hasher.write_u32(c.frames_per_level);
        hasher.write_u32(c.frames_cap);
        hasher.write_i64(self.buyback_hp_percent);
        hasher.write_i64(self.buyback_mana_percent);
        hasher.write_i64(self.repurchase_ratio_percent);
        hasher.write_i64(self.repurchase_interact_radius_raw);
        self.combat.hash(hasher);
        // 房间队伍归属冻结常量段：只追加编码、不递增 CONTENT_HASH_SCHEMA，
        // 沿用既有定义层追加口径（不改动三版本号）。改任一队伍编号即
        // 改变 defs_hash / content_hash，联机两端不一致由 Ready 摘要拒绝。
        for &team in &self.player_teams {
            hasher.write_u8(team);
        }
    }

    /// 席位 1 / 2 的队伍编号；`0` 或未登记席位返回 `None`（独立阵营）。
    pub fn team_of(&self, player: u8) -> Option<u8> {
        let index = usize::from(player.checked_sub(1)?);
        self.player_teams
            .get(index)
            .copied()
            .filter(|team| *team != 0)
    }

    /// 稳定阵营键：同队共享，独立玩家以 `256 + player` 隔离，
    /// MUST NOT 与经典队伍编号 1..=4 冲突。
    pub fn alliance_key(&self, player: u8) -> u16 {
        match self.team_of(player) {
            Some(team) => u16::from(team),
            None => 256 + u16::from(player),
        }
    }

    /// 两玩家是否同阵营（含自身）；独立玩家只与自身同阵营。
    pub fn are_allies(&self, a: u8, b: u8) -> bool {
        a == b || self.alliance_key(a) == self.alliance_key(b)
    }
}

/// 按阈值表推等级档位累计经验门槛（纯整数递推外延）。
fn threshold_from(table: &[i64], level: u32) -> i64 {
    let n = table.len();
    let index = level.saturating_sub(1) as usize;
    if index < n {
        return table[index];
    }
    let last = table[n - 1];
    let step = last.saturating_sub(table[n - 2]).max(1);
    last.saturating_add(step.saturating_mul((index - n + 1) as i64))
}

/// 按累计经验查阈值表确定档位（表驱动、纯整数）。
fn level_tier_from(table: &[i64], xp: i64) -> u32 {
    let mut tier = 1u32;
    for level in 2..=table.len() as u32 {
        if xp >= threshold_from(table, level) {
            tier = level;
        } else {
            break;
        }
    }
    tier
}

/// 「基数 + 等级系数 → 绝对上限」表驱动计算买活费用 / 时间。
fn buyback_cost_from(c: &BuybackConstants, level: u32) -> BuybackCost {
    let step = i128::from(level.saturating_sub(1));
    let clamp_resource = |base: i64, per: i64, cap: i64| -> i64 {
        let raw = i128::from(base) + i128::from(per) * step;
        raw.min(i128::from(cap)).max(0) as i64
    };
    let frames_raw = i128::from(c.frames_base) + i128::from(c.frames_per_level) * step;
    BuybackCost {
        gold: clamp_resource(c.gold_base, c.gold_per_level, c.gold_cap),
        lumber: clamp_resource(c.lumber_base, c.lumber_per_level, c.lumber_cap),
        frames: frames_raw.min(i128::from(c.frames_cap)).max(1) as u32,
    }
}

// ---------------------------------------------------------------------------
// 权威运行态层：p18 机制全量的顶层权威状态容器
// ---------------------------------------------------------------------------

/// 三类经验机制逐次击杀结算记录（编译期合成占位常量的作用值，全整数）。
///
/// `building_switch` 是「建筑击杀是否授予经验」布尔开关作用值；
/// `summon_factor_percent` 是召唤物击杀经验折减因子作用值；
/// `tier_factors` 是按稳定 `EntityId` 顺序、依英雄等级分档递减的经验因子
/// 查表结果；`adjusted_xp_total` 是门控 / 折减后按 `i128` 整数截断的经验池。
/// 三类机制只登记 / 派生本记录（R6.1 / R6.5 两环节分离），MUST NOT 改写
/// 集合内均分入账的 `xp_credited` / `state.xp` 既有数值（p17 锁定行为）。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct XpSettlementRecord {
    pub building_switch: u8,
    pub summon_factor_percent: i64,
    pub tier_factors: BTreeMap<EntityId, i64>,
    pub adjusted_xp_total: i64,
}

/// 酒馆买活登记（半血无蓝入场参数与费用 / 时间，全整数 `[待核]`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuybackRecord {
    pub hp_percent: i64,
    pub mana_percent: i64,
    pub gold: i64,
    pub lumber: i64,
    pub frames: u32,
}

/// 回购成交登记（固定回购比例 + 交互距离内的成交价，全整数 `[待核]`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RepurchaseRecord {
    pub price: i64,
    pub ratio_percent: i64,
}

/// P18 全量 Melee 机制权威运行态的唯一顶层容器。
///
/// 全部落 `BTreeMap` 确定性有序容器、按稳定 `EntityId` 顺序遍历；字段私有
/// 由 `RtsMatch` 独占写入，MUST 同时进入 FNV-1a 状态哈希
/// （`compute_state_hash`）、由 `SNAPSHOT_VERSION` 定义的 `Snapshot`、
/// `first_difference()` 与 `restore_snapshot` 四处（ADR 0002 §6-8 /
/// `CODEBUDDY.md §5`）。机制常量属冻结占位层、不进本容器之外；本容器只
/// 存每帧结算派生出的运行态，MUST NOT 含 fog / 视野 / 表现层派生结果。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct MeleeMechanismsState {
    /// 三类经验机制逐次结算记录（键 = 被击杀野怪 `EntityId`，稳定序）。
    pub xp_settlements: BTreeMap<EntityId, XpSettlementRecord>,
    /// R6.1 经验阈值分档运行态（键 = 英雄 `EntityId`）：按累计经验查表推得的档位。
    pub hero_tiers: BTreeMap<EntityId, u32>,
    /// R5.3 克制矩阵查表产出（键 = `(攻击方, 受击方)` 稳定 `EntityId` 对）：
    /// 按二维查表倍率整数缩放后的结构占位伤害，不同组合确定不同产出。
    pub damage_outcomes: BTreeMap<(EntityId, EntityId), i64>,
    /// R6.3 酒馆买活登记（键 = 英雄 `EntityId`）：半血无蓝入场参数。
    pub buybacks: BTreeMap<EntityId, BuybackRecord>,
    /// R7.4 回购成交登记（键 = 物品实例 `EntityId`）：成交价与固定比例。
    pub repurchases: BTreeMap<EntityId, RepurchaseRecord>,
    /// R8.5 leash 归巢完成累计（键 = 野怪 `EntityId`）：确定性计数。
    pub leash_returns: BTreeMap<EntityId, u32>,
    /// 块二十一 R1.5 金矿剩余储量（键 = 金矿实体 `EntityId`）：按注入初值
    /// 初始化，每次带 `mine` 目标的采集按注入每帧量扣减，耗尽后不再产金。
    pub gold_mine_remaining: BTreeMap<EntityId, i64>,
    /// 块二十一 R3.3 采集单位 → 单个金矿目标的稳定绑定（幂等，重复投递
    /// 命令不重复占用名额）：按此分组统计每个金矿的活跃采集者。
    pub gold_mine_workers: BTreeMap<EntityId, EntityId>,
}

impl MeleeMechanismsState {
    /// 全部权威运行态显式小端编码进 FNV-1a；按稳定键顺序遍历。
    /// 新增字段 MUST 同步接入本方法、`first_difference()` 与快照
    /// （`CODEBUDDY.md §5` 硬门禁）。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.xp_settlements.len() as u64);
        for (&creep, record) in &self.xp_settlements {
            hasher.write_u64(creep.value());
            hasher.write_u8(record.building_switch);
            hasher.write_i64(record.summon_factor_percent);
            hasher.write_u64(record.tier_factors.len() as u64);
            for (&hero, &factor) in &record.tier_factors {
                hasher.write_u64(hero.value());
                hasher.write_i64(factor);
            }
            hasher.write_i64(record.adjusted_xp_total);
        }

        hasher.write_u64(self.hero_tiers.len() as u64);
        for (&hero, &tier) in &self.hero_tiers {
            hasher.write_u64(hero.value());
            hasher.write_u32(tier);
        }

        hasher.write_u64(self.damage_outcomes.len() as u64);
        for (&(attacker, target), &outcome) in &self.damage_outcomes {
            hasher.write_u64(attacker.value());
            hasher.write_u64(target.value());
            hasher.write_i64(outcome);
        }

        hasher.write_u64(self.buybacks.len() as u64);
        for (&hero, record) in &self.buybacks {
            hasher.write_u64(hero.value());
            hasher.write_i64(record.hp_percent);
            hasher.write_i64(record.mana_percent);
            hasher.write_i64(record.gold);
            hasher.write_i64(record.lumber);
            hasher.write_u32(record.frames);
        }

        hasher.write_u64(self.repurchases.len() as u64);
        for (&instance, record) in &self.repurchases {
            hasher.write_u64(instance.value());
            hasher.write_i64(record.price);
            hasher.write_i64(record.ratio_percent);
        }

        hasher.write_u64(self.leash_returns.len() as u64);
        for (&creep, &count) in &self.leash_returns {
            hasher.write_u64(creep.value());
            hasher.write_u32(count);
        }

        hasher.write_u64(self.gold_mine_remaining.len() as u64);
        for (&mine, &remaining) in &self.gold_mine_remaining {
            hasher.write_u64(mine.value());
            hasher.write_i64(remaining);
        }
        hasher.write_u64(self.gold_mine_workers.len() as u64);
        for (&unit, &mine) in &self.gold_mine_workers {
            hasher.write_u64(unit.value());
            hasher.write_u64(mine.value());
        }
    }

    /// 按同一稳定顺序返回首个差异字段名，便于 desync 诊断（ADR 0002 §6）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.xp_settlements != other.xp_settlements {
            return Some("melee_xp_settlements");
        }
        if self.hero_tiers != other.hero_tiers {
            return Some("melee_hero_tiers");
        }
        if self.damage_outcomes != other.damage_outcomes {
            return Some("melee_damage_outcomes");
        }
        if self.buybacks != other.buybacks {
            return Some("melee_buybacks");
        }
        if self.repurchases != other.repurchases {
            return Some("melee_repurchases");
        }
        if self.leash_returns != other.leash_returns {
            return Some("melee_leash_returns");
        }
        if self.gold_mine_remaining != other.gold_mine_remaining {
            return Some("melee_gold_mine_remaining");
        }
        if self.gold_mine_workers != other.gold_mine_workers {
            return Some("melee_gold_mine_workers");
        }
        None
    }
}
