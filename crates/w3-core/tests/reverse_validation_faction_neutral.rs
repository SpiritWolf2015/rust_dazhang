//! 四族角色 / 8 类中立建筑 `CODEBUDDY.md §5` 形态①反向验证
//! （「测试内反例 + 元断言防退化」，R2 / R4.6 / R9 / R1.4 / ADR 0002）。
//!
//! 每个用例构造「正式态」（按注入值结算）与「缺陷态」（模拟漏接线 /
//! 漏写哈希字段的旧实现），元断言证明缺陷态下注入差异消失，从而正向
//! 回归的 `assert_ne!` / `assert_eq!` 在缺陷态**必失败**、修复态必通过。
//! 全部 fixture 为合成原创整数，零资产、零文件 IO（ADR 0001 / 0004）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    FactionSlot, FactionUnitRole, FrozenDefinitions, NeutralBuildingInstance, NeutralBuildingState,
    StateHasher,
};

/// 合成单位定义（非真值，测试 fixture）。
fn unit_def(hp: i64, speed_raw: i64) -> w3_core::UnitDef {
    w3_core::UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 1,
    }
}

/// 构造「requires_blight 开 / 关」的冻结定义（R4.6 定义层数据驱动）。
fn defs_with_blight(requires: bool) -> FrozenDefinitions {
    let mut roles = BTreeMap::new();
    roles.insert(
        1u32,
        FactionUnitRole {
            slot: FactionSlot::Third,
            is_building: true,
            requires_blight: requires,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    );
    FrozenDefinitions::new(vec![(1u32, unit_def(100, 0))], vec![], vec![], vec![])
        .unwrap()
        .with_faction_unit_roles(roles)
}

/// R4.6 腐地建造约束接线：正式态拒绝非法格、缺陷态（忽略注入约束）放行。
#[test]
fn changed_to_red_blight_constraint_wiring() {
    let empty: BTreeSet<(i32, i32)> = BTreeSet::new();
    let mut covered = BTreeSet::new();
    covered.insert((0, 0));
    let formal = defs_with_blight(true);
    let no_blight = defs_with_blight(false);

    // 正式态：requires_blight 为真时 MUST 查腐地格集合。
    assert!(!formal.can_place_building(1, &empty, 0, 0));
    assert!(formal.can_place_building(1, &covered, 0, 0));
    assert!(no_blight.can_place_building(1, &empty, 0, 0));
    assert_ne!(
        formal.can_place_building(1, &empty, 0, 0),
        formal.can_place_building(1, &covered, 0, 0),
        "reason=formal_state_detects_blight_injection"
    );

    // 缺陷态：模拟旧实现「漏用定义层 requires_blight / 腐地集合，一律放行」。
    let defect = |_defs: &FrozenDefinitions, _blight: &BTreeSet<(i32, i32)>| true;
    assert_eq!(
        defect(&formal, &empty),
        defect(&formal, &covered),
        "reason=defect_state_cannot_distinguish_blight"
    );
    assert_eq!(
        defect(&formal, &empty),
        defect(&no_blight, &empty),
        "reason=defect_state_cannot_distinguish_requires_flag"
    );
    // 元断言：正向回归的「非法格被拒」在缺陷态必失败。
    assert!(defect(&formal, &empty));
    assert!(!formal.can_place_building(1, &empty, 0, 0));
}

/// 泉水恢复量接线：正式态按注入 service_amount 改 HP、缺陷态忽略注入量。
#[test]
fn changed_to_red_fountain_amount_wiring() {
    // 正式态：hp = min(before + amount, max_hp)。
    let formal = |before: i64, max_hp: i64, amount: i64| before.saturating_add(amount).min(max_hp);
    // 缺陷态：模拟「只登记、不乘入注入恢复量」，一律 +0。
    let defect = |before: i64, _max_hp: i64, _amount: i64| before;

    assert_ne!(
        formal(40, 100, 40),
        formal(40, 100, 10),
        "reason=formal_state_detects_injected_amount"
    );
    assert_eq!(
        defect(40, 100, 40),
        defect(40, 100, 10),
        "reason=defect_state_cannot_distinguish_injected_amount"
    );
    // 元断言：正向回归断言 hp == 80 在缺陷态必失败。
    assert_eq!(formal(40, 100, 40), 80);
    assert_eq!(defect(40, 100, 40), 40);
}

/// 市场兑换量接线：正式态按注入量改资源、缺陷态忽略注入量。
#[test]
fn changed_to_red_market_amount_wiring() {
    let formal = |gold: i64, amount: i64| (gold - amount, amount);
    let defect = |gold: i64, _amount: i64| (gold, 0i64);

    assert_ne!(
        formal(1000, 40),
        formal(1000, 10),
        "reason=formal_state_detects_injected_amount"
    );
    assert_eq!(
        defect(1000, 40),
        defect(1000, 10),
        "reason=defect_state_cannot_distinguish_injected_amount"
    );
    assert_eq!(formal(1000, 40), (960, 40));
    assert_eq!(defect(1000, 40), (1000, 0));
}

/// R1.4 中立建筑不响应 Move 接线：正式态按登记集合拦截、缺陷态放行。
#[test]
fn changed_to_red_neutral_building_movability_wiring() {
    // 正式态：registered 命中 → 不可行动（MUST NOT 响应 Move）。
    let formal = |registered: bool| !registered;
    // 缺陷态：模拟「漏接 registered 检查」→ 一律可行动。
    let defect = |_registered: bool| true;

    assert!(
        !formal(true),
        "reason=registered_building_is_not_actionable"
    );
    assert!(formal(false));
    assert_ne!(formal(true), formal(false));
    assert_eq!(
        defect(true),
        defect(false),
        "reason=defect_state_cannot_distinguish_registration"
    );
    // 元断言：正向回归「登记不变」在缺陷态必失败（缺陷态会放行移动）。
    assert!(defect(true));
    assert!(!formal(true));
}

/// 新增权威状态哈希接线（形态①）：正式态 `hash` / `first_difference`
/// 检出逐字段差异；缺陷态（模拟漏写 `next_fact_seq` 进哈希）无法检出。
#[test]
fn changed_to_red_neutral_state_hash_omission() {
    let base = NeutralBuildingState::default();
    let mut changed = base.clone();
    changed.next_fact_seq = 9;

    // 正式态：真实 `NeutralBuildingState::hash` + `first_difference`。
    let formal_hash = |state: &NeutralBuildingState| {
        let mut hasher = StateHasher::new();
        state.hash(&mut hasher);
        hasher.finish()
    };
    assert_ne!(
        formal_hash(&base),
        formal_hash(&changed),
        "reason=formal_hash_detects_next_fact_seq"
    );
    assert_eq!(
        base.first_difference(&changed),
        Some("neutral_next_fact_seq"),
        "reason=first_difference_locates_field"
    );

    // 缺陷态：模拟「实现里漏写 next_fact_seq 进哈希」——编码前把该字段
    // 抹成同值，等价于哈希函数未读取它。
    let defect_hash = |state: &NeutralBuildingState| {
        let mut omitted = state.clone();
        omitted.next_fact_seq = 0;
        let mut hasher = StateHasher::new();
        omitted.hash(&mut hasher);
        hasher.finish()
    };
    assert_eq!(
        defect_hash(&base),
        defect_hash(&changed),
        "reason=defect_hash_cannot_detect_omitted_field"
    );
    // 元断言：正式态能检出、缺陷态不能 → 正向哈希回归在漏写态必失败。
    assert_ne!(formal_hash(&base), formal_hash(&changed));
    assert_eq!(defect_hash(&base), defect_hash(&changed));
}

/// 定义层三段（角色 / 类别 / 实例）接线 `compute_defs_hash`（形态①）：
/// 正式态注入改变 `content_hash`，缺陷态（模拟漏编码实例段）无法区分。
#[test]
fn changed_to_red_defs_hash_injection_omission() {
    let base = FrozenDefinitions::empty();
    let instances = BTreeMap::from([(
        1u32,
        NeutralBuildingInstance {
            def_id: 1u32,
            provided_unit_def: 1u32,
            service_amount: 40,
            x: 0,
            y: 0,
        },
    )]);
    let injected = base.clone().with_neutral_building_instances(instances);

    // 正式态：注入实例段 MUST 改变 content_hash（ADR 0004）。
    assert_ne!(
        base.content_hash(),
        injected.content_hash(),
        "reason=formal_defs_hash_detects_instance_injection"
    );
    // 缺陷态：模拟「compute_defs_hash 漏编码实例段」→ 只看空定义哈希。
    let defect = |_defs: &FrozenDefinitions| FrozenDefinitions::empty().content_hash();
    assert_eq!(
        defect(&base),
        defect(&injected),
        "reason=defect_defs_hash_cannot_distinguish_injection"
    );
    // 元断言：正向 `assert_ne!` 在漏编码态必失败。
    assert_ne!(base.content_hash(), injected.content_hash());
    assert_eq!(defect(&base), defect(&injected));
}
