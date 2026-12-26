//! C2：效果种类枚举与稳定字节码表（从 `gameplay.rs` 外置以守单文件代码预算）。
//!
//! 旧码 0–3 逐字节不动，P11 只追加唯一码 4–12，C2 追加 13–20；
//! 线格式与状态哈希共用同一编码（ADR 0002 / ADR 0005）。

/// 效果种类；旧码 0–3 逐字节不动，P11 原语只追加唯一码。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum EffectKind {
    Damage,
    Heal,
    BuffStat,
    Stun,
    /// 持续 AOE / zone。
    Zone,
    /// 召唤实体。
    Summon,
    /// 光环受益集。
    AuraBeneficiaries,
    /// 被动 proc 订阅。
    PassiveProc,
    /// 变身 / 状态切换。
    Transform,
    /// 点目标。
    PointTarget,
    /// Buff 分类移除。
    RemoveBuffCategory,
    /// 链接弹射。
    ChainBounce,
    /// 随机消费。
    RandomDraw,
    /// C2：驱散目标的可驱散 Buff。
    Dispel,
    /// C2：范围内单位伤害。
    AreaDamage,
    /// C2：沿直线扫掠的波形技能。
    Wave,
    /// C2：显影 / 揭示区域。
    Reveal,
    /// C2：按单位定义键召唤实体。
    SummonUnit,
    /// C2：尸体复活。
    Resurrect,
    /// C2：自动施法订阅。
    Autocast,
    /// C2：引导 / 持续施法。
    Channel,
}

/// 效果种类的稳定字节编码。
pub fn effect_kind_code(kind: EffectKind) -> u8 {
    match kind {
        EffectKind::Damage => 0,
        EffectKind::Heal => 1,
        EffectKind::BuffStat => 2,
        EffectKind::Stun => 3,
        EffectKind::Zone => 4,
        EffectKind::Summon => 5,
        EffectKind::AuraBeneficiaries => 6,
        EffectKind::PassiveProc => 7,
        EffectKind::Transform => 8,
        EffectKind::PointTarget => 9,
        EffectKind::RemoveBuffCategory => 10,
        EffectKind::ChainBounce => 11,
        EffectKind::RandomDraw => 12,
        EffectKind::Dispel => 13,
        EffectKind::AreaDamage => 14,
        EffectKind::Wave => 15,
        EffectKind::Reveal => 16,
        EffectKind::SummonUnit => 17,
        EffectKind::Resurrect => 18,
        EffectKind::Autocast => 19,
        EffectKind::Channel => 20,
    }
}

/// 由稳定字节编码解码效果种类；未知码显式拒绝，不静默回落。
pub fn decode_effect_kind(code: u8) -> Option<EffectKind> {
    Some(match code {
        0 => EffectKind::Damage,
        1 => EffectKind::Heal,
        2 => EffectKind::BuffStat,
        3 => EffectKind::Stun,
        4 => EffectKind::Zone,
        5 => EffectKind::Summon,
        6 => EffectKind::AuraBeneficiaries,
        7 => EffectKind::PassiveProc,
        8 => EffectKind::Transform,
        9 => EffectKind::PointTarget,
        10 => EffectKind::RemoveBuffCategory,
        11 => EffectKind::ChainBounce,
        12 => EffectKind::RandomDraw,
        13 => EffectKind::Dispel,
        14 => EffectKind::AreaDamage,
        15 => EffectKind::Wave,
        16 => EffectKind::Reveal,
        17 => EffectKind::SummonUnit,
        18 => EffectKind::Resurrect,
        19 => EffectKind::Autocast,
        20 => EffectKind::Channel,
        _ => return None,
    })
}
