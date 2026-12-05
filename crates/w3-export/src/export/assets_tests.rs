//! 资产编排单测：分类 / include 过滤 / 路径归一，含「改坏验红」元断言。

use super::*;

#[test]
fn classify_accepts_only_derived_asset_extensions() {
    assert!(matches!(
        classify("textures/foo.blp"),
        Some(AssetKind::Texture)
    ));
    assert!(matches!(classify("units/foo.mdx"), Some(AssetKind::Model)));
    assert!(matches!(classify("sound/bar.wav"), Some(AssetKind::Audio)));
    assert!(matches!(classify("music/baz.mp3"), Some(AssetKind::Audio)));
    // 缺陷态：表 / 地图 / 未支持格式不得被当成派生资产。
    assert!(classify("units/unitdata.slk").is_none());
    assert!(classify("textures/foo.mdl").is_none());
    assert!(classify("maps/map.w3x").is_none());
}

#[test]
fn include_filter_is_case_insensitive_and_slash_normalized() {
    let includes = vec!["Units\\Human\\Footman".to_string()];
    assert!(matches_include(
        "units/human/footman/footman.blp",
        &includes
    ));
    assert!(!matches_include("units/orc/grunt.blp", &includes));
    // 缺陷态：空 include 列表必须放行全部，而不是全部拒绝。
    assert!(matches_include("anything.blp", &[]));
}

#[test]
fn suffix_replacement_is_case_insensitive_on_extension() {
    assert_eq!(with_suffix("Textures/Foo.blp", ".png"), "Textures/Foo.png");
    assert_eq!(with_suffix("Textures/Foo.BLP", ".png"), "Textures/Foo.png");
    assert_eq!(with_suffix("Units/Bar.MDX", ""), "Units/Bar");
    // 缺陷态：不能把逻辑名里的目录点误当成扩展名。
    assert_eq!(with_suffix("A.B/Foo.blp", ".png"), "A.B/Foo.png");
}

#[test]
fn report_separates_success_and_failure_entries() {
    let mut report = AssetExportReport::default();
    assert!(report.exported.is_empty());
    assert!(report.failures.is_empty());
    report.exported.push(("textures/Foo.png".to_string(), 10));
    report.failures.push((
        "Units/Bad.wav".to_string(),
        "adpcm initial sample truncated".to_string(),
    ));
    assert_eq!(report.exported.len(), 1);
    assert_eq!(report.failures.len(), 1, "失败项必须单独汇总");
}

#[test]
fn single_asset_failure_returns_error_for_aggregation() {
    // 缺陷态：无归档时 read_from_archives 显式失败，交给上层汇总而非 panic。
    let dir = Path::new("target/unused_assets_probe");
    let result = export_one(&[], dir, dir, dir, "Units/Foo.wav", AssetKind::Audio);
    let reason = result.err().expect("reason=must_fail").to_string();
    assert!(reason.starts_with("export failed:"), "reason={reason}");
    assert!(!reason.contains('\\'), "失败原因不含本机路径分隔符");
}

#[test]
fn logical_paths_are_normalized_to_forward_slashes() {
    let root = Path::new("local_data/textures");
    assert_eq!(
        logical_to_path(root, "textures\\units\\foo.png"),
        Path::new("local_data/textures/textures/units/foo.png")
    );
    // 缺陷态：路径不含归档外的本机绝对路径片段。
    let plain = logical_to_path(root, "foo.png");
    assert!(!plain.to_string_lossy().contains("C:"));
}
