//! C13 / C14：区域 / 多波真值调度、目标允许判据与 `def.code` 静态规则组。
//!
//! 本模块只提供纯函数与编译期静态表：零文件 IO、零新增权威运行态字段、
//! 零新增定义层表，不触碰 `compute_state_hash` / 快照 / `first_difference()`
//! / 恢复四处同步，也不改 `compute_defs_hash` 布局与三版本号（ADR 0002）。
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 的
//! `waveSchedule` / `waveField` / `SPELL_HANDLERS`、`src/sim/targeting.ts` 的
//! `targsKindError` 与 `src/sim/world.ts` 的 `targetAllowedAfterKind` /
//! `allegianceAdmits` 形状，按 ADR 0001 2026-12-26 复核记录用 Rust 重写
//! 等价逻辑、不复制 TypeScript 源文件、不引入依赖。
//!
//! C14 起词面位表与 `w3-content::TARGS_CANON_WORDS` 同表同序（29 个规范词、
//! 索引即稳定位 `1u64 << index`、零 FNV、无跨类别碰撞、可按位反查），由
//! 专项回归逐词比对一致；两侧词表各自定义为编译期常量，`w3-core` 不反向
//! 依赖上层（ADR 0002）。
//!
//! [取舍] 词面到 `TargetWord` 的映射、`d(lvl,0,6)` 的 6 保底、权威单位无
//! `is_flying` / `resistant` / `ancient` / `sapper` / `neutralPassive` 字段时
//! 的最近判据（`is_flying` 由攻击类型码派生、`ancient` 由 `uprootable` 近似、
//! `resistant` 并入 `is_hero`、`sapper` 与中立被动无对应分类故不新造字段）、
//! 稳定词表 / 别名表按 C9 先例不进 `compute_defs_hash`、C16 / D1 已把
//! 「同 base code 多 alias 覆盖」按 alias 派生键细分（本模块只承接共享
//! handler 组形状）、以及 `defs_hash` / golden hash 按新实现两次实跑复核
//! （固定脚本为中性夹具时可能同值）均如实登记；不冒充 213 个 code 已逐项
//! 对齐，不冒充规则已完整实现或已人工验收。数值真值仍运行时由玩家本机
//! 合法导出表注入，不冻结进编译期默认常量（ADR 0004）。

use crate::ability_conditional::MAX_CHAIN_LENGTH;
use crate::ability_semantics::code_id;
use crate::ability_system::AbilityTargetKind;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::{AbilityDef, AbilityLevelDef, DefId};

/// 目标格式语义词类别（词面是格式语义词，不是数值真值、不是资产文件）。
///
/// C14：29 个变体与 29 个规范词一一对应，声明顺序与 [`TARGS_WORD_BITS`]
/// 的字母序稳定位同序；`SelfWord` 避开 Rust 关键字 `self`。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TargetWord {
    Air,
    Alive,
    Allies,
    Ancient,
    Bridge,
    Dead,
    Debris,
    Enemy,
    Friend,
    Ground,
    Hero,
    Invu,
    Item,
    Mechanical,
    Neutral,
    Nonancient,
    Nonhero,
    Nonsapper,
    Notself,
    Organic,
    Player,
    Sapper,
    /// 对应词面 `self`。
    SelfWord,
    Structure,
    Terrain,
    Tree,
    Vuln,
    Wall,
    Ward,
}

/// 编译期规范词位表：与 `w3-content::TARGS_CANON_WORDS` 同表同序（29 词、
/// 按字母序稳定序），索引即稳定位 `1u64 << index`，无碰撞、可按位反查。
///
/// [取舍] 词面到位名的映射属格式语义判断，回到人拍板；两侧词表各自定义为
/// 编译期静态常量、`w3-core` 不依赖 `w3-content`（ADR 0002），同表同序由
/// 专项回归逐词比对。别名 key 与运行时明文词表不占位、不保留；静态表按
/// C9 先例不进 `compute_defs_hash`，登记为已知限制。
pub const TARGS_WORD_BITS: &[(&str, TargetWord)] = &[
    ("air", TargetWord::Air),
    ("alive", TargetWord::Alive),
    ("allies", TargetWord::Allies),
    ("ancient", TargetWord::Ancient),
    ("bridge", TargetWord::Bridge),
    ("dead", TargetWord::Dead),
    ("debris", TargetWord::Debris),
    ("enemy", TargetWord::Enemy),
    ("friend", TargetWord::Friend),
    ("ground", TargetWord::Ground),
    ("hero", TargetWord::Hero),
    ("invu", TargetWord::Invu),
    ("item", TargetWord::Item),
    ("mechanical", TargetWord::Mechanical),
    ("neutral", TargetWord::Neutral),
    ("nonancient", TargetWord::Nonancient),
    ("nonhero", TargetWord::Nonhero),
    ("nonsapper", TargetWord::Nonsapper),
    ("notself", TargetWord::Notself),
    ("organic", TargetWord::Organic),
    ("player", TargetWord::Player),
    ("sapper", TargetWord::Sapper),
    ("self", TargetWord::SelfWord),
    ("structure", TargetWord::Structure),
    ("terrain", TargetWord::Terrain),
    ("tree", TargetWord::Tree),
    ("vuln", TargetWord::Vuln),
    ("wall", TargetWord::Wall),
    ("ward", TargetWord::Ward),
];

/// 查编译期规范词位表返回稳定位 `1u64 << index`；未知词面返回 0。
///
/// 纯整数查表、零 FNV、零 IO，`const fn` 只做字节逐项比较、不保留运行时
/// 明文词表反查。别名归一与 lowercase 由 `w3-content` 的单一折叠点完成，
/// 内核只消费已折叠的 `targs_mask`（ADR 0002 / ADR 0004）。
pub const fn targs_word_bit(word: &str) -> u64 {
    let bytes = word.as_bytes();
    let mut index = 0;
    while index < TARGS_WORD_BITS.len() {
        let candidate = TARGS_WORD_BITS[index].0.as_bytes();
        if bytes.len() == candidate.len() {
            let mut same = true;
            let mut at = 0;
            while at < bytes.len() {
                if bytes[at] != candidate[at] {
                    same = false;
                    break;
                }
                at += 1;
            }
            if same {
                return 1u64 << index;
            }
        }
        index += 1;
    }
    0
}

/// 掩码是否声明了该规范词的唯一稳定位（逐词成员测试，无类别模糊命中）。
pub fn has_targs_word(mask: u64, word: TargetWord) -> bool {
    TARGS_WORD_BITS
        .iter()
        .enumerate()
        .any(|(index, (_, kind))| *kind == word && mask & (1u64 << index) != 0)
}

/// KIND 目标允许判据（上游 `targsKindError` 的成对词 / 排除词 / ALLOW-list 形状）。
///
/// 只用既有 `FactionUnitRole` 分类、`is_hero` 与可取得的 `is_flying` 派生值；
/// [取舍] 权威单位结构没有 `flying` / `resistant` / `ancient` / `sapper` 字段：
/// 调用方用定义层攻击类型码派生的飞行分类、`uprootable` 近似的古树分类与
/// `is_building` 近似的无机分类作最近判据，`resistant` 并入 `is_hero`，
/// `sapper` 无对应分类故不排除现有实体、不凭空造权威字段。
/// 无 KIND 位（`mask == 0` 或只含 allegiance 位）时恒放行，中性夹具逐字节回落。
pub fn admits(mask: u64, role: Option<&FactionUnitRole>, is_hero: bool, is_flying: bool) -> bool {
    if mask == 0 {
        return true;
    }
    let building = role.is_some_and(|role| role.is_building);
    let ancient = role.is_some_and(|role| role.uprootable);
    // [取舍] 无 `resistant` 字段，英雄侧最近判据即 `is_hero`；无 `sapper`
    // 字段，排除词 `nonsapper` 找不到对应实体、只保留成对词抵消结构。
    let hero_like = is_hero;
    let sapper_like = false;
    let hero = has_targs_word(mask, TargetWord::Hero);
    let nonhero = has_targs_word(mask, TargetWord::Nonhero);
    let both_hero = hero && nonhero;
    if !both_hero && nonhero && hero_like {
        return false;
    }
    if !both_hero && hero && !hero_like {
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
    // `nonancient` / `nonsapper` 是排除词：对应正词出现时该问题不限制。
    if has_targs_word(mask, TargetWord::Nonancient)
        && !has_targs_word(mask, TargetWord::Ancient)
        && ancient
    {
        return false;
    }
    if has_targs_word(mask, TargetWord::Nonsapper)
        && !has_targs_word(mask, TargetWord::Sapper)
        && sapper_like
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
/// `friend = friend | player | allies`；无 allegiance 词时恒放行（守 C12 中性
/// 逐字节回落，不剔除原本命中的目标）。[取舍] 上游「无 allegiance 词时命中
/// 除 caster 外所有」在区域侧由 `allegianceAdmits` 单独处理，本项目只在掩码
/// 声明了 allegiance 位时激活过滤；权威单位无「中立被动」分类，声明
/// `neutral` 位时对非敌对目标放行，不新造字段。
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
    // caster 特判：`self` 或 `friend` / `player` 才命中 caster，`allies` 单独
    // 只覆盖友方玩家（上游 `allegianceAdmits` 的 `named` 口径）。
    if is_self {
        return self_word
            || has_targs_word(mask, TargetWord::Friend)
            || has_targs_word(mask, TargetWord::Player);
    }
    if notself {
        return true;
    }
    if hostile {
        return enemy;
    }
    if neutral {
        return true;
    }
    // `player` 单独出现限本家单位；本项目 `ally` 即同 owner、`hostile` 为
    // 其否定，敌对分支已先行返回，此处保留上游 `Targetowned` 的同 owner 口径。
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
/// / 状态哈希 / 快照，登记为已知限制；同 base code 多 alias 覆盖已由
/// C16 / D1 按 alias 派生键细分，本表只承接共享 handler 组形状、不冒充
/// 213 个 code 逐项对齐。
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

/// C16 / D2：共享 handler 组 → 行为组合形状（编译期静态表，按 `code_id` 稳定序）。
///
/// 只承接 `SPELL_HANDLERS` 共享绑定与 `ALIAS_TARGETS` / `LATER_CODE_TWINS`
/// 「按 alias 决定 aim」的**形状**：一行对应 `AREA_WAVE_RULES` 中一个
/// 共享组语义码，全部由 `code_id` 派生、按数值升序登记；`aim_from_targs`
/// / `aim_from_area` / `wave_field` 只标记既有定义层真值可表达的结构，
/// `group_size` 是同组按稳定序聚合的规模，MUST NOT 携带 alias 明文词表 /
/// 数值真值 / 语义取值（ADR 0001 / ADR 0004）。静态表按 C9 先例不进
/// `compute_defs_hash` / 状态哈希 / 快照，登记为已知限制。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SharedHandlerShape {
    pub code: DefId,
    /// 共享 handler 组编号（恒非 0）。
    pub group: u8,
    /// 同组按 `code_id` 稳定序的语义码个数。
    pub group_size: usize,
    /// aim 可由 `targs_mask` 真值表达（按 alias 决定的形状）。
    pub aim_from_targs: bool,
    /// 区域 aim 可由 `area_raw` / `range_raw` 真值表达。
    pub aim_from_area: bool,
    /// 可由 `waveField` 真值激活的多波区域形状。
    pub wave_field: bool,
}

/// 共享 handler 组形状表（按 `code_id` 数值升序，与 `AREA_WAVE_RULES` 同源）。
///
/// 三组共享绑定各两个语义码；表内不出现任何 alias 明文词表真值，
/// 只登记结构规模与真值可表达标志。按 C9 先例不进内容身份。
pub const SHARED_HANDLER_SHAPES: &[SharedHandlerShape] = &[
    SharedHandlerShape {
        code: code_id("ACtb"),
        group: SHARED_HANDLER_STORM_BOLT,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: true,
        wave_field: false,
    },
    SharedHandlerShape {
        code: code_id("ACtc"),
        group: SHARED_HANDLER_THUNDER_CLAP,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: true,
        wave_field: false,
    },
    SharedHandlerShape {
        code: code_id("AUfu"),
        group: SHARED_HANDLER_FROST_ARMOR,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: false,
        wave_field: false,
    },
    SharedHandlerShape {
        code: code_id("AHtc"),
        group: SHARED_HANDLER_THUNDER_CLAP,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: true,
        wave_field: false,
    },
    SharedHandlerShape {
        code: code_id("AHtb"),
        group: SHARED_HANDLER_STORM_BOLT,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: false,
        wave_field: false,
    },
    SharedHandlerShape {
        code: code_id("AUfa"),
        group: SHARED_HANDLER_FROST_ARMOR,
        group_size: 2,
        aim_from_targs: true,
        aim_from_area: false,
        wave_field: false,
    },
];

/// 按语义码查共享 handler 组形状（线性查表，表长固定、无运行时 IO）。
pub fn shared_handler_shape(code: DefId) -> Option<&'static SharedHandlerShape> {
    SHARED_HANDLER_SHAPES
        .iter()
        .find(|shape| shape.code == code)
}

/// 共享 handler 组形状与既有规则真值形状的组合（只读派生、不新增定义层表）。
pub fn shared_rule_shape(code: DefId) -> Option<(SharedHandlerShape, RuleTruthShape)> {
    Some((*shared_handler_shape(code)?, rule_truth_shape(code)?))
}

/// 只在既有定义层真值可用时激活；缺表 / 无等级真值 / 无真值字段时
/// 返回 false，由既有定义层真值消费点逐字节回落 C15 链。
///
/// 门控口径与 [`rule_active`] 同源，纯整数比较、不触碰权威运行态。
pub fn shared_handler_shape_active(
    shape: &SharedHandlerShape,
    level: Option<&AbilityLevelDef>,
) -> bool {
    let Some(level) = level else {
        return false;
    };
    (shape.aim_from_area && declared_area_raw(Some(level)).is_some())
        || (shape.aim_from_targs && level.targs_mask != 0)
        || (shape.wave_field && (level.data[0] != 0 || level.cast_frames != 0))
}
