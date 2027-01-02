//! 运行时读取玩家本机合法导出字体，为 egui 文字层注入 CJK 字形（M8 / 3.1）。
//!
//! 路径由 gitignored 本机 `config.toml` 的可选键提供，MUST NOT 入库、
//! MUST NOT 冻结进编译期常量或权威定义（ADR 0001 路径 A / ADR 0004）。
//! 字体字节只进表现层的 [`egui::FontDefinitions`]，MUST NOT 进日志、
//! 权威状态、FNV-1a 状态哈希、快照或 `first_difference()`；缺字体 /
//! 解码失败以英文结构化 `key=value` 日志明确报告并中性回落到
//! `default_fonts` 内置开源字体与 ASCII 文案，MUST NOT 改变模拟推进。
//!
//! 字体许可证与 GPLv3 兼容性、ADR 0001 复核结论属人工独占，由人工核对
//! 并在 `NOTICE.md` 登记，本模块不代签、不改 `NOTICE.md`（`CODEBUDDY.md §10`）。
//! 具体 cmap 覆盖 / 字体名属 `[待核]` 制度性真值，不冒充原版真值。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::i18n::UiLocale;

/// 注入 egui 的字体名（表现层键名，不是文件路径 / 不入库）。
pub const CJK_FONT_KEY: &str = "w3-client-local-cjk";

/// 字体装配结果（只读表现层状态，决定 i18n 文案档位）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontOutcome {
    /// 本机导出字体已注入。
    Cjk,
    /// 缺源 / 解码失败：中性回落 `default_fonts` + ASCII。
    DefaultAscii,
}

impl FontOutcome {
    /// 文案档位；`Fallback` 与 `Ascii` 共用同一份 ASCII 常量。
    pub fn locale(self) -> UiLocale {
        match self {
            Self::Cjk => UiLocale::Cjk,
            Self::DefaultAscii => UiLocale::Fallback,
        }
    }
}

/// 字体装载失败原因（英文 `key=value` 的 `reason=` 取值）。
#[derive(Clone, Debug, PartialEq, Eq)]
enum FontError {
    MissingKey,
    DirUnreadable,
    NoCandidate,
    DecodeFailed { source: String },
}

impl FontError {
    fn reason_key(&self) -> &'static str {
        match self {
            Self::MissingKey => "missing_config_key",
            Self::DirUnreadable => "font_dir_unreadable",
            Self::NoCandidate => "no_font_candidate",
            Self::DecodeFailed { .. } => "font_decode_failed",
        }
    }
}

/// 按稳定序递归发现目录内所有字体文件（导出器保留 `Fonts/*.ttf` 逻辑路径）。
fn collect_font_files(dir: &Path, depth: u32, found: &mut BTreeMap<String, PathBuf>) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items = BTreeMap::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        items.insert(name, entry.path());
    }
    for (name, path) in items {
        if path.is_dir() {
            collect_font_files(&path, depth + 1, found);
        } else {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".ttf") || lower.ends_with(".otf") {
                found.insert(name, path);
            }
        }
    }
}

/// 按稳定序取第一个含 CJK 字形覆盖的有效字体字节。
///
/// 只读目录项与文件内容，不写磁盘、不用 `HashMap` 迭代、不读墙钟；
/// 先用 TrueType `cmap` 表校验 U+4E2D（「中」）是否有非零字形，避免选中
/// 仅含拉丁字形的 `FRIZQT__.TTF` 导致中文 i18n 文案显示为方框。
fn load_font_bytes(dir: Option<&Path>) -> Result<(String, Vec<u8>), FontError> {
    let Some(dir) = dir else {
        return Err(FontError::MissingKey);
    };
    if !dir.is_dir() {
        return Err(FontError::DirUnreadable);
    }
    let mut candidates = BTreeMap::new();
    collect_font_files(dir, 0, &mut candidates);
    for (name, path) in candidates {
        let bytes = std::fs::read(&path).map_err(|_| FontError::DecodeFailed {
            source: name.clone(),
        })?;
        if !valid_font_header(&bytes) {
            log::warn!(
                target: "w3_client",
                "cjk font rejected: slot={} reason=font_invalid_format path={} scope=presentation_only",
                name,
                path.display()
            );
            continue;
        }
        if !covers_cjk(&bytes) {
            log::info!(
                target: "w3_client",
                "cjk font skipped: slot={} reason=no_cjk_cmap path={} scope=presentation_only",
                name,
                path.display()
            );
            continue;
        }
        return Ok((name, bytes));
    }
    Err(FontError::NoCandidate)
}

/// 读取大端 `u16` / `u32`（纯整数，无平台字节序依赖）。
fn be16(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

fn be32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// TrueType `cmap` 的 format 4 / format 12 子表是否给 U+4E2D 分配了非零字形。
fn covers_cjk(bytes: &[u8]) -> bool {
    const TARGET: u32 = 0x4E2D;
    let Some(num_tables) = be16(bytes, 4) else {
        return false;
    };
    let mut cmap = None;
    for index in 0..usize::from(num_tables) {
        let record = 12 + 16 * index;
        if bytes.get(record..record + 4) == Some(b"cmap") {
            cmap = be32(bytes, record + 8).map(|offset| offset as usize);
            break;
        }
    }
    let Some(table) = cmap else {
        return false;
    };
    let Some(subtables) = be16(bytes, table + 2) else {
        return false;
    };
    for index in 0..usize::from(subtables) {
        let record = table + 4 + 8 * index;
        let Some(offset) = be32(bytes, record + 4) else {
            continue;
        };
        let sub = table + offset as usize;
        match be16(bytes, sub) {
            Some(4) => {
                let Some(seg_count_x2) = be16(bytes, sub + 6) else {
                    continue;
                };
                let seg_count = usize::from(seg_count_x2 / 2);
                let end_offset = sub + 14;
                let start_offset = end_offset + seg_count * 2 + 2;
                let delta_offset = start_offset + seg_count * 2;
                let range_offset = delta_offset + seg_count * 2;
                for seg in 0..seg_count {
                    let Some(end) = be16(bytes, end_offset + seg * 2) else {
                        break;
                    };
                    let Some(start) = be16(bytes, start_offset + seg * 2) else {
                        break;
                    };
                    if u32::from(start) <= TARGET && TARGET <= u32::from(end) && end != 0xFFFF {
                        let delta = be16(bytes, delta_offset + seg * 2).unwrap_or(0);
                        let range = be16(bytes, range_offset + seg * 2).unwrap_or(0);
                        let glyph = if range == 0 {
                            (TARGET as u16).wrapping_add(delta)
                        } else {
                            let field = range_offset + seg * 2;
                            let index = field
                                + usize::from(range)
                                + (TARGET - u32::from(start)) as usize * 2;
                            let raw = be16(bytes, index).unwrap_or(0);
                            if raw == 0 { 0 } else { raw.wrapping_add(delta) }
                        };
                        if glyph != 0 {
                            return true;
                        }
                    }
                }
            }
            Some(12) => {
                let Some(groups) = be32(bytes, sub + 12) else {
                    continue;
                };
                for group in 0..groups as usize {
                    let record = sub + 16 + group * 12;
                    let (Some(start), Some(end), Some(first)) = (
                        be32(bytes, record),
                        be32(bytes, record + 4),
                        be32(bytes, record + 8),
                    ) else {
                        break;
                    };
                    if start <= TARGET && TARGET <= end && first != 0 {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// TrueType / OpenType 基本头校验（不解析字形覆盖）。
fn valid_font_header(bytes: &[u8]) -> bool {
    if bytes.len() < 12 {
        return false;
    }
    let magic = &bytes[..4];
    matches!(magic, [0x00, 0x01, 0x00, 0x00])
        || magic == b"OTTO"
        || magic == b"true"
        || magic == b"ttcf"
}

/// 构造 egui 字体定义：保留 `default_fonts` 为中性回落，本机字体插到
/// `Proportional` 首位并追加到 `Monospace` 末位（稳定序、无新依赖）。
pub fn font_definitions(dir: Option<&Path>) -> (egui::FontDefinitions, FontOutcome) {
    let mut fonts = egui::FontDefinitions::default();
    let outcome = match load_font_bytes(dir) {
        Ok((source, bytes)) => {
            fonts.font_data.insert(
                CJK_FONT_KEY.into(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, CJK_FONT_KEY.into());
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .push(CJK_FONT_KEY.into());
            log::info!(
                target: "w3_client",
                "cjk font loaded: slot={} scope=presentation_only source=runtime_local_export",
                source
            );
            FontOutcome::Cjk
        }
        Err(error) => {
            log::error!(
                target: "w3_client",
                "cjk font unavailable: reason={} key=fonts_dir path={:?} scope=presentation_only action=skip_cjk_text hint=\"run w3-export --fonts-dir and set fonts_dir in config.toml\"",
                error.reason_key(),
                dir
            );
            FontOutcome::DefaultAscii
        }
    };
    (fonts, outcome)
}

/// 向 egui 上下文注入字体并返回文案档位（菜单 / HUD 窗口共用）。
pub fn configure(ctx: &egui::Context, dir: Option<&Path>) -> FontOutcome {
    let (fonts, outcome) = font_definitions(dir);
    ctx.set_fonts(fonts);
    outcome
}
