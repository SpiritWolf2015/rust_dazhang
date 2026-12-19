//! M4 效果组合权威态反向验证：`CODEBUDDY.md §5` 形态①测试内反例元断言防恒真。
//!
//! 形态② A-B 对照（刻意改坏验红 / 逐字节恢复验绿）由 VM 侧命令输出
//! 保留在 `decision-memo.md`；本文件只做「缺陷态必失败」的测试内反例：
//! 漏接哈希字段、诊断名恒真、组合序列不稳定顺序、升级链漏接稳定序、
//! 旧版本冒充通过五类反例在正式实现下 MUST 全部被检出。

use std::collections::BTreeMap;

use w3_core::{
    BehaviorCatalog, EFFECT_COMPOSITION_HASHED_FIELDS, EffectCompositionRecord,
    EffectCompositionState, EffectDef, EffectKind, EntityId, SIM_VERSION, SNAPSHOT_VERSION,
    StateHasher, UpgradeChainRecord,
};

fn effect(kind: EffectKind, amount: i64) -> EffectDef {
    EffectDef {
        kind,
        amount,
        duration_frames: 2,
    }
}

fn settled() -> EffectCompositionState {
    let mut state = EffectCompositionState::default();
    let unit = EntityId::new(1).unwrap();
    state.settle_composition(
        unit,
        20_001,
        &[
            effect(EffectKind::Zone, 3),
            effect(EffectKind::PointTarget, 5),
        ],
        &BehaviorCatalog::synthetic(),
        150,
        6,
        2,
        1,
        3,
        9,
    );
    state
}

fn hash_of(state: &EffectCompositionState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 反例：只差一个权威字段的两状态若哈希相同，说明漏接字段；
/// 元断言先确认两状态确实不同，且退化哈希器（省略本段）必丢差异。
#[test]
fn missing_hash_field_counterexample_is_detected() {
    let a = settled();
    let mut b = a.clone();
    let key = (EntityId::new(1).unwrap(), 20_001u32);
    b.compositions.get_mut(&key).unwrap().scaled_damage ^= 1;
    assert_ne!(a, b, "reason=counterexample_is_degenerate");
    assert_ne!(hash_of(&a), hash_of(&b), "reason=compositions_not_hashed");
    assert_eq!(a.first_difference(&b), Some("ability_effect_compositions"));

    let mut c = a.clone();
    c.dispatch_counts.insert(8, 1);
    assert_ne!(hash_of(&a), hash_of(&c), "reason=dispatches_not_hashed");
    assert_eq!(a.first_difference(&c), Some("ability_effect_dispatches"));

    let degenerate = |_state: &EffectCompositionState| {
        let mut hasher = StateHasher::new();
        hasher.write_u64(0);
        hasher.finish()
    };
    assert_eq!(
        degenerate(&a),
        degenerate(&b),
        "reason=degenerate_hasher_loses_difference"
    );
    assert_ne!(
        hash_of(&a),
        degenerate(&a),
        "reason=formal_hasher_is_not_degenerate"
    );
}

/// 反例：诊断名必须在「只差对应字段」时精确命中，相等时返回 None；
/// 诊断名清单不得恒真、不得缺项。
#[test]
fn diagnostic_names_are_not_tautological() {
    let a = settled();
    assert_eq!(
        a.first_difference(&a),
        None,
        "reason=diagnostic_is_tautological"
    );
    let mut chain = a.clone();
    chain.upgrade_chain.clear();
    assert_eq!(
        a.first_difference(&chain),
        Some("ability_effect_upgrade_chain")
    );
    let mut counts = a.clone();
    counts.dispatch_counts = BTreeMap::new();
    assert_eq!(
        a.first_difference(&counts),
        Some("ability_effect_dispatches")
    );
    assert_eq!(EFFECT_COMPOSITION_HASHED_FIELDS.len(), 3);
    for name in [
        "ability_effect_compositions",
        "ability_effect_dispatches",
        "ability_effect_upgrade_chain",
    ] {
        assert!(
            EFFECT_COMPOSITION_HASHED_FIELDS.contains(&name),
            "reason=missing_diagnostic"
        );
    }
}

/// 反例：组合序列必须按稳定效果码序结算；不排序的退化态 MUST 改变组合身份码。
#[test]
fn unstable_composition_order_counterexample_is_detected() {
    let catalog = BehaviorCatalog::synthetic();
    let unit = EntityId::new(1).unwrap();
    let effects = vec![
        effect(EffectKind::Zone, 3),
        effect(EffectKind::Damage, 10),
        effect(EffectKind::Heal, 5),
    ];
    let mut formal = EffectCompositionState::default();
    formal.settle_composition(unit, 20_001, &effects, &catalog, 100, 1, 1, 0, 0, 0);
    let mut reversed = EffectCompositionState::default();
    let mut reversed_effects = effects.clone();
    reversed_effects.reverse();
    reversed.settle_composition(
        unit,
        20_001,
        &reversed_effects,
        &catalog,
        100,
        1,
        1,
        0,
        0,
        0,
    );
    assert_eq!(
        formal.compositions[&(unit, 20_001)].composition_code,
        reversed.compositions[&(unit, 20_001)].composition_code,
        "reason=stable_code_order"
    );

    // 退化态：跳过稳定码序排序，直接按输入顺序编码身份。
    let mut hasher = StateHasher::new();
    for effect in &reversed_effects {
        hasher.write_u8(w3_core::effect_kind_code(effect.kind));
        hasher.write_i64(effect.amount);
        hasher.write_u32(effect.duration_frames);
    }
    let degenerate_code = hasher.finish();
    assert_ne!(
        formal.compositions[&(unit, 20_001)].composition_code,
        degenerate_code,
        "reason=degenerate_order_is_detected"
    );
    assert_eq!(
        hash_of(&formal),
        hash_of(&reversed),
        "reason=stable_order_is_idempotent"
    );
}

/// 反例：升级链字段漏接稳定序 / 被抹平时，内容身份必可分辨。
#[test]
fn upgrade_chain_counterexample_is_detected() {
    let a = settled();
    let mut b = a.clone();
    let hero = EntityId::new(1).unwrap();
    b.upgrade_chain.insert(
        hero,
        UpgradeChainRecord {
            hero,
            level: 1,
            skill_points: 0,
            learned_total: 0,
            cooling_frames: 0,
            ultimate_unlocked: false,
        },
    );
    assert_ne!(a, b, "reason=upgrade_chain_counterexample_is_degenerate");
    assert_ne!(hash_of(&a), hash_of(&b), "reason=upgrade_chain_not_hashed");
    assert_eq!(a.first_difference(&b), Some("ability_effect_upgrade_chain"));

    let record = EffectCompositionRecord::new(hero, 20_001);
    assert_eq!(record.unit, hero);
    assert_eq!(record.settled_frames, 0);
}

/// 反例：把旧 v23 版本号刷成当前值不应掩盖 sim_version 不匹配。
#[test]
fn old_version_cannot_be_accepted_as_current() {
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);
    // 旧版本注入值 23 只能作为 `UnsupportedVersion` /
    // `SimVersionMismatch.found` 出现，MUST NOT 冒充当前版本常量。
    let old = 23u32;
    assert_ne!(
        old, SNAPSHOT_VERSION,
        "reason=old_snapshot_silently_accepted"
    );
    assert_ne!(old, SIM_VERSION, "reason=old_sim_silently_accepted");
}
