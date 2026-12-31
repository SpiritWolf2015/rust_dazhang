//! C15：`waveField` 槽位真值消费与 `landWave` 均分 / 建筑减伤的纯函数派生。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts:1004`
//! 的 `WAVE_FIELDS`、`:1054-1056` 的 `waveSchedule`、`:1067-1097` 的
//! `waveField`，以及 `src/sim/world.ts:23817-23857` 的 `landWave` 结算
//! 形状，按 ADR 0001 2026-12-26 复核记录用 Rust 重写等价逻辑、不复制
//! TypeScript 源文件、不引入依赖。
//!
//! 本模块只由既有 `AbilityLevelDef` 与既有权威运行态派生编译期结构与
//! 整数金额：零 IO、零 `f64`、零墙钟、零独立随机源、零新增权威运行态
//! 字段，不触碰 `compute_state_hash` / 快照 / `first_difference()` / 恢复
//! 四处同步，也不改 `compute_defs_hash` 布局与三版本号（ADR 0002 /
//! ADR 0005）。逐帧波次调度仍由 `EffectDef.duration_frames`（30 Hz
//! 整数帧）与既有 `ZoneState.remaining` 表达，不引 `tick(dt)` 秒制。
//!
//! [取舍] `artPerWave`（DataC）/ `dot.dps`（DataE）/ `SHARD_GAP=0.05` /
//! `SHARD_FALL=0.8` 秒制、`fieldArt` / `fieldLoop` 表现字段，
//! 以及 `stun` 等玩法盲区、`Math.hypot` / `api.rng()` / `WaveImpact`
//! 对象展开 / `SpellApi` 状态依赖属固有盲区，不承接；
//! `halfRing` / `pctOfMax` / `spellTypeMult` 三项已由 C31 承接形状
//! （`:23854 → :23856 → :23857` 落在同一结算点），数值真值仍 `[待核]`、
//! 运行时由本机合法导出表注入不冻结（ADR 0004）；
//! 编译期静态结构按 C9 先例不进
//! `compute_defs_hash`。均分用 Q47.16 域整数除法
//! 向零截断、不引浮点；`building_reduction_raw > 0` 门控沿用上游
//! `world.ts:23850`，`raw == 0` MUST 无条件不乘，保证缺表 / 中性夹具
//! 逐字节回落 C30 链。数值真值运行时由玩家本机合法导出表注入，不冻结
//! 进编译期默认常量（ADR 0004）；不冒充 213 个 code 已逐项对齐，不冒充
//! 规则已完整实现或已人工验收，实现状态仍为「部分落地」。
//!
//! C17 D1/D2：本模块追加 `ChainState` 波次预算派生与 30 Hz 整数帧整除
//! 判定纯函数。仍只消费既有 `bounces` / `remaining` 两字段，零新增权威
//! 运行态字段 → `compute_state_hash` / 快照 / `first_difference()` / 恢复
//! 四处同步与三版本号（24）不变、不 bump；`compute_defs_hash` 布局与
//! `EffectKind` / `BehaviorKind` 码表逐字节不动（ADR 0002 / ADR 0005）。
//! 上游 `tickSpellFields` 的 `timer` / `done` 形状由既有整数帧表达，不引
//! `tick(dt)` 浮点秒制 / `f64` / 墙钟 / 独立随机源。

use crate::ability_conditional::MAX_CHAIN_LENGTH;
use crate::ability_system::ChainState;
use crate::ability_targeting::{area_radius_raw, wave_schedule};
use crate::ability_wave_settlement_shapes::WaveSettlementShape;
use crate::fixed::{SCALE, SimFixed};
use crate::gameplay::AbilityLevelDef;

/// `waveField` DataB / DataD / DataF 槽位真值的编译期派生结构。
///
/// 六项全部来自既有等级真值与既有调度纯函数，不是权威运行态字段、
/// 不进 `compute_defs_hash` 布局，故本模块不触四处同步与三版本号
/// （当前版本由 C24 统一为 25，C15 本批不 bump）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaveField {
    /// 波数（`DataA` 折 `wave_schedule()`，钳到既有引擎预算）。
    pub waves: usize,
    /// 波间隔（30 Hz 整数帧，`cast_frames.max(1)` 保底）。
    pub interval_frames: u32,
    /// 每波伤害（`DataB` / `data[1]`，对应上游 `damagePerWave`）。
    pub damage_per_wave: i64,
    /// 建筑减伤乘子（`DataD` / `data_fixed[3]` 的 Q47.16 raw）。
    pub building_reduction_raw: i64,
    /// 单波总伤害上限（`DataF` / `data[5]`）。
    pub max_damage_per_wave: i64,
    /// 区域半径真值（`area_raw` / `range_raw` 优先，否则 `fallback`）。
    pub radius_raw: i64,
}

/// 由既有等级真值派生 `WaveField`（纯函数，零 IO、零新增权威态）。
///
/// 波数 / 间隔只经 `wave_schedule()` 单一出口；区域半径只经
/// `area_radius_raw(Some(level), fallback)`，与 C13/C14 的点目标半径
/// 链同源。缺表 / 无等级真值时调用方不构造本结构、逐字节回落 C30 链。
pub fn wave_field(level: &AbilityLevelDef, fallback_radius: i64) -> WaveField {
    let (waves, interval_frames) = wave_schedule(level);
    WaveField {
        waves,
        interval_frames,
        damage_per_wave: level.data[1],
        building_reduction_raw: level.data_fixed[3],
        max_damage_per_wave: level.data[5],
        radius_raw: area_radius_raw(Some(level), fallback_radius),
    }
}

/// `zone_radius_raw()` 的回退半径与 `WaveField.radius_raw` 同源（[取舍]）。
///
/// 等级未声明区域 / 射程真值时返回 `fallback`；点目标自带半径与等级
/// 声明真值优先口径由 `zone_radius_raw()` 自身保持逐字节不变。
pub fn wave_radius_fallback(level: Option<&AbilityLevelDef>, fallback: i64) -> i64 {
    level.map_or(fallback.max(0), |level| {
        wave_field(level, fallback).radius_raw
    })
}

/// 上游 `landWave` 的 `each` 均分与建筑减伤（纯函数，`i128` 防溢出）。
///
/// 均分口径：`maxDamage > 0 && hit.length * damage > maxDamage` 时
/// `each = maxDamage / hit.length`，否则 `each = damage`；全部为 Q47.16
/// 域整数除法向零截断、不引 `f64`。仅当 `building_reduction_raw > 0`
/// 且 `is_building` 为真，才用 `SimFixed::from_raw()` 的 Q47.16 定点乘
/// 施加建筑减伤；`raw == 0` / 缺表 / 非建筑 MUST 无条件不乘。
pub fn settled_wave_amount(field: &WaveField, beneficiaries: usize, is_building: bool) -> i64 {
    settled_wave_amount_shaped(field, beneficiaries, is_building, None)
}

/// C31：同一结算点按 `:23850 → :23854 → :23856 → :23857` 顺序追加
/// 三乘子形状（纯函数派生、零新增权威运行态字段）。
///
/// `:23829` 均摊与 `:23850` 建筑减伤保持既有 C30 链逐字节口径；
/// `shape` 为 `None`（缺表 / 未登记 code / 中性夹具）时无条件
/// 逐字节回落该链。三乘子只由 `wave_shaped_amount()` 单一形状链
/// 施加，不造第二结算点 / 第二套查表口径 / 新帧阶段。
pub fn settled_wave_amount_shaped(
    field: &WaveField,
    beneficiaries: usize,
    is_building: bool,
    shape: Option<&WaveSettlementShape>,
) -> i64 {
    let count = beneficiaries.max(1) as i128;
    let damage = field.damage_per_wave.max(0) as i128;
    let max_damage = field.max_damage_per_wave.max(0) as i128;
    let each = if max_damage > 0 && count.saturating_mul(damage) > max_damage {
        (max_damage / count).clamp(0, i64::MAX as i128) as i64
    } else {
        field.damage_per_wave.max(0)
    };
    let base = if is_building && field.building_reduction_raw > 0 {
        let reduction = SimFixed::from_raw(field.building_reduction_raw);
        let product = (each as i128).saturating_mul(reduction.raw() as i128);
        (product / (SCALE as i128)).clamp(0, i64::MAX as i128) as i64
    } else {
        each
    };
    match shape {
        Some(shape) => crate::ability_wave_settlement_shapes::wave_shaped_amount(base, shape),
        None => base,
    }
}

/// 结算点单一门控：无 `maxDamage` 声明 / 无受益者 / 缺表 / 中性夹具
/// 逐字节回落 `effect.amount.max(0)`（C11/C12 口径的 C14 链）。
///
/// 受益者数由既有 `ZoneState.beneficiaries` 的稳定 `EntityId` 序派生，
/// 建筑分类由既有 `FactionUnitRole.is_building` 派生，均不新增权威字段。
pub fn settled_wave_damage(
    field: Option<&WaveField>,
    effect_amount: i64,
    beneficiaries: usize,
    is_building: bool,
) -> i64 {
    settled_wave_damage_shaped(field, effect_amount, beneficiaries, is_building, None)
}

/// C31：同一门控出口的三乘子形状变体（`shape` 为 `None` 时与
/// `settled_wave_damage()` 逐字节同值、回落 C30 链）。
pub fn settled_wave_damage_shaped(
    field: Option<&WaveField>,
    effect_amount: i64,
    beneficiaries: usize,
    is_building: bool,
    shape: Option<&WaveSettlementShape>,
) -> i64 {
    let fallback = effect_amount.max(0);
    let Some(field) = field else {
        return fallback;
    };
    if field.max_damage_per_wave <= 0 || beneficiaries == 0 {
        return fallback;
    }
    settled_wave_amount_shaped(field, beneficiaries, is_building, shape).max(0)
}

/// C17 D1：波数 / 间隔真值门控的单一入口（缺表 / 合成夹具返回 `None`）。
///
/// [取舍] 只用既有 `AbilityLevelDef` 的 DataA / DataB / `cast_frames`
/// 判「是否注入真值」：三者全为 0 即缺列 / 未注入，消费点 MUST 逐字节
/// 回落 C16 链（`constants.chain_bounces.max(1)` /
/// `constants.zone_frames.max(1)`），不把 `wave_schedule()` 的 6 / 1 保底
/// 误当真值。波数 / 间隔仍只经 `wave_field()` → `wave_schedule()`
/// 一条出口派生，无第二套口径（ADR 0004 / SRP / CARP）。
pub fn wave_chain_field(
    level: Option<&AbilityLevelDef>,
    fallback_radius: i64,
) -> Option<WaveField> {
    let level = level?;
    let declared = level.data[0] != 0 || level.data[1] != 0 || level.cast_frames != 0;
    declared.then(|| wave_field(level, fallback_radius))
}

/// C17 D1：`Wave` 链的 `bounces` / `remaining` 预算（30 Hz 整数帧）。
///
/// [取舍] `bounces` 取 `wave_schedule()` 派生并钳到 `MAX_CHAIN_LENGTH`
/// 的波数；`remaining` 取 `interval_frames` 与 `EffectDef.duration_frames`
/// 的较大值乘波数（`u32` 饱和运算、上界 `u32::MAX`，与 C10 链的
/// `duration_frames × waves` 口径同族）。整除关系
/// `remaining % bounces == 0` 初始成立，供 `is_wave_frame()` 作帧钟。
/// 纯整数、无 `f64` / 秒制 / 独立随机源、不写权威状态。
pub fn wave_chain_frames(field: &WaveField, duration_frames: u32) -> (u32, u32) {
    let bounces = u32::try_from(field.waves).unwrap_or(u32::MAX).max(1);
    let interval = field.interval_frames.max(duration_frames).max(1);
    (bounces, interval.saturating_mul(bounces).max(1))
}

/// C17 D1：C10 `Chain` 规则的目标数真值（DataB / `data[1]`）。
///
/// 与 `ConditionalRule::Chain` 的 `count` 同源并同钳到
/// `MAX_CHAIN_LENGTH`；`chainFrom` 的 DataC（衰减）是另一 code 语义，
/// MUST NOT 与 Wave 类混用。无等级 / 无目标数真值返回 `None`。
pub fn chain_hop_count(level: Option<&AbilityLevelDef>) -> Option<u32> {
    let level = level?;
    let count = level.data[1].clamp(0, MAX_CHAIN_LENGTH as i64) as u32;
    (count > 0).then_some(count)
}

/// C17 D1：`ChainBounce` 链的 `bounces` / `remaining` 预算。
///
/// `bounces` 由 C10 `Chain` 目标数真值派生，`remaining` 由
/// `EffectDef.duration_frames`（30 Hz 整数帧）乘跳跃数派生；`u32`
/// 饱和运算、显式保底 1，不引浮点 / 墙钟 / 新权威字段。
pub fn chain_hop_frames(hops: u32, duration_frames: u32) -> (u32, u32) {
    let bounces = hops.max(1);
    (
        bounces,
        duration_frames.max(1).saturating_mul(bounces).max(1),
    )
}

/// C17 D2 / C18 D1：该帧是否为一波 / 一跳（30 Hz 整数帧整除判定）。
///
/// 以既有 `ChainState.remaining` 递减作唯一帧钟，在本帧递减前取值：
/// `bounces > 0 && remaining > 0` 且常规预算满足整除关系。预算
/// `bounces` 被均匀映射到帧窗口 `remaining` 上，逐帧波次 ≤ 预算、无
/// `f64` 除法 / 独立随机源 / `tick(dt)` 秒制 / 新增权威字段。
/// `bounces == 0` / `remaining == 0` 恒不命中，不产生除零。
/// [取舍] **饱和触顶首帧承保**：`wave_chain_frames()` 的
/// `saturating_mul` 令 `remaining` 触顶 `u32::MAX` 时整除关系被截断，
/// 首帧（预算尚未递减）MUST 仍命中一波；用纯 `u64` 整除等价式与
/// 显式首帧条件，无浮点 / 除零 / 新权威字段。中性夹具 / 常规预算
/// 的既有字节链逐字节回落 C17 链（ADR 0002），饱和边界已知限制消解。
pub fn is_wave_frame(chain: &ChainState) -> bool {
    wave_frame_hit(u64::from(chain.bounces), u64::from(chain.remaining))
}

/// C18 D1：帧钟判定的文件级单一出口（纯 `u64` 整数、无 `f64` / 除零）。
///
/// 常规态以 `remaining / bounces` 的 `u64` 整除等价式
/// （`remaining / bounces * bounces == remaining`）保留 C17 的
/// `remaining % bounces == 0` 判据；饱和触顶态追加
/// `remaining == u64::from(u32::MAX)` 的显式首帧条件。`bounces == 0`
/// / `remaining == 0` 先短路返回 false，两分支都不产生除零。
/// 新增逻辑放文件级 helper 守 `check_code_budget.py` 单函数 200 行，
/// 不改 `ChainState` / 四处同步 / 三版本号 / `compute_defs_hash` 布局。
fn wave_frame_hit(bounces: u64, remaining: u64) -> bool {
    if bounces == 0 || remaining == 0 {
        return false;
    }
    remaining == (remaining / bounces) * bounces || remaining == u64::from(u32::MAX)
}
