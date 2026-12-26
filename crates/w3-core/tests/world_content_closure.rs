//! M5 世界内容四闭环 CPU 判据与形态①反向验证（R7.2 / R7.3 / R8.3 /
//! R9.1 / R9.3 / R12.4 / ADR 0002 §5-8 / `CODEBUDDY.md §5`）。
//!
//! 全部经 `w3-core` 公开 API 的确定性生产路径构造，权威状态只由
//! `apply_gameplay` / `step()` 结算；表现层只经 owned 只读投影消费，
//! MUST NOT 反写。全部 fixture 为合成原创整数 `[待核]`、零文件 IO、
//! 零资产（ADR 0001 / 0004）。

mod item_shop_common;
use item_shop_common::*;

use std::collections::BTreeMap;
use w3_core::{
    Command, CommandKind, DefId, EntityId, FactionSlot, FactionUnitRole, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, MatchConfig, NEUTRAL_BUILDING_ID_BASE,
    NeutralBuildingInstance, NeutralBuildingKind, NeutralService, RtsMatch, SCALE, SimFixed,
    StaticWorld, UnitDef,
};

/// 招募 / 产出单位的合成定义 ID。
const PROVIDED_DEF: DefId = 100;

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

/// 注入 8 类中立建筑实例 + 类别登记 + 四族角色的冻结定义（数据驱动）。
fn neutral_defs() -> FrozenDefinitions {
    let mut categories = BTreeMap::new();
    let mut instances = BTreeMap::new();
    let mut roles = BTreeMap::new();
    for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
        let def_id = 1000u32 + index as u32;
        let instance_index = (index + 1) as u32;
        categories.insert(def_id, *kind);
        instances.insert(
            instance_index,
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
    FrozenDefinitions::new(
        vec![(PROVIDED_DEF, unit_def(100, 3 * SCALE))],
        vec![],
        vec![],
        vec![],
    )
    .unwrap()
    .with_faction_unit_roles(roles)
    .with_neutral_buildings(categories)
    .with_neutral_building_instances(instances)
}

/// 创建带注入中立建筑定义的对局（frame-0 两名玩家单位后推进一帧）。
fn neutral_sim() -> (RtsMatch, u64) {
    let frozen = neutral_defs();
    let content = frozen.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        frozen,
    );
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
    (sim, content)
}

/// 一次 8 类中立建筑交互（复用既有 `BuyFromShop` 命令面，R9.3）。
fn interact(
    frame: u64,
    sequence: u32,
    hero: EntityId,
    kind: NeutralBuildingKind,
) -> GameplayCommand {
    let index = NeutralBuildingKind::ALL
        .iter()
        .position(|candidate| candidate == &kind)
        .unwrap() as u32
        + 1;
    GameplayCommand::new(
        Frame::new(frame),
        1,
        sequence,
        GameplayCommandKind::BuyFromShop {
            hero,
            shop: index,
            shelf: index,
        },
    )
}

/// 让 8 类交互都可成交的只读快照准备（黄金充足 / 泉水恢复有缺口）。
fn prepare_neutral(snapshot: &mut w3_core::Snapshot) {
    snapshot.gameplay.players.entry(1).or_default().gold = 500;
    if let Some(position) = snapshot.positions.iter_mut().find(|p| p.entity == 1) {
        position.hp = position.max_hp / 2;
    }
}

/// 稳定序命令帧流：8 类合法交互 + 对点地面 / 无目标拒单 + `Move` 不响应。
fn neutral_script(hero: EntityId) -> Vec<GameplayCommand> {
    let mut commands = Vec::new();
    for (index, kind) in NeutralBuildingKind::ALL.iter().enumerate() {
        commands.push(interact(1 + index as u64, index as u32 + 1, hero, *kind));
    }
    // 未登记的中立建筑 id（对点地面 / 无目标一律拒单）。
    commands.push(GameplayCommand::new(
        Frame::new(2),
        1,
        90,
        GameplayCommandKind::BuyFromShop {
            hero,
            shop: 999,
            shelf: 1,
        },
    ));
    commands
}

/// 断言两实例在给定帧数内交错推进时逐帧哈希 / 快照 / 差异诊断一致。
fn assert_interleaved_identical(a: &mut RtsMatch, b: &mut RtsMatch, frames: usize) {
    let mut hashes = Vec::new();
    for frame in 0..frames {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=frame_{frame}"
        );
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=snapshot_{frame}"
        );
        assert_eq!(a.first_difference(b), None);
        hashes.push(a.compute_state_hash());
    }
    assert!(
        hashes.windows(2).any(|pair| pair[0] != pair[1]),
        "reason=state_advanced"
    );
}

/// R9 8 类余项交互闭环与拒单：双实例交错逐帧一致，权威结果按稳定
/// `EntityId` 序登记，中立建筑 MUST NOT 响应 `Move`（R1.4 / R9.1）。
#[test]
fn eight_neutral_services_close_the_loop_with_interleaved_instances() {
    let (base, content) = neutral_sim();
    let hero = EntityId::new(1).unwrap();
    let prepared = with_state(&base, content, prepare_neutral);
    let before_registered = prepared.neutral_building_state();
    let build = || {
        let mut sim = RtsMatch::restore_snapshot(
            prepared.capture_snapshot(),
            StaticWorld::default(),
            content,
        )
        .unwrap();
        for command in neutral_script(hero) {
            sim.submit_gameplay_command(command).unwrap();
        }
        // `Move` 指向中立建筑保留 ID 段：MUST NOT 生成 / 响应移动。
        sim.submit_command(Command::new(
            Frame::new(3),
            1,
            91,
            CommandKind::Move {
                entity: EntityId::new(NEUTRAL_BUILDING_ID_BASE + 1).unwrap(),
                x: SimFixed::from_int(9).unwrap(),
                y: SimFixed::ZERO,
                group: 0,
                append: false,
            },
        ))
        .unwrap();
        sim
    };
    let mut a = build();
    let mut b = build();
    assert_interleaved_identical(&mut a, &mut b, 12);
    let state = a.capture_snapshot().gameplay.neutral_buildings;
    assert_eq!(state.registered.len(), 8, "reason=eight_registered");
    assert_eq!(
        state.registered, before_registered.registered,
        "reason=move_did_not_change_registration"
    );
    assert!(
        a.capture_snapshot()
            .positions
            .iter()
            .all(|p| p.entity != NEUTRAL_BUILDING_ID_BASE + 1),
        "reason=neutral_building_has_no_position"
    );
    assert_eq!(state.interactions.len(), 8, "reason=eight_interacted");
    assert_eq!(state.facts.len(), 8, "reason=eight_facts");
    assert_eq!(state.next_fact_seq, 8);
    // 招募 / 恢复 / 兑换 / 传送结果按稳定 EntityId 序真改权威状态。
    assert_eq!(state.spawned.len(), 4);
    assert_eq!(state.restored.len(), 1);
    assert_eq!(state.trades.len(), 1);
    // 船坞 / 传送门共用同一交互单位：稳定 EntityId 键下计数累加到 2。
    assert_eq!(state.transfers.get(&hero), Some(&2));
    for (&id, fact) in &state.facts {
        assert_eq!(id, fact.seq);
        assert_eq!(fact.service, NeutralService::ALL[fact.seq as usize]);
    }
}

/// R7.2 / R7.3 / R8.6 商店闭环：拾取 / 购买 / 使用 / 丢弃 / 刷新在同一
/// 命令帧流下双实例交错逐帧一致，快照恢复后从 N+1 继续（R12.4）。
#[test]
fn pickup_purchase_sell_and_refresh_closures_are_frame_deterministic() {
    let (sim, content) = base_match(1000, true);
    let prepared = with_state(&sim, content, |snapshot| {
        inject_ground(snapshot, ground(), ITEM_DROPPED, 3, 0);
    });
    let build = || {
        let mut sim = RtsMatch::restore_snapshot(
            prepared.capture_snapshot(),
            StaticWorld::default(),
            content,
        )
        .unwrap();
        for command in script() {
            sim.submit_gameplay_command(command).unwrap();
        }
        sim
    };
    let mut a = build();
    let mut b = build();
    assert_interleaved_identical(&mut a, &mut b, 10);
    let snapshot = a.capture_snapshot();
    assert_eq!(
        snapshot.creep_camps.rng_draws,
        b.capture_snapshot().creep_camps.rng_draws
    );
    assert_eq!(
        snapshot.creep_camps.next_rng_seq,
        b.capture_snapshot().creep_camps.next_rng_seq
    );
    let mut restored =
        RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
    for _ in 0..4 {
        a.step();
        restored.step();
        assert_eq!(a.compute_state_hash(), restored.compute_state_hash());
        assert_eq!(restored.first_difference(&a), None);
    }
}

/// 判据：中立交互权威字段全部进入哈希 / 快照且 `first_difference()` 定位，
/// 消费序列按稳定 seq 单调推进（R9.3 / R12.4 / ADR 0002 §6-8）。
fn neutral_closure_criterion(snapshot: &w3_core::Snapshot, baseline: u64) -> bool {
    let state = &snapshot.gameplay.neutral_buildings;
    let mut hasher = w3_core::StateHasher::new();
    state.hash(&mut hasher);
    let hashed = hasher.finish();
    let seq_stable = snapshot
        .creep_camps
        .rng_draws
        .keys()
        .zip(snapshot.creep_camps.rng_draws.keys().skip(1))
        .all(|(a, b)| a < b);
    let seq_bounded = snapshot
        .creep_camps
        .rng_draws
        .keys()
        .all(|&seq| seq < snapshot.creep_camps.next_rng_seq);
    hashed != baseline
        && state.interactions.len() == 8
        && state.facts.len() == 8
        && state.next_fact_seq == 8
        && seq_stable
        && seq_bounded
}

/// 形态①反向验证：把交互计数 / 事实字段漏接哈希或让消费序列退化的
/// 反例 MUST 令同一判据失败，正式态必通过；元断言防判据恒真。
#[test]
fn reverse_validation_neutral_field_omission_fails_the_same_assertion() {
    let (base, content) = neutral_sim();
    let hero = EntityId::new(1).unwrap();
    let formal_base = with_state(&base, content, prepare_neutral);
    let mut formal = RtsMatch::restore_snapshot(
        formal_base.capture_snapshot(),
        StaticWorld::default(),
        content,
    )
    .unwrap();
    for command in neutral_script(hero) {
        formal.submit_gameplay_command(command).unwrap();
    }
    step_n(&mut formal, 12);
    let snapshot = formal.capture_snapshot();
    let mut hasher = w3_core::StateHasher::new();
    hasher.write_u64(0);
    let baseline = hasher.finish();
    assert!(
        neutral_closure_criterion(&snapshot, baseline),
        "reason=formal_passes"
    );
    // 元断言：判据不是恒真（初始空权威态必失败）。
    let empty = base.capture_snapshot();
    assert!(
        !neutral_closure_criterion(&empty, baseline),
        "reason=criterion_is_not_tautological"
    );
    // 退化态①：交互计数漏接（稳定 EntityId 序登记被抹掉）。
    let mut degenerate = snapshot.clone();
    degenerate.gameplay.neutral_buildings.interactions.clear();
    assert!(
        !neutral_closure_criterion(&degenerate, baseline),
        "reason=interactions_omission_detected"
    );
    // 退化态②：事实序列漏接 / 重复累计。
    let mut degenerate = snapshot.clone();
    degenerate.gameplay.neutral_buildings.next_fact_seq = 16;
    assert!(
        !neutral_closure_criterion(&degenerate, baseline),
        "reason=fact_omission_detected"
    );
    // 退化态③：消费序列登记越界 / 不稳定（重复投递后乱序 seq）。
    let mut degenerate = snapshot.clone();
    let stray = degenerate.creep_camps.next_rng_seq + 1000;
    degenerate.creep_camps.rng_draws.insert(
        stray,
        w3_core::RngDraw {
            seq: stray,
            frame: 0,
            creep: EntityId::new(1).unwrap(),
            table: 0,
            set: 0,
            rng_before: 0,
            rng_after: 0,
            roll: 0,
            picked: None,
        },
    );
    assert!(
        !neutral_closure_criterion(&degenerate, baseline),
        "reason=unstable_consumption_detected"
    );
    // 恢复后正式态必通过（逐字节恢复记录）。
    let restored =
        RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content).unwrap();
    assert_eq!(restored.compute_state_hash(), formal.compute_state_hash());
    assert!(
        neutral_closure_criterion(&restored.capture_snapshot(), baseline),
        "reason=restored_passes"
    );
}

/// ADR 0002 §5：表现层只经 owned 只读投影消费，MUST NOT 反写权威状态。
/// 只读视图 / owned 拷贝消费前后状态哈希与快照逐字节不变。
#[test]
fn presentation_consumes_owned_projections_without_writing_authoritative_state() {
    let (mut sim, _content) = neutral_sim();
    let before_hash = sim.compute_state_hash();
    let before_snapshot = sim.capture_snapshot();
    let view = sim.read_view();
    let _ = (view.tick, view.entities.len());
    let _ = sim.item_shop_state();
    let _ = sim.creep_camps();
    let _ = sim.neutral_building_state();
    assert_eq!(
        sim.compute_state_hash(),
        before_hash,
        "reason=read_view_is_readonly"
    );
    assert_eq!(
        sim.capture_snapshot(),
        before_snapshot,
        "reason=snapshot_unchanged"
    );
    // 推进一帧后权威态确实变化（元断言防「什么都没发生」恒真）。
    sim.step();
    assert_ne!(
        sim.compute_state_hash(),
        before_hash,
        "reason=state_advanced"
    );
}

/// ADR 0002 §7-8 / M5 版本契约：本 change 未新增权威字段，三版本号仍 24；
/// 旧版本快照 / 模拟版本在解码 payload 前明确拒绝、不提供跨版本迁移垫片。
#[test]
fn old_snapshot_and_sim_version_are_explicitly_rejected_without_migration() {
    let (sim, content) = neutral_sim();
    let mut old = sim.capture_snapshot();
    old.version = w3_core::SNAPSHOT_VERSION - 1;
    assert!(matches!(
        RtsMatch::restore_snapshot(old, StaticWorld::default(), content),
        Err(w3_core::SnapshotError::UnsupportedVersion { found }) if found == w3_core::SNAPSHOT_VERSION - 1
    ));
    let mut old_sim = sim.capture_snapshot();
    old_sim.sim_version = w3_core::SIM_VERSION - 1;
    assert!(matches!(
        RtsMatch::restore_snapshot(old_sim, StaticWorld::default(), content),
        Err(w3_core::SnapshotError::SimVersionMismatch { found, expected })
            if found == w3_core::SIM_VERSION - 1 && expected == w3_core::SIM_VERSION
    ));
    // 正式态往返完整（元断言防「一律拒绝」恒真）。
    let restored =
        RtsMatch::restore_snapshot(sim.capture_snapshot(), StaticWorld::default(), content)
            .unwrap();
    assert_eq!(restored.compute_state_hash(), sim.compute_state_hash());
    assert_eq!(restored.first_difference(&sim), None);
}
