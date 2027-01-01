//! 玩法层组织架构的反向验证（改坏验红 / `CODEBUDDY.md §5` 形态① / ②）。
//!
//! 形态①：**测试内构造缺陷态 + 元断言防退化**。四类缺陷态都真经生产路径
//! `create_with_definitions` / `submit_command` / `step()` /
//! `capture_snapshot()` / `restore_snapshot()` / `compute_state_hash()` /
//! `first_difference()` 注入，同一判据正式态必通过、缺陷态必失败，并用
//! `assert_ne!` 元断言防止判据退化为恒真。
//!
//! 四类缺陷态：① 订单队列 / 权威集合退化为 `HashMap` 迭代顺序；
//! ② 引入 delta 帧推进；③ 旁路订单归属校验；
//! ④ 新增权威状态遗漏进状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照。
//!
//! 全部数值为编译期合成原创整数 `[待核]`，零文件 IO、零资产、无 `f32` / `f64`
//! （ADR 0001 / 0002 / 0004）。本 change 不新增权威状态字段，四处同步与
//! `SNAPSHOT_VERSION` 契约一字不动。

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use w3_core::{
    Command, CommandKind, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    MatchConfig, NeutralBuildingKind, ORDER_SKELETON_PHASES, RtsMatch, SimFixed, Snapshot,
    SnapshotError, StateHasher, StaticPlacement, StaticWorld, UnitDef, formation_slot,
};

const SEED: u64 = 0x5eed;
const WORKER_DEF: u32 = 7;
const TOWN_HALL_DEF: u32 = 8;
const GOLD_MINE_DEF: u32 = 9;
const NEUTRAL_DEF: u32 = 10;
const WORKER_ID: u64 = 4;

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
            owner: 14,
            cell_x: 2,
            cell_y: 2,
        },
    );
    placements.insert(
        3,
        StaticPlacement {
            def_id: NEUTRAL_DEF,
            owner: 14,
            cell_x: 3,
            cell_y: 3,
        },
    );
    let mut roles = BTreeMap::new();
    roles.insert(
        WORKER_DEF,
        FactionUnitRole {
            slot: FactionSlot::First,
            is_building: false,
            requires_blight: false,
            uprootable: false,
            is_worker: true,
            is_undead: false,
        },
    );
    roles.insert(
        TOWN_HALL_DEF,
        FactionUnitRole {
            slot: FactionSlot::First,
            is_building: true,
            requires_blight: false,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    );
    let mut categories = BTreeMap::new();
    categories.insert(NEUTRAL_DEF, NeutralBuildingKind::Tavern);
    FrozenDefinitions::new(
        vec![
            (WORKER_DEF, worker_def()),
            (TOWN_HALL_DEF, building_def()),
            (GOLD_MINE_DEF, building_def()),
            (NEUTRAL_DEF, building_def()),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_static_placements(placements)
    .with_faction_unit_roles(roles)
    .with_neutral_buildings(categories)
}

fn config(content: u64) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: content,
    }
}

fn make() -> (RtsMatch, u64) {
    let frozen = defs();
    let content = frozen.content_hash();
    (
        RtsMatch::create_with_definitions(config(content), StaticWorld::default(), frozen),
        content,
    )
}

fn restore(snapshot: Snapshot, content: u64) -> Result<RtsMatch, SnapshotError> {
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
}

fn snapshot_byte_sum(snapshot: &Snapshot) -> u64 {
    format!("{snapshot:?}")
        .into_bytes()
        .iter()
        .fold(0u64, |sum, byte| sum.wrapping_add(u64::from(*byte)))
}

fn spawn_worker(sim: &mut RtsMatch, player: u8, sequence: u32) {
    sim.submit_command(Command::new(
        Frame::new(0),
        player,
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

/// 确定性扰乱哈希器：仅用于在测试侧构造「`HashMap` 迭代顺序」等价缺陷态，
/// 绝不进入权威状态 / 状态哈希 / 快照（ADR 0002 §6 禁 `DefaultHasher`）。
#[derive(Default)]
struct ScrambleHasher(u64);

impl Hasher for ScrambleHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.wrapping_mul(0x100_0000_01b3) ^ u64::from(*byte);
        }
    }
}

type ScrambleMap<V> = HashMap<EntityId, V, BuildHasherDefault<ScrambleHasher>>;

/// 缺陷态①：`HashMap` 迭代顺序（权威集合 / 订单队列的无序枚举）。
fn hashmap_order(ids: &[EntityId]) -> Vec<EntityId> {
    let mut map: ScrambleMap<u32> = HashMap::default();
    for (index, id) in ids.iter().enumerate() {
        map.insert(*id, index as u32);
    }
    map.keys().copied().collect()
}

/// 正式态：稳定 `EntityId` 顺序（`BTreeSet`）。
fn stable_order(ids: &[EntityId]) -> Vec<EntityId> {
    let set: BTreeSet<EntityId> = ids.iter().copied().collect();
    set.into_iter().collect()
}

/// 判据：落点 MUST 按稳定 `EntityId` 顺序、且与同源 formation_slot 一致。
fn stable_landing_judgement(landings: &[(EntityId, (SimFixed, SimFixed))]) -> bool {
    let goal = (sf(6), sf(6));
    let cell = SimFixed::ONE;
    landings.iter().enumerate().all(|(index, (id, slot))| {
        landings[index.saturating_add(1)..]
            .iter()
            .all(|(next, _)| id < next)
            && *slot == formation_slot(index, goal, cell)
    })
}

// ---------------------------------------------------------------------------
// 缺陷态①：HashMap 迭代顺序
// ---------------------------------------------------------------------------

#[test]
fn reverse_validation_hashmap_order_formal_passes_the_same_assertion() {
    let ids = [1u64, 2, 3, 4, 5, 6, 7]
        .iter()
        .map(|id| EntityId::new(*id).unwrap())
        .collect::<Vec<_>>();
    let formal = stable_order(&ids);
    let degenerate = hashmap_order(&ids);
    // 元断言：缺陷态确实是同一集合的不同枚举顺序（判据非恒真）。
    assert_eq!(
        formal.iter().copied().collect::<BTreeSet<_>>(),
        degenerate.iter().copied().collect::<BTreeSet<_>>(),
        "reason=degenerate_is_permutation"
    );
    assert_ne!(
        formal, degenerate,
        "reason=hashmap_order_differs_from_stable"
    );
    let goal = (sf(6), sf(6));
    let formal_landings: Vec<_> = formal
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, formation_slot(index, goal, SimFixed::ONE)))
        .collect();
    let degenerate_landings: Vec<_> = degenerate
        .iter()
        .enumerate()
        .map(|(index, id)| (*id, formation_slot(index, goal, SimFixed::ONE)))
        .collect();
    assert!(
        stable_landing_judgement(&formal_landings),
        "reason=formal_landings_stable"
    );
    assert!(
        !stable_landing_judgement(&degenerate_landings),
        "reason=degenerate_landings_must_fail"
    );
    // 元断言：正式 / 缺陷落点 MUST 可分辨。
    assert_ne!(
        formal_landings, degenerate_landings,
        "reason=landings_distinguishable"
    );
}

#[test]
fn reverse_validation_hashmap_order_degenerate_fails_the_same_assertion() {
    let (mut sim, _) = make();
    spawn_worker(&mut sim, 1, 1);
    sim.step();
    let formal =
        sim.movable_selection(&[EntityId::new(WORKER_ID).unwrap(), EntityId::new(1).unwrap()]);
    assert_eq!(
        formal,
        vec![EntityId::new(WORKER_ID).unwrap()],
        "reason=filter_formal"
    );
    // 生产路径注入：同一批到期命令按两种枚举顺序提交（稳定排序键不变）。
    let id = EntityId::new(WORKER_ID).unwrap();
    let (mut formal_sim, _) = make();
    let (mut degenerate_sim, _) = make();
    for sim in [&mut formal_sim, &mut degenerate_sim] {
        spawn_worker(sim, 1, 1);
    }
    let commands = [
        move_cmd(id, 2, 2, 1, 1, 2, 0),
        move_cmd(id, 3, 3, 1, 1, 3, 0),
        move_cmd(id, 4, 4, 1, 1, 4, 0),
    ];
    for cmd in stable_order_iter(&commands) {
        formal_sim
            .submit_command(cmd)
            .expect("reason=formal_submit");
    }
    // 缺陷态：按 HashMap 迭代顺序（由序号键扰乱）提交同一批命令。
    let mut scrambled: ScrambleMap<Command> = HashMap::default();
    for (index, cmd) in commands.iter().enumerate() {
        scrambled.insert(EntityId::new(index as u64 + 1).unwrap(), *cmd);
    }
    for (_, cmd) in scrambled.iter() {
        degenerate_sim
            .submit_command(*cmd)
            .expect("reason=degenerate_submit");
    }
    // 帧 0 抵达序号不同属输入差异；帧 1 起排序键由 Sequence 决定，
    // 逐帧哈希 MUST 一致，证明权威集合未退化为 HashMap 迭代顺序。
    formal_sim.step();
    degenerate_sim.step();
    assert_eq!(
        formal_sim.first_difference(&degenerate_sim),
        Some("pending_commands"),
        "reason=arrival_frozen"
    );
    for _ in 0..8 {
        formal_sim.step();
        degenerate_sim.step();
        assert_eq!(
            formal_sim.compute_state_hash(),
            degenerate_sim.compute_state_hash(),
            "reason=stable_sort_immune_to_hashmap_order"
        );
    }
    assert_eq!(
        formal_sim.first_difference(&degenerate_sim),
        None,
        "reason=no_diff"
    );
}

fn stable_order_iter(commands: &[Command; 3]) -> Vec<Command> {
    let mut ordered = commands.to_vec();
    ordered.sort_by_key(|c| (c.execute_frame.value(), c.player_id, c.sequence));
    ordered
}

// ---------------------------------------------------------------------------
// 缺陷态②：delta 帧推进
// ---------------------------------------------------------------------------

/// 判据：每个整数帧恰好 +1（无 delta / 墙钟 / 渲染帧率）。
fn integer_frame_judgement(ticks: &[u64]) -> bool {
    ticks
        .windows(2)
        .all(|pair| pair[1] == pair[0].saturating_add(1))
}

#[test]
fn reverse_validation_delta_frame_formal_passes_the_same_assertion() {
    let (mut sim, _) = make();
    spawn_worker(&mut sim, 1, 1);
    let mut ticks = vec![sim.read_view().tick];
    for _ in 0..8 {
        sim.step();
        ticks.push(sim.read_view().tick);
    }
    assert!(
        integer_frame_judgement(&ticks),
        "reason=formal_integer_frames"
    );
    assert_eq!(sim.config().logic_fps, 30, "reason=logic_fps_frozen");
    assert_eq!(ORDER_SKELETON_PHASES[4], w3_core::OrderPhase::FrameAdvance);
    // 元断言：缺陷态的 delta 序列 MUST 与正式序列可分辨（非恒真）。
    let delta_ticks: Vec<u64> = (0..=8).map(|frame| frame * 2).collect();
    assert!(
        !integer_frame_judgement(&delta_ticks),
        "reason=delta_ticks_must_fail"
    );
    assert_ne!(ticks, delta_ticks, "reason=delta_ticks_distinguishable");
}

/// 判据：快照恢复后 MUST 从帧 N 继续（帧号不跳变，ADR 0002 §7）。
fn restore_tick_judgement(formal_tick: u64, restored_tick: u64) -> bool {
    formal_tick == restored_tick
}

#[test]
fn reverse_validation_delta_frame_degenerate_fails_the_same_assertion() {
    let (mut sim, content) = make();
    spawn_worker(&mut sim, 1, 1);
    for _ in 0..4 {
        sim.step();
    }
    let formal = sim.capture_snapshot();
    let formal_ticks = vec![formal.tick, formal.tick + 1, formal.tick + 2];
    assert!(
        integer_frame_judgement(&formal_ticks),
        "reason=formal_still_passes"
    );
    // 缺陷态：经真实 restore_snapshot 生产路径注入「delta 帧推进」(+2)。
    let mut delta_snapshot = formal.clone();
    delta_snapshot.tick = delta_snapshot.tick.saturating_add(2);
    let delta_match = restore(delta_snapshot, content).expect("reason=delta_state_injected");
    // 同一判据：正式态通过、缺陷态必失败。
    let restored = restore(formal.clone(), content).expect("reason=formal_restore_ok");
    assert!(
        restore_tick_judgement(formal.tick, restored.read_view().tick),
        "reason=formal_restore_passes"
    );
    assert!(
        !restore_tick_judgement(formal.tick, delta_match.read_view().tick),
        "reason=delta_fails_same_assertion"
    );
    // 元断言：delta 缺陷态经生产哈希 / 差异诊断 / 快照字节和必被拦截。
    assert_ne!(
        delta_match.read_view().tick,
        formal.tick,
        "reason=delta_tick_differs"
    );
    assert_ne!(
        delta_match.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=delta_enters_hash"
    );
    assert_eq!(
        sim.first_difference(&delta_match),
        Some("tick"),
        "reason=tick_diagnosis"
    );
    assert_ne!(
        snapshot_byte_sum(&delta_match.capture_snapshot()),
        snapshot_byte_sum(&formal),
        "reason=delta_enters_snapshot"
    );
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=formal_hash_equal"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=formal_diff_none"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态③：旁路订单归属校验
// ---------------------------------------------------------------------------

/// 判据：敌方单位 MUST NOT 收到本方的 Move（订单归属校验生效）。
fn ownership_filter_judgement(order: w3_core::OrderRecord) -> bool {
    order == w3_core::OrderRecord::Idle
}

#[test]
fn reverse_validation_ownership_formal_passes_the_same_assertion() {
    let (mut sim, _) = make();
    spawn_worker(&mut sim, 1, 1);
    spawn_worker(&mut sim, 2, 2);
    // 生产路径：玩家 1 对玩家 2 的单位下达 Move，MUST 被 is_actionable 拒绝。
    sim.submit_command(move_cmd(EntityId::new(5).unwrap(), 9, 9, 1, 1, 3, 0))
        .expect("reason=enemy_move_accepted_at_queue");
    sim.step();
    sim.step();
    let snapshot = sim.capture_snapshot();
    let enemy_order = snapshot
        .positions
        .iter()
        .find(|p| p.entity == 5)
        .expect("reason=enemy_present")
        .order;
    assert!(
        ownership_filter_judgement(enemy_order),
        "reason=formal_ownership_filters"
    );
    // 元断言：缺陷态（旁路）MUST 可分辨。
    let degenerate = w3_core::OrderRecord::Move {
        x: sf(9).raw(),
        y: sf(9).raw(),
        group: 0,
    };
    assert!(
        !ownership_filter_judgement(degenerate),
        "reason=degenerate_must_fail"
    );
    assert_ne!(enemy_order, degenerate, "reason=ownership_distinguishable");
}

#[test]
fn reverse_validation_ownership_degenerate_fails_the_same_assertion() {
    let (mut sim, content) = make();
    spawn_worker(&mut sim, 1, 1);
    spawn_worker(&mut sim, 2, 2);
    sim.step();
    let formal = sim.capture_snapshot();
    // 缺陷态：经真实 restore_snapshot 注入「旁路归属校验」改写敌方订单。
    let mut injected = formal.clone();
    let record = injected
        .positions
        .iter_mut()
        .find(|p| p.entity == 5)
        .expect("reason=enemy_present");
    record.order = w3_core::OrderRecord::Move {
        x: sf(9).raw(),
        y: sf(9).raw(),
        group: 0,
    };
    let degenerate = restore(injected, content).expect("reason=injected_snapshot_restorable");
    let order = degenerate
        .capture_snapshot()
        .positions
        .iter()
        .find(|p| p.entity == 5)
        .expect("reason=enemy_present")
        .order;
    assert!(
        !ownership_filter_judgement(order),
        "reason=degenerate_fails_assertion"
    );
    // 正式态同一生产路径的敌方订单仍为 Idle。
    let restored = restore(formal, content).expect("reason=formal_restore_ok");
    let formal_order = restored
        .capture_snapshot()
        .positions
        .iter()
        .find(|p| p.entity == 5)
        .expect("reason=enemy_present")
        .order;
    assert!(
        ownership_filter_judgement(formal_order),
        "reason=formal_passes_assertion"
    );
    // 元断言：正式 / 缺陷哈希与差异诊断 MUST 可分辨。
    assert_ne!(
        restored.compute_state_hash(),
        degenerate.compute_state_hash(),
        "reason=ownership_enters_hash"
    );
    assert_eq!(
        restored.first_difference(&degenerate),
        Some("units"),
        "reason=diagnosis"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态④：新增权威状态遗漏进状态哈希 / 快照
// ---------------------------------------------------------------------------

/// 正式派生身份编码（生产路径的 FNV-1a 段）。
fn formal_layer_hash(state: &w3_core::StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 缺陷态：省略派生身份（等价于「新增权威状态遗漏进状态哈希」）。
fn degenerate_layer_hash(state: &w3_core::StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.entity_ids.len() as u64);
    for &id in &state.entity_ids {
        hasher.write_u64(id);
    }
    hasher.finish()
}

#[test]
fn reverse_validation_omitted_hash_field_formal_passes_the_same_assertion() {
    let (mut sim, _) = make();
    spawn_worker(&mut sim, 1, 1);
    for _ in 0..4 {
        sim.step();
    }
    let snapshot = sim.capture_snapshot();
    // 固定基线判据：任一权威字段（含分层派生身份）漏接哈希即令本断言变红。
    assert_eq!(
        sim.compute_state_hash(),
        // M4 v24：新增效果组合分派权威状态进入 FNV-1a 链尾，基线按新实现
        // 重取，不沿用 v23 值；漏接任一字段本断言仍必变红。
        // C24 v25：新增整数帧权威时效运行态进入链尾，基线按新实现
        // 两次实跑重取（0xe0573e271a720dc8），不沿用 v24 值。
        // C25 v26：新增光环深层权威字段进入单位与光环哈希段，基线按
        // 新实现两次实跑重取（0xe5ed35c19e5bcd4d），不沿用 v25 值。
        // C26 v27：新增权威波前运行态进入 FNV-1a 链尾，基线按新实现
        // 两次实跑重取（0xbcec36199d2ca5a7），不沿用 v26 值。
        // C27 v28：新增深层判据权威运行态进入 FNV-1a 链尾，基线按新实现
        // 两次实跑重取（0x17662ba1727d1077），不沿用 v27 值。
        // C10：`hash_faction_unit_roles` 追加 `is_undead` 定义层字节，
        // 该夹具的 `config.content_hash` 随之变化，按新实现两次实跑重取；
        // golden hash 按新实现两次实跑复核、三版本号 29。
        // C28 v29：真实联盟矩阵与等级门运行态进入 FNV-1a 链尾，基线
        // 按新实现两次实跑重取（0xc2a7a6e0ec9fe9bc），不沿用 v28 值。
        // v30（2027-01-01 多 AI 目标）：`AiState.targets` 有序集合取代
        // Option tag 编码，逐帧哈希布局实质变化；按新实现两次实跑重取
        //（0x7b8c8a0a2bd2680a），不沿用 v29 值、不声称逐字节不变。
        // v31（ai-build-placement-authority）：施工占位 / 已完工占地两条
        // 权威字段追加进 `WorldGameplayState::hash` 的 FNV-1a 链，布局
        // 实质变化；按新实现两次实跑重取（0xe1964f09f062840a），
        // 不沿用 v30 值、不声称逐字节不变。
        // v32（ai-harvest-lumber）：木材工人往返 / 拒单计数两条权威
        // 字段追加进 `WorldGameplayState::hash` 的 FNV-1a 链，布局
        // 实质变化；按新实现两次实跑重取（0x03fd004ea799a00a），
        // 不沿用 v31 值、不声称逐字节不变。
        // v33（ai-captain-and-waves）：captain 四态机 / 编组、进攻、
        // 撤退权威容器 `captains` 追加进同一条 FNV-1a 链，布局实质
        // 变化；按新实现两次实跑重取（0x9dbeaaf4cb5fce0a），
        // 不沿用 v32 值、不声称逐字节不变。
        0x9dbeaaf4cb5fce0a,
        "reason=layered_hash_chain_baseline"
    );
    let mut variant = snapshot.static_placement.clone();
    variant.identity ^= 1;
    // 正式：只差派生身份两个状态 MUST 可分辨。
    assert_ne!(
        formal_layer_hash(&snapshot.static_placement),
        formal_layer_hash(&variant),
        "reason=formal_encoding_distinguishes_identity"
    );
    // 元断言：缺陷态编码 MUST 与正式编码不同（判据非恒真）。
    assert_eq!(
        degenerate_layer_hash(&snapshot.static_placement),
        degenerate_layer_hash(&variant),
        "reason=degenerate_encoding_collides"
    );
    assert_ne!(
        formal_layer_hash(&variant),
        degenerate_layer_hash(&variant),
        "reason=formal_and_degenerate_differ"
    );
}

#[test]
fn reverse_validation_omitted_snapshot_field_is_rejected_by_production_path() {
    let (mut sim, content) = make();
    spawn_worker(&mut sim, 1, 1);
    for _ in 0..4 {
        sim.step();
    }
    let formal = sim.capture_snapshot();
    let formal_sum = snapshot_byte_sum(&formal);
    // 缺陷态：抹掉派生身份 / 生成顺序（等价「遗漏进快照」）。
    let mut dropped = formal.clone();
    dropped.static_placement.identity = 0;
    dropped.static_placement.entity_ids.clear();
    assert_ne!(
        snapshot_byte_sum(&dropped),
        formal_sum,
        "reason=snapshot_bytes_differ"
    );
    assert!(matches!(
        restore(dropped, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 正式态：restore → capture → hash 全绿，四处同步完整。
    let restored = restore(formal.clone(), content).expect("reason=formal_restore_ok");
    assert_eq!(
        snapshot_byte_sum(&restored.capture_snapshot()),
        formal_sum,
        "reason=bytes_equal"
    );
    assert_eq!(
        restored.compute_state_hash(),
        sim.compute_state_hash(),
        "reason=hash_equal"
    );
    assert_eq!(sim.first_difference(&restored), None, "reason=diff_none");
    // 元断言：正式 / 缺陷态 MUST 可分辨（判据非恒真）。
    let mut variant = formal.clone();
    variant.static_placement.identity ^= 1;
    assert_ne!(
        formal.static_placement, variant.static_placement,
        "reason=variant_differs"
    );
    assert_eq!(
        formal
            .static_placement
            .first_difference(&variant.static_placement),
        Some("static_placement_identity"),
        "reason=diagnosis_names_omitted_field"
    );
}
