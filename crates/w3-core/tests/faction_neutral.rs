//! 四族角色 / 8 类中立建筑正向 CPU 回归（R2 / R4.6 / R9 / R1.4 / ADR 0002）。
//!
//! 全部经 `w3-core` 公开 API（`RtsMatch` / `capture_snapshot` /
//! `restore_snapshot` / `compute_state_hash` / `first_difference` / `step`）
//! 生产路径注入，非旁路模拟。全部 fixture 为合成原创整数（`[待核]`），
//! 零文件 IO、零资产、不含任何导出真值 / 具体单位名 / 四字符 rawcode
//! （ADR 0001 / 0004）。
//!
//! 证明「真参与结算」：腐地建造约束确实拒绝非法位置、中立建筑 MUST NOT
//! 响应 `Move`、酒馆 / 雇佣兵 / 实验室 / 巨龙招募真的产生单位、泉水真的
//! 改 HP、市场真的改资源、船坞 / 传送门真的改位置；新增权威状态四处同步
//! 与 `compute_defs_hash` 纳入。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, NEUTRAL_BUILDING_ID_BASE,
    NeutralBuildingInstance, NeutralBuildingKind, NeutralService, RtsMatch, SCALE, SimFixed,
    StaticWorld, UnitDef,
};

/// 合成单位定义（非真值，测试 fixture）。
fn unit_def(hp: i64, speed_raw: i64) -> UnitDef {
    UnitDef {
        hp,
        mana: 0,
        speed_raw,
        damage: 5,
        range_raw: SCALE,
        supply: 1,
        train_frames: 1,
    }
}

/// 需腐地约束的建筑 DefId（合成值）。
const BLIGHT_DEF: DefId = 200;
/// 招募 / 产出单位的 DefId（合成值）。
const PROVIDED_DEF: DefId = 100;

/// 构造一份注入四族角色 + 8 类中立建筑实例 + 单位定义的冻结定义。
///
/// `NeutralBuildingKind::ALL` 与 `NeutralService::ALL` 顺序一一对应，故第
/// `i` 类的实例索引与对应服务码均为 `i + 1`（数据驱动、无 ID 特判）。
fn injected_defs() -> FrozenDefinitions {
    let units = vec![
        (PROVIDED_DEF, unit_def(100, 3 * SCALE)),
        (BLIGHT_DEF, unit_def(200, 0)),
    ];
    let mut categories = BTreeMap::new();
    let mut instances = BTreeMap::new();
    let mut roles = BTreeMap::new();
    for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
        let def_id = 1000u32 + index as u32;
        let index = (index + 1) as u32;
        categories.insert(def_id, *kind);
        instances.insert(
            index,
            NeutralBuildingInstance {
                def_id,
                provided_unit_def: PROVIDED_DEF,
                service_amount: 40,
                x: 0,
                y: 0,
            },
        );
        roles.insert(
            def_id,
            FactionUnitRole {
                slot: FactionSlot::Neutral,
                is_building: true,
                requires_blight: false,
                uprootable: false,
                is_worker: false,
                is_undead: false,
            },
        );
    }
    // 四族席位各登记一条角色（R2 / S3）。
    for (index, slot) in FactionSlot::ALL.iter().enumerate() {
        roles.insert(
            2000 + index as u32,
            FactionUnitRole {
                slot: *slot,
                is_building: false,
                requires_blight: false,
                uprootable: false,
                is_worker: true,
                is_undead: false,
            },
        );
    }
    // 不死族式建筑：requires_blight = true（定义层数据驱动，非族名硬编码）。
    roles.insert(
        BLIGHT_DEF,
        FactionUnitRole {
            slot: FactionSlot::Third,
            is_building: true,
            requires_blight: true,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    );
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .unwrap()
        .with_faction_unit_roles(roles)
        .with_neutral_buildings(categories)
        .with_neutral_building_instances(instances)
}

/// 创建带注入定义的对局，返回 `(sim, content_hash)`。
fn create_sim() -> (RtsMatch, u64) {
    let defs = injected_defs();
    let content = defs.content_hash();
    let sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    (sim, content)
}

/// frame-0 生成两名玩家单位（id = 1 / 2），均位于原点（中立建筑交互半径内）。
fn setup_units(sim: &mut RtsMatch) -> (EntityId, EntityId) {
    for sequence in 1..=2u32 {
        sim.submit_command(Command::new(
            Frame::new(0),
            1,
            sequence,
            CommandKind::Spawn {
                x: SimFixed::ZERO,
                y: SimFixed::ZERO,
                hp: 100,
                speed: SimFixed::from_int(3).unwrap(),
                attack_damage: 0,
                attack_range: SimFixed::from_int(1).unwrap(),
                unit_def: 0,
                facing: 0,
            },
        ))
        .unwrap();
    }
    sim.step();
    (EntityId::new(1).unwrap(), EntityId::new(2).unwrap())
}

/// 提交一次中立建筑交互（复用既有 `BuyFromShop` 命令面，R9.3）。
fn interact(
    sim: &mut RtsMatch,
    frame: u64,
    sequence: u32,
    hero: EntityId,
    kind: NeutralBuildingKind,
) {
    let index = NeutralBuildingKind::ALL
        .iter()
        .position(|candidate| candidate == &kind)
        .unwrap() as u32
        + 1;
    let service_code = index; // 类别与 NeutralService::ALL 顺序一一对应。
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::BuyFromShop {
            hero,
            shop: index,
            shelf: service_code,
        },
    ))
    .unwrap();
}

// ---------------------------------------------------------------------------
// 定义层注入 → compute_defs_hash / 四族角色 / 创建时投影
// ---------------------------------------------------------------------------

/// 四族角色 / 8 类类别 / 实例段都进 `content_hash`（ADR 0004），
/// 且 `create_with_definitions` 把实例投影成 8 个无主中立建筑登记。
#[test]
fn injected_definitions_change_defs_hash_and_project_eight_neutral_buildings() {
    let base = FrozenDefinitions::empty();
    let injected = injected_defs();
    assert_ne!(
        base.content_hash(),
        injected.content_hash(),
        "reason=role_category_instance_segments_in_defs_hash"
    );
    // 三段各自变化都改变内容哈希（联机两端定义不一致显式拒绝）。
    let roles_only = base.clone().with_faction_unit_roles(BTreeMap::from([(
        1u32,
        FactionUnitRole {
            slot: FactionSlot::First,
            is_building: false,
            requires_blight: true,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    )]));
    assert_ne!(base.content_hash(), roles_only.content_hash());
    let categories_only = base
        .clone()
        .with_neutral_buildings(BTreeMap::from([(1u32, NeutralBuildingKind::Tavern)]));
    assert_ne!(base.content_hash(), categories_only.content_hash());
    let instances_only = base
        .clone()
        .with_neutral_building_instances(BTreeMap::from([(
            1u32,
            NeutralBuildingInstance {
                def_id: 1,
                provided_unit_def: 1,
                service_amount: 1,
                x: 0,
                y: 0,
            },
        )]));
    assert_ne!(base.content_hash(), instances_only.content_hash());

    // 四族角色 getter + 8 类类别 getter + 8 实例投影。
    assert_eq!(injected.faction_unit_roles().len(), 13);
    assert_eq!(injected.neutral_building_categories().len(), 8);
    let (sim, _) = create_sim();
    let state = sim.neutral_building_state();
    assert_eq!(
        state.registered.len(),
        8,
        "reason=eight_instances_projected"
    );
    for index in 1..=8u32 {
        let id = EntityId::new(NEUTRAL_BUILDING_ID_BASE + u64::from(index)).unwrap();
        assert!(state.registered.contains_key(&id));
    }
}

// ---------------------------------------------------------------------------
// R4.6 腐地建造约束：真拒绝非法位置 / 真产生建筑（复用 Train 命令面）
// ---------------------------------------------------------------------------

/// `requires_blight` 为真且目标格无腐地 → **真拒绝生产**并登记计数；
/// 先 `SeedBlight` 登记同格腐地 → 约束通过、真产生 speed==0 的建筑。
#[test]
fn blight_constraint_really_rejects_illegal_placement_and_allows_legal_one() {
    // 非法：无腐地格提交 Train(is_building=true)。
    let (mut sim_a, _) = create_sim();
    let (producer, _) = setup_units(&mut sim_a);
    sim_a
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::Train {
                producer,
                unit_def: BLIGHT_DEF,
                is_building: true,
            },
        ))
        .unwrap();
    sim_a.step();
    assert_eq!(
        sim_a
            .neutral_building_state()
            .placement_rejections
            .get(&BLIGHT_DEF)
            .copied(),
        Some(1),
        "reason=illegal_placement_is_rejected"
    );
    assert!(
        sim_a
            .capture_snapshot()
            .positions
            .iter()
            .find(|p| p.entity == producer.value())
            .unwrap()
            .gameplay
            .production
            .is_empty(),
        "reason=no_production_queue_on_rejection"
    );

    // 合法：先登记同格腐地，再提交同一 Train。
    let (mut sim_b, _) = create_sim();
    let (producer_b, _) = setup_units(&mut sim_b);
    sim_b
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::SeedBlight {
                source: producer_b,
                cell_x: 0,
                cell_y: 0,
            },
        ))
        .unwrap();
    sim_b
        .submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            2,
            GameplayCommandKind::Train {
                producer: producer_b,
                unit_def: BLIGHT_DEF,
                is_building: true,
            },
        ))
        .unwrap();
    sim_b.step();
    assert!(
        sim_b
            .neutral_building_state()
            .placement_rejections
            .is_empty(),
        "reason=legal_placement_not_rejected"
    );
    // 推进若干帧让生产完成：真产生一个 speed == 0 的建筑实体（R1.4）。
    for _ in 0..4 {
        sim_b.step();
    }
    let snapshot_b = sim_b.capture_snapshot();
    let buildings: Vec<_> = snapshot_b
        .positions
        .iter()
        .filter(|p| p.speed == 0)
        .collect();
    assert!(
        !buildings.is_empty(),
        "reason=legal_placement_really_produces_building"
    );
}

// ---------------------------------------------------------------------------
// R1.4：中立建筑 MUST NOT 响应 Move
// ---------------------------------------------------------------------------

/// 对已登记中立建筑实例提交 `Move` → 位置 / 登记 / 实体集合均不变。
#[test]
fn neutral_building_does_not_respond_to_move() {
    let (mut sim, _) = create_sim();
    let _ = setup_units(&mut sim);
    let building = EntityId::new(NEUTRAL_BUILDING_ID_BASE + 1).unwrap();
    let before = sim.neutral_building_state();
    let positions_before = sim.capture_snapshot().positions.len();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        1,
        CommandKind::Move {
            entity: building,
            x: SimFixed::from_int(50).unwrap(),
            y: SimFixed::from_int(50).unwrap(),
            group: 0,
            append: false,
        },
    ))
    .unwrap();
    sim.step();
    assert_eq!(
        sim.neutral_building_state(),
        before,
        "reason=neutral_building_registration_unchanged"
    );
    assert_eq!(
        sim.capture_snapshot().positions.len(),
        positions_before,
        "reason=no_entity_moved"
    );
    // 中立建筑不在 EntityStore / units 中，天然无位置可改。
    assert!(
        sim.capture_snapshot()
            .positions
            .iter()
            .all(|p| p.entity != building.value())
    );
}

// ---------------------------------------------------------------------------
// R9：8 类交互真参与结算
// ---------------------------------------------------------------------------

/// 4 个招募类服务（酒馆 / 雇佣兵 / 实验室 / 巨龙）真的产生单位实体。
#[test]
fn recruit_services_really_spawn_units() {
    for (kind, service) in [
        (NeutralBuildingKind::Tavern, NeutralService::RecruitHero),
        (
            NeutralBuildingKind::MercenaryCamp,
            NeutralService::RecruitMercenary,
        ),
        (
            NeutralBuildingKind::GoblinLaboratory,
            NeutralService::PurchaseGoblin,
        ),
        (
            NeutralBuildingKind::DragonRoost,
            NeutralService::RecruitDragon,
        ),
    ] {
        let (mut sim, _) = create_sim();
        let (hero, _) = setup_units(&mut sim);
        let before = sim.capture_snapshot().positions.len();
        interact(&mut sim, 1, 1, hero, kind);
        sim.step();
        let after = sim.capture_snapshot().positions.len();
        assert_eq!(after, before + 1, "reason={service:?}_spawns_one_unit");
        let state = sim.neutral_building_state();
        assert_eq!(state.spawned.len(), 1, "reason={service:?}_registered");
        assert_eq!(
            state.spawned.values().next().unwrap().service,
            service,
            "reason={service:?}_service_recorded"
        );
        assert_eq!(state.facts.len(), 1, "reason={service:?}_fact_recorded");
    }
}

/// 泉水恢复**真的改 HP**（经快照注入当前生命 < 上限后交互）。
#[test]
fn fountain_really_changes_hp() {
    let (mut sim, content) = create_sim();
    let (hero, _) = setup_units(&mut sim);
    // 经真实快照注入「当前 HP = 40 / 上限 100」（非旁路手搓）。
    let mut snapshot = sim.capture_snapshot();
    snapshot
        .positions
        .iter_mut()
        .find(|p| p.entity == hero.value())
        .unwrap()
        .hp = 40;
    let mut sim = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    interact(&mut sim, 1, 1, hero, NeutralBuildingKind::Fountain);
    sim.step();
    let hp = sim
        .capture_snapshot()
        .positions
        .iter()
        .find(|p| p.entity == hero.value())
        .unwrap()
        .hp;
    assert_eq!(hp, 80, "reason=service_amount_40_really_heals");
    assert_eq!(
        sim.neutral_building_state().restored.get(&hero).copied(),
        Some(40),
        "reason=restored_amount_is_authoritative"
    );
}

/// 市场兑换**真的改黄金 / 木材**（R9.3 走既有资源结算）。
#[test]
fn market_really_changes_resources() {
    let (mut sim, content) = create_sim();
    let (hero, _) = setup_units(&mut sim);
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.players.entry(1).or_default().gold = 1000;
    let mut sim = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    interact(&mut sim, 1, 1, hero, NeutralBuildingKind::Market);
    sim.step();
    let after = sim.capture_snapshot();
    let economy = after.gameplay.players.get(&1).unwrap();
    assert_eq!(economy.gold, 960, "reason=gold_really_deducted");
    assert_eq!(economy.lumber, 40, "reason=lumber_really_credited");
    assert_eq!(
        sim.neutral_building_state().trades.get(&hero).copied(),
        Some(w3_core::NeutralTradeRecord {
            gold_delta: -40,
            lumber_delta: 40,
        }),
        "reason=trade_is_authoritative"
    );
}

/// 船坞 / 传送门**真的改单位位置**（Q47.16 raw 坐标）。
#[test]
fn shipyard_and_portal_really_move_units() {
    for kind in [NeutralBuildingKind::Shipyard, NeutralBuildingKind::Portal] {
        let (mut sim, _) = create_sim();
        let (hero, _) = setup_units(&mut sim);
        let before_x = sim
            .capture_snapshot()
            .positions
            .iter()
            .find(|p| p.entity == hero.value())
            .unwrap()
            .x;
        interact(&mut sim, 1, 1, hero, kind);
        sim.step();
        let after_x = sim
            .capture_snapshot()
            .positions
            .iter()
            .find(|p| p.entity == hero.value())
            .unwrap()
            .x;
        assert_ne!(after_x, before_x, "reason={kind:?}_really_transfers");
        assert_eq!(
            sim.neutral_building_state().transfers.get(&hero).copied(),
            Some(1),
            "reason={kind:?}_transfer_counted"
        );
    }
}

/// 8 类全部登记且各自服务可交互（结构完整 + 数据驱动分发）。
#[test]
fn all_eight_neutral_categories_are_registered_and_interactable() {
    let (mut sim, content) = create_sim();
    let (hero, _) = setup_units(&mut sim);
    // 给足资源与血量差额，让兑换 / 恢复也能结算。
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.players.entry(1).or_default().gold = 10_000;
    // 泉水恢复需要当前 HP < 上限（否则恢复量为 0、服务显式拒单）。
    snapshot
        .positions
        .iter_mut()
        .find(|p| p.entity == hero.value())
        .unwrap()
        .hp = 40;
    let mut sim = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
        interact(&mut sim, 1, (index + 1) as u32, hero, *kind);
    }
    sim.step();
    let state = sim.neutral_building_state();
    assert_eq!(state.registered.len(), 8);
    // 4 招募 + 1 恢复 + 1 兑换 + 2 转移 = 8 次交互事实。
    assert_eq!(state.facts.len(), 8, "reason=all_eight_services_settled");
    assert_eq!(state.spawned.len(), 4, "reason=four_recruit_services");
    // transfers 按稳定 EntityId 聚合计数（两次转移都是同一 hero）。
    assert_eq!(
        state.transfers.get(&hero).copied(),
        Some(2),
        "reason=two_transfer_services"
    );
    assert!(state.restored.contains_key(&hero));
    assert!(state.trades.contains_key(&hero));
}

// ---------------------------------------------------------------------------
// 新增权威状态四处同步 + 状态哈希 + 快照
// ---------------------------------------------------------------------------

/// 注入 `neutral_buildings` 字段差异 → `compute_state_hash` /
/// `first_difference` / `capture_snapshot` 都能检出（ADR 0002 §6-8）。
#[test]
fn neutral_state_difference_is_detected_by_hash_first_difference_and_snapshot() {
    let (mut sim, content) = create_sim();
    let _ = setup_units(&mut sim);
    let base_hash = sim.compute_state_hash();
    let mut snapshot = sim.capture_snapshot();
    let hero = EntityId::new(1).unwrap();
    snapshot
        .gameplay
        .neutral_buildings
        .restored
        .insert(hero, 123);
    let altered = RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    assert_ne!(
        altered.compute_state_hash(),
        base_hash,
        "reason=state_hash_detects_neutral_field"
    );
    assert_eq!(
        sim.first_difference(&altered),
        Some("neutral_restored"),
        "reason=first_difference_locates_neutral_field"
    );
    assert_ne!(
        sim.capture_snapshot().gameplay.neutral_buildings,
        altered.capture_snapshot().gameplay.neutral_buildings,
        "reason=snapshot_carries_neutral_field"
    );
    // 快照往返后逐帧哈希继续一致（确定性）。
    let mut a = sim;
    let mut b = altered;
    a.step();
    b.step();
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "reason=difference_persists_after_step"
    );
}

/// 未注入本机角色表 / 实例段的 fallback：空角色 / 空类别 / 空实例，
/// 既有行为不变（client `synthetic_definitions()` 零改动编译）。
#[test]
fn un_injected_definitions_keep_empty_fallback() {
    let defs = FrozenDefinitions::new(
        vec![(1u32, unit_def(100, 3 * SCALE))],
        vec![],
        vec![],
        vec![],
    )
    .unwrap();
    assert!(defs.faction_unit_roles().is_empty());
    assert!(defs.neutral_building_categories().is_empty());
    assert!(defs.neutral_building_instances().is_empty());
    assert!(!defs.requires_blight(BLIGHT_DEF));
    assert!(defs.can_place_building(BLIGHT_DEF, &BTreeSet::new(), 0, 0));
    let content = defs.content_hash();
    let sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    assert!(sim.neutral_building_state().registered.is_empty());
}
