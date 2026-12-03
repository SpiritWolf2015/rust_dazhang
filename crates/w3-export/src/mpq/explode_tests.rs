//! PKWARE explode 解码单测：合成字节样本 + 反向验红（缺陷态必红）。
//!
//! 向量由一次性脚本（不入库）依据同一份公开格式常量生成，属自洽样本；
//! 真实证明力另由 `MpqArchive::verify_pkware_sectors` 用本机 MPQ 的 6786 个
//! `0x08` 扇区端到端产出（不写入仓库、不含真值，计数口径见 `decision-memo.md`）。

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
    // 位流比 expected 长时按 expected 截断输出（前缀）；位流比 expected
    // 先耗尽则由 truncated_stream_must_fail 覆盖，返回 Err、不返回短结果。
    let short = decompress(V1_LITERALS, 4).expect("reason=prefix_allowed");
    assert_eq!(short, b"Hell");
    assert!(decompress(V2_MATCH, 32).is_err(), "reason=eof_returns_err");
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
    // 元断言：不仅校验规范码值起点，还按 step = 1<<width 校验整个区间都映射回
    // 原码序号，并断言全表 256 槽均被合法码序号覆盖。这样 gen_decode_table 的
    // 步长或起点一旦写错，本断言必红，不会靠合成样本碰巧通过。
    fn check(table: &[u8; 256], starts: &[u8], bits: &[u8], max_index: u8) {
        for (index, (&start, &width)) in starts.iter().zip(bits).enumerate() {
            let step = 1usize << width;
            let mut slot = start as usize;
            while slot < 0x100 {
                assert_eq!(
                    table[slot], index as u8,
                    "reason=table slot 0x{slot:02x} index {index}"
                );
                slot += step;
            }
        }
        // 真覆盖检查：每个 0..=max_index 码序号都必须在 256 槽中出现至少一次，
        // 防止 gen_decode_table 只写了部分码、留下大面积默认值 0 的退化态。
        for index in 0..=max_index {
            assert!(
                table.contains(&index),
                "reason=code_index_{index}_must_be_covered"
            );
        }
    }
    let (length_codes, dist_pos_codes) = tables();
    check(length_codes, &LEN_CODE, &LEN_BITS, 15);
    check(dist_pos_codes, &DIST_CODE, &DIST_BITS, 63);
}
