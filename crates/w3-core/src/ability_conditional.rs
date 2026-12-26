//! C10：逐 code 条件逻辑（半额 / 极性反转 / 多波 / 弹射衰减）。
//!
//! 规则表按 `code_id` 稳定序登记，是引擎自研逻辑代码（四字符分派键 +
//! 槽位索引），不复制 `openwar3` TypeScript 源文件；数值一律运行时由玩家
//! 本机合法导出表注入（ADR 0001 2026-12-26 复核记录 / ADR 0004）。
//! 只有当 `FrozenDefinitions::ability_meta_slots`（`useSpecific` 派生的
//! 定义层表）声明该 code 的全部所需槽位时规则才激活，缺表 / 合成夹具
//! 逐字节回落 C9 语义效果链。结算全部为 `i64` / `SimFixed` Q47.16 整数
//! 运算，不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

use crate::ability_semantics::{code_id, semantic_effects, semantics_by_code};
use crate::entity::EntityId;
use crate::fixed::{SCALE, SimFixed};
use crate::gameplay::{
    ABILITY_BEHAVIOR_BITS, AbilityLevelDef, DefId, EffectDef, EffectKind, FrozenDefinitions,
    WorldGameplayState,
};

/// 波次 / 弹射的效果链长度上限（引擎预算，不是 WC3 数值真值）。
pub const MAX_CHAIN_LENGTH: usize = 16;

/// 目标侧极性：由既有权威单位的 owner 与定义层 `FactionUnitRole.is_undead` 派生。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CastPolarity {
    pub ally: bool,
    pub hostile: bool,
    pub undead: bool,
}

/// 逐 code 条件规则（只登记槽位索引，不登记数值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConditionalRule {
    /// 极性半额 / 反转：`heals_undead` 表示友方亡灵侧治疗。
    Polarity { heals_undead: bool },
    /// 多波：波数 `DataA`、每波伤害 `DataB`、间隔 `Cast`。
    Wave,
    /// 弹射衰减：基础值 `DataA`、目标数 `DataB`、衰减 `DataC`（Q47.16 raw）。
    Chain { heal: bool },
}

impl ConditionalRule {
    /// 该规则声明的全部 Data 槽位（0–8 对应 `DataA..DataI`）。
    pub const fn slots(&self) -> &'static [u8] {
        match self {
            Self::Polarity { .. } => &[0],
            Self::Wave => &[0, 1],
            Self::Chain { .. } => &[0, 1, 2],
        }
    }

    /// 定义层门控：MetaData 必须声明该 code 的全部所需槽位。
    fn active(&self, defs: &FrozenDefinitions, code: DefId) -> bool {
        self.slots()
            .iter()
            .all(|&slot| defs.has_meta_slot(code, slot))
    }
}

/// 条件规则表（按 code 字面量稳定排序）。
pub const CONDITIONAL_RULES: &[(DefId, ConditionalRule)] = &[
    (code_id("AHbz"), ConditionalRule::Wave),
    (
        code_id("AHhb"),
        ConditionalRule::Polarity {
            heals_undead: false,
        },
    ),
    (code_id("ANrf"), ConditionalRule::Wave),
    (code_id("AOcl"), ConditionalRule::Chain { heal: false }),
    (code_id("AOhw"), ConditionalRule::Chain { heal: true }),
    (
        code_id("AUdc"),
        ConditionalRule::Polarity { heals_undead: true },
    ),
];

/// 按语义码查条件规则（线性查表，表长固定、无运行时 IO）。
pub fn conditional_rule(code: DefId) -> Option<&'static ConditionalRule> {
    CONDITIONAL_RULES
        .iter()
        .find(|(key, _)| *key == code)
        .map(|(_, rule)| rule)
}

/// 按已学等级换算索引并钳到 `def.levels` 范围（与 `semantic_effects` 同口径）。
fn level_at(def: &crate::gameplay::AbilityDef, level_index: usize) -> Option<AbilityLevelDef> {
    let last = def.levels.len().saturating_sub(1);
    def.levels.get(level_index.min(last)).copied()
}

/// 半额：整数除法向零截断（Q47.16 无关，amount 为整数 Data 值）。
fn half(amount: i64) -> i64 {
    amount / 2
}

/// 定点乘幂衰减：第 `i` 跳金额为 `base * (1 - decay)^i`。
fn decay_amount(base: i64, decay_raw: i64, hop: usize) -> i64 {
    let factor_raw = (SCALE - decay_raw).clamp(0, SCALE);
    let factor = SimFixed::from_raw(factor_raw);
    let mut scale = SimFixed::ONE;
    for _ in 0..hop {
        scale = scale.checked_mul(factor).unwrap_or(SimFixed::ZERO);
    }
    SimFixed::from_int(base)
        .unwrap_or(SimFixed::ZERO)
        .checked_mul(scale)
        .unwrap_or(SimFixed::ZERO)
        .floor_to_i64()
}

/// 按规则构造条件效果段（纯函数，不触碰权威运行态）。
fn rule_effects(
    rule: &ConditionalRule,
    level: AbilityLevelDef,
    polarity: CastPolarity,
) -> Vec<EffectDef> {
    let mut out = Vec::new();
    match *rule {
        ConditionalRule::Polarity { heals_undead } => {
            let amount = level.data[0];
            let heal = polarity.ally && (polarity.undead == heals_undead);
            let damage = polarity.hostile && (polarity.undead != heals_undead);
            if heal {
                out.push(EffectDef {
                    kind: EffectKind::Heal,
                    amount,
                    duration_frames: level.duration_frames,
                });
            } else if damage {
                out.push(EffectDef {
                    kind: EffectKind::Damage,
                    amount: half(amount),
                    duration_frames: level.duration_frames,
                });
            }
        }
        ConditionalRule::Wave => {
            // C15：与 D2 结算点同源的 `WaveField` 真值派生；波数 / 间隔沿用
            // `wave_schedule()`（`d(lvl,0,6)` 保底只在 data[0] == 0 时启用、
            // `cast_frames.max(1)` 保底均属 [取舍]），每波伤害即 `data[1]`，
            // 与 C13/C14 链逐字节一致、核对后无差异（D1 2.2）。
            let field = crate::ability_wave_field::wave_field(&level, 0);
            for _ in 0..field.waves {
                out.push(EffectDef {
                    kind: EffectKind::Wave,
                    amount: field.damage_per_wave,
                    duration_frames: field.interval_frames,
                });
            }
        }
        ConditionalRule::Chain { heal } => {
            let count = level.data[1].clamp(0, MAX_CHAIN_LENGTH as i64) as usize;
            let base = level.data[0];
            let decay = level.data_fixed[2];
            for hop in 0..count {
                out.push(EffectDef {
                    kind: if hop == 0 {
                        if heal {
                            EffectKind::Heal
                        } else {
                            EffectKind::Damage
                        }
                    } else {
                        EffectKind::ChainBounce
                    },
                    amount: decay_amount(base, decay, hop),
                    duration_frames: level.duration_frames,
                });
            }
        }
    }
    out
}

/// C16 / D1：行为组合掩码的单一查表口径（alias 键优先、code 键回落）。
///
/// `ability` 是 `AbilityDef` 主键（与 `w3-app::definition_id(alias)` 同
/// 口径的 alias 派生键），`semantic_code` 是 `definition_id("code:<code>")`
/// 回落键。两处查表共用本 helper，MUST NOT 出现第二套判定口径；空表 /
/// 缺表返回 `None`，消费点不追加原语、逐字节回落 C15 链（ADR 0002 /
/// ADR 0004）。纯 `BTreeMap` 按 `DefId` 稳定序查表，无 IO / 无随机源。
pub fn behavior_mask(
    defs: &FrozenDefinitions,
    ability: DefId,
    semantic_code: DefId,
) -> Option<u64> {
    if let Some(&mask) = defs.ability_behaviors().get(&ability) {
        return Some(mask);
    }
    if semantic_code == 0 {
        return None;
    }
    defs.ability_behaviors().get(&semantic_code).copied()
}

/// 技能效果链基础构造（C9/C10 单一出口，从 `gameplay.rs` 外置以守单文件代码预算）。
///
/// `include_semantics` 决定是否追加 C9 语义段；条件效果链用 `false`
/// 取不含语义段的基础链，避免按「语义段在链尾」的位置假设做截断
/// （`def.behavior != 0` 时 `resolve_effects()` 会在语义段之后继续追加）。
pub fn resolve_effects_with_semantics(
    defs: &FrozenDefinitions,
    world: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
    include_semantics: bool,
) -> Vec<EffectDef> {
    let Some(def) = defs.abilities().get(&ability) else {
        return Vec::new();
    };
    let mut effects = def.effects.clone();
    // C3 / C16 D1：经 [`behavior_mask`] 单一 helper 先按 alias 键查、未命中
    // 按语义码回落键查，命中后按 `ABILITY_BEHAVIOR_BITS` 稳定位序追加原语。
    // 注册表为定义层内容、空表 / 缺表不追加，既有行为逐字节回落 C15 链。
    if let Some(mask) = behavior_mask(defs, ability, def.semantic_code) {
        for (bit, kind) in ABILITY_BEHAVIOR_BITS {
            if mask & bit != 0 {
                effects.push(EffectDef {
                    kind,
                    amount: 0,
                    duration_frames: 0,
                });
            }
        }
    }
    // 用户 2026-12-26 拍板：按 `openwar3` 语义注册表用 Rust 重写，
    // 消费 C1 注入的多等级真值，让效果链携带真实数值与语义槽位。
    // 已学等级换算索引并钳到 `def.levels` 范围；未学 / 无 caster 回落首级。
    let level_index = world
        .abilities
        .ability_levels
        .get(&(caster, ability))
        .map_or(0, |level| level.saturating_sub(1) as usize);
    if include_semantics {
        effects.extend(semantic_effects(def, level_index));
    }
    if def.behavior != 0 {
        // P11：先在单一行为目录查表追加原语，再保留既有注册行为的扩展效果。
        if let Some(entry) = defs.ability_system().behaviors.entry_by_id(def.behavior) {
            effects.push(EffectDef {
                kind: entry.effect_kind,
                amount: i64::from(def.behavior),
                duration_frames: def.cooldown_frames,
            });
        }
        if let Some(spec) = world.behaviors.get(&def.behavior) {
            effects.push(spec.extra_effect);
        }
    }
    // C18 D2：按 `def.semantic_code` 查逐 code `SpellApi` 原语规则组，
    // 只经 `spellapi_effects()` 单一出口追加既有 `EffectDef`；缺表 /
    // 未登记 code / 合成 fixture 返回空、逐字节回落 C17 链。
    // `ABILITY_BEHAVIOR_BITS` 稳定位序与 C10 六条精确规则优先不变、
    // 无 `.or_else` 绕过；静态表按 C9 先例不进 `compute_defs_hash`，
    // 登记为已知限制。不改既有消费点签名、不新增权威运行态字段。
    if let Some(level) = level_at(def, level_index) {
        effects.extend(crate::ability_spellapi_rules::spellapi_effects(
            def.semantic_code,
            level,
        ));
    }
    effects
}

/// 技能三层扩展：模板流程 + 效果组合 + 按行为 ID 注册。
///
/// 返回本次施法要执行的效果链；行为由 ID 与显式数据决定，不含闭包。
pub fn resolve_effects(
    defs: &FrozenDefinitions,
    world: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
) -> Vec<EffectDef> {
    resolve_effects_with_semantics(defs, world, ability, caster, true)
}

/// C17 D3 / C18 D1：槽位金额单一派生源（**DataB 优先 [取舍]**）。
///
/// 槽位声明只决定动作类型与段数；运行态链（declared 门控激活）的
/// `EffectKind::Wave` 金额 MUST 与 `wave_field()` 的 `damage_per_wave`
/// （DataB / `data[1]`）同源，不得让 `CODE_ACTION_SLOTS` 的
/// `ActionSlot.slot` 与 `wave_field()` 两处各读不同槽位造成静默分叉。
/// [取舍] **declared 门控回落**：`wave_chain_field()` 的 declared 门控
/// （`data[0]` / `data[1]` / `cast_frames` 任一非 0）未激活时属定义层
/// 夹具 / 缺列，金额逐字节回落 C16 的 `level.data[slot.min(8)]` 口径，
/// 令 `data[2]≠0` 且前三者为 0 的定义层夹具 Wave 段金额不再静默变 0；
/// 激活时仍取 C17 DataB 优先单一金额源，不新增第二套口径。定义层 /
/// 运行态边界只经 `wave_chain_field()` 单一出口判定，与 C17 波次预算
/// 同源（SRP / CARP）。`chainFrom` 的 DataC（`data[2]`）是另一 code
/// 的链式衰减语义，MUST NOT 与运行态 Wave 类混用（上游
/// `spells.ts:1150-1172` 与 `:1067-1097` 的 `waveField` 不同 code）。
/// 数值真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）。
fn wave_slot_amount(kind: EffectKind, level: AbilityLevelDef, slot: u8) -> i64 {
    if kind == EffectKind::Wave {
        if let Some(field) = crate::ability_wave_field::wave_chain_field(Some(&level), 0) {
            return field.damage_per_wave;
        }
        return level.data[slot.min(8) as usize];
    }
    level.data[slot.min(8) as usize]
}

/// C11/C12：按 `useSpecific` 派生的定义层槽位声明构造效果段。
///
/// 声明集合由 `defs.ability_meta_slots()` 的稳定键序给出，逐槽 `kind` 优先取
/// C11 静态表 `ActionSlot.kind`，无静态配对时按 C9 `ABILITY_SEMANTICS.kinds`
/// 顺序分配（缺失回落 `BuffStat`）；金额经 `wave_slot_amount()` 取
/// `level.data[slot]` 真值（C18 D1：Wave 类只在 declared 门控激活时
/// 改由 DataB 单一同源，未激活逐字节回落槽位口径），
/// MUST NOT 全链共用一个 `value_slot`。声明为空 / 未登记 code 返回 `None`。
fn code_slot_effects(
    defs: &FrozenDefinitions,
    code: DefId,
    level: AbilityLevelDef,
) -> Option<Vec<EffectDef>> {
    let declared: Vec<u8> = defs
        .ability_meta_slots()
        .keys()
        .filter(|(entry_code, _)| *entry_code == code)
        .map(|(_, slot)| *slot)
        .collect();
    if declared.is_empty() {
        return None;
    }
    let static_entry = crate::ability_code_semantics::action_slots_by_code(code);
    // 未登记 code（不在 C9 的 213 真 code 白名单）MUST 返回 `None`，
    // 由 `conditional_effects()` 逐字节回落 C9 基础链。
    let semantic = semantics_by_code(code)?;
    let kinds: &[EffectKind] = semantic.kinds;
    let out: Vec<EffectDef> = declared
        .iter()
        .enumerate()
        .map(|(index, &slot)| {
            let kind = static_entry
                .and_then(|entry| {
                    entry
                        .actions
                        .iter()
                        .find(|action| action.slot == slot)
                        .map(|action| action.kind)
                })
                .or_else(|| kinds.get(index).copied())
                .unwrap_or(EffectKind::BuffStat);
            EffectDef {
                kind,
                amount: wave_slot_amount(kind, level, slot),
                duration_frames: level.duration_frames,
            }
        })
        .collect();
    Some(out)
}

/// 效果链单一出口：C10 条件规则优先，未命中时按 C11 全量表消费各槽位真值。
///
/// `polarity` 只由既有权威单位状态与定义层分类表派生；规则与全量表都未
/// 激活时返回与 `resolve_effects()` 逐字节相同的 C9 基础链。
pub fn conditional_effects(
    defs: &FrozenDefinitions,
    world: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
    polarity: CastPolarity,
) -> Vec<EffectDef> {
    let effects = resolve_effects_with_semantics(defs, world, ability, caster, true);
    let Some(def) = defs.abilities().get(&ability) else {
        return effects;
    };
    let level_index = world
        .abilities
        .ability_levels
        .get(&(caster, ability))
        .map_or(0, |level| level.saturating_sub(1) as usize);
    let Some(level) = level_at(def, level_index) else {
        return effects;
    };
    // C10 六条精确规则优先级最高，逐字节不回退：规则存在但 MetaData 槽位
    // 声明不全时 MUST 回落 C9 基础链，不得经 `.or_else` 落到 C11 全量表
    // （C11 代码门 residual R2）。
    let conditional = match conditional_rule(def.semantic_code) {
        Some(rule) => rule
            .active(defs, def.semantic_code)
            .then(|| rule_effects(rule, level, polarity)),
        None => code_slot_effects(defs, def.semantic_code, level),
    };
    let Some(conditional) = conditional else {
        return effects;
    };
    // 只在条件段激活时切换到「不含语义段」的基础链；行为目录 / 运行态
    // 注册行为等后续追加一律保留，不按语义段在链尾的位置假设截断。
    let mut effects = resolve_effects_with_semantics(defs, world, ability, caster, false);
    effects.extend(conditional);
    effects
}
