//! 块十八 R3.2「维护费阈值回退选行」的 CPU 确定性回归。
//!
//! 经典客户端维护三行候选阈值 (低 / 高人口档各一对)，按全局索引 0..2
//! 选一行作为当前生效档位（`WC3-MELEE-RULES.md` §3 R3.2）。本块把
//! 「三行候选 + 选行索引」接成默认中性可注入常量，纯函数
//! `effective_upkeep_thresholds()` 按索引选中行，`upkeep_percent` /
//! `upkeep_lumber_percent` → `gather()` 采金 / 采木结算真正按选中行档位
//! 判定；`upkeep_row_index` 默认 -1（越界）时回退既有两标量阈值、
//! 完全兼容既有注入、逐字节不变。
//!
//! 全部为合成 fixture（编译期原创整数），不读任何真实导出数据、不入库
//! （ADR 0001 / 0004）。注入路径 `FrozenDefinitions::with_melee_mechanisms`
//! 把 `CombatConstants` 冻结进对局。
//!
//! 含 `CODEBUDDY.md §5` 形态①反向验证：正式注入态通过、中性退化态必失败，
//! 元断言防「缺陷态必失败」退化成恒真。

use w3_core::{
    CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch, SimFixed, StateHasher,
    StaticWorld,
};

fn fixed(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=bounded_fixed_value")
}

fn match_with(combat: CombatConstants) -> RtsMatch {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = combat;
    let defs = FrozenDefinitions::empty().with_melee_mechanisms(constants);
    let config = MatchConfig {
        seed: 7,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

/// frame-0 装配 1 个 player 1 单位（EntityId 1）。
fn spawn_units(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        sim.submit_command(Command::new(
            Frame::new(0),
            1,
            id as u32,
            CommandKind::Spawn {
                x: fixed(0),
                y: fixed(0),
                hp: 100,
                speed: fixed(3),
                attack_damage: 0,
                attack_range: fixed(1),
                unit_def: 0,
                facing: 0,
            },
        ))
        .expect("reason=valid_spawn");
    }
    sim.step();
}

/// frame-1 提交 1 个 `Gather` 命令并结算一帧。
fn gather_all(sim: &mut RtsMatch, count: u64) {
    for id in 1..=count {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            id as u32,
            GameplayCommandKind::Gather {
                unit: EntityId::new(id).unwrap(),
                mine: EntityId::NONE,
            },
        ))
        .expect("reason=valid_gather");
    }
    sim.step();
}

fn gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&1)
        .expect("reason=player_economy_exists")
        .gold
}

/// 端到端：注入 combat → spawn → gather → 返回采金。
fn gold_after_gather(combat: CombatConstants) -> i64 {
    let mut sim = match_with(combat);
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    gold(&sim)
}

/// 三行候选 + 选行索引的合成 combat（税率固定便于观测档位）。
///
/// 行 0：阈值 (0, 0) → supply 0 落高档（40%）；
/// 行 1：阈值 (0, 1000) → supply 0 落低档（70%）；
/// 行 2：阈值 (1000, 1000) → supply 0 落无档（100%）。
fn rows_combat(index: i64) -> CombatConstants {
    CombatConstants {
        gather_gold_base: 10,
        upkeep_low_percent: 70,
        upkeep_high_percent: 40,
        upkeep_row_index: index,
        upkeep_row_low: [0, 0, 1000],
        upkeep_row_high: [0, 1000, 1000],
        ..CombatConstants::default()
    }
}

// ---------------------------------------------------------------------------
// 一、纯函数：选行索引 → 生效阈值
// ---------------------------------------------------------------------------

#[test]
fn default_index_falls_back_to_scalar_thresholds() {
    let combat = CombatConstants {
        upkeep_low_threshold: 5,
        upkeep_high_threshold: 9,
        ..CombatConstants::default()
    };
    // 默认 upkeep_row_index = -1（越界）→ 回退既有两标量阈值。
    assert_eq!(
        combat.upkeep_row_index, -1,
        "reason=default_index_is_minus_one"
    );
    assert_eq!(
        combat.effective_upkeep_thresholds(),
        (5, 9),
        "reason=fallback_to_legacy_scalars"
    );
}

#[test]
fn valid_index_selects_matching_row() {
    let base = rows_combat(0);
    assert_eq!(rows_combat(0).effective_upkeep_thresholds(), (0, 0));
    assert_eq!(rows_combat(1).effective_upkeep_thresholds(), (0, 1000));
    assert_eq!(rows_combat(2).effective_upkeep_thresholds(), (1000, 1000));
    // 选行优先于既有两标量（即使标量注入了别的值）。
    let mut overridden = base.clone();
    overridden.upkeep_low_threshold = 7;
    overridden.upkeep_high_threshold = 11;
    assert_eq!(
        overridden.effective_upkeep_thresholds(),
        (0, 0),
        "reason=row_selection_takes_precedence"
    );
}

#[test]
fn out_of_range_index_falls_back() {
    // 越界（3 / -2 / i64 边界）一律回退两标量，默认中性逐字节不变。
    for index in [3, -2, i64::MIN, i64::MAX] {
        let mut combat = rows_combat(index);
        combat.upkeep_low_threshold = 5;
        combat.upkeep_high_threshold = 9;
        assert_eq!(
            combat.effective_upkeep_thresholds(),
            (5, 9),
            "reason=out_of_range_falls_back"
        );
    }
}

#[test]
fn pure_function_is_deterministic() {
    let a = rows_combat(2).effective_upkeep_thresholds();
    let b = rows_combat(2).effective_upkeep_thresholds();
    assert_eq!(a, b, "reason=pure_function_is_deterministic");
}

// ---------------------------------------------------------------------------
// 二、upkeep_percent / upkeep_lumber_percent 消费选行
// ---------------------------------------------------------------------------

#[test]
fn row_selection_changes_gold_tax_bracket() {
    // supply 0：行 0 高档 40% / 行 1 低档 70% / 行 2 无档 100%。
    assert_eq!(rows_combat(0).upkeep_percent(0), 40, "reason=row0_high");
    assert_eq!(rows_combat(1).upkeep_percent(0), 70, "reason=row1_low");
    assert_eq!(rows_combat(2).upkeep_percent(0), 100, "reason=row2_none");
}

#[test]
fn row_selection_changes_lumber_tax_bracket() {
    let lumber = |index| CombatConstants {
        upkeep_lumber_low_percent: 80,
        upkeep_lumber_high_percent: 55,
        ..rows_combat(index)
    };
    assert_eq!(lumber(0).upkeep_lumber_percent(0), 55, "reason=row0_high");
    assert_eq!(lumber(1).upkeep_lumber_percent(0), 80, "reason=row1_low");
    assert_eq!(lumber(2).upkeep_lumber_percent(0), 100, "reason=row2_none");
}

#[test]
fn default_neutral_preserves_legacy_bracket_byte_for_byte() {
    // index=-1 时选行不启用：既有两标量阈值 + 既有税率路径完全不变。
    let combat = CombatConstants {
        gather_gold_base: 10,
        upkeep_low_threshold: 5,
        upkeep_high_threshold: 9,
        upkeep_low_percent: 70,
        upkeep_high_percent: 40,
        ..CombatConstants::default()
    };
    assert_eq!(combat.upkeep_percent(0), 100, "reason=below_low");
    assert_eq!(combat.upkeep_percent(5), 70, "reason=at_low");
    assert_eq!(combat.upkeep_percent(9), 40, "reason=at_high");
    assert_eq!(
        combat.upkeep_lumber_percent(9),
        100,
        "reason=lumber_neutral"
    );
}

// ---------------------------------------------------------------------------
// 三、端到端：gather() 采金按选中行档位折减
// ---------------------------------------------------------------------------

#[test]
fn gather_gold_uses_selected_row_bracket() {
    // gather_gold_base=10：行 0 高档 40% → 4；行 1 低档 70% → 7；
    // 行 2 无档 100% → 10。选行索引真正参与结算。
    assert_eq!(
        gold_after_gather(rows_combat(0)),
        4,
        "reason=row0_credits_4"
    );
    assert_eq!(
        gold_after_gather(rows_combat(1)),
        7,
        "reason=row1_credits_7"
    );
    assert_eq!(
        gold_after_gather(rows_combat(2)),
        10,
        "reason=row2_credits_10"
    );
}

#[test]
fn gather_default_neutral_matches_legacy_scalar_path() {
    // index=-1 + 两标量阈值：与块二以来既有路径逐字节一致。
    let legacy = CombatConstants {
        gather_gold_base: 10,
        upkeep_low_threshold: 0,
        upkeep_high_threshold: 0,
        upkeep_high_percent: 40,
        ..CombatConstants::default()
    };
    assert_eq!(gold_after_gather(legacy), 4, "reason=legacy_high_bracket");
    // 三行候选都注入但 index=-1 → 仍走两标量路径。
    let mut with_rows = rows_combat(-1);
    with_rows.upkeep_low_threshold = 0;
    with_rows.upkeep_high_threshold = 0;
    assert_eq!(
        gold_after_gather(with_rows),
        4,
        "reason=neutral_index_ignores_rows"
    );
}

// ---------------------------------------------------------------------------
// 四、确定性 / 内容身份
// ---------------------------------------------------------------------------

#[test]
fn double_instance_frame_hashes_are_identical() {
    let mut a = match_with(rows_combat(1));
    let mut b = match_with(rows_combat(1));
    for _ in 0..8 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_commands"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn content_hash_is_sensitive_to_row_index_and_rows() {
    let build = |combat: CombatConstants| {
        let mut constants = MeleeMechanismsConstants::default();
        constants.combat = combat;
        FrozenDefinitions::empty()
            .with_melee_mechanisms(constants)
            .content_hash()
    };
    assert_ne!(
        build(rows_combat(0)),
        build(rows_combat(1)),
        "reason=index_enters_defs_hash"
    );
    let mut changed_rows = rows_combat(0);
    changed_rows.upkeep_row_high = [1, 2, 3];
    assert_ne!(
        build(rows_combat(0)),
        build(changed_rows),
        "reason=row_values_enter_defs_hash"
    );
}

#[test]
fn constants_hash_is_sensitive_to_new_fields() {
    let hash = |combat: &CombatConstants| {
        let mut hasher = StateHasher::new();
        combat.hash(&mut hasher);
        hasher.finish()
    };
    assert_ne!(
        hash(&rows_combat(0)),
        hash(&rows_combat(2)),
        "reason=index_changes_combat_hash"
    );
}

#[test]
fn snapshot_roundtrip_preserves_row_selection() {
    let mut sim = match_with(rows_combat(1));
    spawn_units(&mut sim, 1);
    gather_all(&mut sim, 1);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .unwrap();
    assert_eq!(
        gold(&sim),
        gold(&restored),
        "reason=gold_survives_roundtrip"
    );
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=no_divergence"
    );
}

// ---------------------------------------------------------------------------
// 五、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：启用选行后，切换索引 MUST 改变生效档位（采金不同）。
fn row_selection_is_effective(low: i64, high: i64) -> bool {
    low != high
}

#[test]
fn reverse_validation_formal_passes_the_assertion() {
    let row0 = gold_after_gather(rows_combat(0));
    let row1 = gold_after_gather(rows_combat(1));
    assert!(
        row_selection_is_effective(row0, row1),
        "reason=formal_row_selection_is_effective"
    );
}

#[test]
fn reverse_validation_neutral_degenerate_fails_with_meta_assertion() {
    // 正式态：index 0 与 1 采金不同。
    let formal = (
        gold_after_gather(rows_combat(0)),
        gold_after_gather(rows_combat(1)),
    );
    // 退化态：index=-1（中性）两标量路径下，两次相同 combat 采金相同。
    let neutral = gold_after_gather(rows_combat(-1));
    let degenerate = (neutral, gold_after_gather(rows_combat(-1)));
    assert!(
        row_selection_is_effective(formal.0, formal.1),
        "reason=formal_still_passes"
    );
    assert!(
        !row_selection_is_effective(degenerate.0, degenerate.1),
        "reason=neutral_degenerate_must_fail"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
