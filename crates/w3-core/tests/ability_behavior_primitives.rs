//! C2：技能行为原语集合与统一结算消费点的 CPU 回归。
//!
//! 全部为内联合成命令 / 合成定义，零文件 IO / 零资产 / 零真值（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：码表漏接、目录漏注册、扩展分支漏接
//! 的缺陷态必被检出，并带元断言防恒真。
mod ability_common;

use w3_core::{
    BEHAVIOR_KIND_COUNT, BehaviorCatalog, BehaviorKind, BuffCategory, EffectKind, FactionSlot,
    GameplayCommandKind, decode_effect_kind, effect_kind_code,
};

const EXTENDED: [BehaviorKind; 8] = [
    BehaviorKind::Dispel,
    BehaviorKind::AreaDamage,
    BehaviorKind::Wave,
    BehaviorKind::Reveal,
    BehaviorKind::SummonUnit,
    BehaviorKind::Resurrect,
    BehaviorKind::Autocast,
    BehaviorKind::Channel,
];

#[test]
fn effect_kind_codes_are_unique_roundtrip_and_stable() {
    let mut codes = Vec::new();
    for code in 0..21u8 {
        let kind = decode_effect_kind(code).expect("reason=every_core_code_decodes");
        assert_eq!(effect_kind_code(kind), code, "reason=code_roundtrip");
        codes.push(code);
    }
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), 21, "reason=all_codes_unique");
    assert_eq!(effect_kind_code(EffectKind::Damage), 0);
    assert_eq!(effect_kind_code(EffectKind::RandomDraw), 12);
    assert_eq!(effect_kind_code(EffectKind::Channel), 20);
    assert_eq!(decode_effect_kind(21), None, "reason=unknown_code_rejected");
    // 元断言：码表不是恒等常量，防止上面逐码断言假通过。
    assert_ne!(
        effect_kind_code(EffectKind::Damage),
        effect_kind_code(EffectKind::Channel),
        "reason=meta_codes_not_constant"
    );
}

#[test]
fn behavior_kind_codes_are_unique_roundtrip_and_stable() {
    assert_eq!(BEHAVIOR_KIND_COUNT, 17);
    assert_eq!(BehaviorKind::ALL.len(), BEHAVIOR_KIND_COUNT);
    for (index, kind) in BehaviorKind::ALL.iter().copied().enumerate() {
        let code = index as u8;
        assert_eq!(kind.code(), code, "reason=stable_code_order");
        assert_eq!(BehaviorKind::from_code(code), Some(kind));
    }
    assert_eq!(
        BehaviorKind::from_code(17),
        None,
        "reason=unknown_code_rejected"
    );
    for kind in EXTENDED {
        assert!(
            BuffCategory::from_effect_kind(kind.effect_kind()) != BuffCategory::None,
            "reason=every_primitive_has_buff_category"
        );
    }
    // 元断言：新增原语不在旧九码内，防止「扩展」被读成恒真。
    assert!(EXTENDED.iter().all(|kind| kind.code() >= 9));
    assert!(
        BehaviorKind::ALL[..9]
            .iter()
            .all(|kind| !EXTENDED.contains(kind))
    );
}

#[test]
fn behavior_catalog_registers_every_primitive() {
    let catalog = BehaviorCatalog::synthetic();
    assert_eq!(catalog.entries().len(), BEHAVIOR_KIND_COUNT);
    for kind in BehaviorKind::ALL {
        assert_eq!(
            catalog.dispatch_by_effect(kind.effect_kind()),
            Some(kind),
            "reason=dispatch_by_effect_covers_all"
        );
    }
    // 形态①：目录漏注册任一原语时，条目码集合必不覆盖全部 17 码。
    let mut seen = std::collections::BTreeSet::new();
    for entry in catalog.entries().values() {
        assert!(
            seen.insert(entry.kind.code()),
            "reason=duplicate_catalog_code"
        );
        assert_eq!(
            entry.kind,
            BehaviorKind::from_code(entry.kind.code()).unwrap()
        );
    }
    assert_eq!(
        seen.len(),
        BEHAVIOR_KIND_COUNT,
        "reason=meta_catalog_covers_all"
    );
}

#[test]
fn extended_primitives_reach_existing_authority_state() {
    let hero = ability_common::hero();
    let target = ability_common::target();
    let baseline = {
        let (mut sim, _, _) = ability_common::setup(&[]);
        for _ in 0..20 {
            sim.step();
        }
        sim.compute_state_hash()
    };
    for behavior in EXTENDED {
        let ability = ability_common::ability_for_behavior(FactionSlot::First, behavior);
        let command = ability_common::gp(
            10,
            ability_common::PLAYER,
            400,
            GameplayCommandKind::Cast {
                caster: hero,
                ability,
                target,
            },
        );
        let (mut sim, _, _) = ability_common::setup(&[command]);
        for _ in 0..20 {
            sim.step();
        }
        let state = sim.ability_system_state();
        let touched = !state.zones.is_empty()
            || !state.summons.is_empty()
            || !state.chains.is_empty()
            || !state.point_targets.is_empty()
            || !state.passive_procs.is_empty()
            || !state.transformations.is_empty()
            || sim.compute_state_hash() != baseline;
        assert!(
            touched,
            "reason=extended_primitive_writes_authority_state behavior={behavior:?}"
        );
    }
    // 元断言：不同原语确实产生不同权威状态，防止上一条恒真。
    let mut hashes = Vec::new();
    for behavior in EXTENDED {
        let ability = ability_common::ability_for_behavior(FactionSlot::First, behavior);
        let command = ability_common::gp(
            10,
            ability_common::PLAYER,
            400,
            GameplayCommandKind::Cast {
                caster: hero,
                ability,
                target,
            },
        );
        let (mut sim, _, _) = ability_common::setup(&[command]);
        for _ in 0..20 {
            sim.step();
        }
        hashes.push(sim.compute_state_hash());
    }
    hashes.sort_unstable();
    hashes.dedup();
    assert!(
        hashes.len() > 1,
        "reason=meta_extended_primitives_are_distinct"
    );
}
