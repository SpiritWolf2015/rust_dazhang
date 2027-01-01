use super::*;

#[test]
fn seed_creep_camp_non_canonical_varint_is_rejected_and_never_echoed() {
    let seed = seed_creep_camp_payload(91, 41);
    // 溢出型非规范 varint（10 个以上 continuation 字节）：明确转成 Malformed。
    let mut overlong_cmd = vec![0x08]; // execute_frame field 1, wire type 0
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(3, 1)); // sequence = 1
    overlong_cmd.extend(field_bytes(36, &seed));
    assert!(matches!(
        decode_commands(&command_batch_with_gameplay(overlong_cmd)),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint：解码 -> 再编码必须产出规范最短字节，
    // 绝不回显非规范字节（ADR 0005 §3 canonical 往返约束）。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(3, 1)); // sequence = 1
    non_canonical.extend(field_bytes(36, &seed));
    let bytes = command_batch_with_gameplay(non_canonical);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(gameplay.len(), 1);
    assert!(matches!(
        gameplay[0].kind,
        GameplayCommandKind::SeedCreepCamp {
            camp: 91,
            script: 41
        }
    ));
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn seed_creep_camp_unknown_fields_are_dropped_not_echoed() {
    use w3_core::NEUTRAL_OWNER;

    let seed = vec![GameplayCommand::new(
        Frame::new(3),
        NEUTRAL_OWNER,
        1,
        GameplayCommandKind::SeedCreepCamp {
            camp: 91,
            script: 41,
        },
    )];
    let mut bytes = encode_commands(&[], &seed).unwrap();
    // 追加一个合法但未知字段（field 1000, varint 0）。
    bytes.extend_from_slice(&[0xc0, 0x3e, 0x00]);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert!(
        !reencoded.ends_with(&[0xc0, 0x3e, 0x00]),
        "unknown fields must not be echoed"
    );
    assert_eq!(reencoded, encode_commands(&[], &seed).unwrap());
}

#[test]
fn seed_creep_camp_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("message GameplaySeedCreepCamp {"));
    assert!(schema.contains("uint32 camp = 1;"));
    assert!(schema.contains("uint32 script = 2;"));
    assert!(schema.contains("reserved 3 to 8;"));
    // 禁 map / 禁 float / 禁 double：只看去掉行内注释后的代码，
    // 避免把「禁止 float」这类说明文字算成声明字段。
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "schema must not declare {forbidden}: {line}"
            );
        }
    }
    // 字段编号只追加：reserved 14 to 32 原样保留、tag 36 唯一；
    // PROTOCOL_VERSION 32 追加 tag 66 后，下一个空闲 tag 是 67，
    // 「tag 66 唯一 + 不存在 = 67;」维持「只追加、顶点之后留空」的边界语义。
    assert!(schema.contains("reserved 14 to 32;"));
    assert_eq!(
        schema
            .matches("GameplaySeedCreepCamp seed_creep_camp = 36;")
            .count(),
        1,
        "tag 36 must be appended exactly once"
    );
    // PROTOCOL_VERSION 32 只追加 tag 66；顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
}

#[test]
fn p8_5d_nine_variants_roundtrip_is_canonical() {
    use w3_core::NEUTRAL_OWNER;
    let gameplay = sample_p8_5d_gameplay();
    assert_eq!(gameplay.len(), 9, "sample must cover all 9 new variants");
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    assert_eq!(
        decoded.last().unwrap().player_id,
        NEUTRAL_OWNER,
        "system command owner must stay neutral"
    );
    // 逐条单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 37–45 / wire 2 的 key varint：
/// 37=298->[0xaa,0x02]，38=306->[0xb2,0x02]，39=314->[0xba,0x02]，
/// 40=322->[0xc2,0x02]，41=330->[0xca,0x02]，42=338->[0xd2,0x02]，
/// 43=346->[0xda,0x02]，44=354->[0xe2,0x02]，45=362->[0xea,0x02]。
#[test]
fn p8_5d_variants_use_wire_tags_37_to_45() {
    let gameplay = sample_p8_5d_gameplay();
    let keys: [[u8; 2]; 9] = [
        [0xaa, 0x02],
        [0xb2, 0x02],
        [0xba, 0x02],
        [0xc2, 0x02],
        [0xca, 0x02],
        [0xd2, 0x02],
        [0xda, 0x02],
        [0xe2, 0x02],
        [0xea, 0x02],
    ];
    for (command, key) in gameplay.iter().zip(keys.iter()) {
        let bytes = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        assert!(
            bytes.windows(2).any(|w| w == &key[..]),
            "variant {:?} must be encoded on its own tag",
            command.kind
        );
        // 反向断言：绝不误编码到既有 tag 36（SeedCreepCamp）的 wire key。
        assert!(
            !bytes.windows(2).any(|w| w == &[0xa2, 0x02][..]),
            "new variant must not reuse tag 36"
        );
        let (_, decoded) = decode_commands(&bytes).unwrap();
        assert_eq!(decoded[0].kind, command.kind);
    }
}

#[test]
fn reserved_tag_rejects_p8_5d_payload() {
    let payload = pickup_ground_item_payload(91, 92);
    // 缺陷态：把 PickupGroundItem 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 37 必须成功解码为 PickupGroundItem。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(37, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::PickupGroundItem {
            hero: entity_from_raw(91),
            ground_item: entity_from_raw(92),
        }
    );
}

#[test]
fn p8_5d_non_canonical_varint_is_rejected_and_never_echoed() {
    let payload = pickup_ground_item_payload(91, 92);
    // 溢出型非规范 varint（10 个以上 continuation 字节）：明确转成 Malformed。
    let mut overlong_cmd = vec![0x08]; // execute_frame field 1, wire type 0
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(2, 1)); // player_id = 1
    overlong_cmd.extend(field_varint(3, 1)); // sequence = 1
    overlong_cmd.extend(field_bytes(37, &payload));
    assert!(matches!(
        decode_commands(&command_batch_with_gameplay(overlong_cmd)),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint：解码 -> 再编码必须产出规范最短字节，
    // 绝不回显非规范字节（ADR 0005 §3 canonical 往返约束）。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(2, 1)); // player_id = 1
    non_canonical.extend(field_varint(3, 1)); // sequence = 1
    non_canonical.extend(field_bytes(37, &payload));
    let bytes = command_batch_with_gameplay(non_canonical);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(gameplay.len(), 1);
    assert!(matches!(
        gameplay[0].kind,
        GameplayCommandKind::PickupGroundItem { .. }
    ));
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn p8_5d_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_p8_5d_gameplay();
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
fn p8_5d_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    // 九个新消息、EntityId 用 uint64、定义层 id 用 uint32、尾部保留 reserved。
    for message in [
        "message GameplayPickupGroundItem {",
        "message GameplayBuyFromShop {",
        "message GameplayUseItem {",
        "message GameplayDropItem {",
        "message GameplayTransferItem {",
        "message GameplaySellItem {",
        "message GameplayUseTownPortal {",
        "message GameplayCancelTownPortal {",
        "message GameplayRefreshMarket {",
    ] {
        assert!(schema.contains(message), "missing {message}");
    }
    assert!(schema.contains("uint64 ground_item = 2;"));
    assert!(schema.contains("uint64 from_hero = 1;"));
    assert!(schema.contains("uint64 to_hero = 2;"));
    assert!(schema.contains("uint64 target = 3;"));
    assert!(schema.contains("uint32 shop = 1;"));
    assert!(schema.contains("uint32 batch = 2;"));
    // 字段编号只追加：reserved 14 to 32 原样保留、tag 37–45 各唯一、
    // P9 / P11 / P18 / v31 / v32 依次只追加到 tag 66，之后 tag 67 仍留空。
    assert!(schema.contains("reserved 14 to 32;"));
    for (name, tag) in [
        ("pickup_ground_item", 37),
        ("buy_from_shop", 38),
        ("use_item", 39),
        ("drop_item", 40),
        ("transfer_item", 41),
        ("sell_item", 42),
        ("use_town_portal", 43),
        ("cancel_town_portal", 44),
        ("refresh_market", 45),
    ] {
        assert_eq!(
            schema.matches(&format!("= {tag};")).count(),
            1,
            "tag {tag} ({name}) must be appended exactly once"
        );
    }
    // PROTOCOL_VERSION 32 只追加 tag 66；顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
    // 禁 map / 禁 float / 禁 double：只看去掉行内注释后的代码，
    // 避免把「禁止 float」这类说明文字算成声明字段。
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "schema must not declare {forbidden}: {line}"
            );
        }
    }
    // 单命令口径：九个新变体不设第二个取消 / 合并消息。
    assert!(!schema.contains("CancelRefreshMarket"));
    assert!(!schema.contains("CancelPickupGroundItem"));
    assert!(!schema.contains("GameplayCancelRefreshMarket"));
}

// ---- PROTOCOL_VERSION 8：P9 十三个族特色机制变体的线格式回归 ----

/// 既有 1–23 类玩法变体 `sample_gameplay()` 的 canonical 字节基线。
/// 该常量按 protobuf wire format 独立推导（显式 varint / proto3 默认值
/// 省略 / int64 负数补码 varint / 字段按编号升序），与 prost 生成代码
/// 解耦；断言它恒等于当前 `encode_commands` 的输出，即证明 P9 只追加
/// tag 46–58 后既有 1–23 编码逐字节不变，解码→再编码亦不漂移。
const LEGACY_1_TO_23_WIRE: &[u8] = &[
    0x4a, 0xdc, 0x02, 0x0a, 0x0e, 0x08, 0x03, 0x10, 0x01, 0x18, 0x01, 0x22, 0x06, 0x08, 0x01, 0x10,
    0x0a, 0x18, 0x02, 0x0a, 0x0e, 0x08, 0x03, 0x10, 0x01, 0x18, 0x02, 0x2a, 0x06, 0x08, 0x03, 0x10,
    0x0b, 0x18, 0x01, 0x0a, 0x0c, 0x08, 0x03, 0x10, 0x01, 0x18, 0x03, 0x32, 0x04, 0x08, 0x03, 0x10,
    0x04, 0x0a, 0x0a, 0x08, 0x04, 0x10, 0x02, 0x18, 0x01, 0x3a, 0x02, 0x08, 0x0c, 0x0a, 0x0c, 0x08,
    0x04, 0x10, 0x02, 0x18, 0x02, 0x42, 0x04, 0x08, 0x03, 0x10, 0x0d, 0x0a, 0x0a, 0x08, 0x04, 0x10,
    0x02, 0x18, 0x03, 0x4a, 0x02, 0x08, 0x03, 0x0a, 0x19, 0x08, 0x05, 0x10, 0x01, 0x18, 0x01, 0x52,
    0x11, 0x08, 0x0e, 0x12, 0x0d, 0x10, 0xf9, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
    0x18, 0x1e, 0x0a, 0x0c, 0x08, 0x05, 0x10, 0x01, 0x18, 0x02, 0x5a, 0x04, 0x08, 0x0f, 0x10, 0x3c,
    0x0a, 0x0a, 0x08, 0x05, 0x10, 0x02, 0x18, 0x01, 0x62, 0x02, 0x08, 0x01, 0x0a, 0x0a, 0x08, 0x06,
    0x10, 0x02, 0x18, 0x02, 0x6a, 0x02, 0x08, 0x02, 0x0a, 0x0f, 0x08, 0x07, 0x10, 0x01, 0x18, 0x01,
    0x8a, 0x02, 0x06, 0x08, 0x14, 0x10, 0x15, 0x18, 0x16, 0x0a, 0x0b, 0x08, 0x07, 0x10, 0x02, 0x18,
    0x02, 0x92, 0x02, 0x02, 0x08, 0x14, 0x0a, 0x0f, 0x08, 0x08, 0x10, 0x01, 0x18, 0x01, 0x9a, 0x02,
    0x06, 0x08, 0x28, 0x10, 0x29, 0x18, 0x02, 0x0a, 0x0b, 0x08, 0x09, 0x18, 0x01, 0xa2, 0x02, 0x04,
    0x08, 0x5b, 0x10, 0x29, 0x0a, 0x0d, 0x08, 0x0a, 0x10, 0x01, 0x18, 0x01, 0xaa, 0x02, 0x04, 0x08,
    0x1e, 0x10, 0x1f, 0x0a, 0x0f, 0x08, 0x0b, 0x10, 0x01, 0x18, 0x02, 0xb2, 0x02, 0x06, 0x08, 0x20,
    0x10, 0x21, 0x18, 0x22, 0x0a, 0x0f, 0x08, 0x0c, 0x10, 0x01, 0x18, 0x03, 0xba, 0x02, 0x06, 0x08,
    0x23, 0x10, 0x24, 0x18, 0x25, 0x0a, 0x0d, 0x08, 0x0d, 0x10, 0x01, 0x18, 0x04, 0xc2, 0x02, 0x04,
    0x08, 0x26, 0x10, 0x27, 0x0a, 0x0f, 0x08, 0x0e, 0x10, 0x01, 0x18, 0x05, 0xca, 0x02, 0x06, 0x08,
    0x28, 0x10, 0x29, 0x18, 0x2a, 0x0a, 0x0f, 0x08, 0x0f, 0x10, 0x01, 0x18, 0x06, 0xd2, 0x02, 0x06,
    0x08, 0x2b, 0x10, 0x2c, 0x18, 0x2d, 0x0a, 0x0d, 0x08, 0x10, 0x10, 0x01, 0x18, 0x07, 0xda, 0x02,
    0x04, 0x08, 0x2e, 0x10, 0x2f, 0x0a, 0x0b, 0x08, 0x11, 0x10, 0x01, 0x18, 0x08, 0xe2, 0x02, 0x02,
    0x08, 0x30, 0x0a, 0x0b, 0x08, 0x12, 0x18, 0x09, 0xea, 0x02, 0x04, 0x08, 0x31, 0x10, 0x32,
];

#[test]
fn legacy_one_to_twenty_three_wire_bytes_are_frozen() {
    let bytes = encode_commands(&[], &sample_gameplay()).unwrap();
    assert_eq!(
        bytes, LEGACY_1_TO_23_WIRE,
        "appending tags 46-58 must not change legacy 1-23 encoding"
    );
    // 解码 -> 再编码仍等于同一基线（canonical 往返不漂移）。
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 23);
    assert_eq!(
        encode_commands(&commands, &gameplay).unwrap(),
        LEGACY_1_TO_23_WIRE
    );
    assert_gameplay_eq(&gameplay, &sample_gameplay());
}

#[test]
fn p9_thirteen_variants_roundtrip_is_canonical() {
    let gameplay = sample_p9_gameplay();
    assert_eq!(gameplay.len(), 13, "sample must cover all 13 new kinds");
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    // 逐条单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 46–58 / wire 2 的 key varint：
/// 46=370->[0xf2,0x02]，47=378->[0xfa,0x02]，48=386->[0x82,0x03]，
/// 49=394->[0x8a,0x03]，50=402->[0x92,0x03]，51=410->[0x9a,0x03]，
/// 52=418->[0xa2,0x03]，53=426->[0xaa,0x03]，54=434->[0xb2,0x03]，
/// 55=442->[0xba,0x03]，56=450->[0xc2,0x03]，57=458->[0xca,0x03]，
/// 58=466->[0xd2,0x03]。
#[test]
fn p9_variants_use_wire_tags_46_to_58() {
    let gameplay = sample_p9_gameplay();
    let keys: [[u8; 2]; 13] = [
        [0xf2, 0x02],
        [0xfa, 0x02],
        [0x82, 0x03],
        [0x8a, 0x03],
        [0x92, 0x03],
        [0x9a, 0x03],
        [0xa2, 0x03],
        [0xaa, 0x03],
        [0xb2, 0x03],
        [0xba, 0x03],
        [0xc2, 0x03],
        [0xca, 0x03],
        [0xd2, 0x03],
    ];
    for (command, key) in gameplay.iter().zip(keys.iter()) {
        let bytes = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        assert!(
            bytes.windows(2).any(|w| w == &key[..]),
            "variant {:?} must be encoded on its own tag",
            command.kind
        );
        // 解码能还原为同一变体，证明 tag 未被错放 / 复用。
        let (_, decoded) = decode_commands(&bytes).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].kind, command.kind);
    }
}

#[test]
fn reserved_tag_rejects_p9_payload() {
    let payload = seed_blight_payload(91, -7, 9);
    // 缺陷态：把 SeedBlight 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 46 必须成功解码为 SeedBlight。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(46, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::SeedBlight {
            source: entity_from_raw(91),
            cell_x: -7,
            cell_y: 9,
        }
    );
}

#[test]
fn p9_non_canonical_varint_is_rejected_and_never_echoed() {
    let payload = seed_blight_payload(91, -7, 9);
    // 溢出型非规范 varint（10 个以上 continuation 字节）：明确转成 Malformed。
    let mut overlong_cmd = vec![0x08]; // execute_frame field 1, wire type 0
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(2, 1)); // player_id = 1
    overlong_cmd.extend(field_varint(3, 1)); // sequence = 1
    overlong_cmd.extend(field_bytes(46, &payload));
    assert!(matches!(
        decode_commands(&command_batch_with_gameplay(overlong_cmd)),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint：解码 -> 再编码必须产出规范最短字节，
    // 绝不回显非规范字节（ADR 0005 §3 canonical 往返约束）。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(2, 1));
    non_canonical.extend(field_varint(3, 1));
    non_canonical.extend(field_bytes(46, &payload));
    let bytes = command_batch_with_gameplay(non_canonical);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(gameplay.len(), 1);
    assert!(matches!(
        gameplay[0].kind,
        GameplayCommandKind::SeedBlight { .. }
    ));
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn p9_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_p9_gameplay();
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
fn p9_numeric_overflow_and_invalid_regen_condition_are_rejected() {
    // i32 网格坐标越界（int64 承载、解码收窄到 i32）一律显式拒绝。
    for (cell_x, cell_y) in [(i64::MAX, 0i64), (0, i64::MIN), (i64::MIN, i64::MAX)] {
        let bad = p9_bad_batch(pb::gameplay_command::Kind::SeedBlight(
            pb::GameplaySeedBlight {
                source: 1,
                cell_x,
                cell_y,
            },
        ));
        assert!(
            matches!(decode_commands(&bad), Err(NetError::Malformed(_))),
            "cell coordinate overflow must be rejected: cell_x={cell_x} cell_y={cell_y}"
        );
    }
    // 非法 / 溢出的回血条件稳定码一律显式拒绝，不静默降级为默认值。
    for code in [5u32, 9, 255, u32::MAX] {
        let bad = p9_bad_batch(pb::gameplay_command::Kind::SetRegenCondition(
            pb::GameplaySetRegenCondition {
                unit: 1,
                condition: code,
            },
        ));
        assert!(
            matches!(decode_commands(&bad), Err(NetError::Malformed(_))),
            "invalid regen condition must be rejected: code={code}"
        );
    }
    // 元断言防退化：i32 值域内边界值可无损还原。
    let good = p9_bad_batch(pb::gameplay_command::Kind::SeedBlight(
        pb::GameplaySeedBlight {
            source: 1,
            cell_x: i64::from(i32::MIN),
            cell_y: i64::from(i32::MAX),
        },
    ));
    let (_, decoded) = decode_commands(&good).unwrap();
    assert_eq!(
        decoded[0].kind,
        GameplayCommandKind::SeedBlight {
            source: entity_from_raw(1),
            cell_x: i32::MIN,
            cell_y: i32::MAX,
        }
    );
    // 全部 5 个合法码分别还原为对应枚举值，证明拒绝仅来自码本身非法。
    for (code, condition) in [
        (0u32, RegenCondition::None),
        (1, RegenCondition::Always),
        (2, RegenCondition::Blight),
        (3, RegenCondition::Day),
        (4, RegenCondition::Night),
    ] {
        let good = p9_bad_batch(pb::gameplay_command::Kind::SetRegenCondition(
            pb::GameplaySetRegenCondition {
                unit: 1,
                condition: code,
            },
        ));
        let (_, decoded) = decode_commands(&good).unwrap();
        assert_eq!(
            decoded[0].kind,
            GameplayCommandKind::SetRegenCondition {
                unit: entity_from_raw(1),
                condition,
            }
        );
    }
}

#[test]
fn p9_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    // 十三个新消息与定宽字段；EntityId 用 uint64、坐标 / 恢复量用 int64、
    // 衰减帧数 / 回血条件稳定码用 uint32、开关用 bool。
    for message in [
        "message GameplaySeedBlight {",
        "message GameplayRaiseCorpse {",
        "message GameplayConsumeCorpse {",
        "message GameplayHauntGoldMine {",
        "message GameplayEntangleGoldMine {",
        "message GameplaySetAncientRoot {",
        "message GameplayBindMoonWell {",
        "message GameplaySetStealth {",
        "message GameplayRegisterDetector {",
        "message GameplaySetNightCloak {",
        "message GameplayMarkSightBlocker {",
        "message GameplaySetCreepSleep {",
        "message GameplaySetRegenCondition {",
    ] {
        assert!(schema.contains(message), "missing {message}");
    }
    assert!(schema.contains("uint64 source = 1;"));
    assert!(schema.contains("int64 cell_x = 2;"));
    assert!(schema.contains("int64 cell_y = 3;"));
    assert!(schema.contains("uint32 decay_frames = 2;"));
    assert!(schema.contains("int64 restore = 2;"));
    assert!(schema.contains("uint32 condition = 2;"));
    // 只追加：reserved 14 to 32 原样保留、tag 46–58 各唯一、
    // P11 / P18 / v31 / v32 依次只追加到 tag 66，之后 tag 67 仍留空。
    assert!(schema.contains("reserved 14 to 32;"));
    for (name, tag) in [
        ("seed_blight", 46),
        ("raise_corpse", 47),
        ("consume_corpse", 48),
        ("haunt_gold_mine", 49),
        ("entangle_gold_mine", 50),
        ("set_ancient_root", 51),
        ("bind_moon_well", 52),
        ("set_stealth", 53),
        ("register_detector", 54),
        ("set_night_cloak", 55),
        ("mark_sight_blocker", 56),
        ("set_creep_sleep", 57),
        ("set_regen_condition", 58),
    ] {
        assert_eq!(
            schema.matches(&format!("= {tag};")).count(),
            1,
            "tag {tag} ({name}) must be appended exactly once"
        );
    }
    // PROTOCOL_VERSION 32 只追加 tag 66；顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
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
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
}

#[test]
fn all_thirty_six_gameplay_kinds_roundtrip() {
    let mut gameplay = sample_gameplay();
    gameplay.extend(sample_p9_gameplay());
    assert_eq!(gameplay.len(), 36, "sample must cover every gameplay kind");
    let bytes = encode_commands(&[], &gameplay).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        bytes,
        "36 kinds must stay canonical"
    );
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn p11_five_variants_roundtrip_is_canonical() {
    let gameplay = sample_p11_gameplay();
    assert_eq!(gameplay.len(), 5, "sample must cover all 5 new kinds");
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    // 逐条单独往返，避免批量编码掩盖某个变体的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 59–63 / wire 2 的 key varint：
/// 59=474->[0xda,0x03]，60=482->[0xe2,0x03]，61=490->[0xea,0x03]，
/// 62=498->[0xf2,0x03]，63=506->[0xfa,0x03]。
#[test]
fn p11_variants_use_wire_tags_59_to_63() {
    let gameplay = sample_p11_gameplay();
    let keys: [[u8; 2]; 5] = [
        [0xda, 0x03],
        [0xe2, 0x03],
        [0xea, 0x03],
        [0xf2, 0x03],
        [0xfa, 0x03],
    ];
    for (command, key) in gameplay.iter().zip(keys.iter()) {
        let bytes = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        assert!(
            bytes.windows(2).any(|w| w == &key[..]),
            "variant {:?} must be encoded on its own tag",
            command.kind
        );
        // 解码能还原为同一变体，证明 tag 未被错放 / 复用。
        let (_, decoded) = decode_commands(&bytes).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].kind, command.kind);
    }
}

#[test]
fn p11_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    // 五个新消息与定宽字段：EntityId 用 uint64、DefId 用 uint32、
    // 点 / 范围 / 方向坐标、半径与方向向量用 int64。
    for message in [
        "message GameplayCastPoint {",
        "message GameplayCastArea {",
        "message GameplayCastDirection {",
        "message GameplayLearnAbility {",
        "message GameplayLevelUpHero {",
    ] {
        assert!(schema.contains(message), "missing {message}");
    }
    assert!(schema.contains("uint64 caster = 1;"));
    assert!(schema.contains("uint32 ability = 2;"));
    assert!(schema.contains("int64 x = 3;"));
    assert!(schema.contains("int64 y = 4;"));
    assert!(schema.contains("int64 radius_raw = 5;"));
    assert!(schema.contains("int64 dx = 3;"));
    assert!(schema.contains("int64 dy = 4;"));
    assert!(schema.contains("uint64 hero = 1;"));
    // EffectDef 字段编号与 reserved 4 to 8 保持不动（P11 只沿用
    // effect_kind 的 uint32 承载 0–12 稳定码，不改字段编号）。
    assert!(schema.contains("uint32 effect_kind = 1;"));
    assert!(schema.contains("int64 amount = 2;"));
    assert!(schema.contains("reserved 4 to 8;"));
    // 只追加：reserved 14 to 32 原样保留、tag 59–63 各唯一、v32 追加 tag 66 后 tag 67 留空。
    assert!(schema.contains("reserved 14 to 32;"));
    for (name, tag) in [
        ("cast_point", 59),
        ("cast_area", 60),
        ("cast_direction", 61),
        ("learn_ability", 62),
        ("level_up_hero", 63),
    ] {
        assert_eq!(
            schema.matches(&format!("= {tag};")).count(),
            1,
            "tag {tag} ({name}) must be appended exactly once"
        );
    }
    // PROTOCOL_VERSION 32 只追加 tag 66；顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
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
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
}

#[test]
fn reserved_tag_rejects_p11_payload() {
    let payload = cast_point_payload(91, 10, -7, 9);
    // 缺陷态：把 CastPoint 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 59 必须成功解码为 CastPoint。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(59, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::CastPoint {
            caster: entity_from_raw(91),
            ability: 10,
            x: -7,
            y: 9,
        }
    );
}

#[test]
fn p11_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_p11_gameplay();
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
fn all_forty_one_gameplay_kinds_roundtrip() {
    // 双向穷尽映射一一对应：既有 36 变体逐字节不变 + 新增 5 变体往返一致。
    let mut gameplay = sample_gameplay();
    gameplay.extend(sample_p9_gameplay());
    gameplay.extend(sample_p11_gameplay());
    assert_eq!(gameplay.len(), 41, "sample must cover every gameplay kind");
    let bytes = encode_commands(&[], &gameplay).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        bytes,
        "41 kinds must stay canonical"
    );
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn p18_buyback_hero_roundtrip_is_canonical() {
    let gameplay = sample_p18_gameplay();
    let first = encode_commands(&[], &gameplay).unwrap();
    let second = encode_commands(&[], &gameplay).unwrap();
    assert_eq!(first, second, "two encodes must be byte-identical");
    let (commands, decoded) = decode_commands(&first).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        first,
        "decode -> encode must be canonical"
    );
    // 逐条单独往返，避免批量编码掩盖某个字段的歧义映射。
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

/// tag 64 / wire 2 的 key varint：(64<<3)|2 = 514 -> [0x82,0x04]。
#[test]
fn p18_variant_uses_wire_tag_64() {
    let sample = sample_p18_gameplay();
    let bytes = encode_commands(&[], &sample[..1]).unwrap();
    assert!(
        bytes.windows(2).any(|w| w == &[0x82, 0x04][..]),
        "BuybackHero must be encoded on tag 64"
    );
    // 反向断言：绝不误编码到既有 tag 63（LevelUpHero）的 wire key。
    assert!(
        !bytes.windows(2).any(|w| w == &[0xfa, 0x03][..]),
        "BuybackHero must not reuse tag 63"
    );
    let (_, decoded) = decode_commands(&bytes).unwrap();
    assert_eq!(decoded.len(), 1);
    assert_eq!(decoded[0].kind, sample[0].kind);
}

#[test]
fn p18_schema_keeps_canonical_constraints() {
    let schema = include_str!("../proto/w3net.proto");
    assert!(schema.contains("message GameplayBuybackHero {"));
    assert!(schema.contains("GameplayBuybackHero buyback_hero = 64;"));
    assert!(schema.contains("uint64 hero = 1;"));
    assert!(schema.contains("uint64 tavern = 2;"));
    assert!(schema.contains("reserved 3 to 8;"));
    assert!(schema.contains("reserved 14 to 32;"));
    assert_eq!(
        schema.matches("= 64;").count(),
        1,
        "tag 64 must be appended exactly once"
    );
    // 只追加：顶点由 65 追加到 66，之后下一个 tag 67 仍留空。
    // PROTOCOL_VERSION 32 只追加 tag 66；顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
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
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
}

#[test]
fn p18_unknown_fields_are_dropped_not_echoed() {
    let gameplay = sample_p18_gameplay();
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
fn p18_non_canonical_varint_is_rejected_and_never_echoed() {
    let payload = buyback_hero_payload(30, 31);
    // 溢出型非规范 varint（10 个以上 continuation 字节）：明确转成 Malformed。
    let mut overlong_cmd = vec![0x08];
    overlong_cmd.extend_from_slice(&[0x80u8; 11]);
    overlong_cmd.push(0x00);
    overlong_cmd.extend(field_varint(2, 1)); // player_id = 1
    overlong_cmd.extend(field_varint(3, 1)); // sequence = 1
    overlong_cmd.extend(field_bytes(64, &payload));
    assert!(matches!(
        decode_commands(&command_batch_with_gameplay(overlong_cmd)),
        Err(NetError::Malformed(_))
    ));

    // overlong 但可解码的 varint：解码 -> 再编码产出规范最短字节，
    // 绝不回显非规范字节（ADR 0005 §3 canonical 往返约束）。
    let mut non_canonical = vec![0x08];
    non_canonical.extend_from_slice(&[0x81, 0x00]); // execute_frame = 1（overlong）
    non_canonical.extend(field_varint(2, 1));
    non_canonical.extend(field_varint(3, 1));
    non_canonical.extend(field_bytes(64, &payload));
    let bytes = command_batch_with_gameplay(non_canonical);
    let (commands, gameplay) = decode_commands(&bytes).unwrap();
    assert_eq!(gameplay.len(), 1);
    assert!(matches!(
        gameplay[0].kind,
        GameplayCommandKind::BuybackHero { .. }
    ));
    let reencoded = encode_commands(&commands, &gameplay).unwrap();
    assert_ne!(reencoded, bytes, "non-canonical bytes must not be echoed");
    assert!(
        reencoded.windows(2).any(|w| w == &[0x08, 0x01][..]),
        "re-encode must use minimal varint for execute_frame=1"
    );
    assert!(
        !reencoded.windows(3).any(|w| w == &[0x08, 0x81, 0x00][..]),
        "overlong varint must not survive re-encode"
    );
}

#[test]
fn reserved_tag_rejects_p18_buyback_hero_payload() {
    let payload = buyback_hero_payload(30, 31);
    // 缺陷态：把 BuybackHero 载荷错放进 reserved 14 to 32 段的 tag 14 / 32。
    // prost 视作 unknown field 丢弃，kind 变 None，解码显式返回 Malformed。
    for tag in [14, 32] {
        let defect = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(tag, &payload));
        assert!(
            matches!(decode_commands(&defect), Err(NetError::Malformed(_))),
            "reserved tag must be rejected: tag={tag}"
        );
    }
    // 元断言防退化：同一载荷改回规范 tag 64 必须成功解码为 BuybackHero。
    let good = command_batch_with_gameplay(gameplay_command_with_p8_5d_tag(64, &payload));
    let (commands, gameplay) = decode_commands(&good).unwrap();
    assert!(commands.is_empty());
    assert_eq!(gameplay.len(), 1);
    assert_eq!(
        gameplay[0].kind,
        GameplayCommandKind::BuybackHero {
            hero: entity_from_raw(30),
            tavern: entity_from_raw(31),
        }
    );
}

#[test]
fn p18_none_entities_carried_faithfully_and_rejected_by_core() {
    use crate::frame::apply_frame;
    // 线格式层忠实传输 0 值（EntityId::NONE），不猜测、不回退；
    // 语义合法性（hero / tavern 非 NONE）由权威提交入口 apply_frame 承担。
    let command = GameplayCommand::new(
        Frame::new(0),
        1,
        1,
        GameplayCommandKind::BuybackHero {
            hero: entity_from_raw(0),
            tavern: entity_from_raw(31),
        },
    );
    let bytes = encode_commands(&[], &[command]).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_eq!(decoded.len(), 1);
    assert_eq!(
        decoded[0].kind, command.kind,
        "wire must carry zero ids faithfully, never coerce them"
    );
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        bytes,
        "decode -> encode must stay canonical for zero ids"
    );
    let mut sim = seed_test_match();
    let before = sim.read_view().tick;
    assert!(
        matches!(
            apply_frame(&mut sim, &[], &decoded),
            Err(NetError::Session(_))
        ),
        "NONE entity must be rejected by authoritative submit path"
    );
    assert_eq!(sim.read_view().tick, before, "rejection must not step");
}

#[test]
fn all_forty_four_gameplay_kinds_roundtrip() {
    // 双向穷尽映射一一对应：既有 43 变体 + v32 新增 HarvestLumber 往返一致。
    // 形态①反例元断言：若 `to_pb_gameplay_kind` 漏接 Build / HarvestLumber
    // 会 panic（分组映射的 expect），若 `from_pb_gameplay_kind` 漏接 /
    // 错接则 `assert_gameplay_eq` 判红；缺陷态必失败、修复态必通过。
    let mut gameplay = sample_gameplay();
    gameplay.extend(sample_p9_gameplay());
    gameplay.extend(sample_p11_gameplay());
    gameplay.extend(sample_p18_gameplay()[..1].to_vec());
    gameplay.extend(sample_build_gameplay()[..1].to_vec());
    gameplay.extend(sample_harvest_lumber_gameplay()[..1].to_vec());
    assert_eq!(gameplay.len(), 44, "sample must cover every gameplay kind");
    let bytes = encode_commands(&[], &gameplay).unwrap();
    let (commands, decoded) = decode_commands(&bytes).unwrap();
    assert!(commands.is_empty());
    assert_gameplay_eq(&decoded, &gameplay);
    assert_eq!(
        encode_commands(&commands, &decoded).unwrap(),
        bytes,
        "44 kinds must stay canonical"
    );
    for command in &gameplay {
        let one = encode_commands(&[], std::slice::from_ref(command)).unwrap();
        let (_, one_decoded) = decode_commands(&one).unwrap();
        assert_gameplay_eq(&one_decoded, std::slice::from_ref(command));
    }
}

#[test]
fn adding_tag_64_does_not_change_existing_forty_one_wire_bytes() {
    // 以生成的 pb 类型解码两个批：仅含既有 41 变体 vs 既有 41 + 新变体。
    // 取出内层 GameplayCommandBatch 字节，断言后者以前者完整前缀开头，
    // 证明新增 tag 64 不改动任何既有变体的逐字节编码（ADR 0005 §3）。
    let mut existing = sample_gameplay();
    existing.extend(sample_p9_gameplay());
    existing.extend(sample_p11_gameplay());
    assert_eq!(existing.len(), 41);
    let mut with_new = existing.clone();
    with_new.extend(sample_p18_gameplay()[..1].to_vec());

    let existing_bytes = encode_commands(&[], &existing).unwrap();
    let with_new_bytes = encode_commands(&[], &with_new).unwrap();
    let pb_existing = pb::CommandBatch::decode(existing_bytes.as_slice()).unwrap();
    let pb_with_new = pb::CommandBatch::decode(with_new_bytes.as_slice()).unwrap();
    let inner_existing = pb_existing.gameplay.unwrap().encode_to_vec();
    let inner_with_new = pb_with_new.gameplay.unwrap().encode_to_vec();
    assert!(
        inner_with_new.starts_with(&inner_existing),
        "existing 41 variant wire bytes must be unchanged"
    );
    // 新变体确实追加在其后，且解码还原为 BuybackHero。
    let (_, decoded) = decode_commands(&with_new_bytes).unwrap();
    assert_eq!(decoded.len(), 42);
    assert!(matches!(
        decoded[41].kind,
        GameplayCommandKind::BuybackHero { .. }
    ));
}

#[test]
fn two_instances_batched_client_and_replay_match_frame_by_frame() {
    use crate::frame::{FrameScheduler, apply_frame};

    // 8 帧命令脚本全部经线格式往返，联机 / 回放拿到同一命令序列。
    let wire: Vec<Vec<u8>> = (0..P9_FRAMES)
        .map(|frame| {
            let (commands, gameplay) = p9_script(frame);
            encode_commands(&commands, &gameplay).unwrap()
        })
        .collect();
    let decoded: Vec<(Vec<Command>, Vec<GameplayCommand>)> = wire
        .iter()
        .map(|bytes| decode_commands(bytes).unwrap())
        .collect();
    // 线格式只传玩家输入命令，MUST NOT 含游戏状态 / fog 可见性。
    let schema = include_str!("../proto/w3net.proto");
    for forbidden in [
        "message Snapshot",
        "message WorldState",
        "fog_visibility",
        "state_hash",
    ] {
        assert!(
            !schema.contains(forbidden),
            "wire must not carry state: {forbidden}"
        );
    }
    for (frame, (commands, gameplay)) in decoded.iter().enumerate() {
        assert_eq!(commands.len(), 1);
        assert_eq!(gameplay.len(), 1);
        assert_eq!(commands[0].execute_frame.value(), frame as u64);
        assert_eq!(gameplay[0].execute_frame.value(), frame as u64);
    }

    // 一端逐帧推进：逐帧记录状态哈希与完整快照字节。
    let mut hashes_a = Vec::new();
    let mut snapshots_a = Vec::new();
    let mut a = p9_test_match();
    for (commands, gameplay) in &decoded {
        hashes_a.push(apply_frame(&mut a, commands, gameplay).unwrap());
        snapshots_a.push(a.capture_snapshot());
    }
    for pair in hashes_a.windows(2) {
        assert_ne!(pair[0], pair[1], "simulation must advance every frame");
    }

    // 另一端一次收齐 8 帧，再按帧序逐帧应用；到达顺序不决定执行顺序。
    let mut scheduler = FrameScheduler::new(0, 2);
    scheduler.offer(
        decoded
            .iter()
            .enumerate()
            .map(|(frame, (commands, gameplay))| FrameCommands {
                frame: frame as u64,
                commands: commands.clone(),
                gameplay: gameplay.clone(),
            }),
    );
    let mut b = p9_test_match();
    let mut hashes_b = Vec::new();
    for index in 0..P9_FRAMES as usize {
        let ready = scheduler
            .take_ready()
            .expect("batched end must have every frame");
        hashes_b.push(apply_frame(&mut b, &ready.commands, &ready.gameplay).unwrap());
        let snap_b = b.capture_snapshot();
        assert_eq!(
            snap_b, snapshots_a[index],
            "capture_snapshot must match frame by frame"
        );
        assert_eq!(
            format!("{snap_b:?}").as_bytes(),
            format!("{:?}", snapshots_a[index]).as_bytes(),
            "snapshot bytes must match frame by frame"
        );
    }
    assert_eq!(hashes_a, hashes_b, "state hash must match every frame");
    assert_eq!(a.compute_state_hash(), b.compute_state_hash());
    assert_eq!(a.first_difference(&b), None);
    assert_eq!(a.read_view().tick, P9_FRAMES, "step count unchanged");
    assert_eq!(b.read_view().tick, P9_FRAMES, "step count unchanged");

    // 回放：同一命令序列 + 同一冻结定义哈希 / 内容哈希重建，逐帧哈希一致。
    let baseline = p9_test_match().capture_snapshot();
    assert_eq!(baseline.version, 33, "SNAPSHOT_VERSION must be 33");
    assert_eq!(baseline.sim_version, 33, "SIM_VERSION must be 33");
    let mut replay = p9_test_match();
    for (index, (commands, gameplay)) in decoded.iter().enumerate() {
        let hash = apply_frame(&mut replay, commands, gameplay).unwrap();
        assert_eq!(
            hash, hashes_a[index],
            "replay frame hash must match original"
        );
        let snap = replay.capture_snapshot();
        assert_eq!(snap, snapshots_a[index]);
        assert_eq!(
            snap.defs_hash, baseline.defs_hash,
            "frozen defs hash must match"
        );
        assert_eq!(
            snap.content_hash, baseline.content_hash,
            "content hash must match"
        );
    }
    assert_eq!(replay.first_difference(&a), None);

    // 当前版本快照恢复后逐帧哈希一致，恢复后再推进一帧仍与权威实例一致。
    let world = w3_core::StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap());
    let mut restored = w3_core::RtsMatch::restore_snapshot(
        snapshots_a.last().unwrap().clone(),
        world,
        baseline.content_hash,
    )
    .unwrap();
    assert_eq!(restored.compute_state_hash(), a.compute_state_hash());
    assert_eq!(restored.first_difference(&a), None);
    let (commands, gameplay) = p9_script(P9_FRAMES);
    let (commands, gameplay) =
        decode_commands(&encode_commands(&commands, &gameplay).unwrap()).unwrap();
    let hash_a = apply_frame(&mut a, &commands, &gameplay).unwrap();
    let hash_restored = apply_frame(&mut restored, &commands, &gameplay).unwrap();
    assert_eq!(
        hash_a, hash_restored,
        "restored match must advance identically"
    );
    assert_eq!(restored.first_difference(&a), None);
}
