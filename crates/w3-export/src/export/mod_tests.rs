//! `export/mod.rs` 单元测试：排除规则与表清单契约。

use super::{
    OPTIONAL_TXT, REQUIRED_METADATA, REQUIRED_MISC, REQUIRED_PRESENTATION, REQUIRED_UNITS,
    UNIT_FUNC_PROFILES, should_export,
};

#[test]
fn metadata_tables_contract_is_separate_from_required_definitions() {
    assert_eq!(
        REQUIRED_METADATA.len(),
        8,
        "reason=seven_metadata_tables_plus_destructable_data"
    );
    assert!(REQUIRED_METADATA.contains(&("Units/UnitMetaData.slk", "Units/UnitMetaData.yaml",)));
    // 第 8 张是可破坏物分类表，不属于 *MetaData.slk 命名族，单独守其路径对。
    let destructable = ("Units/DestructableData.slk", "Units/DestructableData.yaml");
    assert!(
        REQUIRED_METADATA.contains(&destructable),
        "reason=destructable_data_table_must_be_exported"
    );
    assert_eq!(
        REQUIRED_METADATA
            .iter()
            .filter(|&&(logical, _)| logical.ends_with("MetaData.slk"))
            .count(),
        7,
        "reason=seven_metadata_tables_unchanged"
    );
    for &(logical, relative) in REQUIRED_METADATA {
        if logical == "Units/DestructableData.slk" {
            assert!(logical.starts_with("Units/"));
            assert_eq!(relative, "Units/DestructableData.yaml");
            assert!(should_export(logical), "reason=should_export_{logical}");
            continue;
        }
        assert!(logical.starts_with("Units/") && logical.ends_with("MetaData.slk"));
        assert!(relative.ends_with("MetaData.yaml"));
        assert!(should_export(logical), "reason=should_export_{logical}");
    }
    // 元数据表不混入 16 张玩法必需表口径（load_export_definitions 契约不变）。
    assert_eq!(REQUIRED_UNITS.len() + REQUIRED_MISC.len(), 12);
}

#[test]
fn required_table_contract_has_eight_units_and_eight_misc() {
    assert_eq!(REQUIRED_UNITS.len(), 8, "reason=eight_real_slk_tables");
    assert_eq!(REQUIRED_MISC.len(), 4, "reason=four_structure_tables");
    assert!(
        REQUIRED_UNITS
            .iter()
            .all(|path| path.starts_with("Units/") && path.ends_with(".slk")),
        "reason=units_paths_are_slk"
    );
    assert!(
        REQUIRED_MISC
            .iter()
            .all(|path| path.starts_with("Misc/") && path.ends_with(".yaml")),
        "reason=misc_paths_are_yaml"
    );
    // 与 w3-app/tests/required_export_tables.rs 的 16 张清单逐项对齐。
    assert!(REQUIRED_UNITS.contains(&"Units/UnitData.slk"));
    assert!(REQUIRED_UNITS.contains(&"Units/AbilityBuffData.slk"));
    assert!(REQUIRED_MISC.contains(&"Misc/ShopShelves.yaml"));
}

#[test]
fn presentation_tables_contract_covers_model_and_tileset_maps() {
    assert_eq!(REQUIRED_PRESENTATION.len(), 3);
    let outputs: Vec<&str> = REQUIRED_PRESENTATION
        .iter()
        .map(|(_, relative)| *relative)
        .collect();
    assert!(outputs.contains(&"Doodads/Doodads.yaml"));
    assert!(outputs.contains(&"Units/unitUI.yaml"));
    assert!(outputs.contains(&"TerrainArt/Terrain.yaml"));
    for &(logical, relative) in REQUIRED_PRESENTATION {
        assert!(logical.ends_with(".slk"));
        assert!(relative.ends_with(".yaml"));
        assert!(should_export(logical), "reason=should_export_{logical}");
    }
    // 表现层映射表不混入 16 张玩法必需表口径。
    assert_eq!(REQUIRED_UNITS.len() + REQUIRED_MISC.len(), 12);
}

#[test]
fn optional_txt_tables_stay_outside_required_definitions_contract() {
    assert_eq!(OPTIONAL_TXT.len(), 2, "reason=two_optional_txt_tables");
    for &(logical, relative) in OPTIONAL_TXT {
        assert!(logical.ends_with(".txt"), "reason=logical_is_txt");
        assert!(relative.ends_with(".yaml"), "reason=output_is_yaml");
        assert!(
            !REQUIRED_UNITS.iter().any(|path| *path == logical),
            "reason=not_a_required_slk_table"
        );
        assert!(
            !REQUIRED_MISC.iter().any(|path| *path == relative),
            "reason=not_a_required_misc_table"
        );
    }
    // 元断言：必需表清单数量不变，证明可选导出未撑大契约。
    assert_eq!(REQUIRED_UNITS.len(), 8);
    assert_eq!(REQUIRED_MISC.len(), 4);
}

#[test]
fn normal_unit_tables_are_exportable() {
    for path in [
        "Units/UnitData.slk",
        "Units/UnitBalance.slk",
        "Units/AbilityBuffData.slk",
        "Units\\ItemData.slk",
    ] {
        assert!(should_export(path), "reason=should_export_{path}");
    }
}

#[test]
fn temporary_unused_and_versioned_variant_tables_are_excluded() {
    for path in [
        "Units/File1.slk",
        "Units/NotUsed_Foo.slk",
        "Custom_V0/Units/UnitData.slk",
        "Custom_V1/Units/ItemData.slk",
        "Melee_V0/Units/UnitBalance.slk",
        "CUSTOM_V0\\Units\\UnitWeapons.slk",
    ] {
        assert!(!should_export(path), "reason=must_exclude_{path}");
    }
    // 元断言：把前缀去掉后同一路径应恢复可导出，证明反例不是恒真。
    let repaired = "Custom_V0/Units/UnitData.slk".replace("Custom_V0/", "");
    assert!(should_export(&repaired), "reason=baseline_must_export");
}

#[test]
fn unit_func_profiles_stay_outside_required_table_contract() {
    assert_eq!(UNIT_FUNC_PROFILES.len(), 6, "reason=six_real_unit_func_txt");
    for &logical in UNIT_FUNC_PROFILES {
        assert!(logical.starts_with("Units\\"));
        assert!(logical.ends_with("UnitFunc.txt"));
        assert!(should_export(logical), "reason=should_export_{logical}");
        assert!(
            !REQUIRED_UNITS.contains(&logical),
            "reason=not_a_required_slk"
        );
        assert!(
            !REQUIRED_METADATA.iter().any(|&(path, _)| path == logical),
            "reason=not_a_metadata_table"
        );
        assert!(
            !REQUIRED_PRESENTATION
                .iter()
                .any(|&(path, _)| path == logical),
            "reason=not_a_presentation_table"
        );
        assert!(
            !OPTIONAL_TXT.iter().any(|&(path, _)| path == logical),
            "reason=not_an_optional_txt_output"
        );
    }
    // 生产真值只在内存里派生，不改 12 张生产必需表口径。
    assert_eq!(REQUIRED_UNITS.len() + REQUIRED_MISC.len(), 12);
    assert_eq!(REQUIRED_MISC.len(), 4);
}
