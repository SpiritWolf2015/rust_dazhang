//! `reader.rs` 单元测试：小端字段、边界检查与缺陷态验红。

use crate::export::map::MapError;

use super::BinaryReader;

fn sample() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.push(0x7f); // u8
    bytes.extend_from_slice(&0x1234u16.to_le_bytes()); // u16
    bytes.extend_from_slice(&(-7i32).to_le_bytes()); // i32
    bytes.extend_from_slice(&1.5f32.to_le_bytes()); // f32
    bytes.extend_from_slice(b"W3E!"); // four_cc
    bytes.extend_from_slice(b"Booty Bay\0"); // c_string
    bytes
}

#[test]
fn little_endian_fields_and_strings_read_correctly() {
    let binding = sample();
    let mut reader = BinaryReader::new(&binding);
    assert_eq!(reader.u8("u8").unwrap(), 0x7f);
    assert_eq!(reader.u16("u16").unwrap(), 0x1234);
    assert_eq!(reader.i32("i32").unwrap(), -7);
    assert_eq!(reader.f32("f32").unwrap(), 1.5);
    assert_eq!(reader.four_cc("four_cc").unwrap(), "W3E!");
    assert_eq!(reader.c_string("name").unwrap(), "Booty Bay");
    assert_eq!(
        reader.u8("past end"),
        Err(MapError::Truncated("past end")),
        "reason=fully_consumed"
    );
}

#[test]
fn u32_and_skip_advance_position() {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0xDEAD_BEEFu32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 6]);
    let mut reader = BinaryReader::new(&bytes);
    assert_eq!(reader.u32("u32").unwrap(), 0xDEAD_BEEF);
    reader.skip(6, "pad").unwrap();
    assert_eq!(
        reader.u8("past end"),
        Err(MapError::Truncated("past end")),
        "reason=position_advanced"
    );
}

// ---------------------------------------------------------------------------
// 缺陷态必红（CODEBUDDY.md §5 形态①）
// ---------------------------------------------------------------------------

#[test]
fn truncated_field_is_rejected_not_zero_filled() {
    let mut reader = BinaryReader::new(&[0x01, 0x02, 0x03]);
    assert_eq!(reader.i32("i32"), Err(MapError::Truncated("i32")));
    // 元断言：补齐 4 字节后同一入口必须成功，证明验红不是恒真。
    let mut complete = BinaryReader::new(&[0x01, 0x02, 0x03, 0x04]);
    assert!(complete.i32("i32").is_ok(), "reason=baseline_must_pass");
}

#[test]
fn unterminated_string_is_rejected() {
    let mut complete = BinaryReader::new(b"ok\0");
    assert!(
        complete.c_string("name").is_ok(),
        "reason=baseline_must_pass"
    );
    let mut reader = BinaryReader::new(b"no terminator");
    assert_eq!(reader.c_string("name"), Err(MapError::Truncated("name")));
}

#[test]
fn non_utf8_string_is_rejected() {
    let mut complete = BinaryReader::new(b"ok\0");
    assert!(
        complete.c_string("name").is_ok(),
        "reason=baseline_must_pass"
    );
    let mut bytes = vec![0xff];
    bytes.push(0);
    let mut reader = BinaryReader::new(&bytes);
    assert_eq!(reader.c_string("name"), Err(MapError::NonUtf8String));
}
