//! C18 / D2：`SpellApi` 逐 code 原语规则组（编译期静态表与单一查表出口）。
//!
//! 承接 `openwar3`（MIT，固定提交 `f66d2830`）`src/sim/spells.ts` 的
//! `SPELL_HANDLERS` 区 5 类 `SpellApi` 动作（`dispel` 8 处 /
//! `endBuffGroup` 2 处 / `burnMana` 4 处 / `holdPosition` 1 处 /
//! `dismissSummons` 1 处）逐 code 调用点的**分派形状**，按 ADR 0001
//! 2026-12-26 复核记录用 Rust 重写等价逻辑、不复制 TypeScript 源文件、
//! 不引入依赖 / 子模块 / 明文词表真值 / `war3map.w3a` 覆盖 / JASS VM。
//! 表内四字符 code 仅是引擎自研逻辑的分派键（`code_id()` 派生的
//! `DefId`），不是暴雪资产；数值真值运行时由玩家本机合法导出表注入、
//! 不冻结进编译期默认常量（ADR 0004）。
//!
//! 16 条规则按 `code_id` 稳定序（code 字面量升序，同 code 按
//! `primitive` 稳定字节序）登记，`Adtn` 同 code 两类动作登记 2 条、
//! 不冒充 16 个互不相同的 code；每条只映射到**既有** `EffectKind`
//! （C2 码 0–20），不新增 `EffectKind` 变体 / proto 变体，
//! `effect_kind_code()` 逐字节不动（ADR 0005）。
//!
//! 本模块只提供编译期静态表、纯函数查表与既有 `EffectDef` 组合派生：
//! 零 IO、零 `f64` / `HashMap` / 墙钟 / 独立随机源、零新增权威运行态
//! 字段，不触碰 `compute_state_hash` / 快照 / `first_difference()` /
//! 恢复四处同步与三版本号（24，不 bump）；静态表按 C9 先例不进
//! `compute_defs_hash` / 状态哈希 / 快照，登记为已知限制（两端静态表
//! 不同无法由内容身份显式拒绝的既有口径不变，ADR 0002）。
//! 不冒充 213 个 code 已逐项对齐、不冒充规则已完整实现或已人工验收，
//! `SpellApi` 运行时 `ctx` / `WaveImpact` 对象展开 / art / `dot` /
//! `stun` / `spellTypeMult` / `api.rng()` 等固有盲区保持已知限制。

use crate::ability_code_semantics::action_slots_by_code;
use crate::ability_semantics::{code_id, semantics_by_code};
use crate::ability_wave_field::wave_chain_field;
use crate::gameplay::{AbilityLevelDef, DefId, EffectDef, EffectKind};

/// 5 类 `SpellApi` 动作的引擎自研分派标志（不新增 `EffectKind` 码）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpellApiAction {
    /// `api.dispel` 8 处调用点。
    Dispel,
    /// `api.endBuffGroup` 2 处调用点。
    EndBuffGroup,
    /// `api.burnMana` 4 处调用点。
    BurnMana,
    /// `api.holdPosition` 1 处调用点。
    HoldPosition,
    /// `api.dismissSummons` 1 处调用点。
    DismissSummons,
}

/// 单条逐 code 原语规则（只登记分派键 / 动作标志 / 既有原语，不登记数值真值）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpellApiPrimitiveRule {
    /// `code_id("XXXX")` 派生的稳定分派键。
    pub code: DefId,
    /// 5 类 `SpellApi` 动作标志。
    pub action: SpellApiAction,
    /// 映射到的既有 `EffectKind`（C2 码 0–20 逐字节不动）。
    pub primitive: EffectKind,
}

/// 逐 code 原语规则组（16 条，按 `code_id` 稳定序；`Adtn` 两类动作 2 条）。
///
/// [取舍] 每条只取上游动作调用点与既有 `EffectKind` 原语的最近可表达
/// 对应：`dispel` 用 `Dispel`（码 13）、`endBuffGroup` / `dismissSummons`
/// 用 `RemoveBuffCategory`（码 10）、`holdPosition` 用 `Transform`
/// （码 8）、`burnMana` 用 `Damage`（码 0），均不新增 `EffectKind` 码、
/// 不升级 proto 变体；`amount` / `duration_frames` 由运行时等级真值与
/// `CODE_ACTION_SLOTS` 可表达部分派生、不冻结槽位真值（ADR 0004）。
/// 静态表按 C9 先例不进 `compute_defs_hash`，登记为已知限制。
pub const SPELLAPI_PRIMITIVE_RULES: &[SpellApiPrimitiveRule] = &[
    // [取舍] `burnMana` 用既有 `Damage` 表达燃烧法力，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEmb"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `endBuffGroup` 用既有 `RemoveBuffCategory` 表达结束一组 buff，不新增码。
    SpellApiPrimitiveRule {
        code: code_id("AEsf"),
        action: SpellApiAction::EndBuffGroup,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `endBuffGroup` 同上按 Buff 分类移除表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AEtq"),
        action: SpellApiAction::EndBuffGroup,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `dispel` 直接对应既有 `Dispel` 原语，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdc"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 同上按既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("AIdi"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dismissSummons` 用既有 `RemoveBuffCategory` 表达移除召唤分类，不新增码。
    SpellApiPrimitiveRule {
        code: code_id("AOsf"),
        action: SpellApiAction::DismissSummons,
        primitive: EffectKind::RemoveBuffCategory,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aabs"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aadm"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adch"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Adis"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `Adtn` 的 `burnMana` 用既有 `Damage` 表达（码 0 先于码 13），不新增码。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
    // [取舍] `Adtn` 的 `dispel` 用既有 `Dispel` 表达；同 code 两类动作按 2 条登记。
    SpellApiPrimitiveRule {
        code: code_id("Adtn"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Advm"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `dispel` 用既有 `Dispel` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aprg"),
        action: SpellApiAction::Dispel,
        primitive: EffectKind::Dispel,
    },
    // [取舍] `holdPosition` 用既有 `Transform` 表达定身状态切换，不新增码。
    SpellApiPrimitiveRule {
        code: code_id("Ashm"),
        action: SpellApiAction::HoldPosition,
        primitive: EffectKind::Transform,
    },
    // [取舍] `burnMana` 用既有 `Damage` 表达，不新增 `EffectKind` 码。
    SpellApiPrimitiveRule {
        code: code_id("Aste"),
        action: SpellApiAction::BurnMana,
        primitive: EffectKind::Damage,
    },
];

/// 按语义码查首条规则（同 `area_wave_rule()` 的线性查表，表长固定、无运行时 IO）。
pub fn spellapi_rule(code: DefId) -> Option<&'static SpellApiPrimitiveRule> {
    SPELLAPI_PRIMITIVE_RULES
        .iter()
        .find(|rule| rule.code == code)
}

/// 按语义码查该 code 的全部规则（表内连续段，未命中返回空切片）。
///
/// 同 code 多动作（`Adtn`）按表内稳定序一次给出，消费点 MUST NOT
/// 形成第二套查表口径（SRP / CARP）；纯整数线性查表、零 IO。
pub fn spellapi_rules_by_code(code: DefId) -> &'static [SpellApiPrimitiveRule] {
    let table: &'static [SpellApiPrimitiveRule] = SPELLAPI_PRIMITIVE_RULES;
    let start = table
        .iter()
        .position(|rule| rule.code == code)
        .unwrap_or(table.len());
    let count = table[start..]
        .iter()
        .take_while(|rule| rule.code == code)
        .count();
    &table[start..start + count]
}

/// 由 `CODE_ACTION_SLOTS` / `ABILITY_SEMANTICS` 真值可表达部分派生命中
/// 规则的 `EffectDef` 追加段（纯函数、零 IO、稳定 `code_id` 序）。
///
/// 缺表 / 未登记 code（不在 C9 的 213 真 code 白名单）/ 合成 fixture
/// MUST 返回空序列，由既有追加点逐字节回落 C17 链；[取舍]「定义层
/// 真值已注入」复用 `wave_chain_field()` 的 declared 门控单一出口，
/// 不出现第二套判定口径。金额取 `level.data[slot.min(8)]`、
/// `duration_frames` 取 `level.duration_frames`；槽位优先取
/// `CODE_ACTION_SLOTS` 中与 `primitive` 同 `kind` 的 `ActionSlot.slot`，
/// 无配对时取 C9 `AbilitySemantic.value_slot` 真值可表达部分，
/// 不冻结槽位 / 数值真值进编译期默认常量（ADR 0004）。
pub fn spellapi_effects(code: DefId, level: AbilityLevelDef) -> Vec<EffectDef> {
    let Some(semantic) = semantics_by_code(code) else {
        return Vec::new();
    };
    if wave_chain_field(Some(&level), 0).is_none() {
        return Vec::new();
    }
    let actions = action_slots_by_code(code);
    let fallback_slot = semantic.value_slot.min(8) as u8;
    spellapi_rules_by_code(code)
        .iter()
        .map(|rule| {
            let slot = actions
                .and_then(|entry| {
                    entry
                        .actions
                        .iter()
                        .find(|action| action.kind == rule.primitive)
                        .map(|action| action.slot)
                })
                .unwrap_or(fallback_slot);
            EffectDef {
                kind: rule.primitive,
                amount: level.data[slot.min(8) as usize],
                duration_frames: level.duration_frames,
            }
        })
        .collect()
}
