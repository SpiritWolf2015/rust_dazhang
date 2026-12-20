//! FDF / 界面明文与本机客户端字体导出编排：按逻辑路径前缀原样 passthrough 落盘。
//!
//! 复用 `assets` 的多归档优先级与 `--include` 约定（命令行后者优先、仅文件
//! 不存在时回退），按各归档 `(listfile)` 枚举逻辑名并小写归一：`UI/FrameDef`
//! 下的 `*.fdf` / `*.toc` 与 `UI` 下的 `*.txt` 进 FDF 车道，`Fonts` 下的
//! `*.ttf` / `*.otf` 进字体车道。命中项不做解析、不转 YAML，直接把 MPQ 扇区
//! 解码后的字节写到各自可选导出目录，并保留逻辑路径原始大小写（Linux 区分
//! 大小写，运行时读取路径必须与落盘一致）。
//!
//! 产物是 MPQ 派生数据，只写 git 排除的 `local_data/`，绝不入库、不随发行物
//! 分发（ADR 0001 路径 A）。结构对照 `godot_warcraft3` 的 `.fdf` / `.ttf` /
//! `.otf` passthrough 与 `Fonts` 整目录镜像（design.md「参考项目对照」）。
//! 单个文件失败不中断其余导出，逐条列出英文原因并由 CLI 显式非零退出。

use std::collections::BTreeMap;
use std::path::Path;

use crate::mpq::MpqArchive;

use super::assets::{logical_to_path, matches_include, write_file};
use super::{ExportError, read_from_archives};

/// UI 明文逻辑路径前缀（小写归一后）。
const UI_PREFIX: &str = "ui/";
/// 帧定义目录前缀（小写归一后）。
const FRAME_DEF_PREFIX: &str = "ui/framedef/";
/// 字体逻辑路径前缀（小写归一后）。
const FONTS_PREFIX: &str = "fonts/";
/// FDF 车道在导出报告里的相对前缀。
const FDF_LABEL: &str = "fdf";
/// 字体车道在导出报告里的相对前缀。
const FONTS_LABEL: &str = "fonts";

/// 导出车道（决定输出目录与报告前缀）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExportLane {
    Fdf,
    Fonts,
}

/// 小写归一后按前缀 / 后缀筛选车道；归档内 `\` 与 `/` 等价、大小写不敏感。
fn classify(normalized: &str) -> Option<ExportLane> {
    if normalized.starts_with(FRAME_DEF_PREFIX)
        && (normalized.ends_with(".fdf") || normalized.ends_with(".toc"))
    {
        return Some(ExportLane::Fdf);
    }
    if normalized.starts_with(UI_PREFIX) && normalized.ends_with(".txt") {
        return Some(ExportLane::Fdf);
    }
    if normalized.starts_with(FONTS_PREFIX)
        && (normalized.ends_with(".ttf") || normalized.ends_with(".otf"))
    {
        return Some(ExportLane::Fonts);
    }
    None
}

/// 落盘相对路径：保留原始大小写、反斜杠转正斜杠；拒绝越界 / 非法段。
fn safe_relative(logical: &str) -> Option<String> {
    let normalized = logical.replace('\\', "/");
    if normalized.starts_with('/') || normalized.contains(':') {
        return None;
    }
    if normalized
        .split('/')
        .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return None;
    }
    Some(normalized)
}

/// 从「逐归档名称列表」构造选中集合；后者覆盖前者（多归档优先级），
/// 小写归一键保证筛选 / 去重 / 落盘顺序稳定。
fn select_lanes(
    name_sets: &[Vec<String>],
    includes: &[String],
) -> BTreeMap<String, (String, ExportLane)> {
    let mut selected = BTreeMap::new();
    for names in name_sets {
        for name in names {
            let normalized = name.replace('\\', "/").to_ascii_lowercase();
            if let Some(lane) = classify(&normalized) {
                if matches_include(&normalized, includes) {
                    selected.insert(normalized, (name.clone(), lane));
                }
            }
        }
    }
    selected
}

/// 车道对应可选导出目录；未配置目录的车道不导出，也不计为失败。
fn lane_root<'a>(
    lane: ExportLane,
    fdf_dir: Option<&'a Path>,
    fonts_dir: Option<&'a Path>,
) -> Option<(&'a Path, &'static str)> {
    match lane {
        ExportLane::Fdf => fdf_dir.map(|dir| (dir, FDF_LABEL)),
        ExportLane::Fonts => fonts_dir.map(|dir| (dir, FONTS_LABEL)),
    }
}

/// FDF / 字体导出报告：成功条目与逐条失败原因（英文，不含本机绝对路径）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FdfExportReport {
    /// 「车道前缀 / 逻辑相对路径 → 字节数」。
    pub exported: Vec<(String, usize)>,
    /// 「归档内逻辑路径 → 英文失败原因」。
    pub failures: Vec<(String, String)>,
}

/// 原样落盘单个文件，返回报告条目或英文失败原因。
fn export_one<F>(
    read: &F,
    root: &Path,
    label: &str,
    logical: &str,
) -> Result<(String, usize), String>
where
    F: Fn(&str) -> Result<Vec<u8>, ExportError>,
{
    let relative = safe_relative(logical).ok_or_else(|| "invalid logical path".to_string())?;
    let bytes = read(logical).map_err(|error| error.to_string())?;
    write_file(&logical_to_path(root, &relative), &bytes).map_err(|error| error.to_string())?;
    Ok((format!("{label}/{relative}"), bytes.len()))
}

/// 按稳定序落盘选中集合；单个失败只记入报告，不影响其余条目。
fn write_selected<F>(
    selected: BTreeMap<String, (String, ExportLane)>,
    fdf_dir: Option<&Path>,
    fonts_dir: Option<&Path>,
    read: &F,
) -> FdfExportReport
where
    F: Fn(&str) -> Result<Vec<u8>, ExportError>,
{
    let mut report = FdfExportReport::default();
    for (_, (logical, lane)) in selected {
        let Some((root, label)) = lane_root(lane, fdf_dir, fonts_dir) else {
            continue;
        };
        match export_one(read, root, label, &logical) {
            Ok(entry) => report.exported.push(entry),
            Err(reason) => report.failures.push((logical.replace('\\', "/"), reason)),
        }
    }
    report
}

/// 导出 FDF / 界面明文与本机客户端字体到两个可选目录，返回成功 / 失败汇总。
///
/// 多归档优先级复用 `read_from_archives`（命令行后者优先、仅文件不存在时
/// 回退）；目录为 `None` 的车道不导出也不计失败，便于本机按需分批导出。
pub fn export_fdf(
    archives: &[MpqArchive],
    fdf_dir: Option<&Path>,
    fonts_dir: Option<&Path>,
    includes: &[String],
) -> Result<FdfExportReport, ExportError> {
    if archives.is_empty() {
        return Err(ExportError::NoArchives);
    }
    let mut name_sets = Vec::with_capacity(archives.len());
    for archive in archives {
        name_sets.push(
            archive
                .list_file_names()
                .map_err(|error| ExportError::Archive {
                    path: "(listfile)".to_string(),
                    error,
                })?,
        );
    }
    let selected = select_lanes(&name_sets, includes);
    for dir in [fdf_dir, fonts_dir].into_iter().flatten() {
        std::fs::create_dir_all(dir)
            .map_err(|error| ExportError::Io(format!("{}", error.kind())))?;
    }
    let read = |logical: &str| read_from_archives(archives, logical);
    Ok(write_selected(selected, fdf_dir, fonts_dir, &read))
}

#[cfg(test)]
#[path = "fdf_tests.rs"]
mod tests;
