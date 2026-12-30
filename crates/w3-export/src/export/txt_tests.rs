//! `txt.rs` 单元测试：段头 / 注释 / 键值三列 schema 与缺陷态验红。

use super::{TxtError, parse_txt};

const SAMPLE: &str = concat!(
    "[Misc]\n",
    "// gold text data\n",
    "# another comment style\n",
    "GoldTextColor=255,255,220,0\n",
    "GoldTextLifetime=2\n",
    "\n",
    "[Other]\n",
    "Enable=yes\n",
);

#[test]
fn sections_comments_and_key_values_are_parsed() {
    let table = parse_txt(SAMPLE).expect("reason=sample_parses");
    assert_eq!(table.headers, vec!["section", "key", "value"]);
    assert_eq!(table.columns, 3);
    assert_eq!(table.records.len(), 3, "reason=three_key_value_rows");
    assert_eq!(table.records[0].get("section").unwrap(), "Misc");
    assert_eq!(table.records[0].get("key").unwrap(), "GoldTextColor");
    assert_eq!(table.records[0].get("value").unwrap(), "255,255,220,0");
    assert_eq!(table.records[2].get("section").unwrap(), "Other");
    assert_eq!(table.records[2].get("value").unwrap(), "yes");
}

#[test]
fn utf8_bom_is_stripped_before_section_header() {
    let without_bom = parse_txt(SAMPLE).expect("reason=baseline_must_parse");
    let with_bom = format!("\u{feff}{SAMPLE}");
    let table = parse_txt(&with_bom).expect("reason=bom_input_parses");
    assert_eq!(table.headers, vec!["section", "key", "value"]);
    assert_eq!(table.columns, 3);
    assert_eq!(table.records.len(), without_bom.records.len());
    assert_eq!(table.records[0].get("section").unwrap(), "Misc");
}

#[test]
fn values_with_equals_sign_keep_the_remainder() {
    let table = parse_txt("A=b=c\n").expect("reason=single_line_parses");
    assert_eq!(table.records[0].get("value").unwrap(), "b=c");
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn line_without_equals_is_rejected() {
    assert!(parse_txt(SAMPLE).is_ok(), "reason=baseline_must_parse");
    assert_eq!(
        parse_txt("[Misc]\nthis line has no separator\n"),
        Err(TxtError::MissingEquals("this line has no separator".into()))
    );
}

#[test]
fn empty_key_is_rejected() {
    assert!(parse_txt(SAMPLE).is_ok(), "reason=baseline_must_parse");
    assert_eq!(parse_txt("=value\n"), Err(TxtError::EmptyKey));
}
