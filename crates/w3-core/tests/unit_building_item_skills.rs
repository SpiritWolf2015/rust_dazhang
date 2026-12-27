//! C6：兵种 / 建筑 / 物品技能收口判据。
//!
//! 全部为内联合成命令 / 合成定义，零文件 IO / 零资产 / 零真值（ADR 0001 / 0004）。
//! 含 `CODEBUDDY.md §5` 形态①反向验证：剔除道具条目、乱序提交的缺陷态
//! 必被检出，并带元断言防恒真；R7.6 道具效果走既有 `EffectDef` 组合。
mod ability_common;

use w3_core::{
    AbilityCategory, EffectKind, GameplayCommand, GameplayCommandKind, SYNTHETIC_ABILITY_CATALOG,
    decode_effect_kind, effect_kind_code,
};

const REMAINING_CATEGORIES: [AbilityCategory; 3] = [
    AbilityCategory::Unit,
    AbilityCategory::Item,
    AbilityCategory::NeutralItem,
];

/// 余下三类收口帧流：逐条施法（物品 / 单位技能无需学习）。
fn remaining_stream(include_items: bool) -> Vec<GameplayCommand> {
    let hero = ability_common::hero();
    let target = ability_common::target();
    let mut commands = Vec::new();
    let mut frame = 2u64;
    let mut sequence = 300u32;
    for entry in SYNTHETIC_ABILITY_CATALOG.iter().copied().filter(|entry| {
        REMAINING_CATEGORIES.contains(&entry.category)
            && (include_items
                || !matches!(
                    entry.category,
                    AbilityCategory::Item | AbilityCategory::NeutralItem
                ))
    }) {
        commands.push(ability_common::gp(
            frame,
            ability_common::PLAYER,
            sequence,
            GameplayCommandKind::Cast {
                caster: hero,
                ability: entry.id,
                target,
            },
        ));
        frame += 1;
        sequence += 1;
    }
    commands
}

fn authority_is_touched(sim: &w3_core::RtsMatch) -> bool {
    let state = sim.ability_system_state();
    !state.passive_procs.is_empty()
        || !state.zones.is_empty()
        || !state.summons.is_empty()
        || !state.rng_draws.is_empty()
        || !state.pending_casts.is_empty()
}

#[test]
fn remaining_category_streams_are_frame_deterministic() {
    let stream = remaining_stream(true);
    assert!(!stream.is_empty(), "reason=remaining_stream_not_empty");
    let (mut a, _, _) = ability_common::setup(&stream);
    let (mut b, _, _) = ability_common::setup(&stream);
    for frame in 0..60 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=remaining_stream_diverged frame={frame} diff={:?}",
            a.first_difference(&b)
        );
        assert_eq!(a.first_difference(&b), None);
    }
    assert_eq!(a.capture_snapshot(), b.capture_snapshot());
    assert!(
        authority_is_touched(&a),
        "reason=remaining_skills_reach_authority"
    );
    for category in REMAINING_CATEGORIES {
        assert!(
            SYNTHETIC_ABILITY_CATALOG
                .iter()
                .any(|entry| entry.category == category),
            "reason=category_has_seat category={category:?}"
        );
    }
}

/// R7.6：道具效果仍走既有 `EffectDef` 组合码表，不引入脚本执行码。
#[test]
fn item_effects_stay_in_effect_kind_code_table() {
    for code in 0..21u8 {
        let kind = decode_effect_kind(code).expect("reason=core_code_decodes");
        assert_eq!(effect_kind_code(kind), code);
    }
    assert_eq!(decode_effect_kind(21), None, "reason=unknown_code_rejected");
    // 21 个码全是既有结算原语，无「执行任意脚本」种类。
    let kinds: Vec<EffectKind> = (0..21u8)
        .map(|code| decode_effect_kind(code).unwrap())
        .collect();
    assert_eq!(kinds.len(), 21, "reason=meta_full_code_table");
    assert!(kinds.contains(&EffectKind::Damage));
    assert!(kinds.contains(&EffectKind::Heal));
}

/// 形态①：剔除道具条目必被检出；乱序提交按稳定排序键仍逐帧一致。
#[test]
fn item_removal_defect_and_reordered_submission() {
    let full = remaining_stream(true);
    let stripped = remaining_stream(false);
    assert_ne!(
        full.len(),
        stripped.len(),
        "reason=meta_item_removal_is_real"
    );
    let (mut with_items, _, _) = ability_common::setup(&full);
    let (mut without_items, _, _) = ability_common::setup(&stripped);
    for _ in 0..40 {
        with_items.step();
        without_items.step();
    }
    assert_ne!(
        with_items.compute_state_hash(),
        without_items.compute_state_hash(),
        "reason=item_defect_would_be_caught"
    );

    // 倒序提交只改变冻结到达序号；命令未执行完前待执行队列哈希不同是
    // 既有语义，故在帧流全部执行完后比较最终权威状态与快照。
    let mut reordered = full.clone();
    reordered.reverse();
    assert_ne!(full, reordered, "reason=meta_reorder_is_real");
    let (mut forward, _, _) = ability_common::setup(&full);
    let (mut backward, _, _) = ability_common::setup(&reordered);
    for _ in 0..40 {
        forward.step();
        backward.step();
    }
    assert_eq!(
        forward.compute_state_hash(),
        backward.compute_state_hash(),
        "reason=stable_order_key diff={:?}",
        forward.first_difference(&backward)
    );
    assert_eq!(forward.capture_snapshot(), backward.capture_snapshot());
}
