//! 真实 Melee 开局经济拍板真值注入的端到端回归（R3.1 / R3.2 / ADR 0002 / ADR 0004）。
//!
//! 夹具全部是**真实导出列名 / 目录形状 + 合成整数值**，不含任何本机导出真值
//! 或资产（ADR 0001 / 0004）。经 `inject_real_melee` 真实入口验证：`0xA6`
//! 尾段进入 `defs_hash` / `content_hash` / 快照头、帧零投影 500 金 / 150 木、
//! 三档维护费查表、两实例同命令序列逐帧一致、缺注入段保持中性，以及
//! 形态①缺陷态 A-B 对照（漏注入 / 错值 MUST 在同一断言族验红）。

use std::fs;
use std::path::PathBuf;

use w3_app::{
    Injection, combine_content_hash, create_match,
    real_melee::{classic_opening_economy, inject_real_melee},
};
use w3_content::{DoodadsFile, ParsedMap, TerrainHeightfield, UnitsFile};
use w3_core::{EntityId, Frame, GameplayCommand, GameplayCommandKind, OpeningEconomyDef};

const SEED: u64 = 0x2027_0102;
const PLAYER: u8 = 1;
const EMPTY_TABLE: &str = "{\"records\":[]}";
const EMPTY_REQUIRED: &[&str] = &[
    "Units/UnitWeapons.yaml",
    "Units/ItemData.yaml",
    "Units/UpgradeData.yaml",
    "Units/AbilityBuffData.yaml",
    "Misc/MechanismValues.yaml",
    "Misc/UnitRoles.yaml",
    "Misc/ShopShelves.yaml",
    "Misc/UnitCombatTypes.yaml",
];
const UNIT_ROWS: &[(&str, &str)] = &[
    ("htow", "human"),
    ("hpea", "human"),
    ("hfoo", "human"),
    ("ogre", "orc"),
    ("opeo", "orc"),
    ("unpl", "undead"),
    ("uaco", "undead"),
    ("ugho", "undead"),
    ("etol", "nightelf"),
    ("ewsp", "nightelf"),
    ("nfoo", "creeps"),
];
const BALANCE_ROWS: &str = r#"{"unitBalanceID":"htow","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"hpea","HP":220,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"hfoo","HP":420,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"ogre","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"opeo","HP":250,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"unpl","HP":1500,"spd":0,"isbldg":"1"},
{"unitBalanceID":"uaco","HP":230,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"ugho","HP":300,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"etol","HP":1500,"spd":2.5,"isbldg":"1"},
{"unitBalanceID":"ewsp","HP":200,"spd":2.5,"isbldg":"0"},
{"unitBalanceID":"nfoo","HP":300,"spd":2.5,"isbldg":"0"}"#;
const ABILITY_ROWS: &str = r#"{"unitAbilID":"htow","abilList":"_"},
{"unitAbilID":"hpea","abilList":"_"},
{"unitAbilID":"hfoo","abilList":"Aatk"},
{"unitAbilID":"ogre","abilList":"_"},
{"unitAbilID":"opeo","abilList":"_"},
{"unitAbilID":"unpl","abilList":"_"},
{"unitAbilID":"uaco","abilList":"_"},
{"unitAbilID":"ugho","abilList":"_"},
{"unitAbilID":"etol","abilList":"Aroo"},
{"unitAbilID":"ewsp","abilList":"_"},
{"unitAbilID":"nfoo","abilList":"_"}"#;
const ABILITY_DATA: &str = r#"{"recordCount":2,"records":[
{"alias":"Aroo","code":"Aroo"},{"alias":"Aatk","code":"Aatk"}]}"#;

/// 写一份真实形状的合成导出包到系统临时目录（不写仓库、不缓存）。
fn fixture_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("w3_opening_economy_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Units")).unwrap();
    fs::create_dir_all(dir.join("Misc")).unwrap();
    for &relative in EMPTY_REQUIRED {
        fs::write(dir.join(relative), EMPTY_TABLE.as_bytes()).unwrap();
    }
    let unit_data: Vec<String> = UNIT_ROWS
        .iter()
        .map(|(id, race)| format!(r#"{{"unitID":"{id}","race":"{race}"}}"#))
        .collect();
    fs::write(
        dir.join("Units/UnitData.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{}]}}"#,
            unit_data.len(),
            unit_data.join(",")
        ),
    )
    .unwrap();
    fs::write(
        dir.join("Units/UnitBalance.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{BALANCE_ROWS}]}}"#,
            UNIT_ROWS.len()
        ),
    )
    .unwrap();
    fs::write(
        dir.join("Units/UnitAbilities.yaml"),
        format!(
            r#"{{"recordCount":{},"records":[{ABILITY_ROWS}]}}"#,
            UNIT_ROWS.len()
        ),
    )
    .unwrap();
    fs::write(dir.join("Units/AbilityData.yaml"), ABILITY_DATA.as_bytes()).unwrap();
    dir
}

/// 最小合成地图：一条活跃席位单位摆放，供帧零开局金木投影。
fn fixture_map() -> ParsedMap {
    let heightfield: TerrainHeightfield = serde_yml::from_str(
        r#"{
            "tilepointWidth": 3, "tilepointHeight": 3,
            "mapWidth": 2, "mapHeight": 2,
            "tileSize": 1, "centerOffset": {"x": 0, "y": 0},
            "heights": [0,0,0,0,1,1,0,0,0]
        }"#,
    )
    .unwrap();
    let units: UnitsFile = serde_yml::from_str(
        r#"{"count":1,"units":[
            {"typeId":"hfoo","position":{"x":1.0,"y":1.0,"z":0.0},"owner":1}]}"#,
    )
    .unwrap();
    let doodads: DoodadsFile = serde_yml::from_str(r#"{"count":0,"doodads":[]}"#).unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: doodads.doodads,
    }
}

/// 走 `inject_real_melee` 真实入口取得注入结果，并清理临时目录。
fn injected(tag: &str) -> Injection {
    let dir = fixture_dir(tag);
    let map = fixture_map();
    let injection = inject_real_melee(&map, &dir, [0; 2])
        .unwrap_or_else(|error| panic!("reason=real_melee_injection_failed error={error}"));
    fs::remove_dir_all(&dir).unwrap();
    injection
}

/// 用空段归一构造「缺注入段」中性基线（与注入前逐字节同一身份）。
fn stripped(source: &Injection) -> Injection {
    let definitions = source
        .definitions
        .clone()
        .with_opening_economy(OpeningEconomyDef::default());
    Injection {
        world: source.world.clone(),
        content_hash: combine_content_hash(source.world.identity(), definitions.content_hash()),
        spawn_commands: source.spawn_commands.clone(),
        definitions,
    }
}

/// 用错值段构造缺陷态（注入位置正确但真值错误）。
fn misvalued(source: &Injection) -> Injection {
    let wrong = OpeningEconomyDef {
        gold: Some(400),
        lumber: Some(150),
        upkeep_tax_percent: Some([0, 20, 50]),
        upkeep_thresholds: Some([(40, 70), (50, 80), (90, 100)]),
        upkeep_row_index: Some(0),
    };
    let definitions = source.definitions.clone().with_opening_economy(wrong);
    Injection {
        world: source.world.clone(),
        content_hash: combine_content_hash(source.world.identity(), definitions.content_hash()),
        spawn_commands: source.spawn_commands.clone(),
        definitions,
    }
}

/// 开局经济注入断言族：真值段、三档查表、身份同源与帧零投影。
/// 缺陷态（漏注入 / 错值）MUST 在本族上验红。
fn assert_opening_chain(injection: &Injection, neutral_defs_hash: u64) {
    let truth = classic_opening_economy();
    assert_eq!(
        injection.definitions.opening_economy(),
        Some(truth),
        "reason=classic_opening_truth_injected"
    );
    assert_eq!(
        injection.definitions.opening_upkeep_gold_percent(0),
        Some(100),
        "reason=upkeep_none_tax_percent"
    );
    assert_eq!(
        injection.definitions.opening_upkeep_gold_percent(40),
        Some(70),
        "reason=upkeep_low_tax_percent"
    );
    assert_eq!(
        injection.definitions.opening_upkeep_gold_percent(70),
        Some(40),
        "reason=upkeep_high_tax_percent"
    );
    assert_ne!(
        injection.definitions.content_hash(),
        neutral_defs_hash,
        "reason=0xA6_tail_changes_defs_hash"
    );
    assert_eq!(
        injection.content_hash,
        combine_content_hash(
            injection.world.identity(),
            injection.definitions.content_hash()
        ),
        "reason=content_hash_same_source"
    );
    let sim = create_match(injection, SEED);
    assert_eq!(
        sim.definitions().opening_economy(),
        Some(truth),
        "reason=match_definitions_same_source"
    );
    let snapshot = sim.capture_snapshot();
    assert_eq!(
        snapshot.defs_hash,
        injection.definitions.content_hash(),
        "reason=snapshot_defs_hash_same_source"
    );
    assert_eq!(
        snapshot.content_hash, injection.content_hash,
        "reason=snapshot_content_hash_same_source"
    );
    let economy = snapshot
        .gameplay
        .players
        .get(&PLAYER)
        .cloned()
        .expect("reason=active_player_slot_exists");
    assert_eq!(
        (economy.gold, economy.lumber),
        (500, 150),
        "reason=frame_zero_opening_gold_lumber"
    );
}

/// 拍板真值经真实入口注入后进入冻结定义、内容身份与快照头。
#[test]
fn classic_opening_truth_reaches_frozen_definitions_and_snapshot() {
    let truth = classic_opening_economy();
    assert_eq!(truth.gold, Some(500), "reason=R3_1_gold");
    assert_eq!(truth.lumber, Some(150), "reason=R3_1_lumber");
    assert_eq!(
        truth.upkeep_tax_percent,
        Some([0, 30, 60]),
        "reason=R3_2_tax"
    );
    assert_eq!(
        truth.upkeep_thresholds,
        Some([(40, 70), (50, 80), (90, 100)]),
        "reason=R3_2_thresholds"
    );
    assert_eq!(truth.upkeep_row_index, Some(0), "reason=R3_2_row_index");

    let injection = injected("reach");
    let neutral = stripped(&injection);
    assert_eq!(
        neutral.definitions.opening_economy(),
        None,
        "reason=missing_opening_segment_is_neutral"
    );
    assert_eq!(
        neutral.definitions.opening_upkeep_gold_percent(40),
        None,
        "reason=missing_opening_tax_is_neutral"
    );
    let neutral_sim = create_match(&neutral, SEED);
    let neutral_economy = neutral_sim
        .capture_snapshot()
        .gameplay
        .players
        .get(&PLAYER)
        .map(|economy| (economy.gold, economy.lumber))
        .unwrap_or((0, 0));
    assert_eq!(
        neutral_economy,
        (0, 0),
        "reason=missing_opening_segment_keeps_default_economy"
    );
    assert_opening_chain(&injection, neutral.definitions.content_hash());
}

/// 两实例同命令序列下开局经济逐帧一致（帧零与后续 16 帧）。
#[test]
fn two_instances_agree_frame_by_frame_with_same_commands() {
    let injection = injected("parity");
    let mut first = create_match(&injection, SEED);
    let mut second = create_match(&injection, SEED);

    let check_frame = |left: &w3_core::RtsMatch, right: &w3_core::RtsMatch, frame: u64| {
        assert_eq!(
            left.first_difference(right),
            None,
            "reason=frame_parity frame={frame}"
        );
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=state_hash_parity frame={frame}"
        );
        let left_snapshot = left.capture_snapshot();
        let right_snapshot = right.capture_snapshot();
        assert_eq!(
            left_snapshot.defs_hash, right_snapshot.defs_hash,
            "reason=defs_hash_parity frame={frame}"
        );
        let left_economy = left_snapshot
            .gameplay
            .players
            .get(&PLAYER)
            .cloned()
            .expect("reason=active_player_slot_exists");
        let right_economy = right_snapshot
            .gameplay
            .players
            .get(&PLAYER)
            .cloned()
            .expect("reason=active_player_slot_exists");
        assert_eq!(
            (left_economy.gold, left_economy.lumber),
            (right_economy.gold, right_economy.lumber),
            "reason=opening_economy_parity frame={frame}"
        );
    };
    check_frame(&first, &second, 0);

    for frame in 0..16 {
        if frame == 0 {
            for sim in [&mut first, &mut second] {
                sim.step();
                let command = GameplayCommand::new(
                    Frame::new(1),
                    PLAYER,
                    1,
                    GameplayCommandKind::Gather {
                        unit: EntityId::new(1).expect("reason=valid_fixture_entity"),
                        mine: EntityId::NONE,
                    },
                );
                sim.submit_gameplay_command(command)
                    .expect("reason=valid_gather_command");
            }
        }
        first.step();
        second.step();
        check_frame(&first, &second, frame + 1);
    }
}

/// 形态①反向验证：漏注入与错值两个缺陷态 MUST 在同一断言族验红；
/// 元断言证明缺陷态确为 `None` 段 / 异值段，不是靠别处巧合失败。
#[test]
fn defect_state_fails_opening_chain_assertions() {
    let good = injected("defect");
    let neutral = stripped(&good);
    let neutral_defs_hash = neutral.definitions.content_hash();
    assert_opening_chain(&good, neutral_defs_hash);

    // 缺陷态①：漏注入 `with_opening_economy`，退化为中性定义。
    assert_eq!(neutral.definitions.opening_economy(), None);
    assert_eq!(
        neutral.definitions.content_hash(),
        neutral_defs_hash,
        "reason=neutral_hash_is_baseline"
    );
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_opening_chain(&neutral, neutral_defs_hash)
    }));
    assert!(outcome.is_err(), "reason=missing_injection_must_fail");

    // 缺陷态②：注入位置正确但真值错误（400 金 / 税率 20/50）。
    let wrong = misvalued(&good);
    assert_ne!(
        wrong.definitions.content_hash(),
        good.definitions.content_hash(),
        "reason=wrong_values_change_defs_hash"
    );
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_opening_chain(&wrong, neutral_defs_hash)
    }));
    assert!(outcome.is_err(), "reason=wrong_values_must_fail");
}
