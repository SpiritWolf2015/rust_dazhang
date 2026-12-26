//! 表现层只读派生回归（R2 / R9 / R10.5 / ADR 0002）。
//!
//! 证明 `derive_faction_neutral_view` 从注入的 `FrozenDefinitions` 四族角色 /
//! 8 类中立建筑类别派生计数，且 MUST NOT 反写权威状态 / 不改状态哈希 /
//! 不进快照。全部为合成 fixture、零资产、零文件 IO、不开 GPU 窗口。

use std::collections::BTreeMap;

use w3_client::melee::defs::{FactionNeutralView, derive_faction_neutral_view};
use w3_core::{
    FactionSlot, FactionUnitRole, FrozenDefinitions, MatchConfig, NeutralBuildingKind, RtsMatch,
    StaticWorld,
};

fn role(slot: FactionSlot) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building: false,
        requires_blight: false,
        uprootable: false,
        is_worker: false,
        is_undead: false,
    }
}

/// 注入四族角色 + 8 类中立建筑类别，派生视图计数 MUST 精确对齐
/// `FactionSlot::ALL` 四席位与 `NeutralBuildingKind::ALL` 八类。
#[test]
fn derive_faction_neutral_view_counts_injected_definitions() {
    let mut roles = BTreeMap::new();
    let slots = FactionSlot::ALL;
    // 第一席 2 条、第二席 1 条、第三席 3 条、第四席 1 条 + Neutral 1 条。
    for (index, def_id) in [10u32, 11, 20, 30, 31, 32, 40, 99].iter().enumerate() {
        let slot = if index < 2 {
            slots[0]
        } else if index == 2 {
            slots[1]
        } else if index < 6 {
            slots[2]
        } else if index == 6 {
            slots[3]
        } else {
            FactionSlot::Neutral
        };
        roles.insert(*def_id, role(slot));
    }
    let mut categories = BTreeMap::new();
    for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
        categories.insert(500u32 + index as u32, *kind);
        // 第 1 类额外再登记一条，验证按类别聚合（非按 DefId 计数）。
        if index == 0 {
            categories.insert(600, *kind);
        }
    }

    let defs = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .unwrap()
        .with_faction_unit_roles(roles)
        .with_neutral_buildings(categories);
    let view = derive_faction_neutral_view(&defs);

    assert_eq!(view.seats, [2, 1, 3, 1], "reason=four_seat_counts");
    assert_eq!(view.role_total, 8, "reason=role_total");
    assert_eq!(
        view.neutral_buildings,
        [2, 1, 1, 1, 1, 1, 1, 1],
        "reason=eight_category_counts"
    );
    assert_eq!(view.neutral_total, 9, "reason=neutral_total");
}

/// 只读派生 MUST NOT 反写权威状态：对同一份 defs 派生前后
/// `content_hash` / 对局状态哈希 / 快照逐字节不变（R10.5 / ADR 0002）。
#[test]
fn derive_faction_neutral_view_does_not_mutate_authoritative_state() {
    let mut roles = BTreeMap::new();
    roles.insert(1u32, role(FactionSlot::Third));
    let mut categories = BTreeMap::new();
    categories.insert(2u32, NeutralBuildingKind::Fountain);
    let defs = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .unwrap()
        .with_faction_unit_roles(roles)
        .with_neutral_buildings(categories);
    let defs_hash_before = defs.content_hash();

    let content = defs.content_hash();
    let sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs.clone(),
    );
    let hash_before = sim.compute_state_hash();
    let snapshot_before = sim.capture_snapshot();

    // 表现层只读派生（可重复调用、结果稳定）。
    let first = derive_faction_neutral_view(&defs);
    let second = derive_faction_neutral_view(&defs);
    assert_eq!(first, second, "reason=pure_derivation");
    assert_ne!(first.role_total, 0, "reason=injection_is_visible");

    assert_eq!(
        defs.content_hash(),
        defs_hash_before,
        "reason=defs_not_mutated"
    );
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "reason=state_hash_unchanged"
    );
    assert_eq!(
        sim.capture_snapshot(),
        snapshot_before,
        "reason=snapshot_unchanged"
    );
}

/// 编译期契约：四席位 / 8 类与内核枚举对齐（同 FOUR_RACE_ABILITY_CATALOG）；
/// 无注入（合成 fixture）派生全 0 视图。
#[test]
fn faction_neutral_view_dimensions_match_core_enums() {
    let empty = derive_faction_neutral_view(&FrozenDefinitions::empty());
    assert_eq!(empty.seats.len(), FactionSlot::ALL.len());
    assert_eq!(
        empty.neutral_buildings.len(),
        NeutralBuildingKind::ALL.len()
    );
    assert_eq!(
        empty,
        FactionNeutralView::default(),
        "reason=empty_defs_zero_view"
    );
}
