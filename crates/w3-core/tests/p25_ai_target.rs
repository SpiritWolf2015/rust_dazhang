//! P25 批次 1：单目标 AI 的生产入口与 v18 权威状态验收。
//!
//! 全部经 `submit_command` / `submit_gameplay_command` / `step()` /
//! `capture_snapshot()` / `restore_snapshot()` 生产接缝，不旁路写权威状态。
//! 判据用 `PositionRecord.gameplay.gathered`（`run_ai` 内部 `Gather` 结算
//! 真改的既有权威字段）与 `Snapshot.gameplay.ai`，不硬编码实体 ID 归属
//! （按稳定 `EntityId` 顺序由 `Spawn` 建立）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    AiState, CombatConstants, Command, CommandKind, EntityId, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, MeleeMechanismsConstants, RtsMatch,
    SIM_VERSION, SNAPSHOT_VERSION, SimFixed, Snapshot, SnapshotError, StaticWorld, UnitDef,
};

const NEUTRAL: u8 = 0;
const HUMAN: u8 = 1;
const ENEMY: u8 = 2;
const THIRD: u8 = 3;
const DECISION_PERIOD: u64 = 10;

fn config(defs: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    }
}

fn spawn(owner: u8, sequence: u32, x: i64, speed: i64, damage: i64) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::from_int(0).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(speed).unwrap(),
            attack_damage: damage,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn gp(frame: u64, player: u8, sequence: u32, kind: GameplayCommandKind) -> GameplayCommand {
    GameplayCommand::new(Frame::new(frame), player, sequence, kind)
}

fn set_ai(frame: u64, player: u8, sequence: u32, enabled: bool) -> GameplayCommand {
    gp(
        frame,
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled },
    )
}

fn gather(frame: u64, player: u8, sequence: u32, unit: u64) -> GameplayCommand {
    gp(
        frame,
        player,
        sequence,
        GameplayCommandKind::Gather {
            unit: EntityId::new(unit).unwrap(),
            mine: EntityId::NONE,
        },
    )
}

fn make(defs: &FrozenDefinitions, commands: &[Command], gameplay: &[GameplayCommand]) -> RtsMatch {
    let mut sim =
        RtsMatch::create_with_definitions(config(defs), StaticWorld::default(), defs.clone());
    for command in commands {
        sim.submit_command(*command).unwrap();
    }
    for command in gameplay {
        sim.submit_gameplay_command(*command).unwrap();
    }
    sim
}

/// 稳定序观测：每个实体的归属与 AI 决策计数。
fn gathered_by_owner(sim: &RtsMatch) -> Vec<(u64, u8, i64)> {
    sim.capture_snapshot()
        .positions
        .iter()
        .map(|record| (record.entity, record.owner, record.gameplay.gathered))
        .collect()
}

fn counts_by_owner(sim: &RtsMatch) -> BTreeMap<u8, i64> {
    let mut counts = BTreeMap::new();
    for (_, owner, gathered) in gathered_by_owner(sim) {
        *counts.entry(owner).or_insert(0) += gathered;
    }
    counts
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 三席开局：真人 / 敌席 / 第三席各有空闲实体，中立哨兵另有一实体。
fn seats() -> Vec<Command> {
    vec![
        spawn(HUMAN, 1, 0, 3, 10),
        spawn(ENEMY, 1, 1, 3, 10),
        spawn(THIRD, 1, 2, 3, 10),
        spawn(NEUTRAL, 1, 3, 3, 10),
    ]
}

fn empty_defs() -> FrozenDefinitions {
    FrozenDefinitions::empty()
}

// ---------------------------------------------------------------------------
// tasks 1.1：生产入口的目标语义
// ---------------------------------------------------------------------------

/// `SetAi` 的目标取外层 `player_id`；只驱动该席空闲实体，日程按周期推进。
#[test]
fn set_ai_uses_outer_player_id_as_single_target() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, DECISION_PERIOD + 1);
    let snap = sim.capture_snapshot();
    assert_eq!(
        snap.gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=target_is_outer_player_id"
    );
    assert_eq!(
        snap.gameplay.ai.decision_period, 10,
        "reason=period_unchanged"
    );
    assert_eq!(
        snap.gameplay.ai.next_decision_frame,
        DECISION_PERIOD * 2,
        "reason=schedule_advanced_once"
    );
    let counts = counts_by_owner(&sim);
    assert_eq!(
        counts.get(&ENEMY).copied(),
        Some(1),
        "reason=target_seat_acted"
    );
    for owner in [HUMAN, THIRD, NEUTRAL] {
        assert_eq!(
            counts.get(&owner).copied(),
            Some(0),
            "reason=other_seat_idle owner={owner}"
        );
    }
    // 内部 AI 命令 MUST NOT 写回玩法命令队列。
    assert!(
        snap.gameplay.commands.pending().is_empty(),
        "reason=no_internal_command_injection"
    );
}

/// 错席关闭不影响现目标与日程；关闭原目标才停算，且不改实体 owner。
#[test]
fn wrong_seat_disable_keeps_target_and_schedule() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, DECISION_PERIOD + 1);
    let before = sim.capture_snapshot().gameplay.ai.clone();
    let owners_before = gathered_by_owner(&sim)
        .iter()
        .map(|(id, owner, _)| (*id, *owner))
        .collect::<Vec<_>>();

    sim.submit_gameplay_command(set_ai(DECISION_PERIOD + 1, HUMAN, 2, false))
        .unwrap();
    advance(&mut sim, 1);
    let after_wrong = sim.capture_snapshot().gameplay.ai.clone();
    assert_eq!(
        after_wrong, before,
        "reason=wrong_seat_disable_has_no_effect"
    );
    // 现目标过第二个决策周期仍按原日程决策，且只作用于敌席。
    advance(&mut sim, DECISION_PERIOD - 1);
    assert_eq!(
        sim.capture_snapshot().gameplay.ai.next_decision_frame,
        DECISION_PERIOD * 3,
        "reason=schedule_continues"
    );
    let counts = counts_by_owner(&sim);
    assert_eq!(
        counts.get(&ENEMY).copied(),
        Some(2),
        "reason=target_decided_twice"
    );
    assert_eq!(
        counts.get(&HUMAN).copied(),
        Some(0),
        "reason=wrong_seat_untouched"
    );

    sim.submit_gameplay_command(set_ai(DECISION_PERIOD * 2 + 1, ENEMY, 3, false))
        .unwrap();
    advance(&mut sim, DECISION_PERIOD + 2);
    assert_eq!(
        sim.capture_snapshot().gameplay.ai.targets,
        BTreeSet::new(),
        "reason=correct_seat_disabled"
    );
    assert_eq!(
        counts_by_owner(&sim),
        counts,
        "reason=no_decision_after_disable"
    );
    let owners_after = gathered_by_owner(&sim)
        .iter()
        .map(|(id, owner, _)| (*id, *owner))
        .collect::<Vec<_>>();
    assert_eq!(owners_after, owners_before, "reason=owners_unchanged");
}

/// 中立哨兵与未分配席不得开启；`gameplay.players.contains_key` 不能单独证明可玩。
#[test]
fn neutral_and_unassigned_targets_are_rejected() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[]);
    // 让中立哨兵在 `gameplay.players` 中确有条目（地图中立也可能有玩家条目）。
    sim.submit_gameplay_command(gather(1, NEUTRAL, 1, 1))
        .unwrap();
    advance(&mut sim, 2);
    assert!(
        sim.capture_snapshot()
            .gameplay
            .players
            .contains_key(&NEUTRAL),
        "reason=neutral_has_player_entry"
    );
    sim.submit_gameplay_command(set_ai(3, NEUTRAL, 2, true))
        .unwrap();
    sim.submit_gameplay_command(set_ai(3, 9, 3, true)).unwrap();
    advance(&mut sim, DECISION_PERIOD + 1);
    let snap = sim.capture_snapshot();
    assert!(
        snap.gameplay.ai.targets.is_empty(),
        "reason=no_invalid_target"
    );
    assert_eq!(
        snap.gameplay.ai.decision_period, 0,
        "reason=rejected_open_does_not_set_schedule"
    );
    let counts = counts_by_owner(&sim);
    assert_eq!(
        counts.get(&NEUTRAL).copied(),
        Some(1),
        "reason=only_explicit_gather"
    );
    for owner in [HUMAN, ENEMY, THIRD] {
        assert_eq!(
            counts.get(&owner).copied(),
            Some(0),
            "reason=no_ai_scan owner={owner}"
        );
    }
}

/// 双真人不发 `SetAi`：无 AI 目标，所有席空闲实体保持不被操作。
#[test]
fn two_humans_have_no_target() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[]);
    advance(&mut sim, DECISION_PERIOD * 2 + 1);
    let snap = sim.capture_snapshot();
    assert!(snap.gameplay.ai.targets.is_empty(), "reason=no_ai_target");
    assert_eq!(
        snap.gameplay.ai.next_decision_frame, 0,
        "reason=no_schedule"
    );
    for (_, _, gathered) in gathered_by_owner(&sim) {
        assert_eq!(gathered, 0, "reason=no_ai_decision");
    }
}

/// 人机模式只影响敌席；真人席、第三席与中立的自主行为不受该逻辑操作。
#[test]
fn human_vs_ai_only_affects_enemy_seat() {
    let defs = empty_defs();
    let commands = vec![
        spawn(HUMAN, 1, 0, 3, 10),
        spawn(HUMAN, 2, 1, 3, 10),
        spawn(ENEMY, 1, 2, 3, 10),
        spawn(ENEMY, 2, 3, 3, 10),
        spawn(NEUTRAL, 1, 4, 3, 10),
    ];
    let mut sim = make(&defs, &commands, &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, DECISION_PERIOD * 2 + 1);
    let counts = counts_by_owner(&sim);
    assert_eq!(
        counts.get(&ENEMY).copied(),
        Some(4),
        "reason=two_units_two_decisions"
    );
    assert_eq!(
        counts.get(&HUMAN).copied(),
        Some(0),
        "reason=human_seat_free"
    );
    assert_eq!(
        counts.get(&NEUTRAL).copied(),
        Some(0),
        "reason=neutral_free"
    );
    // 逐帧哈希与另一同源实例一致，帧阶段 / 排序键 / 随机流未变。
    let mut twin = make(&defs, &commands, &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut twin, DECISION_PERIOD * 2 + 1);
    assert_eq!(
        sim.compute_state_hash(),
        twin.compute_state_hash(),
        "reason=same_hash"
    );
    assert_eq!(
        sim.first_difference(&twin),
        None,
        "reason=no_first_difference"
    );
}

/// 中立自主行为与既有建筑防御不受目标筛选影响。
#[test]
fn neutral_behavior_and_defense_ai_are_unchanged() {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = CombatConstants {
        defense_auto_engage: true,
        defense_acquisition_range_raw: 10 * (1 << 16),
        ..CombatConstants::default()
    };
    let tower_def = UnitDef {
        hp: 200,
        mana: 0,
        speed_raw: 0,
        damage: 10,
        range_raw: 10 << 16,
        supply: 0,
        train_frames: 2,
    };
    let defs = FrozenDefinitions::new(vec![(1, tower_def)], vec![], vec![], vec![])
        .unwrap()
        .with_melee_mechanisms(constants);
    // 敌席 producer、真人目标与中立空闲实体；塔由 `Train` 生产（speed=0）。
    let commands = vec![
        spawn(ENEMY, 1, 0, 3, 0),
        spawn(HUMAN, 1, 2, 3, 0),
        spawn(NEUTRAL, 1, 5, 3, 0),
    ];
    let mut sim = make(&defs, &commands, &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, 1);
    let producer = EntityId::new(
        sim.capture_snapshot()
            .positions
            .iter()
            .find(|record| record.owner == ENEMY)
            .unwrap()
            .entity,
    )
    .unwrap();
    sim.submit_gameplay_command(gp(
        1,
        ENEMY,
        2,
        GameplayCommandKind::Train {
            producer,
            unit_def: 1,
            is_building: true,
        },
    ))
    .unwrap();
    advance(&mut sim, 5);
    let snap = sim.capture_snapshot();
    let human = snap
        .positions
        .iter()
        .find(|record| record.owner == HUMAN)
        .unwrap();
    assert!(human.hp < 100, "reason=defense_ai_still_fires");
    let neutral = snap
        .positions
        .iter()
        .find(|record| record.owner == NEUTRAL)
        .unwrap();
    assert_eq!(neutral.gameplay.gathered, 0, "reason=neutral_not_scanned");
    assert_eq!(
        snap.gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=target_is_enemy"
    );
}

/// 本地开发夹具（`AiScript` 一类的冻结外部命令）仍可用，且 `SetAi{false}`
/// 不带有效目标时不误清除现目标。
#[test]
fn local_fixture_commands_still_work() {
    let defs = FrozenDefinitions::new(
        vec![(
            1,
            UnitDef {
                hp: 100,
                mana: 100,
                speed_raw: 3 << 16,
                damage: 10,
                range_raw: 10 << 16,
                supply: 1,
                train_frames: 4,
            },
        )],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    let mut sim = make(&defs, &seats(), &[set_ai(0, ENEMY, 1, true)]);
    // 夹具脚本：关闭命令（无有效目标）+ 采集 / 研究，全走同一生产入口。
    let script = [
        set_ai(1, THIRD, 1, false),
        gather(1, HUMAN, 2, 2),
        gp(1, HUMAN, 3, GameplayCommandKind::Research { upgrade: 30 }),
    ];
    for command in script {
        sim.submit_gameplay_command(command).unwrap();
    }
    advance(&mut sim, DECISION_PERIOD + 1);
    let snap = sim.capture_snapshot();
    assert_eq!(
        snap.gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=fixture_did_not_clear_target"
    );
    assert_eq!(
        snap.gameplay.players.get(&HUMAN).unwrap().upgrades.get(&30),
        Some(&true),
        "reason=fixture_research_executed"
    );
    let counts = counts_by_owner(&sim);
    assert_eq!(
        counts.get(&HUMAN).copied(),
        Some(1),
        "reason=fixture_gather_executed"
    );
    assert_eq!(
        counts.get(&ENEMY).copied(),
        Some(1),
        "reason=ai_still_decides"
    );
}

// ---------------------------------------------------------------------------
// tasks 1.2：四处同步、v18 快照、恢复与差异诊断
// ---------------------------------------------------------------------------

/// 从快照篡改 AI 字段后恢复，构造「只差目标 / 日程 / 待处理状态」的两状态。
fn restored_with(snapshot: &Snapshot, mutate: impl FnOnce(&mut AiState)) -> RtsMatch {
    let mut changed = snapshot.clone();
    mutate(&mut changed.gameplay.ai);
    RtsMatch::restore_snapshot(changed, StaticWorld::default(), snapshot.content_hash).unwrap()
}

/// 目标存在性、目标值、日程与待处理状态：哈希可区分、首差异定位、快照与恢复对称。
#[test]
fn ai_target_and_schedule_differ_in_hash_and_first_difference() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, 3);
    let base = sim.capture_snapshot();
    assert_eq!(base.version, SNAPSHOT_VERSION, "reason=v18_snapshot");
    assert_eq!(base.sim_version, SIM_VERSION, "reason=v18_sim_version");

    let cases: Vec<(&str, Box<dyn Fn(&mut AiState)>)> = vec![
        (
            "ai_targets",
            Box::new(|ai| ai.targets = BTreeSet::from([HUMAN])),
        ),
        ("ai_targets", Box::new(|ai| ai.targets.clear())),
        (
            "ai_next_decision_frame",
            Box::new(|ai| ai.next_decision_frame += 1),
        ),
        ("ai_decision_period", Box::new(|ai| ai.decision_period += 1)),
        (
            "ai_pending_tasks",
            Box::new(|ai| {
                ai.pending_tasks.insert(77, 3);
            }),
        ),
    ];
    for (field, mutate) in cases {
        let variant = restored_with(&base, |ai| mutate(ai));
        assert_ne!(
            sim.compute_state_hash(),
            variant.compute_state_hash(),
            "reason=hash_must_differ field={field}"
        );
        assert_eq!(
            sim.first_difference(&variant),
            Some(field),
            "reason=first_difference_names_field field={field}"
        );
        // 快照 / 恢复对称：恢复后的完整状态仍带该字段的独立值。
        assert_eq!(
            variant.first_difference(&sim),
            Some(field),
            "reason=symmetric_diagnosis field={field}"
        );
        assert_ne!(
            variant.capture_snapshot().gameplay.ai,
            base.gameplay.ai,
            "reason=snapshot_carries_field field={field}"
        );
    }
}

/// 非零帧捕获 v18 快照、销毁重建后按 `next_decision_frame` 继续且无重复决策。
#[test]
fn nonzero_frame_restore_continues_next_decision_frame() {
    let defs = empty_defs();
    let commands = seats();
    let gameplay = [set_ai(0, ENEMY, 1, true)];
    let mut original = make(&defs, &commands, &gameplay);
    advance(&mut original, 12);
    let snapshot = original.capture_snapshot();
    assert_eq!(
        snapshot.gameplay.ai.targets,
        BTreeSet::from([ENEMY]),
        "reason=target_in_snapshot"
    );
    assert_eq!(
        snapshot.gameplay.ai.next_decision_frame, 20,
        "reason=schedule_in_snapshot"
    );
    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::default(),
        defs.content_hash(),
    )
    .unwrap();
    assert_eq!(
        original.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=restore_hash"
    );
    assert_eq!(
        original.first_difference(&restored),
        None,
        "reason=restore_no_difference"
    );
    assert_eq!(
        restored.capture_snapshot().gameplay.ai.next_decision_frame,
        20,
        "reason=restored_schedule"
    );
    for frame in 12..35 {
        original.step();
        restored.step();
        assert_eq!(
            original.compute_state_hash(),
            restored.compute_state_hash(),
            "reason=roundtrip_diverged frame={frame}"
        );
    }
    let snap = restored.capture_snapshot();
    assert_eq!(
        snap.gameplay.ai.next_decision_frame, 40,
        "reason=schedule_continued"
    );
    let counts = counts_by_owner(&restored);
    assert_eq!(
        counts.get(&ENEMY).copied(),
        Some(3),
        "reason=exactly_three_decisions"
    );
    assert_eq!(
        counts.get(&HUMAN).copied(),
        Some(0),
        "reason=human_untouched"
    );
}

/// 旧 v17（及更早）快照 / 模拟版本显式拒绝，不提供跨版本迁移。
#[test]
fn old_v17_snapshots_are_explicitly_rejected() {
    let defs = empty_defs();
    let mut sim = make(&defs, &seats(), &[set_ai(0, ENEMY, 1, true)]);
    advance(&mut sim, 1);
    let base = sim.capture_snapshot();
    for version in [2, 16, 17] {
        let mut old = base.clone();
        old.version = version;
        assert!(
            matches!(
                RtsMatch::restore_snapshot(old, StaticWorld::default(), defs.content_hash()),
                Err(SnapshotError::UnsupportedVersion { found }) if found == version
            ),
            "reason=old_snapshot_rejected version={version}"
        );
        let mut old_sim = base.clone();
        old_sim.sim_version = version;
        assert!(
            matches!(
                RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), defs.content_hash()),
                Err(SnapshotError::SimVersionMismatch { found, expected })
                    if found == version && expected == SIM_VERSION
            ),
            "reason=old_sim_version_rejected version={version}"
        );
    }
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_26");
}

/// 已知帧过一决策周期的双实例交错与快照往返回归：逐帧哈希一致。
#[test]
fn known_frame_past_one_decision_period_is_stable() {
    let defs = empty_defs();
    let commands = seats();
    let gameplay = [set_ai(0, ENEMY, 1, true)];
    let mut a = make(&defs, &commands, &gameplay);
    let mut b = make(&defs, &commands, &gameplay);
    let mut hashes = Vec::new();
    for frame in 0..DECISION_PERIOD * 2 + 2 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.first_difference(&b),
            None,
            "reason=no_interleaved_difference frame={frame}"
        );
        hashes.push(a.compute_state_hash());
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=simulation_advanced"
    );
    let mut restored = RtsMatch::restore_snapshot(
        a.capture_snapshot(),
        StaticWorld::default(),
        defs.content_hash(),
    )
    .unwrap();
    advance(&mut a, 1);
    restored.step();
    assert_eq!(
        a.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=roundtrip_hash"
    );
    assert_eq!(
        a.first_difference(&restored),
        None,
        "reason=roundtrip_diagnosis"
    );
}
