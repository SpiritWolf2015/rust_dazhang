//! `w3i.rs` 单元测试：v25 最小子集与缺陷态验红。

use crate::export::map::MapError;

use super::parse;

fn sample_w3i() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&25i32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes()); // saves
    bytes.extend_from_slice(&0i32.to_le_bytes()); // editor version
    bytes.extend_from_slice(b"Booty Bay\0");
    bytes.extend_from_slice(b"Blizzard\0");
    bytes.extend_from_slice(b"\0"); // description
    bytes.extend_from_slice(b"2\0"); // recommended players
    for _ in 0..8 {
        bytes.extend_from_slice(&0.0f32.to_le_bytes());
    }
    for _ in 0..4 {
        bytes.extend_from_slice(&0i32.to_le_bytes());
    }
    bytes.extend_from_slice(&120i32.to_le_bytes()); // playable width
    bytes.extend_from_slice(&90i32.to_le_bytes()); // playable height
    bytes.extend_from_slice(&0u32.to_le_bytes()); // flags
    bytes.push(b'L'); // main ground type
    bytes
}

#[test]
fn v25_minimal_fields_are_parsed() {
    let info = parse(&sample_w3i()).expect("reason=sample_parses");
    assert_eq!(info.format_version, 25);
    assert_eq!(info.name, "Booty Bay");
    assert_eq!(info.author, "Blizzard");
    assert_eq!(info.description, "");
    assert_eq!(info.playable_width, 120);
    assert_eq!(info.playable_height, 90);
    assert_eq!(info.main_ground_type, "L");
}

#[test]
fn zero_ground_type_becomes_empty_string() {
    let mut bytes = sample_w3i();
    *bytes.last_mut().expect("reason=last_byte") = 0;
    let info = parse(&bytes).expect("reason=sample_parses");
    assert_eq!(info.main_ground_type, "");
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn classic_version_range_is_accepted_for_minimal_subset() {
    // 只解析到 mainGroundType 边界，前段布局在 18..=28 内同构、不承诺后段。
    for version in [18i32, 25, 28] {
        let mut bytes = sample_w3i();
        bytes[0..4].copy_from_slice(&version.to_le_bytes());
        let info = parse(&bytes).expect("reason=version_accepted");
        assert_eq!(info.format_version, version);
    }
}

#[test]
fn out_of_range_version_is_rejected() {
    assert!(parse(&sample_w3i()).is_ok(), "reason=baseline_must_parse");
    for version in [17i32, 29] {
        let mut bytes = sample_w3i();
        bytes[0..4].copy_from_slice(&version.to_le_bytes());
        assert_eq!(
            parse(&bytes),
            Err(MapError::UnsupportedVersion {
                what: "w3i",
                found: version,
            })
        );
    }
}

#[test]
fn truncated_w3i_is_rejected() {
    assert!(parse(&sample_w3i()).is_ok(), "reason=baseline_must_parse");
    let bytes = sample_w3i();
    assert!(matches!(parse(&bytes[..20]), Err(MapError::Truncated(_))));
}
