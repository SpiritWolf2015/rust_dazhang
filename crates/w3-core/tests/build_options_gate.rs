//! 伞 change 第 10 项 `Build` ②生产者能力门的正向 / 中性 / 反向验证。
//!
//! 经 `w3-core` 公开 API 走真实命令面：`Build` 提交、`step()` 逐整数帧推进、
//! `capture_snapshot()` / `restore_snapshot()` / `compute_state_hash()`。
//! 全部 fixture 为合成原创整数，零文件资产、零墙钟、零浮点（ADR 0001 /
//! 0002 / 0004）。覆盖：工人 `Builds=` 建造菜单选中祭坛、`active` 施工占位
//! → `occupied_cells` 完工占地、两表全空的中性放行逐字节不变，以及
//! 「`Trains=` 训练表误命中建造」的形态①反例元断言。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch, SCALE, SimFixed, StaticWorld,
    UnitCostDef, UnitDef,
};

/// 工人 / 祭坛 / 兵营 / 塔 / 英雄（合成 DefId，非导出真值）。
const WORKER: DefId = 7;
const ALTAR: DefId = 8;
const BARRACKS: DefId = 9;
const TOWER: DefId = 10;
const HERO: DefId = 11;
/// 施工整数帧数（30 Hz，ADR 0002 §2）。
const BUILD_FRAMES: u32 = 3;

fn unit_def(hp: i64, speed_raw: i64, train_frames: u32) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 0,
        range_raw: SCALE,
        supply: 0,
        train_frames,
    }
}

fn zero_cost() -> UnitCostDef {
    UnitCostDef {
        gold_cost: 0,
        lumber_cost: 0,
        food_used: 0,
        food_made: 0,
    }
}

/// 定义层夹具：造价 / 角色固定，两张能力表由各用例显式注入。
fn defs(
    training: BTreeMap<DefId, BTreeSet<DefId>>,
    menu: BTreeMap<DefId, BTreeSet<DefId>>,
) -> FrozenDefinitions {
    let mut costs = BTreeMap::new();
    for id in [WORKER, ALTAR, BARRACKS, TOWER, HERO] {
        costs.insert(
            id,
            if id == ALTAR {
                UnitCostDef {
                    gold_cost: 1,
                    ..zero_cost()
                }
            } else {
                zero_cost()
            },
        );
    }
    let roles: BTreeMap<DefId, FactionUnitRole> = [WORKER, ALTAR, BARRACKS, TOWER, HERO]
        .into_iter()
        .map(|id| {
            let is_building = id == ALTAR || id == BARRACKS || id == TOWER;
            (
                id,
                FactionUnitRole {
                    slot: FactionSlot::First,
                    is_building,
                    requires_blight: false,
                    uprootable: false,
                    is_worker: id == WORKER,
                    is_undead: false,
                },
            )
        })
        .collect();
    FrozenDefinitions::new(
        vec![
            (WORKER, unit_def(100, 3 * SCALE, 1)),
            (ALTAR, unit_def(200, 0, BUILD_FRAMES)),
            (BARRACKS, unit_def(200, 0, BUILD_FRAMES)),
            (TOWER, unit_def(120, 0, 1)),
            (HERO, unit_def(100, 2 * SCALE, 1)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("reason=definitions_valid")
    .with_unit_costs(costs)
    .with_production_options(training)
    .with_build_options(menu)
    .with_faction_unit_roles(roles)
}

/// `Trains=` 训练表：键是建筑，值是可训练单位；故意登记「工人 → 塔」
/// 作为「②门误用训练表」的缺陷态证据。
fn training() -> BTreeMap<DefId, BTreeSet<DefId>> {
    BTreeMap::from([
        (ALTAR, BTreeSet::from([HERO])),
        (WORKER, BTreeSet::from([TOWER])),
    ])
}

/// `Builds=` 建造菜单：键是工人，值是可建造建筑清单（含祭坛 / 兵营，不含塔）。
fn build_menu() -> BTreeMap<DefId, BTreeSet<DefId>> {
    BTreeMap::from([(WORKER, BTreeSet::from([ALTAR, BARRACKS]))])
}

/// 创建对局并在 frame 0 生成一个工人（id 1），用一次 `Gather` 攒 1 金。
fn make(definitions: FrozenDefinitions) -> (RtsMatch, u64, EntityId) {
    let content = definitions.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        definitions,
    );
    let worker = EntityId::new(1).expect("reason=worker_id");
    sim.submit_command(Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: SimFixed::ZERO,
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).expect("reason=integer_speed"),
            attack_damage: 0,
            attack_range: SimFixed::ONE,
            unit_def: WORKER,
            facing: 0,
        },
    ))
    .expect("reason=spawn_accepted");
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::Gather {
            unit: worker,
            mine: EntityId::NONE,
        },
    ))
    .expect("reason=gather_accepted");
    sim.step();
    (sim, content, worker)
}

fn build(worker: EntityId, unit_def: DefId, cell_x: i32, cell_y: i32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(1),
        1,
        1,
        GameplayCommandKind::Build {
            worker,
            unit_def,
            cell_x,
            cell_y,
        },
    )
}

/// 形态①反例：`can_produce(工人, 祭坛)` 恒 false（EI 阻断根因），
/// 新 ②门按 `can_build` 接受「工人 → 祭坛」并登记施工占位，帧推进后完工
/// 进 `occupied_cells`、生成建筑实体，快照往返与状态哈希一致。
#[test]
fn build_menu_admits_worker_altar_and_completes_at_cell() {
    let definitions = defs(training(), build_menu());
    assert!(
        !definitions.can_produce(WORKER, ALTAR),
        "reason=defective_old_lookup_must_fail"
    );
    assert!(
        definitions.can_build(WORKER, ALTAR),
        "reason=build_menu_must_admit_altar"
    );
    let (mut sim, content, worker) = make(definitions.clone());
    sim.submit_gameplay_command(build(worker, ALTAR, 4, 3))
        .expect("reason=altar_build_accepted");
    sim.step(); // frame 1：登记施工占位，阶段 8 递减一次。
    let snapshot = sim.capture_snapshot();
    let placement = snapshot.gameplay.building_placements.active[&(4, 3)];
    assert_eq!(
        placement.unit_def, ALTAR,
        "reason=altar_placement_registered"
    );
    assert_eq!(placement.worker, worker, "reason=worker");
    assert_eq!(placement.owner, 1, "reason=owner");
    assert_eq!(
        placement.remaining_frames,
        u64::from(BUILD_FRAMES) - 1,
        "reason=remaining_frames_decrements_once_per_frame"
    );
    assert_eq!(snapshot.gameplay.players[&1].gold, 0, "reason=cost_charged");
    assert!(
        snapshot
            .gameplay
            .building_placements
            .occupied_cells
            .is_empty(),
        "reason=cell_not_occupied_before_completion"
    );

    // 施工权威态经快照往返与 `compute_state_hash()` 逐字节一致。
    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        content,
    )
    .expect("reason=snapshot_roundtrip");
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=state_hash_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=first_difference_clean"
    );
    for _ in 0..BUILD_FRAMES {
        sim.step();
        restored.step();
    }
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=state_hash_after_frames"
    );
    let done = sim.capture_snapshot();
    assert!(
        done.gameplay.building_placements.active.is_empty(),
        "reason=placement_drained"
    );
    assert!(
        done.gameplay
            .building_placements
            .occupied_cells
            .contains(&(4, 3)),
        "reason=cell_occupied_on_completion"
    );
    let spawned = done
        .positions
        .iter()
        .find(|record| record.entity != worker.value())
        .expect("reason=altar_entity_exists");
    assert_eq!(spawned.def_id, ALTAR, "reason=altar_def_id");
    assert_eq!(spawned.x, 4 * SCALE + SCALE / 2, "reason=cell_center_x");
    assert_eq!(spawned.y, 3 * SCALE + SCALE / 2, "reason=cell_center_y");
}

/// 两表都为空（或仅训练表非空）时 ②门沿用 `is_actionable` 中性放行，
/// 既有逐字节行为不变：注入空建造菜单不改变 `defs_hash` 与逐帧权威哈希。
#[test]
fn empty_tables_keep_neutral_gate_byte_for_byte() {
    let empty_tables = defs(BTreeMap::new(), BTreeMap::new());
    let explicit_empty = empty_tables.clone().with_build_options(BTreeMap::new());
    assert_eq!(
        empty_tables.content_hash(),
        explicit_empty.content_hash(),
        "reason=empty_build_options_wrote_bytes"
    );
    let (mut base_sim, _, base_worker) = make(empty_tables.clone());
    let (mut probe_sim, _, probe_worker) = make(explicit_empty);
    base_sim
        .submit_gameplay_command(build(base_worker, ALTAR, 4, 3))
        .expect("reason=neutral_build_accepted");
    probe_sim
        .submit_gameplay_command(build(probe_worker, ALTAR, 4, 3))
        .expect("reason=neutral_build_accepted");
    base_sim.step();
    probe_sim.step();
    assert_eq!(
        base_sim.capture_snapshot(),
        probe_sim.capture_snapshot(),
        "reason=snapshot_byte_chain_changed"
    );
    assert_eq!(
        base_sim.compute_state_hash(),
        probe_sim.compute_state_hash(),
        "reason=state_hash_changed"
    );
    assert!(
        base_sim
            .capture_snapshot()
            .gameplay
            .building_placements
            .active
            .contains_key(&(4, 3)),
        "reason=neutral_gate_must_accept"
    );

    // 仅训练表非空时建造菜单仍为空，②门保持中性放行。
    let train_only = defs(training(), BTreeMap::new());
    let (mut sim, _, worker) = make(train_only);
    sim.submit_gameplay_command(build(worker, ALTAR, 4, 3))
        .expect("reason=neutral_build_accepted");
    sim.step();
    assert!(
        sim.capture_snapshot()
            .gameplay
            .building_placements
            .active
            .contains_key(&(4, 3)),
        "reason=neutral_gate_with_training_table"
    );
}

/// 建造菜单非空时 ②门只按 `can_build` 判定：训练表「工人 → 塔」不得
/// 误命中，未登记建筑显式拒单并登记计数，合法祭坛建造不受影响。
#[test]
fn build_menu_rejects_unregistered_building_and_ignores_training_table() {
    let definitions = defs(training(), build_menu());
    // 缺陷态等价物：旧 ②门用 `can_produce` 会放行塔，新 ②门必拒单。
    assert!(
        definitions.can_produce(WORKER, TOWER),
        "reason=defective_old_lookup_would_accept_tower"
    );
    assert!(
        !definitions.can_build(WORKER, TOWER),
        "reason=build_menu_must_reject_tower"
    );
    let (mut sim, _, worker) = make(definitions);
    sim.submit_gameplay_command(build(worker, TOWER, 5, 5))
        .expect("reason=reject_probe_submitted");
    sim.submit_gameplay_command(build(worker, ALTAR, 4, 3))
        .expect("reason=altar_build_accepted");
    sim.step();
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot
            .gameplay
            .neutral_buildings
            .placement_rejections
            .get(&TOWER)
            .copied(),
        Some(1),
        "reason=explicit_rejection_count"
    );
    assert_eq!(
        snapshot.gameplay.building_placements.active.len(),
        1,
        "reason=only_legal_placement"
    );
    assert!(
        snapshot
            .gameplay
            .building_placements
            .active
            .contains_key(&(4, 3)),
        "reason=altar_still_placed"
    );
    assert!(
        !snapshot
            .positions
            .iter()
            .any(|record| record.def_id == TOWER),
        "reason=no_tower_entity"
    );
}
