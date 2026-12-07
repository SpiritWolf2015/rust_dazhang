//! p26 第 1 批（tasks 1.3）：改坏验红的缺陷态等价构造与元断言。
//!
//! 形态①：测试内构造「漏写派生状态的快照 / 恢复 / 诊断」与「沿用 v18
//! 版本号」缺陷等价态，用同一生产断言证明正式态通过、缺陷态必失败，并加
//! 元断言防退化。形态② A-B 对照由实施者临时改坏内核后跑同一批生产入口
//! 回归验红，命令输出见交付报告。全部经 `create_with_definitions` /
//! `step()` / `capture_snapshot()` / `restore_snapshot()` 生产接缝。

use std::collections::BTreeMap;

use w3_core::{
    FrozenDefinitions, MatchConfig, NEUTRAL_OWNER, RtsMatch, SIM_VERSION, SNAPSHOT_VERSION,
    SimFixed, Snapshot, SnapshotError, StateHasher, StaticPlacement, StaticPlacementDerivation,
    StaticWorld, UnitDef, static_placement_identity,
};

const SEED: u64 = 0x5eed;
const OLD_V18_GOLDEN: u64 = 0xdefcd1bb1abd39b1;

/// 合成原创整数单位定义与静态摆放登记段（`[待核]`、不冒充原版数值）。
fn defs() -> FrozenDefinitions {
    let unit = UnitDef {
        hp: 100,
        mana: 20,
        speed_raw: SimFixed::from_int(3).unwrap().raw(),
        damage: 10,
        range_raw: SimFixed::from_int(10).unwrap().raw(),
        supply: 1,
        train_frames: 2,
    };
    let mut table = BTreeMap::new();
    table.insert(
        1,
        StaticPlacement {
            def_id: 7,
            owner: 2,
            cell_x: 1,
            cell_y: 1,
        },
    );
    table.insert(
        2,
        StaticPlacement {
            def_id: 7,
            owner: NEUTRAL_OWNER,
            cell_x: 2,
            cell_y: 2,
        },
    );
    FrozenDefinitions::new(vec![(7, unit)], Vec::new(), Vec::new(), Vec::new())
        .unwrap()
        .with_static_placements(table)
}

fn config(content_hash: u64) -> MatchConfig {
    MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash,
    }
}

fn world() -> StaticWorld {
    StaticWorld::default()
}

fn make() -> RtsMatch {
    let frozen = defs();
    RtsMatch::create_with_definitions(config(frozen.content_hash()), world(), frozen)
}

fn restore(snapshot: Snapshot, content: u64) -> Result<RtsMatch, SnapshotError> {
    RtsMatch::restore_snapshot(snapshot, world(), content)
}

/// 退化哈希：省略派生身份（等价于 `compute_state_hash` 漏写该字段）。
fn degenerate_derivation_hash(state: &StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u64(state.entity_ids.len() as u64);
    for &id in &state.entity_ids {
        hasher.write_u64(id);
    }
    hasher.finish()
}

/// 正式派生状态编码（公开哈希入口）。
fn formal_derivation_hash(state: &StaticPlacementDerivation) -> u64 {
    let mut hasher = StateHasher::new();
    state.hash(&mut hasher);
    hasher.finish()
}

/// 退化诊断：跳过生成顺序（等价于 `first_difference` 漏写该字段）。
fn degenerate_diagnosis(a: &StaticPlacementDerivation, b: &StaticPlacementDerivation) -> bool {
    a.identity == b.identity
}

/// 缺陷态①：漏写派生状态的快照 / 哈希 / 诊断编码。
#[test]
fn reverse_validation_omitted_snapshot_derivation_fails_the_same_assertion() {
    let content = defs().content_hash();
    let mut sim = make();
    for _ in 0..5 {
        sim.step();
    }
    let formal = sim.capture_snapshot();
    assert_eq!(formal.static_placement, sim.static_placement_state());
    assert_eq!(
        formal.static_placement.identity,
        static_placement_identity(
            formal.defs_hash,
            formal.content_hash,
            formal.seed,
            formal.world_identity
        )
    );

    // 只差派生身份两个状态：退化哈希折叠、正式编码与诊断必可分辨。
    let mut variant = formal.static_placement.clone();
    variant.identity ^= 1;
    assert_eq!(
        degenerate_derivation_hash(&formal.static_placement),
        degenerate_derivation_hash(&variant),
        "reason=degenerate_hash_collides_without_identity"
    );
    assert_ne!(
        formal_derivation_hash(&formal.static_placement),
        formal_derivation_hash(&variant),
        "reason=formal_encoding_distinguishes_identity"
    );
    assert_eq!(
        formal.static_placement.first_difference(&variant),
        Some("static_placement_identity")
    );

    // 只差生成顺序两个状态：退化诊断漏报、正式诊断独立命名。
    let mut variant_entities = formal.static_placement.clone();
    variant_entities.entity_ids.clear();
    assert!(
        degenerate_diagnosis(&formal.static_placement, &variant_entities),
        "reason=degenerate_diagnosis_misses_entities"
    );
    assert_eq!(
        formal.static_placement.first_difference(&variant_entities),
        Some("static_placement_entities")
    );

    // 抹掉快照顶层派生状态等价于 `capture_snapshot` 漏写：恢复显式拒绝。
    let mut dropped = formal.clone();
    dropped.static_placement = StaticPlacementDerivation::default();
    assert_ne!(dropped.static_placement, formal.static_placement);
    assert!(matches!(
        restore(dropped, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 正式态恢复成功且哈希一致（同一生产断言验红）。
    let restored = restore(formal.clone(), content).unwrap();
    assert_eq!(restored.compute_state_hash(), sim.compute_state_hash());
    assert_eq!(sim.first_difference(&restored), None);
}

/// 缺陷态②：漏写派生状态的恢复。派生身份相符但生成顺序被抹掉，恢复后
/// 权威状态会分叉，MUST 在帧 0 前拒绝而不是半初始化。
#[test]
fn reverse_validation_omitted_restore_derivation_fails_the_same_assertion() {
    let content = defs().content_hash();
    let mut original = make();
    for _ in 0..7 {
        original.step();
    }
    let snapshot = original.capture_snapshot();
    let formal = restore(snapshot.clone(), content).unwrap();
    assert_eq!(formal.static_placement_state(), snapshot.static_placement);
    assert_eq!(formal.compute_state_hash(), original.compute_state_hash());

    // 只改生成顺序一个字段（身份仍相符）也 MUST 拒绝。
    let mut dropped_entities = snapshot.clone();
    dropped_entities.static_placement.entity_ids.clear();
    assert!(matches!(
        restore(dropped_entities, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));
    // 塞入不存在的派生实体同样拒绝。
    let mut ghost = snapshot.clone();
    ghost.static_placement.entity_ids.push(999);
    ghost.static_placement.identity = static_placement_identity(
        ghost.defs_hash,
        ghost.content_hash,
        ghost.seed,
        ghost.world_identity,
    );
    assert!(matches!(
        restore(ghost, content),
        Err(SnapshotError::DerivedPlacementMismatch)
    ));

    // 正式恢复后逐帧推进与未中断实例一致，派生状态不重复创建。
    let mut run_formal = formal;
    for frame in 7..25 {
        original.step();
        run_formal.step();
        assert_eq!(
            original.compute_state_hash(),
            run_formal.compute_state_hash(),
            "reason=formal_restore_diverged frame={frame} diff={:?}",
            original.first_difference(&run_formal)
        );
        assert_eq!(original.first_difference(&run_formal), None);
    }
    assert_eq!(
        run_formal.static_placement_state(),
        snapshot.static_placement,
        "reason=no_duplicate_derivation"
    );
}

/// 缺陷态③：沿用 v18 版本号 / 旧 golden。版本闸门 MUST 明确拒绝旧快照，
/// 当前版本号 MUST NOT 回退到 18，旧 v18 golden 不得当作 v19 基线。
#[test]
fn reverse_validation_v18_version_or_old_golden_fails_the_same_assertion() {
    assert_eq!(SNAPSHOT_VERSION, 19, "reason=snapshot_version_19");
    assert_eq!(SIM_VERSION, 19, "reason=sim_version_19");
    assert_ne!(SNAPSHOT_VERSION, 18, "reason=v18_version_must_fail");
    let content = defs().content_hash();
    let mut sim = make();
    sim.step();
    let base = sim.capture_snapshot();

    let mut old_version = base.clone();
    old_version.version = 18;
    assert!(matches!(
        restore(old_version, content),
        Err(SnapshotError::UnsupportedVersion { found: 18 })
    ));
    let mut old_sim = base.clone();
    old_sim.sim_version = 18;
    assert!(matches!(
        restore(old_sim, content),
        Err(SnapshotError::SimVersionMismatch {
            found: 18,
            expected: SIM_VERSION
        })
    ));
    // 元断言：v19 权威状态含派生身份，旧 v18 golden 无该字段，故不可沿用。
    let identity = base.static_placement.identity;
    assert_ne!(identity, 0, "reason=v19_derived_identity_present");
    assert_ne!(identity, OLD_V18_GOLDEN, "reason=old_golden_not_reused");
    assert_eq!(
        restore(base, content).unwrap().compute_state_hash(),
        sim.compute_state_hash()
    );
}
