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
