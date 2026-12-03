//! SYLK（`.slk`）子集解析：`ID` / `B` / `C` / `E` 记录。
//!
//! 格式语义按只读参考项目 `tools/slk-export/src/parse-slk.js` 的公开子集
//! （design.md G3）：`C;X;Y;K` 的 X / Y 可省略（省略 X 时列号递增、省略
//! Y 时沿用行号），引号内 `;` 不参与字段切分。本实现**不复制**上游 JS
//! 代码，且不做数值 / 布尔类型推断——所有单元格统一保留为字符串，写出
//! 时一律加引号（`EXPORT-YAML-SCHEMA.md` 标量约定），避免 YAML 隐式类型
//! 把 `yes` / `1e3` 推成布尔或数值而改变权威定义值。

use std::collections::BTreeMap;
use std::fmt;

use super::SlkTableData;

/// 防御性坐标上限：避免畸形维度声明撑爆内存。
const MAX_COORD: u32 = 100_000;

/// SYLK 解析错误；错误文本一律英文（CODEBUDDY.md §3）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SlkError {
    MissingHeader,
    NoCells,
    InvalidCoordinate(String),
    CoordinateTooLarge(u32),
    UnterminatedQuotedCell,
}

impl fmt::Display for SlkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingHeader => f.write_str("slk missing ID record"),
            Self::NoCells => f.write_str("slk contains no C records"),
            Self::InvalidCoordinate(text) => write!(f, "slk invalid coordinate: {text}"),
            Self::CoordinateTooLarge(value) => write!(f, "slk coordinate out of range: {value}"),
            Self::UnterminatedQuotedCell => f.write_str("slk unterminated quoted cell"),
        }
    }
}

impl std::error::Error for SlkError {}

/// 按 `;` 切分记录字段，引号内的 `;` 不参与切分；引号字符保留在字段内。
fn split_fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => {
                in_quotes = !in_quotes;
                current.push(ch);
            }
            ';' if !in_quotes => fields.push(std::mem::take(&mut current)),
            _ => current.push(ch),
        }
    }
    fields.push(current);
    fields
}

/// 解析 X / Y 坐标：必须为正整数且不超上限。
fn parse_coord(text: &str) -> Result<u32, SlkError> {
    let value: u32 = text
        .parse()
        .map_err(|_| SlkError::InvalidCoordinate(text.to_string()))?;
    if value == 0 {
        return Err(SlkError::InvalidCoordinate(text.to_string()));
    }
    if value > MAX_COORD {
        return Err(SlkError::CoordinateTooLarge(value));
    }
    Ok(value)
}

/// 去掉 `K` 值外层引号并反转义双写引号；未加引号的数值列原样保留为字符串。
fn unquote_cell(raw: &str) -> Result<String, SlkError> {
    if let Some(inner) = raw.strip_prefix('"') {
        let inner = inner
            .strip_suffix('"')
            .ok_or(SlkError::UnterminatedQuotedCell)?;
        Ok(inner.replace("\"\"", "\""))
    } else {
        Ok(raw.to_string())
    }
}

/// 解析一张 SYLK 表为 `SlkTableData`。
pub fn parse_slk(text: &str) -> Result<SlkTableData, SlkError> {
    let mut cells: BTreeMap<(u32, u32), String> = BTreeMap::new();
    let mut declared_x = 0u32;
    let mut declared_y = 0u32;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut cur_x = 0u32;
    let mut cur_y = 1u32;
    let mut saw_header = false;
    let mut saw_cell = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let fields = split_fields(line);
        match fields.first().map(String::as_str).unwrap_or("") {
            "ID" => saw_header = true,
            "E" => break,
            "B" => parse_b_record(&fields, &mut declared_x, &mut declared_y)?,
            "C" => parse_c_record(
                &fields,
                &mut cur_x,
                &mut cur_y,
                &mut max_x,
                &mut max_y,
                &mut saw_cell,
                &mut cells,
            )?,
            _ => {}
        }
    }

    if !saw_header {
        return Err(SlkError::MissingHeader);
    }
    if !saw_cell {
        return Err(SlkError::NoCells);
    }
    let columns = max_x.max(declared_x) as usize;
    let rows = max_y.max(declared_y) as usize;
    let headers = build_headers(&cells, columns);
    let mut records = Vec::new();
    for y in 2..=rows {
        let mut row: BTreeMap<String, String> = BTreeMap::new();
        for (index, header) in headers.iter().enumerate() {
            let x = index as u32 + 1;
            if let Some(value) = cells.get(&(x, y as u32)) {
                row.insert(header.clone(), value.clone());
            }
        }
        if !row.is_empty() && row.values().any(|value| !value.is_empty()) {
            records.push(row);
        }
    }
    Ok(SlkTableData {
        source: String::new(),
        columns,
        rows,
        headers,
        records,
    })
}

/// `B;X..;Y..;D0`：读取声明维度，忽略格式码字段。
fn parse_b_record(
    fields: &[String],
    declared_x: &mut u32,
    declared_y: &mut u32,
) -> Result<(), SlkError> {
    for field in fields.iter().skip(1) {
        if let Some(rest) = field.strip_prefix('X') {
            *declared_x = parse_coord(rest)?;
        } else if let Some(rest) = field.strip_prefix('Y') {
            *declared_y = parse_coord(rest)?;
        }
    }
    Ok(())
}

/// `C;X;Y;K`：定位单元格；省略 X 时列号递增、省略 Y 时沿用当前行号。
#[allow(clippy::too_many_arguments)]
fn parse_c_record(
    fields: &[String],
    cur_x: &mut u32,
    cur_y: &mut u32,
    max_x: &mut u32,
    max_y: &mut u32,
    saw_cell: &mut bool,
    cells: &mut BTreeMap<(u32, u32), String>,
) -> Result<(), SlkError> {
    let mut x = None;
    let mut y = None;
    let mut k = None;
    for field in fields.iter().skip(1) {
        if field.is_empty() {
            continue;
        }
        if let Some(rest) = field.strip_prefix('X') {
            x = Some(parse_coord(rest)?);
        } else if let Some(rest) = field.strip_prefix('Y') {
            y = Some(parse_coord(rest)?);
        } else if let Some(rest) = field.strip_prefix('K') {
            k = Some(unquote_cell(rest)?);
        }
    }
    if let Some(value) = y {
        *cur_y = value;
    }
    if let Some(value) = x {
        *cur_x = value;
    } else {
        *cur_x += 1;
        if *cur_x > MAX_COORD {
            return Err(SlkError::CoordinateTooLarge(*cur_x));
        }
    }
    if let Some(value) = k {
        cells.insert((*cur_x, *cur_y), value);
        *max_x = (*max_x).max(*cur_x);
        *max_y = (*max_y).max(*cur_y);
        *saw_cell = true;
    }
    Ok(())
}

/// 首行为列名；空列名补 `col_<n>`，重名列追加 `_<n>` 保证键唯一。
fn build_headers(cells: &BTreeMap<(u32, u32), String>, columns: usize) -> Vec<String> {
    let mut headers = Vec::with_capacity(columns);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for index in 1..=columns {
        let base = cells
            .get(&(index as u32, 1))
            .filter(|value| !value.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("col_{index}"));
        let count = seen.entry(base.clone()).or_insert(0);
        *count += 1;
        if *count > 1 {
            headers.push(format!("{base}_{count}"));
        } else {
            headers.push(base);
        }
    }
    headers
}

#[cfg(test)]
#[path = "slk_tests.rs"]
mod tests;
