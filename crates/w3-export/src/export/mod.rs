//! 导出编排：把 MPQ 归档内的 SLK / txt 表转成 `local_data/tables/*.yaml`。
//!
//! 本模块是离线文件转换层，只负责「归档字节 → 本机 YAML」；产物是
//! MPQ 派生数据，一律写 git 排除的 `local_data/`，绝不入库（ADR 0001）。
//! 输出 schema 与 `w3_content::SlkTable` 对齐，字段与标量约定见
//! `docs/references/EXPORT-YAML-SCHEMA.md`。
//!
//! 16 张必需表的清单来自 `w3-app` 的 `load_export_definitions` 契约，
//! 不由参考项目「42 张」的非固定说法决定（design.md 参考缺口③）。

pub mod assets;
pub mod blp;
pub mod fdf;
pub mod gltf;
mod jpeg;
pub mod map;
pub mod mdx;
mod misc;
pub mod opening;
mod png;
mod slk;
mod txt;
mod yaml;

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::mpq::{MpqArchive, MpqError};

pub use slk::{SlkError, parse_slk};
pub use txt::{TxtError, parse_txt};
pub use yaml::render_table;

/// 一张导出表的中间表示；`records` 单元格一律为字符串，写出时统一加引号。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlkTableData {
    pub source: String,
    pub columns: usize,
    pub rows: usize,
    pub headers: Vec<String>,
    pub records: Vec<BTreeMap<String, String>>,
}

impl SlkTableData {
    pub fn empty(source: &str) -> Self {
        Self {
            source: source.to_string(),
            columns: 0,
            rows: 0,
            headers: Vec::new(),
            records: Vec::new(),
        }
    }
}

/// 8 张真实 SLK 表（归档内逻辑路径），顺序与 `load_export_definitions` 一致。
pub const REQUIRED_UNITS: &[&str] = &[
    "Units/UnitData.slk",
    "Units/UnitBalance.slk",
    "Units/UnitWeapons.slk",
    "Units/UnitAbilities.slk",
    "Units/AbilityData.slk",
    "Units/ItemData.slk",
    "Units/UpgradeData.slk",
    "Units/AbilityBuffData.slk",
];

/// 8 张 `Units/*` 元数据 / 可破坏物数据表（归档内逻辑路径 → 输出路径）。
///
/// 其中 7 张 `Units/*MetaData.slk`：`UnitMetaData.slk` 等定义
/// `ureq`/`urqa`/`urqc`/`urq1..8` →
/// `Requires`/`Requiresamount`/`Requirescount`/`Requires1..8` 的字段 ID 映射
/// （Warsmash `CUnitData.java:176-179` 同口径），是内容层
/// `w3_content::metadata::MetaData` 合并层的输入；第 8 张
/// `Units/DestructableData.slk` 提供 `DestructableID` / `targType` / `HP` /
/// `lumberRep` 分类列，供内容层 `DestructableRow` 派生可破坏物类别表，
/// 不携带任何资产字节。与 16 张玩法定义表分开列出，不撑大
/// `load_export_definitions` 的必需表口径。缺表为可选（中性），
/// 解析 / 读取错误仍显式上报。
pub const REQUIRED_METADATA: &[(&str, &str)] = &[
    ("Units/UnitMetaData.slk", "Units/UnitMetaData.yaml"),
    ("Units/AbilityMetaData.slk", "Units/AbilityMetaData.yaml"),
    ("Units/UpgradeMetaData.slk", "Units/UpgradeMetaData.yaml"),
    (
        "Units/AbilityBuffMetaData.slk",
        "Units/AbilityBuffMetaData.yaml",
    ),
    (
        "Units/UpgradeEffectMetaData.slk",
        "Units/UpgradeEffectMetaData.yaml",
    ),
    ("Units/MiscMetaData.slk", "Units/MiscMetaData.yaml"),
    (
        "Units/DestructableMetaData.slk",
        "Units/DestructableMetaData.yaml",
    ),
    ("Units/DestructableData.slk", "Units/DestructableData.yaml"),
];

/// 3 张表现层映射表（归档内逻辑路径 → 相对 `defs_dir` 的输出路径）。
///
/// `w3_content::ModelCatalog` 需要 `Doodads/Doodads.yaml` 与
/// `Units/unitUI.yaml` 把 FourCC 映射到 glTF 逻辑路径；`TerrainArt/Terrain.yaml`
/// 是 tileset 贴图映射表。它们与 16 张玩法定义表分开列出，避免撑大
/// `load_export_definitions` 的必需表口径，但都由同一个自研 SLK 解析器导出，
/// 运行时不再需要只读参考项目的 JSON 导出产物。
pub const REQUIRED_PRESENTATION: &[(&str, &str)] = &[
    ("Doodads/Doodads.slk", "Doodads/Doodads.yaml"),
    ("Units/unitUI.slk", "Units/unitUI.yaml"),
    ("TerrainArt/Terrain.slk", "TerrainArt/Terrain.yaml"),
];

/// 4 张内容层结构表（相对 `defs_dir` 的输出路径），单来源给 `misc` 复用。
pub const REQUIRED_MISC: &[&str] = &[
    "Misc/MechanismValues.yaml",
    "Misc/UnitRoles.yaml",
    "Misc/ShopShelves.yaml",
    "Misc/UnitCombatTypes.yaml",
];

/// 6 张 `Units/*UnitFunc.txt` 生产真值输入（归档内逻辑路径，可选）。
///
/// 真实 1.27a 的 `Trains=` / `Builds=` 是 `*UnitFunc.txt` 的 INI 键值，
/// 不在任何 `.slk` 列里（`UnitMetaData.slk` 把 `utra` / `ubui` 登记为
/// `slk: Profile` / `index: -1`）。它们与 [`OPTIONAL_TXT`] 的 txt 表共用
/// [`parse_txt`] 三列 schema，只在导出编排中读入内存派生
/// `Misc/UnitRoles.yaml` 的生产真值列：不新增必需表、不写 `defs_dir`、
/// 不进 `load_export_definitions` 契约（ADR 0001 / 0004）。多归档优先级与
/// 其余表一致；缺表显式中性、其它读取 / 解析错误立即失败。
pub const UNIT_FUNC_PROFILES: &[&str] = &[
    "Units\\CampaignUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
];

/// 导出编排错误；错误文本一律英文、不含本机绝对路径（CODEBUDDY.md §3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    NoArchives,
    MissingTable(String),
    ExcludedTable(String),
    NoItemRows,
    NonUtf8(String),
    Slk {
        path: String,
        error: SlkError,
    },
    Archive {
        path: String,
        error: MpqError,
    },
    Io(String),
    /// 派生资产（BLP / MDX / 音频）格式不合法或不受支持；`reason` 为英文。
    BadAsset {
        logical: String,
        reason: String,
    },
    /// `Units/MiscGame.txt` 的 `DamageBonus*` 真值格式不合法；`reason` 为英文。
    BadMiscGame(String),
    /// 可选 txt 自定义 schema 表解析失败；`path` 为归档内逻辑路径。
    Txt {
        path: String,
        error: TxtError,
    },
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoArchives => f.write_str("export failed: no MPQ archive provided"),
            Self::MissingTable(path) => write!(f, "export failed: table not found: {path}"),
            Self::ExcludedTable(path) => write!(f, "export failed: excluded table: {path}"),
            Self::NoItemRows => {
                f.write_str("export failed: Units/ItemData.slk has no usable itemID rows")
            }
            Self::NonUtf8(path) => write!(f, "export failed: non UTF-8 table: {path}"),
            Self::Slk { path, error } => write!(f, "export failed: {path}: {error}"),
            Self::Archive { path, error } => write!(f, "export failed: {path}: {error}"),
            Self::Io(kind) => write!(f, "export failed: io error: {kind}"),
            Self::BadMiscGame(reason) => write!(f, "export failed: bad MiscGame.txt: {reason}"),
            Self::Txt { path, error } => write!(f, "export failed: {path}: {error}"),
            Self::BadAsset { logical, reason } => {
                write!(f, "export failed: asset {logical}: {reason}")
            }
        }
    }
}

impl std::error::Error for ExportError {}

/// 逻辑路径是否应导出：排除临时索引表、未使用表与旧版本 / 自定义变体目录。
///
/// 排除项对齐只读参考项目 `tools/slk-export/src/cli.js` 的默认规则
/// （`File*.slk` / `NotUsed_*` / `Custom_V*` / `Melee_V0`），见 design.md G3。
pub fn should_export(logical: &str) -> bool {
    let normalized = logical.replace('\\', "/");
    for segment in normalized.split('/') {
        let lower = segment.to_ascii_lowercase();
        if lower.starts_with("custom_v")
            || lower.starts_with("melee_v")
            || lower.starts_with("notused_")
        {
            return false;
        }
        if lower.starts_with("file") && lower.ends_with(".slk") {
            return false;
        }
    }
    true
}

/// 按优先级从多个归档读取同一逻辑路径。
///
/// 命令行顺序中后者优先级更高；只有「文件不存在」才回退到低优先级归档，
/// 其它任何解码错误立即返回，绝不静默降级或拿旧版本掩盖失败。
pub(crate) fn read_from_archives(
    archives: &[MpqArchive],
    logical: &str,
) -> Result<Vec<u8>, ExportError> {
    for archive in archives.iter().rev() {
        match archive.read_file(logical) {
            Ok(bytes) => return Ok(bytes),
            Err(MpqError::FileNotFound(_)) => continue,
            Err(error) => {
                return Err(ExportError::Archive {
                    path: logical.to_string(),
                    error,
                });
            }
        }
    }
    Err(ExportError::MissingTable(logical.to_string()))
}

/// 可选 txt 自定义 schema 表（归档内逻辑路径 → 相对 `txt_dir` 的输出路径）。
///
/// 复用 `txt.rs` 的 `[Section]` + 注释 + `Key=Value` 三列 schema，只供本机
/// 核对用；不进 16 张必需表契约、不改 `load_export_definitions` 口径
/// （`EXPORT-YAML-SCHEMA.md:91-93,95-100`）。
pub const OPTIONAL_TXT: &[(&str, &str)] = &[
    ("Units\\MiscGame.txt", "Units/MiscGame.yaml"),
    ("UI\\WorldEditStrings.txt", "UI/WorldEditStrings.yaml"),
];

/// 导出可选 txt 自定义 schema 表到 `txt_dir`，返回「相对路径 → 记录数」报告。
///
/// 多归档优先级与 `export_tables` 相同（后者优先、仅文件不存在时回退）；
/// 缺表显式失败、解析错误显式上报，不静默产出空表。产物只写 git 排除的
/// 本机目录，不新增必需表契约（ADR 0001 路径 A / 0004 不冻结）。
pub fn export_txt_tables(
    archives: &[MpqArchive],
    txt_dir: &Path,
) -> Result<Vec<(String, usize)>, ExportError> {
    if archives.is_empty() {
        return Err(ExportError::NoArchives);
    }
    let mut report = Vec::new();
    for &(logical, relative) in OPTIONAL_TXT {
        let bytes = read_from_archives(archives, logical)?;
        let text =
            String::from_utf8(bytes).map_err(|_| ExportError::NonUtf8(logical.to_string()))?;
        let mut table = parse_txt(&text).map_err(|error| ExportError::Txt {
            path: logical.to_string(),
            error,
        })?;
        table.source = logical.replace('\\', "/");
        yaml::write_table(&txt_dir.join(relative), &table)?;
        report.push((relative.to_string(), table.records.len()));
    }
    Ok(report)
}

/// 导出 16 张玩法定义表 + 3 张表现层映射表到 `defs_dir`，返回「相对路径 →
/// 记录数」报告。
///
/// 8 张 `Units/*.slk` 与 3 张映射表由 MPQ 解出后经同一个自研 SYLK 解析；
/// 4 张 `Misc/*.yaml` 是内容层自定义结构表，由本模块自带逻辑生成，不依赖
/// 外部 Python 运行时；角色表的生产真值列来自可选 `*UnitFunc.txt`。
pub fn export_tables(
    archives: &[MpqArchive],
    defs_dir: &Path,
) -> Result<Vec<(String, usize)>, ExportError> {
    if archives.is_empty() {
        return Err(ExportError::NoArchives);
    }
    let mut report = Vec::new();
    let mut item_data: Option<SlkTableData> = None;
    let mut unit_weapons: Option<SlkTableData> = None;
    let mut unit_balance: Option<SlkTableData> = None;
    let mut unit_abilities: Option<SlkTableData> = None;
    let mut ability_data: Option<SlkTableData> = None;

    for &logical in REQUIRED_UNITS {
        if !should_export(logical) {
            return Err(ExportError::ExcludedTable(logical.to_string()));
        }
        let bytes = read_from_archives(archives, logical)?;
        let text =
            String::from_utf8(bytes).map_err(|_| ExportError::NonUtf8(logical.to_string()))?;
        let mut table = parse_slk(&text).map_err(|error| ExportError::Slk {
            path: logical.to_string(),
            error,
        })?;
        table.source = logical.to_string();
        if logical.ends_with("ItemData.slk") {
            item_data = Some(table.clone());
        }
        if logical.ends_with("UnitWeapons.slk") {
            unit_weapons = Some(table.clone());
        }
        if logical.ends_with("UnitBalance.slk") {
            unit_balance = Some(table.clone());
        }
        if logical.ends_with("UnitAbilities.slk") {
            unit_abilities = Some(table.clone());
        }
        if logical.ends_with("AbilityData.slk") {
            ability_data = Some(table.clone());
        }
        let relative = logical.replace(".slk", ".yaml");
        yaml::write_table(&defs_dir.join(&relative), &table)?;
        report.push((relative, table.records.len()));
    }

    // 表现层映射表与玩法表同一解析路径、同一 YAML schema；缺表显式失败，
    // 不静默回退到参考项目的 JSON 导出。
    for &(logical, relative) in REQUIRED_PRESENTATION {
        if !should_export(logical) {
            return Err(ExportError::ExcludedTable(logical.to_string()));
        }
        let bytes = read_from_archives(archives, logical)?;
        let text =
            String::from_utf8(bytes).map_err(|_| ExportError::NonUtf8(logical.to_string()))?;
        let mut table = parse_slk(&text).map_err(|error| ExportError::Slk {
            path: logical.to_string(),
            error,
        })?;
        table.source = logical.to_string();
        yaml::write_table(&defs_dir.join(relative), &table)?;
        report.push((relative.to_string(), table.records.len()));
    }

    // 元数据表与玩法表同一 SYLK 解析路径、同一 YAML schema；缺表为可选
    // （不令导出失败），其它读取 / 解析错误仍显式上报。
    for &(logical, relative) in REQUIRED_METADATA {
        if !should_export(logical) {
            return Err(ExportError::ExcludedTable(logical.to_string()));
        }
        let bytes = match read_from_archives(archives, logical) {
            Ok(bytes) => bytes,
            Err(ExportError::MissingTable(_)) => continue,
            Err(error) => return Err(error),
        };
        let text =
            String::from_utf8(bytes).map_err(|_| ExportError::NonUtf8(logical.to_string()))?;
        let mut table = parse_slk(&text).map_err(|error| ExportError::Slk {
            path: logical.to_string(),
            error,
        })?;
        table.source = logical.to_string();
        yaml::write_table(&defs_dir.join(relative), &table)?;
        report.push((relative.to_string(), table.records.len()));
    }

    let item_data =
        item_data.ok_or_else(|| ExportError::MissingTable("Units/ItemData.slk".into()))?;
    let unit_weapons =
        unit_weapons.ok_or_else(|| ExportError::MissingTable("Units/UnitWeapons.slk".into()))?;
    let unit_balance =
        unit_balance.ok_or_else(|| ExportError::MissingTable("Units/UnitBalance.slk".into()))?;
    let unit_abilities = unit_abilities
        .ok_or_else(|| ExportError::MissingTable("Units/UnitAbilities.slk".into()))?;
    let ability_data =
        ability_data.ok_or_else(|| ExportError::MissingTable("Units/AbilityData.slk".into()))?;
    // R5.3 已核倍率真值源：`Units/MiscGame.txt` 是可选输入，归档缺表时
    // 回落中性空表（不令导出失败），其它读取错误仍显式上报。
    const MISC_GAME_LOGICAL: &str = "Units\\MiscGame.txt";
    let misc_game = match read_from_archives(archives, MISC_GAME_LOGICAL) {
        Ok(bytes) => Some(
            String::from_utf8(bytes).map_err(|_| ExportError::NonUtf8(MISC_GAME_LOGICAL.into()))?,
        ),
        Err(ExportError::MissingTable(_)) => None,
        Err(error) => return Err(error),
    };
    // `*UnitFunc.txt` 只在内存里参与角色表派生，不落盘、不进必需表契约。
    let mut unit_func_profiles: Vec<(String, String)> = Vec::new();
    for &logical in UNIT_FUNC_PROFILES {
        let bytes = match read_from_archives(archives, logical) {
            Ok(bytes) => bytes,
            Err(ExportError::MissingTable(_)) => continue,
            Err(error) => return Err(error),
        };
        let text = String::from_utf8(bytes)
            .map_err(|_| ExportError::NonUtf8(logical.replace('\\', "/")))?;
        unit_func_profiles.push((logical.replace('\\', "/"), text));
    }
    for (name, table) in misc::build_misc_tables_with_profiles(
        &item_data,
        &unit_weapons,
        &unit_balance,
        &unit_abilities,
        &ability_data,
        misc_game.as_deref(),
        &unit_func_profiles,
    )? {
        let relative = format!("Misc/{name}");
        yaml::write_table(&defs_dir.join(&relative), &table)?;
        report.push((relative, table.records.len()));
    }
    Ok(report)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
