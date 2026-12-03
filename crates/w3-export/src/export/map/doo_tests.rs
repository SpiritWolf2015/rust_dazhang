//! `doo.rs` 单元测试：可变长字段跳过、字段取值与缺陷态验红。

use crate::export::map::MapError;

use super::{parse_doodads, parse_units};

/// 一条完整 v8 单位记录（subversion 11、含空的可变长集合、randomFlag=-1）。
fn sample_units() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"W3do");
    b.extend_from_slice(&8i32.to_le_bytes());
    b.extend_from_slice(&11i32.to_le_bytes()); // subversion
    b.extend_from_slice(&1i32.to_le_bytes()); // count
    b.extend_from_slice(b"hpea");
    b.extend_from_slice(&0i32.to_le_bytes()); // variation
    for value in [1.0f32, 2.0, 3.0] {
        b.extend_from_slice(&value.to_le_bytes());
    }
    b.extend_from_slice(&0.5f32.to_le_bytes()); // angle
    for value in [1.0f32, 1.0, 1.0] {
        b.extend_from_slice(&value.to_le_bytes()); // scale
    }
    b.push(2); // flags
    b.extend_from_slice(&3i32.to_le_bytes()); // owner
    b.push(0); // unknown1
    b.push(0); // unknown2
    for _ in 0..3 {
        b.extend_from_slice(&0i32.to_le_bytes()); // hp / mana / item table ptr
    }
    b.extend_from_slice(&0i32.to_le_bytes()); // item set count
    b.extend_from_slice(&0i32.to_le_bytes()); // gold amount
    b.extend_from_slice(&0.0f32.to_le_bytes()); // target acquisition
    b.extend_from_slice(&0i32.to_le_bytes()); // hero level
    for _ in 0..3 {
        b.extend_from_slice(&0i32.to_le_bytes()); // str / agi / int
    }
    b.extend_from_slice(&0i32.to_le_bytes()); // inventory count
    b.extend_from_slice(&0i32.to_le_bytes()); // ability count
    b.extend_from_slice(&(-1i32).to_le_bytes()); // random flag
    b.extend_from_slice(&0i32.to_le_bytes()); // custom color
    b.extend_from_slice(&0i32.to_le_bytes()); // waygate
    b.extend_from_slice(&42i32.to_le_bytes()); // creation number
    b
}

/// 一条完整 v8 装饰物记录（含一个掉落物品集，验证可变长跳过）。
fn sample_doodads() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"W3do");
    b.extend_from_slice(&8i32.to_le_bytes());
    b.extend_from_slice(&11i32.to_le_bytes());
    b.extend_from_slice(&1i32.to_le_bytes());
    b.extend_from_slice(b"LTlt");
    b.extend_from_slice(&7i32.to_le_bytes()); // variation
    for value in [10.0f32, 20.0, 30.0] {
        b.extend_from_slice(&value.to_le_bytes());
    }
    b.extend_from_slice(&1.5f32.to_le_bytes()); // angle
    for value in [1.0f32, 1.0, 1.0] {
        b.extend_from_slice(&value.to_le_bytes());
    }
    b.push(1); // flags
    b.push(80); // life
    b.extend_from_slice(&0i32.to_le_bytes()); // item table ptr
    b.extend_from_slice(&1i32.to_le_bytes()); // item set count
    b.extend_from_slice(&1i32.to_le_bytes()); // item count
    b.extend_from_slice(b"pgem");
    b.extend_from_slice(&50i32.to_le_bytes()); // chance
    b.extend_from_slice(&99i32.to_le_bytes()); // creation number
    b
}

#[test]
fn units_record_fields_are_parsed_after_skipping_variable_lengths() {
    let file = parse_units(&sample_units()).expect("reason=sample_parses");
    assert_eq!(file.format_version, 8);
    assert_eq!(file.subversion, 11);
    assert_eq!(file.units.len(), 1);
    let unit = &file.units[0];
    assert_eq!(unit.type_id, "hpea");
    assert_eq!(unit.variation, 0);
    assert_eq!(unit.position, [1.0, 2.0, 3.0]);
    assert_eq!(unit.angle, 0.5);
    assert_eq!(unit.owner, 3);
    assert_eq!(unit.flags, 2);
    assert_eq!(unit.creation_number, 42);
}

#[test]
fn doodads_record_skips_item_sets_and_parses_fields() {
    let file = parse_doodads(&sample_doodads()).expect("reason=sample_parses");
    assert_eq!(file.doodads.len(), 1);
    let doodad = &file.doodads[0];
    assert_eq!(doodad.id, "LTlt");
    assert_eq!(doodad.variation, 7);
    assert_eq!(doodad.position, [10.0, 20.0, 30.0]);
    assert_eq!(doodad.angle, 1.5);
    assert_eq!(doodad.flags, 1);
    assert_eq!(doodad.life, 80);
    assert_eq!(doodad.creation_number, 99);
}

#[test]
fn two_units_are_located_after_variable_length_payloads() {
    let mut bytes = sample_units();
    // 复制第一条记录体（去掉 16 字节文件头）接在后面，count 改为 2。
    let record = bytes[16..].to_vec();
    bytes[12..16].copy_from_slice(&2i32.to_le_bytes());
    bytes.extend_from_slice(&record);
    let file = parse_units(&bytes).expect("reason=two_records_parse");
    assert_eq!(file.units.len(), 2, "reason=second_record_found");
    assert_eq!(file.units[1].creation_number, 42);
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn bad_doo_magic_is_rejected() {
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=baseline_must_parse"
    );
    let mut bytes = sample_units();
    bytes[0..4].copy_from_slice(b"NOPE");
    assert_eq!(
        parse_units(&bytes),
        Err(MapError::BadMagic {
            expected: "W3do",
            found: "NOPE".into(),
        })
    );
}

#[test]
fn v7_roc_doo_is_rejected_not_silently_misparsed() {
    // ROC v7 记录布局不同；必须显式报错，不能按 v8 布局悄悄读出错位数据。
    let mut bytes = sample_units();
    bytes[4..8].copy_from_slice(&7i32.to_le_bytes());
    assert_eq!(
        parse_units(&bytes),
        Err(MapError::UnsupportedVersion {
            what: "units doo version",
            found: 7,
        })
    );
    // 元断言：v8 基线必须成功，证明验红不是恒真。
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=v8_baseline_ok"
    );
}

#[test]
fn unsupported_doo_version_is_rejected() {
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=baseline_must_parse"
    );
    let mut bytes = sample_units();
    bytes[4..8].copy_from_slice(&9i32.to_le_bytes());
    assert_eq!(
        parse_units(&bytes),
        Err(MapError::UnsupportedVersion {
            what: "units doo version",
            found: 9,
        })
    );
}

#[test]
fn negative_count_is_rejected() {
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=baseline_must_parse"
    );
    let mut bytes = sample_units();
    bytes[12..16].copy_from_slice(&(-1i32).to_le_bytes());
    assert_eq!(
        parse_units(&bytes),
        Err(MapError::InvalidCount {
            what: "units doo count",
            found: -1,
        })
    );
}

#[test]
fn truncated_doo_record_is_rejected() {
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=baseline_must_parse"
    );
    let bytes = sample_units();
    assert!(matches!(
        parse_units(&bytes[..bytes.len() - 4]),
        Err(MapError::Truncated(_))
    ));
}

#[test]
fn unsupported_random_flag_is_rejected() {
    assert!(
        parse_units(&sample_units()).is_ok(),
        "reason=baseline_must_parse"
    );
    let mut bytes = sample_units();
    // 末尾 16 字节是 randomFlag / customColor / waygate / creationNumber。
    let flag_at = bytes.len() - 16;
    bytes[flag_at..flag_at + 4].copy_from_slice(&7i32.to_le_bytes());
    assert_eq!(parse_units(&bytes), Err(MapError::UnsupportedRandomFlag(7)));
}
