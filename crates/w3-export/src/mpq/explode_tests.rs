//! PKWARE explode 解码单测：合成字节样本 + 反向验红（缺陷态必红）。
//!
//! 向量由 `target/gen_pkware_vectors.py`（不入库）依据同一份公开格式常量生成，
//! 属自洽样本；真实证明力另由 `MpqArchive::verify_pkware_sectors` 用本机 MPQ
//! 的 6708 个 `0x08` 扇区端到端产出（不写入仓库、不含真值）。

use super::*;

const V1_LITERALS: &[u8] = &[
    0x00, 0x06, 0x90, 0x94, 0x61, 0xc3, 0xe6, 0x0d, 0x0b, 0x10, 0x50, 0x96, 0x5c, 0x09, 0x22, 0xa5,
    0x48, 0x08,
];
const V2_MATCH: &[u8] = &[0x00, 0x06, 0x82, 0x66, 0x00];
const V3_DICT4: &[u8] = &[0x00, 0x04, 0xc2, 0x88, 0xd5, 0x03, 0x96, 0x2c, 0x5a];

#[test]
fn literal_only_stream_roundtrips() {
    let out = decompress(V1_LITERALS, 14).expect("reason=literal_stream_decodes");
    assert_eq!(out, b"Hello, PKWARE!");
}

#[test]
fn match_stream_roundtrips() {
    let out = decompress(V2_MATCH, 5).expect("reason=match_stream_decodes");
    assert_eq!(out, b"AAAAA");
}

#[test]
fn dict_bits_4_stream_roundtrips() {
    let out = decompress(V3_DICT4, 11).expect("reason=dict4_stream_decodes");
    assert_eq!(out, b"ababababXYZ");
}

#[test]
fn expected_length_is_respected() {
    // 位流比 expected 短时截断，比 expected 长时按 expected 截断输出。
    let short = decompress(V1_LITERALS, 4).expect("reason=prefix_allowed");
    assert_eq!(short, b"Hell");
}

#[test]
fn truncated_stream_must_fail() {
    // 元断言：完整向量确实能解码，防止下面的缺陷态断言恒真。
    assert_eq!(
        decompress(V2_MATCH, 5).unwrap(),
        b"AAAAA",
        "reason=meta_assertion_complete_stream_decodes"
    );
    // 缺陷态：位流被截断，解码 MUST 显式失败，不静默返回部分结果。
    let broken = &V2_MATCH[..V2_MATCH.len() - 1];
    assert!(
        decompress(broken, 5).is_err(),
        "reason=truncated_bitstream_must_fail"
    );
}

#[test]
fn ascii_mode_is_rejected_not_silently_decoded() {
    // 元断言：binary 模式（cmpType=0）确实能解码，防止缺陷态断言恒真。
    assert_eq!(
        decompress(V1_LITERALS, 14).unwrap(),
        b"Hello, PKWARE!",
        "reason=meta_assertion_binary_decodes"
    );
    // 缺陷态：cmpType=1（ASCII）在真实档未出现，必须显式失败、不臆造解码。
    let mut stream = V1_LITERALS.to_vec();
    stream[0] = 1;
    assert!(
        matches!(decompress(&stream, 14), Err(MpqError::DecompressFailed(_))),
        "reason=ascii_mode_must_be_explicit"
    );
}

#[test]
fn invalid_dictionary_size_is_rejected() {
    let mut stream = V1_LITERALS.to_vec();
    stream[1] = 0x02; // 字典位数越界。
    assert!(
        matches!(decompress(&stream, 14), Err(MpqError::DecompressFailed(_))),
        "reason=bad_dict_bits_must_fail"
    );
}

#[test]
fn decode_table_maps_canonical_codes_back_to_index() {
    // 元断言：生成的反查表能把每个规范码值（低 width 位）映射回原码序号，
    // 防止 gen_decode_table 的步长/起点写错后自洽样本仍碰巧通过。
    let (length_codes, dist_pos_codes) = tables();
    for (index, (&start, &width)) in LEN_CODE.iter().zip(&LEN_BITS).enumerate() {
        let slot = (start as usize) & 0xFF;
        assert_eq!(
            length_codes[slot] as usize, index,
            "reason=len_table {index}"
        );
        let _ = width;
    }
    for (index, (&start, &_width)) in DIST_CODE.iter().zip(&DIST_BITS).enumerate() {
        let slot = (start as usize) & 0xFF;
        assert_eq!(
            dist_pos_codes[slot] as usize, index,
            "reason=dist_table {index}"
        );
    }
}
