//! 派生资产导出编排：把 MPQ 内的 BLP / MDX / 音频写到 `local_data/` 子目录。
//!
//! 多归档优先级与 `export_tables` 一致（命令行后者优先、仅文件不存在时回退）；
//! 按各归档 `(listfile)` 枚举逻辑名，过滤扩展名并去重，逐个读字节后转换：
//! `*.blp` → `textures/*.png`、`*.mdx` → `models/*.gltf` + `*.bin`、
//! `*.wav` / `*.mp3` → `audio/*` 原样落盘（MPQ 扇区解码已完成）。
//! 产物是 MPQ 派生数据，只写 git 排除的 `local_data/`，绝不入库（ADR 0001）。
//! 可用 `--include` 子串限定导出范围，便于本机验收与分批导出。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::mpq::MpqArchive;

use super::{ExportError, blp, gltf, mdx, png, read_from_archives};

/// 资产类别（决定输出子目录与转换方式）。
#[derive(Clone, Copy)]
enum AssetKind {
    Texture,
    Model,
    Audio,
}

fn classify(normalized: &str) -> Option<AssetKind> {
    if normalized.ends_with(".blp") {
        Some(AssetKind::Texture)
    } else if normalized.ends_with(".mdx") {
        Some(AssetKind::Model)
    } else if normalized.ends_with(".wav") || normalized.ends_with(".mp3") {
        Some(AssetKind::Audio)
    } else {
        None
    }
}

pub(crate) fn matches_include(normalized: &str, includes: &[String]) -> bool {
    includes.is_empty()
        || includes
            .iter()
            .any(|include| normalized.contains(&include.replace('\\', "/").to_ascii_lowercase()))
}

pub(crate) fn write_file(path: &Path, bytes: &[u8]) -> Result<(), ExportError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| ExportError::Io(format!("{}", error.kind())))?;
    }
    std::fs::write(path, bytes).map_err(|error| ExportError::Io(format!("{}", error.kind())))
}

pub(crate) fn logical_to_path(root: &Path, logical: &str) -> PathBuf {
    root.join(logical.replace('\\', "/"))
}

/// 大小写无关地替换扩展名（归档内逻辑名大小写不统一）。
fn with_suffix(logical: &str, suffix: &str) -> String {
    let stem = logical
        .rfind('.')
        .map(|dot| &logical[..dot])
        .unwrap_or(logical);
    format!("{stem}{suffix}")
}

/// 资产导出报告：成功条目与逐条失败原因（英文，不含本机绝对路径）。
///
/// 单个资产格式失败不中断其余资产导出，失败项全部列出并由 CLI 显式非零
/// 退出，MUST NOT 静默跳过或冒充全部成功（ADR 0004 / 显式失败口径）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetExportReport {
    /// 「相对路径 → 字节数」。
    pub exported: Vec<(String, usize)>,
    /// 「归档内逻辑路径 → 英文失败原因」。
    pub failures: Vec<(String, String)>,
}

/// 由 `selected` 中的贴图条目构造「小写归一落盘相对路径 → 真值大小写落盘
/// 相对路径」索引。键是相对 `textures/` 的小写 `/` 分隔 `.png` 形态，只用于
/// 比较 / 去重；值保留 `(listfile)` 原始大小写。只覆盖贴图类，且与贴图落盘
/// 分支用同一个 `with_suffix` 口径，保证 URI 与落盘同源（design.md D1）。
fn build_texture_index(selected: &BTreeMap<String, (String, AssetKind)>) -> gltf::TexturePathIndex {
    let mut index = gltf::TexturePathIndex::new();
    for (normalized, (logical, kind)) in selected {
        if matches!(kind, AssetKind::Texture) {
            let key = with_suffix(normalized, ".png");
            let value = with_suffix(&logical.replace('\\', "/"), ".png");
            index.insert(key, value);
        }
    }
    index
}

/// 转换并写出单个资产，返回该资产产出的「相对路径 → 字节数」条目；
/// `texture_index` 只读传入 glTF 渲染层，用于解析贴图 URI 的真值大小写。
fn export_one(
    archives: &[MpqArchive],
    textures: &Path,
    models: &Path,
    audio: &Path,
    logical: &str,
    kind: AssetKind,
    texture_index: &gltf::TexturePathIndex,
) -> Result<Vec<(String, usize)>, ExportError> {
    let bytes = read_from_archives(archives, logical)?;
    // 输出路径保留归档内原始大小写（Linux 文件系统区分大小写，贴图 URI
    // 必须与实际 PNG 路径一致）；归一化小写只用于去重与 include 匹配。
    let relative = logical.replace('\\', "/");
    match kind {
        AssetKind::Texture => {
            let image = blp::decode_blp(&bytes, 0, &relative)?;
            let png_bytes = png::encode_rgba(image.width, image.height, &image.rgba);
            let out_name = with_suffix(&relative, ".png");
            let path = logical_to_path(textures, &out_name);
            write_file(&path, &png_bytes)?;
            Ok(vec![(format!("textures/{out_name}"), png_bytes.len())])
        }
        AssetKind::Model => {
            let model = mdx::parse_mdx(&bytes)?;
            let document = gltf::render_gltf(&model, &relative, texture_index)?;
            let stem = with_suffix(&relative, "");
            let gltf_path = logical_to_path(models, &format!("{stem}.gltf"));
            let bin_path = logical_to_path(models, &format!("{stem}.bin"));
            write_file(&gltf_path, &document.json)?;
            write_file(&bin_path, &document.bin)?;
            Ok(vec![(format!("models/{stem}.gltf"), document.json.len())])
        }
        AssetKind::Audio => {
            let path = logical_to_path(audio, &relative);
            write_file(&path, &bytes)?;
            Ok(vec![(format!("audio/{relative}"), bytes.len())])
        }
    }
}

/// 导出全部（或 `--include` 命中的）派生资产，返回成功条目与失败汇总。
pub fn export_assets(
    archives: &[MpqArchive],
    out_dir: &Path,
    includes: &[String],
) -> Result<AssetExportReport, ExportError> {
    if archives.is_empty() {
        return Err(ExportError::NoArchives);
    }
    let mut selected: BTreeMap<String, (String, AssetKind)> = BTreeMap::new();
    for archive in archives {
        let names = archive
            .list_file_names()
            .map_err(|error| ExportError::Archive {
                path: "(listfile)".to_string(),
                error,
            })?;
        for name in names {
            let normalized = name.replace('\\', "/").to_ascii_lowercase();
            if let Some(kind) = classify(&normalized) {
                if matches_include(&normalized, includes) {
                    selected.insert(normalized, (name, kind));
                }
            }
        }
    }

    let textures = out_dir.join("textures");
    let models = out_dir.join("models");
    let audio = out_dir.join("audio");
    for dir in [&textures, &models, &audio] {
        std::fs::create_dir_all(dir)
            .map_err(|error| ExportError::Io(format!("{}", error.kind())))?;
    }

    // 模型转换前由 selected 预先派生贴图真值大小写索引，只读传给渲染层。
    let texture_index = build_texture_index(&selected);

    let mut report = AssetExportReport::default();
    for (_, (logical, kind)) in selected {
        match export_one(
            archives,
            &textures,
            &models,
            &audio,
            &logical,
            kind,
            &texture_index,
        ) {
            Ok(entries) => report.exported.extend(entries),
            Err(error) => report
                .failures
                .push((logical.replace('\\', "/"), error.to_string())),
        }
    }
    Ok(report)
}

#[cfg(test)]
#[path = "assets_tests.rs"]
mod tests;
