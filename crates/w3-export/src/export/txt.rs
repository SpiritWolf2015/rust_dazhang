//! txt 表（`[Section]` + `Key=Value`）解析。
//!
//! 经典 1.27a 的 `UI/*.txt` 等是「段头 + 注释 + 键值」纯文本，不是 SYLK。
//! 这些表不进 16 张必需表，但 B2 按 `tasks.md` 3.1 自带其解析能力并登记
//! 本项目自定义 schema（design.md 参考缺口②同款处置：不臆造格式、在
//! `EXPORT-YAML-SCHEMA.md` 登记），统一输出三列 `section` / `key` / `value`。

use std::collections::BTreeMap;
use std::fmt;

use super::SlkTableData;

/// txt 解析错误；错误文本一律英文（CODEBUDDY.md §3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TxtError {
    EmptyKey,
    MissingEquals(String),
}

impl fmt::Display for TxtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => f.write_str("txt empty key in key=value line"),
            Self::MissingEquals(line) => write!(f, "txt line has no '=' separator: {line}"),
        }
    }
}

impl std::error::Error for TxtError {}

/// 解析一张 txt 表为 `SlkTableData`；`//` 与 `#` 开头为注释、空行跳过。
pub fn parse_txt(text: &str) -> Result<SlkTableData, TxtError> {
    // 真实 1.27a 的 `UI/WorldEditStrings.txt` 带 UTF-8 BOM；只在输入边界
    // 剥除签名，不写进任何字段，保证产物仍是 UTF-8 无 BOM（编码基线）。
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut section = String::new();
    let mut records: Vec<BTreeMap<String, String>> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') {
            continue;
        }
        if let Some(inner) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = inner.trim().to_string();
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| TxtError::MissingEquals(line.to_string()))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(TxtError::EmptyKey);
        }
        let mut row = BTreeMap::new();
        row.insert("section".to_string(), section.clone());
        row.insert("key".to_string(), key.to_string());
        row.insert("value".to_string(), value.trim().to_string());
        records.push(row);
    }
    let headers = vec![
        "section".to_string(),
        "key".to_string(),
        "value".to_string(),
    ];
    Ok(SlkTableData {
        source: String::new(),
        columns: headers.len(),
        rows: records.len() + 1,
        headers,
        records,
    })
}

#[cfg(test)]
#[path = "txt_tests.rs"]
mod tests;
