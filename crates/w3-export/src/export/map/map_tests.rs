//! `export/map/mod.rs` 单元测试：错误文本边界与必需文件名契约。

use super::*;

#[test]
fn error_texts_are_english_and_path_free() {
    let errors = [
        MapError::Truncated("w3e"),
        MapError::BadMagic {
            expected: "W3E!",
            found: "NOPE".into(),
        },
        MapError::UnsupportedVersion {
            what: "w3i",
            found: 99,
        },
        MapError::InvalidCount {
            what: "units",
            found: -1,
        },
        MapError::InvalidDimension {
            what: "width",
            found: 0,
        },
        MapError::NonUtf8String,
        MapError::UnsupportedRandomFlag(7),
        MapError::Io("entity not found".into()),
        MapError::Yaml("bad shape".into()),
    ];
    for error in &errors {
        let text = error.to_string();
        assert!(text.is_ascii(), "reason=english_only: {text}");
        assert!(!text.contains(":\\"), "reason=no_windows_path: {text}");
        assert!(!text.contains("local_data"), "reason=no_local_path: {text}");
    }
}

#[test]
fn required_archive_file_names_match_reference_list() {
    assert_eq!(W3E, "war3map.w3e");
    assert_eq!(W3I, "war3map.w3i");
    assert_eq!(UNITS_DOO, "war3mapUnits.doo");
    assert_eq!(DOODADS_DOO, "war3map.doo");
}

#[test]
fn missing_map_file_is_reported_without_local_path() {
    let missing = std::env::temp_dir().join(format!("w3_b3_missing_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&missing);
    let error = export_map(&missing, &missing.join("out")).expect_err("reason=must_fail");
    let text = error.to_string();
    assert!(text.is_ascii(), "reason=english_only: {text}");
    assert!(!text.contains("local_data"), "reason=no_local_path: {text}");
}
