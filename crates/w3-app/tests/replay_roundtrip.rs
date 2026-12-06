//! 块二十五 R12.3 / R12.4 / R12.6「回放录像保存 / 加载与确定性重放」回归。
//!
//! 录像按帧冻结命令流，加载后经既有 `w3_net::apply_frame` 逐帧重放；核心
//! 验收是 R12.4「录像 MUST 含冻结定义哈希 / 内容哈希 / 命令序列 / 帧号，
//! 且逐帧重放哈希与原局一致」。全部为合成原创整数 fixture、临时目录文件
//! IO（跑完删除）、不读任何真实导出数据、不提交任何录像样本入库
//! （ADR 0001 / 0004）。
//!
//! v2 头部另存冻结 `seed`：含头部布局复核、旧 v1 显式拒绝与 seed 承重
//! 改坏验红。含 `CODEBUDDY.md §5` 形态①反向验证：正式录像可逐帧重放出
//! 原局哈希、退化（损坏头部帧数 / 种子）录像必失败 + 元断言防恒真；另以
//! 「缺陷态恒不校验帧数」「错存种子」实跑改坏验红。

use std::fs;
use std::path::PathBuf;

use w3_app::{REPLAY_VERSION, Replay, ReplayError, load_replay, save_replay};
use w3_core::{
    Command, CommandKind, EntityId, Frame, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, RtsMatch, SCALE, SimFixed, StaticWorld,
};
use w3_net::{FrameCommands, apply_frame};

const DEFS_HASH: u64 = 0x1234_5678_9abc_def0;
const CONTENT_HASH: u64 = 0x0fed_cba9_8765_4321;
/// 冻结种子（v2 头部承重字段，与 `MatchConfig.seed` 同口径）。
const SEED: u64 = 0x5eed_c0de_1234_5678;

fn id(value: u64) -> EntityId {
    EntityId::new(value).unwrap()
}

fn spawn_kind(x: i64) -> CommandKind {
    CommandKind::Spawn {
        x: SimFixed::from_raw(x),
        y: SimFixed::from_raw(0),
        hp: 100,
        speed: SimFixed::from_int(3).unwrap(),
        attack_damage: 0,
        attack_range: SimFixed::from_int(1).unwrap(),
        unit_def: 0,
    }
}

fn gather_kind(unit: u64) -> GameplayCommandKind {
    GameplayCommandKind::Gather {
        unit: id(unit),
        mine: EntityId::NONE,
    }
}

/// 4 帧合成命令流：frame 0 装配两单位，后续帧采集 / 空帧。
fn frame_commands() -> Vec<FrameCommands> {
    vec![
        FrameCommands {
            frame: 0,
            commands: vec![
                Command::new(Frame::new(0), 1, 1, spawn_kind(0)),
                Command::new(Frame::new(0), 1, 2, spawn_kind(SCALE)),
            ],
            gameplay: vec![],
        },
        FrameCommands {
            frame: 1,
            commands: vec![Command::new(Frame::new(1), 1, 3, spawn_kind(2 * SCALE))],
            gameplay: vec![GameplayCommand::new(Frame::new(1), 1, 1, gather_kind(1))],
        },
        FrameCommands {
            frame: 2,
            commands: vec![],
            gameplay: vec![GameplayCommand::new(Frame::new(2), 1, 2, gather_kind(2))],
        },
        FrameCommands {
            frame: 3,
            commands: vec![],
            gameplay: vec![GameplayCommand::new(Frame::new(3), 1, 3, gather_kind(1))],
        },
    ]
}

fn make_match_with_seed(seed: u64) -> RtsMatch {
    let defs = FrozenDefinitions::empty();
    let config = MatchConfig {
        seed,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, StaticWorld::open_world(16, 16, SimFixed::ONE), defs)
}

fn make_match() -> RtsMatch {
    make_match_with_seed(SEED)
}

fn replay() -> Replay {
    Replay::new(DEFS_HASH, CONTENT_HASH, SEED, frame_commands())
}

/// 原局逐帧哈希（经既有 `apply_frame`，与录像重放同一命令面）。
fn original_hashes() -> Vec<u64> {
    let mut sim = make_match();
    frame_commands()
        .iter()
        .map(|frame| {
            apply_frame(&mut sim, &frame.commands, &frame.gameplay).expect("reason=valid_frame")
        })
        .collect()
}

fn temp_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("w3_replay_{}_{}.bin", std::process::id(), tag))
}

// ---------------------------------------------------------------------------
// 一、编解码 / 文件往返
// ---------------------------------------------------------------------------

#[test]
fn encode_decode_roundtrip_preserves_hashes_and_frames() {
    let replay = replay();
    let bytes = replay.encode().expect("reason=encode");
    let decoded = Replay::decode(&bytes).expect("reason=decode");
    assert_eq!(decoded, replay);
    assert_eq!(decoded.defs_hash, DEFS_HASH, "reason=defs_hash_survives");
    assert_eq!(
        decoded.content_hash, CONTENT_HASH,
        "reason=content_hash_survives"
    );
    assert_eq!(decoded.seed, SEED, "reason=seed_survives");
    assert_eq!(decoded.frames.len(), 4, "reason=frame_count_survives");
    assert_eq!(
        decoded.frames.iter().map(|f| f.frame).collect::<Vec<_>>(),
        vec![0, 1, 2, 3],
        "reason=frame_numbers_survive"
    );
}

#[test]
fn save_load_file_roundtrip() {
    let path = temp_path("save_load");
    let replay = replay();
    save_replay(&path, &replay).expect("reason=save");
    assert!(path.exists(), "reason=file_written_to_caller_path");
    let loaded = load_replay(&path).expect("reason=load");
    assert_eq!(loaded, replay, "reason=file_roundtrip_lossless");
    let _ = fs::remove_file(&path);
}

#[test]
fn double_instance_encode_is_byte_identical() {
    let a = replay().encode().expect("reason=encode_a");
    let b = replay().encode().expect("reason=encode_b");
    assert_eq!(a, b, "reason=deterministic_encoding");
    assert_eq!(&a[0..4], b"W3RP", "reason=magic_present");
    assert_eq!(a[4], REPLAY_VERSION, "reason=version_present");
}

#[test]
fn empty_frame_stream_roundtrips() {
    let replay = Replay::new(DEFS_HASH, CONTENT_HASH, SEED, Vec::new());
    let bytes = replay.encode().expect("reason=encode_empty");
    let decoded = Replay::decode(&bytes).expect("reason=decode_empty");
    assert_eq!(decoded, replay, "reason=empty_stream_lossless");
    assert!(decoded.frames.is_empty());
}

// ---------------------------------------------------------------------------
// 二、严格校验拒绝（magic / 版本 / 头长 / 批次长度 / 帧数 / 帧号）
// ---------------------------------------------------------------------------

#[test]
fn bad_magic_is_rejected() {
    let mut bytes = replay().encode().expect("reason=encode");
    bytes[0] = b'X';
    assert_eq!(Replay::decode(&bytes), Err(ReplayError::BadMagic));
}

#[test]
fn unsupported_version_is_rejected() {
    let mut bytes = replay().encode().expect("reason=encode");
    bytes[4] = REPLAY_VERSION.wrapping_add(1);
    assert_eq!(
        Replay::decode(&bytes),
        Err(ReplayError::UnsupportedVersion(
            REPLAY_VERSION.wrapping_add(1)
        ))
    );
}

#[test]
fn truncated_header_is_rejected() {
    let bytes = replay().encode().expect("reason=encode");
    assert_eq!(Replay::decode(&bytes[..10]), Err(ReplayError::Truncated));
}

#[test]
fn batch_length_mismatch_is_rejected() {
    let bytes = replay().encode().expect("reason=encode");
    let mut truncated = bytes.clone();
    truncated.pop();
    assert!(matches!(
        Replay::decode(&truncated),
        Err(ReplayError::LengthMismatch { .. })
    ));
}

#[test]
fn frame_count_mismatch_is_rejected() {
    let mut bytes = replay().encode().expect("reason=encode");
    let declared = (frame_commands().len() as u32).wrapping_add(2);
    bytes[29..33].copy_from_slice(&declared.to_le_bytes());
    assert!(matches!(
        Replay::decode(&bytes),
        Err(ReplayError::FrameCountMismatch { .. })
    ));
}

#[test]
fn non_monotonic_frames_are_rejected_on_encode() {
    let mut frames = frame_commands();
    frames[2].frame = 1;
    let replay = Replay::new(DEFS_HASH, CONTENT_HASH, SEED, frames);
    assert_eq!(replay.encode(), Err(ReplayError::NonMonotonicFrames));
}

/// v2 头部字段严格可复核：seed 是 21..29 的显式小端定宽 8 字节，
/// 两个身份哈希 / 帧数 / 批次长度各自占据既定偏移。
#[test]
fn header_layout_is_explicit_le_fixed_width_with_seed() {
    let bytes = replay().encode().expect("reason=encode");
    assert_eq!(&bytes[0..4], b"W3RP", "reason=magic");
    assert_eq!(bytes[4], REPLAY_VERSION, "reason=version");
    assert_eq!(
        u64::from_le_bytes(bytes[5..13].try_into().unwrap()),
        DEFS_HASH,
        "reason=defs_hash_offset"
    );
    assert_eq!(
        u64::from_le_bytes(bytes[13..21].try_into().unwrap()),
        CONTENT_HASH,
        "reason=content_hash_offset"
    );
    assert_eq!(
        u64::from_le_bytes(bytes[21..29].try_into().unwrap()),
        SEED,
        "reason=seed_offset"
    );
    assert_eq!(
        u32::from_le_bytes(bytes[29..33].try_into().unwrap()) as usize,
        frame_commands().len(),
        "reason=frame_count_offset"
    );
    let batch_len = u32::from_le_bytes(bytes[33..37].try_into().unwrap()) as usize;
    assert_eq!(batch_len + 37, bytes.len(), "reason=batch_len_offset");
}

/// 旧 v1 文件用新 `SetAi` 语义加载前显式拒绝、不迁移：版本字节为 1 时
/// `decode` 按既有 `UnsupportedVersion` 判据返回，不尝试按 v2 偏移解释。
#[test]
fn legacy_v1_replay_is_explicitly_rejected() {
    let mut bytes = replay().encode().expect("reason=encode");
    bytes[4] = 1;
    assert_eq!(
        Replay::decode(&bytes),
        Err(ReplayError::UnsupportedVersion(1)),
        "reason=legacy_v1_not_migrated"
    );
}

// ---------------------------------------------------------------------------
// 三、R12.4 确定性重放 / R12.6 不含资产
// ---------------------------------------------------------------------------

#[test]
fn replay_reproduces_original_frame_hashes() {
    let replay = replay();
    let bytes = replay.encode().expect("reason=encode");
    let decoded = Replay::decode(&bytes).expect("reason=decode");
    let expected = original_hashes();

    let mut sim = make_match();
    let mut actual = Vec::new();
    for frame in &decoded.frames {
        actual.push(
            apply_frame(&mut sim, &frame.commands, &frame.gameplay).expect("reason=valid_frame"),
        );
    }
    assert_eq!(
        actual, expected,
        "reason=replay_matches_original_frame_by_frame"
    );
    assert_eq!(
        sim.capture_snapshot().defs_hash,
        sim.definitions().content_hash(),
        "reason=snapshot_header_carries_frozen_hash"
    );
}

#[test]
fn replay_bytes_contain_no_export_data_markers() {
    // R12.6：录像只含整数命令 / 两个哈希 / protobuf 帧批，MUST NOT 含任何
    // 导出数据文件名 / 资产标记 / 技能名 / rawcode 字符串。
    let bytes = replay().encode().expect("reason=encode");
    for marker in [
        b"slk".as_slice(),
        b"mpq".as_slice(),
        b"blp".as_slice(),
        b"mdx".as_slice(),
        b"w3x".as_slice(),
        b"AbilityData".as_slice(),
        b"ngol".as_slice(),
    ] {
        assert!(
            !contains_subslice(&bytes, marker),
            "reason=export_marker_must_not_appear"
        );
    }
    // 头部字段严格可复核：帧数 / 批次长度与实际字节一致。
    assert_eq!(&bytes[0..4], b"W3RP");
    let batch_len = u32::from_le_bytes(bytes[33..37].try_into().unwrap()) as usize;
    assert_eq!(batch_len + 37, bytes.len(), "reason=batch_length_exact");
}

fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[test]
fn double_instance_replay_is_deterministic() {
    let replay = replay();
    let mut a = make_match();
    let mut b = make_match();
    for frame in &replay.frames {
        let ha = apply_frame(&mut a, &frame.commands, &frame.gameplay).expect("reason=a");
        let hb = apply_frame(&mut b, &frame.commands, &frame.gameplay).expect("reason=b");
        assert_eq!(ha, hb, "reason=identical_defs_and_commands");
    }
    assert_eq!(a.first_difference(&b), None, "reason=no_divergence");
}

// ---------------------------------------------------------------------------
// 四、形态①反向验证（改坏验红）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 形态①不变量：录像字节 MUST 能严格解码、且经 `apply_frame` 重放出的
/// 逐帧哈希与原局完全一致（R12.4 核心）。
fn replay_reproduces_hashes(bytes: &[u8], expected: &[u64]) -> bool {
    let Ok(decoded) = Replay::decode(bytes) else {
        return false;
    };
    let mut sim = make_match();
    let mut actual = Vec::new();
    for frame in &decoded.frames {
        match apply_frame(&mut sim, &frame.commands, &frame.gameplay) {
            Ok(hash) => actual.push(hash),
            Err(_) => return false,
        }
    }
    actual == expected
}

#[test]
fn reverse_validation_formal_replay_reproduces_hashes() {
    let bytes = replay().encode().expect("reason=encode");
    let expected = original_hashes();
    assert!(
        replay_reproduces_hashes(&bytes, &expected),
        "reason=formal_replay_is_effective"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let formal = replay().encode().expect("reason=encode");
    let expected = original_hashes();
    // 退化态：头部帧数登记被改坏，严格解码必失败（等价实现丢掉帧数校验
    // 后重放不完整帧流），喂给同一判据必失败。
    let mut degenerate = formal.clone();
    let declared = (frame_commands().len() as u32).wrapping_add(1);
    degenerate[29..33].copy_from_slice(&declared.to_le_bytes());
    assert!(
        replay_reproduces_hashes(&formal, &expected),
        "reason=formal_still_passes"
    );
    assert!(
        !replay_reproduces_hashes(&degenerate, &expected),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态字节可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// v2 种子承重判据：以录像头部解出的 `seed` 构造重放对局，逐帧哈希须与
/// 原局一致。seed 进 `compute_state_hash` / `first_difference` / 快照，
/// 故头部 seed 被改坏后同一判据必失败（AI 内部决策无从按同一状态合同重算）。
fn replay_reproduces_hashes_from_seed(bytes: &[u8], expected: &[u64]) -> bool {
    let Ok(decoded) = Replay::decode(bytes) else {
        return false;
    };
    let mut sim = make_match_with_seed(decoded.seed);
    let mut actual = Vec::new();
    for frame in &decoded.frames {
        match apply_frame(&mut sim, &frame.commands, &frame.gameplay) {
            Ok(hash) => actual.push(hash),
            Err(_) => return false,
        }
    }
    actual == expected
}

#[test]
fn seed_bearing_identity_reverse_validation_with_meta_assertion() {
    let formal = replay().encode().expect("reason=encode");
    let expected = original_hashes();
    // 缺陷态：头部冻结种子被改坏（等价漏存 / 错存身份字段），解码仍成功，
    // 但重放对局的主随机流与状态哈希不再同源。
    let mut degenerate = formal.clone();
    degenerate[21..29].copy_from_slice(&SEED.wrapping_add(1).to_le_bytes());
    assert!(
        replay_reproduces_hashes_from_seed(&formal, &expected),
        "reason=formal_seed_reproduces_hashes"
    );
    assert!(
        !replay_reproduces_hashes_from_seed(&degenerate, &expected),
        "reason=bad_seed_must_fail"
    );
    // 元断言：缺陷态确实可解码且 seed 与正式态可分辨，判据非恒真。
    assert_ne!(formal, degenerate, "reason=seed_bytes_must_differ");
    assert_eq!(
        Replay::decode(&degenerate)
            .expect("reason=degenerate_decodable")
            .seed,
        SEED.wrapping_add(1),
        "reason=seed_field_is_bearing"
    );
}
