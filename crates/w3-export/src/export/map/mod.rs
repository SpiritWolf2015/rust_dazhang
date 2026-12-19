//! B3 地图解析：从经典 `.w3x` / `.w3m`（内嵌 MPQ）导出地形 / 单位 / 装饰物。
//!
//! 本模块是离线文件转换层：只产出 `local_data/maps/<slug>/` 下的 YAML，
//! 产物是 MPQ 派生数据，绝不入库（ADR 0001）。格式语义按只读参考项目
//! `tools/map-parse/src/parsers/*` 的公开子集（design.md G4），自研实现、
//! 不复制上游 JS 代码。`war3map.w3u` 原生二进制按 Warsmash
//! `War3ObjectDataChangeset` 语义解析为 `object-changes.yaml`，不臆造格式。

mod doo;
mod reader;
mod w3e;
mod w3i;
mod w3u;
mod yaml;

use std::fmt;
use std::path::Path;

use crate::export::ExportError;
use crate::mpq::{MpqArchive, MpqError};

pub use w3u::{
    CustomUnitsFile, ObjectDataChangeset, parse_custom_units, parse_w3u_binary,
    render_custom_units, render_object_changes,
};

const W3U: &str = "war3map.w3u";
const W3E: &str = "war3map.w3e";
const W3I: &str = "war3map.w3i";
const UNITS_DOO: &str = "war3mapUnits.doo";
const DOODADS_DOO: &str = "war3map.doo";

/// 地图解析错误；错误文本一律英文、不含本机绝对路径（CODEBUDDY.md §3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapError {
    Mpq(MpqError),
    Truncated(&'static str),
    BadMagic {
        expected: &'static str,
        found: String,
    },
    UnsupportedVersion {
        what: &'static str,
        found: i32,
    },
    InvalidCount {
        what: &'static str,
        found: i32,
    },
    InvalidDimension {
        what: &'static str,
        found: usize,
    },
    NonUtf8String,
    UnsupportedRandomFlag(i32),
    Io(String),
    Yaml(String),
    Export(ExportError),
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mpq(error) => write!(f, "map mpq error: {error}"),
            Self::Truncated(what) => write!(f, "map truncated data while reading {what}"),
            Self::BadMagic { expected, found } => {
                write!(f, "map bad magic: expected {expected}, found {found}")
            }
            Self::UnsupportedVersion { what, found } => {
                write!(f, "map unsupported {what} version: {found}")
            }
            Self::InvalidCount { what, found } => write!(f, "map invalid {what} count: {found}"),
            Self::InvalidDimension { what, found } => {
                write!(f, "map invalid {what} dimension: {found}")
            }
            Self::NonUtf8String => f.write_str("map non UTF-8 string"),
            Self::UnsupportedRandomFlag(flag) => {
                write!(f, "map unsupported random unit flag: {flag}")
            }
            Self::Io(kind) => write!(f, "map io error: {kind}"),
            Self::Yaml(message) => write!(f, "map invalid YAML: {message}"),
            Self::Export(error) => write!(f, "map export error: {error}"),
        }
    }
}

impl From<ExportError> for MapError {
    fn from(error: ExportError) -> Self {
        Self::Export(error)
    }
}

impl std::error::Error for MapError {}

fn read_required(archive: &MpqArchive, name: &str) -> Result<Vec<u8>, MapError> {
    archive.read_file(name).map_err(MapError::Mpq)
}

/// 导出一张地图到 `out_dir`；返回「文件名 → 记录数」报告。
///
/// 先把 5 份输入全部解析、渲染完成，再统一落盘：任一解析环节失败时
/// **0 个产物写盘**，避免留下「有地形无单位」的半成品被下游
/// `load_map`（缺 units/doodads 视为空列表）静默消费（critic 代码门 R-B3-1）。
pub fn export_map(map_path: &Path, out_dir: &Path) -> Result<Vec<(String, usize)>, MapError> {
    let archive = MpqArchive::open_embedded(map_path).map_err(MapError::Mpq)?;

    let terrain = w3e::parse(&read_required(&archive, W3E)?)?;
    let info = w3i::parse(&read_required(&archive, W3I)?)?;
    let units = doo::parse_units(&read_required(&archive, UNITS_DOO)?)?;
    let doodads = doo::parse_doodads(&read_required(&archive, DOODADS_DOO)?)?;
    // 历史兼容的结构模板（不含真值）。
    let custom = CustomUnitsFile {
        format_version: 1,
        source: "war3map.w3u".to_string(),
        units: Vec::new(),
    };
    // 原生 w3u 变更集：地图归档内有该文件时按 Warsmash 语义解析，
    // 产出 object-changes.yaml；官方 Melee 地图常无此文件，则中性跳过。
    let changes = match archive.read_file(W3U) {
        Ok(bytes) => Some(w3u::parse_w3u_binary(&bytes)?),
        Err(MpqError::FileNotFound(_)) => None,
        Err(error) => return Err(MapError::Mpq(error)),
    };

    let mut outputs: Vec<(String, String, usize)> = vec![
        (
            "terrain-heightfield.yaml".into(),
            yaml::render_heightfield(&terrain),
            terrain.heights.len(),
        ),
        ("map-info.yaml".into(), yaml::render_map_info(&info), 0),
        (
            "units.yaml".into(),
            yaml::render_units(&units),
            units.units.len(),
        ),
        (
            "doodads.yaml".into(),
            yaml::render_doodads(&doodads),
            doodads.doodads.len(),
        ),
        (
            "custom-units.yaml".into(),
            render_custom_units(&custom),
            custom.units.len(),
        ),
    ];

    if let Some(changeset) = &changes {
        outputs.push((
            "object-changes.yaml".into(),
            render_object_changes(changeset),
            changeset.original.len() + changeset.custom.len(),
        ));
    }
    let mut report = Vec::with_capacity(outputs.len());
    for (name, text, rows) in outputs {
        crate::export::yaml::write_text(&out_dir.join(&name), &text)?;
        report.push((name, rows));
    }
    Ok(report)
}

#[cfg(test)]
#[path = "map_tests.rs"]
mod tests;
