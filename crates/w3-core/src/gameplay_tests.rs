use super::*;

fn unit_def() -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 50,
        speed_raw: 3 << 16,
        damage: 10,
        range_raw: 10 << 16,
        supply: 1,
        train_frames: 5,
    }
}

#[test]
fn duplicate_ids_are_rejected() {
    let result = FrozenDefinitions::new(
        vec![(1, unit_def()), (1, unit_def())],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    assert_eq!(result, Err(DefinitionError::DuplicateId(1)));
}

#[test]
fn content_hash_is_stable_and_content_sensitive() {
    let a =
        FrozenDefinitions::new(vec![(1, unit_def())], Vec::new(), Vec::new(), Vec::new()).unwrap();
    let b =
        FrozenDefinitions::new(vec![(1, unit_def())], Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert_eq!(a.content_hash(), b.content_hash());
    let mut changed = unit_def();
    changed.hp = 200;
    let c = FrozenDefinitions::new(vec![(1, changed)], Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert_ne!(a.content_hash(), c.content_hash());
}

#[test]
fn gameplay_queue_uses_stable_sort_key() {
    let mut queue = GameplayCommandQueue::new();
    queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            2,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        ))
        .unwrap();
    queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            1,
            2,
            GameplayCommandKind::SetAi { enabled: false },
        ))
        .unwrap();
    let due = queue.freeze_frame(Frame::new(1));
    assert_eq!(due[0].player_id, 1);
    assert_eq!(due[1].player_id, 2);
}

/// tasks 6.2：`SeedCreepCamp`（码 14）编码唯一，camp / script 两个字段
/// 均参与哈希；不同语义的命令 MUST NOT 碰撞。
#[test]
fn seed_creep_camp_command_encoding_is_unique() {
    let command = |camp: u32, script: u32| {
        GameplayCommand::new(
            Frame::new(0),
            0,
            1,
            GameplayCommandKind::SeedCreepCamp { camp, script },
        )
    };
    let hash = |cmd: GameplayCommand| {
        let mut queue = GameplayCommandQueue::new();
        queue.submit(cmd).unwrap();
        let mut hasher = StateHasher::new();
        queue.hash(&mut hasher);
        hasher.finish()
    };
    assert_ne!(
        hash(command(1, 41)),
        hash(command(2, 41)),
        "camp must be encoded"
    );
    assert_ne!(
        hash(command(1, 41)),
        hash(command(1, 42)),
        "script must be encoded"
    );
    // 校验覆盖：0 号营地 / 脚本被公开提交入口明确拒绝。
    let mut queue = GameplayCommandQueue::new();
    assert_eq!(
        queue.submit(command(0, 41)),
        Err(GameplayCommandError::InvalidEntity)
    );
    assert_eq!(
        queue.submit(command(1, 0)),
        Err(GameplayCommandError::InvalidEntity)
    );
}

// AI 定义层真值表（`ai-truth-definitions`）回归与形态①反例元断言。
// 同模块外置测试，可直接访问私有 `compute_defs_hash` 与
// `FrozenDefinitions` 私有字段以构造缺陷态等价实现；三类缺陷态
// （注入未进哈希 / 段顺序不稳定 / 伪造常量替代真值）都必须在同一组
// 生产断言下判红，正式实现必判绿（CODEBUDDY.md §5 形态①）。

const UNIT_A: DefId = 7;
const UNIT_B: DefId = 8;
const UPGRADE_A: DefId = 9;
const PRODUCER: DefId = 11;
const UNKNOWN: DefId = 9999;

/// 既有三字段全字段字面量夹具；单位定义复用本文件首部的
/// 七字段全字段字面量 `unit_def()`（模拟下游 crate 零改动编译路径）。
fn upgrade_def() -> UpgradeDef {
    UpgradeDef {
        damage_mod: 1,
        hp_mod: 1,
        research_frames: 30,
    }
}

fn baseline() -> FrozenDefinitions {
    FrozenDefinitions::new(
        vec![(UNIT_A, unit_def()), (UNIT_B, unit_def())],
        Vec::new(),
        Vec::new(),
        vec![(UPGRADE_A, upgrade_def())],
    )
    .expect("truth_tables_tests: reason=baseline_definitions_invalid")
}

fn cost(gold: i64, lumber: i64, food_used: i64, food_made: i64) -> UnitCostDef {
    UnitCostDef {
        gold_cost: gold,
        lumber_cost: lumber,
        food_used,
        food_made,
    }
}

fn unit_costs() -> BTreeMap<DefId, UnitCostDef> {
    [(UNIT_A, cost(90, 0, 1, 0)), (UNIT_B, cost(160, 60, 0, 12))]
        .into_iter()
        .collect()
}

fn upgrade_costs() -> BTreeMap<DefId, UpgradeCostDef> {
    [(
        UPGRADE_A,
        UpgradeCostDef {
            gold_cost_base: 150,
            lumber_cost_base: 100,
            required_tier: Some(TownHallTier::T2),
        },
    )]
    .into_iter()
    .collect()
}

fn production_options() -> BTreeMap<DefId, BTreeSet<DefId>> {
    [(PRODUCER, [UNIT_A, UNIT_B].into_iter().collect())]
        .into_iter()
        .collect()
}

fn injected() -> FrozenDefinitions {
    baseline()
        .with_unit_costs(unit_costs())
        .with_upgrade_costs(upgrade_costs())
        .with_production_options(production_options())
}

/// 按公开 getter 独立复现 `0xA2` 尾段的契约编码，用于核对 tag / 稳定序 /
/// 显式小端；不读取 `hash_defs_truth_tail` 的内部实现细节。
fn encode_contract(hasher: &mut StateHasher, defs: &FrozenDefinitions) {
    hasher.write_u8(0xA2);
    let units = defs.unit_costs();
    hasher.write_u64(units.len() as u64);
    for (&id, value) in units {
        hasher.write_u32(id);
        hasher.write_i64(value.gold_cost);
        hasher.write_i64(value.lumber_cost);
        hasher.write_i64(value.food_used);
        hasher.write_i64(value.food_made);
    }
    let upgrades = defs.upgrade_costs();
    hasher.write_u64(upgrades.len() as u64);
    for (&id, value) in upgrades {
        hasher.write_u32(id);
        hasher.write_i64(value.gold_cost_base);
        hasher.write_i64(value.lumber_cost_base);
        hasher.write_u8(value.required_tier.map_or(0, TownHallTier::code));
    }
    let options = defs.production_options();
    hasher.write_u64(options.len() as u64);
    for (&producer, units) in options {
        hasher.write_u32(producer);
        hasher.write_u64(units.len() as u64);
        for &unit in units {
            hasher.write_u32(unit);
        }
    }
}

/// 缺陷态①：清空三张注入表后重算，等价于 `compute_defs_hash` 漏写尾段。
fn defective_hash_without_truth_tail(defs: &FrozenDefinitions) -> u64 {
    let mut stripped = defs.clone();
    stripped.truth = AiTruthDefinitions::default();
    compute_defs_hash(&stripped)
}

/// 缺陷态②：按 `Vec` 插入序编码单位造价表（段顺序不稳定）。
fn defective_unordered_tail(entries: &[(DefId, UnitCostDef)]) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u8(0xA2);
    hasher.write_u64(entries.len() as u64);
    for &(id, value) in entries {
        hasher.write_u32(id);
        hasher.write_i64(value.gold_cost);
        hasher.write_i64(value.lumber_cost);
        hasher.write_i64(value.food_used);
        hasher.write_i64(value.food_made);
    }
    hasher.write_u64(0);
    hasher.write_u64(0);
    hasher.finish()
}

/// 缺陷态③：用编译期伪造常量（全 0 / `None`）替代运行时注入真值。
fn fabricated_unit_cost() -> UnitCostDef {
    UnitCostDef::default()
}

/// 缺陷态③：科技侧的伪造常量。
fn fabricated_upgrade_cost() -> UpgradeCostDef {
    UpgradeCostDef::default()
}

#[test]
fn truth_injection_changes_defs_hash_and_repeats_byte_for_byte() {
    let base = baseline();
    let a = injected();
    let b = injected();
    assert_eq!(
        a.content_hash(),
        b.content_hash(),
        "reason=repeat_injection_not_stable"
    );
    assert_eq!(
        a.content_hash(),
        compute_defs_hash(&a),
        "reason=cached_defs_hash_mismatch"
    );
    assert_ne!(
        base.content_hash(),
        a.content_hash(),
        "reason=injection_not_hashed"
    );

    // 三张表各自独立改变内容身份，互不混淆。
    let only_units = baseline().with_unit_costs(unit_costs());
    let only_upgrades = baseline().with_upgrade_costs(upgrade_costs());
    let only_options = baseline().with_production_options(production_options());
    assert_ne!(base.content_hash(), only_units.content_hash());
    assert_ne!(base.content_hash(), only_upgrades.content_hash());
    assert_ne!(base.content_hash(), only_options.content_hash());
    assert_ne!(only_units.content_hash(), only_upgrades.content_hash());
    assert_ne!(only_units.content_hash(), only_options.content_hash());
    assert_ne!(only_upgrades.content_hash(), only_options.content_hash());
    assert_ne!(a.content_hash(), only_units.content_hash());
    assert_ne!(a.content_hash(), only_upgrades.content_hash());
    assert_ne!(a.content_hash(), only_options.content_hash());
}

#[test]
fn empty_truth_tables_keep_byte_chain_and_nonempty_tail_is_stable() {
    let base = baseline();
    let empty_injected = base
        .clone()
        .with_unit_costs(BTreeMap::new())
        .with_upgrade_costs(BTreeMap::new())
        .with_production_options(BTreeMap::new());
    assert_eq!(
        base.content_hash(),
        empty_injected.content_hash(),
        "reason=empty_tables_changed_defs_hash"
    );
    assert_eq!(
        FrozenDefinitions::empty().content_hash(),
        compute_defs_hash(&FrozenDefinitions::empty()),
        "reason=empty_defs_cached_hash_mismatch"
    );

    // 空表尾段一个字节都不写；非空尾段与公开 getter 契约编码一致。
    let mut empty_tail = StateHasher::new();
    truth_tables::hash_defs_truth_tail(&mut empty_tail, &base.truth);
    assert_eq!(
        empty_tail.finish(),
        StateHasher::new().finish(),
        "reason=empty_tail_wrote_bytes"
    );
    let good = injected();
    let mut formal_tail = StateHasher::new();
    truth_tables::hash_defs_truth_tail(&mut formal_tail, &good.truth);
    let mut contract_tail = StateHasher::new();
    encode_contract(&mut contract_tail, &good);
    assert_eq!(
        formal_tail.finish(),
        contract_tail.finish(),
        "reason=tail_encoding_violates_contract"
    );

    // 两种插入顺序（含逆序）必须得到同一内容身份。
    let forward = [(UNIT_A, cost(90, 0, 1, 0)), (UNIT_B, cost(160, 60, 0, 12))];
    let backward = [(UNIT_B, cost(160, 60, 0, 12)), (UNIT_A, cost(90, 0, 1, 0))];
    let formal_a = baseline().with_unit_costs(forward.into_iter().collect());
    let formal_b = baseline().with_unit_costs(backward.into_iter().collect());
    assert_eq!(
        formal_a.content_hash(),
        formal_b.content_hash(),
        "reason=formal_hash_depends_on_insertion_order"
    );
    assert_ne!(
        formal_a.content_hash(),
        base.content_hash(),
        "reason=nonempty_tail_not_appended"
    );
}

#[test]
fn truth_getters_match_injected_values_and_none_for_unknown_ids() {
    let defs = injected();
    assert_eq!(defs.unit_costs(), &unit_costs());
    assert_eq!(defs.unit_cost(UNIT_A), Some(cost(90, 0, 1, 0)));
    assert_eq!(defs.unit_cost(UNIT_B), Some(cost(160, 60, 0, 12)));
    assert_eq!(defs.unit_cost(UNKNOWN), None, "reason=unknown_id_fell_back");
    assert_eq!(defs.upgrade_costs(), &upgrade_costs());
    assert_eq!(
        defs.upgrade_cost(UPGRADE_A),
        Some(UpgradeCostDef {
            gold_cost_base: 150,
            lumber_cost_base: 100,
            required_tier: Some(TownHallTier::T2),
        })
    );
    assert_eq!(
        defs.upgrade_cost(UNKNOWN),
        None,
        "reason=unknown_id_fell_back"
    );
    assert_eq!(defs.production_options(), &production_options());
    let expected: BTreeSet<DefId> = [UNIT_A, UNIT_B].into_iter().collect();
    assert_eq!(defs.produced_units(PRODUCER), Some(&expected));
    assert_eq!(
        defs.produced_units(UNKNOWN),
        None,
        "reason=unknown_id_fell_back"
    );
    assert!(defs.can_produce(PRODUCER, UNIT_A));
    assert!(defs.can_produce(PRODUCER, UNIT_B));
    assert!(!defs.can_produce(PRODUCER, UNKNOWN));
    assert!(!defs.can_produce(UNKNOWN, UNIT_A));

    // 未注入实例：空表 / `None`，不臆造真值。
    let base = baseline();
    assert!(base.unit_costs().is_empty());
    assert!(base.upgrade_costs().is_empty());
    assert!(base.production_options().is_empty());
    assert_eq!(base.unit_cost(UNIT_A), None);
    assert_eq!(base.upgrade_cost(UPGRADE_A), None);
    assert!(!base.can_produce(PRODUCER, UNIT_A));

    // 既有 hero / altar / town_hall / tier 只读 getter 逐项一致，
    // 供后续决策器与真值表组合消费（本批不改其语义）。
    let registered = baseline()
        .with_hero_revive(
            SYNTHETIC_REVIVE_CONSTANTS,
            [PRODUCER].into_iter().collect(),
            [UNIT_A].into_iter().collect(),
        )
        .with_town_hall_upgrade(
            SYNTHETIC_TOWN_HALL_CONSTANTS,
            [PRODUCER].into_iter().collect(),
            [(UPGRADE_A, TownHallTier::T2)].into_iter().collect(),
        );
    assert!(registered.is_altar(PRODUCER));
    assert!(!registered.is_altar(UNKNOWN));
    assert!(registered.is_hero(UNIT_A));
    assert!(!registered.is_hero(UNKNOWN));
    assert!(registered.is_town_hall(PRODUCER));
    assert!(!registered.is_town_hall(UNKNOWN));
    assert_eq!(
        registered.tier_requirement(UPGRADE_A),
        Some(TownHallTier::T2)
    );
    assert_eq!(registered.tier_requirement(UNIT_A), None);
    assert_ne!(
        registered.content_hash(),
        base.content_hash(),
        "reason=category_registration_not_hashed"
    );
}

#[test]
fn reverse_validation_defective_states_fail_the_same_assertions() {
    let base = baseline();
    let good = injected();

    // ① 注入未进哈希：缺陷态必与未注入基线折叠，正式态必可分辨。
    assert_eq!(
        defective_hash_without_truth_tail(&good),
        base.content_hash(),
        "reason=defective_state_must_equal_uninjected_baseline"
    );
    assert_eq!(
        defective_hash_without_truth_tail(&good),
        defective_hash_without_truth_tail(&base),
        "reason=defective_state_must_collide"
    );
    assert_ne!(
        defective_hash_without_truth_tail(&good),
        good.content_hash(),
        "reason=formal_hash_must_append_truth_tail"
    );

    // ② 段顺序不稳定：缺陷态必随插入序变化，正式态必与插入序无关。
    let forward = [(UNIT_A, cost(90, 0, 1, 0)), (UNIT_B, cost(160, 60, 0, 12))];
    let backward = [(UNIT_B, cost(160, 60, 0, 12)), (UNIT_A, cost(90, 0, 1, 0))];
    assert_ne!(
        defective_unordered_tail(&forward),
        defective_unordered_tail(&backward),
        "reason=defective_state_must_be_order_sensitive"
    );
    let formal_a = base.clone().with_unit_costs(forward.into_iter().collect());
    let formal_b = base.clone().with_unit_costs(backward.into_iter().collect());
    assert_eq!(
        formal_a.content_hash(),
        formal_b.content_hash(),
        "reason=formal_hash_must_be_order_independent"
    );
    assert_ne!(
        formal_a.content_hash(),
        defective_unordered_tail(&forward),
        "reason=defective_tail_must_not_impersonate_formal_hash"
    );

    // ③ 伪造常量替代真值：getter 必返回注入真值、未知键必 `None`，
    // 伪常量注入的内容身份必与真值注入不同。
    assert_eq!(good.unit_cost(UNIT_A), Some(cost(90, 0, 1, 0)));
    assert_ne!(
        good.unit_cost(UNIT_A),
        Some(fabricated_unit_cost()),
        "reason=getter_must_not_fabricate_constant"
    );
    assert_eq!(
        good.unit_cost(UNKNOWN),
        None,
        "reason=unknown_id_must_not_fall_back_to_constant"
    );
    assert_ne!(
        good.upgrade_cost(UPGRADE_A),
        Some(fabricated_upgrade_cost()),
        "reason=getter_must_not_fabricate_constant"
    );
    let forged = base
        .clone()
        .with_unit_costs([(UNIT_A, fabricated_unit_cost())].into_iter().collect())
        .with_upgrade_costs(
            [(UPGRADE_A, fabricated_upgrade_cost())]
                .into_iter()
                .collect(),
        );
    assert_ne!(
        forged.content_hash(),
        good.content_hash(),
        "reason=forged_constants_must_not_match_truth_identity"
    );
    assert_ne!(
        forged.content_hash(),
        base.content_hash(),
        "reason=zero_valued_nonempty_table_must_still_change_identity"
    );
}
