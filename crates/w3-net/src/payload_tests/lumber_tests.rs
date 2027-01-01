// ---- PROTOCOL_VERSION 32：AI 采木 HarvestLumber 变体的线格式回归 ----

use super::*;

#[test]
fn harvest_lumber_roundtrip_is_canonical() {
    let gameplay = sample_harvest_lumber_gameplay();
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
    // 逐项核对 worker / tree（含 u64::MAX 边界）；零值 EntityId::NONE
    // 也忠实传输，线格式层不猜测、不回退。
    assert_eq!(
        decoded[0].kind,
        GameplayCommandKind::HarvestLumber {
            worker: entity_from_raw(30),
            tree: entity_from_raw(31),
        },
        "reason=entity_ids_must_survive_roundtrip"
    );
    assert_eq!(
        decoded[1].kind,
        GameplayCommandKind::HarvestLumber {
            worker: entity_from_raw(u64::MAX),
            tree: entity_from_raw(u64::MAX - 1),
        },
        "reason=fixed_width_boundaries_must_survive_roundtrip"
    );
    let zero = GameplayCommand::new(
        Frame::new(51),
        1,
        3,
        GameplayCommandKind::HarvestLumber {
            worker: entity_from_raw(0),
            tree: entity_from_raw(0),
        },
    );
    let zero_bytes = encode_commands(&[], &[zero]).unwrap();
    let (_, zero_decoded) = decode_commands(&zero_bytes).unwrap();
    assert_eq!(
        zero_decoded[0].kind, zero.kind,
        "reason=zero_ids_must_be_carried_faithfully"
    );
    assert_eq!(
        encode_commands(&[], &zero_decoded).unwrap(),
        zero_bytes,
        "zero ids must stay canonical"
    );
    assert_gameplay_eq(&decoded, &gameplay);
    // 逐条单独往返，避免批量编码掩盖某个字段的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 66 / wire 2 的 key varint：(66<<3)|2 = 530 -> [0x92,0x04]。
#[test]
fn harvest_lumber_uses_wire_tag_66() {
    let bytes = encode_commands(&[], &sample_harvest_lumber_gameplay()[..1]).unwrap();
    assert!(
        bytes.windows(2).any(|w| w == &[0x92, 0x04][..]),
        "HarvestLumber must be encoded on tag 66"
    );
    // 反向断言：绝不误编码到既有 tag 65（Build）的 wire key。
    assert!(
        !bytes.windows(2).any(|w| w == &[0x8a, 0x04][..]),
        "HarvestLumber must not reuse tag 65"
    );
    let (_, decoded) = decode_commands(&bytes).unwrap();
    assert_eq!(decoded[0].kind, sample_harvest_lumber_gameplay()[0].kind);
}

#[test]
fn harvest_lumber_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("message GameplayHarvestLumber {"));
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(schema.contains("uint64 worker = 1;"));
    assert!(schema.contains("uint64 tree = 2;"));
    assert!(schema.contains("reserved 3 to 8;"));
    assert!(schema.contains("reserved 14 to 32;"));
    assert_eq!(
        schema.matches("= 66;").count(),
        1,
        "tag 66 must be appended exactly once"
    );
    // 只追加：顶点之后下一个 tag 67 仍留空；既有 tag 65 唯一。
    assert_eq!(schema.matches("= 65;").count(), 1);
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
        "carried_lumber",
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
}

#[test]
fn harvest_lumber_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_harvest_lumber_gameplay();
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
fn reserved_tag_rejects_harvest_lumber_payload() {
    let payload = harvest_lumber_payload(30, 31);
    // 缺陷态：把 HarvestLumber 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 66 必须成功解码为
    // HarvestLumber，证明拒绝仅来自 reserved tag 被丢弃，而非载荷畸形。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(66, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::HarvestLumber {
            worker: entity_from_raw(30),
            tree: entity_from_raw(31),
        }
    );
}

#[test]
fn harvest_lumber_bidirectional_mapping_is_exhaustive() {
    // 形态①反例元断言：`to_pb_gameplay_kind` / `from_pb_gameplay_kind`
    // 任一方向漏接 HarvestLumber（缺陷态）时，或分组映射的 expect 直接
    // panic，或断言「还原后 kind 恒等于原 kind」判红；修复态必通过。
    let mut kinds: Vec<GameplayCommandKind> = sample_gameplay()
        .into_iter()
        .chain(sample_p9_gameplay())
        .chain(sample_p11_gameplay())
        .chain(sample_p18_gameplay()[..1].iter().copied())
        .chain(sample_build_gameplay()[..1].iter().copied())
        .chain(sample_harvest_lumber_gameplay()[..1].iter().copied())
        .map(|command| command.kind)
        .collect();
    assert_eq!(kinds.len(), 44, "sample must cover every gameplay kind");
    for kind in &kinds {
        let pb_kind = to_pb_gameplay_kind(kind);
        assert_eq!(
            from_pb_gameplay_kind(pb_kind).unwrap(),
            *kind,
            "bidirectional mapping must be lossless: kind={kind:?}"
        );
    }
    // 负对照：既有 Gather 变体绝不被错接到新 tag 66，也不反向还原为
    // HarvestLumber；`Gather{mine:NONE}` 旧形状不得冒充采木命令。
    let gather = kinds
        .iter()
        .find(|kind| matches!(kind, GameplayCommandKind::Gather { .. }))
        .unwrap();
    assert!(!matches!(
        to_pb_gameplay_kind(gather),
        pb::gameplay_command::Kind::HarvestLumber(_)
    ));
    // 正对照：HarvestLumber 恰好映射到 `Kind::HarvestLumber` 且两字段还原。
    let harvest = kinds.pop().unwrap();
    assert!(matches!(harvest, GameplayCommandKind::HarvestLumber { .. }));
    let pb_kind = to_pb_gameplay_kind(&harvest);
    assert!(matches!(
        &pb_kind,
        pb::gameplay_command::Kind::HarvestLumber(_)
    ));
    assert_eq!(from_pb_gameplay_kind(pb_kind).unwrap(), harvest);
    // 缺陷态反例：把同一载荷错还原为 Gather，逐变体往返断言绝不恒真。
    let defective = from_pb_gameplay_kind(pb::gameplay_command::Kind::Gather(
        pb::GameplayGather::default(),
    ))
    .unwrap();
    assert_ne!(
        defective, harvest,
        "defective decode to Gather must not satisfy the round-trip assertion"
    );
}

#[test]
fn harvest_lumber_survives_resync_replay_in_order() {
    // 断线重连补发多帧时，HarvestLumber 变体与两类命令一同按原始帧批
    // 顺序往返，帧编排 / 重连游标不变（ADR 0005 §3）。
    let gameplay = sample_harvest_lumber_gameplay();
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
fn adding_tag_66_does_not_change_existing_forty_three_wire_bytes() {
    // 以生成的 pb 类型解码两个批：仅含既有 43 变体 vs 既有 43 + 新变体。
    // 取出内层 GameplayCommandBatch 字节，断言后者以前者完整前缀开头，
    // 证明新增 tag 66 不改动任何既有变体的逐字节编码（ADR 0005 §3）。
    let mut existing = sample_gameplay();
    existing.extend(sample_p9_gameplay());
    existing.extend(sample_p11_gameplay());
    existing.extend(sample_p18_gameplay()[..1].to_vec());
    existing.extend(sample_build_gameplay()[..1].to_vec());
    assert_eq!(existing.len(), 43);
    let mut with_new = existing.clone();
    with_new.extend(sample_harvest_lumber_gameplay()[..1].to_vec());

    let existing_bytes = encode_commands(&[], &existing).unwrap();
    let with_new_bytes = encode_commands(&[], &with_new).unwrap();
    let pb_existing = pb::CommandBatch::decode(existing_bytes.as_slice()).unwrap();
    let pb_with_new = pb::CommandBatch::decode(with_new_bytes.as_slice()).unwrap();
    let inner_existing = pb_existing.gameplay.unwrap().encode_to_vec();
    let inner_with_new = pb_with_new.gameplay.unwrap().encode_to_vec();
    assert!(
        inner_with_new.starts_with(&inner_existing),
        "existing 43 variant wire bytes must be unchanged"
    );
    // 新变体确实追加在其后，且解码还原为 HarvestLumber。
    let (_, decoded) = decode_commands(&with_new_bytes).unwrap();
    assert_eq!(decoded.len(), 44);
    assert!(matches!(
        decoded[43].kind,
        GameplayCommandKind::HarvestLumber { .. }
    ));
}
