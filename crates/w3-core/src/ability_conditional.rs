//! C10：逐 code 条件逻辑（半额 / 极性反转 / 多波 / 弹射衰减）。
//!
//! 规则表按 `code_id` 稳定序登记，是引擎自研逻辑代码（四字符分派键 +
//! 槽位索引），不复制 `openwar3` TypeScript 源文件；数值一律运行时由玩家
//! 本机合法导出表注入（ADR 0001 2026-12-26 复核记录 / ADR 0004）。
//! 只有当 `FrozenDefinitions::ability_meta_slots`（`useSpecific` 派生的
//! 定义层表）声明该 code 的全部所需槽位时规则才激活，缺表 / 合成夹具
//! 逐字节回落 C9 语义效果链。结算全部为 `i64` / `SimFixed` Q47.16 整数
//! 运算，不引入 `f64` / 墙钟 / 独立随机源（ADR 0002）。

use crate::ability_semantics::{code_id, semantics_by_code};
use crate::entity::EntityId;
use crate::fixed::{SCALE, SimFixed};
use crate::gameplay::{
    AbilityLevelDef, DefId, EffectDef, EffectKind, FrozenDefinitions, WorldGameplayState,
    resolve_effects,
};

/// 波次 / 弹射的效果链长度上限（引擎预算，不是 WC3 数值真值）。
const MAX_CHAIN_LENGTH: usize = 16;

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
            let waves = level.data[0].clamp(0, MAX_CHAIN_LENGTH as i64) as usize;
            let damage = level.data[1];
            let interval = level.cast_frames.max(1);
            for _ in 0..waves {
                out.push(EffectDef {
                    kind: EffectKind::Wave,
                    amount: damage,
                    duration_frames: interval,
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

/// 效果链单一出口：先取 C9 基础链，再按条件规则替换语义段。
///
/// `polarity` 只由既有权威单位状态与定义层分类表派生；规则未激活时
/// 返回与 `resolve_effects()` 逐字节相同的基础链。
pub fn conditional_effects(
    defs: &FrozenDefinitions,
    world: &WorldGameplayState,
    ability: DefId,
    caster: EntityId,
    polarity: CastPolarity,
) -> Vec<EffectDef> {
    let mut effects = resolve_effects(defs, world, ability, caster);
    let Some(def) = defs.abilities().get(&ability) else {
        return effects;
    };
    let Some(rule) = conditional_rule(def.semantic_code) else {
        return effects;
    };
    if !rule.active(defs, def.semantic_code) {
        return effects;
    }
    let level_index = world
        .abilities
        .ability_levels
        .get(&(caster, ability))
        .map_or(0, |level| level.saturating_sub(1) as usize);
    let Some(level) = level_at(def, level_index) else {
        return effects;
    };
    let semantic_len =
        semantics_by_code(def.semantic_code).map_or(0, |semantic| semantic.kinds.len());
    let base = effects.len().saturating_sub(semantic_len);
    let conditional = rule_effects(rule, level, polarity);
    effects.truncate(base);
    effects.extend(conditional);
    effects
}
