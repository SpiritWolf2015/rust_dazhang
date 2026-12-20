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

/// 按文件名稳定序取第一个格式有效的字体字节。
///
/// 只读目录项与文件内容，不写磁盘、不用 `HashMap` 迭代、不读墙钟；
/// 格式判别只做基本头校验，不解析 cmap、不声称 CJK 覆盖已核对。
fn load_font_bytes(dir: Option<&Path>) -> Result<(String, Vec<u8>), FontError> {
    let Some(dir) = dir else {
        return Err(FontError::MissingKey);
    };
    let entries = std::fs::read_dir(dir).map_err(|_| FontError::DirUnreadable)?;
    let mut candidates: BTreeMap<String, PathBuf> = BTreeMap::new();
    for entry in entries {
        let Ok(entry) = entry else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.to_ascii_lowercase().ends_with(".ttf")
            || name.to_ascii_lowercase().ends_with(".otf")
        {
            candidates.insert(name, entry.path());
        }
    }
    for (name, path) in candidates {
        let bytes = std::fs::read(&path).map_err(|_| FontError::DecodeFailed {
            source: name.clone(),
        })?;
        if !valid_font_header(&bytes) {
            log::warn!(
                target: "w3_client",
                "cjk font rejected: slot={} reason=font_invalid_format scope=presentation_only fallback=default_fonts",
                name
            );
            continue;
        }
        return Ok((name, bytes));
    }
    Err(FontError::NoCandidate)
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
            log::warn!(
                target: "w3_client",
                "cjk font unavailable: reason={} key=fonts_dir scope=presentation_only fallback=default_fonts",
                error.reason_key()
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
