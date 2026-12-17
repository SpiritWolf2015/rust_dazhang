//! `gltf.rs` 单元测试：JSON 结构、小端 `.bin`、原生坐标与缺陷态验红。
//!
//! 「改坏验红」既断言畸形输入返回 `BadAsset`，也断言正确态与缺陷态的输出
//! （JSON / bin）确实不同，避免只写自洽的全绿断言。

use crate::export::ExportError;
use crate::export::mdx::{MdxAttachment, MdxBone, MdxGeoset, MdxMaterial, MdxModel, MdxSequence};

use super::*;

/// 归档内逻辑路径（3 个目录段 → 4 个 `..`）。
const NAME: &str = "Units/Human/Footman/Footman.mdx";

/// 既有渲染单测共用的贴图索引：样本模型的贴图落盘真值大小写不变。
fn sample_index() -> TexturePathIndex {
    TexturePathIndex::from([(
        "textures/footman.png".to_string(),
        "Textures/Footman.png".to_string(),
    )])
}

/// 一个可直接渲染的小模型：1 三角形、1 材质、1 bone、1 attachment、2 pivots。
fn sample_model() -> MdxModel {
    MdxModel {
        name: "Footman".into(),
        sequences: vec![MdxSequence {
            name: "Stand".into(),
            start: 0,
            end: 100,
            non_looping: true,
            move_speed: 270.0,
        }],
        geosets: vec![MdxGeoset {
            // 第二个顶点刻意带 y/z，便于识别误换轴。
            positions: vec![[0.0, 0.0, 0.0], [1.0, 2.0, 3.0], [0.0, 0.0, 1.0]],
            normals: vec![[0.0, 1.0, 0.0]; 3],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            indices: vec![0, 1, 2],
            material_index: 0,
            vertex_groups: vec![0, 0, 0],
        }],
        bones: vec![MdxBone {
            name: "Bone_Root".into(),
            object_id: 0,
            parent_id: -1,
            flags: 0,
            geoset_id: 0,
            geoset_anim_id: -1,
        }],
        attachments: vec![MdxAttachment {
            name: "OriginRef".into(),
            object_id: 7,
            parent_id: 0,
            attachment_id: 3,
        }],
        textures: vec!["Textures/Footman.png".into()],
        materials: vec![MdxMaterial {
            filter_mode: 1,
            alpha: 1.0,
            shading_flags: 16,
            texture_id: 0,
            texture_path: "Textures/Footman.png".into(),
            team_color_underlay: false,
        }],
        hidden_in_stand: Vec::new(),
        pivots: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
    }
}

fn json_string(doc: &GltfDoc) -> String {
    String::from_utf8(doc.json.clone()).expect("reason=utf8_json")
}

/// 抽取 JSON 里所有 `"<key>":<非负整数>` 的值（本模块数字均为非负）。
fn extract_ints(json: &str, key: &str) -> Vec<i64> {
    let needle = format!("\"{key}\":");
    let mut out = Vec::new();
    let mut start = 0usize;
    while let Some(pos) = json[start..].find(&needle) {
        let at = start + pos + needle.len();
        let digits: String = json[at..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits.is_empty() {
            if let Ok(v) = digits.parse::<i64>() {
                out.push(v);
            }
            start = at + digits.len();
        } else {
            start = at + 1;
        }
    }
    out
}

/// 校验 JSON 括号平衡、字符串闭合（忽略字符串内转义字符）。
fn assert_balanced(json: &str) {
    let mut stack: Vec<char> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for ch in json.chars() {
        if in_string {
            if escaped {
                escaped = false;
                continue;
            }
            match ch {
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' | '[' => stack.push(ch),
            '}' => assert_eq!(stack.pop(), Some('{'), "reason=brace_mismatch"),
            ']' => assert_eq!(stack.pop(), Some('['), "reason=bracket_mismatch"),
            _ => {}
        }
    }
    assert!(!in_string, "reason=unterminated_string");
    assert!(stack.is_empty(), "reason=unbalanced_delimiters");
}

fn f32_at(bin: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([
        bin[offset],
        bin[offset + 1],
        bin[offset + 2],
        bin[offset + 3],
    ])
}

fn u32_at(bin: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bin[offset],
        bin[offset + 1],
        bin[offset + 2],
        bin[offset + 3],
    ])
}

#[test]
fn renders_expected_gltf_structure() {
    let doc = render_gltf(&sample_model(), NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    assert!(json.starts_with('{'), "reason=object_root");
    assert!(json.ends_with("}\n"), "reason=lf_trailing_newline");
    assert!(!json.contains('\r'), "reason=no_cr");
    assert_balanced(&json);
    assert!(
        !json.contains("NaN") && !json.contains("Infinity"),
        "reason=finite_numbers"
    );
    assert!(json.contains("\"version\":\"2.0\""), "reason=asset_version");
    assert!(json.contains("\"uri\":\"Footman.bin\""), "reason=bin_uri");
    assert!(json.contains("\"mode\":4"), "reason=triangle_mode");
    assert!(json.contains("\"POSITION\":0"), "reason=position_attr");
    assert!(json.contains("\"NORMAL\":1"), "reason=normal_attr");
    assert!(json.contains("\"TEXCOORD_0\":2"), "reason=uv_attr");
    assert!(json.contains("\"wc3FilterMode\":1"), "reason=filter_mode");
    assert!(json.contains("\"alphaMode\":\"MASK\""), "reason=mask");
    assert!(json.contains("\"alphaCutoff\":0.5"), "reason=alpha_cutoff");
    assert!(json.contains("\"doubleSided\":true"), "reason=double_sided");
    // 3 个目录段 → 4 个 ..。
    assert!(
        json.contains("\"../../../../textures/Textures/Footman.png\""),
        "reason=image_relative_uri"
    );
    assert!(
        !json.contains("\"animations\""),
        "reason=no_empty_animations"
    );
    assert!(json.contains("\"w3ModelBasis\":\"mdx-z-up-v1\""));
    assert!(
        json.contains("\"scale\":[0.01,0.01,0.01]"),
        "reason=root_scale"
    );
    assert!(json.contains("\"scene\":0"), "reason=default_scene");
    // buffers[0].byteLength == bin 实际长度。
    let lengths = extract_ints(&json, "byteLength");
    assert_eq!(lengths.first().copied(), Some(doc.bin.len() as i64));
}

#[test]
fn json_numbers_are_vertex_counts_and_accessors_are_present() {
    let doc = render_gltf(&sample_model(), NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    // 4 个 accessor，每个引用一个 bufferView。
    assert_eq!(
        json.matches("\"bufferView\":").count(),
        4,
        "reason=4_accessors"
    );
    assert_eq!(
        json.matches("\"buffer\":0").count(),
        4,
        "reason=4_buffer_views"
    );
    // POSITION / NORMAL 为 VEC3，UV 为 VEC2，indices 为 SCALAR。
    assert_eq!(json.matches("\"type\":\"VEC3\"").count(), 2, "reason=vec3");
    assert!(json.contains("\"type\":\"VEC2\""), "reason=vec2");
    assert!(json.contains("\"type\":\"SCALAR\""), "reason=scalar");
    assert!(json.contains("\"componentType\":5126"), "reason=float");
    assert!(
        json.contains("\"componentType\":5125"),
        "reason=u32_indices"
    );
}

#[test]
fn buffer_views_are_four_byte_aligned_and_bounded() {
    let doc = render_gltf(&sample_model(), NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    for offset in extract_ints(&json, "byteOffset") {
        assert_eq!(offset % 4, 0, "reason=aligned_offset:{offset}");
    }
    for length in extract_ints(&json, "byteLength") {
        assert!(
            length <= doc.bin.len() as i64,
            "reason=bounded_length:{length}"
        );
        assert_eq!(length % 4, 0, "reason=aligned_length:{length}");
    }
}

#[test]
fn bin_is_little_endian_and_coordinates_stay_native() {
    let doc = render_gltf(&sample_model(), NAME, &sample_index()).expect("reason=render_ok");
    // 3 顶点 * (12 POS + 12 NORMAL + 8 UV) + 3 * 4 indices = 108 字节。
    assert_eq!(doc.bin.len(), 108, "reason=bin_length");
    // 第二个顶点保持原始 [1,2,3]，偏移 12。
    assert!((f32_at(&doc.bin, 12) - 1.0).abs() < 1e-6);
    assert!((f32_at(&doc.bin, 16) - 2.0).abs() < 1e-6);
    assert!((f32_at(&doc.bin, 20) - 3.0).abs() < 1e-6);
    // NORMAL 段起点 36：首个法线保持 [0,1,0]。
    assert!((f32_at(&doc.bin, 36) - 0.0).abs() < 1e-6);
    assert!((f32_at(&doc.bin, 40) - 1.0).abs() < 1e-6);
    assert!((f32_at(&doc.bin, 44) - 0.0).abs() < 1e-6);
    // indices 段起点 96：3 个 u32。
    assert_eq!(u32_at(&doc.bin, 96), 0);
    assert_eq!(u32_at(&doc.bin, 100), 1);
    assert_eq!(u32_at(&doc.bin, 104), 2);
}

#[test]
fn json_escape_helper_handles_special_characters() {
    let mut out = String::new();
    escape_into(&mut out, "a\"b\\c\n\t\u{01}");
    assert_eq!(out, "a\\\"b\\\\c\\n\\t\\u0001");
}

#[test]
fn special_characters_in_names_are_escaped() {
    let mut model = sample_model();
    model.name = "a\"b".into();
    model.sequences[0].name = "seq\\name\n".into();
    model.bones[0].name = "bone\n\tname".into();
    let doc = render_gltf(&model, NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    assert_balanced(&json);
    assert!(json.contains("\\n"), "reason=escaped_newline");
    assert!(json.contains("\\t"), "reason=escaped_tab");
    assert!(!json.contains("\n\t"), "reason=no_raw_control_pair");
}

#[test]
fn backslashes_in_logical_name_are_normalized() {
    let doc = render_gltf(
        &sample_model(),
        r"Units\Human\Footman\Footman.mdx",
        &sample_index(),
    )
    .expect("reason=render_ok");
    let json = json_string(&doc);
    assert!(json.contains("\"uri\":\"Footman.bin\""), "reason=stem");
    assert!(
        json.contains("\"../../../../textures/Textures/Footman.png\""),
        "reason=normalized_ups"
    );
}

#[test]
fn ab_non_finite_values_rejected() {
    let good = sample_model();
    assert!(
        render_gltf(&good, NAME, &sample_index()).is_ok(),
        "正确模型必须渲染成功"
    );

    let mut nan = good.clone();
    nan.geosets[0].positions[0][0] = f32::NAN;
    assert!(
        matches!(
            render_gltf(&nan, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "非有限顶点必须被拒绝"
    );

    let mut inf = good.clone();
    inf.geosets[0].uvs[0][0] = f32::INFINITY;
    assert!(
        matches!(
            render_gltf(&inf, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "非有限 UV 必须被拒绝"
    );

    let mut bad_pivot = good.clone();
    bad_pivot.pivots[0][0] = f32::NAN;
    assert!(
        matches!(
            render_gltf(&bad_pivot, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "非有限枢轴点必须被拒绝"
    );
}

#[test]
fn ab_parallel_length_mismatch_rejected() {
    let mut bad = sample_model();
    bad.geosets[0].normals.pop();
    assert!(
        matches!(
            render_gltf(&bad, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "法线长度不齐必须被拒绝"
    );
    let mut bad2 = sample_model();
    bad2.geosets[0].uvs.pop();
    assert!(
        matches!(
            render_gltf(&bad2, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "UV 长度不齐必须被拒绝"
    );
}

#[test]
fn ab_index_out_of_range_rejected() {
    let mut bad = sample_model();
    bad.geosets[0].indices = vec![0, 1, 99];
    assert!(
        matches!(
            render_gltf(&bad, NAME, &sample_index()),
            Err(ExportError::BadAsset { .. })
        ),
        "索引越界必须被拒绝"
    );
}

#[test]
fn ab_defect_state_output_differs_from_correct_state() {
    let good = sample_model();
    let good_doc = render_gltf(&good, NAME, &sample_index()).expect("reason=good_render");
    let good_json = json_string(&good_doc);

    // 缺陷态 1：filterMode 0（非 MASK）→ JSON 必须不同。
    let mut no_mask = good.clone();
    no_mask.materials[0].filter_mode = 0;
    let no_mask_doc = render_gltf(&no_mask, NAME, &sample_index()).expect("reason=no_mask_render");
    let no_mask_json = json_string(&no_mask_doc);
    assert_ne!(good_json, no_mask_json, "filterMode 改变后 JSON 必须不同");
    assert!(good_json.contains("\"alphaMode\":\"MASK\""));
    assert!(!no_mask_json.contains("\"alphaMode\":\"MASK\""));

    // 缺陷态 2：翻转一个顶点坐标 → bin 必须不同。
    let mut moved = good.clone();
    moved.geosets[0].positions[1][0] += 1.0;
    let moved_doc = render_gltf(&moved, NAME, &sample_index()).expect("reason=moved_render");
    assert_ne!(good_doc.bin, moved_doc.bin, "顶点改变后 bin 必须不同");
}

#[test]
fn material_index_out_of_range_is_not_referenced() {
    let mut model = sample_model();
    model.geosets[0].material_index = 99;
    let doc = render_gltf(&model, NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    assert_balanced(&json);
    // 越界材质索引不写出 material 引用，glTF 仍合法。
    assert!(
        !json.contains("\"material\":99"),
        "reason=no_bad_material_ref"
    );
}

#[test]
fn out_of_range_geoset_material_is_clamped_to_default() {
    // 真实 LordaeronTree0.mdx：2 个 geoset、1 个材质，geoset[0].MATS=1。
    // 不 clamp 时该 geoset 无 material → 无贴图 → 白色树冠片。
    let mut model = sample_model();
    let mut second = model.geosets[0].clone();
    second.material_index = 1;
    model.geosets.push(second);
    let doc = render_gltf(&model, NAME, &sample_index()).expect("reason=render_ok");
    let materials = extract_ints(&json_string(&doc), "material");
    assert_eq!(materials.len(), 2, "两个 geoset 都必须有材质");
    assert!(
        materials.iter().all(|&m| m == 0),
        "越界索引必须归到默认材质 0"
    );
    // 形态①：材质数确实只有 1，断言不是靠多造材质蒙混过关。
    assert_eq!(model.materials.len(), 1);
}

#[test]
fn model_without_material_or_texture_still_valid() {
    let mut model = sample_model();
    model.materials.clear();
    model.textures.clear();
    let doc = render_gltf(&model, NAME, &sample_index()).expect("reason=render_ok");
    let json = json_string(&doc);
    assert_balanced(&json);
    assert!(json.contains("\"images\":[]"), "reason=no_images");
    assert!(json.contains("\"materials\":[]"), "reason=no_materials");
    assert!(json.contains("\"meshes\":[{"), "reason=mesh_present");
}

#[test]
fn sparse_object_ids_keep_missing_and_zero_pivots_distinct() {
    let mut model = sample_model();
    model.bones[0].object_id = 5;
    model.attachments[0].object_id = 1;
    model.pivots.resize(6, [0.0; 3]);
    model.pivots[1] = [0.0; 3];
    model.pivots[5] = [5.0, 7.0, 11.0];
    model.attachments.push(MdxAttachment {
        name: "missing".into(),
        object_id: 8,
        ..Default::default()
    });
    let json = json_string(&render_gltf(&model, NAME, &sample_index()).unwrap());
    assert!(json.contains(r#""w3ObjectId":5},"translation":[5,7,11]"#));
    assert!(json.contains(r#""w3ObjectId":1},"translation":[0,0,0]"#));
    assert!(json.contains(r#""name":"missing","extras":{"w3ObjectId":8}}"#));
    model.bones[0].object_id = -1;
    assert!(matches!(
        render_gltf(&model, NAME, &sample_index()),
        Err(ExportError::BadAsset { .. })
    ));
}
