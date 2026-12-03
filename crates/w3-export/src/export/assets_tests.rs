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
