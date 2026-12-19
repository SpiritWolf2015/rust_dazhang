//! `w3u.rs` 单元测试：自定义 schema 读写往返、空模板与缺陷态验红。

use crate::export::map::MapError;

use super::{CustomUnitsFile, parse_custom_units, render_custom_units};

fn template() -> CustomUnitsFile {
    CustomUnitsFile {
        format_version: 1,
        source: "war3map.w3u".into(),
        units: Vec::new(),
    }
}

#[test]
fn empty_template_roundtrips_and_carries_no_truth() {
    let text = render_custom_units(&template());
    assert!(
        text.contains("# Custom schema for war3map.w3u"),
        "reason=schema_marker"
    );
    assert!(text.contains("units: []\n"), "reason=empty_list");
    assert!(!text.contains("  - "), "reason=no_truth_rows");
    assert!(!text.contains('\r'), "reason=lf_only");
    assert!(text.ends_with('\n'), "reason=trailing_newline");
    let parsed = parse_custom_units(&text).expect("reason=roundtrip_parses");
    assert_eq!(parsed, template(), "reason=roundtrip_equal");
}

#[test]
fn synthetic_id_list_roundtrips() {
    let original = CustomUnitsFile {
        format_version: 1,
        source: "war3map.w3u".into(),
        units: vec!["AAAA".into(), "BBBB".into()],
    };
    let text = render_custom_units(&original);
    assert!(text.contains("  - \"AAAA\"\n"), "reason=quoted_id");
    let parsed = parse_custom_units(&text).expect("reason=roundtrip_parses");
    assert_eq!(parsed, original, "reason=roundtrip_equal");
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn missing_format_version_is_rejected() {
    assert!(
        parse_custom_units(&render_custom_units(&template())).is_ok(),
        "reason=baseline_must_parse"
    );
    let broken = "source: \"war3map.w3u\"\nunits: []\n";
    assert_eq!(
        parse_custom_units(broken),
        Err(MapError::Yaml("missing formatVersion".into()))
    );
}

#[test]
fn unquoted_string_is_rejected() {
    assert!(
        parse_custom_units(&render_custom_units(&template())).is_ok(),
        "reason=baseline_must_parse"
    );
    let broken = "formatVersion: 1\nsource: war3map.w3u\nunits: []\n";
    assert_eq!(
        parse_custom_units(broken),
        Err(MapError::Yaml("expected quoted string".into()))
    );
}

#[test]
fn unknown_key_is_rejected() {
    assert!(
        parse_custom_units(&render_custom_units(&template())).is_ok(),
        "reason=baseline_must_parse"
    );
    let broken = "formatVersion: 1\nsource: \"war3map.w3u\"\nunits: []\nextraKey: 1\n";
    assert_eq!(
        parse_custom_units(broken),
        Err(MapError::Yaml("unknown key: extraKey".into()))
    );
}

/// 按 Warsmash `War3ObjectDataChangeset.loadtable` 字节布局构造合成 w3u：
/// version=2（kind 'u'，extended=false）、原始表 1 条 2 个 change、自定义表空。
fn native_fixture() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&2i32.to_le_bytes());
    bytes.extend_from_slice(&1i32.to_le_bytes()); // original table count
    bytes.extend_from_slice(b"hpea");
    bytes.extend_from_slice(b"hpea");
    bytes.extend_from_slice(&2i32.to_le_bytes()); // change count
    bytes.extend_from_slice(b"ureq");
    bytes.extend_from_slice(&3i32.to_le_bytes()); // string value
    bytes.extend_from_slice(b"Rhan\0");
    bytes.extend_from_slice(b"hpea");
    bytes.extend_from_slice(b"urqc");
    bytes.extend_from_slice(&0i32.to_le_bytes()); // int value
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(b"hpea");
    bytes.extend_from_slice(&0i32.to_le_bytes()); // custom table count
    bytes
}

#[test]
fn native_w3u_binary_is_parsed_without_inventing_layout() {
    let changeset = super::parse_w3u_binary(&native_fixture()).expect("reason=native_w3u_ok");
    assert_eq!(changeset.version, 2);
    assert_eq!(changeset.original.len(), 1);
    assert!(changeset.custom.is_empty());
    let entry = &changeset.original[0];
    assert_eq!(entry.original_id, "hpea");
    assert_eq!(entry.new_id, "hpea");
    assert_eq!(entry.changes.len(), 2);
    assert_eq!(entry.changes[0].field_id, "ureq");
    assert_eq!(
        entry.changes[0].value,
        super::ChangeValue::Str("Rhan".into())
    );
    assert_eq!(entry.changes[1].field_id, "urqc");
    assert_eq!(entry.changes[1].value, super::ChangeValue::Int(1));
    assert_eq!(entry.changes[1].extra_id, "hpea");
    let rendered = super::render_object_changes(&changeset);
    assert!(rendered.contains("version: 2"), "reason=version_marker");
    assert!(rendered.contains("ureq"), "reason=field_id_marker");
    assert!(rendered.contains("originalCount: 1"), "reason=count_marker");
    // 元断言：渲染只登记字段 ID 与值类型，不贴原版字符串真值。
    assert!(!rendered.contains("Rhan"), "reason=no_truth_in_render");
}

#[test]
fn malformed_native_w3u_is_rejected() {
    // 截断：原始表条目不完整。
    assert_eq!(
        super::parse_w3u_binary(&native_fixture()[..12]),
        Err(MapError::Truncated("war3map.w3u"))
    );
    // 非法版本显式拒绝。
    let mut bad_version = native_fixture();
    bad_version[..4].copy_from_slice(&9i32.to_le_bytes());
    assert_eq!(
        super::parse_w3u_binary(&bad_version),
        Err(MapError::UnsupportedVersion {
            what: "war3map.w3u",
            found: 9,
        })
    );
    // 负条目数显式拒绝。
    let mut bad_count = native_fixture();
    bad_count[4..8].copy_from_slice(&(-1i32).to_le_bytes());
    assert_eq!(
        super::parse_w3u_binary(&bad_count),
        Err(MapError::InvalidCount {
            what: "war3map.w3u object count",
            found: -1,
        })
    );
    // 元断言：正式态必须成功，证明验红不是恒真。
    assert!(super::parse_w3u_binary(&native_fixture()).is_ok());
}
