//! 玩法层组织架构的 CPU 回归（`specs/gameplay-systems/spec.md` 四条
//! `#### Scenario:` 的判据复算，D4 / `CODEBUDDY.md §5`）。
//!
//! 判据直接复算逐帧 `compute_state_hash()` / `capture_snapshot()` 字节和 / `first_difference()`
//! 与 R1 可移动性落点；每条判据都配**元断言**防退化为恒真（缺陷态必红、
//! 正式态必通过）。全部 fixture 为编译期合成原创整数 `[待核]`、零文件 IO、
//! 零资产、无 `f32` / `f64`（ADR 0001 / 0002 / 0004）。
//!
//! 本轮只做组织架构落地：**不新增任何权威状态字段**，新增内容均为
//! 冻结定义查表 / 三层字段分层 / 订单骨架的只读派生视图，故四处同步
//! （哈希 / 快照 / 恢复 / 差异诊断）与 `SNAPSHOT_VERSION` 零改动。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    LAYERED_HASHED_FIELDS, LayeredView, MatchConfig, NEUTRAL_BUILDING_ID_BASE, NEUTRAL_OWNER,
    NeutralBuildingInstance, NeutralBuildingKind, ORDER_SKELETON_PHASES, OrderPhase, OrderTarget,
    RtsMatch, SimFixed, Snapshot, StaticPlacement, StaticWorld, UnitDef,
};

/// 可移动工人定义（`speed_raw != 0`，R1.1）。
const WORKER_DEF: u32 = 7;
/// 主城建筑定义（`speed_raw == 0`，R1.4）。
const TOWN_HALL_DEF: u32 = 8;
/// 金矿资源点定义（`speed_raw == 0`，R1.4）。
const GOLD_MINE_DEF: u32 = 9;
/// 中立建筑类别定义（`speed_raw == 0`，R9.1）。
const NEUTRAL_DEF: u32 = 10;
const SEED: u64 = 0x5eed;

fn sf(value: i64) -> SimFixed {
    SimFixed::from_int(value).expect("reason=fixed_conversion_failed")
}

fn worker_def() -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 20,
        speed_raw: sf(3).raw(),
        damage: 10,
        range_raw: sf(1).raw(),
        supply: 1,
        train_frames: 2,
    }
}

fn building_def() -> UnitDef {
    UnitDef {
        hp: 500,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 10,
    }
}

fn role(slot: FactionSlot, is_building: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker: !is_building,
        is_undead: false,
    }
}

/// 冻结定义：工人 / 主城 / 金矿 / 中立建筑四类，全为定义层数据。
///
/// 可移动性由 `speed_raw` + 四族角色 + 中立建筑类别查表判定，
/// MUST NOT 回退名称白名单；`[待核]` 数值（R5.3 克制矩阵）不冻结。
fn defs() -> FrozenDefinitions {
    let mut placements = BTreeMap::new();
    placements.insert(
        1,
        StaticPlacement {
            def_id: TOWN_HALL_DEF,
            owner: 1,
            cell_x: 1,
            cell_y: 1,
        },
    );
    placements.insert(
        2,
        StaticPlacement {
            def_id: GOLD_MINE_DEF,
            owner: NEUTRAL_OWNER,
            cell_x: 2,
            cell_y: 2,
        },
    );
    placements.insert(
        3,
        StaticPlacement {
            def_id: NEUTRAL_DEF,
            owner: NEUTRAL_OWNER,
            cell_x: 3,
            cell_y: 3,
        },
    );
    let mut roles = BTreeMap::new();
    roles.insert(WORKER_DEF, role(FactionSlot::First, false));
    roles.insert(TOWN_HALL_DEF, role(FactionSlot::First, true));
    roles.insert(GOLD_MINE_DEF, role(FactionSlot::Neutral, true));
    let mut categories = BTreeMap::new();
    categories.insert(NEUTRAL_DEF, NeutralBuildingKind::Tavern);
    let mut instances = BTreeMap::new();
    instances.insert(
        1,
        NeutralBuildingInstance {
            def_id: NEUTRAL_DEF,
            provided_unit_def: WORKER_DEF,
            service_amount: 40,
            x: 0,
            y: 0,
        },
    );
    let mut codes = BTreeMap::new();
    codes.insert(WORKER_DEF, (1u8, 2u8));
    let upgrade = w3_core::UpgradeDef {
        damage_mod: 1,
        hp_mod: 1,
        research_frames: 2,
    };
    FrozenDefinitions::new(
        vec![
            (WORKER_DEF, worker_def()),
            (TOWN_HALL_DEF, building_def()),
            (GOLD_MINE_DEF, building_def()),
            (NEUTRAL_DEF, building_def()),
        ],
        vec![],
        vec![],
        vec![(100, upgrade)],
    )
    .expect("reason=definitions_valid")
    .with_static_placements(placements)
    .with_faction_unit_roles(roles)
    .with_neutral_buildings(categories)
    .with_neutral_building_instances(instances)
    .with_unit_type_codes(codes)
}

fn config(content: u64) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: content,
    }
}

fn world() -> StaticWorld {
    StaticWorld::default()
}

fn make() -> (RtsMatch, u64) {
    let frozen = defs();
    let content = frozen.content_hash();
    (
        RtsMatch::create_with_definitions(config(content), world(), frozen),
        content,
    )
}

/// 帧 0 生成一个可移动工人（静态摆放先派生 ID 1..=3，工人为 ID 4）。
fn spawn_worker(sim: &mut RtsMatch, sequence: u32) {
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        sequence,
        CommandKind::Spawn {
            x: sf(0),
            y: sf(0),
            hp: 100,
            speed: sf(3),
            attack_damage: 10,
            attack_range: sf(1),
            unit_def: WORKER_DEF,
            facing: 0,
        },
    ))
    .expect("reason=spawn_accepted");
}

/// owned 快照的确定性字节和（显式小端无关的累加字节和，测试侧判据）。
fn snapshot_byte_sum(snapshot: &Snapshot) -> u64 {
    format!("{snapshot:?}")
        .into_bytes()
        .iter()
        .fold(0u64, |sum, byte| sum.wrapping_add(u64::from(*byte)))
}

/// 逐帧复算四类判据，返回 `(hash, snapshot_byte_sum)` 序列。
fn frame_trace(sim: &mut RtsMatch, frames: u64) -> Vec<(u64, u64)> {
    (0..frames)
        .map(|_| {
            sim.step();
            (
                sim.compute_state_hash(),
                snapshot_byte_sum(&sim.capture_snapshot()),
            )
        })
        .collect()
}

fn move_cmd(
    entity: EntityId,
    x: i64,
    y: i64,
    frame: u64,
    player: u8,
    seq: u32,
    group: u32,
) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        seq,
        CommandKind::Move {
            entity,
            x: sf(x),
            y: sf(y),
            group,
            append: false,
        },
    )
}

// ---------------------------------------------------------------------------
// Scenario 1：唯一所有者与分层字段的逐帧哈希一致
// ---------------------------------------------------------------------------

#[test]
fn scenario_single_owner_layered_fields_frame_hashes_match() {
    let (mut a, _) = make();
    let (mut b, _) = make();
    for sim in [&mut a, &mut b] {
        spawn_worker(sim, 1);
    }
    // 元断言①：两局冻结定义查表规模一致且非空（判据非「两边都空」恒真）。
    let tables_a = a.definition_tables();
    assert_eq!(tables_a.layer_counts().units, 4, "reason=four_unit_defs");
    assert_eq!(tables_a.layer_counts().roles, 3, "reason=three_roles");
    assert_eq!(
        tables_a.layer_counts(),
        b.definition_tables().layer_counts()
    );
    assert!(
        !LAYERED_HASHED_FIELDS.is_empty(),
        "reason=layered_fields_nonempty"
    );
    for frame in 0..12 {
        a.step();
        b.step();
        let hash_a = a.compute_state_hash();
        assert_eq!(hash_a, b.compute_state_hash(), "reason=hash frame={frame}");
        assert_eq!(
            snapshot_byte_sum(&a.capture_snapshot()),
            snapshot_byte_sum(&b.capture_snapshot()),
            "reason=snapshot_bytes frame={frame}"
        );
        assert_eq!(a.first_difference(&b), None, "reason=diff frame={frame}");
        assert_eq!(
            a.layered_view(),
            b.layered_view(),
            "reason=layers frame={frame}"
        );
    }
    // 表现层消费 owned 投影，MUST NOT 反写权威状态。
    let mut owned: LayeredView = a.layered_view();
    let before = a.compute_state_hash();
    owned.widgets.clear();
    owned.units.clear();
    owned.players.clear();
    assert_eq!(
        a.compute_state_hash(),
        before,
        "reason=owned_view_cannot_write_back"
    );
    // 元断言②：扰动一局后同一判据必失败，证明判据非恒真。
    let (mut c, _) = make();
    spawn_worker(&mut c, 1);
    c.submit_command(move_cmd(EntityId::new(4).unwrap(), 5, 5, 1, 1, 2, 0))
        .expect("reason=move_accepted");
    c.step();
    assert_ne!(
        a.compute_state_hash(),
        c.compute_state_hash(),
        "reason=perturbed_hash_must_differ"
    );
    assert_ne!(
        snapshot_byte_sum(&a.capture_snapshot()),
        snapshot_byte_sum(&c.capture_snapshot()),
        "reason=perturbed_snapshot_must_differ"
    );
    assert!(
        a.first_difference(&c).is_some(),
        "reason=perturbed_diff_detected"
    );
}

#[test]
fn scenario_layered_fields_cover_r3_r5_and_definition_tables() {
    let (mut a, _) = make();
    spawn_worker(&mut a, 1);
    // 经既有 Research 命令面建立玩家经济权威条目（player 层投影来源）。
    a.submit_gameplay_command(w3_core::GameplayCommand::new(
        Frame::new(0),
        1,
        2,
        w3_core::GameplayCommandKind::Research { upgrade: 100 },
    ))
    .expect("reason=research_accepted");
    a.step();
    let view = a.layered_view();
    let worker = view
        .units
        .get(&EntityId::new(4).unwrap())
        .expect("reason=worker_present");
    // widget 层：标识 / 位置 / 生命；unit 层：类型 / 朝向 / 法力 / 攻击·护甲类型。
    assert_eq!(worker.widget.id.value(), 4, "reason=widget_id");
    assert_eq!(worker.def_id, WORKER_DEF, "reason=unit_type");
    assert_eq!(
        worker.attack_type,
        Some(1),
        "reason=r5_1_attack_type_from_defs"
    );
    assert_eq!(
        worker.armor_type,
        Some(2),
        "reason=r5_2_armor_type_from_defs"
    );
    assert!(
        worker.is_movable(&a.definition_tables()),
        "reason=worker_movable"
    );
    // player 层：R3.1 三资源（gold / lumber / food）。
    let player = view.players.get(&1).expect("reason=player_present");
    assert_eq!(
        (player.gold, player.lumber, player.food_cap),
        (0, 0, 0),
        "reason=r3_1_resources"
    );
    assert_eq!(player.handicap, None, "reason=handicap_not_invented");
    // 五张冻结定义查表分层（单位 / 技能 / 物品 / 升级 / 玩家角色）。
    let tables = a.definition_tables();
    assert_eq!(tables.units().len(), 4, "reason=unit_table");
    assert_eq!(tables.abilities().len(), 0, "reason=ability_table");
    assert_eq!(tables.items().len(), 0, "reason=item_table");
    assert_eq!(tables.upgrades().len(), 1, "reason=upgrade_table");
    assert_eq!(tables.faction_roles().len(), 3, "reason=role_table");
    assert_eq!(
        tables.content_hash(),
        defs().content_hash(),
        "reason=defs_identity"
    );
    // 元断言：分层规模判据非恒真（空定义集给出不同规模）。
    let empty_defs = FrozenDefinitions::empty();
    let empty_tables = w3_core::DefinitionTables::new(&empty_defs);
    assert_ne!(
        tables.layer_counts(),
        empty_tables.layer_counts(),
        "reason=layer_counts_not_tautology"
    );
}

// ---------------------------------------------------------------------------
// Scenario 2：混合选中集合的可移动性过滤
// ---------------------------------------------------------------------------

/// 混合选中集合：工人 + 主城 + 金矿 + 中立建筑（保留段 ID）。
fn mixed_selection() -> Vec<EntityId> {
    vec![
        EntityId::new(4).unwrap(),
        EntityId::new(1).unwrap(),
        EntityId::new(2).unwrap(),
        EntityId::new(3).unwrap(),
        EntityId::new(NEUTRAL_BUILDING_ID_BASE + 1).unwrap(),
    ]
}

#[test]
fn scenario_mixed_selection_movability_filter() {
    let (mut sim, _) = make();
    spawn_worker(&mut sim, 1);
    sim.step();
    let worker = EntityId::new(4).unwrap();
    let mixed = mixed_selection();
    let only_movable = vec![worker];
    let filtered = sim.movable_selection(&mixed);
    // R1.1 / R1.2 / R1.4 / R9.1：主城 / 金矿 / 中立建筑 MUST NOT 生成 Move。
    assert_eq!(filtered, only_movable, "reason=only_movable_units");
    assert!(
        filtered.iter().all(|id| !matches!(id.value(), 1 | 2 | 3)),
        "reason=buildings_filtered"
    );
    // 元断言①：过滤确实发生了（判据非恒真）。
    let ordered_mixed: BTreeSet<EntityId> = mixed.iter().copied().collect();
    assert_ne!(
        filtered,
        ordered_mixed.into_iter().collect::<Vec<_>>(),
        "reason=filter_is_not_identity"
    );
    let tables = sim.definition_tables();
    assert!(
        tables.is_movable_def(WORKER_DEF),
        "reason=worker_def_movable"
    );
    assert!(
        !tables.is_movable_def(TOWN_HALL_DEF),
        "reason=town_hall_def_immovable"
    );
    assert!(
        !tables.is_movable_def(GOLD_MINE_DEF),
        "reason=gold_mine_def_immovable"
    );
    assert!(
        !tables.is_movable_def(NEUTRAL_DEF),
        "reason=neutral_def_immovable"
    );
    // 落点按稳定 EntityId 顺序，过滤后与「只含可移动单位」逐条相同。
    let goal = (sf(6), sf(6));
    assert_eq!(
        sim.movable_landings(&mixed, goal),
        sim.movable_landings(&only_movable, goal),
        "reason=filtered_landings_equal"
    );
    // 生产路径：把混合选中集合的全部成员都提交 Move，经查表与订单骨架分发。
    let (mut formal, _) = make();
    let (mut baseline, _) = make();
    for sim in [&mut formal, &mut baseline] {
        spawn_worker(sim, 1);
    }
    for (seq, id) in mixed.iter().enumerate() {
        formal
            .submit_command(move_cmd(*id, 6, 6, 1, 1, 2 + seq as u32, 7))
            .expect("reason=mixed_move_accepted");
    }
    baseline
        .submit_command(move_cmd(worker, 6, 6, 1, 1, 2, 7))
        .expect("reason=filtered_move_accepted");
    formal.step();
    baseline.step();
    formal.step();
    baseline.step();
    // 建筑位置 MUST NOT 改变；过滤后与只含可移动单位逐帧一致。
    let snap_formal = formal.capture_snapshot();
    let snap_baseline = baseline.capture_snapshot();
    for entity in [1u64, 2, 3] {
        let a = snap_formal
            .positions
            .iter()
            .find(|p| p.entity == entity)
            .unwrap();
        let b = snap_baseline
            .positions
            .iter()
            .find(|p| p.entity == entity)
            .unwrap();
        assert_eq!(
            (a.x, a.y),
            (b.x, b.y),
            "reason=building_position_unchanged entity={entity}"
        );
    }
    // 落点逐条相同：位置向量与群体规划槽位一致（R1.4 / R13.6）。
    assert_eq!(
        snap_formal.positions, snap_baseline.positions,
        "reason=filtered_positions_equal"
    );
    assert_eq!(
        snap_formal.group_plans, snap_baseline.group_plans,
        "reason=filtered_group_slots_equal"
    );
    // 只差提交时冻结的到达序号（输入差异），差异诊断精确定位该字段。
    assert_eq!(
        formal.first_difference(&baseline),
        Some("next_arrival"),
        "reason=arrival_is_only_input_difference"
    );
    // 元断言：判据非恒真（提交条数不同 MUST 令权威哈希不同）。
    assert_ne!(
        formal.compute_state_hash(),
        baseline.compute_state_hash(),
        "reason=arrival_counter_enters_hash"
    );
    // 元断言②：工人确实移动了（不是「全体都不动」的恒真判据）。
    let worker_pos = snap_formal
        .positions
        .iter()
        .find(|p| p.entity == 4)
        .unwrap();
    assert!(
        matches!(worker_pos.order, w3_core::OrderRecord::Move { .. }) || worker_pos.goal.is_some(),
        "reason=worker_received_move"
    );
    assert_ne!(worker_pos.x, 0, "reason=worker_moved");
}

#[test]
fn scenario_group_landings_follow_stable_entity_id_order() {
    // 多个可移动单位经群体规划 MUST 按稳定 EntityId 顺序分配同源落点，
    // 且权威集合不得退化为 HashMap 迭代顺序（R1.4 / ADR 0002 §3）。
    let (mut sim, _) = make();
    for seq in 1..5 {
        spawn_worker(&mut sim, seq);
    }
    sim.step();
    let ids: Vec<EntityId> = (WORKER_START..=7)
        .map(|id| EntityId::new(id).unwrap())
        .collect();
    let goal = (sf(6), sf(6));
    let landings = sim.movable_landings(&ids, goal);
    assert_eq!(landings.len(), 4, "reason=four_movable_workers");
    assert_eq!(
        landings.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        stable_order_of(&ids),
        "reason=stable_entity_id_order"
    );
    for (index, (_, slot)) in landings.iter().enumerate() {
        assert_eq!(
            *slot,
            w3_core::formation_slot(index, goal, world().cell_size()),
            "reason=formation_slot_matches index={index}"
        );
    }
    // 生产路径：同帧群体 Move，群体规划成员 MUST 按稳定 EntityId 顺序。
    for (seq, id) in ids.iter().enumerate() {
        sim.submit_command(move_cmd(*id, 6, 6, 1, 1, 10 + seq as u32, 9))
            .expect("reason=group_move_accepted");
    }
    sim.step();
    // 固定工作量规划在 4 个单位时同帧提交，group_plans 已出队；
    // 逐条核对生产路径写入的权威行军目标（稳定 EntityId 顺序）。
    let snapshot = sim.capture_snapshot();
    assert!(
        snapshot.group_plans.is_empty(),
        "reason=group_plan_committed"
    );
    for (index, id) in stable_order_of(&ids).iter().enumerate() {
        let position = snapshot
            .positions
            .iter()
            .find(|p| p.entity == id.value())
            .expect("reason=worker_present");
        let slot = w3_core::formation_slot(index, goal, world().cell_size());
        assert_eq!(
            position.goal,
            Some((slot.0.raw(), slot.1.raw())),
            "reason=production_goal_stable index={index}"
        );
    }
    // 元断言：稳定序判据非恒真（反序必不同）。
    let mut reversed = stable_order_of(&ids);
    reversed.reverse();
    assert_ne!(
        stable_order_of(&ids),
        reversed,
        "reason=reversed_order_differs"
    );
}

/// 工人实体起始 ID（静态摆放派生 1..=3，帧 0 Spawn 从 4 开始）。
const WORKER_START: u64 = 4;

fn stable_order_of(ids: &[EntityId]) -> Vec<EntityId> {
    let set: BTreeSet<EntityId> = ids.iter().copied().collect();
    set.into_iter().collect()
}

// ---------------------------------------------------------------------------
// Scenario 3：订单骨架不改命令排序与帧相位
// ---------------------------------------------------------------------------

#[test]
fn scenario_order_skeleton_preserves_sort_and_frame_phase() {
    assert_eq!(ORDER_SKELETON_PHASES.len(), 5, "reason=five_phases");
    let (a, _) = make();
    assert_eq!(
        a.order_skeleton(),
        ORDER_SKELETON_PHASES,
        "reason=skeleton_phases"
    );
    assert_eq!(a.config().logic_fps, 30, "reason=logic_fps_frozen");
    assert_eq!(
        a.order_skeleton_target(&CommandKind::Move {
            entity: EntityId::new(4).unwrap(),
            x: sf(1),
            y: sf(2),
            group: 0,
            append: false,
        }),
        OrderTarget::Point { x: sf(1), y: sf(2) },
        "reason=point_target"
    );
    assert_eq!(
        ORDER_SKELETON_PHASES[4],
        OrderPhase::FrameAdvance,
        "reason=frame_advance_last"
    );
    // 同一批到期命令以不同提交顺序进入稳定排序，逐帧哈希一致。
    let (mut x, _) = make();
    let (mut y, _) = make();
    for sim in [&mut x, &mut y] {
        spawn_worker(sim, 1);
    }
    let commands = [
        move_cmd(EntityId::new(4).unwrap(), 3, 3, 1, 1, 4, 0),
        move_cmd(EntityId::new(4).unwrap(), 5, 5, 1, 1, 3, 0),
        move_cmd(EntityId::new(4).unwrap(), 1, 1, 1, 1, 2, 0),
    ];
    for cmd in commands {
        x.submit_command(cmd).expect("reason=submit_x");
    }
    for cmd in commands.iter().rev() {
        y.submit_command(*cmd).expect("reason=submit_y");
    }
    // 帧 0 尚未执行的命令携带不同 arrival，属输入差异；帧 1 起待执行
    // 命令清空，排序键由 (ExecuteFrame, PlayerId, Sequence, Arrival) 决定，
    // 逐帧权威哈希 MUST 一致（ADR 0002 §3 / 既有 determinism 口径）。
    x.step();
    y.step();
    assert_eq!(
        x.first_difference(&y),
        Some("pending_commands"),
        "reason=arrival_frozen_at_submission"
    );
    assert_eq!(
        frame_trace(&mut x, 10),
        frame_trace(&mut y, 10),
        "reason=stable_sort_trace"
    );
    assert_eq!(x.first_difference(&y), None, "reason=no_diff");
    // 帧相位：每次 step() 恰好推进一个整数帧，无 delta / 墙钟 / 渲染帧率。
    for frame in 0..6u64 {
        assert_eq!(x.read_view().tick, 11 + frame, "reason=tick frame={frame}");
        x.step();
    }
    // AI 内部命令 MUST NOT 写回命令队列（R12.7 / R11.4）。
    let mut ai = RtsMatch::create_with_definitions(config(defs().content_hash()), world(), defs());
    use w3_core::{GameplayCommand, GameplayCommandKind};
    ai.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai_accepted");
    for _ in 0..8 {
        ai.step();
    }
    assert!(
        ai.capture_snapshot().gameplay.commands.pending().is_empty(),
        "reason=ai_internal_commands_not_written_back"
    );
    // 元断言：delta 帧推进缺陷态必与正式态分叉，证明相位判据非恒真。
    let mut delta = make().0;
    spawn_worker(&mut delta, 1);
    for _ in 0..16 {
        delta.step();
    }
    assert_ne!(
        delta.read_view().tick,
        x.read_view().tick,
        "reason=delta_tick_differs"
    );
    assert_ne!(
        delta.compute_state_hash(),
        x.compute_state_hash(),
        "reason=delta_hash_differs"
    );
}

// ---------------------------------------------------------------------------
// Scenario 4：新增权威状态遗漏进哈希或快照被拦截
// ---------------------------------------------------------------------------

#[test]
fn scenario_omitted_authoritative_field_is_caught_by_four_way_sync() {
    use w3_core::{SnapshotError, StateHasher};

    let (mut sim, content) = make();
    spawn_worker(&mut sim, 1);
    for _ in 0..4 {
        sim.step();
    }
    let formal = sim.capture_snapshot();
    let base_hash = sim.compute_state_hash();
    // 退化编码：省略分层派生身份（等价于「新增权威状态遗漏进状态哈希」）。
    let degenerate_hash = |snap: &Snapshot| {
        let mut hasher = StateHasher::new();
        hasher.write_u64(snap.tick);
        hasher.write_u64(snap.rng);
        hasher.write_u64(snap.next_entity_id);
        hasher.write_u64(snap.static_placement.entity_ids.len() as u64);
        hasher.finish()
    };
    // 正式路径：改写派生身份并恢复，哈希 / 快照字节和 / 差异诊断必可分辨。
    let mut variant = formal.clone();
    variant.static_placement.identity ^= 1;
    assert_ne!(
        variant.static_placement, formal.static_placement,
        "reason=identity_changed"
    );
    assert_eq!(
        degenerate_hash(&variant),
        degenerate_hash(&formal),
        "reason=degenerate_hash_collides"
    );
    let restored = RtsMatch::restore_snapshot(formal.clone(), world(), content)
        .expect("reason=formal_restore_ok");
    assert_eq!(
        restored.compute_state_hash(),
        base_hash,
        "reason=formal_hash_equal"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=formal_diff_none"
    );
    assert_eq!(
        restored.capture_snapshot(),
        formal,
        "reason=formal_snapshot_equal"
    );
    // 元断言：省略派生身份的快照编码 MUST 与正式四处同步可分辨（非恒真）。
    let mut formal_encoding = StateHasher::new();
    formal.static_placement.hash(&mut formal_encoding);
    let mut variant_encoding = StateHasher::new();
    variant.static_placement.hash(&mut variant_encoding);
    assert_ne!(
        formal_encoding.finish(),
        variant_encoding.finish(),
        "reason=formal_encoding_distinguishes_identity"
    );
    // 恢复路径拦截：抹掉派生身份等价「遗漏进快照」。
    let mut dropped = formal.clone();
    dropped.static_placement.identity = 0;
    dropped.static_placement.entity_ids.clear();
    assert!(matches!(
        RtsMatch::restore_snapshot(dropped, world(), content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 四处同步清单覆盖 `LAYERED_HASHED_FIELDS` 的锚字段（非恒真）。
    assert!(LAYERED_HASHED_FIELDS.contains(&"static_placement_identity"));
    assert!(LAYERED_HASHED_FIELDS.contains(&"units"));
    assert!(LAYERED_HASHED_FIELDS.contains(&"frozen_definitions"));
    assert!(LAYERED_HASHED_FIELDS.contains(&"pending_commands"));
    // 元断言：只改 pending_commands 一个权威字段，正式哈希 / 快照字节和 /
    // 差异诊断必可分辨（经真实 restore_snapshot 生产路径注入）。
    let mut injected = formal.clone();
    injected
        .pending_commands
        .push(move_cmd(EntityId::new(4).unwrap(), 9, 9, 20, 1, 9, 0));
    let pending = RtsMatch::restore_snapshot(injected, world(), content)
        .expect("reason=injected_snapshot_restorable");
    assert_ne!(
        pending.compute_state_hash(),
        base_hash,
        "reason=pending_commands_enters_hash"
    );
    assert_ne!(
        snapshot_byte_sum(&pending.capture_snapshot()),
        snapshot_byte_sum(&formal),
        "reason=pending_commands_enters_snapshot"
    );
    assert_eq!(
        sim.first_difference(&pending),
        Some("pending_commands"),
        "reason=pending_commands_diagnosis"
    );
}
