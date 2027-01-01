//! `ai_decision_pass` 回归测试（同模块外置，守单文件代码预算）。
//!
//! 全部经 `with_ai_difficulty` → `create_with_definitions` → `submit_*` →
//! `step()` → `capture_snapshot()` 生产接缝，不旁路写权威状态；覆盖注入态
//! 三档稳定序 / 双实例逐帧一致、未注入态中性 `Gather` 回落逐字节不变与
//! 形态①反例元断言（`CODEBUDDY.md §5` / ADR 0002 / ADR 0004 / R12.7）。

use std::collections::BTreeMap;

use super::*;
use crate::ability_system::FactionSlot;
use crate::ai_difficulty_rules::MELEE_NORMAL;
use crate::faction_neutral::FactionUnitRole;
use crate::gameplay::GameplayCommandQueue;

/// 推进帧数：覆盖三档多次决策日程与波次周期。
const ADVANCE_FRAMES: u64 = 35;
/// 三档按难度码升序。
const TIERS: [AiDifficulty; 3] = [
    AiDifficulty::Newbie,
    AiDifficulty::Normal,
    AiDifficulty::Insane,
];

fn defs(difficulty: Option<AiDifficulty>) -> FrozenDefinitions {
    // 四族策略按 census 的冻结角色登记派生真实族码，不靠席位号合成族码。
    let roles = BTreeMap::from([(
        0u32,
        FactionUnitRole {
            slot: FactionSlot::First,
            is_building: false,
            requires_blight: false,
            uprootable: false,
            is_worker: true,
            is_undead: false,
        },
    )]);
    let base = FrozenDefinitions::empty().with_faction_unit_roles(roles);
    match difficulty {
        Some(tier) => base.with_ai_difficulty(tier),
        None => base,
    }
}

fn config(frozen: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: frozen.content_hash(),
    }
}

fn spawn(owner: u8, sequence: u32, x: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(0).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn set_ai(player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 三席开局 + 单目标 `SetAi` 生产夹具（与前序注入测试同款）。
fn make(difficulty: Option<AiDifficulty>) -> RtsMatch {
    let frozen = defs(difficulty);
    let mut sim =
        RtsMatch::create_with_definitions(config(&frozen), StaticWorld::default(), frozen);
    for (index, owner) in [1u8, 2, 3].into_iter().enumerate() {
        sim.submit_command(spawn(owner, index as u32 + 1, index as i64))
            .unwrap();
    }
    sim.submit_gameplay_command(set_ai(2, 1)).unwrap();
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 纯函数编排夹具：稳定 `EntityId` / `DefId` 序，不依赖真实导出表。
///
/// 无角色 / 造价 / 生产选项真值，故四族建造表判据显式不产出（不回落形状表）；
/// v32 真实树木资源点与经济采集切分仍按既有口径产出。
fn fixture_view() -> DecisionView {
    let producers = vec![
        (EntityId::new(1).expect("reason=positive_entity_id"), 0u32),
        (EntityId::new(2).expect("reason=positive_entity_id"), 0u32),
    ];
    DecisionView {
        workers: (1..=8)
            .map(|value| {
                (
                    EntityId::new(value).expect("reason=positive_entity_id"),
                    0u32,
                )
            })
            .collect(),
        gold_mines: Vec::new(),
        // v32：冻结定义层判据筛出的真实树木资源点（稳定 `EntityId` 序）。
        lumber_trees: vec![
            EntityId::new(90).expect("reason=positive_entity_id"),
            EntityId::new(91).expect("reason=positive_entity_id"),
        ],
        damaged_buildings: Vec::new(),
        bound_gold_workers: Vec::new(),
        harvesting_workers: Vec::new(),
        wave_id: 1,
        captain: super::captain::CaptainDecisionView::default(),
        build_input: BuildLoopInput {
            census: rebuild_census(&producers, &FrozenDefinitions::empty()),
            budget: BuildBudget::default(),
            producers,
            cells: Vec::new(),
            town_hall_tier: TownHallTier::T1,
            research: Default::default(),
        },
        // 无英雄 / 祭坛 / 兵营 / 技能点真值时训练链显式不产出。
        training: TrainingView::default(),
    }
}

/// 稳定序判据：pass 序号非降、无未知变体、全部为内部命令。
fn pass_order_is_stable(commands: &[GameplayCommand]) -> bool {
    commands
        .iter()
        .map(|command| pass_tag(&command.kind))
        .collect::<Vec<u8>>()
        .windows(2)
        .all(|w| w[0] != 0 && w[1] != 0 && w[0] <= w[1])
        && commands.iter().all(|command| {
            command.arrival() == 0 && command.sequence == 0 && pass_tag(&command.kind) != 0
        })
}

/// 队列判据：决策 MUST NOT 写回命令队列 / 注入帧流。
fn queue_is_clean(pending: &[GameplayCommand]) -> bool {
    pending.is_empty()
}

/// 未注入态判据：身份中性、中性 10 帧日程、中性 `Gather` 仍在结算。
fn neutral_is_unchanged(
    getter: Option<AiDifficulty>,
    defs_hash: u64,
    neutral_hash: u64,
    period: u32,
    next_frame: u64,
) -> bool {
    getter.is_none() && defs_hash == neutral_hash && period == 10 && next_frame == 10
}

/// 注入态三档决策命令按稳定序产出，双实例逐帧哈希 / 快照一致。
#[test]
fn injected_tiers_emit_stable_commands_and_twins_agree() {
    assert_eq!(DECISION_PASS_ORDER.len(), 6, "reason=six_stable_passes");
    assert_eq!(
        DECISION_PASS_ORDER[0], "economy_repair",
        "reason=repair_first"
    );
    assert_eq!(DECISION_PASS_ORDER[5], "casting", "reason=casting_last");
    assert!(
        casting_pass_is_legality_first(),
        "reason=legality_gate_first"
    );
    let view = fixture_view();
    let mut counts = Vec::new();
    for tier in TIERS {
        let frozen = defs(Some(tier));
        let frame = Frame::new(0);
        let left = decision_commands(&frozen, frame, 2, &view);
        let right = decision_commands(&frozen, frame, 2, &view);
        assert_eq!(left, right, "reason=pure_function_is_deterministic");
        assert!(!left.is_empty(), "reason=injected_tier_must_emit_commands");
        assert!(
            pass_order_is_stable(&left),
            "reason=pass_order_must_be_stable"
        );
        assert!(
            left.iter()
                .all(|command| command.player_id == 2 && command.execute_frame == frame),
            "reason=internal_commands_are_frozen_to_target_and_frame"
        );
        counts.push(left.len());

        let mut a = make(Some(tier));
        let mut b = make(Some(tier));
        for _ in 0..ADVANCE_FRAMES {
            a.step();
            b.step();
            assert_eq!(
                a.compute_state_hash(),
                b.compute_state_hash(),
                "reason=interleaved_state_hash_must_agree"
            );
        }
        let snap_a = a.capture_snapshot();
        let snap_b = b.capture_snapshot();
        assert_eq!(snap_a, snap_b, "reason=interleaved_snapshot_must_agree");
        assert_eq!(
            snap_a.defs_hash,
            frozen.content_hash(),
            "reason=defs_hash_header_is_injection_sensitive"
        );
        assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
        assert!(
            snap_a.gameplay.commands.pending().is_empty(),
            "reason=decisions_must_not_write_back_to_command_queue"
        );
        assert_eq!(
            snap_a.gameplay.ai.first_difference(&snap_b.gameplay.ai),
            None,
            "reason=no_first_difference_between_twins"
        );
    }
    assert!(
        counts[0] < counts[1] && counts[1] < counts[2],
        "reason=three_tiers_must_differ_by_shape_tables"
    );
    assert_eq!(
        difficulty_rule(MELEE_NORMAL).map(|rule| rule.max_upgrade_rank),
        Some(2),
        "reason=normal_is_the_middle_baseline"
    );
}

/// 未注入态整条路径不存在：中性 `Gather` 回落与 golden hash 口径逐字节不变。
#[test]
fn neutral_fallback_is_byte_identical() {
    let frozen = defs(None);
    let view = fixture_view();
    assert_eq!(frozen.ai_difficulty(), None, "reason=neutral_getter");
    assert!(
        decision_commands(&frozen, Frame::new(0), 2, &view).is_empty(),
        "reason=none_state_has_no_decision_commands"
    );
    let mut neutral = make(None);
    assert!(
        !run_decision_pass(&mut neutral, Frame::new(0), 2),
        "reason=none_state_does_not_take_over_the_frame"
    );
    let mut left = make(None);
    let mut right = make(None);
    advance(&mut left, 1);
    advance(&mut right, 1);
    let first = left.capture_snapshot();
    assert!(
        neutral_is_unchanged(
            frozen.ai_difficulty(),
            first.defs_hash,
            frozen.content_hash(),
            first.gameplay.ai.decision_period,
            first.gameplay.ai.next_decision_frame,
        ),
        "reason=legacy_schedule_and_identity_must_hold"
    );
    advance(&mut left, ADVANCE_FRAMES - 1);
    advance(&mut right, ADVANCE_FRAMES - 1);
    let snap_a = left.capture_snapshot();
    let snap_b = right.capture_snapshot();
    assert_eq!(snap_a, snap_b, "reason=interleaved_neutral_snapshot");
    assert_eq!(snap_a.defs_hash, frozen.content_hash(), "reason=defs_hash");
    assert_eq!(snap_a.version, SNAPSHOT_VERSION, "reason=no_version_bump");
    assert_eq!(SNAPSHOT_VERSION, 33, "reason=version_stays_29");
    assert!(
        snap_a.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_script_decision_items"
    );
    assert!(
        snap_a.gameplay.commands.pending().is_empty(),
        "reason=neutral_queue_stays_clean"
    );
    let gathered: Vec<(u64, i64)> = snap_a
        .positions
        .iter()
        .map(|record| (record.entity, record.gameplay.gathered))
        .collect();
    assert!(
        gathered.iter().any(|(_, count)| *count > 0),
        "reason=neutral_gather_still_settles"
    );
}

/// 反向验证（改坏验红）形态①：决策写回队列 / 顺序不稳定 /
/// 未注入态被改写三类缺陷态必判红，修复态必判绿。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let frozen = defs(Some(AiDifficulty::Insane));
    let view = fixture_view();
    let fixed = decision_commands(&frozen, Frame::new(0), 2, &view);
    assert!(pass_order_is_stable(&fixed), "reason=fixed_state_must_pass");

    // 缺陷态①：决策命令被写回命令队列（进 CommandBatch / 回放字节）。
    let mut queue = GameplayCommandQueue::new();
    queue
        .submit(*fixed.first().expect("reason=fixed_commands_non_empty"))
        .expect("reason=valid_internal_command");
    assert!(
        !queue_is_clean(queue.pending()),
        "reason=queue_writeback_defect_must_be_non_trivial"
    );
    assert!(
        !queue_is_clean(queue.pending()) && fixed.iter().all(|command| command.arrival() == 0),
        "reason=internal_commands_must_stay_out_of_the_queue"
    );
    let mut twin = make(Some(AiDifficulty::Insane));
    advance(&mut twin, ADVANCE_FRAMES);
    let snapshot = twin.capture_snapshot();
    assert!(
        queue_is_clean(snapshot.gameplay.commands.pending()),
        "reason=fixed_state_queue_is_clean"
    );

    // 缺陷态②：pass 顺序不稳定（反转命令序列）。
    let mut reversed = fixed.clone();
    reversed.reverse();
    assert_ne!(reversed, fixed, "reason=reversal_defect_is_non_trivial");
    // v33 形态①：正式态不再有 `SpawnWave` 计数器；把它接回首部即
    // 破坏六段稳定 pass 顺序，MUST 被同一稳定序判据判红。
    assert!(
        !fixed
            .iter()
            .any(|command| matches!(command.kind, GameplayCommandKind::SpawnWave { .. })),
        "reason=spawn_wave_counter_is_removed"
    );
    let mut shape_table_return = fixed.clone();
    shape_table_return.insert(
        0,
        internal_command(
            Frame::new(0),
            2,
            GameplayCommandKind::SpawnWave { id: 1, period: 30 },
        ),
    );
    assert!(
        !pass_order_is_stable(&shape_table_return),
        "reason=unstable_order_defect_must_be_rejected"
    );
    assert_eq!(
        DECISION_PASS_ORDER[1], "economy_harvest",
        "reason=stable_table"
    );

    // 缺陷态③：未注入态被按 Insane 档改写（身份 / 日程 / 中性回落）。
    let neutral = defs(None);
    let defect_rewritten = neutral.clone().with_ai_difficulty(AiDifficulty::Insane);
    assert_ne!(
        defect_rewritten.content_hash(),
        neutral.content_hash(),
        "reason=neutral_rewrite_defect_is_non_trivial"
    );
    assert_eq!(
        defect_rewritten.ai_difficulty(),
        Some(AiDifficulty::Insane),
        "reason=defect_fixture_must_actually_rewrite"
    );
    let mut plain = make(None);
    advance(&mut plain, 1);
    let first = plain.capture_snapshot();
    assert!(
        neutral_is_unchanged(
            neutral.ai_difficulty(),
            first.defs_hash,
            neutral.content_hash(),
            first.gameplay.ai.decision_period,
            first.gameplay.ai.next_decision_frame,
        ),
        "reason=fixed_neutral_state_must_pass"
    );
    assert!(
        !neutral_is_unchanged(
            defect_rewritten.ai_difficulty(),
            defect_rewritten.content_hash(),
            neutral.content_hash(),
            4,
            4,
        ),
        "reason=neutral_rewrite_defect_must_be_rejected"
    );
}

/// 真值注入夹具：角色 / 类别 / 造价 / 生产选项 / tier 全为合成原创整数。
fn build_truth_defs() -> FrozenDefinitions {
    use crate::ability_system::FactionSlot;
    use crate::faction_neutral::FactionUnitRole;
    use crate::gameplay::{TownHallConstants, UnitCostDef, UnitDef, UpgradeCostDef};
    let ids = [7u32, 9, 11, 12, 13, 14];
    let units: Vec<(DefId, UnitDef)> = ids
        .iter()
        .map(|&id| {
            (
                id,
                UnitDef {
                    hp: 100,
                    mana: 0,
                    speed_raw: 1 << 16,
                    damage: 1,
                    range_raw: 1 << 16,
                    supply: 1,
                    train_frames: 1,
                },
            )
        })
        .collect();
    let roles: std::collections::BTreeMap<DefId, FactionUnitRole> = ids
        .iter()
        .map(|&id| {
            let is_building = id != 7 && id != 12;
            (
                id,
                FactionUnitRole {
                    slot: FactionSlot::First,
                    is_building,
                    requires_blight: false,
                    uprootable: false,
                    is_worker: id == 7,
                    is_undead: false,
                },
            )
        })
        .collect();
    let costs: std::collections::BTreeMap<DefId, UnitCostDef> = ids
        .iter()
        .map(|&id| {
            (
                id,
                UnitCostDef {
                    gold_cost: 0,
                    lumber_cost: 0,
                    food_used: 0,
                    food_made: if id == 13 { 5 } else { 0 },
                },
            )
        })
        .collect();
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_hero_revive(
            crate::gameplay::SYNTHETIC_REVIVE_CONSTANTS,
            std::collections::BTreeSet::from([11u32]),
            std::collections::BTreeSet::from([12u32]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            std::collections::BTreeSet::from([9u32]),
            // 伞 change 第 7 项：真值升级行必须登记进 tier 需求链，
            // 空链按显式拒单处理；T2 解锁项驱动主城逐级升级。
            std::collections::BTreeMap::from([
                (9001u32, TownHallTier::T1),
                (13u32, TownHallTier::T2),
            ]),
        )
        .with_unit_costs(costs)
        .with_upgrade_costs(std::collections::BTreeMap::from([(
            9001u32,
            UpgradeCostDef {
                gold_cost_base: 0,
                lumber_cost_base: 0,
                required_tier: None,
            },
        )]))
        .with_production_options(std::collections::BTreeMap::from([
            (7u32, std::collections::BTreeSet::from([9u32, 11, 13, 14])),
            (9u32, std::collections::BTreeSet::from([7u32])),
            (11u32, std::collections::BTreeSet::from([12u32])),
            (14u32, std::collections::BTreeSet::from([12u32])),
        ]))
        .with_ai_difficulty(AiDifficulty::Insane)
}

/// 真值注入态的决策投影：census 真实族码 + 稳定 `EntityId` / 整数格序。
fn truth_view(defs: &FrozenDefinitions) -> DecisionView {
    let producers = vec![
        (EntityId::new(1).expect("reason=positive_entity_id"), 9u32),
        (EntityId::new(2).expect("reason=positive_entity_id"), 7u32),
        (EntityId::new(3).expect("reason=positive_entity_id"), 11u32),
    ];
    DecisionView {
        workers: Vec::new(),
        gold_mines: Vec::new(),
        lumber_trees: Vec::new(),
        damaged_buildings: Vec::new(),
        bound_gold_workers: Vec::new(),
        harvesting_workers: Vec::new(),
        wave_id: 1,
        captain: super::captain::CaptainDecisionView::default(),
        build_input: BuildLoopInput {
            census: rebuild_census(&producers, defs),
            budget: BuildBudget {
                gold: 100,
                lumber: 100,
                supply_used: 0,
                supply_cap: 100,
            },
            producers,
            cells: vec![(2, 0), (0, 2)],
            town_hall_tier: TownHallTier::T1,
            research: Default::default(),
        },
        training: TrainingView::default(),
    }
}

/// 建造 pass 只发冻结真值驱动的命令，且只到整数帧周期（形态① A-B 判据）。
#[test]
fn build_pass_emits_truth_driven_commands_on_integer_frames() {
    let frozen = build_truth_defs();
    let view = truth_view(&frozen);
    assert_eq!(
        census_race_code(&view.build_input.census, &frozen),
        Some(1),
        "reason=race_from_frozen_roles"
    );
    let first = decision_commands(&frozen, Frame::new(0), 2, &view);
    let build: Vec<GameplayCommandKind> = first
        .iter()
        .filter(|command| pass_tag(&command.kind) == 2)
        .map(|command| command.kind)
        .collect();
    assert_eq!(build.len(), 2, "reason=two_truth_driven_rows");
    assert!(
        build.iter().any(
            |kind| matches!(kind, GameplayCommandKind::Research { upgrade } if *upgrade == 9001)
        ),
        "reason=research_route_lands_on_frozen_truth"
    );
    assert!(
        build.iter().any(|kind| matches!(
            kind,
            GameplayCommandKind::Build {
                unit_def: 13,
                cell_x: 2,
                cell_y: 0,
                ..
            }
        )),
        "reason=place_route_lands_on_frozen_truth"
    );
    assert!(
        !build
            .iter()
            .any(|kind| matches!(kind, GameplayCommandKind::Train { .. })),
        "reason=rank_modulo_shape_dispatch_must_not_come_back"
    );
    // 浮点秒周期缺陷态会在 frame 2 也发建造命令；修复态只认 60 帧整数周期。
    for frame in [2u64, 4, 30] {
        let off = decision_commands(&frozen, Frame::new(frame), 2, &view);
        assert!(
            !off.iter().any(|command| pass_tag(&command.kind) == 2),
            "reason=integer_frame_period frame={frame}"
        );
    }
    let next = decision_commands(&frozen, Frame::new(60), 2, &view);
    assert!(
        next.iter().any(|command| pass_tag(&command.kind) == 2),
        "reason=next_integer_frame_period"
    );
}
