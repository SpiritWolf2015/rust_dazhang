//! `export/mod.rs` 单元测试：排除规则与 16 张必需表清单契约。

use super::{REQUIRED_MISC, REQUIRED_UNITS, should_export};

#[test]
fn required_table_contract_has_eight_units_and_eight_misc() {
    assert_eq!(REQUIRED_UNITS.len(), 8, "reason=eight_real_slk_tables");
    assert_eq!(REQUIRED_MISC.len(), 8, "reason=eight_structure_tables");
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
    assert!(REQUIRED_MISC.contains(&"Misc/DefIdAliases.yaml"));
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
