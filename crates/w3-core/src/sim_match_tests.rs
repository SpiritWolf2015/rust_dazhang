use super::*;
use crate::gameplay::UnitDef;

fn spawn(x: i64, y: i64, hp: i64, damage: i64) -> CommandKind {
    CommandKind::Spawn {
        x: SimFixed::from_int(x).unwrap(),
        y: SimFixed::from_int(y).unwrap(),
        hp,
        speed: SimFixed::from_int(3).unwrap(),
        attack_damage: damage,
        attack_range: SimFixed::from_int(100).unwrap(),
        unit_def: 0,
        facing: 0,
    }
}

#[test]
fn read_view_is_an_owned_copy() {
    let mut sim = RtsMatch::create(MatchConfig::default());
    sim.submit_command(Command::new(Frame::new(0), 1, 1, spawn(0, 0, 100, 10)))
        .unwrap();
    sim.step();
    let view = sim.read_view();
    assert_eq!(view.entities.len(), 1);
    assert_eq!(view.tick, 1);
    // 该视图无法用于修改模拟状态。
    assert_eq!(sim.read_view(), view);
}

#[test]
fn draining_events_does_not_reset_the_sequence() {
    let mut sim = RtsMatch::create(MatchConfig::default());
    sim.submit_command(Command::new(Frame::new(0), 1, 1, spawn(0, 0, 100, 10)))
        .unwrap();
    sim.step();
    let first = sim.drain_events();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].sequence, 0);
    sim.submit_command(Command::new(Frame::new(1), 1, 2, spawn(1, 1, 100, 10)))
        .unwrap();
    sim.step();
    let second = sim.drain_events();
    assert_eq!(second[0].sequence, 1);
}

#[test]
fn same_frame_double_kill_only_kills_once() {
    let mut sim = RtsMatch::create(MatchConfig::default());
    // 三名单位同点；攻击者单发伤害足以致命。
    for player in 1..=3 {
        sim.submit_command(Command::new(
            Frame::new(0),
            player,
            1,
            spawn(0, 0, 100, 100),
        ))
        .unwrap();
    }
    sim.step();
    sim.drain_events();

    let target = EntityId::new(3).unwrap();
    let first = EntityId::new(1).unwrap();
    let second = EntityId::new(2).unwrap();
    // player_id 必须匹配攻击者归属；两发攻击在同一帧按稳定顺序结算。
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        2,
        CommandKind::Attack {
            attacker: first,
            target,
        },
    ))
    .unwrap();
    sim.submit_command(Command::new(
        Frame::new(1),
        2,
        2,
        CommandKind::Attack {
            attacker: second,
            target,
        },
    ))
    .unwrap();
    sim.step();

    let events = sim.drain_events();
    let died = events.iter().filter(|e| e.kind == EventKind::Died).count();
    let hits = events
        .iter()
        .filter(|e| e.kind == EventKind::AttackHit)
        .count();
    assert_eq!(died, 1, "target must die exactly once");
    assert_eq!(hits, 1, "no duplicate damage");
    let view = sim.read_view();
    let target_view = view.entities.iter().find(|e| e.id == 3).unwrap();
    assert!(!target_view.alive);
    assert_eq!(target_view.hp, 0);
}

/// 构造含「建筑 speed_raw == 0 / 单位 speed_raw > 0」两类冻结定义的对局。
/// 全部数值为合成原创常量，仅用于只读投影验证，不冻结冒充原版。
fn movability_defs() -> (FrozenDefinitions, i64, i64) {
    let building_speed_raw = 0;
    let unit_speed_raw = SimFixed::from_int(5).unwrap().raw();
    let building = UnitDef {
        hp: 50,
        mana: 0,
        speed_raw: building_speed_raw,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 2,
    };
    let unit = UnitDef {
        hp: 80,
        mana: 0,
        speed_raw: unit_speed_raw,
        damage: 10,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 2,
    };
    let defs = FrozenDefinitions::new(
        vec![(1, building), (2, unit)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();
    (defs, building_speed_raw, unit_speed_raw)
}

/// 经既有公开入口与 `Train` 生产路径产出建筑与普通单位，推进到完成帧。
fn production_match() -> (RtsMatch, i64, i64) {
    let (defs, building_speed_raw, unit_speed_raw) = movability_defs();
    let config = MatchConfig {
        seed: 1,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, StaticWorld::default(), defs);
    sim.submit_command(Command::new(Frame::new(0), 1, 1, spawn(0, 0, 100, 0)))
        .unwrap();
    let producer = EntityId::new(1).unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Train {
            producer,
            unit_def: 1,
            is_building: true,
        },
    ))
    .unwrap();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        1,
        2,
        GameplayCommandKind::Train {
            producer,
            unit_def: 2,
            is_building: false,
        },
    ))
    .unwrap();
    // 帧 0 出生，帧 1 入队并递减，帧 2 生产完成。
    for _ in 0..3 {
        sim.step();
    }
    (sim, building_speed_raw, unit_speed_raw)
}

/// 只读投影一致性：视图 speed 等于 spawn 命令的 speed.raw()，两实体不串值，
/// 且与权威快照记录一致；消费只读视图不改写权威状态。
#[test]
fn read_view_projects_authoritative_speed_without_crossover() {
    let slow = SimFixed::from_int(3).unwrap();
    let fast = SimFixed::from_int(7).unwrap();
    assert_ne!(slow.raw(), fast.raw(), "two distinct speeds are required");

    let mut sim = RtsMatch::create(MatchConfig::default());
    for (sequence, speed) in [(1, slow), (2, fast)] {
        sim.submit_command(Command::new(
            Frame::new(0),
            1,
            sequence,
            CommandKind::Spawn {
                x: SimFixed::ZERO,
                y: SimFixed::ZERO,
                hp: 100,
                speed,
                attack_damage: 0,
                attack_range: SimFixed::ZERO,
                unit_def: 0,
                facing: 0,
            },
        ))
        .unwrap();
    }
    sim.step();

    let view = sim.read_view();
    assert_eq!(
        view.entities.len(),
        2,
        "both spawned entities must be visible"
    );
    let first = view.entities.iter().find(|e| e.id == 1).unwrap();
    let second = view.entities.iter().find(|e| e.id == 2).unwrap();
    assert_eq!(
        first.speed,
        slow.raw(),
        "view.speed must equal spawn speed.raw() for entity 1"
    );
    assert_eq!(
        second.speed,
        fast.raw(),
        "view.speed must equal spawn speed.raw() for entity 2"
    );
    assert_ne!(
        first.speed, second.speed,
        "projection must not cross values between entities"
    );

    // 视图 speed 投影的是权威 UnitState.speed，与快照的 PositionRecord.speed 逐条一致。
    let snapshot = sim.capture_snapshot();
    for entity in &view.entities {
        let record = snapshot
            .positions
            .iter()
            .find(|p| p.entity == entity.id)
            .unwrap();
        assert_eq!(
            entity.speed, record.speed,
            "read-only projection must mirror authoritative PositionRecord.speed"
        );
    }

    // 只读视图消费前后，同一实例的哈希与快照必须完全一致。
    let hash_before = sim.compute_state_hash();
    let snapshot_before = sim.capture_snapshot();
    let _ = sim.read_view();
    let _ = sim.read_view();
    assert_eq!(
        sim.compute_state_hash(),
        hash_before,
        "read_view must not mutate state hash"
    );
    assert_eq!(
        sim.capture_snapshot(),
        snapshot_before,
        "read_view must not mutate snapshot"
    );
}

/// 运行时动态实体可观测性：生产出的建筑 view.speed == 0、
/// 普通单位 view.speed > 0，表现层可由只读视图判定可移动性。
#[test]
fn runtime_production_building_and_unit_speeds_are_observable() {
    let (sim, building_speed_raw, unit_speed_raw) = production_match();
    assert_eq!(building_speed_raw, 0, "building def speed_raw must be zero");
    assert!(unit_speed_raw > 0, "unit def speed_raw must be positive");

    let view = sim.read_view();
    assert_eq!(
        view.entities.len(),
        3,
        "producer plus two runtime entities must exist"
    );
    // 生产者来自 frame-0 Spawn（speed 被抬过），本测试只判定运行时动态实体。
    let runtime: Vec<EntityView> = view
        .entities
        .iter()
        .filter(|e| e.id != 1)
        .cloned()
        .collect();
    assert_eq!(
        runtime.len(),
        2,
        "exactly two runtime entities must be produced"
    );

    let zeros: Vec<&EntityView> = runtime.iter().filter(|e| e.speed == 0).collect();
    let positives: Vec<&EntityView> = runtime.iter().filter(|e| e.speed > 0).collect();
    assert_eq!(
        zeros.len(),
        1,
        "exactly one runtime entity must be immovable (building)"
    );
    assert_eq!(
        positives.len(),
        1,
        "exactly one runtime entity must be movable (unit)"
    );
    assert_eq!(
        zeros[0].speed, building_speed_raw,
        "runtime building view.speed must equal def.speed_raw == 0"
    );
    assert_eq!(
        zeros[0].speed, 0,
        "runtime building view.speed must be exactly zero"
    );
    assert_eq!(
        positives[0].speed, unit_speed_raw,
        "runtime unit view.speed must equal def.speed_raw"
    );
    assert!(
        positives[0].speed > 0,
        "runtime unit view.speed must be positive"
    );
    assert_ne!(
        zeros[0].id, positives[0].id,
        "building and unit must be distinct entities"
    );

    // 权威快照记录同时证明 complete_production 写入的是真实 def.speed_raw。
    let snapshot = sim.capture_snapshot();
    for entity in &runtime {
        let record = snapshot
            .positions
            .iter()
            .find(|p| p.entity == entity.id)
            .unwrap();
        assert_eq!(
            entity.speed, record.speed,
            "view.speed must mirror authoritative PositionRecord.speed"
        );
    }
}

/// 确定性零冲击：同一对局序列的两个同构实例逐帧哈希 / 快照 / 只读视图一致，
/// 快照版本为 11（P13 批次 3 bump；P18 / P9 机制保持），只读视图消费与
/// 快照往返均不改变权威状态。
#[test]
fn readonly_speed_projection_has_zero_hash_and_snapshot_impact() {
    assert_eq!(SNAPSHOT_VERSION, 33, "snapshot version must be 26");
    assert_eq!(SIM_VERSION, 33, "sim version must be 20");

    let (defs, _, _) = movability_defs();
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };

    // 同一对局序列：frame-0 Spawn、运行时 Train、普通 Move。
    let build = || {
        let mut sim =
            RtsMatch::create_with_definitions(config, StaticWorld::default(), defs.clone());
        sim.submit_command(Command::new(Frame::new(0), 1, 1, spawn(0, 0, 100, 0)))
            .unwrap();
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::Train {
                producer: EntityId::new(1).unwrap(),
                unit_def: 2,
                is_building: false,
            },
        ))
        .unwrap();
        sim.submit_command(Command::new(
            Frame::new(2),
            1,
            2,
            CommandKind::Move {
                entity: EntityId::new(1).unwrap(),
                x: SimFixed::from_int(4).unwrap(),
                y: SimFixed::from_int(3).unwrap(),
                group: 0,
                append: false,
            },
        ))
        .unwrap();
        sim
    };

    let mut a = build();
    let mut b = build();
    for frame in 0..12 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "frame {frame}: state hash diverged at {:?}",
            a.first_difference(&b)
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "frame {frame}: snapshot diverged"
        );
        assert_eq!(
            a.read_view(),
            b.read_view(),
            "frame {frame}: read-only view diverged"
        );
        assert_eq!(
            a.first_difference(&b),
            None,
            "frame {frame}: no differences expected"
        );
    }

    // 快照头部版本与内容身份保持稳定。
    let snapshot = a.capture_snapshot();
    assert_eq!(
        snapshot.version, SNAPSHOT_VERSION,
        "snapshot version must stay 11"
    );
    assert_eq!(
        snapshot.sim_version, SIM_VERSION,
        "sim version must stay 11"
    );
    assert_eq!(
        snapshot.defs_hash,
        defs.content_hash(),
        "defs_hash must stay unchanged"
    );
    assert_eq!(
        snapshot.content_hash, config.content_hash,
        "content_hash must stay unchanged"
    );

    // 只读视图消费前后，同一实例的哈希与快照完全一致。
    let hash_before = a.compute_state_hash();
    let snapshot_before = a.capture_snapshot();
    let view = a.read_view();
    assert_eq!(
        a.compute_state_hash(),
        hash_before,
        "read_view must not affect state hash"
    );
    assert_eq!(
        a.capture_snapshot(),
        snapshot_before,
        "read_view must not affect snapshot"
    );
    assert!(!view.entities.is_empty(), "view must still be populated");

    // 快照往返继续一致（含新视图字段的只读取值）。
    let restored =
        RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), config.content_hash).unwrap();
    assert_eq!(
        a.compute_state_hash(),
        restored.compute_state_hash(),
        "restore must preserve hash"
    );
    assert_eq!(
        a.read_view(),
        restored.read_view(),
        "restore must preserve read-only view"
    );
    assert_eq!(
        a.first_difference(&restored),
        None,
        "restore must not introduce differences"
    );
}

// ---------------------------------------------------------------------------
// p26 第 1 批（tasks 1.3 / 1.4）：派生状态四处同步与 AI 判据的缺陷态元断言
// ---------------------------------------------------------------------------

/// 构造含一个可玩席派生实体的对局（合成原创整数定义，非原版数值）。
fn derived_match() -> (RtsMatch, u64) {
    let unit = UnitDef {
        hp: 100,
        mana: 20,
        speed_raw: SimFixed::from_int(3).unwrap().raw(),
        damage: 10,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 2,
    };
    let mut table = BTreeMap::new();
    table.insert(
        1,
        StaticPlacement {
            def_id: 7,
            owner: 2,
            cell_x: 1,
            cell_y: 1,
        },
    );
    let defs = FrozenDefinitions::new(vec![(7, unit)], Vec::new(), Vec::new(), Vec::new())
        .unwrap()
        .with_static_placements(table);
    let content = defs.content_hash();
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: 30,
        content_hash: content,
    };
    (
        RtsMatch::create_with_definitions(config, StaticWorld::default(), defs),
        content,
    )
}

/// 退化哈希：省略派生身份（等价于 `compute_state_hash` 漏写该字段）。
fn degenerate_derivation_hash(state: &StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.entity_ids.len() as u64);
    for &id in &state.entity_ids {
        hasher.write_u64(id);
    }
    hasher.finish()
}

/// 正式派生编码（与 `compute_state_hash` 同一条 FNV-1a 链的追加段）。
fn formal_derivation_hash(state: &StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 缺陷态：漏写派生身份的哈希 / 快照 / 诊断，正式态同一断言 MUST 通过。
#[test]
fn reverse_validation_omitted_derived_identity_fails_the_same_assertion() {
    let (a, content) = derived_match();
    let (mut b, _) = derived_match();
    b.static_placement.identity ^= 1;
    // 元断言：只差派生身份一个字段。
    assert_eq!(a.static_placement.entity_ids, b.static_placement.entity_ids);
    assert_eq!(
        degenerate_derivation_hash(&a.static_placement),
        degenerate_derivation_hash(&b.static_placement),
        "reason=degenerate_hash_collides_without_identity"
    );
    assert_ne!(
        formal_derivation_hash(&a.static_placement),
        formal_derivation_hash(&b.static_placement),
        "reason=formal_encoding_distinguishes_identity"
    );
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=formal_hash_must_not_omit_identity"
    );
    assert_eq!(
        a.first_difference(&b),
        Some("static_placement_identity"),
        "reason=diagnosis_must_name_identity"
    );
    assert_ne!(
        a.capture_snapshot().static_placement,
        b.capture_snapshot().static_placement,
        "reason=snapshot_must_not_omit_identity"
    );
    // 正式恢复路径仍可重建同一权威状态。
    let restored =
        RtsMatch::restore_snapshot(a.capture_snapshot(), StaticWorld::default(), content).unwrap();
    assert_eq!(restored.compute_state_hash(), a.compute_state_hash());
}

/// 缺陷态：漏写派生生成顺序的哈希 / 快照 / 诊断。
#[test]
fn reverse_validation_omitted_derived_entities_fails_the_same_assertion() {
    let (a, _) = derived_match();
    let (mut b, _) = derived_match();
    b.static_placement.entity_ids.clear();
    assert_eq!(a.static_placement.identity, b.static_placement.identity);
    assert_ne!(
        degenerate_derivation_hash(&a.static_placement),
        degenerate_derivation_hash(&b.static_placement)
    );
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=formal_hash_must_not_omit_entities"
    );
    assert_eq!(
        a.first_difference(&b),
        Some("static_placement_entities"),
        "reason=diagnosis_must_name_entities"
    );
    assert_ne!(
        a.capture_snapshot().static_placement,
        b.capture_snapshot().static_placement,
        "reason=snapshot_must_not_omit_entities"
    );
}

/// 缺陷态：漏写派生状态的恢复，等价于 `restore_snapshot` 只重建派生实体、
/// 不重建派生身份与生成顺序；正式态 MUST 逐帧一致、缺陷态 MUST 分叉。
#[test]
fn reverse_validation_omitted_derived_restore_fails_the_same_assertion() {
    let (mut original, content) = derived_match();
    original.step();
    let snapshot = original.capture_snapshot();
    let formal =
        RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content).unwrap();
    assert_eq!(formal.compute_state_hash(), original.compute_state_hash());
    assert_eq!(formal.first_difference(&original), None);

    let mut degenerate = formal;
    degenerate.static_placement = StaticPlacementDerivation::default();
    assert_eq!(
        original.first_difference(&degenerate),
        Some("static_placement_identity"),
        "reason=omitted_restore_must_be_diagnosed"
    );
    assert_ne!(
        original.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=omitted_restore_must_diverge"
    );
    // 快照漏写派生状态直接按英文错误拒绝、不产生半初始化对局。
    let mut dropped = snapshot;
    dropped.static_placement = StaticPlacementDerivation::default();
    assert!(matches!(
        RtsMatch::restore_snapshot(dropped, StaticWorld::default(), content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
}

/// 缺陷态：「派生实体未确立存活归属却成 AI 目标」。退化判据忽略
/// `alive` / `owner`，正式 `is_playable_ai_target` MUST 拒绝。
#[test]
fn reverse_validation_ai_target_without_derived_ownership_fails_the_same_assertion() {
    fn degenerate_target(units: &BTreeMap<EntityId, UnitState>) -> bool {
        units.values().any(|unit| unit.def_id != 0)
    }
    let (mut formal, _) = derived_match();
    assert!(
        formal.is_playable_ai_target(2),
        "reason=formal_derived_owner_valid"
    );
    assert!(
        !formal.is_playable_ai_target(NEUTRAL_OWNER),
        "reason=neutral_not_playable"
    );

    let (mut defect, _) = derived_match();
    let id = EntityId::new(1).unwrap();
    let unit = defect.units.get_mut(&id).unwrap();
    unit.alive = false;
    unit.owner = NEUTRAL_OWNER;
    assert!(
        degenerate_target(&defect.units),
        "reason=degenerate_predicate_accepts_ownerless_entity"
    );
    assert!(
        !defect.is_playable_ai_target(2),
        "reason=formal_predicate_rejects_ownerless_entity"
    );

    formal.set_ai(true, 2, Frame::new(0));
    defect.set_ai(true, 2, Frame::new(0));
    assert!(formal.gameplay.ai.targets.contains(&2));
    assert!(
        defect.gameplay.ai.targets.is_empty(),
        "reason=defect_must_not_enable_ai"
    );
}
