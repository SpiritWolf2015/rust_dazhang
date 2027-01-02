//! `0xA5` 建造菜单定义哈希尾段的同模块外置回归（守单文件代码预算）。
//!
//! 全部为合成原创整数夹具，零文件资产 / 零墙钟 / 零浮点；空表逐字节不变、
//! 非空表按稳定 `DefId` 序显式小端编码、注入变化改变定义层内容身份，并带
//! 形态①「尾段漏写则身份不变」反例元断言（`CODEBUDDY.md §5` / ADR 0004）。

use std::collections::{BTreeMap, BTreeSet};

use super::*;

/// 改动前（宿主 `git show HEAD` 源码 + VM 探针）实测的空定义 `defs_hash` 基线。
const BASELINE_EMPTY_DEFS_HASH: u64 = 0x3025d7c6f2813f37;
/// 改动前仅注入 `0xA2` / `0xA3` / `0xA4` 三段时的 `defs_hash` 基线。
const BASELINE_PRIOR_TAILS_DEFS_HASH: u64 = 0x0c1d2ee818f3e027;

const WORKER: DefId = 11;
const ALTAR: DefId = 12;
const BARRACKS: DefId = 13;
const UNKNOWN: DefId = 9999;

/// 既有三段尾注夹具（不含 `0xA5`），用于核对既有字节链一字不改。
fn prior_tails() -> FrozenDefinitions {
    FrozenDefinitions::empty()
        .with_production_options(BTreeMap::from([(WORKER, BTreeSet::from([7, 8]))]))
        .with_lumber_resources(BTreeSet::from([3]))
        .with_difficulty_bonuses(BTreeMap::from([(
            2,
            DifficultyBonusDef {
                deposit_bonus_numerator: 2,
                first_wave_delay_frames: 3,
                wave_gap_frames: 4,
            },
        )]))
}

fn build_options() -> BTreeMap<DefId, BTreeSet<DefId>> {
    BTreeMap::from([(WORKER, BTreeSet::from([ALTAR, BARRACKS]))])
}

fn injected() -> FrozenDefinitions {
    prior_tails().with_build_options(build_options())
}

/// 按公开 getter 独立复现 `0xA5` 尾段契约编码（不读尾段函数内部实现）。
fn encode_build_options_contract(hasher: &mut StateHasher, defs: &FrozenDefinitions) {
    hasher.write_u8(0xA5);
    let options = defs.build_options();
    hasher.write_u64(options.len() as u64);
    for (&producer, buildings) in options {
        hasher.write_u32(producer);
        hasher.write_u64(buildings.len() as u64);
        for &building in buildings {
            hasher.write_u32(building);
        }
    }
}

/// 缺陷态①：清空建造菜单后重算，等价于 `compute_defs_hash` 漏写 `0xA5` 段。
fn defective_hash_without_build_tail(defs: &FrozenDefinitions) -> u64 {
    let mut stripped = defs.clone();
    stripped.build_options = BTreeMap::new();
    compute_defs_hash(&stripped)
}

/// 缺陷态②：按 `Vec` 插入序编码建造菜单（段顺序不稳定）。
fn defective_unordered_build_tail(entries: &[(DefId, BTreeSet<DefId>)]) -> u64 {
    let mut hasher = StateHasher::new();
    hasher.write_u8(0xA5);
    hasher.write_u64(entries.len() as u64);
    for &(producer, ref buildings) in entries {
        hasher.write_u32(producer);
        hasher.write_u64(buildings.len() as u64);
        for &building in buildings {
            hasher.write_u32(building);
        }
    }
    hasher.finish()
}

/// 空表与既有三段逐字节不变；非空段按契约编码、按稳定序、改变内容身份。
#[test]
fn build_options_tail_keeps_baseline_and_is_contract_encoded() {
    let empty = FrozenDefinitions::empty();
    assert_eq!(
        empty.content_hash(),
        BASELINE_EMPTY_DEFS_HASH,
        "reason=empty_defs_baseline_changed"
    );
    assert_eq!(
        empty.content_hash(),
        compute_defs_hash(&empty),
        "reason=empty_defs_cached_hash_mismatch"
    );
    let prior = prior_tails();
    assert_eq!(
        prior.content_hash(),
        BASELINE_PRIOR_TAILS_DEFS_HASH,
        "reason=prior_tail_encoding_changed"
    );
    let empty_injected = prior.clone().with_build_options(BTreeMap::new());
    assert_eq!(
        prior.content_hash(),
        empty_injected.content_hash(),
        "reason=empty_build_options_wrote_bytes"
    );
    assert_eq!(
        prior.content_hash(),
        compute_defs_hash(&empty_injected),
        "reason=recomputed_hash_mismatch"
    );

    let good = injected();
    assert_eq!(
        good.content_hash(),
        compute_defs_hash(&good),
        "reason=cached_defs_hash_mismatch"
    );
    assert_ne!(
        prior.content_hash(),
        good.content_hash(),
        "reason=nonempty_tail_not_appended"
    );
    assert_ne!(
        empty.content_hash(),
        good.content_hash(),
        "reason=injection_must_change_identity"
    );

    // 空表一个字节都不写；非空尾段与公开 getter 契约编码一致。
    let mut empty_tail = StateHasher::new();
    truth_tables::hash_defs_build_options_tail(&mut empty_tail, &BTreeMap::new());
    assert_eq!(
        empty_tail.finish(),
        StateHasher::new().finish(),
        "reason=empty_tail_wrote_bytes"
    );
    let mut formal_tail = StateHasher::new();
    truth_tables::hash_defs_build_options_tail(&mut formal_tail, good.build_options());
    let mut contract_tail = StateHasher::new();
    encode_build_options_contract(&mut contract_tail, &good);
    assert_eq!(
        formal_tail.finish(),
        contract_tail.finish(),
        "reason=tail_encoding_violates_contract"
    );

    // 两种插入顺序（含逆序）必须得到同一内容身份；集合成员变化必须改变身份。
    let forward = [
        (WORKER, BTreeSet::from([ALTAR, BARRACKS])),
        (ALTAR, BTreeSet::from([UNKNOWN])),
    ];
    let backward = [
        (ALTAR, BTreeSet::from([UNKNOWN])),
        (WORKER, BTreeSet::from([ALTAR, BARRACKS])),
    ];
    let formal_a = prior
        .clone()
        .with_build_options(forward.into_iter().collect());
    let formal_b = prior
        .clone()
        .with_build_options(backward.into_iter().collect());
    assert_eq!(
        formal_a.content_hash(),
        formal_b.content_hash(),
        "reason=formal_hash_depends_on_insertion_order"
    );
    let altered = good
        .clone()
        .with_build_options(BTreeMap::from([(WORKER, BTreeSet::from([ALTAR]))]));
    assert_ne!(
        good.content_hash(),
        altered.content_hash(),
        "reason=buildings_not_encoded"
    );
    let other_producer = good.clone().with_build_options(BTreeMap::from([(
        UNKNOWN,
        BTreeSet::from([ALTAR, BARRACKS]),
    )]));
    assert_ne!(
        good.content_hash(),
        other_producer.content_hash(),
        "reason=producer_key_not_encoded"
    );

    // 尾段链顺序：`0xA4` 之后才追加 `0xA5`，且 `compute_defs_hash` 末尾
    // 仍只经统一外置入口调用（既有段编码一字不改）。
    let tail = include_str!("gameplay_truth_tables.rs");
    assert!(
        tail.contains("DEFS_BUILD_OPTIONS_TAIL_TAG: u8 = 0xA5")
            && tail.contains("if options.is_empty()"),
        "reason=0xA5_tail_is_conditional"
    );
    let at_difficulty = tail
        .find("hash_defs_difficulty_tail(hasher, &defs.difficulty_bonuses);")
        .expect("reason=0xA4_chain_call_missing");
    let at_build = tail
        .find("hash_defs_build_options_tail(hasher, &defs.build_options);")
        .expect("reason=0xA5_chain_call_missing");
    assert!(at_difficulty < at_build, "reason=0xA5_must_follow_0xA4");
    let gameplay = include_str!("gameplay.rs");
    assert!(
        gameplay.contains("truth_tables::hash_defs_tail(&mut hasher, defs);")
            && gameplay.contains("0xA5"),
        "reason=compute_defs_hash_comment_or_tail_call_missing"
    );
}

/// 只读 getter 与语义分工：建造菜单不误命中训练表、训练表不误命中建造菜单。
#[test]
fn build_options_getters_are_data_driven_and_tables_do_not_mix() {
    let good = injected();
    let expected = BTreeSet::from([ALTAR, BARRACKS]);
    assert_eq!(good.build_options(), &build_options());
    assert_eq!(good.buildable_units(WORKER), Some(&expected));
    assert_eq!(
        good.buildable_units(UNKNOWN),
        None,
        "reason=unknown_id_fell_back"
    );
    assert!(good.can_build(WORKER, ALTAR));
    assert!(good.can_build(WORKER, BARRACKS));
    assert!(!good.can_build(WORKER, UNKNOWN));
    assert!(!good.can_build(UNKNOWN, ALTAR));
    // `Trains=` 训练表只登记 `WORKER → {7, 8}`；建造菜单的 ALTAR /
    // BARRACKS 不得被训练表命中，训练表的 7 / 8 不得被建造菜单命中。
    assert!(good.can_produce(WORKER, 7));
    assert!(!good.can_produce(WORKER, ALTAR));
    assert!(!good.can_produce(WORKER, BARRACKS));
    assert!(!good.can_build(WORKER, 7));
    assert!(!good.can_build(ALTAR, ALTAR));

    let prior = prior_tails();
    assert!(prior.build_options().is_empty());
    assert!(!prior.can_build(WORKER, ALTAR));
    assert_eq!(prior.buildable_units(WORKER), None);
    let only_build = FrozenDefinitions::empty().with_build_options(build_options());
    assert!(only_build.production_options().is_empty());
    assert!(!only_build.can_produce(WORKER, ALTAR));
    assert!(only_build.can_build(WORKER, ALTAR));
    // 两表都为空时只读 getter 均为中性空表，不臆造真值。
    let empty = FrozenDefinitions::empty();
    assert!(empty.build_options().is_empty() && empty.production_options().is_empty());
    assert_eq!(empty.buildable_units(WORKER), None);
    assert!(!empty.can_build(WORKER, ALTAR));
}

/// 形态①反例元断言：三种缺陷态在同一组生产断言下必判红，正式态必判绿。
#[test]
fn reverse_validation_build_options_defective_states_fail_the_same_assertions() {
    let prior = prior_tails();
    let good = injected();

    // ① 尾段漏写：缺陷态必与未注入基线折叠，正式态必可分辨。
    assert_eq!(
        defective_hash_without_build_tail(&good),
        prior.content_hash(),
        "reason=defective_state_must_equal_uninjected_baseline"
    );
    assert_eq!(
        defective_hash_without_build_tail(&good),
        defective_hash_without_build_tail(&prior),
        "reason=defective_state_must_collide"
    );
    assert_eq!(
        defective_hash_without_build_tail(&good),
        BASELINE_PRIOR_TAILS_DEFS_HASH,
        "reason=defective_state_must_be_pre_change_baseline"
    );
    assert_ne!(
        defective_hash_without_build_tail(&good),
        good.content_hash(),
        "reason=formal_hash_must_append_build_options_tail"
    );

    // ② 段顺序不稳定：缺陷态必随插入序变化，正式态必与插入序无关。
    let forward = [
        (WORKER, BTreeSet::from([ALTAR, BARRACKS])),
        (ALTAR, BTreeSet::from([UNKNOWN])),
    ];
    let backward = [
        (ALTAR, BTreeSet::from([UNKNOWN])),
        (WORKER, BTreeSet::from([ALTAR, BARRACKS])),
    ];
    assert_ne!(
        defective_unordered_build_tail(&forward),
        defective_unordered_build_tail(&backward),
        "reason=defective_state_must_be_order_sensitive"
    );
    let formal_a = prior
        .clone()
        .with_build_options(forward.clone().into_iter().collect());
    let formal_b = prior
        .clone()
        .with_build_options(backward.into_iter().collect());
    assert_eq!(
        formal_a.content_hash(),
        formal_b.content_hash(),
        "reason=formal_hash_must_be_order_independent"
    );
    assert_ne!(
        formal_a.content_hash(),
        defective_unordered_build_tail(&forward),
        "reason=defective_tail_must_not_impersonate_formal_hash"
    );

    // ③ 空表误当非空：非空空集表仍改变内容身份，空表不追加任何字节。
    let zero_members = prior
        .clone()
        .with_build_options(BTreeMap::from([(WORKER, BTreeSet::new())]));
    assert_ne!(
        zero_members.content_hash(),
        prior.content_hash(),
        "reason=zero_member_nonempty_table_must_still_change_identity"
    );
    assert_eq!(
        empty_tail_bytes(),
        StateHasher::new().finish(),
        "reason=empty_tail_wrote_bytes"
    );
}

fn empty_tail_bytes() -> u64 {
    let mut hasher = StateHasher::new();
    truth_tables::hash_defs_build_options_tail(&mut hasher, &BTreeMap::new());
    hasher.finish()
}
