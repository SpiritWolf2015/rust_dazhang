//! `p23-lan-playable-window` 组 1 回归：`NetSessionDriver` 冻结定义装配入口
//! + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 键由
//! `w3_app::definition_id`（FNV-1a 32）生成，不混入合成整数段常量。

use w3_core::{
    AbilityDef, DefId, FrozenDefinitions, ItemDef, SimFixed, StaticWorld, UnitDef, UpgradeDef,
};
use w3_net::ClientSession;
use w3_net::transport::{Endpoint, LoopbackBus, LoopbackTransport};

use super::NetSessionDriver;

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
const CLIENT_ID: u8 = 1;
const RELAY_ID: u8 = 9;
const INPUT_TIMEOUT: u64 = 100_000;

fn world() -> StaticWorld {
    StaticWorld::open_world(16, 16, SimFixed::from_int(8).unwrap())
}

fn unit(speed: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw: speed,
        damage: 10,
        range_raw: 0,
        supply: 1,
        train_frames: 10,
    }
}

fn ability() -> AbilityDef {
    AbilityDef {
        semantic_code: 0,
        levels: Vec::new(),
        mana_cost: 10,
        cooldown_frames: 60,
        cast_frames: 5,
        behavior: 0,
        effects: Vec::new(),
    }
}

fn upgrade() -> UpgradeDef {
    UpgradeDef {
        damage_mod: 1,
        hp_mod: 1,
        research_frames: 30,
    }
}

/// 合法 FNV 定义集合；`tag` 区分内容，供缺陷态构造不同 `defs`。
fn fnv_definitions(tag: &str) -> FrozenDefinitions {
    let units: Vec<(DefId, UnitDef)> = (0..4)
        .map(|index| {
            (
                w3_app::definition_id(&format!("lan.unit.{tag}.{index}")),
                unit(3 + index),
            )
        })
        .collect();
    let abilities: Vec<(DefId, AbilityDef)> = ["a", "b"]
        .iter()
        .map(|key| {
            (
                w3_app::definition_id(&format!("lan.ability.{tag}.{key}")),
                ability(),
            )
        })
        .collect();
    let upgrades: Vec<(DefId, UpgradeDef)> = ["a", "b"]
        .iter()
        .map(|key| {
            (
                w3_app::definition_id(&format!("lan.upgrade.{tag}.{key}")),
                upgrade(),
            )
        })
        .collect();
    let items = vec![(
        w3_app::definition_id(&format!("lan.item.{tag}.a")),
        ItemDef {
            hp_mod: 1,
            damage_mod: 1,
        },
    )];
    FrozenDefinitions::new(units, abilities, items, upgrades)
        .expect("net driver tests: reason=fnv_definitions_valid")
}

/// 经生产装配路径 `NetSessionDriver::with_definitions` 构造联机驱动。
fn online(
    seed: u64,
    content_hash: u64,
    defs: FrozenDefinitions,
) -> NetSessionDriver<LoopbackTransport> {
    let bus = LoopbackBus::shared();
    let client = LoopbackTransport::new(CLIENT_ID, &bus);
    let session = ClientSession::with_timeout(
        client,
        Endpoint::Loopback(RELAY_ID),
        CLIENT_ID,
        0,
        INPUT_TIMEOUT,
    );
    NetSessionDriver::with_definitions(seed, content_hash, world(), defs, session)
}

/// 同源身份判据：defs 内容哈希 + 快照 `defs_hash` / `content_hash` /
/// `seed` / `world_identity` 全部相等。
fn same_identity(
    first: &NetSessionDriver<LoopbackTransport>,
    second: &NetSessionDriver<LoopbackTransport>,
) -> bool {
    let a = first.sim().capture_snapshot();
    let b = second.sim().capture_snapshot();
    first.sim().definitions().content_hash() == second.sim().definitions().content_hash()
        && a.defs_hash == b.defs_hash
        && a.content_hash == b.content_hash
        && a.seed == b.seed
        && a.world_identity == b.world_identity
}

#[test]
fn with_definitions_is_deterministic_across_two_instances() {
    let first = online(SEED, CONTENT_HASH, fnv_definitions("a"));
    let second = online(SEED, CONTENT_HASH, fnv_definitions("a"));
    assert!(same_identity(&first, &second));
    assert_eq!(first.sim().definitions(), second.sim().definitions());
    // 装配后权威状态未被旁路推进，唯一推进点仍是 `apply_frame`。
    assert_eq!(first.sim().read_view().tick, 0);
    assert!(first.applied_trace().is_empty());
    // 三版本号 24、defs_hash / content_hash 已进快照头部（ADR 0002 §6-8）。
    let snapshot = first.sim().capture_snapshot();
    assert_eq!(snapshot.version, 24);
    assert_eq!(snapshot.defs_hash, first.sim().definitions().content_hash());
    assert_eq!(snapshot.content_hash, CONTENT_HASH);
}

#[test]
fn legacy_new_keeps_create_with_world_behavior() {
    let bus = LoopbackBus::shared();
    let client = LoopbackTransport::new(CLIENT_ID, &bus);
    let session = ClientSession::with_timeout(
        client,
        Endpoint::Loopback(RELAY_ID),
        CLIENT_ID,
        0,
        INPUT_TIMEOUT,
    );
    let driver = NetSessionDriver::new(SEED, CONTENT_HASH, world(), session);
    // `new` 仍走 `create_with_world`、无冻结定义（A 组夹具零退化）。
    assert!(driver.sim().definitions().units().is_empty());
    assert_eq!(driver.sim().capture_snapshot().version, 24);
    let with_defs = online(SEED, CONTENT_HASH, fnv_definitions("a"));
    assert!(!with_defs.sim().definitions().units().is_empty());
}

#[test]
fn defect_state_fails_identity_criterion() {
    let formal_first = online(SEED, CONTENT_HASH, fnv_definitions("a"));
    let formal_second = online(SEED, CONTENT_HASH, fnv_definitions("a"));
    assert!(same_identity(&formal_first, &formal_second));

    // 元断言：缺陷态 defs 内容确实不同、判据非恒真。
    let defect_defs = fnv_definitions("b");
    assert_ne!(
        defect_defs.content_hash(),
        formal_first.sim().definitions().content_hash(),
        "reason=criterion_must_not_be_tautological"
    );

    // 缺陷态 1：一端不同 defs，经同一生产装配路径注入同一判据。
    let defect_defs = online(SEED, CONTENT_HASH, defect_defs);
    assert!(!same_identity(&formal_first, &defect_defs));
    // 缺陷态 2：一端不同 seed。
    let defect_seed = online(SEED + 1, CONTENT_HASH, fnv_definitions("a"));
    assert!(!same_identity(&formal_first, &defect_seed));
    // 缺陷态 3：一端不同 content_hash。
    let defect_content = online(SEED, CONTENT_HASH + 1, fnv_definitions("a"));
    assert!(!same_identity(&formal_first, &defect_content));
    // 正式态仍通过（元断言防退化）。
    assert!(same_identity(&formal_first, &formal_second));
}
