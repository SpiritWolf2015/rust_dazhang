//! P25 / D2 席位映射零资产回归（tasks 3.1）。
//!
//! 全部为合成 `ParsedMap` / `FrozenDefinitions`，不读本机导出、不开窗口、
//! 不建第二份 `RtsMatch`。覆盖反序、可玩预放 + 中立、缺 / 重 / 多槽、
//! 非法 / 歧义 / 重叠，以及「只重映射可玩槽、中立保留原归属、起始点只作
//! 元数据」的正式态 / 缺陷态 `CODEBUDDY.md §5` 形态①反向验证。

use std::collections::BTreeSet;

use w3_content::{ParsedMap, Position3, TerrainHeightfield, UnitPlacement};
use w3_core::{
    Command, CommandKind, FactionSlot, FactionUnitRole, FrozenDefinitions, NEUTRAL_OWNER,
    NeutralBuildingKind, SimFixed, UnitDef,
};
use w3_net::melee::{SEAT_ONE, SEAT_TWO};

use super::*;
use crate::melee::lan_start::{COMMANDS_PER_SEAT, melee_start_commands};

/// 两个反序列出的合法原始槽 + 可玩预放 + 明确中立实体。
fn place(type_id: &str, owner: i64, x: f64, y: f64, creation_number: i64) -> UnitPlacement {
    UnitPlacement {
        type_id: type_id.to_string(),
        variation: 0,
        position: Position3 { x, y, z: 0.0 },
        angle: 0.0,
        owner,
        flags: 0,
        creation_number,
    }
}

fn map(units: Vec<UnitPlacement>) -> ParsedMap {
    ParsedMap {
        heightfield: TerrainHeightfield {
            tilepoint_width: 2,
            tilepoint_height: 2,
            map_width: 1,
            map_height: 1,
            center_offset: None,
            main_tileset: None,
            main_tileset_name: None,
            ground_tilesets: Vec::new(),
            cliff_tilesets: Vec::new(),
            tile_size: None,
            heights: vec![0.0; 4],
            ground_textures: Vec::new(),
            ground_variations: Vec::new(),
            cliff_textures: Vec::new(),
            cliff_variations: Vec::new(),
            layer_heights: Vec::new(),
            water_heights: Vec::new(),
            flags_packed: Vec::new(),
        },
        units,
        doodads: Vec::new(),
    }
}

fn unit_def(speed_raw: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

/// 含中立类别 / 中立角色登记的冻结定义（对照 D2「当前导出语义与冻结定义」）。
fn defs() -> FrozenDefinitions {
    let hall = w3_app::definition_id("htow");
    let worker = w3_app::definition_id("hpea");
    let tavern = w3_app::definition_id("ntav");
    let base = FrozenDefinitions::new(
        vec![
            (hall, unit_def(0)),
            (worker, unit_def(2)),
            (tavern, unit_def(0)),
        ],
        vec![],
        vec![],
        vec![],
    )
    .expect("lan_seats tests: reason=valid_definitions");
    let roles = std::collections::BTreeMap::from([(
        tavern,
        FactionUnitRole {
            slot: FactionSlot::Neutral,
            is_building: true,
            requires_blight: false,
            uprootable: false,
            is_worker: false,
            is_undead: false,
        },
    )]);
    base.with_faction_unit_roles(roles)
        .with_neutral_buildings(std::collections::BTreeMap::from([(
            tavern,
            NeutralBuildingKind::Tavern,
        )]))
}

/// 反序原始槽：1 先列、0 后列，另有可玩预放与明确中立实体。
fn reverse_map() -> ParsedMap {
    map(vec![
        place("sloc", 1, 4672.0, 2944.0, 48),
        place("htow", 1, 4608.0, 2944.0, 2),
        place("ngol", 15, -5632.0, 2944.0, 9),
        place("sloc", 0, -5184.0, 2944.0, 7),
        place("hpea", 0, -5120.0, 3008.0, 3),
        place("nftt", 12, 0.0, 0.0, 13),
    ])
}

/// 判据：两个升序槽映射到 1/2，且分类逐项等于独立真值。
fn criterion(parsed: &ParsedMap) -> bool {
    let Ok(plan) = SeatPlan::from_map(parsed, &defs()) else {
        return false;
    };
    let seats = plan.seats();
    let owners = plan.owners();
    seats.len() == 2
        && seats.get(&0) == Some(&SEAT_ONE)
        && seats.get(&1) == Some(&SEAT_TWO)
        && owners.len() == parsed.units.len()
        && owners.iter().zip(parsed.units.iter()).all(|(owner, unit)| {
            match (unit.type_id.as_str(), unit.owner) {
                ("sloc", _) => *owner == PlacementOwner::StartLocation,
                (_, 0) => *owner == PlacementOwner::PlayableSeat(SEAT_ONE),
                (_, 1) => *owner == PlacementOwner::PlayableSeat(SEAT_TWO),
                (_, 12) => *owner == PlacementOwner::Neutral(12),
                (_, 15) => *owner == PlacementOwner::Neutral(15),
                _ => false,
            }
        })
        && plan.focus(SEAT_ONE).is_some()
        && plan.focus(SEAT_TWO).is_some()
        && plan.camera_pan(SEAT_ONE) != plan.camera_pan(SEAT_TWO)
}

/// 独立真值：注入批的冻结坐标与 sequence 在重映射后逐字节不变。
fn unchanged_fields(before: &[Command], after: &[Command]) -> bool {
    before.len() == after.len()
        && before.iter().zip(after.iter()).all(|(a, b)| {
            a.execute_frame == b.execute_frame
                && a.sequence == b.sequence
                && a.arrival() == b.arrival()
                && match (a.kind, b.kind) {
                    (
                        CommandKind::Spawn { x: ax, y: ay, .. },
                        CommandKind::Spawn { x: bx, y: by, .. },
                    ) => ax == bx && ay == by,
                    _ => false,
                }
        })
}

fn injected(parsed: &ParsedMap) -> Vec<Command> {
    w3_app::inject_map(parsed)
        .expect("lan_seats tests: reason=inject_valid")
        .spawn_commands
}

#[test]
fn reverse_raw_slots_map_to_seats_one_and_two_with_neutral_kept() {
    let parsed = reverse_map();
    assert!(criterion(&parsed));
    let plan = SeatPlan::from_map(&parsed, &defs()).expect("lan_seats tests: reason=valid_plan");
    // 反序列出的原始槽按升序得到 1/2，且焦点来自同一冻结投影坐标。
    assert_eq!(plan.seats().keys().copied().collect::<Vec<_>>(), vec![0, 1]);
    assert_eq!(
        plan.focus(SEAT_ONE).map(|(x, y)| (x.raw(), y.raw())),
        Some((
            -5184 * w3_core::SCALE / COORDINATE_DIVISOR,
            2944 * w3_core::SCALE / COORDINATE_DIVISOR
        ))
    );
    assert_eq!(
        plan.focus(SEAT_TWO).map(|(x, y)| (x.raw(), y.raw())),
        Some((
            4672 * w3_core::SCALE / COORDINATE_DIVISOR,
            2944 * w3_core::SCALE / COORDINATE_DIVISOR
        ))
    );
    // 席位 1/2 的开局镜头平移互不相同且均为有限值（纯表现层）。
    let first = plan.camera_pan(SEAT_ONE).expect("seat one focus");
    let second = plan.camera_pan(SEAT_TWO).expect("seat two focus");
    assert!(first.iter().chain(second.iter()).all(|v| v.is_finite()));
    assert_ne!(first, second);
}

#[test]
fn only_playable_preplacements_are_remapped_and_slocs_stay_metadata() {
    let parsed = reverse_map();
    let plan = SeatPlan::from_map(&parsed, &defs()).expect("lan_seats tests: reason=valid_plan");
    let before = injected(&parsed);
    let after = plan
        .remap_spawns(&before, &parsed)
        .expect("lan_seats tests: reason=valid_remap");
    assert!(unchanged_fields(&before, &after));
    let owners: Vec<u8> = after.iter().map(|command| command.player_id).collect();
    // 与 reverse_map 的摆放顺序一致：起点元数据 / 可玩席 2 / 中立哨兵 /
    // 起点元数据 / 可玩席 1 / 中立哨兵；中立不取得席位、不被平移。
    assert_eq!(
        owners,
        vec![
            NEUTRAL_OWNER,
            SEAT_TWO,
            NEUTRAL_OWNER,
            NEUTRAL_OWNER,
            SEAT_ONE,
            NEUTRAL_OWNER
        ]
    );
    // 只有确认为可玩槽的两条预放改了归属，整体不平移 / 不饱和。
    let changed = before
        .iter()
        .zip(after.iter())
        .filter(|(a, b)| a.player_id != b.player_id)
        .count();
    // 只有确认为可玩槽的两条预放改成了席位；其余改动的仅是中立哨兵归一。
    assert_eq!(changed, 5);
    assert_eq!(
        after
            .iter()
            .filter(|command| command.player_id == NEUTRAL_OWNER)
            .count(),
        4,
        "reason=neutral_and_start_locations_stay_outside_seats"
    );
}

#[test]
fn missing_duplicate_extra_and_illegal_slots_fail_explicitly() {
    let valid = reverse_map();
    assert!(criterion(&valid));
    // 缺槽：只有一个起点。
    let mut missing = valid.clone();
    missing
        .units
        .retain(|unit| unit.type_id != "sloc" || unit.owner == 0);
    let error = SeatPlan::from_map(&missing, &defs()).unwrap_err();
    assert!(
        error.contains("reason=start_location_count_invalid"),
        "{error}"
    );
    // 重槽：两个起点 owner 相同。
    let mut duplicate = valid.clone();
    for unit in duplicate
        .units
        .iter_mut()
        .filter(|unit| unit.type_id == "sloc")
    {
        unit.owner = 0;
        unit.creation_number += 100;
    }
    let error = SeatPlan::from_map(&duplicate, &defs()).unwrap_err();
    assert!(error.contains("reason=duplicate_start_slot"), "{error}");
    // 多槽：三个起点。
    let mut extra = valid.clone();
    extra.units.push(place("sloc", 4, 1024.0, 1024.0, 99));
    let error = SeatPlan::from_map(&extra, &defs()).unwrap_err();
    assert!(
        error.contains("reason=start_location_count_invalid"),
        "{error}"
    );
    // 非法槽：起点 owner 落在中立段（不在可玩槽支持集合）。
    let mut illegal = valid.clone();
    for unit in illegal
        .units
        .iter_mut()
        .filter(|unit| unit.type_id == "sloc" && unit.owner == 1)
    {
        unit.owner = 15;
    }
    let error = SeatPlan::from_map(&illegal, &defs()).unwrap_err();
    assert!(
        error.contains("reason=start_location_slot_invalid"),
        "{error}"
    );
    // 数值非法：超出 0..=15 的 owner 不当作中立后继续。
    let mut out_of_set = valid.clone();
    out_of_set.units.push(place("hpea", 16, 64.0, 64.0, 101));
    let error = SeatPlan::from_map(&out_of_set, &defs()).unwrap_err();
    assert!(
        error.contains("reason=owner_out_of_supported_set"),
        "{error}"
    );
    // 归属歧义：owner 落在可玩槽段但未被两个起点占用。
    let mut unclaimed = valid.clone();
    unclaimed.units.push(place("hpea", 3, 96.0, 96.0, 102));
    let error = SeatPlan::from_map(&unclaimed, &defs()).unwrap_err();
    assert!(error.contains("reason=unclaimed_playable_owner"), "{error}");
    assert!(!criterion(&unclaimed));
    // 正式态仍通过（元断言防退化）。
    assert!(criterion(&valid));
}

#[test]
fn overlapping_and_ambiguous_preplacements_fail_explicitly() {
    let valid = reverse_map();
    // 不能分辨的重叠起点：冻结投影坐标相同。
    let mut overlap = valid.clone();
    for unit in overlap
        .units
        .iter_mut()
        .filter(|unit| unit.type_id == "sloc" && unit.owner == 1)
    {
        unit.position.x = -5184.0;
        unit.position.y = 2944.0;
    }
    let error = SeatPlan::from_map(&overlap, &defs()).unwrap_err();
    assert!(
        error.contains("reason=overlapping_start_location"),
        "{error}"
    );
    // 预放归属冲突：同一冻结坐标上两个不同可玩槽归属。
    let mut conflict = valid.clone();
    conflict.units.push(place("hpea", 1, -5120.0, 3008.0, 103));
    let error = SeatPlan::from_map(&conflict, &defs()).unwrap_err();
    assert!(
        error.contains("reason=preplaced_ownership_conflict"),
        "{error}"
    );
    // 冻结定义已明确中立的类型却声称属于可玩槽。
    let mut neutral_def = valid.clone();
    neutral_def.units.push(place("ntav", 0, 512.0, 512.0, 104));
    let error = SeatPlan::from_map(&neutral_def, &defs()).unwrap_err();
    assert!(
        error.contains("reason=neutral_definition_ownership_conflict"),
        "{error}"
    );
    assert!(criterion(&valid));
}

#[test]
fn defect_state_fails_seat_criterion() {
    let formal = reverse_map();
    assert!(criterion(&formal));
    // 元断言：缺陷态构造确实不同、判据非恒真。
    let mut defect = formal.clone();
    for unit in defect
        .units
        .iter_mut()
        .filter(|unit| unit.type_id == "sloc" && unit.owner == 0)
    {
        unit.owner = 5;
    }
    let defect_slots: Vec<i64> = defect
        .units
        .iter()
        .filter(|unit| unit.type_id == "sloc")
        .map(|unit| unit.owner)
        .collect();
    let formal_slots: Vec<i64> = formal
        .units
        .iter()
        .filter(|unit| unit.type_id == "sloc")
        .map(|unit| unit.owner)
        .collect();
    assert_ne!(
        defect_slots, formal_slots,
        "reason=criterion_must_not_be_tautological"
    );
    // 缺陷态：按原始 owner 直接投影（0/1）而非按槽升序重映射。
    let plan = SeatPlan::from_map(&formal, &defs()).expect("lan_seats tests: reason=valid_plan");
    let after = plan
        .remap_spawns(&injected(&formal), &formal)
        .expect("lan_seats tests: reason=valid_remap");
    let defect_owners: Vec<u8> = injected(&formal)
        .iter()
        .map(|command| command.player_id)
        .collect();
    assert_ne!(
        after
            .iter()
            .map(|command| command.player_id)
            .collect::<Vec<_>>(),
        defect_owners,
        "reason=raw_owner_projection_must_fail"
    );
    assert!(!criterion(&defect));
    // 正式态仍通过。
    assert!(criterion(&formal));
}

#[test]
fn opening_human_count_and_frozen_coordinates_do_not_regress() {
    let parsed = reverse_map();
    let plan = SeatPlan::from_map(&parsed, &defs()).expect("lan_seats tests: reason=valid_plan");
    let commands =
        melee_start_commands(&parsed, &defs()).expect("lan_seats tests: reason=valid_start");
    // 每席一座人族主城 + 五农民，席位只有 1 / 2，冻结坐标互不相同且同源。
    let mut by_seat: BTreeSet<u8> = BTreeSet::new();
    let mut coordinates = BTreeSet::new();
    for command in &commands {
        by_seat.insert(command.player_id);
        let CommandKind::Spawn { x, y, .. } = command.kind else {
            panic!("lan_seats tests: reason=unexpected_command_kind");
        };
        assert!(x.raw().saturating_abs() <= 129 * w3_core::SCALE);
        assert!(y.raw().saturating_abs() <= 129 * w3_core::SCALE);
        coordinates.insert((x.raw(), y.raw()));
    }
    assert_eq!(by_seat, BTreeSet::from([SEAT_ONE, SEAT_TWO]));
    assert_eq!(commands.len() as u32, 2 * COMMANDS_PER_SEAT);
    assert_eq!(
        coordinates.len(),
        commands.len(),
        "reason=frozen_coordinates_stable"
    );
    // 可移动性走冻结 UnitDef：主城不可移动、农民可移动，动态产物仍走只读视图。
    let movability = plan.opening_movability(&commands, &defs(), SEAT_ONE, 0);
    let values: Vec<bool> = movability.values().copied().collect();
    assert_eq!(values.iter().filter(|&&movable| movable).count(), 5);
    assert_eq!(values.iter().filter(|&&movable| !movable).count(), 1);
    // p26 派生段偏移：同一冻结批在 N 个派生实体之后，映射键整体后移 N。
    let shifted = plan.opening_movability(&commands, &defs(), SEAT_ONE, 95);
    assert_eq!(shifted.len(), movability.len());
    for (id, movable) in &movability {
        assert_eq!(shifted.get(&(id + 95)), Some(movable));
    }
    assert_eq!(shifted.values().copied().collect::<Vec<_>>(), values);
    // 装配层派生不触碰权威状态：同一批命令调用前后哈希不可变的代理判据。
    assert_eq!(
        commands,
        melee_start_commands(&parsed, &defs()).expect("deterministic")
    );
    assert!(plan.camera_pan(SEAT_ONE).is_some());
    let _ = SimFixed::ZERO;
}

#[test]
fn classic_mines_use_only_original_neutral_gold_placements() {
    let parsed = map(vec![
        place("sloc", 4, 640.0, -640.0, 1),
        place("sloc", 2, -640.0, 640.0, 2),
        place("ngol", 15, -639.5, 700.0, 3),
        place("ngol", 12, 671.0, -703.0, 4),
        place("ntav", 15, -640.0, 641.0, 5),
        place("ngol", 2, -640.0, 639.0, 6),
    ]);
    let definitions = defs();
    let plan = SeatPlan::from_map(&parsed, &definitions).unwrap();
    let raw = w3_core::SCALE;
    assert_eq!(
        plan.seats(),
        &std::collections::BTreeMap::from([(2, 1), (4, 2)])
    );
    assert_eq!(plan.focus(1).unwrap().0.raw(), -10 * raw);
    assert_eq!(plan.focus(2).unwrap().0.raw(), 10 * raw);
    let expected = vec![[-654_848, 716_800], [687_104, -719_872]];
    assert_eq!(
        super::super::classic_opening::neutral_mines(&parsed, &plan).unwrap(),
        expected
    );

    // 重开后，同一份输入仍保留原点的非格中心小数，不把酒馆或可玩预放当矿。
    let restarted = SeatPlan::from_map(&parsed, &definitions).unwrap();
    assert_eq!(
        super::super::classic_opening::neutral_mines(&parsed, &restarted).unwrap(),
        expected
    );
}
