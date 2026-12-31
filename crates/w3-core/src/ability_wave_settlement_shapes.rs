//! C31：`landWave` 三乘子结算形状与逐 code 规则组（纯函数派生）。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/world.ts` 的
//! `:23850`（`buildingReduction` 仅建筑）→ `:23854`（`pctOfMax` 按目标
//! `maxHp`）→ `:23856`（`halfRing` 内环全额 / 外环 `factor`）→
//! `:23857`（`dmg * spellTypeMult(t)` 护甲类倍率）四个结算形状，
//! 按 ADR 0001 2026-12-26 复核记录用 Rust 重写等价逻辑、不复制
//! TypeScript 源文件、不引入依赖。`:553-557` 的 `halfRing` 定义、
//! `:567-570` 与 `:2970` 的 `damagePctOfMax` 实例、`:23420-23443` 的
//! `WaveImpact` 装配与 `:23501-23506` 的单一消费点只作形状依据。
//!
//! [取舍] 只承接形状、不冻结 B 类倍率真值（`spellTypeMult` /
//! `halfRing.factor` / `pctOfMax` 比例 / `POLARITY_DAMAGE_SHARE` 等）：
//! 无 SLK 导出列可核，数值真值仍 `[待核]`，运行时由玩家本机合法
//! 导出表经 `level.data[slot]` / `level.data_fixed[slot]` 注入
//! （ADR 0004 / `UPSTREAM.md:114` 回人拍板）。四字符 code 只是引擎
//! 自研逻辑的分派键，不是暴雪资产。静态表按 C9 先例不进
//! `compute_defs_hash`（已知限制）。
//!
//! 上游 `d()` 的 NaN-safe 与 `dataCell` 两种「无值」区分：槽位索引
//! 越界（`dataCell` 无值）返回 `None`，槽位真值为 0 / 负（`d()` 无值）
//! 记为中性 0 并由门控跳过乘算；缺表 / 未登记 code / 合成中性夹具
//! 一律逐字节回落 C30 链（`effect.amount.max(0)` 与既有均摊 /
//! 建筑减伤口径），不让未登记 code 也承接。
//!
//! 全部为编译期静态表 + 纯函数派生：零 IO / 零 `f64` / 零 `HashMap` /
//! 零墙钟 / 零独立随机源 / 零新增权威运行态字段，不触
//! `compute_state_hash` / 快照 / `restore_snapshot` /
//! `first_difference()` 四处同步与三版本号（29 不 bump）。乘法复用
//! `q47_mul` / `wave_q47_mul` 的 `i128` 中间量、乘后 `>>16`、饱和到
//! `i64`；两环判据复用 `within_wave_sweep` 同口径整数平方 `d2<=r2`，
//! 不引 `Math.hypot` / 开方比例 / `double` 路线。判定只落在 falling
//! wave field（每波独立均摊）侧、不落在 travelling wave front
//! （顺序预算扣减）侧；`healWave` 与 `spendWave` 两套预算分离、
//! 光环回复侧同名 `pctOfMax` 已由 C25 承接，均不重复登记为「新覆盖」。

use crate::ability_aura_deep_effects::q47_mul;
use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_wave_budget_reentry::{wave_q47_mul, within_wave_sweep};
use crate::gameplay::{AbilityLevelDef, DefId};

/// 单条逐 code 结算形状：`code` 分派键 → 槽位索引 / 三乘子门控。
///
/// 字段只登记**槽位索引与门控形状**，不登记倍率 / 半径 / 预算的
/// 数值真值（ADR 0004 运行时注入、不冻结进编译期默认常量）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaveSettlementRule {
    pub code: DefId,
    /// `pctOfMax` 比例 Q47.16 raw 槽（`data_fixed` 索引）。
    pub pct_of_max_slot: u8,
    /// `halfRing.fullRadius` 半径槽（`data` 索引）。
    pub half_ring_radius_slot: u8,
    /// `halfRing.factor` 外环倍率 Q47.16 raw 槽（`data_fixed` 索引）。
    pub half_ring_factor_slot: u8,
    /// `spellTypeMult` 护甲类倍率 Q47.16 raw 槽（`data_fixed` 索引）。
    pub spell_type_mult_slot: u8,
    /// `:23854` 的 `pctOfMax` 门控（波次侧按受害者 `max_hp`）。
    pub pct_of_max: bool,
    /// `:23856` 的 `halfRing` 门控（内环全额 / 外环 `factor`）。
    pub half_ring: bool,
    /// `:23857` 的 `spellTypeMult` 门控（护甲类倍率、非护甲数值）。
    pub spell_type_mult: bool,
}

/// 4 条逐 code 结算形状规则组（按 `code_id` 数值升序、逐条唯一、
/// 全在 213 真 code 白名单内：`AHbz AOsh AUdd ANrf`）。
///
/// 分派缝沿用结论 K17 的 `SPELL_HANDLERS`（`spells.ts:1696`）/
/// `WAVE_FIELDS`（`:1004`）/ `DIRECTIONAL_WAVES` / `useSpecific` 三组；
/// `SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction`
/// 37 变体逐字保留、`effect_kind_code()` 码 0–20 不动、不新增
/// `EffectKind` 码与 proto 变体。244 条 ≠ 213 code，不冒充逐项对齐。
pub const WAVE_SETTLEMENT_SHAPE_RULES: &[WaveSettlementRule] = &[
    // [取舍] `AHbz` 为 `WAVE_FIELDS` 波场分派缝（`spells.ts:1004`），
    // 只登记 `:23854` / `:23857` 两乘子的槽位形状；护甲类倍率是
    // `damageMultiplier(AttackType.Spells, t.armorType)` 的倍率槽，
    // 不是护甲数值槽（`world.ts:24473-24476`）。
    WaveSettlementRule {
        code: code_id("AHbz"),
        pct_of_max_slot: 5,
        half_ring_radius_slot: 6,
        half_ring_factor_slot: 7,
        spell_type_mult_slot: 8,
        pct_of_max: true,
        half_ring: false,
        spell_type_mult: true,
    },
    // [取舍] `AOsh` 与 C26 的 `api.launchWave`:2363 同源分派缝，
    // 只登记 `:23856` 两环槽位形状与 `:23857` 护甲类倍率槽；
    // `halfRing` 上游实例 `Nvc6`（`:3118-3119`）不在 213 白名单、
    // 不进规则组、不臆造 code 归属。
    WaveSettlementRule {
        code: code_id("AOsh"),
        pct_of_max_slot: 5,
        half_ring_radius_slot: 6,
        half_ring_factor_slot: 7,
        spell_type_mult_slot: 8,
        pct_of_max: false,
        half_ring: true,
        spell_type_mult: true,
    },
    // [取舍] `AUdd` 为 `damagePctOfMax?: boolean` 实例
    // （`spells.ts:567-570` / `:2970`），只登记 `:23854` 的按目标
    // `max_hp` 比例乘算槽位形状、不承接光环回复侧同名机制。
    WaveSettlementRule {
        code: code_id("AUdd"),
        pct_of_max_slot: 5,
        half_ring_radius_slot: 6,
        half_ring_factor_slot: 7,
        spell_type_mult_slot: 8,
        pct_of_max: true,
        half_ring: false,
        spell_type_mult: false,
    },
    // [取舍] `ANrf` 为 `WAVE_FIELDS` 另一波场 code，三乘子槽位形状
    // 与 `AHbz` / `AOsh` 同源、不另立第二套查表口径。
    WaveSettlementRule {
        code: code_id("ANrf"),
        pct_of_max_slot: 5,
        half_ring_radius_slot: 6,
        half_ring_factor_slot: 7,
        spell_type_mult_slot: 8,
        pct_of_max: true,
        half_ring: true,
        spell_type_mult: true,
    },
];

/// 单一查表出口：按 `code` 分派键取逐 code 结算形状。
///
/// **双门控**：`semantics_by_code()` 的 213 真 code 白名单 +
/// 静态表命中（与 `spellapi_effects()` 双门控同族）；缺表 /
/// 未登记 code（不在白名单）/ 合成 fixture 返回 `None`，由既有
/// 单一结算点逐字节回落 C30 链，不让未登记 code 也承接。
pub fn wave_settlement_rule(code: DefId) -> Option<&'static WaveSettlementRule> {
    semantics_by_code(code)?;
    WAVE_SETTLEMENT_SHAPE_RULES
        .iter()
        .find(|rule| rule.code == code)
}

/// `:23856` 的内环 / 外环（内环全额、外环乘 `factor`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WaveRing {
    Inner,
    Outer,
}

/// 运行时注入的三乘子形状（纯值输入、非权威运行态字段）。
///
/// 全部槽位真值由 `wave_settlement_shape()` 从既有 `AbilityLevelDef`
/// 派生：坐标差 / 目标体半径由调用方按稳定 `EntityId` 序给出，
/// 目标 `max_hp` 取波次伤害侧受害者最大生命（不含 mana 池）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaveSettlementShape {
    pub rule: &'static WaveSettlementRule,
    /// `pctOfMax` 比例 Q47.16 raw（0 = 无值、门控不乘）。
    pub pct_of_max_raw: i64,
    /// 目标 `max_hp`（Q47.16 raw 域整数，非 mana 池）。
    pub target_max_hp: i64,
    /// `halfRing.fullRadius`（Q47.16 raw，到体边缘距离阈值）。
    pub half_ring_full_radius: i64,
    /// `halfRing.factor` 外环倍率 Q47.16 raw（0 = 无值）。
    pub half_ring_factor_raw: i64,
    /// 目标体半径（Q47.16 raw，由「到体边缘距离」判据扣除）。
    pub target_radius: i64,
    /// 波心到目标的 Q47.16 坐标差（整数平方判据输入）。
    pub dx: i64,
    pub dy: i64,
    /// `spellTypeMult` 护甲类倍率 Q47.16 raw（非护甲数值）。
    pub spell_type_mult_raw: i64,
}

/// `data` 槽位真值（`dataCell` 无值返回 `None`，不静默钳位）。
fn data_slot(level: &AbilityLevelDef, index: u8) -> Option<i64> {
    level.data.get(index as usize).copied()
}

/// `data_fixed` 槽位真值（`dataCell` 无值返回 `None`）。
fn fixed_slot(level: &AbilityLevelDef, index: u8) -> Option<i64> {
    level.data_fixed.get(index as usize).copied()
}

/// 由逐 code 规则组 + 运行时注入的等级真值派生三乘子形状。
///
/// 两种「无值」区分：槽位索引越界（`dataCell`）返回 `None`；
/// 槽位真值为 0 / 负（`d()` NaN-safe）记中性 0、门控跳过乘算。
/// 全中性夹具返回 `None`，让既有单一结算点逐字节回落 C30 链。
/// 零 IO / 零 `f64` / 零新权威字段，真值不冻结进编译期常量。
pub fn wave_settlement_shape(
    code: DefId,
    level: &AbilityLevelDef,
    target_max_hp: i64,
    dx: i64,
    dy: i64,
    target_radius: i64,
) -> Option<WaveSettlementShape> {
    let rule = wave_settlement_rule(code)?;
    let mut pct_of_max_raw = 0;
    let mut half_ring_full_radius = 0;
    let mut half_ring_factor_raw = 0;
    let mut spell_type_mult_raw = 0;
    if rule.pct_of_max {
        pct_of_max_raw = fixed_slot(level, rule.pct_of_max_slot)?.max(0);
    }
    if rule.half_ring {
        half_ring_full_radius = data_slot(level, rule.half_ring_radius_slot)?.max(0);
        half_ring_factor_raw = fixed_slot(level, rule.half_ring_factor_slot)?.max(0);
    }
    if rule.spell_type_mult {
        spell_type_mult_raw = fixed_slot(level, rule.spell_type_mult_slot)?.max(0);
    }
    let neutral = pct_of_max_raw == 0
        && half_ring_full_radius == 0
        && half_ring_factor_raw == 0
        && spell_type_mult_raw == 0;
    if neutral {
        return None;
    }
    Some(WaveSettlementShape {
        rule,
        pct_of_max_raw,
        target_max_hp: target_max_hp.max(0),
        half_ring_full_radius,
        half_ring_factor_raw,
        target_radius: target_radius.max(0),
        dx,
        dy,
        spell_type_mult_raw,
    })
}

/// `halfRing` 到体边缘距离判据（`within_wave_sweep` 同口径整数平方
/// `d2<=r2`，`i128` 防溢出，不引 `Math.hypot` / 开方比例 / `f64`）。
///
/// 上游 `:23855-23856` 的 `hypot(t.x-w.x,t.y-w.y) - t.radius > fullRadius`
/// 等价于内环条件 `hypot <= fullRadius + t.radius`，故以
/// `within_wave_sweep(dx, dy, fullRadius + radius)` 表达；无两环形状
/// （门控关闭 / 半径无值）恒为内环全额。
pub fn wave_half_ring(shape: &WaveSettlementShape) -> WaveRing {
    if !shape.rule.half_ring || shape.half_ring_full_radius <= 0 {
        return WaveRing::Inner;
    }
    let edge = shape
        .half_ring_full_radius
        .saturating_add(shape.target_radius);
    if within_wave_sweep(shape.dx, shape.dy, edge) {
        WaveRing::Inner
    } else {
        WaveRing::Outer
    }
}

/// `:23854 → :23856 → :23857` 三乘子顺序的单一形状链（纯函数）。
///
/// `base` 已由既有单一结算点施加 `:23829` 均摊与 `:23850` 建筑减伤；
/// 本函数只按上游顺序追加三乘子，不造第二结算点 / 第二套查表口径。
/// 乘算一律 `q47_mul` / `wave_q47_mul`（`i128` 中间量、乘后 `>>16`、
/// 饱和到 `i64`），门控关闭 / 无值槽恒不乘，结果不返回负值。
pub fn wave_shaped_amount(base: i64, shape: &WaveSettlementShape) -> i64 {
    let rule = shape.rule;
    let mut dmg = base.max(0);
    // `:23854` `pctOfMax`：波次侧按目标 `max_hp`，不误用 mana 池。
    if rule.pct_of_max && shape.pct_of_max_raw > 0 {
        let ratio = q47_mul(shape.pct_of_max_raw, shape.target_max_hp);
        dmg = wave_q47_mul(dmg, ratio);
    }
    // `:23856` `halfRing`：内环全额、外环 `factor`。
    if rule.half_ring
        && shape.half_ring_full_radius > 0
        && wave_half_ring(shape) == WaveRing::Outer
        && shape.half_ring_factor_raw > 0
    {
        dmg = wave_q47_mul(dmg, shape.half_ring_factor_raw);
    }
    // `:23857` `spellTypeMult`：护甲类倍率 Q47.16 raw，非护甲数值。
    if rule.spell_type_mult && shape.spell_type_mult_raw > 0 {
        dmg = wave_q47_mul(dmg, shape.spell_type_mult_raw);
    }
    dmg.max(0)
}
