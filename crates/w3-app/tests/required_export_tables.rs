//! 块三十八 ①「必需导出表缺失即显式报错」CPU 回归。
//!
//! 上轮盘点确认：`load_export_definitions` 的 `optional()` 缺表静默返回
//! `None`、走 `synthetic_*` 合成默认，真实运行时本机导出目录又没有
//! `Misc/` 子目录 —— 等于「导出数据不全还假装能玩」。本块把 8 张真实
//! SLK 表（`Units/*.yaml`）与 8 张自造补充表（`Misc/*.yaml`）列为必需，
//! 缺失 / 解析失败 MUST 显式报错并列出相对路径；4 张旧合成表保持可选。
//!
//! 只改加载层：零新增内核权威态、零 `hash()` / 快照 / 命令面 / proto
//! 变化、三版本号仍 17、golden hash 不变。测试用临时目录写最小空表，
//! 不读任何真实导出数据、不入库（ADR 0001 / 0004）。

use std::fs;
use std::path::{Path, PathBuf};

/// 16 张必需导出表（相对路径，与 `load_export_definitions` 一致）。
const REQUIRED: &[&str] = &[
    "Units/UnitData.yaml",
    "Units/UnitBalance.yaml",
    "Units/UnitWeapons.yaml",
    "Units/UnitAbilities.yaml",
    "Units/AbilityData.yaml",
    "Units/ItemData.yaml",
    "Units/UpgradeData.yaml",
    "Units/AbilityBuffData.yaml",
    "Misc/MechanismValues.yaml",
    "Misc/UnitRoles.yaml",
    "Misc/ShopShelves.yaml",
    "Misc/CampScripts.yaml",
    "Misc/DropTables.yaml",
    "Misc/NeutralCategories.yaml",
    "Misc/UnitCombatTypes.yaml",
    "Misc/DefIdAliases.yaml",
];

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("w3_b38_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("reason=temp_dir_created");
    dir
}

fn write_empty_table(dir: &Path, relative: &str) {
    let path = dir.join(relative);
    fs::create_dir_all(path.parent().expect("reason=parent_exists"))
        .expect("reason=subdir_created");
    fs::write(&path, b"{\"records\":[]}").expect("reason=empty_table_written");
}

fn write_all_except(dir: &Path, skip: Option<&str>) {
    for &relative in REQUIRED {
        if Some(relative) != skip {
            write_empty_table(dir, relative);
        }
    }
}

// ---------------------------------------------------------------------------
// 缺失必需表：显式报错、列出具体相对路径
// ---------------------------------------------------------------------------

#[test]
fn empty_dir_reports_first_missing_required_table() {
    let dir = temp_dir("empty");
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("missing required export table"),
        "reason=explicit_error: {error}"
    );
    assert!(
        error.contains("Units/UnitData.yaml"),
        "reason=path_is_listed: {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_one_misc_table_is_reported_with_its_path() {
    let dir = temp_dir("missing_misc");
    write_all_except(&dir, Some("Misc/ShopShelves.yaml"));
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("Misc/ShopShelves.yaml"),
        "reason=misc_path_is_listed: {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn missing_one_slk_table_is_reported_with_its_path() {
    let dir = temp_dir("missing_slk");
    write_all_except(&dir, Some("Units/ItemData.yaml"));
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("Units/ItemData.yaml"),
        "reason=slk_path_is_listed: {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn malformed_required_table_is_reported() {
    let dir = temp_dir("malformed");
    write_all_except(&dir, None);
    fs::write(dir.join("Units/ItemData.yaml"), b"not-json").expect("reason=bad_table_written");
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("load_table failed"),
        "reason=parse_failure_reported: {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 齐全：加载成功；旧合成表仍可选（不强制）
// ---------------------------------------------------------------------------

#[test]
fn all_required_tables_present_loads_ok() {
    let dir = temp_dir("complete");
    write_all_except(&dir, None);
    let defs = w3_app::load_export_definitions(&dir).expect("reason=complete_load_ok");
    assert_ne!(defs.content_hash(), 0, "reason=content_hash_nonzero");
    // 空表 → 无单位 / 技能 / 物品，证明没有偷偷塞合成默认。
    assert!(defs.units.is_empty(), "reason=no_synthetic_units_injected");
    assert!(defs.abilities.is_empty(), "reason=no_synthetic_abilities");
    assert!(defs.items.is_empty(), "reason=no_synthetic_items");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn legacy_synthetic_tables_remain_optional() {
    // 齐全的 16 张必需表 + 无 units.yaml 等旧合成表，仍应成功。
    let dir = temp_dir("legacy_optional");
    write_all_except(&dir, None);
    assert!(!dir.join("units.yaml").exists(), "reason=legacy_absent");
    w3_app::load_export_definitions(&dir).expect("reason=legacy_tables_are_optional");
    let _ = fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// ② 端到端：无 Misc 货架表时 SLK 真值仍进内核（形态①元断言防恒真）
// ---------------------------------------------------------------------------

#[test]
fn slk_item_effect_reaches_core_without_misc_shelves() {
    use w3_app::inject::{definition_id, freeze_definitions};

    let dir = temp_dir("slk_truth");
    write_all_except(&dir, Some("Misc/ShopShelves.yaml"));
    // 补回必需表但让货架为空（不提供任何 Misc 效果数值）。
    write_empty_table(&dir, "Misc/ShopShelves.yaml");
    fs::write(
        dir.join("Units/ItemData.yaml"),
        br#"{"records":[{"itemID":"ITEMA","abilList":"SKILLA"}]}"#,
    )
    .expect("reason=item_data_written");
    // 真实导出 AbilityData 主键列是 `alias`（4 字符 rawcode），不是合成
    // fixture 的 `abilityID`；`real_or_legacy` 按该列过滤行。
    fs::write(
        dir.join("Units/AbilityData.yaml"),
        br#"{"records":[{"alias":"SKILLA","DataA1":42}]}"#,
    )
    .expect("reason=ability_data_written");

    let defs = w3_app::load_export_definitions(&dir).expect("reason=load_ok");
    // 元断言：货架表为空，确认真值不是从 Misc 表来的。
    assert!(
        defs.shop_shelves.is_empty(),
        "reason=meta_no_misc_shelf_rows"
    );
    let core = freeze_definitions(&defs).expect("reason=freeze_ok");
    let effect = core
        .item_shop()
        .item_effect(definition_id("ITEMA"))
        .expect("reason=slk_truth_in_core");
    assert_eq!(effect.amount, 42, "reason=ability_data_column_is_truth");
    let _ = fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// B2：缺表显式失败与旧 .json 文件不回退（tasks.md 3.4 / 3.5）
// ---------------------------------------------------------------------------

#[test]
fn missing_unit_data_reports_exact_path() {
    let dir = temp_dir("missing_unitdata");
    write_all_except(&dir, Some("Units/UnitData.yaml"));
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("missing required export table: Units/UnitData.yaml"),
        "reason=exact_path: {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn legacy_json_files_are_not_a_fallback() {
    let dir = temp_dir("legacy_json");
    // 只放旧 .json 文件名，不放任何 .yaml；读取器 MUST NOT 回退读 JSON。
    for &relative in REQUIRED {
        let legacy = relative.replace(".yaml", ".json");
        write_empty_table(&dir, &legacy);
    }
    assert!(
        !dir.join("Units/UnitData.yaml").exists(),
        "reason=no_yaml_present"
    );
    let error = w3_app::load_export_definitions(&dir).expect_err("reason=must_fail");
    assert!(
        error.contains("missing required export table: Units/UnitData.yaml"),
        "reason=no_json_fallback: {error}"
    );
    assert!(!error.contains("loaded"), "reason=no_success_log: {error}");
    let _ = fs::remove_dir_all(&dir);
}
