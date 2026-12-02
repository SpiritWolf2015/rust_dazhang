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

// -----------------------------------------------------------------------
// P8.5c 定义层单元测试（tasks 2.2 / 2.3 / 6.2）
// -----------------------------------------------------------------------

/// 构造一份全合成 / 原创编译期整数的野怪冻结定义（零文件 IO、零资产）。
fn creep_fixture() -> (
    CreepConstants,
    BTreeMap<u32, CampScript>,
    BTreeMap<u32, DropTable>,
    BTreeMap<DefId, NeutralCategory>,
) {
    let mut constants = SYNTHETIC_CREEP_CONSTANTS;
    constants.leash_radius_raw = 9 * (1 << 16);
    let scripts = [(
        41u32,
        CampScript {
            tier: 1,
            xp: 25,
            gold: 12,
            home_x: 3 << 16,
            home_y: 4 << 16,
            drop_table: 91,
            creep_defs: vec![9101, 9102],
        },
    )]
    .into_iter()
    .collect();
    let tables = [(
        91u32,
        DropTable {
            sets: [(
                7u32,
                DropSet {
                    entries: [(9201u32, 60u32), (9202, 40)].into_iter().collect(),
                },
            )]
            .into_iter()
            .collect(),
            effects: [
                (
                    9201u32,
                    EffectDef {
                        kind: EffectKind::BuffStat,
                        amount: 2,
                        duration_frames: 10,
                    },
                ),
                (
                    9202,
                    EffectDef {
                        kind: EffectKind::Heal,
                        amount: 5,
                        duration_frames: 0,
                    },
                ),
            ]
            .into_iter()
            .collect(),
        },
    )]
    .into_iter()
    .collect();
    let categories = [
        (9101, NeutralCategory::CreepHostile),
        (9102, NeutralCategory::CreepHostile),
        (9201, NeutralCategory::GroundItemOwnerless),
        (9202, NeutralCategory::GroundItemOwnerless),
    ]
    .into_iter()
    .collect();
    (constants, scripts, tables, categories)
}

fn creep_defs() -> FrozenDefinitions {
    let (constants, scripts, tables, categories) = creep_fixture();
    FrozenDefinitions::new(vec![(9101, unit_def())], Vec::new(), Vec::new(), Vec::new())
        .unwrap()
        .with_creep_camps(constants, scripts, tables, categories)
}

/// tasks 2.2：冻结常量 / 营地脚本 / 掉落表（含互斥 set 与概率条目）/
/// 中立类别登记四段任一段改动都改变 `content_hash()`。
#[test]
fn creep_frozen_segments_all_change_content_hash() {
    let base = creep_defs();
    let (constants, scripts, tables, categories) = creep_fixture();

    let mut changed_constants = constants;
    changed_constants.leash_radius_raw += 1;
    let a = FrozenDefinitions::new(vec![(9101, unit_def())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(
            changed_constants,
            scripts.clone(),
            tables.clone(),
            categories.clone(),
        );
    assert_ne!(base.content_hash(), a.content_hash(), "constants segment");

    let mut changed_scripts = scripts.clone();
    changed_scripts.get_mut(&41).unwrap().xp += 1;
    let b = FrozenDefinitions::new(vec![(9101, unit_def())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(
            constants,
            changed_scripts,
            tables.clone(),
            categories.clone(),
        );
    assert_ne!(base.content_hash(), b.content_hash(), "camp script segment");

    let mut changed_tables = tables.clone();
    changed_tables
        .get_mut(&91)
        .unwrap()
        .sets
        .get_mut(&7)
        .unwrap()
        .entries
        .insert(9201, 61);
    let c = FrozenDefinitions::new(vec![(9101, unit_def())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(
            constants,
            scripts.clone(),
            changed_tables,
            categories.clone(),
        );
    assert_ne!(
        base.content_hash(),
        c.content_hash(),
        "drop table probability segment"
    );

    let mut changed_categories = categories.clone();
    changed_categories.insert(9999, NeutralCategory::CreepHostile);
    let d = FrozenDefinitions::new(vec![(9101, unit_def())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(constants, scripts, tables, changed_categories);
    assert_ne!(
        base.content_hash(),
        d.content_hash(),
        "neutral category segment"
    );

    // 掉落表的 EffectDef 段（R7.6）同样进定义哈希。
    let (c2, s2, mut t2, cat2) = creep_fixture();
    if let Some(effect) = t2.get_mut(&91).unwrap().effects.get_mut(&9201) {
        effect.amount += 1;
    }
    let e = FrozenDefinitions::new(vec![(9101, unit_def())], vec![], vec![], vec![])
        .unwrap()
        .with_creep_camps(c2, s2, t2, cat2);
    assert_ne!(base.content_hash(), e.content_hash(), "effect def segment");
}

/// tasks 2.3：可用性与中立类别由定义层数据驱动；非经典命名的 DefId
/// 仍按冻结定义判定，MUST NOT 依赖建筑名白名单或硬编码 DefId。
#[test]
fn creep_categories_are_data_driven_for_non_classic_def_ids() {
    let defs = creep_defs();
    assert!(defs.is_creep(9101));
    assert!(defs.is_creep(9102));
    assert!(defs.is_ground_item(9201));
    assert!(defs.is_ground_item(9202));
    assert!(!defs.is_creep(9201));
    assert!(!defs.is_ground_item(9101));
    assert!(!defs.is_creep(1));
    assert_eq!(
        defs.neutral_category(9101),
        Some(NeutralCategory::CreepHostile)
    );
    assert_eq!(
        defs.neutral_category(9202),
        Some(NeutralCategory::GroundItemOwnerless)
    );
    assert_eq!(defs.camp_script(41).map(|s| s.drop_table), Some(91));
    assert_eq!(
        defs.drop_table(91)
            .and_then(|t| t.sets.get(&7))
            .map(|s| s.total_weight()),
        Some(100)
    );
    assert!(defs.camp_script(42).is_none());
    assert!(defs.drop_table(92).is_none());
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
