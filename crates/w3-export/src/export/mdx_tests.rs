//! MDX 解析单测：合成样本按**真实 1.27a 布局**构造（GEOS 每条 geoset 以
//! `inclusiveSize` 开头、子块是 `[tag][元素个数][数据]`；MTLS 每条材质以
//! `inclusiveSize` 开头、`LAYS` 之后是 numLayers 与首层字段）。早期按「子块
//! u32 = 字节长度」构造的样本不反映真实格式，已按本机真实 Footman.mdx 校验
//! 后重写。每个正向断言配「改坏验红」元断言（CODEBUDDY.md §5 形态①）。

use super::*;
use crate::export::gltf::TexturePathIndex;

/// glTF 渲染单测共用的贴图索引：样本 MDX 贴图落盘真值大小写不变。
fn gltf_index() -> TexturePathIndex {
    TexturePathIndex::from([(
        "textures/roof.png".to_string(),
        "Textures/Roof.png".to_string(),
    )])
}

fn chunk(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(tag);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

/// GEOS 子块：`[tag][count][count*width 字节数据]`。
fn sub(tag: &[u8; 4], count: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(tag);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(data);
    out
}

/// 一条 geoset 记录：`[inclusiveSize][若干子块][4 字节填充]`。
fn geoset(subs: &[Vec<u8>]) -> Vec<u8> {
    let body: usize = subs.iter().map(Vec::len).sum();
    let inclusive = 4 + body + 4;
    let mut out = Vec::new();
    out.extend_from_slice(&(inclusive as u32).to_le_bytes());
    for one in subs {
        out.extend_from_slice(one);
    }
    out.extend_from_slice(&[0u8; 4]);
    out
}

fn seq_record(name: &str, start: i32, end: i32) -> Vec<u8> {
    let mut out = vec![0u8; 132];
    out[..name.len()].copy_from_slice(name.as_bytes());
    out[80..84].copy_from_slice(&start.to_le_bytes());
    out[84..88].copy_from_slice(&end.to_le_bytes());
    out
}

fn tex_record(path: &str) -> Vec<u8> {
    let mut out = vec![0u8; 268];
    out[12..12 + path.len()].copy_from_slice(path.as_bytes());
    out
}

/// 真实 replaceable 记录：path 为空，仅 `replaceableId` 有效。
fn replaceable_tex_record(id: u32) -> Vec<u8> {
    let mut out = vec![0u8; 268];
    out[0..4].copy_from_slice(&id.to_le_bytes());
    out
}

/// 真实 MTLS 材质记录：inclusiveSize=48，LAYS 后依次是 numLayers / layerSize /
/// filterMode / shadingFlags / textureId 与三个补齐字段。
fn material(filter_mode: u32, shading_flags: u32, texture_id: i32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&48u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(b"LAYS");
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&28u32.to_le_bytes());
    out.extend_from_slice(&filter_mode.to_le_bytes());
    out.extend_from_slice(&shading_flags.to_le_bytes());
    out.extend_from_slice(&texture_id.to_le_bytes());
    out.extend_from_slice(&(-1i32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&1.0f32.to_le_bytes());
    assert_eq!(out.len(), 48);
    out
}

fn f32_bytes(values: &[[f32; 3]]) -> Vec<u8> {
    let mut out = Vec::new();
    for value in values {
        for component in value {
            out.extend_from_slice(&component.to_le_bytes());
        }
    }
    out
}

fn uv_bytes(values: &[[f32; 2]]) -> Vec<u8> {
    let mut out = Vec::new();
    for value in values {
        for component in value {
            out.extend_from_slice(&component.to_le_bytes());
        }
    }
    out
}

fn u16_bytes(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn u32_bytes(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn triangle_geoset() -> Vec<u8> {
    geoset(&[
        sub(
            b"VRTX",
            3,
            &f32_bytes(&[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
        ),
        sub(b"NRMS", 3, &f32_bytes(&[[0.0, 1.0, 0.0]; 3])),
        sub(b"UVAS", 3, &uv_bytes(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]])),
        sub(b"PTYP", 1, &4u32.to_le_bytes()),
        sub(b"PCNT", 1, &3u32.to_le_bytes()),
        sub(b"PVTX", 3, &u16_bytes(&[0, 1, 2])),
        sub(b"GNDX", 3, &[0, 0, 0]),
        sub(b"MTGC", 1, &1u32.to_le_bytes()),
        sub(b"MATS", 3, &u32_bytes(&[0, 0, 0])),
    ])
}

fn model_chunk() -> Vec<u8> {
    let mut payload = vec![0u8; 372];
    payload[..7].copy_from_slice(b"Footman");
    chunk(b"MODL", &payload)
}

fn sample() -> Vec<u8> {
    let mut out = b"MDLX".to_vec();
    out.extend_from_slice(&chunk(b"VERS", &800u32.to_le_bytes()));
    out.extend_from_slice(&model_chunk());
    out.extend_from_slice(&chunk(b"SEQS", &seq_record("Stand", 0, 1000)));
    let mut mtls = material(1, 0, 0);
    mtls.extend_from_slice(&material(0, 16, 1));
    out.extend_from_slice(&chunk(b"MTLS", &mtls));
    let mut texs = tex_record("Textures/Foo.blp");
    texs.extend_from_slice(&tex_record("Textures/Bar.blp"));
    texs.extend_from_slice(&tex_record("Textures/Baz.tga"));
    out.extend_from_slice(&chunk(b"TEXS", &texs));
    out.extend_from_slice(&chunk(b"GEOS", &triangle_geoset()));
    out.extend_from_slice(&chunk(b"PIVT", &f32_bytes(&[[0.0, 0.0, 0.0]])));
    out
}

#[test]
fn additive_layer_keeps_static_alpha_and_replaceable_glow() {
    let mut mtls = material(3, 33, 0);
    mtls[44..48].copy_from_slice(&0.375_f32.to_le_bytes());
    let mut data = b"MDLX".to_vec();
    data.extend_from_slice(&chunk(b"MTLS", &mtls));
    data.extend_from_slice(&chunk(b"TEXS", &replaceable_tex_record(2)));
    let model = parse_mdx(&data).expect("valid additive material");
    assert_eq!(model.materials[0].alpha, 0.375);
    assert_eq!(
        model.materials[0].texture_path,
        "ReplaceableTextures/TeamGlow/TeamGlow00.png"
    );
}

#[test]
fn replaceable_texture_ids_resolve_to_default_paths() {
    let mut data = b"MDLX".to_vec();
    let mut texs = replaceable_tex_record(31);
    texs.extend_from_slice(&replaceable_tex_record(1));
    texs.extend_from_slice(&replaceable_tex_record(999));
    data.extend_from_slice(&chunk(b"TEXS", &texs));
    let model = parse_mdx(&data).expect("reason=replaceable_texs_must_parse");
    assert_eq!(
        model.textures[0],
        "ReplaceableTextures/LordaeronTree/LordaeronSnowTree.png"
    );
    assert_eq!(model.textures[1], "", "团队色由运行时按 owner 重染");
    assert_eq!(model.textures[2], "", "未知 id 不臆造");

    // 形态①：显式 path 优先，replaceableId 不得覆盖显式贴图。
    let mut explicit = replaceable_tex_record(31);
    let path = b"Textures/Explicit.blp";
    explicit[4..4 + path.len()].copy_from_slice(path);
    let mut explicit_data = b"MDLX".to_vec();
    explicit_data.extend_from_slice(&chunk(b"TEXS", &explicit));
    let explicit_model = parse_mdx(&explicit_data).unwrap();
    assert_eq!(explicit_model.textures[0], "Textures/Explicit.png");
}

#[test]
fn layered_team_color_material_keeps_diffuse_texture() {
    let mut data = b"MDLX".to_vec();
    let mut mtls = material(0, 0, 0);
    mtls.extend_from_slice(&material(2, 0, 1)[20..]);
    mtls[..4].copy_from_slice(&76u32.to_le_bytes());
    mtls[16..20].copy_from_slice(&2u32.to_le_bytes());
    data.extend_from_slice(&chunk(b"MTLS", &mtls));
    let texs = [replaceable_tex_record(1), tex_record("Textures/Roof.blp")].concat();
    data.extend_from_slice(&chunk(b"TEXS", &texs));
    let model = parse_mdx(&data).unwrap();
    assert_eq!(model.materials[0].texture_path, "Textures/Roof.png");
    let doc = super::super::gltf::render_gltf(&model, "sample.mdx", &gltf_index()).unwrap();
    let json = String::from_utf8(doc.json).unwrap();
    assert!(json.contains("\"wc3TeamColorUnderlay\":true"));
    assert!(json.contains("\"wc3FilterMode\":0"));
}

#[test]
fn stand_export_marks_only_hidden_geosets() {
    let mut data = b"MDLX".to_vec();
    let sequences = [
        seq_record("Birth", 0, 99),
        seq_record("Stand", 100, 199),
        seq_record("Stand Upgrade First", 200, 299),
    ]
    .concat();
    data.extend_from_slice(&chunk(b"SEQS", &sequences));
    data.extend_from_slice(&chunk(b"GEOS", &triangle_geoset().repeat(3)));
    let mut animations = Vec::new();
    for (geoset_id, keys) in [
        (0u32, &[(10u32, 1.0f32), (100, 0.0)][..]),
        (1, &[(10, 0.0), (200, 0.0)][..]),
    ] {
        animations.extend((44 + 8 * keys.len() as u32).to_le_bytes());
        animations.extend(1.0f32.to_le_bytes());
        animations.extend([0; 16]);
        animations.extend(geoset_id.to_le_bytes());
        animations.extend(b"KGAO");
        animations.extend(u32_bytes(&[keys.len() as u32, 0, u32::MAX]));
        for &(frame, alpha) in keys {
            animations.extend(frame.to_le_bytes());
            animations.extend(alpha.to_le_bytes());
        }
    }
    data.extend_from_slice(&chunk(b"GEOA", &animations));
    let model = parse_mdx(&data).unwrap();
    let doc = super::super::gltf::render_gltf(&model, "sample.mdx", &gltf_index()).unwrap();
    let json = String::from_utf8(doc.json).unwrap();
    assert_eq!(json.matches("\"wc3HiddenInStand\":true").count(), 1);
    assert!(json.contains("\"name\":\"geoset_0\",\"extras\":{\"wc3HiddenInStand\":true}"));
    assert!(json.contains("\"name\":\"geoset_2\""));
}

#[test]
fn valid_sample_parses_all_chunks() {
    let model = parse_mdx(&sample()).expect("reason=sample_must_parse");
    assert_eq!(model.name, "Footman");
    assert_eq!(model.sequences.len(), 1);
    assert_eq!(model.sequences[0].name, "Stand");
    assert_eq!(model.sequences[0].start, 0);
    assert_eq!(model.sequences[0].end, 1000);
    assert_eq!(model.textures.len(), 3);
    assert_eq!(model.textures[0], "Textures/Foo.png");
    assert_eq!(model.textures[2], "Textures/Baz.png");
    assert_eq!(model.materials.len(), 2);
    assert_eq!(model.materials[0].filter_mode, 1);
    assert_eq!(model.materials[1].shading_flags, 16);
    assert_eq!(model.materials[1].texture_path, "Textures/Bar.png");
    assert_eq!(model.geosets.len(), 1);
    let geoset = &model.geosets[0];
    assert_eq!(geoset.positions.len(), 3);
    assert_eq!(geoset.normals.len(), 3);
    assert_eq!(geoset.uvs.len(), 3);
    assert_eq!(geoset.indices, vec![0, 1, 2]);
    assert_eq!(geoset.vertex_groups.len(), 3);
    assert_eq!(model.pivots.len(), 1);
}

#[test]
fn bad_magic_is_rejected() {
    let mut broken = sample();
    broken[0] = b'0';
    assert!(
        parse_mdx(&broken).is_err(),
        "reason=defect_state_must_be_red"
    );
    assert!(parse_mdx(&sample()).is_ok(), "reason=baseline_must_pass");
}

#[test]
fn truncated_chunk_header_is_rejected() {
    let data = sample();
    assert!(parse_mdx(&data[..6]).is_err());
    assert!(parse_mdx(&data[..data.len() - 3]).is_err());
    assert!(parse_mdx(&data).is_ok(), "reason=baseline_must_pass");
}

#[test]
fn chunk_size_out_of_bounds_is_rejected() {
    let mut broken = sample();
    broken[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(parse_mdx(&broken).is_err());
}

#[test]
fn real_topology_geoset_walks_by_inclusive_size() {
    let mut geos = triangle_geoset();
    geos.extend_from_slice(&triangle_geoset());
    let mut rebuilt = b"MDLX".to_vec();
    for (tag, payload) in [
        (b"VERS", 800u32.to_le_bytes().to_vec()),
        (b"MODL", model_chunk()[8..].to_vec()),
        (b"SEQS", seq_record("Stand", 0, 1000)),
        (b"MTLS", material(0, 0, 0)),
        (b"TEXS", tex_record("Textures/Foo.blp")),
        (b"GEOS", geos),
        (b"PIVT", f32_bytes(&[[0.0, 0.0, 0.0]])),
    ] {
        rebuilt.extend_from_slice(&chunk(tag, &payload));
    }
    assert_eq!(parse_mdx(&rebuilt).unwrap().geosets.len(), 2);
    // 缺陷态：把第二个 geoset 的 inclusiveSize 改坏，必须显式失败。
    let first_len = triangle_geoset().len();
    let geos_offset = rebuilt.windows(4).position(|w| w == b"GEOS").unwrap() + 8;
    let mut corrupt = rebuilt.clone();
    corrupt[geos_offset + first_len..geos_offset + first_len + 4]
        .copy_from_slice(&3u32.to_le_bytes());
    assert!(parse_mdx(&corrupt).is_err());
}

#[test]
fn ptyp_gl_triangles_is_accepted_other_primitives_rejected() {
    assert!(parse_mdx(&sample()).is_ok(), "reason=ptyp_4_is_triangles");
    let mut broken = sample();
    let geos_offset = broken.windows(4).position(|w| w == b"GEOS").unwrap() + 8;
    let marker = broken[geos_offset..]
        .windows(4)
        .position(|w| w == b"PTYP")
        .unwrap();
    broken[geos_offset + marker + 8..geos_offset + marker + 12]
        .copy_from_slice(&5u32.to_le_bytes());
    assert!(parse_mdx(&broken).is_err(), "reason=ptyp_5_must_be_red");
}

#[test]
fn pvtx_count_mismatch_is_rejected() {
    let mut broken = sample();
    let geos_offset = broken.windows(4).position(|w| w == b"GEOS").unwrap() + 8;
    let marker = broken[geos_offset..]
        .windows(4)
        .position(|w| w == b"PCNT")
        .unwrap();
    broken[geos_offset + marker + 8..geos_offset + marker + 12]
        .copy_from_slice(&9u32.to_le_bytes());
    assert!(parse_mdx(&broken).is_err());
}

#[test]
fn pvtx_index_out_of_range_is_rejected() {
    let mut broken = sample();
    let geos_offset = broken.windows(4).position(|w| w == b"GEOS").unwrap() + 8;
    let marker = broken[geos_offset..]
        .windows(4)
        .position(|w| w == b"PVTX")
        .unwrap();
    broken[geos_offset + marker + 8..geos_offset + marker + 10]
        .copy_from_slice(&99u16.to_le_bytes());
    assert!(parse_mdx(&broken).is_err());
}

#[test]
fn nrms_length_mismatch_is_rejected() {
    let mut broken = sample();
    let geos_offset = broken.windows(4).position(|w| w == b"GEOS").unwrap() + 8;
    let marker = broken[geos_offset..]
        .windows(4)
        .position(|w| w == b"NRMS")
        .unwrap();
    broken[geos_offset + marker + 4..geos_offset + marker + 8].copy_from_slice(&2u32.to_le_bytes());
    assert!(parse_mdx(&broken).is_err());
    assert!(parse_mdx(&sample()).is_ok(), "reason=baseline_must_pass");
}

#[test]
fn unknown_top_level_chunks_are_skipped_by_size() {
    let mut data = sample();
    data.extend_from_slice(&chunk(b"CLID", &[0u8; 32]));
    let model = parse_mdx(&data).unwrap();
    assert_eq!(model.geosets.len(), 1);
}

#[test]
fn mtls_inclusive_size_layout_parses_multiple_materials() {
    let model = parse_mdx(&sample()).unwrap();
    assert_eq!(model.materials.len(), 2, "reason=two_48_byte_records");
    let mut broken = sample();
    let mtls = broken.windows(4).position(|w| w == b"MTLS").unwrap() + 8;
    broken[mtls + 48..mtls + 52].copy_from_slice(&3u32.to_le_bytes());
    assert!(parse_mdx(&broken).is_err());
}

#[test]
fn real_uvas_layer_count_then_uvbs_provides_uvs() {
    // 真实 1.27a（LordaeronTree0.mdx）：UVAS 是层数标记（无 payload），
    // 紧随的 UVBS 才是 UV 数据；吞掉 UVBS 会让 UV 全 0、树冠被 discard。
    let geos = geoset(&[
        sub(b"VRTX", 3, &f32_bytes(&[[0.0, 0.0, 0.0]; 3])),
        sub(b"NRMS", 3, &f32_bytes(&[[0.0, 1.0, 0.0]; 3])),
        sub(b"MTGC", 1, &1u32.to_le_bytes()),
        sub(b"MATS", 1, &u32_bytes(&[0])),
        // MATS 是矩阵索引表；真正的材质编号在它的负载之后，随后是
        // selectionGroup、selectionFlags、范围（28 字节）与序列范围计数。
        u32_bytes(&[2, 0, 0]),
        vec![0u8; 32],
        sub(b"UVAS", 1, &[]),
        sub(
            b"UVBS",
            3,
            &uv_bytes(&[[0.25, 0.75], [0.5, 0.5], [0.75, 0.25]]),
        ),
        sub(b"PTYP", 1, &4u32.to_le_bytes()),
        sub(b"PCNT", 1, &3u32.to_le_bytes()),
        sub(b"PVTX", 3, &u16_bytes(&[0, 1, 2])),
    ]);
    let mut rebuilt = b"MDLX".to_vec();
    rebuilt.extend_from_slice(&chunk(b"GEOS", &geos));
    let model = parse_mdx(&rebuilt).expect("reason=real_uv_layout_must_parse");
    assert_eq!(
        model.geosets[0].material_index, 2,
        "reason=material_follows_matrix_indices"
    );
    assert_eq!(model.geosets[0].uvs.len(), 3);
    assert_eq!(model.geosets[0].uvs[0], [0.25, 0.75]);
    assert_eq!(model.geosets[0].uvs[2], [0.75, 0.25]);
    // 形态①：把层数标记误当 UV 数据时应得到错误结果（不再本测试内改代码，
    // 用独立断言锁定「UV 不全 0」这一防退化条件）。
    assert!(model.geosets[0].uvs.iter().any(|uv| uv[0] > 0.0));
}

#[test]
fn uvas_is_preferred_over_uvbs() {
    let geos = geoset(&[
        sub(b"VRTX", 3, &f32_bytes(&[[0.0, 0.0, 0.0]; 3])),
        sub(b"NRMS", 3, &f32_bytes(&[[0.0, 1.0, 0.0]; 3])),
        sub(b"UVBS", 3, &uv_bytes(&[[0.5, 0.5]; 3])),
        sub(b"UVAS", 3, &uv_bytes(&[[0.25, 0.75]; 3])),
        sub(b"PTYP", 1, &4u32.to_le_bytes()),
        sub(b"PCNT", 1, &3u32.to_le_bytes()),
        sub(b"PVTX", 3, &u16_bytes(&[0, 1, 2])),
    ]);
    let mut rebuilt = b"MDLX".to_vec();
    rebuilt.extend_from_slice(&chunk(b"GEOS", &geos));
    let model = parse_mdx(&rebuilt).unwrap();
    assert_eq!(model.geosets[0].uvs[0], [0.25, 0.75]);
}

#[test]
fn missing_normals_and_uvs_are_padded_not_misaligned() {
    let geos = geoset(&[
        sub(b"VRTX", 3, &f32_bytes(&[[0.0, 0.0, 0.0]; 3])),
        sub(b"PTYP", 1, &4u32.to_le_bytes()),
        sub(b"PCNT", 1, &3u32.to_le_bytes()),
        sub(b"PVTX", 3, &u16_bytes(&[0, 1, 2])),
    ]);
    let mut rebuilt = b"MDLX".to_vec();
    rebuilt.extend_from_slice(&chunk(b"GEOS", &geos));
    let model = parse_mdx(&rebuilt).unwrap();
    assert_eq!(model.geosets[0].normals.len(), 3);
    assert_eq!(model.geosets[0].uvs.len(), 3);
    assert_eq!(model.geosets[0].vertex_groups.len(), 3);
}

#[test]
fn node_ids_follow_variable_records_and_use_original_pivots() {
    let generic = |name: u8, id: i32, parent: i32, animated: bool| {
        let extra = if animated { 32 } else { 0 };
        let mut bytes = vec![0; 96 + extra];
        bytes[..4].copy_from_slice(&((96 + extra) as u32).to_le_bytes());
        bytes[4] = name;
        bytes[84..88].copy_from_slice(&id.to_le_bytes());
        bytes[88..92].copy_from_slice(&parent.to_le_bytes());
        if animated {
            bytes[96..100].copy_from_slice(b"KGTR");
            bytes[100..104].copy_from_slice(&1u32.to_le_bytes());
            bytes[108..112].copy_from_slice(&(-1i32).to_le_bytes());
        }
        bytes
    };
    let mut bones = Vec::new();
    for (name, id, animated, geoset) in [(b'A', 5, true, 7i32), (b'B', 0, false, -1)] {
        bones.extend(generic(name, id, -1, animated));
        bones.extend(geoset.to_le_bytes());
        bones.extend((-1i32).to_le_bytes());
    }
    let mut attachments = Vec::new();
    for (id, attachment_id, animated) in [(2, 17i32, true), (7, 18, false)] {
        let node = generic(b'C', id, 5, animated);
        attachments.extend(((268 + node.len()) as u32).to_le_bytes());
        attachments.extend(node);
        attachments.extend([0; 260]);
        attachments.extend(attachment_id.to_le_bytes());
    }
    let pivots = [
        [0.0; 3],
        [1.0; 3],
        [2.0; 3],
        [3.0; 3],
        [4.0; 3],
        [5.0, 6.0, 7.0],
    ];
    let mut source = sample();
    source.truncate(source.len() - 20);
    source.extend(chunk(b"PIVT", &f32_bytes(&pivots)));
    source.extend(chunk(b"BONE", &bones));
    source.extend(chunk(b"ATCH", &attachments));
    let model = parse_mdx(&source).unwrap();
    assert_eq!(
        model
            .bones
            .iter()
            .map(|n| (n.object_id, n.geoset_id))
            .collect::<Vec<_>>(),
        [(5, 7), (0, -1)]
    );
    assert_eq!(
        model
            .attachments
            .iter()
            .map(|n| (n.object_id, n.parent_id, n.attachment_id))
            .collect::<Vec<_>>(),
        [(2, 5, 17), (7, 5, 18)]
    );
    assert_eq!(model.pivots[5], [5.0, 6.0, 7.0]);
    assert!(model.pivots.get(7).is_none());
    let mut invalid = b"MDLX".to_vec();
    invalid.extend(chunk(b"BONE", &bones[..bones.len() - 1]));
    assert!(parse_mdx(&invalid).is_err());
}
