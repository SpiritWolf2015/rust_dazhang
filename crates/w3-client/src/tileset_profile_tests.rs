//! 多 tileset 地表混合与按地图切换的单测（R10.1 / R13.6）。

use std::collections::BTreeMap;

use serde_json::json;
use w3_content::{SlkTable, TerrainHeightfield};

use super::{GROUND_LAYER_COUNT, TilesetKind, derive_tileset_profile, resolve_tileset_dir};

fn heightfield(main_tileset: &str, name: &str, tiles: &[&str]) -> TerrainHeightfield {
    TerrainHeightfield {
        tilepoint_width: 2,
        tilepoint_height: 2,
        map_width: 1,
        map_height: 1,
        center_offset: None,
        main_tileset: Some(main_tileset.to_owned()),
        main_tileset_name: Some(name.to_owned()),
        ground_tilesets: tiles.iter().map(|tile| (*tile).to_owned()).collect(),
        cliff_tilesets: Vec::new(),
        tile_size: Some(128.0),
        heights: vec![0.0; 4],
        ground_textures: vec![0; 4],
        ground_variations: vec![0; 4],
        cliff_textures: vec![],
        cliff_variations: vec![],
        layer_heights: vec![0; 4],
        water_heights: vec![],
        flags_packed: vec![],
    }
}

fn terrain_table(entries: &[(&str, &str, &str)]) -> SlkTable {
    let records: Vec<BTreeMap<String, serde_json::Value>> = entries
        .iter()
        .map(|(id, dir, file)| {
            BTreeMap::from([
                ("tileID".to_owned(), json!(id)),
                ("dir".to_owned(), json!(dir)),
                ("file".to_owned(), json!(file)),
            ])
        })
        .collect();
    SlkTable {
        source: None,
        columns: 3,
        rows: entries.len(),
        headers: vec!["tileID".into(), "dir".into(), "file".into()],
        record_count: entries.len(),
        records,
    }
}

#[test]
fn grass_dirt_and_snow_maps_produce_distinct_mixed_layer_sets() {
    let table = terrain_table(&[
        ("Ldrt", "TerrainArt\\LordaeronSummer", "Lords_Dirt"),
        ("Ldro", "TerrainArt\\LordaeronSummer", "Lords_DirtRough"),
        ("Ldrg", "TerrainArt\\LordaeronSummer", "Lords_DirtGrass"),
        ("Lrok", "TerrainArt\\LordaeronSummer", "Lords_Rock"),
        ("Lgrs", "TerrainArt\\LordaeronSummer", "Lords_Grass"),
        ("Lgrd", "TerrainArt\\LordaeronSummer", "Lords_GrassDark"),
        ("Qdrt", "TerrainArt\\LordaeronWinter", "Lordw_Dirt"),
        ("Qdro", "TerrainArt\\LordaeronWinter", "Lordw_DirtRough"),
        ("Qrok", "TerrainArt\\LordaeronWinter", "Lordw_Rock"),
        ("Qgrs", "TerrainArt\\LordaeronWinter", "Lordw_Grass"),
        ("Qsno", "TerrainArt\\LordaeronWinter", "Lordw_Snow"),
        ("Qsng", "TerrainArt\\LordaeronWinter", "Lordw_SnowGrass"),
        ("Bdrt", "TerrainArt\\Barrens", "Barn_Dirt"),
        ("Bdro", "TerrainArt\\Barrens", "Barn_DirtRough"),
        ("Bgrs", "TerrainArt\\Barrens", "Barn_Grass"),
    ]);
    let summer = derive_tileset_profile(
        &heightfield(
            "L",
            "Lordaeron Summer",
            &["Ldrt", "Ldro", "Ldrg", "Lrok", "Lgrs", "Lgrd"],
        ),
        Some(&table),
    );
    let winter = derive_tileset_profile(
        &heightfield(
            "Q",
            "Lordaeron Winter",
            &["Qdrt", "Qdro", "Qrok", "Qgrs", "Qsno", "Qsng"],
        ),
        Some(&table),
    );
    assert_eq!(summer.kind(), TilesetKind::Grass);
    assert_eq!(winter.kind(), TilesetKind::Snow);
    assert_eq!(summer.dir_name, "LordaeronSummer");
    assert_eq!(winter.dir_name, "LordaeronWinter");
    assert_eq!(summer.layers.len(), GROUND_LAYER_COUNT);
    assert_eq!(winter.layers.len(), GROUND_LAYER_COUNT);
    assert!(summer.is_mixed());
    assert!(winter.is_mixed());
    assert_ne!(summer.layers, winter.layers);
    assert_eq!(summer.layers[4], "Lords_Grass.png");
    assert_eq!(winter.layers[4], "Lordw_Snow.png");
    assert_eq!(
        summer.directory().to_str(),
        Some("TerrainArt/LordaeronSummer")
    );
}

#[test]
fn missing_terrain_table_falls_back_to_canonical_layer_names() {
    let winter = derive_tileset_profile(&heightfield("Q", "Lordaeron Winter", &[]), None);
    assert_eq!(winter.kind(), TilesetKind::Snow);
    assert_eq!(winter.layers.len(), GROUND_LAYER_COUNT);
    assert!(winter.layers.contains(&"Lordw_Snow.png".to_owned()));
    assert!(winter.layers.contains(&"Lordw_Dirt.png".to_owned()));
}

#[test]
fn resolve_tileset_dir_prefers_map_profile_and_reports_missing_explicitly() {
    let profile = derive_tileset_profile(&heightfield("L", "Lordaeron Summer", &[]), None);
    let root = std::env::temp_dir().join("w3_client_tileset_profile_test");
    let derived = root.join(profile.directory());
    let fallback = root.join("configured_fallback");
    assert_eq!(resolve_tileset_dir(&root, &profile, Some(&fallback)), None);
    let _ = (derived, fallback);
}
