//! `w3e.rs` 单元测试：维度、行主序索引、高度公式与缺陷态验红。

use crate::export::map::MapError;

use super::{Terrain, parse};

fn sample_w3e() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"W3E!");
    bytes.extend_from_slice(&11i32.to_le_bytes());
    bytes.push(b'L');
    bytes.extend_from_slice(&0i32.to_le_bytes()); // custom tilesets
    bytes.extend_from_slice(&1i32.to_le_bytes()); // ground count
    bytes.extend_from_slice(b"Ldrt");
    bytes.extend_from_slice(&1i32.to_le_bytes()); // cliff count
    bytes.extend_from_slice(b"CLIF");
    bytes.extend_from_slice(&3i32.to_le_bytes()); // width
    bytes.extend_from_slice(&3i32.to_le_bytes()); // height
    bytes.extend_from_slice(&(-256.0f32).to_le_bytes());
    bytes.extend_from_slice(&(-128.0f32).to_le_bytes());
    for index in 0..9u16 {
        // 每顶点 ground_raw 递增 4 → 最终高度恰好为 index。
        bytes.extend_from_slice(&(0x2000u16 + index * 4).to_le_bytes());
        bytes.extend_from_slice(&0x2000u16.to_le_bytes());
        bytes.push(0x40); // water 标志
        bytes.push(0x00); // detail
        bytes.push(0x02); // cliff=0, layer=2
    }
    bytes
}

fn valid() -> Terrain {
    parse(&sample_w3e()).expect("reason=sample_parses")
}

#[test]
fn dimensions_and_tilesets_are_parsed() {
    let terrain = valid();
    assert_eq!(terrain.format_version, 11);
    assert_eq!(terrain.main_tileset, "L");
    assert_eq!(terrain.main_tileset_name, "Lordaeron Summer");
    assert_eq!(terrain.ground_tilesets, vec!["Ldrt"]);
    assert_eq!(terrain.cliff_tilesets, vec!["CLIF"]);
    assert_eq!(terrain.tilepoint_width, 3);
    assert_eq!(terrain.tilepoint_height, 3);
    // tilepointWidth = mapWidth + 1
    assert_eq!(terrain.map_width, 2);
    assert_eq!(terrain.map_height, 2);
    assert_eq!(terrain.center_offset, (-256.0, -128.0));
    assert_eq!(terrain.tile_size, 128.0);
}

#[test]
fn row_major_index_and_height_formula_hold() {
    let terrain = valid();
    assert_eq!(terrain.heights.len(), 9, "reason=width_times_height");
    // index = iy * tilepointWidth + ix
    assert_eq!(terrain.heights[1 * terrain.tilepoint_width + 2], 5.0);
    assert_eq!(terrain.heights[0], 0.0);
    assert_eq!(terrain.heights[8], 8.0);
    for field in [
        &terrain.ground_textures,
        &terrain.ground_variations,
        &terrain.cliff_textures,
        &terrain.cliff_variations,
        &terrain.layer_heights,
        &terrain.flags_packed,
    ] {
        assert_eq!(field.len(), 9, "reason=parallel_array_length");
    }
    assert_eq!(terrain.water_heights.len(), 9);
    assert!(terrain.flags_packed.iter().all(|&flag| flag == 1));
    assert!(terrain.layer_heights.iter().all(|&layer| layer == 2));
}

#[test]
fn cliff_layer_shifts_height_by_512_quarters() {
    let mut bytes = sample_w3e();
    // 头部之后是 9 个 7 字节顶点；第一个顶点的 cliffAndLayer 是第 7 字节。
    let head = bytes.len() - 9 * 7;
    bytes[head + 6] = 0x03; // layer=3 → +512/4 = +128
    let terrain = parse(&bytes).expect("reason=modified_parses");
    assert_eq!(terrain.heights[0], 128.0, "reason=layer_2_to_3_adds_128");
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn bad_magic_is_rejected() {
    assert!(parse(&sample_w3e()).is_ok(), "reason=baseline_must_parse");
    let mut bytes = sample_w3e();
    bytes[0..4].copy_from_slice(b"NOPE");
    assert_eq!(
        parse(&bytes),
        Err(MapError::BadMagic {
            expected: "W3E!",
            found: "NOPE".into(),
        })
    );
}

#[test]
fn unsupported_version_is_rejected() {
    assert!(parse(&sample_w3e()).is_ok(), "reason=baseline_must_parse");
    let mut bytes = sample_w3e();
    bytes[4..8].copy_from_slice(&12i32.to_le_bytes());
    assert_eq!(
        parse(&bytes),
        Err(MapError::UnsupportedVersion {
            what: "w3e",
            found: 12,
        })
    );
}

#[test]
fn truncated_vertex_data_is_rejected() {
    assert!(parse(&sample_w3e()).is_ok(), "reason=baseline_must_parse");
    let bytes = sample_w3e();
    assert!(matches!(
        parse(&bytes[..bytes.len() - 3]),
        Err(MapError::Truncated(_))
    ));
}

#[test]
fn zero_or_negative_dimension_is_rejected() {
    assert!(parse(&sample_w3e()).is_ok(), "reason=baseline_must_parse");
    let mut bytes = sample_w3e();
    let width_at = 4 + 4 + 1 + 4 + 4 + 4 + 4 + 4;
    bytes[width_at..width_at + 4].copy_from_slice(&0i32.to_le_bytes());
    assert!(matches!(
        parse(&bytes),
        Err(MapError::InvalidDimension { .. })
    ));
}

#[test]
fn negative_tileset_count_is_rejected() {
    assert!(parse(&sample_w3e()).is_ok(), "reason=baseline_must_parse");
    let mut bytes = sample_w3e();
    let ground_count_at = 4 + 4 + 1 + 4;
    bytes[ground_count_at..ground_count_at + 4].copy_from_slice(&(-1i32).to_le_bytes());
    assert_eq!(
        parse(&bytes),
        Err(MapError::InvalidCount {
            what: "w3e ground tilesets",
            found: -1,
        })
    );
}
