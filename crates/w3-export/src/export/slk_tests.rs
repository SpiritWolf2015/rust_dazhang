//! `slk.rs` 单元测试：sticky 列、引号内分号、列名去重与缺陷态验红。

use crate::export::SlkTableData;

use super::{SlkError, parse_slk};

/// 三列三行的最小表：首行列名、第二行数据；X 省略时递增、Y 省略时沿用。
const MINIMAL: &str = concat!(
    "ID;PWXL;N;E\n",
    "B;X3;Y3;D0\n",
    "C;X1;Y1;K\"unitID\"\n",
    "C;X2;K\"Name\"\n",
    "C;X3;K\"HP\"\n",
    "C;X1;Y2;K\"hpea\"\n",
    "C;X2;K\"Footman\"\n",
    "C;X3;K\"250\"\n",
    "E\n",
);

fn record_value<'a>(table: &'a SlkTableData, row: usize, column: &str) -> &'a str {
    table.records[row]
        .get(column)
        .expect("reason=column_present")
        .as_str()
}

#[test]
fn sticky_columns_and_rows_build_expected_table() {
    let table = parse_slk(MINIMAL).expect("reason=minimal_parses");
    assert_eq!(table.columns, 3, "reason=declared_columns");
    assert_eq!(table.rows, 3, "reason=declared_rows");
    assert_eq!(table.headers, vec!["unitID", "Name", "HP"]);
    assert_eq!(table.records.len(), 1, "reason=one_data_row");
    assert_eq!(record_value(&table, 0, "unitID"), "hpea");
    assert_eq!(record_value(&table, 0, "Name"), "Footman");
    assert_eq!(record_value(&table, 0, "HP"), "250");
}

#[test]
fn semicolons_inside_quotes_do_not_split_fields() {
    let text = concat!(
        "ID;PWXL;N;E\n",
        "C;X1;Y1;K\"key\"\n",
        "C;X2;K\"value\"\n",
        "C;X1;Y2;K\"a;b;c\"\n",
        "C;X2;K\"d;e\"\n",
        "E\n",
    );
    let table = parse_slk(text).expect("reason=quoted_semicolons_parse");
    assert_eq!(record_value(&table, 0, "key"), "a;b;c");
    assert_eq!(record_value(&table, 0, "value"), "d;e");
}

#[test]
fn duplicated_headers_are_deduplicated_and_empty_headers_filled() {
    let text = concat!(
        "ID;PWXL;N;E\n",
        "C;X1;Y1;K\"dup\"\n",
        "C;X3;K\"dup\"\n",
        "C;X1;Y2;K\"first\"\n",
        "C;X2;K\"middle\"\n",
        "C;X3;K\"last\"\n",
        "E\n",
    );
    let table = parse_slk(text).expect("reason=dedup_parses");
    assert_eq!(table.headers, vec!["dup", "col_2", "dup_2"]);
    assert_eq!(record_value(&table, 0, "dup"), "first");
    assert_eq!(record_value(&table, 0, "col_2"), "middle");
    assert_eq!(record_value(&table, 0, "dup_2"), "last");
}

#[test]
fn doubled_quotes_are_unescaped() {
    let text = concat!(
        "ID;PWXL;N;E\n",
        "C;X1;Y1;K\"key\"\n",
        "C;X1;Y2;K\"say \"\"hi\"\"\"\n",
        "E\n",
    );
    let table = parse_slk(text).expect("reason=escaped_quotes_parse");
    assert_eq!(record_value(&table, 0, "key"), "say \"hi\"");
}

#[test]
fn unquoted_numeric_cells_stay_strings() {
    let text = concat!(
        "ID;PWXL;N;E\n",
        "C;X1;Y1;K\"HP\"\n",
        "C;X1;Y2;K250\n",
        "E\n",
    );
    let table = parse_slk(text).expect("reason=numeric_cell_parses");
    assert_eq!(record_value(&table, 0, "HP"), "250");
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）：每个反例都先证明基线实现会通过。
// ---------------------------------------------------------------------------

#[test]
fn missing_id_record_is_rejected() {
    assert!(parse_slk(MINIMAL).is_ok(), "reason=baseline_must_parse");
    let broken = MINIMAL.replacen("ID;PWXL;N;E\n", "", 1);
    assert_eq!(parse_slk(&broken), Err(SlkError::MissingHeader));
}

#[test]
fn no_c_records_is_rejected() {
    assert!(parse_slk(MINIMAL).is_ok(), "reason=baseline_must_parse");
    let broken = "ID;PWXL;N;E\nB;X3;Y3;D0\nE\n";
    assert_eq!(parse_slk(broken), Err(SlkError::NoCells));
}

#[test]
fn non_numeric_or_zero_coordinate_is_rejected() {
    assert!(parse_slk(MINIMAL).is_ok(), "reason=baseline_must_parse");
    let non_numeric = MINIMAL.replace("C;X1;Y1;", "C;Xa;Y1;");
    assert_eq!(
        parse_slk(&non_numeric),
        Err(SlkError::InvalidCoordinate("a".into()))
    );
    let zero = MINIMAL.replace("C;X1;Y1;", "C;X0;Y1;");
    assert_eq!(
        parse_slk(&zero),
        Err(SlkError::InvalidCoordinate("0".into()))
    );
}

#[test]
fn oversized_coordinate_is_rejected_before_allocation() {
    assert!(parse_slk(MINIMAL).is_ok(), "reason=baseline_must_parse");
    let broken = MINIMAL.replace("C;X1;Y1;", "C;X999999;Y1;");
    assert_eq!(
        parse_slk(&broken),
        Err(SlkError::CoordinateTooLarge(999999))
    );
}

#[test]
fn unterminated_quoted_cell_is_rejected() {
    assert!(parse_slk(MINIMAL).is_ok(), "reason=baseline_must_parse");
    let broken = MINIMAL.replace("K\"unitID\"", "K\"unitID");
    assert_eq!(parse_slk(&broken), Err(SlkError::UnterminatedQuotedCell));
}
