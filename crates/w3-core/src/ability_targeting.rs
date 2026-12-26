//! C13：区域 / 多波真值调度、目标允许判据与 `def.code` 静态规则组。
//!
//! 本模块只提供纯函数与编译期静态表：零文件 IO、零新增权威运行态字段、
//! 零新增定义层表，不触碰 `compute_state_hash` / 快照 / `first_difference()`
//! / 恢复四处同步，也不改 `compute_defs_hash` 布局与三版本号（ADR 0002）。
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 的
//! `waveSchedule` / `waveField` / `SPELL_HANDLERS` 与 `src/sim/world.ts` 的
//! `targsAdmit` / `allegianceAdmits` 形状，按 ADR 0001 2026-12-26 复核记录
//! 用 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖。
//!
//! [取舍] 词面到 `TargetWord` 的映射、`d(lvl,0,6)` 的 6 保底、
//! `targs_mask` 碰撞不可按词反查、权威单位无 `is_flying` 字段时的最近判据、
//! 静态表按 C9 先例不进 `compute_defs_hash`、以及「同 base code 多 alias
//! 覆盖需后续按 alias 细分」均如实登记；不冒充 213 个 code 已逐项对齐，
//! 不冒充规则已完整实现或已人工验收。数值真值仍运行时由玩家本机合法
//! 导出表注入，不冻结进编译期默认常量（ADR 0004）。

use crate::ability_conditional::MAX_CHAIN_LENGTH;
use crate::ability_semantics::code_id;
use crate::ability_system::AbilityTargetKind;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::{AbilityDef, AbilityLevelDef, DefId};

/// FNV-1a 64 位折叠参数（与 `w3-content` 的 `targs_mask` 同口径）。
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// 目标格式语义词类别（词面是格式语义词，不是数值真值、不是资产文件）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetWord {
    Air,
    Ground,
    Structure,
    Hero,
    Nonhero,
    Organic,
    Mechanical,
    Ancient,
    Nonancient,
    /// 对应词面 `self`。
    SelfWord,
    Friend,
    Player,
    Allies,
    Enemy,
    Neutral,
    Notself,
}

/// 编译期词面稳定位表：按词面字面量升序，原始词与 SLK 缩写别名并列登记。
///
/// [取舍] 词面到位名的映射属格式语义判断，回到人拍板；`targs_mask` 是 FNV
/// 词哈希折叠、有碰撞且不可按词反查，本表只做「该掩码是否含某词面对应位」
/// 的正向成员测试，不做反向解码，也不保留运行时明文词表。
pub const TARGS_WORD_BITS: &[(&str, TargetWord)] = &[
    ("air", TargetWord::Air),
    ("alli", TargetWord::Allies),
    ("allies", TargetWord::Allies),
    ("ally", TargetWord::Allies),
    ("ancient", TargetWord::Ancient),
    ("enem", TargetWord::Enemy),
    ("enemies", TargetWord::Enemy),
    ("enemy", TargetWord::Enemy),
    ("friend", TargetWord::Friend),
    ("grou", TargetWord::Ground),
    ("ground", TargetWord::Ground),
    ("hero", TargetWord::Hero),
    ("mech", TargetWord::Mechanical),
    ("mechanical", TargetWord::Mechanical),
    ("neut", TargetWord::Neutral),
    ("neutral", TargetWord::Neutral),
    ("nonancient", TargetWord::Nonancient),
    ("nonh", TargetWord::Nonhero),
    ("nonhero", TargetWord::Nonhero),
    ("nots", TargetWord::Notself),
    ("notself", TargetWord::Notself),
    ("orga", TargetWord::Organic),
    ("organic", TargetWord::Organic),
    ("play", TargetWord::Player),
    ("player", TargetWord::Player),
    ("playerunits", TargetWord::Player),
    ("self", TargetWord::SelfWord),
    ("stru", TargetWord::Structure),
    ("structure", TargetWord::Structure),
];

/// 与 `w3-content::definitions.rs::targs_mask` 逐词同口径的编译期折叠位。
///
/// 显式小端无关的整数运算：`hash ^= byte; hash = hash * PRIME`（wrapping），
/// 最后取 `1 << (hash % 64)`；词面常量无空白、无需 `trim`。
pub const fn targs_word_bit(word: &str) -> u64 {
    let mut hash = FNV_OFFSET;
    let bytes = word.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    1u64 << (hash % 64)
}

/// 掩码是否声明了某类格式语义词（别名按同一类别的任一位命中即成立）。
pub fn has_targs_word(mask: u64, word: TargetWord) -> bool {
    TARGS_WORD_BITS
        .iter()
        .any(|(text, kind)| *kind == word && mask & targs_word_bit(text) != 0)
}

/// KIND 目标允许判据（上游 `targsKindError` / `targsAdmit` 形状）。
///
/// 只用既有 `FactionUnitRole` 分类、`is_hero` 与可取得的 `is_flying` 派生值；
/// [取舍] 权威单位结构没有 `flying` / `resistant` / `ancient` 字段，调用方
/// 用定义层攻击类型码派生的飞行分类、`uprootable` 近似的古树分类与
/// `is_building` 近似的无机分类作最近判据，不凭空造权威字段。
/// 无 KIND 位（`mask == 0` 或只含 allegiance 位）时恒放行，中性夹具逐字节回落。
pub fn admits(mask: u64, role: Option<&FactionUnitRole>, is_hero: bool, is_flying: bool) -> bool {
    if mask == 0 {
        return true;
    }
    let building = role.is_some_and(|role| role.is_building);
    let ancient = role.is_some_and(|role| role.uprootable);
    let both_hero =
        has_targs_word(mask, TargetWord::Hero) && has_targs_word(mask, TargetWord::Nonhero);
    if !both_hero && has_targs_word(mask, TargetWord::Nonhero) && is_hero {
        return false;
    }
    if !both_hero && has_targs_word(mask, TargetWord::Hero) && !is_hero {
        return false;
    }
    // `organic` 与 `mechanical` 成对时不限制；无机侧以建筑分类近似。
    if has_targs_word(mask, TargetWord::Organic)
        && !has_targs_word(mask, TargetWord::Mechanical)
        && building
    {
        return false;
    }
    // `structure` 单独出现时是正判，不搭配 `air` / `ground` 的 ALLOW-list。
    if has_targs_word(mask, TargetWord::Structure)
        && !has_targs_word(mask, TargetWord::Ground)
        && !has_targs_word(mask, TargetWord::Air)
        && !building
    {
        return false;
    }
    if has_targs_word(mask, TargetWord::Nonancient)
        && !has_targs_word(mask, TargetWord::Ancient)
        && ancient
    {
        return false;
    }
    // `air` / `ground` / `structure` 三分是 ALLOW-list。
    if has_targs_word(mask, TargetWord::Air)
        || has_targs_word(mask, TargetWord::Ground)
        || has_targs_word(mask, TargetWord::Structure)
    {
        let kind = if building {
            TargetWord::Structure
        } else if is_flying {
            TargetWord::Air
        } else {
            TargetWord::Ground
        };
        if !has_targs_word(mask, kind) {
            return false;
        }
    }
    true
}

/// ALLEGIANCE 目标允许判据（上游 `targetAllowedAfterKind` / `allegianceAdmits`）。
///
/// [取舍] 上游「无 allegiance 词时命中除 caster 外所有」在区域侧由
/// `allegianceAdmits` 单独处理；本项目为守 C12 中性逐字节回落，只在掩码
/// 声明了 allegiance 位时激活过滤，未声明时恒放行（不剔除原本命中的目标）。
pub fn allows(mask: u64, ally: bool, hostile: bool, is_self: bool) -> bool {
    if mask == 0 {
        return true;
    }
    let enemy = has_targs_word(mask, TargetWord::Enemy);
    let friend = has_targs_word(mask, TargetWord::Friend)
        || has_targs_word(mask, TargetWord::Player)
        || has_targs_word(mask, TargetWord::Allies);
    let self_word = has_targs_word(mask, TargetWord::SelfWord);
    let neutral = has_targs_word(mask, TargetWord::Neutral);
    let notself = has_targs_word(mask, TargetWord::Notself);
    if !(enemy || friend || self_word || neutral || notself) {
        return true;
    }
    if is_self {
        return self_word || friend;
    }
    if notself {
        return true;
    }
    if hostile {
        return enemy;
    }
    // [取舍] 权威单位结构无「中立被动」分类，声明 `neutral` 位时对非敌对
    // 目标放行；上游按 `target.neutralPassive` 收窄，本项目不新造字段。
    if neutral {
        return true;
    }
    // `player` 单独出现限本家单位；本判据把同 owner 视为 `ally`。
    if has_targs_word(mask, TargetWord::Player)
        && !has_targs_word(mask, TargetWord::Friend)
        && !has_targs_word(mask, TargetWord::Allies)
        && !ally
    {
        return false;
    }
    friend
}

/// 两消费点共用的单一组合判据：KIND 与 ALLEGIANCE 同时满足才放行。
pub fn target_admitted(
    mask: u64,
    role: Option<&FactionUnitRole>,
    is_hero: bool,
    is_flying: bool,
    ally: bool,
    hostile: bool,
    is_self: bool,
) -> bool {
    admits(mask, role, is_hero, is_flying) && allows(mask, ally, hostile, is_self)
}

/// 取已学等级真值（与 C10 `level_at` 同口径：未学回落首级、越界钳到末级）。
pub fn learned_level_at(def: &AbilityDef, learned: u32) -> Option<&AbilityLevelDef> {
    let last = def.levels.len().saturating_sub(1);
    def.levels
        .get((learned.saturating_sub(1) as usize).min(last))
}

/// 上游 `waveSchedule(lvl) = { waves: d(lvl,0,6), interval: max(0, lvl.castTime) }`。
///
/// [取舍] 上游 `d(lvl,0,6)` 在缺值 / NaN 时保底 6；本项目 `data[0]` 是 i64
/// 真值，保底只在 `data[0] == 0`（缺列 / 未注入）时启用，其余显式值原样取用。
/// 间隔取 `cast_frames.max(1)`：本项目已是 30 Hz 整数帧、`max(1)` 保底属 [取舍]，
/// 不引秒制 / `f64` / 独立随机源。波数钳到既有引擎预算 `MAX_CHAIN_LENGTH`。
pub fn wave_schedule(level: &AbilityLevelDef) -> (usize, u32) {
    let raw = if level.data[0] == 0 { 6 } else { level.data[0] };
    let waves = raw.clamp(0, MAX_CHAIN_LENGTH as i64) as usize;
    (waves, level.cast_frames.max(1))
}

/// 等级区域真值合成：`area_raw > 0` 优先，其次 `range_raw > 0`，否则 `fallback`。
pub fn area_radius_raw(level: Option<&AbilityLevelDef>, fallback: i64) -> i64 {
    let mut radius = fallback.max(0);
    if let Some(level) = level {
        if level.area_raw > 0 {
            radius = level.area_raw;
        } else if level.range_raw > 0 {
            radius = level.range_raw;
        }
    }
    radius.max(0)
}

/// 只有等级显式声明区域 / 射程真值时返回该值（无真值返回 `None`）。
pub fn declared_area_raw(level: Option<&AbilityLevelDef>) -> Option<i64> {
    level.and_then(|level| {
        if level.area_raw > 0 {
            Some(level.area_raw)
        } else if level.range_raw > 0 {
            Some(level.range_raw)
        } else {
            None
        }
    })
}

/// 点目标半径与等级区域真值的合成（Zone / AreaDamage 共用）。
///
/// 点目标自带半径优先；`area_raw` / `range_raw` 只在点目标未给半径且等级
/// 显式声明真值时生效，否则逐字节回落既有 `radius_raw(fallback)`（C12 链）。
pub fn zone_radius_raw(
    target: AbilityTargetKind,
    level: Option<&AbilityLevelDef>,
    fallback: i64,
) -> i64 {
    match target {
        AbilityTargetKind::Area { radius_raw, .. } if radius_raw > 0 => radius_raw.max(0),
        _ => declared_area_raw(level).unwrap_or(target.radius_raw(fallback).max(0)),
    }
}

/// 无共享 handler 绑定（编译期常量，不是 WC3 数值真值）。
pub const SHARED_HANDLER_NONE: u8 = 0;
/// `AHtb` / `ACtb` 共享的风暴之锤 handler 组。
pub const SHARED_HANDLER_STORM_BOLT: u8 = 1;
/// `AHtc` / `ACtc` 共享的雷霆一击 handler 组。
pub const SHARED_HANDLER_THUNDER_CLAP: u8 = 2;
/// `AUfu` / `AUfa` 共享的霜冻护甲 handler 组。
pub const SHARED_HANDLER_FROST_ARMOR: u8 = 3;

/// 「区域 / 波次 / 目标允许」三类规则标志（按 `code_id` 稳定序的编译期静态表）。
///
/// 复用 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` / `CONDITIONAL_RULES` 的
/// 真值可表达部分，只承接 `WAVE_FIELDS={AHbz,ANrf}`、`SPELL_HANDLERS` 共享
/// 绑定与 `def.code` 二次分派形状。静态表按 C9 先例不进 `compute_defs_hash`
/// / 状态哈希 / 快照，登记为已知限制；[取舍] 同 base code 多 alias 覆盖需
/// 后续按 alias 细分，本表不冒充 213 个 code 逐项对齐。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AreaWaveRule {
    pub code: DefId,
    /// 上游 `waveField` 多波区域字段。
    pub wave_field: bool,
    /// 可由 `area_raw` / `range_raw` 真值激活的区域半径。
    pub area: bool,
    /// 可由 `targs_mask` 真值激活的目标允许判据。
    pub targeting: bool,
    /// 共享 handler 组编号（0 表示无共享绑定）。
    pub shared_handler_group: u8,
}

/// 静态规则组（按 code 字面量稳定序，与既有静态表同一口径）。
pub const AREA_WAVE_RULES: &[AreaWaveRule] = &[
    AreaWaveRule {
        code: code_id("ACtb"),
        wave_field: false,
        area: true,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_STORM_BOLT,
    },
    AreaWaveRule {
        code: code_id("ACtc"),
        wave_field: false,
        area: true,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_THUNDER_CLAP,
    },
    AreaWaveRule {
        code: code_id("AHbz"),
        wave_field: true,
        area: true,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_NONE,
    },
    AreaWaveRule {
        code: code_id("AHtb"),
        wave_field: false,
        area: false,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_STORM_BOLT,
    },
    AreaWaveRule {
        code: code_id("AHtc"),
        wave_field: false,
        area: true,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_THUNDER_CLAP,
    },
    AreaWaveRule {
        code: code_id("ANrf"),
        wave_field: true,
        area: true,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_NONE,
    },
    AreaWaveRule {
        code: code_id("AUcb"),
        wave_field: false,
        area: false,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_NONE,
    },
    AreaWaveRule {
        code: code_id("AUfa"),
        wave_field: false,
        area: false,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_FROST_ARMOR,
    },
    AreaWaveRule {
        code: code_id("AUfu"),
        wave_field: false,
        area: false,
        targeting: true,
        shared_handler_group: SHARED_HANDLER_FROST_ARMOR,
    },
];

/// 按语义码查静态规则组（线性查表，表长固定、无运行时 IO）。
pub fn area_wave_rule(code: DefId) -> Option<&'static AreaWaveRule> {
    AREA_WAVE_RULES.iter().find(|rule| rule.code == code)
}

/// 由既有静态表派生的规则组形状（只登记可表达的真值规模，不新增定义层表）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RuleTruthShape {
    pub code: DefId,
    pub wave_field: bool,
    pub shared_handler_group: u8,
    /// C9 `ABILITY_SEMANTICS` 的效果原语数（未登记为 0）。
    pub semantics_kinds: usize,
    /// C11 `CODE_ACTION_SLOTS` 的动作 × 槽位数（未登记为 0）。
    pub action_slots: usize,
    /// C10 `CONDITIONAL_RULES` 声明的槽位数（未登记为 0）。
    pub conditional_slots: usize,
}

/// 按 `code_id` 稳定序复用 C9 / C11 / C10 静态表的真值可表达部分。
///
/// 命中规则组时只读查表、不进 `compute_defs_hash` / 状态哈希 / 快照；
/// 未命中返回 `None`，由调用方逐字节回落 C12 链。
pub fn rule_truth_shape(code: DefId) -> Option<RuleTruthShape> {
    let rule = area_wave_rule(code)?;
    Some(RuleTruthShape {
        code,
        wave_field: rule.wave_field,
        shared_handler_group: rule.shared_handler_group,
        semantics_kinds: crate::ability_semantics::semantics_by_code(code)
            .map_or(0, |semantic| semantic.kinds.len()),
        action_slots: crate::ability_code_semantics::action_slots_by_code(code)
            .map_or(0, |entry| entry.actions.len()),
        conditional_slots: crate::ability_conditional::conditional_rule(code)
            .map_or(0, |rule| rule.slots().len()),
    })
}

/// 规则组只在定义层真值可用时激活；缺表 / 无等级真值 / 无真值字段时
/// 不激活，由 D1 / D2 的既有定义层真值消费点逐字节回落 C12 链。
pub fn rule_active(rule: &AreaWaveRule, level: Option<&AbilityLevelDef>) -> bool {
    let Some(level) = level else {
        return false;
    };
    (rule.area && declared_area_raw(Some(level)).is_some())
        || (rule.targeting && level.targs_mask != 0)
        || (rule.wave_field && (level.data[0] != 0 || level.cast_frames != 0))
}
