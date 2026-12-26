//! M3 四族完整化 CPU 回归：运行时注入定义的分类 / 解锁链承接、每族
//! 2 开局 + 2 主力组合的 U3 判据、暗夜夜间隐身与权威昼夜相位
//! （S3 / R2 / R4 / R10.2 / R10.4 / ADR 0002）。
//!
//! 条目 / 数值全部为合成原创整数 `[待核]`，零文件 IO、零资产、不入库、
//! 不冻结原版真值（ADR 0001 / ADR 0004 / §14）；定义层只经
//! `FrozenDefinitions` builder 注入，权威结算只经 `submit_command` /
//! `submit_gameplay_command` + `step()` 生产路径。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{
    Command, CommandKind, FactionMechanicsConstants, FactionSlot, FactionUnitRole, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, MatchConfig, RtsMatch,
    SYNTHETIC_FACTION_MECHANICS, SYNTHETIC_TOWN_HALL_CONSTANTS, SimFixed, StaticWorld,
    TownHallTier, UnitDef, UpgradeDef,
};

const SEED: u64 = 0x5eed;
const PLAYER: u8 = 1;

/// 单族的定义层席位清单（合成 DefId 空间，与经典 rawcode 无关）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Roster {
    slot: FactionSlot,
    worker: u32,
    hall: u32,
    tier2_unit: u32,
    hero: u32,
    specialty: u32,
    tech: u32,
}

fn roster(slot: FactionSlot) -> Roster {
    let base = 10_000 + u32::from(slot.code()) * 100;
    Roster {
        slot,
        worker: base,
        hall: base + 1,
        tier2_unit: base + 2,
        hero: base + 3,
        specialty: base + 4,
        tech: base + 5,
    }
}

fn unit(speed: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: SimFixed::from_int(speed).unwrap().raw(),
        damage: 1,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 2,
    }
}

fn role(
    slot: FactionSlot,
    is_building: bool,
    is_worker: bool,
    uprootable: bool,
) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building,
        requires_blight: false,
        uprootable,
        is_worker,
        is_undead: false,
    }
}

/// 由运行时注入的导出定义等价物构造冻结定义：工人 / 建筑树 / 科技 /
/// 英雄 / 特色单位的分类与 tier 解锁链全部落在定义层（R2 / R4 / R4.6）。
fn definitions(r: Roster, constants: FactionMechanicsConstants) -> FrozenDefinitions {
    let units = vec![
        (r.worker, unit(3)),
        (r.hall, unit(3)),
        (r.tier2_unit, unit(3)),
        (r.hero, unit(3)),
        (r.specialty, unit(3)),
    ];
    let upgrades = vec![(
        r.tech,
        UpgradeDef {
            damage_mod: 1,
            hp_mod: 1,
            research_frames: 3,
        },
    )];
    let roles: BTreeMap<u32, FactionUnitRole> = [
        (r.worker, role(r.slot, false, true, false)),
        (r.hall, role(r.slot, true, false, false)),
        (r.tier2_unit, role(r.slot, false, false, false)),
        (r.hero, role(r.slot, false, false, false)),
        (r.specialty, role(r.slot, false, false, true)),
    ]
    .into_iter()
    .collect();
    let tier_requirements: BTreeMap<u32, TownHallTier> =
        [(r.tier2_unit, TownHallTier::T2), (r.tech, TownHallTier::T2)]
            .into_iter()
            .collect();
    let town_hall_defs: BTreeSet<u32> = [r.hall].into_iter().collect();
    FrozenDefinitions::new(units, vec![], vec![], upgrades)
        .unwrap()
        .with_faction_unit_roles(roles)
        .with_town_hall_upgrade(
            SYNTHETIC_TOWN_HALL_CONSTANTS,
            town_hall_defs,
            tier_requirements,
        )
        .with_faction_mechanics(constants)
}

fn config(defs: &FrozenDefinitions) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    }
}

/// 由定义层分类生成 `Spawn` 命令：建筑不可移动、工人 / 单位可移动，
/// `unit_def` 进权威运行态 `UnitState.def_id`，不用名称白名单。
fn spawn(frame: u64, seq: u32, def_id: u32, defs: &FrozenDefinitions, x: i64) -> Command {
    let def = defs.units().get(&def_id).copied().unwrap();
    Command::new(
        Frame::new(frame),
        PLAYER,
        seq,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            hp: def.hp,
            speed: SimFixed::from_raw(def.speed_raw),
            attack_damage: def.damage,
            attack_range: SimFixed::from_raw(def.range_raw),
            unit_def: def_id,
            facing: 0,
        },
    )
}

/// U3 判据：每族 2 种开局 + 2 种主力组合（合成中性脚本，不冻结原版真值）。
fn u3_scripts(r: Roster, defs: &FrozenDefinitions) -> Vec<(&'static str, Vec<Command>)> {
    let opening_fast = |name, extra: &[u32]| {
        let mut commands = vec![
            spawn(0, 1, r.worker, defs, 0),
            spawn(0, 2, r.worker, defs, 4),
            spawn(0, 3, r.hall, defs, 8),
        ];
        for (index, &def_id) in extra.iter().enumerate() {
            commands.push(spawn(
                0,
                4 + index as u32,
                def_id,
                defs,
                12 + 4 * index as i64,
            ));
        }
        (name, commands)
    };
    vec![
        opening_fast("opening_standard", &[]),
        opening_fast("opening_tech", &[r.specialty]),
        opening_fast("composition_hero_tier2", &[r.hero, r.tier2_unit]),
        opening_fast("composition_full", &[r.hero, r.tier2_unit, r.specialty]),
    ]
}

fn build(defs: &FrozenDefinitions, commands: &[Command]) -> RtsMatch {
    let mut sim =
        RtsMatch::create_with_definitions(config(defs), StaticWorld::default(), defs.clone());
    for command in commands {
        sim.submit_command(command.clone()).unwrap();
    }
    sim
}

/// 四族分类 / 解锁链按运行时注入定义承接，稳定 DefId 顺序进权威结算。
#[test]
fn four_faction_classification_and_unlock_chain_are_definition_driven() {
    for slot in FactionSlot::ALL {
        let r = roster(slot);
        let defs = definitions(r, SYNTHETIC_FACTION_MECHANICS);
        let sim = build(&defs, &[]);
        let tables = sim.definition_tables();
        assert_eq!(
            tables.layer_counts().roles,
            5,
            "reason=five_roles_per_faction"
        );
        assert_eq!(tables.layer_counts().units, 5, "reason=five_unit_defs");
        assert_eq!(tables.layer_counts().upgrades, 1, "reason=one_tech_def");
        assert_eq!(tables.faction_roles().len(), 5);
        for &def_id in tables.faction_roles().keys() {
            assert_eq!(tables.faction_roles().get(&def_id).unwrap().slot, slot);
        }
        assert!(tables.is_movable_def(r.worker), "reason=worker_is_movable");
        assert!(
            tables.is_movable_def(r.specialty),
            "reason=uprootable_is_movable"
        );
        assert!(
            !tables.is_movable_def(r.hall),
            "reason=building_is_immovable"
        );
        assert_eq!(defs.faction_role(r.worker).unwrap().is_worker, true);
        assert_eq!(defs.tier_requirement(r.tier2_unit), Some(TownHallTier::T2));
        assert_eq!(defs.tier_requirement(r.tech), Some(TownHallTier::T2));
        assert_eq!(
            defs.tier_requirement(r.worker),
            None,
            "reason=worker_has_no_tier_gate"
        );
        // 定义层内容变化进内容身份，运行态仍是干净环境（无残留权威状态）。
        assert_ne!(
            defs.content_hash(),
            FrozenDefinitions::empty().content_hash()
        );
        assert_eq!(sim.faction_mechanics_state(), Default::default());
    }
}

/// U3 判据：四族 × (2 开局 + 2 主力组合) 共 16 条脚本，双实例逐帧
/// 状态哈希 / 快照 / 首差异一致，稳定 `EntityId` 顺序确定产出。
#[test]
fn u3_openings_and_compositions_match_dual_instance_frame_hashes() {
    let mut scenarios = 0;
    for slot in FactionSlot::ALL {
        let r = roster(slot);
        let defs = definitions(r, SYNTHETIC_FACTION_MECHANICS);
        for (name, commands) in u3_scripts(r, &defs) {
            let mut a = build(&defs, &commands);
            let mut b = build(&defs, &commands);
            assert_eq!(a.read_view().entities.len(), 0, "reason=before_frame_zero");
            for frame in 0..8 {
                a.step();
                b.step();
                assert_eq!(
                    a.compute_state_hash(),
                    b.compute_state_hash(),
                    "reason=dual_instance_hash slot={} script={name} frame={frame}",
                    slot.code()
                );
                assert_eq!(
                    a.capture_snapshot(),
                    b.capture_snapshot(),
                    "reason=dual_instance_snapshot"
                );
                assert_eq!(a.first_difference(&b), None, "reason=no_first_difference");
                // 分类产出：权威 `PositionRecord.def_id` 覆盖脚本里每个条目。
                let view = a.read_view();
                assert_eq!(
                    view.entities.len(),
                    commands.len(),
                    "reason=stable_entity_order"
                );
            }
            // 四条分类路径都在权威订单 / 行为运行态与迷雾分槽态中落地。
            let snapshot = a.capture_snapshot();
            let def_ids: BTreeSet<u32> = snapshot.positions.iter().map(|p| p.def_id).collect();
            assert!(def_ids.contains(&r.worker), "reason=worker_class_landed");
            assert!(def_ids.contains(&r.hall), "reason=building_class_landed");
            assert_eq!(
                a.order_behavior_state().units.len(),
                commands.len(),
                "reason=order_behavior_covers_all_units"
            );
            assert_eq!(
                a.fog_of_war_state().slots.len(),
                1,
                "reason=one_player_slot"
            );
            scenarios += 1;
        }
    }
    assert_eq!(scenarios, 16, "reason=four_factions_times_four_u3_scripts");
}

/// 暗夜夜间隐身与昼夜相位接到既有权威昼夜时钟 / 隐身判定集合，
/// 默认中性不改变逐字节行为，双实例逐帧哈希一致（R10.2 / R10.4 / S3）。
#[test]
fn night_cloak_and_day_night_phase_follow_authoritative_clock() {
    let r = roster(FactionSlot::Fourth);
    let mut constants = SYNTHETIC_FACTION_MECHANICS;
    constants.day_frames = 4;
    constants.night_frames = 3;
    let defs = definitions(r, constants);
    let commands = u3_scripts(r, &defs).pop().unwrap().1;
    let mut sim = build(&defs, &commands);
    sim.step();
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        PLAYER,
        1,
        GameplayCommandKind::SetNightCloak {
            unit: w3_core::EntityId::new(1).unwrap(),
            enabled: true,
        },
    ))
    .unwrap();
    // 同一命令序列的第二实例，逐帧哈希 / 快照对照。
    let mut peer = build(&defs, &commands);
    peer.step();
    peer.submit_gameplay_command(GameplayCommand::new(
        Frame::new(1),
        PLAYER,
        1,
        GameplayCommandKind::SetNightCloak {
            unit: w3_core::EntityId::new(1).unwrap(),
            enabled: true,
        },
    ))
    .unwrap();

    let mut saw_night = false;
    let mut saw_day = false;
    for _ in 0..16 {
        sim.step();
        peer.step();
        assert_eq!(
            sim.compute_state_hash(),
            peer.compute_state_hash(),
            "reason=dual_instance_hash"
        );
        assert_eq!(
            sim.capture_snapshot(),
            peer.capture_snapshot(),
            "reason=dual_instance_snapshot"
        );
        assert_eq!(sim.first_difference(&peer), None);
        let state = sim.faction_mechanics_state();
        if state.day_night.phase == w3_core::DayNightPhase::Night {
            saw_night = true;
            let record = state.stealth.get(&w3_core::EntityId::new(1).unwrap());
            assert_eq!(
                record.map(|r| r.cloaked),
                Some(true),
                "reason=night_cloak_active"
            );
            assert_eq!(
                record.map(|r| r.night_only),
                Some(true),
                "reason=night_only_flag"
            );
        } else {
            saw_day = true;
            let record = state.stealth.get(&w3_core::EntityId::new(1).unwrap());
            // 首次入夜前无隐身登记，等价于未隐身；入夜后白昼相位明确清除。
            assert!(
                !record.is_some_and(|r| r.cloaked),
                "reason=day_cloak_cleared"
            );
        }
    }
    assert!(saw_night && saw_day, "reason=phase_cycle_observed");
    assert!(
        sim.faction_mechanics_state()
            .night_cloak
            .contains(&w3_core::EntityId::new(1).unwrap()),
        "reason=night_cloak_registered"
    );
}

/// 默认中性口径：不注入缩短常量时昼夜 / 夜间隐身接线不改变既有
/// 逐帧结算的确定性（无残留、无第二套随机源 / 帧阶段）。
#[test]
fn default_neutral_constants_keep_deterministic_settlement() {
    let r = roster(FactionSlot::First);
    let defs = definitions(r, SYNTHETIC_FACTION_MECHANICS);
    let (_, commands) = u3_scripts(r, &defs).into_iter().next().unwrap();
    let mut a = build(&defs, &commands);
    let mut b = build(&defs, &commands);
    for _ in 0..10 {
        a.step();
        b.step();
        assert_eq!(a.compute_state_hash(), b.compute_state_hash());
        assert_eq!(a.capture_snapshot(), b.capture_snapshot());
        assert_eq!(a.first_difference(&b), None);
    }
    assert_eq!(
        a.faction_mechanics_state().stealth.len(),
        0,
        "reason=default_neutral"
    );
    assert_eq!(
        a.faction_mechanics_state().night_cloak.len(),
        0,
        "reason=default_neutral_cloak"
    );
}
