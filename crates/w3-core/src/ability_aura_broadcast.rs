//! C23：14 个 `AURA_BUFFS` 光环的编译期静态语义与纯函数查表出口。
//!
//! 上游 `openwar3/src/sim/spells.ts::AURA_BUFFS`（固定提交 `f66d2830`，
//! `spells.ts:5288-5355`）的 14 个对象外 code 无 handler、由
//! `openwar3/src/sim/world.ts::applyAuras`（`world.ts:18081-18189`，经
//! `auraClock -= dt` `:26136-26139` 每帧触发）驱动。本模块只承接**静态
//! 形状**：逐 code 光环种类、主数值槽、双列 value2 次槽，以及统一映射
//! 既有 `EffectKind::BuffStat`(2)（`effect_kind.rs:11,54`，沿用 C19
//! `applyBuff`→BuffStat 的 [取舍] 先例）；不新增 `EffectKind` / proto
//! 变体、不改 `effect_kind_code()` 码 0–20、不把 14 code 硬塞进
//! `SPELLAPI_PRIMITIVE_RULES` 规则组（C22 被否方向不翻案）。
//!
//! `AuraEffect` 槽位契约（`spells.ts:5261-5283`）与 `d(lvl,i,def=0)`
//! （`:870-873`）的默认值属数值真值，运行时读玩家本机合法导出表、
//! 不冻结进编译期默认常量（ADR 0004）；armor / regen / haste /
//! pctOfMax 深层 `stat_mod` 种类、`rangedOnly` / `meleeOnly` /
//! `undispellable`、`radius` 几何与敌我三解需新权威字段或新 stat 种类
//! （`world.ts:18171-18183` 深层判据落点），属已知限制，MUST NOT 冒充
//! `R-x.y` 已实现。静态表按 C9 先例不进 `compute_defs_hash` / 状态哈希 /
//! 快照，也不进内容身份；C23 本批不 bump 三版本号（当前由 C24 统一为
//! 25）、ADR 0005 线格式不变。
//!
//! 四字符 code 是引擎自研逻辑的分派键（Original code，ADR 0001
//! 2026-12-26 复核记录），不是暴雪资产；五个参考项目只读、不复制 TS
//! 源文件、不引依赖 / 子模块。零 IO / 零 `f32`·`f64` / 零 `HashMap` /
//! 零墙钟 / 零独立随机源，ADR 0002 整数帧与 FNV-1a 显式字节编码不受影响。

use std::collections::BTreeMap;

use crate::ability_semantics::code_id;
use crate::ability_targeting::learned_level_at;
use crate::entity::EntityId;
use crate::gameplay::{
    AbilityLevelDef, AuraState, DefId, EffectDef, EffectKind, FrozenDefinitions,
};

/// 光环种类（上游 `AuraEffect.kind`）：只登记静态形状，不承接深层语义。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum AuraBuffKind {
    /// 护甲加成。
    Armor,
    /// 法力恢复。
    ManaRegen,
    /// 攻速 / 移速加速。
    Haste,
    /// 加速与生命恢复双列。
    HasteHpRegen,
    /// 伤害百分比加成。
    DamagePct,
    /// 吸血。
    Lifesteal,
    /// 荆棘反伤。
    Thorns,
    /// 持续伤害。
    Dot,
    /// 按最大生命百分比恢复。
    HpRegenPctOfMax,
    /// 按最大法力百分比恢复。
    ManaRegenPctOfMax,
    /// 加速或减速（按金额符号判定，符号判据属已知限制）。
    HasteOrSlow,
}

/// 单条光环语义：code 分派键 → 既有 `EffectKind` 与主 / 次数值槽。
///
/// `value_slot` 是上游 `d(lvl,i)` 主槽；`secondary_slot` 只登记双列
/// value2 形状，不参与 `EffectDef` 金额派生（深层语义属已知限制）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AuraBuffSemantic {
    pub code: DefId,
    pub kind: EffectKind,
    pub value_slot: u8,
    pub secondary_slot: u8,
    pub aura_kind: AuraBuffKind,
}

/// 14 条光环静态语义（按 code 字面量升序、逐条唯一、全在 213 真 code 白名单）。
///
/// 逐条 `// [取舍]` 登记上游光环 kind / 主槽 / 双列次槽 / 默认值 / 特殊
/// 标记依据；14 类**统一映射既有** `BuffStat`(2)，`Aapl` 主槽取 1、
/// `AOae` / `AUau` / `Aasl` 双列 value2 次槽取 1，其余主槽 0 / 次槽 0。
/// 默认值只作说明，不冻结进编译期常量（ADR 0004）；14 类只承接静态
/// 形状，深层判据与 `stat_mod` 种类属已知限制，不冒充 `R-x.y` 已实现。
pub const AURA_BUFF_SEMANTICS: &[AuraBuffSemantic] = &[
    // [取舍] `AEah` thorns 主槽 0（默认 0.1）；统一 BuffStat(2)，不新增码。
    AuraBuffSemantic {
        code: code_id("AEah"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::Thorns,
    },
    // [取舍] `AEar` damagePct 主槽 0（默认 0.1）；`rangedOnly` 属已知限制。
    AuraBuffSemantic {
        code: code_id("AEar"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::DamagePct,
    },
    // [取舍] `AHab` manaRegen 主槽 0（默认 0.75）；统一 BuffStat(2)。
    AuraBuffSemantic {
        code: code_id("AHab"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::ManaRegen,
    },
    // [取舍] `AHad` armor 主槽 0（默认 1.5）；armor 深层种类属已知限制。
    AuraBuffSemantic {
        code: code_id("AHad"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::Armor,
    },
    // [取舍] `AOac` damagePct 主槽 0；统一 BuffStat(2)，不新增码。
    AuraBuffSemantic {
        code: code_id("AOac"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::DamagePct,
    },
    // [取舍] `AOae` haste 主槽 0 + 双列 value2 次槽 1；不借次槽金额。
    AuraBuffSemantic {
        code: code_id("AOae"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 1,
        aura_kind: AuraBuffKind::Haste,
    },
    // [取舍] `AUau` haste + hpRegen 双列（默认 0.1 / 0.5），次槽 1。
    AuraBuffSemantic {
        code: code_id("AUau"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 1,
        aura_kind: AuraBuffKind::HasteHpRegen,
    },
    // [取舍] `AUav` lifesteal 主槽 0（默认 0.2）；`meleeOnly` 属已知限制。
    AuraBuffSemantic {
        code: code_id("AUav"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::Lifesteal,
    },
    // [取舍] `Aabr` hpRegen pctOfMax 主槽 0（默认 0.004）；pct 次槽属已知限制。
    AuraBuffSemantic {
        code: code_id("Aabr"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::HpRegenPctOfMax,
    },
    // [取舍] `Aakb` damagePct 主槽 0；统一 BuffStat(2)，不新增码。
    AuraBuffSemantic {
        code: code_id("Aakb"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::DamagePct,
    },
    // [取舍] `Aapl` dot 主槽 1（duration 槽 0 为 120、`undispellable`、
    // hostile 属已知限制）；14 类中唯一主槽非 0 条目。
    AuraBuffSemantic {
        code: code_id("Aapl"),
        kind: EffectKind::BuffStat,
        value_slot: 1,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::Dot,
    },
    // [取舍] `Aarm` manaRegen pctOfMax 主槽 0（默认 0.01）；统一 BuffStat(2)。
    AuraBuffSemantic {
        code: code_id("Aarm"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::ManaRegenPctOfMax,
    },
    // [取舍] `Aasl` haste 或 slow 按符号、主槽 0 + 双列次槽 1（默认 -0.6）。
    AuraBuffSemantic {
        code: code_id("Aasl"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 1,
        aura_kind: AuraBuffKind::HasteOrSlow,
    },
    // [取舍] `Aoar` hpRegen pctOfMax 主槽 0（默认 0.01、pct 槽 1 属已知限制）。
    AuraBuffSemantic {
        code: code_id("Aoar"),
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::HpRegenPctOfMax,
    },
];

/// 按语义码查光环静态语义（单一纯函数查表出口、零 IO、表长固定）。
///
/// 未登记 code / 缺表 / 合成 fixture 返回 `None`，由既有 `auras` 每帧
/// 消费点逐字节回落 C22 链；不形成第二套查表口径（SRP / CARP）。
pub fn aura_buff_semantic(code: DefId) -> Option<&'static AuraBuffSemantic> {
    AURA_BUFF_SEMANTICS.iter().find(|entry| entry.code == code)
}

/// 由冻结等级真值与静态语义派生本帧光环广播效果（纯函数、零 IO）。
///
/// 金额取 `level.data[slot.min(8)]`、`duration_frames` 取等级持续，
/// 与 `spellapi_effects()` 的槽位钳制口径一致；槽位 / 数值真值不冻结
/// 进编译期默认常量（ADR 0004），次槽只登记形状、不参与金额派生。
pub fn aura_broadcast_effect(semantic: &AuraBuffSemantic, level: &AbilityLevelDef) -> EffectDef {
    EffectDef {
        kind: semantic.kind,
        amount: level.data[(semantic.value_slot.min(8)) as usize],
        duration_frames: level.duration_frames,
    }
}

/// 由既有 `auras` 运行态与冻结定义派生本帧广播效果序列（纯函数、零 IO）。
///
/// `auras` 按既有 `BTreeMap` 值稳定序传入；逐条按
/// `AbilityDef.semantic_code` 查 `aura_buff_semantic()`、按
/// `ability_levels` 已学等级取 `learned_level_at()` 真值，返回
/// `(光环源, EffectDef)` 序列供既有每帧消费点结算。缺表 / 未登记
/// code / 合成 fixture 不派生，逐字节回落 C22 链；金额与时效不冻结
/// 进编译期默认常量（ADR 0004）。不新增权威运行态字段。
pub fn aura_broadcast_effects(
    auras: &[AuraState],
    defs: &FrozenDefinitions,
    ability_levels: &BTreeMap<(EntityId, DefId), u32>,
) -> Vec<(EntityId, EffectDef)> {
    let mut derived = Vec::new();
    for &aura in auras {
        let Some(def) = defs.abilities().get(&aura.ability) else {
            continue;
        };
        let Some(semantic) = aura_buff_semantic(def.semantic_code) else {
            continue;
        };
        let learned = ability_levels
            .get(&(aura.source, aura.ability))
            .copied()
            .unwrap_or(1);
        let Some(level) = learned_level_at(def, learned) else {
            continue;
        };
        let effect = aura_broadcast_effect(semantic, level);
        // [取舍] 合成夹具 / 缺列（金额与持续全 0）不派生，回落 C22 链。
        if effect.amount == 0 && effect.duration_frames == 0 {
            continue;
        }
        derived.push((aura.source, effect));
    }
    derived
}

/// 稳定 `EntityId` 序的受益集计划（纯函数、零 IO）。
///
/// `units` 为 `(实体, 阵营, 存活)` 三元组切片，由调用方按 `BTreeMap`
/// 键序传入；光环源不存活时不派生受益集。[取舍] 半径几何 / 敌我三解 /
/// `rangedOnly` / `meleeOnly` / `pctOfMax` 深层判据属已知限制，本批
/// 只按存活同阵营筛选。返回序列既按光环稳定序、也按受益单位稳定序，
/// 供既有消费点以 `Settlement` 对称结算（每帧重算、不叠加）。
pub fn aura_beneficiary_plan(
    derived: &[(EntityId, EffectDef)],
    units: &[(EntityId, u8, bool)],
) -> Vec<(EntityId, EffectDef)> {
    let mut plan = Vec::new();
    for &(source, effect) in derived {
        let owner = units
            .iter()
            .find(|(id, _, alive)| *id == source && *alive)
            .map(|(_, owner, _)| *owner);
        for &(id, unit_owner, alive) in units {
            if !alive || Some(unit_owner) != owner {
                continue;
            }
            plan.push((id, effect));
        }
    }
    plan
}
