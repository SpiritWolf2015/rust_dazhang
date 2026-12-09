//! 贴图 URI 大小写解析回归单测（合成 fixture，不依赖本机真实导出资产）。
//!
//! 口径来自 design.md D1 / D2 与矩阵 T3「小写键索引 → 真值大小写落盘路径」：
//! ① 索引命中解析真值大小写；② 无源贴图有限例外保留原 URI + 英文 warn；
//! ③ 实现缺陷（索引值非法 / 形态异常）仍显式失败。
//! 按 CODEBUDDY.md §5 形态①构造「旧拼接 URI」缺陷态并加元断言防退化。

use crate::export::ExportError;
use crate::export::mdx::{MdxMaterial, MdxModel};

use super::*;

/// 合成样本：`(小写失配的 MDX 贴图路径, (listfile) 真值大小写落盘路径)`。
/// 两者都带 `textures/` 前缀，便于与 URI 尾部逐段比较；含 T3 口径样本
/// TownHall / Peon / Grunt / AltarOfStorms，覆盖 `buildings` 与 `units` 两类。
const SAMPLES: &[(&str, &str)] = &[
    (
        "textures/buildings/Human/TownHall/TownHallCastleKeep.png",
        "textures/Buildings/Human/TownHall/TownHallCastleKeep.png",
    ),
    (
        "textures/units/Orc/Peon/Peon.png",
        "textures/Units/Orc/Peon/Peon.png",
    ),
    (
        "textures/units/Orc/Grunt/Grunt.png",
        "textures/Units/Orc/Grunt/Grunt.png",
    ),
    (
        "textures/buildings/Orc/AltarOfStorms/AltarOfStorms.png",
        "textures/Buildings/Orc/AltarOfStorms/AltarOfStorms.png",
    ),
];

/// 无源贴图去重 2 个样本（VM `/tmp/assets-export-fixed.log` 实测口径），
/// 第二个是 MDX 内嵌的绝对路径式开发残留，必须如实登记为无源而非已解析。
const SOURCE_LESS: &[&str] = &[
    "replaceabletextures/undergroundtree/undertree.png",
    "//guldan/drive1/projects/war3/artinprogress/sharedmaps/allen/fx/star5tga.png",
];

/// 去掉 URI / 落盘路径共有的 `textures/` 前缀，得到相对 `textures/` 的形态。
fn relative(path: &str) -> &str {
    path.strip_prefix("textures/")
        .expect("reason=textures_prefix")
}

/// 由合成样本构造与 `assets.rs::build_texture_index` 同形态的索引：
/// 键为小写归一、值为 `(listfile)` 真值大小写，均含 `.png` 后缀与 `/` 分隔。
fn sample_index() -> TexturePathIndex {
    SAMPLES
        .iter()
        .map(|&(mdx, landed)| {
            (
                relative(mdx).to_ascii_lowercase(),
                relative(landed).to_string(),
            )
        })
        .collect()
}

/// 取索引命中结果，非命中即失败（用于 ① 的正向断言）。
fn resolved<'a>(result: TextureResolution<'a>) -> &'a str {
    match result {
        TextureResolution::Resolved(value) => value,
        TextureResolution::SourceLess(_) => panic!("reason=expected_index_hit"),
    }
}

/// 缺陷态：修复前的旧实现直接拼未解析的 MDX 内部路径，保留小写目录段。
fn legacy_image_uri(up: &str, texture_path: &str) -> String {
    format!("{up}textures/{texture_path}")
}

/// 大小写敏感文件系统上的等价命中判据：URI 去掉 `..` 后与落盘路径逐段相等。
fn uri_matches_landed(uri: &str, landed: &str) -> bool {
    let tail = uri.trim_start_matches("../");
    let a: Vec<&str> = tail.split('/').collect();
    let b: Vec<&str> = landed.split('/').collect();
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
}

/// 模型逻辑名（3 个目录段 → `split_logical` 给出 4 个 `..`）。
const NAME: &str = "buildings/Human/TownHall/TownHall.mdx";

/// 由给定贴图路径构造一个只有材质、无几何的模型，不依赖真实 MDX 字节。
fn model_with_paths(paths: &[&str]) -> MdxModel {
    MdxModel {
        materials: paths
            .iter()
            .map(|&path| MdxMaterial {
                texture_path: path.to_string(),
                ..MdxMaterial::default()
            })
            .collect(),
        ..MdxModel::default()
    }
}

/// 全部合成样本的贴图路径。
fn sample_paths() -> Vec<&'static str> {
    SAMPLES.iter().map(|&(mdx, _)| relative(mdx)).collect()
}

fn sample_model() -> MdxModel {
    model_with_paths(&sample_paths())
}

#[test]
fn index_keys_are_lowercase_and_values_keep_listfile_case() {
    let index = sample_index();
    assert_eq!(index.len(), SAMPLES.len(), "reason=sample_count");
    for &(mdx, landed) in SAMPLES {
        let key = relative(mdx).to_ascii_lowercase();
        assert_eq!(
            index.get(&key).map(String::as_str),
            Some(relative(landed)),
            "reason=value_keeps_true_case"
        );
        assert_eq!(key, key.to_ascii_lowercase(), "reason=key_lowercase");
        assert!(key.ends_with(".png"), "reason=png_suffix");
        assert!(!key.contains('\\'), "reason=forward_slashes");
        // 元断言：反例确实大小写失配，否则后续「缺陷态必红」失去意义。
        assert_ne!(key, relative(landed), "reason=fixture_must_mismatch");
    }
    // 元断言：2 个无源样本确实不在索引中，有限例外 fixture 未退化。
    for &path in SOURCE_LESS {
        assert!(!index.contains_key(path), "reason=source_less_not_indexed");
    }
}

#[test]
fn index_hit_resolves_true_case_landed_path() {
    let index = sample_index();
    for &(mdx, landed) in SAMPLES {
        let hit = resolve_texture_path(relative(mdx), &index, NAME).expect("reason=index_must_hit");
        assert_eq!(resolved(hit), relative(landed), "reason=true_case_resolved");
        // 反斜杠形态同样应归一后命中，与 mdx.rs 的 `/` 归一结果一致。
        let backslashed = relative(mdx).replace('/', "\\");
        let hit = resolve_texture_path(&backslashed, &index, NAME).expect("reason=index_must_hit");
        assert_eq!(resolved(hit), relative(landed), "reason=slash_normalized");
    }
}

#[test]
fn image_uri_uses_resolved_path_and_legacy_uri_is_rejected() {
    let index = sample_index();
    let (_, up) = split_logical(NAME);
    assert_eq!(up, "../../../../", "reason=ups_unchanged");
    for &(mdx, landed) in SAMPLES {
        let mdx_relative = relative(mdx);
        let hit = resolve_texture_path(mdx_relative, &index, NAME).expect("reason=index_must_hit");
        let fixed = image_uri(&up, resolved(hit));
        let defect = legacy_image_uri(&up, mdx_relative);
        // 正向断言：修复态 URI 与落盘路径逐段大小写一致。
        assert!(
            uri_matches_landed(&fixed, landed),
            "reason=fixed_uri_matches_landed"
        );
        assert_eq!(fixed, format!("{up}{landed}"), "reason=true_case_uri");
        // 元断言：缺陷态保留 MDX 小写，在大小写敏感文件系统上必失配。
        assert_ne!(fixed, defect, "reason=defect_state_differs");
        assert!(
            !uri_matches_landed(&defect, landed),
            "reason=defect_state_must_fail"
        );
    }
}

#[test]
fn render_gltf_writes_only_true_case_texture_uris() {
    let index = sample_index();
    let doc = render_gltf(&sample_model(), NAME, &index).expect("reason=render_ok");
    let json = String::from_utf8(doc.json).expect("reason=utf8_json");
    for &(_, landed) in SAMPLES {
        assert!(
            json.contains(&format!("\"uri\":\"../../../../{landed}\"")),
            "reason=true_case_uri_written"
        );
    }
    // 缺陷态残留：小写目录段不得出现在任何 URI 中。
    assert!(
        !json.contains("\"uri\":\"../../../../textures/buildings/"),
        "reason=no_lowercase_buildings_uri"
    );
    assert!(
        !json.contains("\"uri\":\"../../../../textures/units/"),
        "reason=no_lowercase_units_uri"
    );
    assert_eq!(
        json.matches("\"uri\":").count(),
        SAMPLES.len() + 1,
        "reason=one_uri_per_material_plus_bin"
    );
    assert!(doc.warnings.is_empty(), "reason=no_warn_on_index_hit");
}

#[test]
fn source_less_textures_keep_original_uri_with_english_warn() {
    let index = sample_index();
    let doc = render_gltf(&model_with_paths(SOURCE_LESS), NAME, &index)
        .expect("reason=export_must_continue");
    let json = String::from_utf8(doc.json).expect("reason=utf8_json");
    assert_eq!(doc.warnings.len(), 2, "reason=two_dedup_paths_registered");
    for (&path, warn) in SOURCE_LESS.iter().zip(doc.warnings.iter()) {
        // ② 有限例外：保留原 URI，不冒充已解析、不静默降级。
        assert!(
            json.contains(&format!("\"uri\":\"../../../../textures/{path}\"")),
            "reason=original_uri_kept"
        );
        // 英文结构化 key=value，登记无源路径与模型逻辑名。
        assert!(warn.starts_with("warn "), "reason=english_warn_prefix");
        assert!(
            warn.contains(&format!("path={path}")),
            "reason=path_registered"
        );
        assert!(warn.contains("model=buildings/Human/TownHall/TownHall.mdx"));
        assert!(warn.contains("uri=original"), "reason=uri_original");
        assert!(
            warn.contains("resolved=false"),
            "reason=not_claimed_resolved"
        );
        assert!(warn.contains("reason=no_exportable_blp_or_tga"));
        // 不泄露本机导出目录 / 配置路径 / 绝对路径标记。
        assert!(!warn.contains("C:"), "reason=no_local_absolute_path");
        assert!(!warn.contains("local_data"), "reason=no_export_dir");
        assert!(!warn.contains("config.toml"), "reason=no_config_path");
        assert!(!warn.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
    }
    // 绝对路径式开发残留不得被当成真值大小写落盘路径。
    assert!(
        !json.contains("\"uri\":\"../../../../textures/textures/"),
        "reason=no_fake_resolved_prefix"
    );
}

#[test]
fn invalid_index_entry_fails_explicitly_without_writing_uri() {
    // ③ 实现缺陷：索引命中但真值大小写路径非法（构造反例）。
    let key = "textures/footman.png";
    for value in ["", "Textures/Footman.blp", "../Escape.png", "/abs/Foo.png"] {
        let mut index = sample_index();
        index.insert(key.to_string(), value.to_string());
        let error = render_gltf(&model_with_paths(&["Textures/Footman.png"]), NAME, &index)
            .expect_err("reason=must_fail");
        assert!(
            matches!(error, ExportError::BadAsset { .. }),
            "reason=bad_asset_variant"
        );
        let text = error.to_string();
        assert!(text.starts_with("export failed:"), "reason=english_prefix");
        assert!(
            text.contains("invalid texture index entry"),
            "reason=english_reason"
        );
        assert!(!text.contains("C:"), "reason=no_local_absolute_path");
        assert!(!text.contains('\\'), "reason=no_windows_separator");
    }
}

#[test]
fn unexpected_texture_path_shape_fails_explicitly() {
    // ③ 其它未预期解析缺陷：形态异常不得借有限例外静默放过。
    let index = sample_index();
    for path in ["missing/Nope.blp", "missing/../Nope.png"] {
        let error =
            render_gltf(&model_with_paths(&[path]), NAME, &index).expect_err("reason=must_fail");
        assert!(
            matches!(error, ExportError::BadAsset { .. }),
            "reason=bad_asset_variant"
        );
        assert!(
            error.to_string().contains("unexpected texture path shape"),
            "reason=english_reason"
        );
    }
}
