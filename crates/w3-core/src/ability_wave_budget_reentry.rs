//! C26：逐 code 波次链规则组、`CastContext.wave` 预算重入与权威波前运行态。
//!
//! 上游 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 与
//! `src/sim/world.ts` 的符号级调用链：
//! `SPELL_HANDLERS[code]`（`spells.ts:1696`）→ `SpellApi.launchWave`
//! （`world.ts:24553`，只是转发 `spawnWaveProjectile`）→
//! `spawnWaveProjectile`:20679 → `SimProjectile.wave`:20714（类型 `:291-301`）
//! → `tickWaveProjectile`:20731 / `:20801-20802` → `applySpellEffect`:20802
//! → 同一 handler 重入（`ctx={targetId,x,y,wave:w}` `:20758`）→
//! `waveAllowance`:886-887 → `spendWave`:889-892 → `spellDamage`；
//! `w.budget=ctx.wave.budget` 回写 `:20760`，`this.casting` 保存 / 恢复
//! 支撑嵌套重入 `:20821-20822`，`ctx.targetId && !ctx.wave` 把 Spell Shield
//! 限定为施法 `:20815`。波前推进 `travelled=min(dist,travelled+p.speed*dt)`
//! 、按 `halfWidth+WAVE_SWEEP_MARGIN` 取 `unitsInAreaInternal`、
//! `hit:number[]` 去重、`travelled>=dist` 即 `removeProjectile`
//! （`:20734,20748-20757,20763,20772,37925`），驱动在 projectile 循环
//! `:28814-28815`。`api.launchWave` 调用点恰 4 处
//! （`:925,2363,2386,2428`）。
//!
//! 对象字段的等价权威形状（逐字段登记、不复制 TS 源文件）：
//! - `WaveOptions`(`spells.ts:696-706`)：`tx,ty,dist,halfWidth` 必填 +
//!   `budget?` / `speed?` + `trail?:{art,step}`；本模块由 `ox,oy`、
//!   `dist`、`half_width`、`budget`、`speed` 承接，`trail` 属表现层不承接。
//! - `CastContext`(`:721-736`)：`targetId,x,y` + `wave?:{budget:number}`
//!   + `onBehalfOf?` + `auto?`；本模块由 `cast_target` 与 `budget` 承接，
//!   `onBehalfOf` / `auto` 属深层判据已知限制、不承接。
//! - `SimProjectile.wave`(`world.ts:291-301`)：几何与额度字段
//!   `ox,oy,dirX,dirY,dist,travelled,halfWidth,budget`、去重集合
//!   `hit:number[]`、可选 `trail?` 与
//!   `beast?:{deathArt,hit:WaveImpact}`；本模块 `hit` 换成稳定
//!   `EntityId` 有序集合（替代 `number[]`+`includes`），`beast` 属表现
//!   派生与均摊侧、不承接。
//! - `WaveImpact`(`world.ts:37982`) 二十余字段：标识与位置
//!   `code,t,x,y,area,damage`、施法与归属
//!   `casterId,team,maxDamage,buildingReduction,flags,pctOfMax`、
//!   门控与表现 `buildingsOnly,fellsTrees,struck?,dot,stun?,halfRing?,`
//!   以及 `skipEthereal?,hitArt?,hitAttach?,healField?` 属 `landWave`
//!   侧均摊、`each=maxDamage/hit.length` 每波独立不累计
//!   （`:23825,23829`），`waveImpacts` 以 `w.t-=dt` 落地 `:23501-23506`；
//!   **复用既有** `WaveField` / `settled_wave_amount()` /
//!   `settled_wave_damage()` / `wave_radius_fallback()`
//!   （`ability_wave_field.rs:47-64,84,97,119`）、`WaveState` /
//!   `waves: BTreeMap` / `wave_chain_field()` / `wave_chain_frames()`，
//!   MUST NOT 重复登记为「新覆盖」或造第二套查表口径。
//!
//! **两套（三族）预算分离（如实登记、不混为一谈）**：`WaveImpact` 是
//! `landWave` 侧按受益者数均摊、每波独立不累计；治疗预算
//! `maxHealPerWave` 走 `healWave` 同族均摊（`spells.ts:536-538,641-643,
//! 2652`；`world.ts:23818`），**与 `spendWave` 伤害预算不是同一机制**，
//! 内部均摊未逐行展开属参考缺口、回到人拍板。本模块只承接
//! `spendWave` 的「按到达序逐个消费剩余额度、跨 body 累计、不跨波
//! 重置、耗尽后波仍跑到 `dist` 仅伤害为 0」（`:890-891`）。
//! `settled_wave_amount()` 是「按受益者数均分」，无法表达「按到达序
//! 逐个消费剩余额度」，且 `WaveField` 是编译期派生、明确不进四处同步
//! （`ability_wave_field.rs:11-14,47-51`），预算与去重状态跨帧存活并
//! 影响伤害数值 → 必须新增权威波前对象（C26 真正缺口）。
//!
//! 槽位真值 / 倍率 / 半径 / 预算 MUST 运行时读本机合法导出表注入，
//! 沿用 `level.data[slot]` 与既有 `AbilitySemantic.value_slot` 派生口径、
//! 不冻结进编译期默认常量（ADR 0004）；`d()` 的 75 / 65 / 300 默认值
//! 只作上游依据、不进编译期常量。算术一律 `SimFixed` Q47.16 整数
//! （乘法 `i64` 乘后 `>>16`，`i128` 中间量防溢出）、30 Hz 整数帧步长，
//! 零 IO / 零 `f64` / 零 `HashMap` / 零墙钟 / 零独立随机源；不引
//! `Math.hypot`（`world.ts:4751,5536,20683`）/ `api.rng()`
//! （`spells.ts:37`）/ `tick(dt)` 浮点秒制（`world.ts:25873`）/
//! `emitEffect`（`spells.ts:199,1495`；`world.ts:24655`）表现层 /
//! `getUnit` · `hostile` · `lv` 深层判据 /
//! `trail.art` · `hitArt` · `hitAttach` · `dot.art` · `stun.art` ·
//! `healField` / `spawnedProjectiles` · `projectileImpacts` ·
//! `spellEffects` 表现派生 / TS 对象就地回写 / 预算跨波重置 /
//! 「每体均分」冒充「按到达序」。
//!
//! 编译期静态表按 C9 先例不进 `compute_defs_hash` / 内容身份（已知限制）；
//! 权威波前运行态 `WaveFrontRuntimeState` 作为 `Snapshot` 新顶层字段，进
//! `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 /
//! `restore_snapshot` / `first_difference()` 四处同步（ADR 0002 §6-8）。
//! 四字符 code 仅是引擎自研逻辑的分派键（Original code，ADR 0001
//! 2026-12-26 复核记录）；五个参考项目只读、不复制代码。本批是
//! **已知限制收口、不是新增 code 承接**，244 条 ≠ 213 code 不冒充逐项
//! 对齐、三态「部分落地」不升级。

use std::collections::{BTreeMap, BTreeSet};

use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_wave_field::wave_chain_field;
use crate::entity::EntityId;
use crate::fixed::{SCALE, isqrt};
use crate::gameplay::{AbilityLevelDef, DefId};
use crate::state_hash::StateHasher;

/// Q47.16 定点小数位（`SimFixed` 同域，乘法后右移位数）。
pub const WAVE_FRACTIONAL_BITS: u32 = 16;

/// 单条逐 code 波次链形状：`code` 分派键 → 槽位形状 / 门控标记。
///
/// 字段只登记**槽位索引与早退形状**，不登记 cap / 每体金额 / 半径 /
/// 预算的数值真值（ADR 0004 运行时注入、不冻结）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WaveBudgetRule {
    pub code: DefId,
    /// 主槽：cap（`d(lvl,1,*)`，上游 `AOsh` / `AUcs` / `breath()` 槽 1）。
    pub cap_slot: u8,
    /// 双列次槽：每体金额（`d(lvl,0,*)`，上游槽 0）。
    pub amount_slot: u8,
    /// 运行时注入的预算槽（等价 `WaveOptions.budget?`）。
    pub budget_slot: u8,
    /// 运行时注入的距离槽（等价 `WaveOptions.dist`）。
    pub dist_slot: u8,
    /// 运行时注入的每帧速度槽（等价 `WaveOptions.speed?`，30 Hz 整数帧）。
    pub speed_slot: u8,
    /// 运行时注入的扫除余量槽（等价 `halfWidth+WAVE_SWEEP_MARGIN`）。
    pub margin_slot: u8,
    /// `dmg>0` 才 `spellDamage`（`AOsh` `:2352-2357,2363`）。
    pub positive_only: bool,
    /// `dmg<=0 return`（`AUcs` `:2373-2380,2386`）。
    pub non_positive_return: bool,
    /// haze soak 门控（`ANbf` / `ACbf` 经 `breath()` 共享 `:902-927`）。
    /// 深层判据属已知限制，本批只登记形状、不引 `getUnit` · `hostile` · `lv`。
    pub haze_soak: bool,
    /// burn buff 不占预算（`:925`），只登记形状、不派生 buff 语义。
    pub burn_buff_free: bool,
}

/// 4 条逐 code 波次链规则组（按 code 字面量升序、逐条唯一、全在
/// 213 真 code 白名单内：`ACbf ANbf AOsh AUcs`）。
///
/// `SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code 与 `SpellApiAction` 37
/// 变体逐字保留、`effect_kind_code()` 码 0–20 不动、不新增
/// `EffectKind` 码与 proto 变体。逐条中文注释登记上游锚与金额形状。
pub const WAVE_BUDGET_REENTRY_RULES: &[WaveBudgetRule] = &[
    // [取舍] `ACbf` 与 `ANbf` 经 `breath()` 共享（`spells.ts:2445,2456,
    // 902-927`，`api.launchWave` `:925`）：cap=`d(lvl,1,0)`、每体
    // `d(lvl,0,65)`、haze soak 门控、burn buff 不占预算。数值真值
    // 只由 `level.data[slot]` 运行时注入，不冻结。
    WaveBudgetRule {
        code: code_id("ACbf"),
        cap_slot: 1,
        amount_slot: 0,
        budget_slot: 2,
        dist_slot: 3,
        speed_slot: 4,
        margin_slot: 5,
        positive_only: true,
        non_positive_return: false,
        haze_soak: true,
        burn_buff_free: true,
    },
    // [取舍] `ANbf` 为 `breath()` 的另一 code（`spells.ts:2445`），
    // 与 `ACbf` 共享同一 cap / 每体金额 / haze soak / burn buff 形状，
    // 不另立第二套查表口径。
    WaveBudgetRule {
        code: code_id("ANbf"),
        cap_slot: 1,
        amount_slot: 0,
        budget_slot: 2,
        dist_slot: 3,
        speed_slot: 4,
        margin_slot: 5,
        positive_only: true,
        non_positive_return: false,
        haze_soak: true,
        burn_buff_free: true,
    },
    // [取舍] `AOsh` cap=`d(lvl,1,0)`、每体 `d(lvl,0,75)`、
    // `dmg>0` 才 `spellDamage`、`api.launchWave` `:2363`
    // （`:2352-2357`）；`emitEffect` 表现层不承接。
    WaveBudgetRule {
        code: code_id("AOsh"),
        cap_slot: 1,
        amount_slot: 0,
        budget_slot: 2,
        dist_slot: 3,
        speed_slot: 4,
        margin_slot: 5,
        positive_only: true,
        non_positive_return: false,
        haze_soak: false,
        burn_buff_free: false,
    },
    // [取舍] `AUcs` cap=`d(lvl,1,300)`、每体 `d(lvl,0,75)`、
    // `dmg<=0 return`、`emitEffect(specialArt)` 表现层不承接、
    // `api.launchWave` `:2386`（`:2373-2380`）；300 / 75 为
    // 上游 `d()` 默认值依据，运行时注入、不冻结。
    WaveBudgetRule {
        code: code_id("AUcs"),
        cap_slot: 1,
        amount_slot: 0,
        budget_slot: 2,
        dist_slot: 3,
        speed_slot: 4,
        margin_slot: 5,
        positive_only: false,
        non_positive_return: true,
        haze_soak: false,
        burn_buff_free: false,
    },
];

/// 单一查表出口：按 `code` 分派键取逐 code 波次链形状。
///
/// 缺表 / 未登记 code（不在 213 真 code 白名单）/ 合成 fixture 返回
/// `None`，由既有消费点逐字节回落 C25 链，不让未登记 code 也承接。
pub fn wave_budget_rule(code: DefId) -> Option<&'static WaveBudgetRule> {
    WAVE_BUDGET_REENTRY_RULES
        .iter()
        .find(|rule| rule.code == code)
}

/// 单一权威波前对象：`SimProjectile.wave` 的等价权威形状。
///
/// 全部几何与额度为 Q47.16 `SimFixed` 整数原始值；`hit` 为稳定
/// `EntityId` 有序集合，替代上游 `hit:number[]`+`includes`。
/// `budget` 只减不重置：等价 `w.budget=ctx.wave.budget` 回写
/// （`world.ts:20760`），`cap<=0` 不封顶、预算耗尽仍跑到 `dist`。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct WaveFront {
    pub ox: i64,
    pub oy: i64,
    pub dir_x: i64,
    pub dir_y: i64,
    pub travelled: i64,
    pub dist: i64,
    pub half_width: i64,
    pub margin: i64,
    pub speed: i64,
    pub budget: i64,
    /// `waveAllowance` 的 cap（`cap<=0` 不封顶）。
    pub cap: i64,
    /// 每体金额（运行时注入，不冻结）。
    pub per_body: i64,
    pub hit: BTreeSet<EntityId>,
    pub code: DefId,
    pub rank: u32,
    pub ability_id: DefId,
    pub caster_id: u64,
    /// 等价 `this.casting` 保存 / 恢复的嵌套重入前施法者（0 = 无）。
    pub casting_saved: u64,
    /// 等价 `ctx.targetId && !ctx.wave` 的施法限定目标（0 = 无限定）。
    pub cast_target: u64,
}

/// C26 新增权威运行态：挂在 `Snapshot` 顶层字段，随
/// `compute_state_hash` / 快照 / `restore_snapshot` /
/// `first_difference()` 四处同步（`ADR 0002 §6-8`）。
///
/// `fronts` 用 `BTreeMap<u32, WaveFront>` 稳定键序、`hit` 用
/// `BTreeSet<EntityId>` 稳定 `EntityId` 序；`casting` 是
/// `this.casting` 保存 / 恢复支撑嵌套重入的等价权威态形状。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct WaveFrontRuntimeState {
    pub fronts: BTreeMap<u32, WaveFront>,
    pub next_id: u32,
    pub casting: Option<u64>,
}

impl WaveFrontRuntimeState {
    /// 进 `compute_state_hash()` 的 FNV-1a 链：显式小端字节编码，
    /// 字段顺序与 `first_difference()` 一致，漏接任一字段 MUST 验红。
    pub fn hash(&self, hasher: &mut StateHasher) {
        hasher.write_u64(self.fronts.len() as u64);
        for (&id, front) in &self.fronts {
            hasher.write_u32(id);
            hasher.write_i64(front.ox);
            hasher.write_i64(front.oy);
            hasher.write_i64(front.dir_x);
            hasher.write_i64(front.dir_y);
            hasher.write_i64(front.travelled);
            hasher.write_i64(front.dist);
            hasher.write_i64(front.half_width);
            hasher.write_i64(front.margin);
            hasher.write_i64(front.speed);
            hasher.write_i64(front.budget);
            hasher.write_i64(front.cap);
            hasher.write_i64(front.per_body);
            hasher.write_u64(front.hit.len() as u64);
            for entity in &front.hit {
                hasher.write_u64(entity.value());
            }
            hasher.write_u32(front.code);
            hasher.write_u32(front.rank);
            hasher.write_u32(front.ability_id);
            hasher.write_u64(front.caster_id);
            hasher.write_u64(front.casting_saved);
            hasher.write_u64(front.cast_target);
        }
        hasher.write_u32(self.next_id);
        match self.casting {
            Some(caster) => {
                hasher.write_u8(1);
                hasher.write_u64(caster);
            }
            None => hasher.write_u8(0),
        }
    }

    /// 首个差异字段的稳定诊断名（ADR 0002 §5）。
    pub fn first_difference(&self, other: &Self) -> Option<&'static str> {
        if self.fronts != other.fronts {
            return Some("wave_fronts");
        }
        if self.next_id != other.next_id {
            return Some("wave_front_next_id");
        }
        if self.casting != other.casting {
            return Some("wave_front_casting");
        }
        None
    }
}

/// `waveAllowance`:886-887 等价：`cap<=0` 不封顶（`None` 表示 Infinity）。
pub fn wave_allowance(cap: i64) -> Option<i64> {
    (cap > 0).then_some(cap)
}

/// `spendWave`:889-892 等价：`dealt=min(dmg,max(0,budget))`、剩余额度
/// 只减不重置（跨 body 累计、不跨波重置），`cap<=0` 不封顶。
///
/// `cap` 只钳剩余额度上限（`cap<=0` 不封顶），`dmg` 由每体金额注入
/// 真值派生；预算耗尽返回 `dealt=0`，波前仍跑到 `dist`、仅伤害为 0。
pub fn spend_wave_budget(budget: i64, cap: i64, damage: i64) -> (i64, i64) {
    let remaining = wave_allowance(cap).map_or(budget, |cap| budget.min(cap));
    let dealt = damage.max(0).min(remaining.max(0));
    (dealt, remaining.saturating_sub(dealt))
}

/// Q47.16 定点乘（`i64` 乘后 `>>16`，`i128` 中间量防溢出）。
pub fn wave_q47_mul(a: i64, b: i64) -> i64 {
    let product = (a as i128).saturating_mul(b as i128);
    (product >> WAVE_FRACTIONAL_BITS).clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

/// 30 Hz 整数帧步长：`travelled=min(dist,travelled+p.speed*dt)` 的
/// 等价整数帧形式（`speed` 已是每逻辑帧 Q47.16 行进量，无 `dt` / `f64`）。
pub fn wave_front_step(travelled: i64, dist: i64, speed: i64) -> i64 {
    travelled
        .saturating_add(speed.max(0))
        .min(dist.max(0))
        .max(0)
}

/// 波前当前中心（Q47.16 整数，方向乘已行进距离后 `>>16`）。
pub fn wave_front_center(front: &WaveFront) -> (i64, i64) {
    (
        front
            .ox
            .saturating_add(wave_q47_mul(front.dir_x, front.travelled)),
        front
            .oy
            .saturating_add(wave_q47_mul(front.dir_y, front.travelled)),
    )
}

/// `halfWidth+WAVE_SWEEP_MARGIN` 的 `unitsInAreaInternal` 等价整数平方判据
/// （`i128` 防溢出，不引 `Math.hypot` / `f64` / 开方比例）。
pub fn within_wave_sweep(dx: i64, dy: i64, radius: i64) -> bool {
    if radius <= 0 {
        return false;
    }
    let d2 = (dx as i128).saturating_mul(dx as i128) + (dy as i128).saturating_mul(dy as i128);
    let r2 = (radius as i128).saturating_mul(radius as i128);
    d2 <= r2
}

/// `ctx.targetId && !ctx.wave` 施法限定（`world.ts:20815`）的等价形状：
/// 有 `wave` 时不把 Spell Shield 限定为施法。
pub fn wave_cast_guard(cast_target: u64, wave_present: bool) -> Option<u64> {
    (cast_target != 0 && !wave_present).then_some(cast_target)
}

/// 施法者到目标的整数几何（Q47.16 方向归一化，整数 `isqrt` 不开
/// `Math.hypot` 浮点路线）。
///
/// `dist == 0` 返回 `None`，由调用点逐字节回落 C25 链。
pub fn wave_front_geometry(ox: i64, oy: i64, tx: i64, ty: i64) -> Option<(i64, i64, i64)> {
    let dx = tx.saturating_sub(ox);
    let dy = ty.saturating_sub(oy);
    let squared = (dx as i128).saturating_mul(dx as i128) + (dy as i128).saturating_mul(dy as i128);
    let dist = isqrt(squared.clamp(0, i64::MAX as i128));
    if dist <= 0 {
        return None;
    }
    Some((
        (dx as i128 * SCALE as i128 / dist).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
        (dy as i128 * SCALE as i128 / dist).clamp(i64::MIN as i128, i64::MAX as i128) as i64,
        dist.clamp(0, i64::MAX as i128) as i64,
    ))
}

/// 槽位真值单一读取口径（`level.data[slot]` 注入、`min(8)` 钳位、
/// 不冻结数值真值；沿用 `AbilitySemantic.value_slot` 派生口径）。
fn slot(level: &AbilityLevelDef, index: u8) -> i64 {
    level.data[(index as usize).min(level.data.len() - 1)]
}

/// 由逐 code 规则组 + 运行时注入的等级真值 + 施法 `ctx` 派生权威波前对象。
///
/// **双门控**：`semantics_by_code()` 白名单 +
/// `wave_chain_field()` 的 declared 门控（与 `spellapi_effects()`
/// 双门控同族、单一查表出口、不造第二套口径）；缺表 / 未登记 code /
/// 缺真值 / 中性夹具返回 `None` 逐字节回落 C25 链。
/// `cap<=0` 不封顶（预算取 `i64::MAX` 哨兵）；`half_width` 复用
/// 既有 `WaveField.radius_raw`，`trail` / `hitArt` / `dot` /
/// `emitEffect` 等表现派生不承接。
pub fn derive_wave_front(
    code: DefId,
    level: &AbilityLevelDef,
    ability_id: DefId,
    rank: u32,
    caster: u64,
    ox: i64,
    oy: i64,
    tx: i64,
    ty: i64,
    fallback_radius: i64,
    cast_target: u64,
) -> Option<WaveFront> {
    let rule = wave_budget_rule(code)?;
    semantics_by_code(code)?;
    let field = wave_chain_field(Some(level), fallback_radius)?;
    let (dir_x, dir_y, geometry_dist) = wave_front_geometry(ox, oy, tx, ty)?;
    let dist = slot(level, rule.dist_slot).max(0);
    let dist = if dist > 0 { dist } else { geometry_dist };
    let speed = slot(level, rule.speed_slot).max(0);
    if speed == 0 {
        return None;
    }
    let per_body = slot(level, rule.amount_slot).max(0);
    let cap = slot(level, rule.cap_slot);
    let injected_budget = slot(level, rule.budget_slot);
    let budget = wave_allowance(cap).map_or(i64::MAX, |cap| injected_budget.max(0).min(cap));
    if budget == 0 {
        return None;
    }
    Some(WaveFront {
        ox,
        oy,
        dir_x,
        dir_y,
        travelled: 0,
        dist,
        half_width: field.radius_raw.max(0),
        margin: slot(level, rule.margin_slot).max(0),
        speed,
        budget,
        cap,
        per_body,
        hit: BTreeSet::new(),
        code,
        rank,
        ability_id,
        caster_id: caster,
        casting_saved: 0,
        // 有 `wave` 时 `ctx.targetId && !ctx.wave` 不成立 → 无施法限定。
        cast_target: wave_cast_guard(cast_target, true).unwrap_or(0),
    })
}

impl WaveFront {
    /// 单个逻辑帧的波前结算：30 Hz 整数帧推进 + 稳定 `EntityId` 序
    /// `hit` 去重 + 按到达序逐个消费剩余额度。
    ///
    /// `units` 由唯一状态所有者按稳定 `EntityId` 序给出
    /// `(id, x_raw, y_raw, alive)`；返回 `(entity, dealt)` 伤害序列，
    /// 由唯一状态所有者写既有 `UnitState.hp`，本函数不改 HP /
    /// 不触发死亡登记 / 不引独立随机源。`budget` 就地回写等价
    /// `w.budget=ctx.wave.budget`（`:20760`），**不跨波重置**；
    /// `travelled>=dist` 的移除由 `WaveFrontRuntimeState` 消费点执行。
    pub fn consume_frame(&mut self, units: &[(EntityId, i64, i64, bool)]) -> Vec<(EntityId, i64)> {
        self.travelled = wave_front_step(self.travelled, self.dist, self.speed);
        let (cx, cy) = wave_front_center(self);
        let radius = self.half_width.saturating_add(self.margin);
        let (positive_only, non_positive_return) = wave_budget_rule(self.code)
            .map(|rule| (rule.positive_only, rule.non_positive_return))
            .unwrap_or((false, false));
        let mut out = Vec::new();
        for &(id, x, y, alive) in units {
            if !alive || self.hit.contains(&id) {
                continue;
            }
            if !within_wave_sweep(x.saturating_sub(cx), y.saturating_sub(cy), radius) {
                continue;
            }
            self.hit.insert(id);
            let (dealt, remaining) = spend_wave_budget(self.budget, self.cap, self.per_body);
            self.budget = remaining;
            if (positive_only || non_positive_return) && dealt <= 0 {
                continue;
            }
            if dealt > 0 {
                out.push((id, dealt));
            }
        }
        out
    }
}
