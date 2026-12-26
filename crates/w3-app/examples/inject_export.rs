//! 针对本机导出地图目录的注入演示。
//!
//! 用法：
//!   cargo run -p w3-app --example inject_export -- <map-dir> [defs-dir]
//!
//! 路径在运行时提供，导出的 JSON 来自玩家本机的经典客户端，绝不提交。
//! 本示例从地图头部冻结 `tileSize` / `centerOffset`，注入地形与单位摆放，
//! 并推进若干帧验证链路可用。
//!
//! 可选的 `defs-dir` 是 SLK 导出表目录：优先读真实导出表
//! `Units/UnitData.yaml` / `UnitBalance.yaml` / `UnitWeapons.yaml` /
//! `UnitAbilities.yaml` / `AbilityData.yaml` / `ItemData.yaml` /
//! `UpgradeData.yaml`（按主键 join 合并），缺文件视为空定义集；也兼容旧版
//! `units.yaml` / `abilities.yaml` / `items.yaml` / `upgrades.yaml` 合成夹具。
//! 提供该目录时走 `inject_map_with_definitions`，把冻结定义与组合内容哈希
//! 注入对局；否则退化为仅地图注入。

use std::path::Path;

use w3_app::{
    Injection, create_match, inject_map, inject_map_with_definitions, load_export_definitions,
    load_unit_metadata,
};
use w3_content::{ParsedMap, load_map};

/// 按是否提供定义目录，选择「仅地图注入」或「地图 + SLK 定义注入」。
fn build_injection(map: &ParsedMap, defs_dir: Option<&String>) -> Result<Injection, String> {
    let Some(defs_dir) = defs_dir else {
        return inject_map(map).map_err(|error| format!("inject_map failed: {error}"));
    };
    let defs = load_export_definitions(Path::new(defs_dir))?;
    // 元数据合并层：可选加载字段 ID 映射，只作读取证明、不改冻结定义哈希。
    match load_unit_metadata(Path::new(defs_dir)) {
        Ok(Some(meta)) => println!(
            "metadata fields={} ureq={:?} requirement_tiers={}",
            meta.fields.len(),
            meta.field("ureq"),
            meta.requirement_fields().len()
        ),
        Ok(None) => println!("metadata absent"),
        Err(error) => return Err(format!("metadata load failed: {error}")),
    }
    inject_map_with_definitions(map, &defs)
        .map_err(|error| format!("inject_map_with_definitions failed: {error}"))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: inject_export <map-dir> [defs-dir]");
        std::process::exit(2);
    }

    let map = match load_map(Path::new(&args[1])) {
        Ok(map) => map,
        Err(error) => {
            eprintln!("load_map failed: {error}");
            std::process::exit(1);
        }
    };
    let injection = match build_injection(&map, args.get(2)) {
        Ok(injection) => injection,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let mut sim = create_match(&injection, 1);
    for _ in 0..10 {
        sim.step();
    }
    let origin = injection.world.origin();
    // 只输出聚合计数与哈希，绝不打印任何导出真值 / 具体条目。
    println!(
        "injected=1 cells={}x{} origin={},{} cell_size={} spawns={} definitions={} ability_catalog={} ability_levels={} ability_semantic_codes={} ability_behaviors={} content_hash={:#x} defs_hash={:#x} state_hash={:#x}",
        injection.world.width(),
        injection.world.height(),
        origin.0.raw(),
        origin.1.raw(),
        injection.world.cell_size().raw(),
        injection.spawn_commands.len(),
        injection.definitions.units().len()
            + injection.definitions.abilities().len()
            + injection.definitions.items().len()
            + injection.definitions.upgrades().len(),
        injection
            .definitions
            .ability_system()
            .abilities
            .entries()
            .len(),
        injection
            .definitions
            .abilities()
            .values()
            .map(|def| def.levels.len())
            .sum::<usize>(),
        injection
            .definitions
            .abilities()
            .values()
            .filter(|def| def.semantic_code != 0)
            .count(),
        injection.definitions.ability_behaviors().len(),
        injection.content_hash,
        injection.definitions.content_hash(),
        sim.compute_state_hash()
    );
}
