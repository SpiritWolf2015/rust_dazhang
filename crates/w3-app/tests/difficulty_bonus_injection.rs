//! AI 难度倍率冻结真值可选注入的端到端回归（`ai-difficulty-behavior` / ADR 0004）。
//!
//! 本机合法导出表当前没有难度倍率 / 波次帧列（`Misc/MechanismValues.yaml`
//! 只有 `damage_matrix`），故倍率真值保持 `[待核]`：只回归「可选运行时注入
//! 入口 + 空表中性回落 + 同源身份随真值表变化」。夹具全是**真实导出列名 +
//! 合成整数值**，不含任何本机导出真值 / 资产（ADR 0001 / 0004）。
//!
//! 覆盖：真值表与导出列同源、注入态身份变化、空表 / 缺列逐字节一致、
//! 同表重复构造一致、端到端快照身份、部分真值列行不登记 0 真值档，以及
//! 形态①反例元断言（漏接 builder、伪造编译期常量、缺列回落 0 必在断言族
//! 上验红）。

use std::collections::BTreeMap;

use w3_app::inject::{
    DifficultyBonusTruthRow, freeze_definitions, freeze_definitions_with_difficulty_bonuses,
};
use w3_app::{Injection, combine_content_hash, create_match, inject_map_with_definitions};
use w3_content::{
    DefinitionTables, DoodadsFile, FrozenDefinitions as ContentDefinitions, ParsedMap, SlkTable,
    TerrainHeightfield, UnitsFile, from_slk_tables,
};
use w3_core::ai_captain_rules::{first_wave_frames, wave_gap_frames};
use w3_core::{AiDifficulty, DifficultyBonusDef, FrozenDefinitions as CoreDefinitions};

/// 合成夹具 ID（非导出真值）。
const UNIT_ID: &str = "AAAA";
/// 三档难度语义码（`MELEE_NEWBIE` / `MELEE_NORMAL` / `MELEE_INSANE`），
/// 是引擎语义码而非本机导出数值。
const NEWBIE: u8 = 1;
const NORMAL: u8 = 2;
const INSANE: u8 = 3;

/// 合成 `ParsedMap`：与 `lumber_category_injection.rs` 的夹具同形状，
/// 一张单位、无装饰物，保证静态摆放登记段稳定。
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
    let units: UnitsFile = serde_yml::from_str(&format!(
        r#"{{"count":1,"units":[{{"typeId":"{UNIT_ID}","position":{{"x":1.0,"y":1.0,"z":0.0}},"owner":1}}]}}"#
    ))
    .unwrap();
    let doodads: DoodadsFile = serde_yml::from_str(r#"{"count":0,"doodads":[]}"#).unwrap();
    ParsedMap {
        heightfield,
        units: units.units,
        doodads: doodads.doodads,
    }
}

/// 合成 `Misc/MechanismValues.yaml` 形状表：唯一真实列名 `damage_matrix`
/// + 合成 7×8 中性整数矩阵（缺该表即 `MechanismValues::default()`）。
fn mechanism_table() -> SlkTable {
    let matrix = "[[100,100,100,100,100,100,100,100],[100,100,100,100,100,100,100,100],\
                  [100,100,100,100,100,100,100,100],[100,100,100,100,100,100,100,100],\
                  [100,100,100,100,100,100,100,100],[100,100,100,100,100,100,100,100],\
                  [100,100,100,100,100,100,100,100]]";
    serde_yml::from_str(&format!(
        r#"{{"columns":1,"rows":1,"headers":["damage_matrix"],
             "recordCount":1,"records":[{{"damage_matrix":"{matrix}"}}]}}"#
    ))
    .unwrap()
}

/// 含 / 缺可选机制表的合成 `ContentDefinitions` fixture。
fn content_definitions(misc: Option<&SlkTable>) -> ContentDefinitions {
    let units: SlkTable = serde_yml::from_str(&format!(
        r#"{{"recordCount":1,"records":[{{"unitID":"{UNIT_ID}","HP":100,"realM":20}}]}}"#
    ))
    .unwrap();
    from_slk_tables(&DefinitionTables {
        units: Some(&units),
        misc,
        ..Default::default()
    })
    .unwrap()
}

/// 可选真值行的合成夹具（非导出真值、不是编译期注入常量表）：
/// 两档登记、一档不登记，登记档均四列齐全；缺列行的拒绝口径由
/// `partial_truth_rows_do_not_register_zero_valued_bonus` 单独回归。
fn truth_rows() -> Vec<DifficultyBonusTruthRow> {
    vec![
        DifficultyBonusTruthRow {
            code: Some(i64::from(NEWBIE)),
            deposit_bonus_numerator: Some(1),
            first_wave_delay_frames: Some(7200),
            wave_gap_frames: Some(1800),
        },
        DifficultyBonusTruthRow {
            code: Some(i64::from(INSANE)),
            deposit_bonus_numerator: Some(2),
            first_wave_delay_frames: Some(3600),
            wave_gap_frames: Some(900),
        },
    ]
}

/// 直接从夹具真值列重建期望冻结定义表（独立于 `build_difficulty_bonuses`，
/// 使「与导出列同源」成为可证伪的断言而非自证）。
fn expected_bonuses() -> BTreeMap<u8, DifficultyBonusDef> {
    BTreeMap::from([
        (
            NEWBIE,
            DifficultyBonusDef {
                deposit_bonus_numerator: 1,
                first_wave_delay_frames: 7200,
                wave_gap_frames: 1800,
            },
        ),
        (
            INSANE,
            DifficultyBonusDef {
                deposit_bonus_numerator: 2,
                first_wave_delay_frames: 3600,
                wave_gap_frames: 900,
            },
        ),
    ])
}

/// 端到端注入：冻结定义由可选真值入口构造，静态摆放登记段沿用真实
/// `inject_map_with_definitions` 的结果，再按既有口径组合内容身份。
fn injection_with_bonuses(
    map: &ParsedMap,
    defs: &ContentDefinitions,
    rows: &[DifficultyBonusTruthRow],
) -> Injection {
    let mut injection = inject_map_with_definitions(map, defs).unwrap();
    let core = freeze_definitions_with_difficulty_bonuses(defs, rows)
        .unwrap()
        .with_static_placements(injection.definitions.static_placements().clone());
    injection.content_hash = combine_content_hash(injection.world.identity(), core.content_hash());
    injection.definitions = core;
    injection
}

/// 端到端断言族：真值表同源、内容身份同源、快照 `defs_hash` 同源。
/// 缺陷态（漏接 `with_difficulty_bonuses` / 伪造编译期常量）MUST 在本族验红。
fn assert_difficulty_chain(
    injection: &Injection,
    expected: &BTreeMap<u8, DifficultyBonusDef>,
    baseline_hash: u64,
) {
    let core = &injection.definitions;
    assert_eq!(
        core.difficulty_bonuses(),
        expected,
        "reason=truth_table_same_source"
    );
    for (code, def) in expected {
        assert_eq!(
            core.difficulty_bonus(*code),
            Some(def),
            "reason=difficulty_bonus_lookup"
        );
    }
    assert_ne!(
        core.content_hash(),
        baseline_hash,
        "reason=0xA4_tail_changes_defs_hash"
    );
    assert_eq!(
        injection.content_hash,
        combine_content_hash(injection.world.identity(), core.content_hash()),
        "reason=content_hash_same_source"
    );
    let sim = create_match(injection, 7);
    assert_eq!(
        sim.definitions().difficulty_bonuses(),
        expected,
        "reason=match_definitions_same_source"
    );
    assert_eq!(
        sim.capture_snapshot().defs_hash,
        core.content_hash(),
        "reason=snapshot_defs_hash_same_source"
    );
}

/// 真值行经可选入口落到冻结定义，并端到端进内容身份与快照头。
#[test]
fn difficulty_bonus_truth_rows_reach_frozen_definitions() {
    let map = fixture_map();
    let table = mechanism_table();
    let defs = content_definitions(Some(&table));
    let baseline = freeze_definitions(&defs).unwrap();
    assert!(baseline.difficulty_bonuses().is_empty());
    assert_eq!(baseline.difficulty_bonus(INSANE), None);

    let expected = expected_bonuses();
    let core = freeze_definitions_with_difficulty_bonuses(&defs, &truth_rows()).unwrap();
    assert_eq!(core.difficulty_bonuses(), &expected);
    assert_eq!(core.difficulty_bonus(INSANE), expected.get(&INSANE));
    assert_eq!(core.difficulty_bonus(NORMAL), None);
    // builder 在链最末尾：直接对中性定义调用同名 builder 得到同一身份。
    assert_eq!(
        core,
        baseline.clone().with_difficulty_bonuses(expected.clone()),
        "reason=with_difficulty_bonuses_is_last_builder"
    );

    let injection = injection_with_bonuses(&map, &defs, &truth_rows());
    let neutral = inject_map_with_definitions(&map, &defs).unwrap();
    assert_difficulty_chain(&injection, &expected, neutral.definitions.content_hash());
}

/// 真值表变化即改变 `defs_hash` / `content_hash`（同源注入身份），
/// 同表重复构造逐字节一致。
#[test]
fn truth_table_changes_same_source_identity() {
    let map = fixture_map();
    let table = mechanism_table();
    let defs = content_definitions(Some(&table));
    let baseline = freeze_definitions(&defs).unwrap();
    let full = freeze_definitions_with_difficulty_bonuses(&defs, &truth_rows()).unwrap();
    assert_ne!(full.content_hash(), baseline.content_hash());

    // 只改一个倍率分子，身份如实变化（不冻结编译期真值）。
    let mut changed_rows = truth_rows();
    changed_rows[1].deposit_bonus_numerator = Some(3);
    let changed = freeze_definitions_with_difficulty_bonuses(&defs, &changed_rows).unwrap();
    assert_ne!(changed.content_hash(), full.content_hash());
    assert_eq!(
        changed
            .difficulty_bonus(INSANE)
            .unwrap()
            .deposit_bonus_numerator,
        3
    );

    // 少登记一档：类别表变化同样改变身份，且未登记档显式中性。
    let partial = freeze_definitions_with_difficulty_bonuses(&defs, &truth_rows()[..1]).unwrap();
    assert_ne!(partial.content_hash(), full.content_hash());
    assert_eq!(partial.difficulty_bonus(INSANE), None);

    // 端到端内容身份随真值表变化，且始终同源可复算。
    let full_injection = injection_with_bonuses(&map, &defs, &truth_rows());
    let changed_injection = injection_with_bonuses(&map, &defs, &changed_rows);
    assert_ne!(full_injection.content_hash, changed_injection.content_hash);
    for injection in [&full_injection, &changed_injection] {
        assert_eq!(
            injection.content_hash,
            combine_content_hash(
                injection.world.identity(),
                injection.definitions.content_hash()
            )
        );
    }

    // 同表重复构造：冻结定义整体与内容身份逐字节一致。
    let repeated = freeze_definitions_with_difficulty_bonuses(&defs, &truth_rows()).unwrap();
    assert_eq!(repeated, full);
    assert_eq!(repeated.content_hash(), full.content_hash());
    let repeated_injection = injection_with_bonuses(&map, &defs, &truth_rows());
    assert_eq!(repeated_injection.definitions, full_injection.definitions);
    assert_eq!(repeated_injection.content_hash, full_injection.content_hash);
}

/// 缺表 / 空表 / 全缺列行显式中性：不追加 `0xA4` 段，与未接线基线
/// 逐字节一致，`difficulty_bonus` 一律 `None`。
#[test]
fn missing_and_empty_truth_tables_are_byte_identical_neutral() {
    let map = fixture_map();
    let table = mechanism_table();
    let defs = content_definitions(Some(&table));
    let no_misc = content_definitions(None);
    let baseline = freeze_definitions(&defs).unwrap();
    let no_misc_baseline = freeze_definitions(&no_misc).unwrap();

    // 空真值表与「未接线」的中性定义全等（含 `defs_hash`）。
    let empty = freeze_definitions_with_difficulty_bonuses(&defs, &[]).unwrap();
    assert_eq!(empty, baseline);
    assert_eq!(empty.content_hash(), baseline.content_hash());
    assert_eq!(
        freeze_definitions_with_difficulty_bonuses(&no_misc, &[]).unwrap(),
        no_misc_baseline
    );

    // 空 `0xA4` 段不追加字节：显式调用空 builder 哈希逐字节不变。
    assert_eq!(
        baseline.content_hash(),
        baseline
            .clone()
            .with_difficulty_bonuses(BTreeMap::new())
            .content_hash()
    );

    // 全缺列行 / 只有难度码但无真值列的行一律跳过，不伪造中性真值表。
    for rows in [
        vec![DifficultyBonusTruthRow::default()],
        vec![DifficultyBonusTruthRow {
            code: Some(i64::from(INSANE)),
            ..Default::default()
        }],
    ] {
        let core: CoreDefinitions =
            freeze_definitions_with_difficulty_bonuses(&defs, &rows).unwrap();
        assert!(core.difficulty_bonuses().is_empty());
        assert_eq!(core.difficulty_bonus(INSANE), None);
        assert_eq!(core, baseline);
    }

    // 端到端中性注入与 `inject_map_with_definitions` 逐字节一致。
    let neutral = injection_with_bonuses(&map, &defs, &[]);
    let unwired = inject_map_with_definitions(&map, &defs).unwrap();
    assert_eq!(neutral.definitions, unwired.definitions);
    assert_eq!(neutral.content_hash, unwired.content_hash);
    assert_eq!(neutral.spawn_commands, unwired.spawn_commands);
}

/// 部分真值列的行 MUST NOT 把该档登记为 0 真值：缺任一列即跳过该档，
/// `difficulty_bonus` 返回 `None`、冻结定义与未接线基线逐字节一致，且
/// `w3-core` 消费方仍取形状表的首波 / 波间隔值（不静默改成 0）。
/// 形态①反例元断言：缺陷态（缺列回落成 0 后登记）MUST 在同一断言族验红；
/// 消费方如何处置已登记的 0 值属 `w3-core` 范围，本回归只验注入层拒绝该档。
#[test]
fn partial_truth_rows_do_not_register_zero_valued_bonus() {
    let defs = content_definitions(Some(&mechanism_table()));
    let baseline = freeze_definitions(&defs).unwrap();
    // 三档各缺一列 / 缺多列，难度码列均存在：逐行拒绝而非整表碰巧为空。
    let partial_rows = [
        DifficultyBonusTruthRow {
            code: Some(i64::from(INSANE)),
            deposit_bonus_numerator: Some(2),
            ..Default::default()
        },
        DifficultyBonusTruthRow {
            code: Some(i64::from(NORMAL)),
            deposit_bonus_numerator: Some(2),
            first_wave_delay_frames: Some(3600),
            ..Default::default()
        },
        DifficultyBonusTruthRow {
            code: Some(i64::from(NEWBIE)),
            first_wave_delay_frames: Some(7200),
            wave_gap_frames: Some(1800),
            ..Default::default()
        },
    ];
    let core = freeze_definitions_with_difficulty_bonuses(&defs, &partial_rows).unwrap();
    assert!(core.difficulty_bonuses().is_empty());
    for code in [NEWBIE, NORMAL, INSANE] {
        assert_eq!(
            core.difficulty_bonus(code),
            None,
            "reason=partial_truth_columns_must_not_register_zero_valued_bonus"
        );
    }
    assert_eq!(core, baseline);
    assert_eq!(core.content_hash(), baseline.content_hash());
    assert_eq!(
        first_wave_frames(&core, AiDifficulty::Newbie),
        first_wave_frames(&baseline, AiDifficulty::Newbie)
    );
    assert_eq!(
        wave_gap_frames(&core, AiDifficulty::Newbie),
        Some(1800),
        "reason=shaped_wave_gap_must_not_be_zeroed"
    );

    // 缺列行与全列行混排：只登记四列齐全的档，缺列档仍为 `None`。
    let mut mixed_rows = partial_rows.to_vec();
    mixed_rows.push(truth_rows()[1]);
    let mixed = freeze_definitions_with_difficulty_bonuses(&defs, &mixed_rows).unwrap();
    assert_eq!(
        mixed.difficulty_bonuses(),
        &BTreeMap::from([(INSANE, *expected_bonuses().get(&INSANE).unwrap())]),
        "reason=only_full_column_rows_are_registered"
    );
    assert_eq!(mixed.difficulty_bonus(NEWBIE), None);
    assert_eq!(mixed.difficulty_bonus(NORMAL), None);

    // 缺陷态：旧实现把缺列回落成 0 并登记 NEWBIE 档；0 真值档确被登记
    // 即为缺陷证据，消费方是否把 0 当真值不在本回归断言范围。
    let zero_bonus = DifficultyBonusDef::default();
    let defective = baseline
        .clone()
        .with_difficulty_bonuses(BTreeMap::from([(NEWBIE, zero_bonus)]));
    assert_eq!(
        defective.difficulty_bonus(NEWBIE),
        Some(&zero_bonus),
        "reason=zero_fallback_registers_default_bonus"
    );
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert!(defective.difficulty_bonuses().is_empty());
        assert_eq!(defective.difficulty_bonus(NEWBIE), None);
        assert_eq!(&defective, &baseline);
        assert_eq!(
            first_wave_frames(&defective, AiDifficulty::Newbie),
            Some(7200)
        );
        assert_eq!(
            wave_gap_frames(&defective, AiDifficulty::Newbie),
            Some(1800)
        );
    }));
    assert!(
        outcome.is_err(),
        "reason=zero_valued_bonus_must_fail_assertions"
    );
}

/// 形态①反向验证：缺陷态（空真值表等价「漏调
/// `with_difficulty_bonuses`」，以及伪造另一组编译期常量）MUST 在同一
/// 断言族上验红；元断言证明缺陷态确为显式中性 / 异表，不是靠别处巧合
/// 让断言失败。
#[test]
fn defect_state_fails_difficulty_chain_assertions() {
    let map = fixture_map();
    let table = mechanism_table();
    let defs = content_definitions(Some(&table));
    let expected = expected_bonuses();
    // 未接线基线带静态摆放登记段，故 `0xA4` 段是唯一差异来源。
    let unwired = inject_map_with_definitions(&map, &defs).unwrap();
    let baseline_hash = unwired.definitions.content_hash();
    let good = injection_with_bonuses(&map, &defs, &truth_rows());
    assert_difficulty_chain(&good, &expected, baseline_hash);

    // 缺陷态①：漏接 builder（等价空真值表入口）。
    assert!(unwired.definitions.difficulty_bonuses().is_empty());
    assert_eq!(unwired.definitions.difficulty_bonus(INSANE), None);
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_difficulty_chain(&unwired, &expected, baseline_hash)
    }));
    assert!(
        outcome.is_err(),
        "reason=missing_builder_must_fail_assertions"
    );
    let neutral = injection_with_bonuses(&map, &defs, &[]);
    assert_eq!(neutral.definitions, unwired.definitions);
    assert_eq!(neutral.content_hash, unwired.content_hash);

    // 缺陷态②：伪造编译期常量表（另一组固定倍率 / 波次帧）。
    let fake_rows = vec![DifficultyBonusTruthRow {
        code: Some(i64::from(INSANE)),
        deposit_bonus_numerator: Some(9),
        first_wave_delay_frames: Some(999),
        wave_gap_frames: Some(99),
    }];
    let fake = injection_with_bonuses(&map, &defs, &fake_rows);
    let fake_table = BTreeMap::from([(
        INSANE,
        DifficultyBonusDef {
            deposit_bonus_numerator: 9,
            first_wave_delay_frames: 999,
            wave_gap_frames: 99,
        },
    )]);
    assert_eq!(fake.definitions.difficulty_bonuses(), &fake_table);
    assert_ne!(
        fake.definitions.content_hash(),
        good.definitions.content_hash()
    );
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        assert_difficulty_chain(&fake, &expected, baseline_hash)
    }));
    assert!(
        outcome.is_err(),
        "reason=faked_compile_time_constant_must_fail_assertions"
    );
}
