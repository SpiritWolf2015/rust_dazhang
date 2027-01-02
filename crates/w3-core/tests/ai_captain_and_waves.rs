//! v33 captain 四态机 / 六级 ladder / 编组、进攻、撤退权威态的正向与反向验证。
//!
//! 全部经 `w3-core` 公开 API 走真实生产接缝：`with_ai_difficulty` /
//! `SetAi` / `Spawn` / `step()` / `capture_snapshot()` /
//! `restore_snapshot()` / `compute_state_hash()` / `first_difference()` /
//! `movable_selection()`，以及只读源码身份断言（`include_str!`）。
//! 夹具全为合成原创整数，零文件资产、零墙钟、零浮点
//! （ADR 0001 / 0002 / 0004）。覆盖形态①反例元断言：
//! `SpawnWave` 计数器不能冒充 captain 权威态、退化编码必碰撞、
//! 正式编码必区分（CODEBUDDY.md §5）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ai_captain_state_rules::{
    CAPTAIN_LADDER_LEVELS, CAPTAIN_PHASES, CaptainPhase, LadderBuckets, LadderCandidate,
    LadderKnowledge, captain_wave_due, pick_target, stable_candidates,
};
use w3_core::{
    AiDifficulty, CAPTAIN_HASHED_FIELDS, CampState, CaptainGroup, Command, CommandKind, CreepState,
    DayNightPhase, DefId, EntityId, FOG_GRID_SIDE, FactionSlot, FactionUnitRole, FogCell, FogSlot,
    Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind, GameplayCommandQueue,
    JassScriptDefinitions, LeashPhase, MatchConfig, NeutralCategory, OrderRecord, RtsMatch, SCALE,
    SIM_VERSION, SNAPSHOT_VERSION, SimFixed, SnapshotError, StateHasher, StaticWorld,
    TownHallConstants, UnitDef,
};

const SOLDIER: DefId = 7;
const TOWN_HALL: DefId = 9;
const TOWER: DefId = 11;
const TREE: DefId = 8;
const CREEP: DefId = 13;
const AI_PLAYER: u8 = 1;
const ENEMY_PLAYER: u8 = 2;
/// 推进帧数：覆盖首波编组 / 进攻 / 撤退与一次整数帧波次周期。
const ADVANCE_FRAMES: u64 = 120;
/// 注入档首波决策帧：日程 4 帧 × 波次周期 30 帧首次重合处。
const FIRST_WAVE_FRAME: u64 = 60;

fn unit_def(hp: i64, speed_raw: i64, damage: i64, range_raw: i64) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage,
        range_raw,
        supply: 0,
        train_frames: 1,
    }
}

fn role(is_building: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker: false,
        is_undead: false,
    }
}

/// 冻结定义层类别表：主城 / 建筑角色 / 木材资源点 / 难度与 `R6.4`
/// 攻击间隔基准注入；`base_interval = 0` 即默认中性门控关闭。
fn injected_defs_with(base_interval: u32, difficulty: AiDifficulty) -> FrozenDefinitions {
    let units = vec![
        (SOLDIER, unit_def(100, 3 * SCALE, 10, 10 * SCALE)),
        (TOWN_HALL, unit_def(600, 0, 0, 0)),
        (TOWER, unit_def(120, 0, 5, 3 * SCALE)),
        (TREE, unit_def(200, 0, 0, 0)),
        (CREEP, unit_def(80, SCALE, 2, SCALE)),
    ];
    let roles = BTreeMap::from([
        (SOLDIER, role(false)),
        (TOWN_HALL, role(true)),
        (TOWER, role(true)),
        (TREE, role(true)),
        (CREEP, role(false)),
    ]);
    let mut mechanisms = w3_core::MeleeMechanismsConstants::default();
    // R1.4：开启定义层建筑规则，建筑 / 资源点的权威速度钳为 0。
    mechanisms.combat.rooted_ancients_block_move = true;
    // R6.4：注入态开启攻速冷却门控，门控 MUST 每帧只处理一次。
    mechanisms.combat.base_attack_interval_frames = base_interval;
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_melee_mechanisms(mechanisms)
        .with_faction_unit_roles(roles)
        .with_lumber_resources(BTreeSet::from([TREE]))
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([TOWN_HALL]),
            BTreeMap::new(),
        )
        .with_ai_difficulty(difficulty)
}

/// 默认冻结定义夹具：中性门控 + `Insane` 难度（`bypassFog` 只读知识门开启）。
fn injected_defs() -> FrozenDefinitions {
    injected_defs_with(0, AiDifficulty::Insane)
}

fn spawn(
    owner: u8,
    sequence: u32,
    x: i64,
    speed: i64,
    unit_def: DefId,
    damage: i64,
    range_raw: i64,
) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            hp: 600,
            speed: SimFixed::from_raw(speed),
            attack_damage: damage,
            attack_range: SimFixed::from_raw(range_raw),
            unit_def,
            facing: 0,
        },
    )
}

fn set_ai() -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(0),
        AI_PLAYER,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    )
}

/// 固定开局：三名可移动士兵 / 己方主城 / 树木资源点 / 敌方主基地 /
/// 敌方扩张 + 塔 / 中立野怪（营地登记由公开快照恢复注入）。
fn make_unstepped_with(defs: FrozenDefinitions) -> (RtsMatch, u64) {
    let content = defs.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs,
    );
    let commands = [
        spawn(AI_PLAYER, 1, 0, 3 * SCALE, SOLDIER, 10, 10 * SCALE),
        spawn(AI_PLAYER, 2, 1, 3 * SCALE, SOLDIER, 10, 10 * SCALE),
        spawn(AI_PLAYER, 3, 2, 3 * SCALE, SOLDIER, 10, 10 * SCALE),
        spawn(AI_PLAYER, 4, 0, 3 * SCALE, TOWN_HALL, 0, 0),
        spawn(AI_PLAYER, 5, 3, 3 * SCALE, TREE, 0, 0),
        spawn(ENEMY_PLAYER, 6, 10, 3 * SCALE, TOWN_HALL, 0, 0),
        spawn(ENEMY_PLAYER, 7, 20, 3 * SCALE, TOWN_HALL, 0, 0),
        spawn(ENEMY_PLAYER, 8, 20, 3 * SCALE, TOWER, 5, 3 * SCALE),
        spawn(0, 9, 12, SCALE, CREEP, 2, SCALE),
    ];
    for command in commands {
        sim.submit_command(command).expect("reason=spawn_submit");
    }
    sim.submit_gameplay_command(set_ai())
        .expect("reason=set_ai");
    (sim, content)
}

/// 默认冻结定义夹具（未推进）。
fn make_unstepped() -> (RtsMatch, u64) {
    make_unstepped_with(injected_defs())
}

/// 默认夹具：推进 frame 0（首波 captain 计划在这一帧的整数帧周期到期）。
fn make() -> (RtsMatch, u64) {
    let (mut sim, content) = make_unstepped();
    sim.step();
    (sim, content)
}

/// 通过公开快照恢复注入一个冻结分级营地（营地脚本表恒空，不能凭空装配）。
fn with_camp(sim: RtsMatch, content: u64) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    let creep = EntityId::new(1).expect("reason=creep_id");
    snapshot.creep_camps.camps.insert(
        900,
        CampState {
            script: 1,
            tier: 3,
            home_x: 12 * SCALE,
            home_y: 0,
            members: BTreeSet::from([creep]),
            cleared: false,
        },
    );
    snapshot
        .creep_camps
        .neutral
        .insert(creep, NeutralCategory::CreepHostile);
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=camp_snapshot_restore")
}

fn captain(sim: &RtsMatch) -> CaptainGroup {
    sim.capture_snapshot().gameplay.captains.groups[&AI_PLAYER].clone()
}

/// 推进到首个 captain 波次决策帧（注入档日程 4 帧 × 波次周期 30 帧，
/// 两者首次重合在第 60 个整数帧），返回该帧提交后的权威编组。
fn advance_to_first_wave(sim: &mut RtsMatch) -> CaptainGroup {
    for _ in 0..ADVANCE_FRAMES {
        if let Some(group) = sim
            .capture_snapshot()
            .gameplay
            .captains
            .groups
            .get(&AI_PLAYER)
        {
            return group.clone();
        }
        sim.step();
    }
    panic!("reason=captain_wave_not_reached");
}

/// 正式态 captain 容器哈希（显式小端编码）。
fn formal_hash(state: &w3_core::CaptainState) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化态：只编码编组键与相位，等价于「编组 / 目标 / 阶梯码漏接哈希」。
fn degenerate_hash(state: &w3_core::CaptainState) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.groups.len() as u64);
    for (&player, group) in &state.groups {
        hasher.write_u8(player);
        hasher.write_u8(group.phase.code());
    }
    hasher.finish()
}

/// 军队真实出动：四态迁移、ladder 稳定码、编组成员、攻击对真实结算。
#[test]
fn captain_four_phases_and_ladder_drive_real_army_orders() {
    let (sim, content) = make();
    let mut sim = with_camp(sim, content);
    let first = advance_to_first_wave(&mut sim);
    assert_eq!(
        first.phase,
        CaptainPhase::Assemble,
        "reason=assemble_after_first_wave"
    );
    assert_eq!(first.waves, 1, "reason=first_wave_is_authoritative");
    assert!(
        CAPTAIN_HASHED_FIELDS.contains(&"captain_members"),
        "reason=members_diagnosis_registered"
    );
    assert_eq!(
        first.members.iter().copied().collect::<Vec<_>>(),
        vec![
            EntityId::new(2).unwrap(),
            EntityId::new(3).unwrap(),
            EntityId::new(4).unwrap()
        ],
        "reason=stable_entity_order_and_r14_filter"
    );
    assert!(
        first.ladder_step >= 1 && first.ladder_step <= 7,
        "reason=ladder_step_from_stable_table"
    );
    let target = first.target.expect("reason=ladder_target_present");
    assert_eq!(target.value(), 7, "reason=stable_enemy_town_hall_target");

    let mut phases = BTreeSet::new();
    let mut move_orders = 0usize;
    let mut attack_orders = 0usize;
    for _ in 0..48 {
        sim.step();
        let snapshot = sim.capture_snapshot();
        phases.insert(captain(&sim).phase.code());
        for record in &snapshot.positions {
            if !first
                .members
                .contains(&EntityId::new(record.entity).unwrap())
            {
                continue;
            }
            match record.order {
                OrderRecord::Move { .. } => move_orders += 1,
                OrderRecord::Attack { .. } => attack_orders += 1,
                _ => {}
            }
        }
    }
    assert!(
        phases.contains(&CaptainPhase::Assemble.code()),
        "reason=assemble_observed"
    );
    assert!(
        phases.contains(&CaptainPhase::Attack.code()),
        "reason=attack_observed"
    );
    assert!(
        phases.contains(&CaptainPhase::Retreat.code()),
        "reason=retreat_observed"
    );
    assert!(
        phases.contains(&CaptainPhase::Held.code()),
        "reason=held_restored"
    );
    assert!(
        move_orders > 0,
        "reason=formation_and_chase_land_on_assign_move"
    );
    assert!(attack_orders > 0, "reason=order_attack_landed");
    let enemy_hall = sim
        .capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == 7)
        .expect("reason=enemy_hall_present")
        .hp;
    assert!(enemy_hall < 600, "reason=real_attack_damage_settled");
    let last = captain(&sim);
    assert!(last.retreats >= 1, "reason=retreat_count_is_authoritative");
    assert!(
        !captain_wave_due(2, AiDifficulty::Insane, &injected_defs()),
        "reason=integer_frame_clock"
    );
}

/// 六级 ladder 按稳定序选目标；夜间无攻城 / 空军时命中主要野怪营地。
#[test]
fn six_level_ladder_picks_stable_targets() {
    assert_eq!(CAPTAIN_LADDER_LEVELS, 6, "reason=six_levels");
    assert_eq!(CAPTAIN_PHASES.len(), 4, "reason=four_phases");
    let candidate = LadderCandidate {
        player: 0,
        entity: EntityId::new(1).unwrap(),
        def_id: CREEP,
        camp: 900,
        visible: false,
        tower_protected: false,
    };
    let mut buckets = LadderBuckets::default();
    buckets.major_camp = stable_candidates(vec![candidate]);
    let knowledge = LadderKnowledge {
        daylight: false,
        ..LadderKnowledge::default()
    };
    assert_eq!(
        pick_target(&buckets, &knowledge).map(|pick| pick.step_code),
        Some(5),
        "reason=major_camp_step"
    );
    // 权威态：把昼夜相位改为夜间后重建，ladder 目标 MUST 落到营地候选。
    let (mut sim, content) = make_unstepped();
    let mut snapshot = sim.capture_snapshot();
    snapshot.faction_mechanics.day_night.phase = DayNightPhase::Night;
    sim = RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=night_restore");
    sim = with_camp(sim, content);
    let group = advance_to_first_wave(&mut sim);
    assert_eq!(
        group.target.map(|id| id.value()),
        Some(1),
        "reason=camp_target_picked"
    );
    assert_eq!(group.ladder_step, 5, "reason=major_camp_ladder_code");
}

/// 四处同步反向验证：九枚独立诊断名 + 正式 / 退化编码 + 版本门 + golden 证据。
#[test]
fn four_sync_reverse_validation_versions_and_golden_evidence() {
    let (mut sim, content) = make();
    assert!(
        advance_to_first_wave(&mut sim).waves >= 1,
        "reason=first_wave_reached"
    );
    for _ in 0..6 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    let world = StaticWorld::open_world(16, 16, SimFixed::ONE);
    let base = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
        .expect("reason=base_restore");

    // 只改阶梯码：正式哈希必不同、诊断名必为 captain_ladder_step。
    let mut ladder = snapshot.clone();
    ladder
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .expect("reason=group_present")
        .ladder_step = ladder.gameplay.captains.groups[&AI_PLAYER]
        .ladder_step
        .wrapping_add(1);
    let ladder_sim = RtsMatch::restore_snapshot(ladder.clone(), world.clone(), content)
        .expect("reason=ladder_restore");
    assert_ne!(
        base.compute_state_hash(),
        ladder_sim.compute_state_hash(),
        "reason=ladder_hashed"
    );
    assert_eq!(
        base.first_difference(&ladder_sim),
        Some("captain_ladder_step"),
        "reason=independent_ladder_diagnosis"
    );
    // 形态①元断言：退化编码 MUST 碰撞、正式编码 MUST 区分（判据非恒真）。
    assert_eq!(
        degenerate_hash(&snapshot.gameplay.captains),
        degenerate_hash(&ladder.gameplay.captains),
        "reason=degenerate_hash_collides"
    );
    assert_ne!(
        formal_hash(&snapshot.gameplay.captains),
        formal_hash(&ladder.gameplay.captains),
        "reason=formal_hash_distinguishes"
    );

    // 只改目标 / 成员 / 相位 / 波次：各有独立诊断名且哈希必不同。
    let mut variants: Vec<(w3_core::Snapshot, &'static str)> = Vec::new();
    let mut target = snapshot.clone();
    target
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .target = Some(EntityId::new(8).unwrap());
    variants.push((target, "captain_targets"));
    let mut members = snapshot.clone();
    members
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .members
        .remove(&EntityId::new(3).unwrap());
    variants.push((members, "captain_members"));
    let mut phase = snapshot.clone();
    phase
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .phase = CaptainPhase::Retreat;
    variants.push((phase, "captain_phases"));
    let mut waves = snapshot.clone();
    waves
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .waves += 1;
    variants.push((waves, "captain_waves"));
    let mut frames = snapshot.clone();
    frames
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .remaining_frames += 1;
    variants.push((frames, "captain_frames"));
    let mut retreats = snapshot.clone();
    retreats
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .retreats += 1;
    variants.push((retreats, "captain_retreats"));
    let mut rally = snapshot.clone();
    rally
        .gameplay
        .captains
        .groups
        .get_mut(&AI_PLAYER)
        .unwrap()
        .rally_x += SCALE;
    variants.push((rally, "captain_rally"));
    for (variant, name) in variants {
        assert!(
            CAPTAIN_HASHED_FIELDS.contains(&name),
            "reason=diagnosis_registered"
        );
        let other = RtsMatch::restore_snapshot(variant, world.clone(), content)
            .expect("reason=variant_restore");
        assert_eq!(
            base.first_difference(&other),
            Some(name),
            "reason=independent_diagnosis"
        );
        assert_ne!(
            base.compute_state_hash(),
            other.compute_state_hash(),
            "reason=field_hashed"
        );
    }
    // 键集合差异 → captain_groups 诊断名。
    let mut keys = snapshot.clone();
    keys.gameplay
        .captains
        .groups
        .insert(9, CaptainGroup::new(9, 0, 0));
    let keys_sim =
        RtsMatch::restore_snapshot(keys, world.clone(), content).expect("reason=keys_restore");
    assert_eq!(
        base.first_difference(&keys_sim),
        Some("captain_groups"),
        "reason=key_diagnosis"
    );

    // 旧 v32 快照明确拒绝、三版本号 33/33/33、golden hash 与分层基线重取证据。
    let mut old = snapshot;
    old.version = SNAPSHOT_VERSION - 1;
    assert!(
        matches!(
            RtsMatch::restore_snapshot(old, world, content),
            Err(SnapshotError::UnsupportedVersion { found: 34 })
        ),
        "reason=old_v33_rejected"
    );
    assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_33");
    assert_eq!(SIM_VERSION, 35, "reason=sim_version_33");
    let golden = include_str!("../examples/golden_hash.rs");
    assert!(
        golden.contains("final_hash=0x005cec7bd6a5ed81"),
        "reason=golden_hash_retaken"
    );
    let layered = include_str!("gameplay_architecture_reverse_validation.rs");
    assert!(
        layered.contains("0x9dbeaaf4cb5fce0a"),
        "reason=layered_baseline_retaken"
    );
}

/// 决策不进帧流 / `SpawnWave` 计数器反例 / JASS 优先 / 迷雾只读门。
#[test]
fn decisions_stay_out_of_frame_stream_and_fog_gate_is_read_only() {
    let (mut sim, _) = make();
    advance_to_first_wave(&mut sim);
    for _ in 0..8 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.gameplay.commands.pending().is_empty(),
        "reason=decisions_not_in_command_batch"
    );
    assert!(
        snapshot.pending_commands.is_empty(),
        "reason=decisions_not_in_frame_stream"
    );
    assert!(
        snapshot.gameplay.waves.is_empty(),
        "reason=spawn_wave_counter_removed"
    );
    // 形态①反例：计数器命令的队列哈希与 captain 权威态编码互不冒充。
    let mut counter_queue = GameplayCommandQueue::new();
    counter_queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            AI_PLAYER,
            1,
            GameplayCommandKind::SpawnWave { id: 1, period: 30 },
        ))
        .expect("reason=counter_submit");
    let mut counter_hasher = StateHasher::new();
    counter_queue.hash(&mut counter_hasher);
    assert_ne!(
        counter_hasher.finish(),
        formal_hash(&snapshot.gameplay.captains),
        "reason=counter_is_not_captain_authority"
    );
    let decision_src = include_str!("../src/ai_decision_pass.rs");
    assert!(
        decision_src.contains("fn captain_plan"),
        "reason=captain_plan_seam"
    );
    assert!(
        !decision_src.contains("SpawnWave { id:"),
        "reason=no_spawn_wave_in_decision_pass"
    );
    let world_src = include_str!("../src/sim_match_world.rs");
    assert!(
        world_src.contains("self.run_jass_ai(frame, target, &scripts);"),
        "reason=jass_priority_unchanged"
    );
    // `bypassFog` 只作基于 R10.5 权威分槽的只读知识门。
    let captain_src = include_str!("../src/sim_match_captain.rs");
    assert!(
        captain_src.contains("self.fog_of_war.slot(target)"),
        "reason=fog_slot_read_only"
    );
    assert!(
        !captain_src.contains("slot_mut("),
        "reason=no_fog_writeback"
    );
    assert!(
        !captain_src.contains("FogOfWarState"),
        "reason=no_second_grid"
    );
    assert!(
        snapshot.fog_of_war.slots.contains_key(&AI_PLAYER),
        "reason=authoritative_fog_slots_intact"
    );
}

/// R1.4：金矿 / 树木 / 建筑 / 资源点 MUST NOT 进 captain 编组或响应 Move。
#[test]
fn immovable_entities_never_enter_captain_move() {
    let (mut sim, _) = make();
    let selection: Vec<EntityId> = (2..=8)
        .map(|value| EntityId::new(value).expect("reason=positive_entity_id"))
        .collect();
    assert_eq!(
        sim.movable_selection(&selection),
        vec![
            EntityId::new(2).unwrap(),
            EntityId::new(3).unwrap(),
            EntityId::new(4).unwrap()
        ],
        "reason=only_movable_soldiers"
    );
    let before = sim.capture_snapshot();
    let current = sim.capture_snapshot().tick;
    sim.submit_command(Command::new(
        Frame::new(current),
        AI_PLAYER,
        1,
        CommandKind::Move {
            entity: EntityId::new(6).unwrap(),
            x: SimFixed::from_int(9).unwrap(),
            y: SimFixed::ZERO,
            group: 0,
            append: false,
        },
    ))
    .expect("reason=move_submit");
    for _ in 0..8 {
        sim.step();
    }
    let after = sim.capture_snapshot();
    let tree_before = before.positions.iter().find(|p| p.entity == 6).unwrap();
    let tree_after = after.positions.iter().find(|p| p.entity == 6).unwrap();
    assert_eq!(
        (tree_before.x, tree_before.y, tree_before.order),
        (tree_after.x, tree_after.y, tree_after.order),
        "reason=tree_never_moved"
    );
    let members = advance_to_first_wave(&mut sim).members;
    assert!(
        !members.contains(&EntityId::new(5).unwrap())
            && !members.contains(&EntityId::new(6).unwrap()),
        "reason=building_and_resource_excluded"
    );
}

/// 双同源实例交错逐帧一致 + 帧中途快照往返 + 回放一致。
#[test]
fn interleaved_instances_snapshot_roundtrip_and_replay_agree() {
    let (mut a, content) = make();
    let (mut b, _) = make();
    let world = StaticWorld::open_world(16, 16, SimFixed::ONE);
    for frame in 0..ADVANCE_FRAMES {
        if frame == 67 {
            let snapshot = a.capture_snapshot();
            let mut resumed = RtsMatch::restore_snapshot(snapshot.clone(), world.clone(), content)
                .expect("reason=snapshot_restores");
            assert_eq!(
                resumed.capture_snapshot(),
                snapshot,
                "reason=restore_identical"
            );
            resumed.step();
            a.step();
            assert_eq!(
                resumed.compute_state_hash(),
                a.compute_state_hash(),
                "reason=resumed_frame_hash"
            );
            a = resumed;
        } else {
            a.step();
        }
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=interleaved_hash"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=interleaved_snapshot"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_difference");
    }
    let (mut replay, _) = make();
    for _ in 0..ADVANCE_FRAMES {
        replay.step();
    }
    assert_eq!(
        replay.compute_state_hash(),
        b.compute_state_hash(),
        "reason=replay_matches"
    );
    let group = captain(&a);
    assert!(
        group.waves >= 1 && group.retreats >= 1,
        "reason=captain_state_survives_roundtrip"
    );
}

/// `run_jass_ai` 注入脚本时优先且不双跑：captain 决策编排整条路径不存在。
#[test]
fn jass_priority_prevents_a_second_captain_decision_source() {
    let scripts = JassScriptDefinitions {
        identity: 1,
        natives: BTreeMap::new(),
        triggers: BTreeMap::new(),
        entry_points: BTreeMap::new(),
        instructions: BTreeMap::new(),
    };
    let (mut sim, _) = make_unstepped_with(injected_defs().with_jass_scripts(scripts));
    for _ in 0..ADVANCE_FRAMES {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.gameplay.captains.groups.is_empty(),
        "reason=jass_priority_keeps_captain_path_off"
    );
    assert!(
        snapshot.gameplay.ai.pending_tasks.is_empty(),
        "reason=no_trigger_orders_no_double_run"
    );
    assert!(
        snapshot.gameplay.commands.pending().is_empty(),
        "reason=no_decision_writeback"
    );
}

/// 营地 / 野怪登记 + 「目标席位 / 中立席位」两槽同一格可见性注入。
///
/// 全部经公开快照恢复，夜间相位让 ladder 避开 `BaseAssault` 层；`creep_hp`
/// 非 `None` 时把野怪登记进 `creeps`（进入幂等死亡通知口径）并压低血量。
/// 两槽分别给不同格值，用于证明 `visible` 取决策目标席位而非 `unit.owner`。
fn camp_fog_scenario(
    difficulty: AiDifficulty,
    target_cell: FogCell,
    neutral_cell: FogCell,
    creep_hp: Option<i64>,
) -> RtsMatch {
    let (mut sim, _) = make_unstepped_with(injected_defs_with(0, difficulty));
    // 先推进到首波决策帧之前：注入档日程 4 帧 × 波次周期 30 帧首次重合于 60。
    while sim.capture_snapshot().tick < FIRST_WAVE_FRAME {
        sim.step();
    }
    let mut snapshot = sim.capture_snapshot();
    let content = snapshot.content_hash;
    snapshot.faction_mechanics.day_night.phase = DayNightPhase::Night;
    let creep = EntityId::new(1).expect("reason=creep_id");
    snapshot.creep_camps.camps.insert(
        900,
        CampState {
            script: 1,
            tier: 3,
            home_x: 12 * SCALE,
            home_y: 0,
            members: BTreeSet::from([creep]),
            cleared: false,
        },
    );
    snapshot
        .creep_camps
        .neutral
        .insert(creep, NeutralCategory::CreepHostile);
    if let Some(hp) = creep_hp {
        snapshot.creep_camps.creeps.insert(
            creep,
            CreepState {
                camp: 900,
                def_id: CREEP,
                home_x: 12 * SCALE,
                home_y: 0,
                phase: LeashPhase::Idle,
                target: None,
            },
        );
        for record in &mut snapshot.positions {
            if record.entity == creep.value() {
                record.hp = hp;
            }
        }
    }
    let cell_index = FogSlot::cell_index(0) * FOG_GRID_SIDE + FogSlot::cell_index(12 * SCALE);
    for (player, cell) in [(AI_PLAYER, target_cell), (0, neutral_cell)] {
        let slot = snapshot
            .fog_of_war
            .slots
            .entry(player)
            .or_insert_with(|| FogSlot::new(player));
        slot.cells[cell_index] = cell;
    }
    RtsMatch::restore_snapshot(
        snapshot,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=camp_fog_restore")
}

/// 读取指定实体的权威攻速冷却（owned 快照投影，不反写状态）。
fn cooldown_of(sim: &RtsMatch, entity: u64) -> u32 {
    sim.capture_snapshot()
        .positions
        .into_iter()
        .find(|record| record.entity == entity)
        .expect("reason=entity_present")
        .gameplay
        .attack_cooldown_frames
}

/// R3 / 形态① A-B：`base_attack_interval_frames > 0` 注入态下 captain
/// 波次攻击对与玩家 `Attack` 命令对汇入同一序列，冷却每帧只减一次。
///
/// 缺陷态（阶段 8 二次 `resolve_attacks`）下同一 attacker 会同帧过两次
/// `gate_attacks_by_cooldown`，`2 → 0` / `1 → 2` 的跳变必打破下列递推。
#[test]
fn injected_attack_interval_gates_captain_waves_once_per_frame() {
    const INTERVAL: u32 = 3;
    let (mut sim, _) = make_unstepped_with(injected_defs_with(INTERVAL, AiDifficulty::Insane));
    assert!(
        advance_to_first_wave(&mut sim).waves >= 1,
        "reason=captain_wave_active"
    );

    let tick = u64::from(w3_core::ai_build_array_rules::attack_period_frames().max(1) / 6).max(1);
    let mut previous: Option<u32> = None;
    let mut attack_ticks = 0usize;
    for _ in 0..40 {
        let frame = sim.capture_snapshot().tick;
        if captain(&sim).phase == CaptainPhase::Attack && frame % tick == 0 {
            attack_ticks += 1;
        }
        // 每帧显式提交同一 attacker 的攻击命令对，制造「两处攻击对」注入态。
        sim.submit_command(Command::new(
            Frame::new(frame),
            AI_PLAYER,
            900 + frame as u32,
            CommandKind::Attack {
                attacker: EntityId::new(2).unwrap(),
                target: EntityId::new(7).unwrap(),
            },
        ))
        .expect("reason=attack_submit");
        sim.step();
        let cooldown = cooldown_of(&sim, 2);
        let expected =
            previous.map_or(
                INTERVAL - 1,
                |prev| {
                    if prev > 0 { prev - 1 } else { INTERVAL - 1 }
                },
            );
        assert_eq!(
            cooldown, expected,
            "reason=cooldown_never_double_decrements"
        );
        previous = Some(cooldown);
    }
    assert!(attack_ticks > 0, "reason=captain_attack_ticks_observed");

    // 源码身份反例：单一结算点、captain 只在攻击汇入点追加攻击对。
    let captain_src = include_str!("../src/sim_match_captain.rs");
    let frame_src = include_str!("../src/sim_match_frame.rs");
    let world_src = include_str!("../src/sim_match_world.rs");
    assert!(
        !captain_src.contains("self.resolve_attacks("),
        "reason=no_second_resolve_in_captain"
    );
    assert!(
        captain_src.contains("self.order_attack(id, target, attacks);"),
        "reason=captain_joins_same_attacks"
    );
    assert_eq!(
        frame_src
            .matches("self.resolve_attacks(frame, &attacks);")
            .count(),
        1,
        "reason=single_resolve_site"
    );
    assert!(
        frame_src.contains("self.advance_captain_waves(frame, &mut attacks);"),
        "reason=captain_at_accumulation_point"
    );
    assert!(
        !world_src.contains("self.advance_captain_waves(frame);"),
        "reason=no_stage8_double_advance"
    );
}

/// R3 / 形态① A-B：captain 击杀登记野怪的死亡通知在同帧 6b 被消费，
/// 不因攻击结算落在阶段 8 而把 `pending_deaths` 延后一帧。
#[test]
fn captain_wave_creep_death_is_settled_in_the_same_frame() {
    let mut sim = camp_fog_scenario(
        AiDifficulty::Insane,
        FogCell::Visible,
        FogCell::Masked,
        Some(5),
    );
    let creep = EntityId::new(1).expect("reason=creep_id");
    let mut observed = false;
    for _ in 0..ADVANCE_FRAMES {
        sim.step();
        let snapshot = sim.capture_snapshot();
        let alive = snapshot
            .positions
            .iter()
            .find(|record| record.entity == creep.value())
            .expect("reason=creep_present")
            .alive;
        if alive {
            continue;
        }
        assert!(
            snapshot.creep_camps.pending_deaths.is_empty(),
            "reason=death_notice_not_delayed_one_frame"
        );
        assert!(
            snapshot.creep_camps.death_processed.contains(&creep),
            "reason=death_processed_same_frame"
        );
        observed = true;
        break;
    }
    assert!(observed, "reason=captain_killed_registered_creep");
    // 元断言：该营地确实经只读知识门入 ladder 且不是恒真判据。
    let group = captain(&sim);
    assert_eq!(
        group.target.map(|id| id.value()),
        Some(creep.value()),
        "reason=camp_target_picked"
    );
}

/// R4 / 形态① A-B-C：营地 `visible` MUST 取决策目标席位 `slot(target)`，
/// 且 `bypassFog` 只放宽只读知识门、MUST NOT 反写迷雾权威态。
#[test]
fn camp_visibility_uses_target_fog_slot_and_bypass_fog_is_read_only() {
    let captain_src = include_str!("../src/sim_match_captain.rs");
    assert!(
        captain_src.contains("self.fog_of_war.slot(target)"),
        "reason=target_slot_read_only"
    );
    assert!(
        captain_src.contains("fn fill_camp_buckets(")
            && captain_src.contains("Option<&FogSlot>")
            && captain_src.contains("pub(super) fn captain_decision_view(&self, target: u8)"),
        "reason=camp_view_is_read_only"
    );
    assert!(
        captain_src.contains("if !expansion_is_known(&candidate, knowledge)"),
        "reason=camp_visibility_is_consumed"
    );
    assert!(
        !captain_src.contains("slot_mut(") && !captain_src.contains("FogOfWarState"),
        "reason=no_fog_writeback_or_second_grid"
    );

    // A：目标席位可见 / 中立席位不可见 → 营地入 ladder（目标为野怪）。
    let mut visible_target = camp_fog_scenario(
        AiDifficulty::Normal,
        FogCell::Visible,
        FogCell::Masked,
        None,
    );
    visible_target.step();
    assert_eq!(
        captain(&visible_target).target.map(|id| id.value()),
        Some(1),
        "reason=visible_from_target_slot"
    );
    // 缺陷态反例：若改回 `slot(unit.owner)`（中立席位），A 仍会选营地，
    // 但 B 必误选营地，故 B 是「缺陷态必失败」的判据、非恒真断言。
    let mut hidden_target = camp_fog_scenario(
        AiDifficulty::Normal,
        FogCell::Masked,
        FogCell::Visible,
        None,
    );
    hidden_target.step();
    assert_eq!(
        captain(&hidden_target).target.map(|id| id.value()),
        Some(7),
        "reason=neutral_slot_must_not_admit_camp"
    );
    let after = hidden_target.capture_snapshot();
    let camp_cell_index = FogSlot::cell_index(0) * FOG_GRID_SIDE + FogSlot::cell_index(12 * SCALE);
    assert_eq!(
        after.fog_of_war.slots[&AI_PLAYER].cells[camp_cell_index],
        FogCell::Masked,
        "reason=knowledge_gate_did_not_reveal_target_slot"
    );

    // C：`bypassFog` 特权档只读放宽知识门，营地仍入 ladder、网格仍不反写。
    let mut bypass = camp_fog_scenario(
        AiDifficulty::Insane,
        FogCell::Masked,
        FogCell::Visible,
        None,
    );
    bypass.step();
    assert_eq!(
        captain(&bypass).target.map(|id| id.value()),
        Some(1),
        "reason=bypass_fog_admits_hidden_camp"
    );
    let bypass_after = bypass.capture_snapshot();
    assert_eq!(
        bypass_after.fog_of_war.slots[&AI_PLAYER].cells[camp_cell_index],
        FogCell::Masked,
        "reason=bypass_fog_is_read_only"
    );
    // 同单位 / 同注入格 / 同夜间相位：知识门只改决策，不改权威迷雾分槽。
    assert_eq!(
        bypass_after.fog_of_war,
        hidden_target.capture_snapshot().fog_of_war,
        "reason=bypass_fog_does_not_write_fog_slots"
    );
}
