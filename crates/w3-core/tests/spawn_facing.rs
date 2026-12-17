//! 开局权威朝向（`CommandKind::Spawn.facing`）四处同步回归（ADR 0002 §5 / §6）。
//!
//! `facing` 是命令面权威字段：进入命令哈希、`UnitState.facing` 状态哈希、
//! `PositionRecord.facing` 快照与 `EntityView.facing` 只读视图，四处 MUST 同源。
//! 形态①反向验证：把 `hash_command` 的 facing 编码或 `UnitState::new` 的
//! facing 注入改坏，下列判据必失败；恢复后全绿。

use w3_core::{
    ANGLE_SCALE, Angle, Command, CommandKind, Frame, MatchConfig, RtsMatch, SimFixed, StaticWorld,
};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 270°（EI 导出摆放角度）对应的离散角。
const FACING_270: i64 = ANGLE_SCALE * 3 / 4;

fn spawn(facing: i64) -> Command {
    Command::new(
        Frame::new(0),
        1,
        1,
        CommandKind::Spawn {
            x: SimFixed::from_int(1).unwrap(),
            y: SimFixed::from_int(1).unwrap(),
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def: 0,
            facing,
        },
    )
}

fn with_facing(facing: i64) -> RtsMatch {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: CONTENT_HASH,
    };
    let world = StaticWorld::open_world(16, 16, SimFixed::ONE);
    let mut sim = RtsMatch::create_with_world(config, world);
    sim.submit_command(spawn(facing))
        .expect("spawn_facing: reason=command_rejected");
    sim
}

#[test]
fn facing_enters_command_hash_before_step() {
    let a = with_facing(0);
    let b = with_facing(FACING_270);
    let same = with_facing(0);
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "命令面 facing MUST 进命令哈希"
    );
    assert_eq!(
        a.compute_state_hash(),
        same.compute_state_hash(),
        "同 facing 必须一致（元断言防恒真）"
    );
}

#[test]
fn facing_enters_view_state_hash_and_snapshot_after_step() {
    let mut a = with_facing(0);
    let mut b = with_facing(FACING_270);
    a.step();
    b.step();
    assert_eq!(a.read_view().entities[0].facing, 0);
    // Angle::from_raw 归一化到 [-HALF_TURN, HALF_TURN)，270° → -90° 等价朝向。
    let normalized = Angle::from_raw(FACING_270).raw();
    assert_eq!(normalized, -16384);
    assert_eq!(b.read_view().entities[0].facing, normalized);
    assert_ne!(
        a.compute_state_hash(),
        b.compute_state_hash(),
        "UnitState.facing MUST 进状态哈希"
    );
    assert_eq!(a.capture_snapshot().positions[0].facing, 0);
    assert_eq!(b.capture_snapshot().positions[0].facing, normalized);
    // 双实例逐帧一致，防止把差异伪装成恒真判据。
    let mut again = with_facing(FACING_270);
    again.step();
    assert_eq!(b.compute_state_hash(), again.compute_state_hash());
}
