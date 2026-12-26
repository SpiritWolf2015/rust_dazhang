//! M3 四族完整化反向验证：`CODEBUDDY.md §5` 形态①测试内反例元断言防恒真。
//!
//! 形态② A-B 对照由 VM 侧命令输出保留在 `decision-memo.md`；本文件构造
//! 「分类查表不稳定顺序 / 夜间隐身漏接稳定 `EntityId` 序 / U3 判据恒真」
//! 三类反例，断言正式实现下必被内容身份或元断言检出。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    EntityId, FactionMechanicsConstants, FactionMechanicsState, FactionSlot, FactionUnitRole,
    FrozenDefinitions, SYNTHETIC_FACTION_MECHANICS, StateHasher, hash_faction_unit_roles,
};

fn def_id(slot: FactionSlot, offset: u32) -> u32 {
    10_000 + u32::from(slot.code()) * 100 + offset
}

fn role(slot: FactionSlot) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building: false,
        requires_blight: false,
        uprootable: false,
        is_worker: true,
        is_undead: false,
    }
}

/// 稳定 DefId 顺序的定义层分类查表（等价于运行时注入后的 `FrozenDefinitions`）。
fn roster_roles(slot: FactionSlot) -> BTreeMap<u32, FactionUnitRole> {
    (0..5)
        .map(|offset| (def_id(slot, offset), role(slot)))
        .collect()
}

fn hash_roles(table: &BTreeMap<u32, FactionUnitRole>) -> u64 {
    let mut hasher = StateHasher::new();
    hash_faction_unit_roles(&mut hasher, table);
    hasher.finish()
}

/// 反例：把分类查表改成不稳定顺序，内容身份断言必检出；
/// 元断言确认反例本身确实与稳定序不同、且稳定容器不受插入顺序影响。
#[test]
fn unstable_classification_order_counterexample_is_detected() {
    let table = roster_roles(FactionSlot::First);
    let stable: Vec<u32> = table.keys().copied().collect();
    assert_eq!(stable.len(), 5, "reason=stable_lookup_nonempty");
    assert!(
        stable.windows(2).all(|w| w[0] < w[1]),
        "reason=stable_def_id_order"
    );

    // 退化态：按不稳定（逆序 / 随机化）顺序逐条查表并拼接身份。
    let mut unstable = stable.clone();
    unstable.reverse();
    assert_ne!(stable, unstable, "reason=counterexample_is_degenerate");
    assert!(
        !unstable.windows(2).all(|w| w[0] < w[1]),
        "reason=degenerate_order_is_unstable"
    );
    // 正式态：BTreeMap 稳定键序，插入顺序不同哈希仍逐字节一致。
    let mut built_in_reverse = BTreeMap::new();
    for &id in unstable.iter() {
        built_in_reverse.insert(id, role(FactionSlot::First));
    }
    assert_eq!(built_in_reverse, table, "reason=btreemap_order_independent");
    assert_eq!(
        hash_roles(&built_in_reverse),
        hash_roles(&table),
        "reason=stable_hash"
    );
    // 内容身份敏感性：去掉一个分类条目必被定义层哈希检出。
    let mut missing = table.clone();
    missing.remove(&stable[2]);
    assert_ne!(
        hash_roles(&missing),
        hash_roles(&table),
        "reason=missing_class_detected"
    );
    assert_ne!(
        FrozenDefinitions::new(vec![], vec![], vec![], vec![])
            .unwrap()
            .with_faction_unit_roles(table)
            .content_hash(),
        FrozenDefinitions::empty().content_hash(),
        "reason=injected_roles_change_content_identity"
    );
}

/// 反例：夜间隐身结算漏接稳定 `EntityId` 序（只处理第一个登记项），
/// 正式态按 BTreeSet 稳定序处理全部登记项，二者权威状态必不同。
#[test]
fn night_cloak_missing_stable_order_counterexample_is_detected() {
    let mut constants: FactionMechanicsConstants = SYNTHETIC_FACTION_MECHANICS;
    constants.day_frames = 4;
    constants.night_frames = 3;
    let ids: BTreeSet<EntityId> = [1u64, 2, 3]
        .into_iter()
        .map(|v| EntityId::new(v).unwrap())
        .collect();
    let mut formal = FactionMechanicsState::default();
    formal.night_cloak = ids.clone();
    let mut saw_night_cloak = false;
    for frame in 0..8 {
        formal.settle(frame, &constants);
        if formal.stealth.values().any(|record| record.cloaked) {
            saw_night_cloak = true;
        }
    }
    assert!(saw_night_cloak, "reason=night_phase_cloaks_all_ids");
    let formal_stealth: Vec<EntityId> = formal.stealth.keys().copied().collect();
    assert_eq!(formal_stealth.len(), 3, "reason=all_cloak_ids_settled");
    assert!(
        formal.stealth.values().all(|record| record.night_only),
        "reason=night_only_flag_on_every_id"
    );
    assert_eq!(
        formal_stealth,
        ids.iter().copied().collect::<Vec<_>>(),
        "reason=stable_entity_id_order"
    );

    // 退化态：只处理第一个登记项（不稳定 / 截断顺序）。
    let mut degenerate = FactionMechanicsState::default();
    degenerate.night_cloak.insert(*ids.iter().next().unwrap());
    for frame in 0..8 {
        degenerate.settle(frame, &constants);
    }
    assert_ne!(formal, degenerate, "reason=degenerate_work_is_detected");
    assert_eq!(degenerate.stealth.len(), 1, "reason=degenerate_settles_one");
    assert!(
        formal.stealth.len() > degenerate.stealth.len(),
        "reason=meta_assertion_has_discriminating_power"
    );
}

/// 反例：U3 判据（四族 × 2 开局 + 2 主力组合）不得退化为恒真集合；
/// 四族席位与每族四类定义段必须各自不同，缺任一族 / 任一段必被检出。
#[test]
fn u3_criteria_are_not_tautological() {
    let slots = FactionSlot::ALL;
    assert_eq!(slots.len(), 4, "reason=four_factions");
    let codes: BTreeSet<u8> = slots.iter().map(|slot| slot.code()).collect();
    assert_eq!(codes.len(), 4, "reason=distinct_faction_codes");
    let classes = ["worker", "hall", "tier2_unit", "hero", "specialty", "tech"];
    let mut all_ids = BTreeSet::new();
    for slot in slots {
        for (offset, class) in classes.iter().enumerate() {
            assert!(!class.is_empty(), "reason=class_name_not_empty");
            assert!(
                all_ids.insert(def_id(slot, offset as u32)),
                "reason=unique_roster_id"
            );
        }
    }
    assert_eq!(all_ids.len(), 24, "reason=four_factions_times_six_classes");
    // 退化态：只做两族必被 U3 判据检出。
    let degenerate: BTreeSet<u32> = slots[..2]
        .iter()
        .flat_map(|slot| (0..6).map(move |offset| def_id(*slot, offset)))
        .collect();
    assert_ne!(
        degenerate, all_ids,
        "reason=two_faction_roster_is_degenerate"
    );
}
