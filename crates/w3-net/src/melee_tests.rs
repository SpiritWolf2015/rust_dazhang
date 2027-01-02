//! `melee` 模块的单元测试：canonical 控制载荷、角色 / 摘要 / 命令校验。

use super::*;
use crate::packet::{Packet, PacketKind, parse_welcome};
use crate::transport::Endpoint;
use w3_core::{MatchConfig, RtsMatch, SimFixed, StaticWorld};

fn spawn(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(
        Frame::new(frame),
        player,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_raw(65536),
            y: SimFixed::from_raw(131072),
            hp: 100,
            speed: SimFixed::from_raw(196608),
            attack_damage: 10,
            attack_range: SimFixed::from_raw(655360),
            unit_def: 0,
            facing: 0,
        },
    )
}

fn noop(frame: u64, player: u8, sequence: u32) -> Command {
    Command::new(Frame::new(frame), player, sequence, CommandKind::Noop)
}

fn set_ai(frame: u64, player: u8, sequence: u32, enabled: bool) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        player,
        sequence,
        GameplayCommandKind::SetAi { enabled },
    )
}

fn cast(frame: u64, player: u8, sequence: u32) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        player,
        sequence,
        GameplayCommandKind::Cast {
            caster: w3_core::EntityId::new(1).unwrap(),
            ability: 7,
            target: w3_core::EntityId::new(2).unwrap(),
        },
    )
}

fn opening(config: MeleeConfig) -> MeleeOpening {
    // 开局批的 SetAi 数由冻结 AI 目标表稳定推导：0 真人两条、1 真人一条、
    // 2 真人零条；既有 1|2 夹具字节不变。
    let gameplay = config
        .ai_targets()
        .iter()
        .enumerate()
        .map(|(index, &seat)| set_ai(0, seat, index as u32 + 1, true))
        .collect::<Vec<_>>();
    let batch = canonical_opening_batch(&[spawn(0, 1, 1), spawn(0, 2, 2)], &gameplay).unwrap();
    MeleeOpening::new(0x1111, 0x2222, 42, config, batch).unwrap()
}

#[test]
fn config_accepts_zero_one_or_two_humans_and_freezes_roles() {
    let zero = MeleeConfig::new(0).unwrap();
    assert_eq!(zero.mode, MELEE_MODE);
    assert_eq!(zero.human_count, 0);
    assert_eq!(zero.seats, vec![1, 2]);
    assert_eq!(zero.roles, vec![SeatRole::Ai, SeatRole::Ai]);
    assert_eq!(zero.ai_target(), None);
    assert_eq!(zero.ai_targets(), vec![1, 2]);
    assert!(zero.is_observer(OBSERVER_SEAT));
    assert!(!zero.is_observer(1));
    assert!(!zero.is_human(1) && !zero.is_human(2) && !zero.is_human(OBSERVER_SEAT));
    assert!(zero.validate().is_ok());
    assert!(MeleeConfig::new(3).is_err());
    assert!(MeleeConfig::new(255).is_err());
    let one = MeleeConfig::new(1).unwrap();
    assert_eq!(one.seats, vec![1, 2]);
    assert_eq!(one.roles, vec![SeatRole::Human, SeatRole::Ai]);
    assert_eq!(one.ai_target(), Some(2));
    assert_eq!(one.ai_targets(), vec![2]);
    let two = MeleeConfig::new(2).unwrap();
    assert_eq!(two.roles, vec![SeatRole::Human, SeatRole::Human]);
    assert_eq!(two.ai_target(), None);
    assert!(two.ai_targets().is_empty());
    assert!(one.validate().is_ok());
    assert!(two.validate().is_ok());
}

/// 形态①反例元断言：缺表 / 重复 / 错序 / 越权回落 / 伪造席位都必须
/// 在 `validate()` 显式失败，且摘要随之改变；合法 0 真人描述符恒通过。
#[test]
fn zero_human_descriptor_rejects_missing_duplicate_reordered_forged_tables() {
    let base = MeleeConfig::new(0).unwrap();
    assert!(base.validate().is_ok());
    // 缺陷态描述符无法经 `MeleeOpening::new`，直接构造同结构摘要输入验红。
    let digest_of = |config: &MeleeConfig| -> u64 {
        MeleeOpening {
            defs_hash: 0x1111,
            content_hash: 0x2222,
            seed: 42,
            config: config.clone(),
            batch: canonical_opening_batch(&[spawn(0, 1, 1), spawn(0, 2, 2)], &[]).unwrap(),
        }
        .digest()
    };
    let digest = digest_of(&base);
    let mut cases: Vec<(&str, MeleeConfig)> = Vec::new();
    let mut missing = base.clone();
    missing.roles.pop();
    cases.push(("missing role table", missing));
    let mut duplicate = base.clone();
    duplicate.seats.push(1);
    duplicate.roles.push(SeatRole::Ai);
    cases.push(("duplicate seat", duplicate));
    let mut reordered = base.clone();
    reordered.seats.reverse();
    cases.push(("reordered seats", reordered));
    let mut escalated = base.clone();
    escalated.roles[0] = SeatRole::Human;
    cases.push(("escalated human role", escalated));
    let mut forged = base.clone();
    forged.seats[1] = 9;
    cases.push(("forged seat", forged));
    for (label, candidate) in cases {
        assert!(
            candidate.validate().is_err(),
            "defect must fail: case={label}"
        );
        assert_ne!(
            digest_of(&candidate),
            digest,
            "defect must change digest: case={label}"
        );
    }
    assert_eq!(digest_of(&base), digest, "canonical digest is stable");
}

#[test]
fn config_rejects_wrong_mode_or_role_table() {
    let mut config = MeleeConfig::new(1).unwrap();
    config.mode = 99;
    assert!(matches!(config.validate(), Err(NetError::Session(_))));
    let mut config = MeleeConfig::new(1).unwrap();
    config.roles[1] = SeatRole::Human;
    assert!(matches!(config.validate(), Err(NetError::Session(_))));
}

#[test]
fn melee_hello_payload_is_canonical_and_ordinary_hello_stays_empty() {
    assert_eq!(
        parse_melee_hello(&payload_melee_hello(MELEE_MODE)).unwrap(),
        MELEE_MODE
    );
    let first = payload_melee_hello(MELEE_MODE);
    assert_eq!(first, payload_melee_hello(MELEE_MODE));
    assert_eq!(parse_melee_hello(&first).unwrap(), MELEE_MODE);
    // 普通 Hello 仍是空载荷，Melee Hello 是新增消息而不是改写旧包。
    let ordinary = Packet::new(PacketKind::Hello, 0, 0, 0, vec![]);
    assert!(ordinary.payload.is_empty());
    let melee = Packet::new(PacketKind::Hello, 0, 0, 0, first);
    assert!(!melee.payload.is_empty());
    assert_eq!(PacketKind::Ready.tag(), 10, "next unused packet kind");
}

#[test]
fn welcome_descriptor_roundtrip_keeps_tags_and_freezes_roles() {
    let one = MeleeConfig::new(1).unwrap();
    let bytes = payload_welcome_melee(1, 0, &one).unwrap();
    let (player, frame, config) = parse_welcome_melee(&bytes).unwrap();
    assert_eq!((player, frame), (1, 0));
    assert_eq!(config, Some(one));
    // 既有 Welcome tag 1 / 2 的解析语义不变。
    assert_eq!(parse_welcome(&bytes).unwrap(), (1, 0));
    let ordinary = crate::packet::payload_welcome(2, 7);
    assert_eq!(parse_welcome_melee(&ordinary).unwrap(), (2, 7, None));
    let schema = include_str!("proto/w3net.proto");
    assert!(schema.contains("reserved 3 to 6;"));
    assert!(schema.contains("MeleeDescriptor melee = 7;"));
    assert!(schema.contains("message MeleeReady"));
    assert!(schema.contains("message MeleeHello"));
}

#[test]
fn welcome_with_conflicting_descriptor_is_rejected() {
    let config = MeleeConfig::new(2).unwrap();
    // 合法描述符的席位表 / 角色表由 `MeleeConfig::new` 冻结派生。
    let bytes = payload_welcome_melee(1, 0, &config).unwrap();
    assert!(
        parse_welcome_melee(&bytes)
            .unwrap()
            .2
            .unwrap()
            .validate()
            .is_ok()
    );
    // 非法模式码：描述符校验必须明确失败，不静默按普通 Welcome 处理。
    let wrong_mode = pb::Welcome {
        player_id: 1,
        current_frame: 0,
        melee: Some(pb::MeleeDescriptor {
            mode: 9,
            player_count: 2,
            seats: vec![1, 2],
            roles: vec![ROLE_HUMAN, ROLE_HUMAN],
        }),
    }
    .encode_to_vec();
    assert!(matches!(
        parse_welcome_melee(&wrong_mode).and_then(|(_, _, c)| c.unwrap().validate()),
        Err(_)
    ));
    // 角色表与真人数冲突时也必须失败。
    let wrong_roles = pb::Welcome {
        player_id: 1,
        current_frame: 0,
        melee: Some(pb::MeleeDescriptor {
            mode: MELEE_MODE,
            player_count: 1,
            seats: vec![1, 2],
            roles: vec![ROLE_HUMAN, ROLE_HUMAN],
        }),
    }
    .encode_to_vec();
    assert!(
        parse_welcome_melee(&wrong_roles)
            .unwrap()
            .2
            .unwrap()
            .validate()
            .is_err()
    );
}

#[test]
fn ready_claim_roundtrip_and_digest_consistency() {
    let config = MeleeConfig::new(1).unwrap();
    let claim = ReadyClaim::new(1, opening(config)).unwrap();
    let bytes = payload_ready(&claim).unwrap();
    assert_eq!(payload_ready(&claim).unwrap(), bytes, "canonical re-encode");
    assert_eq!(parse_ready(&bytes).unwrap(), claim);
    let mut wrong = claim.clone();
    wrong.digest ^= 0xff;
    assert!(matches!(wrong.validate(), Err(NetError::Session(_))));
    let mut wrong = claim.clone();
    wrong.opening.seed += 1;
    assert!(matches!(payload_ready(&wrong), Err(NetError::Session(_))));
}

#[test]
fn digest_changes_with_every_frozen_field() {
    let config = MeleeConfig::new(1).unwrap();
    let base = opening(config.clone());
    let digest = base.digest();
    assert_eq!(digest, fnv1a64(&base.digest_input()));
    let mut other = base.clone();
    other.defs_hash ^= 1;
    assert_ne!(other.digest(), digest);
    let mut other = base.clone();
    other.content_hash ^= 1;
    assert_ne!(other.digest(), digest);
    let mut other = base.clone();
    other.seed += 1;
    assert_ne!(other.digest(), digest);
    let mut other = base.clone();
    other.config = MeleeConfig::new(2).unwrap();
    assert_ne!(other.digest(), digest);
    let mut other = base.clone();
    other.batch = canonical_opening_batch(&[spawn(0, 1, 1)], &[set_ai(0, 2, 1, true)]).unwrap();
    assert_ne!(other.digest(), digest);
}

#[test]
fn single_packet_budget_is_explicit_and_small_batches_pass() {
    let batch = canonical_opening_batch(&[spawn(0, 1, 1)], &[]).unwrap();
    assert!(check_single_packet_budget(batch.len()).is_ok());
    assert!(matches!(
        check_single_packet_budget(MAX_OPENING_PAYLOAD + 1),
        Err(NetError::Malformed(_))
    ));
    assert!(matches!(
        canonical_opening_batch(&vec![noop(0, 1, 1); MAX_OPENING_PAYLOAD], &[]),
        Err(_)
    ));
}

#[test]
fn opening_batch_is_canonical_regardless_of_arrival_order() {
    let cmds = vec![spawn(0, 2, 2), spawn(0, 1, 1)];
    let play = vec![set_ai(0, 2, 9, true), set_ai(0, 2, 3, true)];
    let a = canonical_opening_batch(&cmds, &play).unwrap();
    let b = canonical_opening_batch(&cmds[..], &play[..]).unwrap();
    assert_eq!(a, b);
    let reversed = canonical_opening_batch(
        &[cmds[1].clone(), cmds[0].clone()],
        &[play[1].clone(), play[0].clone()],
    )
    .unwrap();
    assert_eq!(a, reversed, "stable sort eliminates arrival order");
}

#[test]
fn opening_batch_accepts_only_placement_and_role_legal_set_ai() {
    let ai = MeleeConfig::new(1).unwrap();
    let batch = opening(ai.clone()).batch;
    let (commands, gameplay) = validate_opening_batch(&batch, &ai).unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(gameplay.len(), 1);

    // 常规操作混入开局批。
    let bad = canonical_opening_batch(&[noop(0, 1, 1)], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    // 错目标 / 错角色 / 双真人开 AI / 缺 SetAi。
    let bad = canonical_opening_batch(&[spawn(0, 1, 1)], &[set_ai(0, 1, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    let bad = canonical_opening_batch(&[spawn(0, 1, 1)], &[]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    let two = MeleeConfig::new(2).unwrap();
    let batch = opening(two.clone()).batch;
    assert!(validate_opening_batch(&batch, &two).is_ok());
    let bad = canonical_opening_batch(&[spawn(0, 1, 1)], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &two).is_err());
    // 错帧号。
    let bad = canonical_opening_batch(&[spawn(1, 1, 1)], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    // P26 接纳范围收缩：障碍与安装类命令不属于开局实体 / 可玩预放。
    let obstacle = Command::new(
        Frame::new(0),
        1,
        3,
        CommandKind::SetObstacle {
            id: 9,
            x: -1,
            y: 2,
            w: 3,
            h: 4,
        },
    );
    let bad =
        canonical_opening_batch(&[spawn(0, 1, 1), obstacle], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    let removal = Command::new(Frame::new(0), 1, 3, CommandKind::RemoveObstacle { id: 9 });
    let bad =
        canonical_opening_batch(&[spawn(0, 1, 1), removal], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    let wave = GameplayCommand::new(
        Frame::new(0),
        1,
        2,
        GameplayCommandKind::SpawnWave { id: 1, period: 2 },
    );
    let bad = canonical_opening_batch(&[spawn(0, 1, 1)], &[set_ai(0, 2, 1, true), wave]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    // 非法席（既非角色表席位也非中立）仍明确拒绝。
    let bad = canonical_opening_batch(&[spawn(0, 9, 3)], &[set_ai(0, 2, 1, true)]).unwrap();
    assert!(validate_opening_batch(&bad, &ai).is_err());
    // 中立归属与席位映射保留。
    let neutral = canonical_opening_batch(&[spawn(0, w3_core::NEUTRAL_OWNER, 3)], &[]).unwrap();
    assert_eq!(
        validate_opening_batch(&neutral, &MeleeConfig::new(2).unwrap())
            .unwrap()
            .0
            .len(),
        1
    );
}

/// P26 / 2.1：v19 只追加修订记录注释，schema 一字不动；控制载荷 canonical
/// 往返成立、unknown fields 丢弃不回显，帧头与 budget 常量不退化。
/// PROTOCOL_VERSION 35（采集往返权威态 `LumberWorker` / `LumberPhase`，旧 v34 明确拒绝）。
#[test]
fn version_nineteen_schema_is_unchanged_and_control_payloads_are_canonical() {
    assert_eq!(crate::packet::PROTOCOL_VERSION, 35);
    assert_eq!(crate::packet::HEADER_LEN, 25);
    assert_eq!(MAX_OPENING_PAYLOAD, 1175);
    assert_eq!(MAX_UDP_PACKET_BYTES, 1200);
    let schema = include_str!("proto/w3net.proto");
    assert_eq!(schema.matches("PROTOCOL_VERSION 19（P26").count(), 1);
    assert_eq!(
        schema.matches("PROTOCOL_VERSION 20（开局权威朝向").count(),
        1
    );
    assert!(schema.contains("MeleeDescriptor melee = 7;"));
    assert!(schema.contains("bytes opening_batch = 7;"));
    assert!(schema.contains("reserved 10 to 16;"));
    assert!(schema.contains("reserved 14 to 32;"));
    // PROTOCOL_VERSION 35 不新增 proto tag，顶点之后下一个 tag 67 仍留空。
    assert!(schema.contains("GameplayBuild build = 65;"));
    assert!(schema.contains("GameplayHarvestLumber harvest_lumber = 66;"));
    assert!(!schema.contains("= 67;"));
    for line in schema.lines() {
        let code = line.split("//").next().unwrap_or("");
        for forbidden in ["map<", "float", "double"] {
            assert!(
                !code.contains(forbidden),
                "forbidden={forbidden} line={line}"
            );
        }
    }
    let config = MeleeConfig::new(2).unwrap();
    let claim = ReadyClaim::new(1, opening(config.clone())).unwrap();
    let bytes = payload_ready(&claim).unwrap();
    assert_eq!(bytes, payload_ready(&claim).unwrap());
    assert_eq!(parse_ready(&bytes).unwrap(), claim);
    assert_eq!(
        payload_ready(&parse_ready(&bytes).unwrap()).unwrap(),
        bytes,
        "decode -> encode canonical"
    );
    let mut with_unknown = bytes.clone();
    with_unknown.extend_from_slice(&[0xa0, 0x06, 0x7f]);
    assert_eq!(
        payload_ready(&parse_ready(&with_unknown).unwrap()).unwrap(),
        bytes
    );
    let hello = payload_melee_hello(MELEE_MODE);
    assert_eq!(hello, payload_melee_hello(MELEE_MODE));
    let welcome = payload_welcome_melee(2, 0, &config).unwrap();
    assert_eq!(welcome, payload_welcome_melee(2, 0, &config).unwrap());
    let packet = Packet::new(PacketKind::Ready, 1, 0, 0, bytes.clone())
        .encode()
        .unwrap();
    assert_eq!(&packet[..4], b"W3N1");
    assert_eq!(packet[4], 35);
    assert_eq!(&packet[19..21], &(bytes.len() as u16).to_le_bytes());
    assert_eq!(&packet[crate::packet::HEADER_LEN..], &bytes[..]);
}

/// Ready 摘要的绑定项不随帧 0 范围收缩变化：定宽小端字段 + 有序席表 +
/// 角色码 + 长度前缀规范批字节；派生身份只由冻结输入本地计算、不上行。
#[test]
fn ready_digest_binding_items_stay_frozen_under_narrowed_batch() {
    let config = MeleeConfig::new(1).unwrap();
    let base = opening(config);
    let input = base.digest_input();
    let mut offset = 0usize;
    let mut take = |size: usize| {
        let slice = &input[offset..offset + size];
        offset += size;
        slice.to_vec()
    };
    assert_eq!(take(8), base.defs_hash.to_le_bytes());
    assert_eq!(take(8), base.content_hash.to_le_bytes());
    assert_eq!(take(8), base.seed.to_le_bytes());
    assert_eq!(take(4), base.config.mode.to_le_bytes());
    assert_eq!(take(4), u32::from(base.config.human_count).to_le_bytes());
    assert_eq!(take(8), (base.config.seats.len() as u64).to_le_bytes());
    for (&seat, &role) in base.config.seats.iter().zip(base.config.roles.iter()) {
        assert_eq!(take(4), u32::from(seat).to_le_bytes());
        assert_eq!(take(4), role.code().to_le_bytes());
    }
    assert_eq!(take(8), (base.batch.len() as u64).to_le_bytes());
    assert_eq!(take(base.batch.len()), base.batch);
    assert_eq!(offset, input.len(), "no extra digest binding item");
    assert_eq!(base.digest(), fnv1a64(&input));
    // 只改其中一个冻结身份字段，派生身份随之改变（纯整数派生、非签名）。
    assert_ne!(
        w3_core::static_placement_identity(base.defs_hash, base.content_hash, base.seed, 7),
        w3_core::static_placement_identity(base.defs_hash ^ 1, base.content_hash, base.seed, 7)
    );
}

#[test]
fn runtime_batch_rejects_wrong_seat_frame_and_system_control() {
    let config = MeleeConfig::new(1).unwrap();
    let good = validate_runtime_batch(3, 1, &config, &[noop(3, 1, 1)], &[cast(3, 1, 2)]).unwrap();
    assert_eq!(good.len(), 2);
    assert_eq!(good[0].key(), (3, 1, 1, TYPE_TAG_SIMULATION));
    assert_eq!(good[1].key(), (3, 1, 2, TYPE_TAG_GAMEPLAY));
    assert!(validate_runtime_batch(3, 1, &config, &[noop(4, 1, 1)], &[]).is_err());
    assert!(validate_runtime_batch(3, 1, &config, &[noop(3, 2, 1)], &[]).is_err());
    assert!(validate_runtime_batch(3, 2, &config, &[noop(3, 2, 1)], &[]).is_err());
    assert!(validate_runtime_batch(0, 1, &config, &[noop(0, 1, 1)], &[]).is_err());
    assert!(validate_runtime_batch(3, 1, &config, &[], &[set_ai(3, 2, 1, true)]).is_err());
}

#[test]
fn remap_runtime_batch_frame_clamps_late_commands_and_preserves_validation() {
    let config = MeleeConfig::new(1).unwrap();
    let mut commands = vec![noop(1722, 1, 1)];
    let mut gameplay = vec![cast(1722, 1, 2)];
    remap_runtime_batch_frame(1722, 1724, &mut commands, &mut gameplay);
    assert_eq!(commands[0].execute_frame, Frame::new(1724));
    assert_eq!(gameplay[0].execute_frame, Frame::new(1724));
    let entries = validate_runtime_batch(1724, 1, &config, &commands, &gameplay).unwrap();
    assert_eq!(entries[0].key(), (1724, 1, 1, TYPE_TAG_SIMULATION));
    assert_eq!(entries[1].key(), (1724, 1, 2, TYPE_TAG_GAMEPLAY));

    // 当前帧与未来帧不做重映射；包帧与命令内部帧不一致仍显式拒绝。
    remap_runtime_batch_frame(1724, 1724, &mut commands, &mut gameplay);
    assert_eq!(commands[0].execute_frame, Frame::new(1724));
    let mut mismatched = vec![noop(9999, 1, 3)];
    remap_runtime_batch_frame(1722, 1724, &mut mismatched, &mut []);
    assert_eq!(mismatched[0].execute_frame, Frame::new(9999));
    assert!(
        validate_runtime_batch(1724, 1, &config, &mismatched, &[]).is_err(),
        "keep mismatched internal frame for explicit rejection"
    );
}

#[test]
fn command_key_distinguishes_independent_commands_and_detects_content_conflict() {
    let config = MeleeConfig::new(2).unwrap();
    let entries =
        validate_runtime_batch(5, 1, &config, &[noop(5, 1, 1), noop(5, 1, 2)], &[]).unwrap();
    assert_ne!(entries[0].key(), entries[1].key());
    let other = validate_runtime_batch(5, 1, &config, &[noop(5, 1, 1)], &[]).unwrap();
    assert_eq!(
        entries[0].canonical_bytes().unwrap(),
        other[0].canonical_bytes().unwrap(),
        "identical retransmission is byte-identical"
    );
    let conflict = validate_runtime_batch(
        5,
        1,
        &config,
        &[
            noop(5, 1, 1),
            Command::new(
                Frame::new(5),
                1,
                1,
                CommandKind::Stop {
                    entity: w3_core::EntityId::new(3).unwrap(),
                },
            ),
        ],
        &[],
    )
    .unwrap();
    assert_eq!(conflict[0].key(), conflict[1].key(), "same key");
    assert_ne!(
        conflict[0].canonical_bytes().unwrap(),
        conflict[1].canonical_bytes().unwrap(),
        "different content must be detectable"
    );
}

#[test]
fn binding_only_accepts_configured_relay_valid_welcome_and_never_overwrites() {
    let relay = Endpoint::Loopback(0);
    let config = MeleeConfig::new(2).unwrap();
    let welcome = payload_welcome_melee(2, 0, &config).unwrap();
    let mut binding = MeleeSeatBinding::new(relay.clone(), 99);
    assert!(binding.ensure_authenticated().is_err());
    assert!(
        binding
            .accept_welcome(&Endpoint::Loopback(7), &welcome)
            .is_err()
    );
    assert!(
        binding
            .accept_welcome(&relay, &crate::packet::payload_welcome(2, 0))
            .is_err()
    );
    binding.accept_welcome(&relay, &welcome).unwrap();
    assert_eq!(binding.seat(), Some(2));
    assert_eq!(binding.label, 99, "CLI label stays non-authoritative");
    // 等同重传幂等；冲突 Welcome 不覆盖身份。
    binding.accept_welcome(&relay, &welcome).unwrap();
    let conflicting = payload_welcome_melee(1, 0, &config).unwrap();
    assert!(binding.accept_welcome(&relay, &conflicting).is_err());
    assert_eq!(binding.seat(), Some(2));
}

#[test]
fn opening_batch_does_not_add_a_second_step() {
    // 帧 0 批只经 apply_frame 一次 step，网络层不额外推进权威状态。
    let config = MeleeConfig::new(1).unwrap();
    let (commands, gameplay) =
        validate_opening_batch(&opening(config).batch, &MeleeConfig::new(1).unwrap()).unwrap();
    let mut sim = RtsMatch::create_with_world(
        MatchConfig::default(),
        StaticWorld::open_world(8, 8, SimFixed::from_int(4).unwrap()),
    );
    let before = sim.read_view().tick;
    crate::frame::apply_frame(&mut sim, &commands, &gameplay).unwrap();
    assert_eq!(sim.read_view().tick, before + 1, "exactly one step");
}

/// 零真人形态：Welcome 描述符 `[Ai, Ai]` 编解码往返、canonical 字节稳定，
/// 且 1|2 真人形态的 Welcome 描述符逐字节不变。
#[test]
fn zero_human_welcome_descriptor_roundtrip_is_canonical() {
    let zero = MeleeConfig::new(0).unwrap();
    let bytes = payload_welcome_melee(OBSERVER_SEAT, 0, &zero).unwrap();
    assert_eq!(
        bytes,
        payload_welcome_melee(OBSERVER_SEAT, 0, &zero).unwrap()
    );
    let (seat, frame, descriptor) = parse_welcome_melee(&bytes).unwrap();
    assert_eq!((seat, frame), (OBSERVER_SEAT, 0));
    assert_eq!(descriptor, Some(zero.clone()));
    descriptor.unwrap().validate().unwrap();
    assert_eq!(parse_welcome(&bytes).unwrap(), (0, 0));
    // 解码 → 再编码逐字节一致；0 是 uint32 默认值，prost 省略该字段。
    assert_eq!(
        pb::Welcome::decode(bytes.as_slice())
            .unwrap()
            .encode_to_vec(),
        bytes
    );
    assert_eq!(OBSERVER_SEAT, 0);
    assert_eq!(OBSERVER_TOKEN, 0);
    let one = MeleeConfig::new(1).unwrap();
    let two = MeleeConfig::new(2).unwrap();
    assert_ne!(payload_welcome_melee(1, 0, &one).unwrap(), bytes);
    assert_ne!(payload_welcome_melee(2, 0, &two).unwrap(), bytes);
    // 既有真人描述符编码不受扩值域影响。
    assert_eq!(
        payload_welcome_melee(1, 0, &one).unwrap(),
        pb::Welcome {
            player_id: 1,
            current_frame: 0,
            melee: Some(pb::MeleeDescriptor {
                mode: MELEE_MODE,
                player_count: 1,
                seats: vec![1, 2],
                roles: vec![ROLE_HUMAN, ROLE_AI],
            }),
        }
        .encode_to_vec()
    );
}

/// 零真人摘要结构不变：定宽小端字段 + human_count=0 + 有序席位 / 角色表 +
/// 长度前缀批字节；两次构造稳定，且与 1|2 形态摘要不同。
#[test]
fn zero_human_digest_binding_items_stay_frozen() {
    let zero = MeleeConfig::new(0).unwrap();
    let base = opening(zero);
    let input = base.digest_input();
    let mut offset = 0usize;
    let mut take = |size: usize| {
        let slice = &input[offset..offset + size];
        offset += size;
        slice.to_vec()
    };
    assert_eq!(take(8), base.defs_hash.to_le_bytes());
    assert_eq!(take(8), base.content_hash.to_le_bytes());
    assert_eq!(take(8), base.seed.to_le_bytes());
    assert_eq!(take(4), base.config.mode.to_le_bytes());
    assert_eq!(take(4), 0u32.to_le_bytes());
    assert_eq!(take(8), 2u64.to_le_bytes(), "seat count is two");
    assert_eq!(take(4), 1u32.to_le_bytes());
    assert_eq!(take(4), ROLE_AI.to_le_bytes());
    assert_eq!(take(4), 2u32.to_le_bytes());
    assert_eq!(take(4), ROLE_AI.to_le_bytes());
    assert_eq!(take(8), (base.batch.len() as u64).to_le_bytes());
    assert_eq!(take(base.batch.len()), base.batch);
    assert_eq!(offset, input.len(), "no extra digest binding item");
    assert_eq!(base.digest(), fnv1a64(&input));
    assert_eq!(
        base.digest(),
        opening(MeleeConfig::new(0).unwrap()).digest()
    );
    assert_ne!(
        base.digest(),
        opening(MeleeConfig::new(1).unwrap()).digest()
    );
    assert_ne!(
        base.digest(),
        opening(MeleeConfig::new(2).unwrap()).digest()
    );
}

/// 观战者开局批上行确认：只在 0 真人形态合法，canonical 往返一致、
/// unknown fields 丢弃不回显；真人席 `ReadyClaim::new` 不放宽。
#[test]
fn observer_ready_claim_roundtrip_is_canonical_and_scoped_to_zero_humans() {
    let zero = MeleeConfig::new(0).unwrap();
    let value = opening(zero.clone());
    let claim = ReadyClaim::observer_ready(value.clone()).unwrap();
    assert_eq!(claim.player_id, OBSERVER_SEAT);
    assert_eq!(claim.digest, value.digest());
    assert!(claim.is_observer_claim());
    claim.validate().unwrap();
    let bytes = payload_ready(&claim).unwrap();
    assert_eq!(bytes, payload_ready(&claim).unwrap());
    assert_eq!(parse_ready(&bytes).unwrap(), claim);
    assert_eq!(payload_ready(&parse_ready(&bytes).unwrap()).unwrap(), bytes);
    let mut with_unknown = bytes.clone();
    with_unknown.extend_from_slice(&[0xa0, 0x06, 0x7f]);
    assert_eq!(
        payload_ready(&parse_ready(&with_unknown).unwrap()).unwrap(),
        bytes
    );
    // 真人就绪路径不放宽；1|2 形态不接受观战确认。
    assert!(ReadyClaim::new(OBSERVER_SEAT, value.clone()).is_err());
    assert!(ReadyClaim::observer_ready(opening(MeleeConfig::new(1).unwrap())).is_err());
    assert!(ReadyClaim::observer_ready(opening(MeleeConfig::new(2).unwrap())).is_err());
    let mut forged = claim.clone();
    forged.player_id = 1;
    assert!(forged.validate().is_err(), "AI seat must not be ready");
    let mut forged = claim;
    forged.player_id = 9;
    assert!(forged.validate().is_err(), "forged seat must be rejected");
    let forged = ReadyClaim {
        player_id: OBSERVER_SEAT,
        opening: opening(MeleeConfig::new(1).unwrap()),
        digest: 0,
    };
    assert!(forged.validate().is_err(), "observer claim in 1-human form");
}

/// 零真人开局批：两条 SetAi 按冻结目标表稳定排序，缺表 / 重复 / 错序 /
/// 越权目标 / 伪造席位一律显式拒绝；1|2 形态判据不变。
#[test]
fn zero_human_opening_batch_requires_one_set_ai_per_target() {
    let zero = MeleeConfig::new(0).unwrap();
    let (commands, gameplay) = validate_opening_batch(&opening(zero.clone()).batch, &zero).unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(gameplay.len(), 2);
    let canonical = canonical_opening_batch(&commands, &gameplay).unwrap();
    let reversed = canonical_opening_batch(
        &[commands[1].clone(), commands[0].clone()],
        &[gameplay[1].clone(), gameplay[0].clone()],
    )
    .unwrap();
    assert_eq!(canonical, reversed, "stable sort eliminates arrival order");
    let spawn_only = [spawn(0, 1, 1), spawn(0, 2, 2)];
    let defects = [
        canonical_opening_batch(&spawn_only, &[set_ai(0, 1, 1, true)]).unwrap(),
        canonical_opening_batch(&spawn_only, &[set_ai(0, 2, 1, true)]).unwrap(),
        canonical_opening_batch(&spawn_only, &[]).unwrap(),
        canonical_opening_batch(&spawn_only, &[set_ai(0, 1, 1, true), set_ai(0, 1, 2, true)])
            .unwrap(),
        canonical_opening_batch(&spawn_only, &[set_ai(0, 1, 1, true), set_ai(0, 9, 2, true)])
            .unwrap(),
        canonical_opening_batch(
            &spawn_only,
            &[set_ai(0, 1, 1, true), set_ai(0, 2, 2, false)],
        )
        .unwrap(),
        canonical_opening_batch(
            &spawn_only,
            &[
                set_ai(0, 1, 1, true),
                set_ai(0, 2, 2, true),
                set_ai(0, 2, 3, true),
            ],
        )
        .unwrap(),
    ];
    for (index, batch) in defects.iter().enumerate() {
        assert!(
            validate_opening_batch(batch, &zero).is_err(),
            "defect must fail: case={index}"
        );
    }
    assert!(validate_opening_batch(&canonical, &zero).is_ok());
    // 观战席 0 不是命令目标，也不得作为运行期输入席。
    assert!(validate_runtime_batch(1, OBSERVER_SEAT, &zero, &[], &[]).is_err());
    assert!(validate_runtime_batch(1, 1, &zero, &[], &[]).is_err());
}

/// 观战者 Welcome 绑定：只在 0 真人形态绑定观战席 0，冲突 Welcome
/// 不覆盖身份；真人形态仍拒绝观战席。
#[test]
fn observer_welcome_binds_read_only_seat_only_in_zero_human_form() {
    let relay = Endpoint::Loopback(0);
    let zero = MeleeConfig::new(0).unwrap();
    let welcome = payload_welcome_melee(OBSERVER_SEAT, 0, &zero).unwrap();
    let mut binding = MeleeSeatBinding::new(relay.clone(), 99);
    binding.accept_welcome(&relay, &welcome).unwrap();
    assert_eq!(binding.seat(), Some(OBSERVER_SEAT));
    assert_eq!(binding.ensure_authenticated().unwrap(), OBSERVER_SEAT);
    assert_eq!(binding.config(), Some(&zero));
    binding.accept_welcome(&relay, &welcome).unwrap();
    let conflicting = payload_welcome_melee(1, 0, &zero).unwrap();
    assert!(binding.accept_welcome(&relay, &conflicting).is_err());
    assert_eq!(binding.seat(), Some(OBSERVER_SEAT));
    let one = MeleeConfig::new(1).unwrap();
    let forged = payload_welcome_melee(OBSERVER_SEAT, 0, &one).unwrap();
    let mut human_binding = MeleeSeatBinding::new(relay.clone(), 1);
    assert!(human_binding.accept_welcome(&relay, &forged).is_err());
}
