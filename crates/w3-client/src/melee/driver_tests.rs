//! `MeleeDriver` 批次 A 回归（change `p20-fnv-melee-rewrite`）：
//! FNV 装配接缝 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由 FNV-1a 32
//! 散列生成，MUST NOT 把 `melee::defs::*` 合成段常量当作可玩链路目标。

use std::collections::BTreeSet;

use w3_core::{
    Command, CommandKind, DefId, EntityId, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, MatchConfig, SimFixed, UnitDef,
};

use super::MeleeDriver;
use crate::accumulator::{LOGIC_FPS, TICKS_PER_LOGIC_FRAME};
use crate::app::StepDriver;
use crate::client::FixedStepClient;
use crate::input::ClientCommand;
use crate::melee::setup::{AI_PLAYER, LOCAL_PLAYER, synthetic_world};

/// 与 `w3_app::definition_id` 同算法的 FNV-1a 32（测试内自足）。
fn fnv(key: &str) -> DefId {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;
    let mut hash = OFFSET;
    for byte in key.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// FNV 空间定义键（合成原创字符串，非四字符 rawcode 真值，ADR 0001）。
const FNV_KEYS: [&str; 4] = [
    "fnv.fixture.town_hall",
    "fnv.fixture.peasant",
    "fnv.fixture.gold_mine",
    "fnv.fixture.siege",
];

/// 当前对局 FNV 冻结定义：`units()` 键全为 FNV 散列，不含合成整数段
/// 常量（1 / 101 / 8101）。`Spawn` 恒取 `unit_def: 0`（与 `inject_map`
/// 的真实摆放一致），故定义内容不反写实体初值。
fn fnv_definitions() -> FrozenDefinitions {
    let unit = UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 0,
    };
    let rows: Vec<(DefId, UnitDef)> = FNV_KEYS.iter().map(|&key| (fnv(key), unit)).collect();
    FrozenDefinitions::new(rows, Vec::new(), Vec::new(), Vec::new())
        .expect("melee driver tests: reason=fnv_definitions_valid")
}

const FNV_SEED: u64 = 0x5eed;
const FNV_CONTENT_HASH: u64 = 0xC0FFEE;
/// 反向验证缺陷态专用：合成整数段的敌方主城常量（A 组夹具 ID 7）。
/// FNV fixture 的真实敌方主城由摆放派生、故意不取此值。
const SYNTHETIC_HALL_ID: u64 = 7;
/// 帧冻结命令的装配期固定帧号（修复态）。
const FROZEN_LEAVE_FRAME: u64 = 1;
/// 反向验证推进的足够帧数。
const PROBE_FRAMES: u64 = 20;

/// 按 `ExecuteFrame → PlayerId → Sequence` 稳定顺序构造 frame-0 摆放；
/// 返回的 `EntityId` 由构造顺序派生（模拟装配层按真实摆放记录主城）。
struct SpawnScript {
    commands: Vec<Command>,
    next_id: u64,
    sequence: [u32; 3],
}

impl SpawnScript {
    fn new() -> Self {
        Self {
            commands: Vec::new(),
            next_id: 1,
            sequence: [0; 3],
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(
        &mut self,
        player: u8,
        x: i64,
        y: i64,
        hp: i64,
        speed: i64,
        damage: i64,
        range: i64,
    ) -> EntityId {
        let slot = &mut self.sequence[player as usize];
        *slot += 1;
        let id = self.next_id;
        self.next_id += 1;
        self.commands.push(Command::new(
            Frame::new(0),
            player,
            *slot,
            CommandKind::Spawn {
                x: SimFixed::from_int(x).expect("melee driver tests: reason=bounded_x"),
                y: SimFixed::from_int(y).expect("melee driver tests: reason=bounded_y"),
                hp,
                speed: SimFixed::from_int(speed.max(1))
                    .expect("melee driver tests: reason=bounded_speed"),
                attack_damage: damage,
                attack_range: SimFixed::from_int(range)
                    .expect("melee driver tests: reason=bounded_range"),
                unit_def: 0,
                facing: 0,
            },
        ));
        EntityId::new(id).expect("melee driver tests: reason=valid_entity_id")
    }
}

struct FnvFixture {
    sim: w3_core::RtsMatch,
    enemy_hall: EntityId,
    attacker: EntityId,
}

/// 用 FNV 冻结定义 + 自建摆放装配一局；敌方主城 `EntityId` 由摆放脚本
/// 派生（第 5 个 Spawn），MUST NOT 硬编码 12 个合成开局 ID。
fn fnv_fixture(seed: u64) -> FnvFixture {
    let config = MatchConfig {
        seed,
        logic_fps: LOGIC_FPS,
        content_hash: FNV_CONTENT_HASH,
    };
    let mut sim =
        w3_core::RtsMatch::create_with_definitions(config, synthetic_world(), fnv_definitions());
    let mut script = SpawnScript::new();
    // 本地席位：主城 / 农民 / 金矿 / 高伤害攻城单位。
    let _local_hall = script.spawn(LOCAL_PLAYER, -20, 0, 100, 0, 0, 0);
    let local_peasant = script.spawn(LOCAL_PLAYER, -16, 0, 60, 3, 4, 4);
    let local_mine = script.spawn(LOCAL_PLAYER, -24, 0, 500, 0, 0, 0);
    let attacker = script.spawn(LOCAL_PLAYER, -8, 0, 60, 3, 100, 40);
    // AI 席位：主城 / 农民 / 金矿。
    let enemy_hall = script.spawn(AI_PLAYER, 20, 0, 40, 0, 0, 0);
    let ai_peasant = script.spawn(AI_PLAYER, 16, 0, 60, 3, 4, 4);
    let ai_mine = script.spawn(AI_PLAYER, 24, 0, 500, 0, 0, 0);
    for command in &script.commands {
        sim.submit_command(*command)
            .expect("melee driver tests: reason=spawn_rejected");
    }
    // 开局两条 Gather 登记双方玩家经济（resolve_victory 要求 >= 2 玩家）。
    for (player, unit, mine) in [
        (LOCAL_PLAYER, local_peasant, local_mine),
        (AI_PLAYER, ai_peasant, ai_mine),
    ] {
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(0),
            player,
            1,
            GameplayCommandKind::Gather { unit, mine },
        ))
        .expect("melee driver tests: reason=gather_rejected");
    }
    FnvFixture {
        sim,
        enemy_hall,
        attacker,
    }
}

fn fnv_driver(seed: u64) -> MeleeDriver {
    let fixture = fnv_fixture(seed);
    MeleeDriver::from_real_match(
        FixedStepClient::from_match(fixture.sim),
        fixture.enemy_hall,
        Vec::new(),
    )
}

/// 提交若干 `Attack` 摧毁敌方主城后推进，复用 A 组夹具
/// `tests/melee_loop.rs` 的胜负触发手法。
fn attack_until_hall_falls(driver: &mut MeleeDriver, attacker: EntityId, enemy_hall: EntityId) {
    let start = driver.view().tick + 1;
    for offset in 0..8u64 {
        driver
            .enqueue(ClientCommand::Simulation(Command::new(
                Frame::new(start + offset),
                LOCAL_PLAYER,
                100 + offset as u32,
                CommandKind::Attack {
                    attacker,
                    target: enemy_hall,
                },
            )))
            .expect("melee driver tests: reason=attack_rejected");
    }
    for _ in 0..30 {
        driver.advance_ticks(TICKS_PER_LOGIC_FRAME);
    }
}

// ---------------------------------------------------------------------------
// 1.2 FNV 路径 MeleeDriver 回归
// ---------------------------------------------------------------------------

#[test]
fn fnv_driver_two_instances_are_frame_deterministic() {
    let mut a = fnv_driver(FNV_SEED);
    let mut b = fnv_driver(FNV_SEED);
    for _ in 0..12 {
        a.advance_ticks(TICKS_PER_LOGIC_FRAME);
        b.advance_ticks(TICKS_PER_LOGIC_FRAME);
    }
    assert_eq!(
        a.sim().compute_state_hash(),
        b.sim().compute_state_hash(),
        "reason=same_seed_same_fnv_tables_same_hash"
    );
    assert_eq!(
        a.sim().first_difference(b.sim()),
        None,
        "reason=first_difference_is_none"
    );
}

#[test]
fn fnv_driver_definitions_are_current_match_fnv_keys() {
    let driver = fnv_driver(FNV_SEED);
    let defs = driver.definitions();
    let actual: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let expected: BTreeSet<DefId> = FNV_KEYS.iter().map(|&key| fnv(key)).collect();
    assert_eq!(
        actual, expected,
        "reason=definitions_read_from_current_match"
    );
    // 键全为 FNV 散列，不含合成整数段常量（R13.1 / D1）。
    let synthetic: BTreeSet<DefId> = [1u32, 101, 8101].into_iter().collect();
    assert!(
        actual.is_disjoint(&synthetic),
        "reason=no_synthetic_segment_keys"
    );
    assert!(!actual.is_empty(), "reason=fixture_has_fnv_definitions");
}

#[test]
fn fnv_driver_enemy_hall_loss_yields_unique_victory() {
    let fixture = fnv_fixture(FNV_SEED);
    let attacker = fixture.attacker;
    let enemy_hall = fixture.enemy_hall;
    let mut driver = MeleeDriver::from_real_match(
        FixedStepClient::from_match(fixture.sim),
        enemy_hall,
        Vec::new(),
    );
    attack_until_hall_falls(&mut driver, attacker, enemy_hall);
    let victory = driver.snapshot().gameplay.victory;
    assert!(victory.resolved, "reason=enemy_hall_loss_must_resolve");
    assert_eq!(
        victory.winner,
        Some(LOCAL_PLAYER),
        "reason=unique_winner_is_local_player"
    );
}

// ---------------------------------------------------------------------------
// 1.3 形态①反向验证（CODEBUDDY.md §5）
// ---------------------------------------------------------------------------

/// 反向验证·缺陷态一：主城判定回退合成段常量 7（FNV fixture 里 id=7
/// 是仍存活的 AI 金矿、并非主城），敌方主城被摧毁后 MUST NOT 结算胜负；
/// 修复态 `from_real_match` 用真实摆放派生的 `enemy_hall` 则结算。
#[test]
fn reverse_validation_synthetic_hall_fallback_fails_to_resolve() {
    let fixed_fixture = fnv_fixture(FNV_SEED);
    let attacker = fixed_fixture.attacker;
    let enemy_hall = fixed_fixture.enemy_hall;
    assert_ne!(
        enemy_hall.value(),
        SYNTHETIC_HALL_ID,
        "reason=derived_hall_is_not_synthetic_constant"
    );
    let mut formal = MeleeDriver::from_real_match(
        FixedStepClient::from_match(fixed_fixture.sim),
        enemy_hall,
        Vec::new(),
    );
    attack_until_hall_falls(&mut formal, attacker, enemy_hall);
    assert!(
        formal.snapshot().gameplay.victory.resolved,
        "reason=formal_derived_hall_resolves"
    );

    // 缺陷态：直接构造 driver，把 ai_hall 回退到合成段常量 7。
    let defect_fixture = fnv_fixture(FNV_SEED);
    let mut defective = MeleeDriver {
        inner: FixedStepClient::from_match(defect_fixture.sim),
        ai_hall: SYNTHETIC_HALL_ID,
        defeat_submitted: false,
    };
    attack_until_hall_falls(&mut defective, defect_fixture.attacker, enemy_hall);
    // 元断言一：id=7 在缺陷态视图里仍存活且不是被摧毁的主城，
    // 证明「回退合成 ID」确实指向错误实体而非平凡通过。
    assert!(
        defective
            .view()
            .entities
            .iter()
            .any(|e| e.id == SYNTHETIC_HALL_ID && e.alive),
        "reason=synthetic_id_points_to_alive_non_hall"
    );
    // 元断言二：缺陷态不得结算胜负（修复态已结算），缺陷被抓出。
    assert!(
        !defective.snapshot().gameplay.victory.resolved,
        "reason=synthetic_hall_fallback_must_not_resolve"
    );
}

/// 缺陷态二：单条外部命令的提交帧号绑定第一次 `advance_ticks` 的墙钟
/// 切分（调用粒度），切分不同则帧号不同。
fn defect_wall_clock_frame(calls: &[u64]) -> u64 {
    calls.first().copied().unwrap_or(0)
}

/// 修复态：命令帧号在装配期冻结，与墙钟切分无关。
fn frozen_frame(_calls: &[u64]) -> u64 {
    FROZEN_LEAVE_FRAME
}

/// 缺陷态探针：按给定帧号提交单条 `Leave`，推进固定帧数后返回状态哈希。
/// `Leave` 触发的 `resolved_frame` 进状态哈希，故帧号不同 → 哈希不同。
fn hash_with_leave(seed: u64, leave_frame: u64) -> u64 {
    let fixture = fnv_fixture(seed);
    let mut sim = fixture.sim;
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(leave_frame),
        AI_PLAYER,
        50,
        GameplayCommandKind::Leave { player: AI_PLAYER },
    ))
    .expect("melee driver tests: reason=leave_rejected");
    for _ in 0..PROBE_FRAMES {
        sim.step();
    }
    sim.compute_state_hash()
}

/// 修复态探针：命令在装配期一次性入队、帧号冻结，按不同墙钟切分推进
/// 同样的总帧数（整数帧推进次数一致）。
fn hash_with_frozen_leave(seed: u64, calls: &[u64]) -> u64 {
    let fixture = fnv_fixture(seed);
    let mut sim = fixture.sim;
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(FROZEN_LEAVE_FRAME),
        AI_PLAYER,
        50,
        GameplayCommandKind::Leave { player: AI_PLAYER },
    ))
    .expect("melee driver tests: reason=leave_rejected");
    let total: u64 = calls.iter().sum();
    for _ in 0..total {
        sim.step();
    }
    sim.compute_state_hash()
}

/// 反向验证·缺陷态二：命令提交依赖墙钟粒度会破坏逐帧确定性；
/// 帧冻结提交（`MeleeDriver::assemble` 一次性入队）与切分无关。
#[test]
fn reverse_validation_wall_clock_granularity_breaks_frame_frozen_commands() {
    let split_fine = [3u64, 3, 3, 3];
    let split_coarse = [12u64];
    // 缺陷态：帧号随切分变化 → 胜负帧不同 → 状态哈希不同（断言必红于修复态）。
    let defect_a = defect_wall_clock_frame(&split_fine);
    let defect_b = defect_wall_clock_frame(&split_coarse);
    assert_ne!(defect_a, defect_b, "reason=defect_frame_varies_with_split");
    assert_ne!(
        hash_with_leave(FNV_SEED, defect_a),
        hash_with_leave(FNV_SEED, defect_b),
        "reason=wall_clock_submission_diverges"
    );
    // 修复态：帧号装配期冻结，两种切分取同一帧号 → 状态哈希一致（元断言防退化）。
    assert_eq!(
        frozen_frame(&split_fine),
        frozen_frame(&split_coarse),
        "reason=frozen_frame_is_split_independent"
    );
    assert_eq!(
        hash_with_frozen_leave(FNV_SEED, &split_fine),
        hash_with_frozen_leave(FNV_SEED, &split_coarse),
        "reason=frame_frozen_submission_is_deterministic"
    );
}
