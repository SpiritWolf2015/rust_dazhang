use super::*;
use crate::creep::DropSet;

fn unit_def() -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 50,
        speed_raw: 3 << 16,
        damage: 10,
        range_raw: 10 << 16,
        supply: 1,
        train_frames: 5,
    }
}

#[test]
fn duplicate_ids_are_rejected() {
    let result = FrozenDefinitions::new(
        vec![(1, unit_def()), (1, unit_def())],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    assert_eq!(result, Err(DefinitionError::DuplicateId(1)));
}

#[test]
fn content_hash_is_stable_and_content_sensitive() {
    let a =
        FrozenDefinitions::new(vec![(1, unit_def())], Vec::new(), Vec::new(), Vec::new()).unwrap();
    let b =
        FrozenDefinitions::new(vec![(1, unit_def())], Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert_eq!(a.content_hash(), b.content_hash());
    let mut changed = unit_def();
    changed.hp = 200;
    let c = FrozenDefinitions::new(vec![(1, changed)], Vec::new(), Vec::new(), Vec::new()).unwrap();
    assert_ne!(a.content_hash(), c.content_hash());
}

#[test]
fn gameplay_queue_uses_stable_sort_key() {
    let mut queue = GameplayCommandQueue::new();
    queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            2,
            1,
            GameplayCommandKind::SetAi { enabled: true },
        ))
        .unwrap();
    queue
        .submit(GameplayCommand::new(
            Frame::new(1),
            1,
            2,
            GameplayCommandKind::SetAi { enabled: false },
        ))
        .unwrap();
    let due = queue.freeze_frame(Frame::new(1));
    assert_eq!(due[0].player_id, 1);
    assert_eq!(due[1].player_id, 2);
}

/// tasks 6.2：`SeedCreepCamp`（码 14）编码唯一，camp / script 两个字段
/// 均参与哈希；不同语义的命令 MUST NOT 碰撞。
#[test]
fn seed_creep_camp_command_encoding_is_unique() {
    let command = |camp: u32, script: u32| {
        GameplayCommand::new(
            Frame::new(0),
            0,
            1,
            GameplayCommandKind::SeedCreepCamp { camp, script },
        )
    };
    let hash = |cmd: GameplayCommand| {
        let mut queue = GameplayCommandQueue::new();
        queue.submit(cmd).unwrap();
        let mut hasher = StateHasher::new();
        queue.hash(&mut hasher);
        hasher.finish()
    };
    assert_ne!(
        hash(command(1, 41)),
        hash(command(2, 41)),
        "camp must be encoded"
    );
    assert_ne!(
        hash(command(1, 41)),
        hash(command(1, 42)),
        "script must be encoded"
    );
    // 校验覆盖：0 号营地 / 脚本被公开提交入口明确拒绝。
    let mut queue = GameplayCommandQueue::new();
    assert_eq!(
        queue.submit(command(0, 41)),
        Err(GameplayCommandError::InvalidEntity)
    );
    assert_eq!(
        queue.submit(command(1, 0)),
        Err(GameplayCommandError::InvalidEntity)
    );
}
