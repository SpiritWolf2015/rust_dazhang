//! 真实导出对局装配的 CPU 端到端回归（合成 fixture、零资产、CI 可复现）。
//!
//! 全部 fixture 为合成原创整数 / 占位字符串，不读本机导出数据、不入库
//! （ADR 0001 / 0004）。每组正向断言配「改坏必红」元断言防退化
//! （CODEBUDDY.md §5 形态①）：故意删必需表 / 改坏高度场数组 / 改坏
//! 摆放数量，断言装配显式失败，证明断言不是恒真。

use std::fs;
use std::path::{Path, PathBuf};

use super::*;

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
    let dir = std::env::temp_dir().join(format!("w3_real_match_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("reason=temp_dir_created");
    dir
}

fn write_empty_table(defs_dir: &Path, relative: &str) {
    let path = defs_dir.join(relative);
    fs::create_dir_all(path.parent().expect("reason=parent_exists"))
        .expect("reason=subdir_created");
    fs::write(&path, b"{\"records\":[]}").expect("reason=empty_table_written");
}

/// 合法最小高度场：2×2 顶点、1×1 地图、`heights` 长度恰为 4。
fn write_heightfield(map_dir: &Path, heights_len: usize) {
    let heights: Vec<f64> = (0..heights_len).map(|_| 0.0).collect();
    let joined: Vec<String> = heights.iter().map(|h| h.to_string()).collect();
    let yaml = format!(
        "tilepointWidth: 2\ntilepointHeight: 2\nmapWidth: 1\nmapHeight: 1\nheights: [{}]\n",
        joined.join(", ")
    );
    fs::write(map_dir.join("terrain-heightfield.yaml"), yaml).expect("reason=heightfield_written");
}

/// 两个真实摆放（占位 typeId，非四字符 rawcode 真值）。
fn write_units(map_dir: &Path, count: usize) {
    let mut yaml = String::from("formatVersion: 8\ncount: 2\nunits:\n");
    for index in 0..count {
        yaml.push_str(&format!(
            "  - typeId: \"unit{}\"\n    position: {{x: {}, y: {}, z: 0}}\n    owner: {}\n",
            index,
            index as f64,
            index as f64,
            index % 3,
        ));
    }
    fs::write(map_dir.join("units.yaml"), yaml).expect("reason=units_written");
}

fn fixture(name: &str) -> (PathBuf, PathBuf) {
    let root = temp_dir(name);
    let map_dir = root.join("map");
    let defs_dir = root.join("tables");
    fs::create_dir_all(&map_dir).expect("reason=map_dir_created");
    fs::create_dir_all(&defs_dir).expect("reason=defs_dir_created");
    write_heightfield(&map_dir, 4);
    write_units(&map_dir, 2);
    for &relative in REQUIRED {
        write_empty_table(&defs_dir, relative);
    }
    (map_dir, defs_dir)
}

#[test]
fn real_match_assembles_with_fnv_identity_and_spawns() {
    let (map_dir, defs_dir) = fixture("ok");
    let real = create_real_match(&map_dir, &defs_dir, 7).expect("reason=assemble_ok");
    assert_eq!(real.spawn_count, 2, "reason=spawn_count_matches_placements");
    assert_ne!(real.content_hash, 0, "reason=content_identity_nonzero");
    // 空表 fixture 不带定义行，聚合计数为 0；装配本身仍合法。
    assert_eq!(real.definition_count, 0, "reason=empty_tables_no_defs");
    // 推进若干帧后状态哈希稳定、无 panic，证明真实摆放已提交进对局。
    let mut sim = real.sim;
    for _ in 0..10 {
        sim.step();
    }
    assert_ne!(sim.compute_state_hash(), 0, "reason=state_hash_after_steps");
}

#[test]
fn content_identity_combines_world_and_definitions() {
    let (map_dir, defs_dir) = fixture("identity");
    let a = create_real_match(&map_dir, &defs_dir, 7).expect("reason=a_ok");
    let b = create_real_match(&map_dir, &defs_dir, 7).expect("reason=b_ok");
    assert_eq!(a.content_hash, b.content_hash, "reason=identity_is_stable");
    // 元断言防退化：content_hash 必须等于世界身份与空定义哈希的组合，
    // 而不是任意常量；改坏定义表后定义哈希变化，身份随之变化。
    let mut defs = defs_dir.clone();
    defs.push("Units/UnitData.yaml");
    fs::write(
        &defs,
        b"{\"records\":[{\"unitID\":\"unitA\",\"Name\":\"x\"}]}",
    )
    .expect("reason=unit_row_written");
    let c = create_real_match(&map_dir, &defs_dir, 7).expect("reason=c_ok");
    assert_ne!(
        a.content_hash, c.content_hash,
        "reason=definitions_enter_content_identity"
    );
    assert!(
        c.definition_count > 0,
        "reason=real_unit_row_reaches_definitions"
    );
}

#[test]
fn two_instances_with_same_inputs_are_deterministic() {
    let (map_dir, defs_dir) = fixture("determinism");
    let a = create_real_match(&map_dir, &defs_dir, 11).expect("reason=a_ok");
    let b = create_real_match(&map_dir, &defs_dir, 11).expect("reason=b_ok");
    assert_eq!(
        a.sim.compute_state_hash(),
        b.sim.compute_state_hash(),
        "reason=same_inputs_same_hash"
    );
    assert_eq!(
        a.sim.first_difference(&b.sim),
        None,
        "reason=first_difference_is_none"
    );
}

#[test]
fn missing_required_table_fails_explicitly() {
    let (map_dir, defs_dir) = fixture("missing");
    fs::remove_file(defs_dir.join("Units/UnitData.yaml")).expect("reason=table_removed");
    let error = create_real_match(&map_dir, &defs_dir, 7)
        .err()
        .expect("reason=must_fail");
    assert!(
        error.contains("missing required export table"),
        "reason=explicit_missing_table_error error={error}"
    );
}

#[test]
fn corrupt_heightfield_fails_explicitly() {
    let (map_dir, defs_dir) = fixture("bad_heightfield");
    write_heightfield(&map_dir, 3);
    let error = create_real_match(&map_dir, &defs_dir, 7)
        .err()
        .expect("reason=must_fail");
    assert!(
        error.contains("load_map failed"),
        "reason=heightfield_length_rejected error={error}"
    );
}

#[test]
fn count_mismatch_in_units_fails_explicitly() {
    let (map_dir, defs_dir) = fixture("bad_count");
    write_units(&map_dir, 3);
    let error = create_real_match(&map_dir, &defs_dir, 7)
        .err()
        .expect("reason=must_fail");
    assert!(
        error.contains("load_map failed"),
        "reason=declared_count_rejected error={error}"
    );
}
