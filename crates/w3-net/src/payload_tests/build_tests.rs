// ---- PROTOCOL_VERSION 31：AI 建造放置 Build 变体的线格式回归 ----

use super::*;

#[test]
fn build_placement_roundtrip_is_canonical() {
    let gameplay = sample_build_gameplay();
    let first = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(
        encode_commands(&[], &gameplay).unwrap(),
        first,
        "two encodes must be byte-identical"
    );
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    assert_eq!(decoded.len(), gameplay.len());
    // 逐项核对 worker / unit_def / cell_x / cell_y（含负坐标与 i32 边界）。
    assert_eq!(
        decoded[0].kind,
        GameplayCommandKind::Build {
            worker: entity_from_raw(30),
            unit_def: 43,
            cell_x: -7,
            cell_y: 9,
        },
        "reason=negative_cell_coordinates_must_survive_roundtrip"
    );
    assert_eq!(
        decoded[1].kind,
        GameplayCommandKind::Build {
            worker: entity_from_raw(u64::MAX),
            unit_def: u32::MAX,
            cell_x: i32::MIN,
            cell_y: i32::MAX,
        },
        "reason=fixed_width_boundaries_must_survive_roundtrip"
    );
    assert_gameplay_eq(&decoded, &gameplay);
    // 逐条单独往返，避免批量编码掩盖某个字段的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 65 / wire 2 的 key varint：(65<<3)|2 = 522 -> [0x8a,0x04]。
#[test]
fn build_placement_uses_wire_tag_65() {
    let bytes = encode_commands(&[], &sample_build_gameplay()[..1]).unwrap();
    assert!(
        bytes.windows(2).any(|w| w == &[0x8a, 0x04][..]),
        "Build must be encoded on tag 65"
    );
    // 反向断言：绝不误编码到既有 tag 64（BuybackHero）的 wire key。
    assert!(
        !bytes.windows(2).any(|w| w == &[0x82, 0x04][..]),
        "Build must not reuse tag 64"
    );
    let (_, decoded) = decode_commands(&bytes).unwrap();
    assert_eq!(decoded[0].kind, sample_build_gameplay()[0].kind);
}

#[test]
fn build_placement_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("message GameplayBuild {"));
    assert!(schema.contains("GameplayBuild build = 65;"));
    assert!(schema.contains("uint64 worker = 1;"));
    assert!(schema.contains("uint32 unit_def = 2;"));
    assert!(schema.contains("int32 cell_x = 3;"));
    assert!(schema.contains("int32 cell_y = 4;"));
    assert!(schema.contains("reserved 5 to 8;"));
    assert!(schema.contains("reserved 14 to 32;"));
    assert_eq!(
        schema.matches("= 65;").count(),
        1,
        "tag 65 must be appended exactly once"
    );
    // 只追加：顶点之后下一个 tag 67 仍留空；既有 tag 64 唯一。
    assert_eq!(schema.matches("= 64;").count(), 1);
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
    // 禁 map / 禁 float / 禁 double：只看去掉行内注释后的代码。
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "schema must not declare {forbidden}: {line}"
            );
        }
    }
    // 线格式只传玩家输入命令，MUST NOT 承载权威状态 / 快照 / fog 可见性。
    for forbidden in [
        "message Snapshot",
        "message WorldState",
        "fog_visibility",
        "state_hash",
        "construction_left",
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
}

#[test]
fn build_placement_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_build_gameplay();
    let mut bytes = encode_commands(&[], &gameplay).unwrap();
    // 追加一个合法但未知字段（field 1000, varint 0）。
    bytes.extend_from_slice(&[0xc0, 0x3e, 0x00]);
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    let reencoded = encode_commands(&commands, &decoded).unwrap();
    assert!(
        !reencoded.ends_with(&[0xc0, 0x3e, 0x00]),
        "unknown fields must not be echoed"
    );
    assert_eq!(reencoded, encode_commands(&[], &gameplay).unwrap());
}

#[test]
fn reserved_tag_rejects_build_placement_payload() {
    let payload = build_placement_payload(30, 43, -7, 9);
    // 缺陷态：把 Build 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 65 必须成功解码为 Build，
    // 证明上面的拒绝仅来自 reserved tag 被丢弃，而非载荷本身畸形。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(65, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::Build {
            worker: entity_from_raw(30),
            unit_def: 43,
            cell_x: -7,
            cell_y: 9,
        }
    );
}

#[test]
fn build_kind_bidirectional_mapping_is_exhaustive() {
    // 形态①反例元断言：`to_pb_gameplay_kind` / `from_pb_gameplay_kind`
    // 任一方向漏接 Build（缺陷态）时，或分组映射的 expect 直接 panic，
    // 或断言「还原后 kind 恒等于原 kind」判红；修复态必通过。
    let mut kinds: Vec<GameplayCommandKind> = sample_gameplay()
        .into_iter()
        .chain(sample_p9_gameplay())
        .chain(sample_p11_gameplay())
        .chain(sample_p18_gameplay()[..1].iter().copied())
        .chain(sample_build_gameplay()[..1].iter().copied())
        .map(|command| command.kind)
        .collect();
    assert_eq!(kinds.len(), 43, "sample must cover every gameplay kind");
    for kind in &kinds {
        let pb_kind = to_pb_gameplay_kind(kind);
        assert_eq!(
            from_pb_gameplay_kind(pb_kind).unwrap(),
            *kind,
            "bidirectional mapping must be lossless: kind={kind:?}"
        );
    }
    // 负对照：既有 Train 变体绝不被错接到新 tag 65，也不反向还原为 Build。
    let train = kinds
        .iter()
        .find(|kind| matches!(kind, GameplayCommandKind::Train { .. }))
        .unwrap();
    assert!(!matches!(
        to_pb_gameplay_kind(train),
        pb::gameplay_command::Kind::Build(_)
    ));
    // 正对照：Build 恰好映射到 `Kind::Build` 且四字段逐一还原。
    let build = kinds.pop().unwrap();
    assert!(matches!(build, GameplayCommandKind::Build { .. }));
    let pb_kind = to_pb_gameplay_kind(&build);
    assert!(matches!(&pb_kind, pb::gameplay_command::Kind::Build(_)));
    assert_eq!(from_pb_gameplay_kind(pb_kind).unwrap(), build);
    // 元断言防退化：故意把同一载荷错还原为既有 Train 变体（模拟漏接 /
    // 错接 Build 的缺陷态），逐变体往返断言绝不恒真、缺陷态必判红。
    let defective = from_pb_gameplay_kind(pb::gameplay_command::Kind::Train(
        pb::GameplayTrain::default(),
    ))
    .unwrap();
    assert_ne!(
        defective, build,
        "defective decode must not satisfy the round-trip assertion"
    );
}

#[test]
fn build_placement_survives_resync_replay_in_order() {
    // 断线重连补发多帧时，Build 变体与两类命令一同按原始帧批顺序往返，
    // 帧编排 / 重连游标不变（ADR 0005 §3）。
    let gameplay = sample_build_gameplay();
    let frames = vec![
        FrameCommands {
            frame: 2,
            commands: sample(),
            gameplay: gameplay[..1].to_vec(),
        },
        FrameCommands {
            frame: 3,
            commands: vec![],
            gameplay: vec![],
        },
        FrameCommands {
            frame: 4,
            commands: sample()[..1].to_vec(),
            gameplay: gameplay[1..].to_vec(),
        },
    ];
    let bytes = payload_resync_replay(&frames).unwrap();
    assert_eq!(parse_resync_replay(&bytes).unwrap(), frames);
    assert_eq!(
        payload_resync_replay(&frames).unwrap(),
        bytes,
        "replay encoding must be canonical"
    );
}

#[test]
fn adding_tag_65_does_not_change_existing_forty_two_wire_bytes() {
    // 以生成的 pb 类型解码两个批：仅含既有 42 变体 vs 既有 42 + 新变体。
    // 取出内层 GameplayCommandBatch 字节，断言后者以前者完整前缀开头，
    // 证明新增 tag 65 不改动任何既有变体的逐字节编码（ADR 0005 §3）。
    let mut existing = sample_gameplay();
    existing.extend(sample_p9_gameplay());
    existing.extend(sample_p11_gameplay());
    existing.extend(sample_p18_gameplay()[..1].to_vec());
    assert_eq!(existing.len(), 42);
    let mut with_new = existing.clone();
    with_new.extend(sample_build_gameplay()[..1].to_vec());

    let existing_bytes = encode_commands(&[], &existing).unwrap();
    let with_new_bytes = encode_commands(&[], &with_new).unwrap();
    let pb_existing = pb::CommandBatch::decode(existing_bytes.as_slice()).unwrap();
    let pb_with_new = pb::CommandBatch::decode(with_new_bytes.as_slice()).unwrap();
    let inner_existing = pb_existing.gameplay.unwrap().encode_to_vec();
    let inner_with_new = pb_with_new.gameplay.unwrap().encode_to_vec();
    assert!(
        inner_with_new.starts_with(&inner_existing),
        "existing 42 variant wire bytes must be unchanged"
    );
    // 新变体确实追加在其后，且解码还原为 Build。
    let (_, decoded) = decode_commands(&with_new_bytes).unwrap();
    assert_eq!(decoded.len(), 43);
    assert!(matches!(
        decoded[42].kind,
        GameplayCommandKind::Build { .. }
    ));
}
