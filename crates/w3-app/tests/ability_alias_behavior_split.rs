//! C16 / D1 / D3 专项回归：同 base code 多 alias 行为组合细分、alias 键优先
//! 与 code 键回落、稳定序首个非空、FNV 派生键冲突显式拒绝、内容身份敏感、
//! 缺表 / 中性夹具逐字节回落 C15 链。
//!
//! 形态①测试内反例元断言：旧 `out.insert(code, mask)` 覆盖实现、恒按
//! `semantic_code` 查表、回落取末个非空的缺陷态必失败、新实现必通过；
//! VM 内「刻意改坏被测代码 A-B 验红」是第二证据（由主 agent 在 VM 跑，
//! 本文件只保证可失败）。全部为内联合成原创整数与中性字符串，零文件 IO、
//! 零资产、零外部依赖、零新增权威运行态字段（ADR 0001 / 0002 / 0004）。

use std::collections::BTreeMap;

use w3_app::{InjectError, definition_id, freeze_definitions};
use w3_content::{
    AbilityBehaviorRow, AbilityDef as ContentAbilityDef, BEHAVIOR_BIT_CHANNEL, BEHAVIOR_BIT_DAMAGE,
    BEHAVIOR_BIT_DISPEL, BEHAVIOR_BIT_SUMMON_UNIT, FrozenDefinitions as ContentDefs,
};
use w3_core::{ABILITY_BEHAVIOR_BITS, EffectKind, EntityId, WorldGameplayState, resolve_effects};

type DefId = u32;

const CODE: &str = "SYN1";
const ALIAS_FIRST: &str = "alias_alpha";
const ALIAS_MIDDLE: &str = "alias_middle";
const ALIAS_LAST: &str = "alias_zeta";

/// alias 升序首个的非空掩码（Damage | Channel）。
const MASK_FIRST: u64 = BEHAVIOR_BIT_DAMAGE | BEHAVIOR_BIT_CHANNEL;
/// alias 升序末个的非空掩码（SummonUnit | Dispel）。
const MASK_LAST: u64 = BEHAVIOR_BIT_SUMMON_UNIT | BEHAVIOR_BIT_DISPEL;

fn ability(id: &str, code: &str) -> ContentAbilityDef {
    ContentAbilityDef {
        id: id.to_string(),
        base_code: code.to_string(),
        ..ContentAbilityDef::default()
    }
}

fn row(alias: &str, mask: u64) -> AbilityBehaviorRow {
    AbilityBehaviorRow {
        alias: alias.to_string(),
        behavior_mask: mask,
    }
}

fn content(abilities: Vec<ContentAbilityDef>, behaviors: Vec<AbilityBehaviorRow>) -> ContentDefs {
    let mut defs = ContentDefs::default();
    defs.abilities = abilities;
    defs.ability_behaviors = behaviors;
    defs
}

fn semantic_code() -> DefId {
    definition_id(&format!("code:{CODE}"))
}

fn shared_code_content() -> ContentDefs {
    content(
        vec![
            ability(ALIAS_LAST, CODE),
            ability(ALIAS_MIDDLE, CODE),
            ability(ALIAS_FIRST, CODE),
        ],
        // 故意乱序、且 `ALIAS_MIDDLE` 没有自己的行为组合行。
        vec![row(ALIAS_LAST, MASK_LAST), row(ALIAS_FIRST, MASK_FIRST)],
    )
}

/// 形态①反例：旧 `out.insert(code, mask)` 按行顺序覆盖，只剩末行掩码。
fn legacy_code_key_cover(rows: &[AbilityBehaviorRow], code: DefId) -> BTreeMap<DefId, u64> {
    let mut out = BTreeMap::new();
    for row in rows {
        out.insert(code, row.behavior_mask);
    }
    out
}

/// 行为原语种类（排除基础效果链的固定伤害效果）。
fn primitives(defs: &w3_core::FrozenDefinitions, alias: &str) -> Vec<EffectKind> {
    resolve_effects(
        defs,
        &WorldGameplayState::default(),
        definition_id(alias),
        EntityId::NONE,
    )
    .iter()
    .filter(|effect| effect.amount == 0 && effect.duration_frames == 0)
    .map(|effect| effect.kind)
    .collect()
}

/// 形态①反例：恒按语义码查表的旧实现只看回落键，丢掉 alias 细分。
fn legacy_code_only_kinds(defs: &w3_core::FrozenDefinitions, code: DefId) -> Vec<EffectKind> {
    let mask = defs.ability_behaviors().get(&code).copied().unwrap_or(0);
    ABILITY_BEHAVIOR_BITS
        .iter()
        .filter(|(bit, _)| mask & *bit != 0)
        .map(|(_, kind)| *kind)
        .collect()
}

/// 同 code 多 alias 各自掩码不再互相覆盖，含旧覆盖实现反例元断言。
#[test]
fn alias_keys_keep_distinct_masks_for_shared_code() {
    let source = shared_code_content();
    let defs = freeze_definitions(&source).expect("reason=freeze_ok");
    let table = defs.ability_behaviors();
    assert_ne!(MASK_FIRST, MASK_LAST, "reason=masks_are_distinct");
    assert_eq!(
        table.get(&definition_id(ALIAS_FIRST)),
        Some(&MASK_FIRST),
        "reason=first_alias_mask"
    );
    assert_eq!(
        table.get(&definition_id(ALIAS_LAST)),
        Some(&MASK_LAST),
        "reason=last_alias_mask"
    );
    assert!(
        defs.abilities().contains_key(&definition_id(ALIAS_FIRST))
            && defs.abilities().contains_key(&definition_id(ALIAS_LAST)),
        "reason=alias_keys_match_ability_primary_keys"
    );
    // 反例元断言：退回旧覆盖实现时表只剩 code 键，下列断言必失败。
    let legacy = legacy_code_key_cover(&source.ability_behaviors, semantic_code());
    assert_ne!(table, &legacy, "reason=legacy_overwrite_rejected");
    assert_eq!(legacy.len(), 1, "reason=legacy_defect_is_real");
    assert!(!legacy.contains_key(&definition_id(ALIAS_FIRST)));
    assert_ne!(
        primitives(&defs, ALIAS_FIRST),
        primitives(&defs, ALIAS_LAST),
        "reason=distinct_masks_reach_effect_chain"
    );
    assert!(primitives(&defs, ALIAS_FIRST).contains(&EffectKind::Channel));
    assert!(primitives(&defs, ALIAS_LAST).contains(&EffectKind::SummonUnit));
    assert!(!primitives(&defs, ALIAS_FIRST).contains(&EffectKind::SummonUnit));
}

/// alias 键优先、code 键回落，回落值取 alias 升序首个非空（[取舍]）。
#[test]
fn alias_key_wins_and_code_key_falls_back_to_first_non_empty() {
    let defs = freeze_definitions(&shared_code_content()).expect("reason=freeze_ok");
    let table = defs.ability_behaviors();
    let code = semantic_code();
    assert_eq!(
        table.get(&code),
        Some(&MASK_FIRST),
        "reason=code_fallback_key"
    );
    assert_ne!(
        table.get(&code),
        Some(&MASK_LAST),
        "reason=not_last_non_empty"
    );
    assert!(
        !table.contains_key(&definition_id(ALIAS_MIDDLE)),
        "reason=middle_alias_has_no_row"
    );
    // 无自身行的 alias 经 code 回落键取得首个别名掩码，不是末个。
    let middle = primitives(&defs, ALIAS_MIDDLE);
    assert_eq!(
        middle,
        primitives(&defs, ALIAS_FIRST),
        "reason=code_fallback"
    );
    assert_ne!(
        middle,
        primitives(&defs, ALIAS_LAST),
        "reason=fallback_is_real"
    );
    assert!(middle.contains(&EffectKind::Channel));
    // 反例元断言：恒按语义码查表的旧实现无法区分首 / 末个 alias。
    assert_eq!(
        middle,
        legacy_code_only_kinds(&defs, code),
        "reason=fallback_matches_code_only_chain"
    );
    assert_ne!(
        primitives(&defs, ALIAS_LAST),
        legacy_code_only_kinds(&defs, code),
        "reason=alias_priority_is_real"
    );
    assert_ne!(
        definition_id(ALIAS_FIRST),
        code,
        "reason=alias_and_code_key_spaces_are_distinct"
    );
}

/// 稳定序：空掩码跳过、同 alias 重复行 keep-first、回落取首个非空。
#[test]
fn stable_order_skips_empty_masks_and_keeps_first_duplicate() {
    let mut source = content(
        vec![
            ability(ALIAS_FIRST, CODE),
            ability(ALIAS_MIDDLE, CODE),
            ability(ALIAS_LAST, CODE),
        ],
        vec![
            row(ALIAS_MIDDLE, 0),
            row(ALIAS_FIRST, MASK_FIRST),
            row(ALIAS_FIRST, MASK_LAST),
            row(ALIAS_LAST, MASK_LAST),
        ],
    );
    let defs = freeze_definitions(&source).expect("reason=freeze_ok");
    let table = defs.ability_behaviors();
    assert_eq!(
        table.get(&definition_id(ALIAS_FIRST)),
        Some(&MASK_FIRST),
        "reason=keep_first_for_same_alias"
    );
    assert_eq!(
        table.get(&definition_id(ALIAS_MIDDLE)),
        Some(&0),
        "reason=empty_mask_row_is_not_dropped_or_overwritten"
    );
    assert_eq!(
        table.get(&semantic_code()),
        Some(&MASK_FIRST),
        "reason=first_non_empty_by_alias_order"
    );
    assert_ne!(
        table.get(&semantic_code()),
        Some(&MASK_LAST),
        "reason=last_non_empty_defect_rejected"
    );
    // 反例元断言：把回落改成取末个非空的缺陷态必失败。
    let legacy = legacy_code_key_cover(&source.ability_behaviors, semantic_code());
    assert_eq!(legacy.get(&semantic_code()), Some(&MASK_LAST));
    assert_ne!(table.get(&semantic_code()), legacy.get(&semantic_code()));
    // 空表路径不追加任何段，`defs_hash` 与裸定义一致。
    source.ability_behaviors.clear();
    let bare = freeze_definitions(&source).expect("reason=bare_freeze_ok");
    assert!(bare.ability_behaviors().is_empty(), "reason=empty_registry");
    assert_ne!(
        bare.content_hash(),
        defs.content_hash(),
        "reason=hash_is_real"
    );
}

/// `compute_defs_hash` 随键变化、布局不变、golden 两次实跑一致。
#[test]
fn defs_hash_follows_key_space_with_unchanged_layout() {
    let source = shared_code_content();
    let first = freeze_definitions(&source).expect("reason=freeze_first");
    let second = freeze_definitions(&source).expect("reason=freeze_second");
    assert_eq!(
        first.content_hash(),
        second.content_hash(),
        "reason=golden_twice"
    );
    // 同一份冻结定义，仅把键空间换成单 code 键的旧覆盖表，内容身份即变化。
    let legacy = legacy_code_key_cover(&source.ability_behaviors, semantic_code());
    let old_style = first.clone().with_ability_behaviors(legacy);
    assert_ne!(
        first.content_hash(),
        old_style.content_hash(),
        "reason=key_space_changes_content_identity"
    );
    // 布局不变：既有尾部段仍按长度 / 键 / 掩码显式小端编码。
    let tail = include_str!("../../w3-core/src/gameplay_meta_slots.rs");
    assert!(tail.contains("hasher.write_u64(behaviors.len() as u64)"));
    assert!(tail.contains("hasher.write_u32(semantic_code)"));
    assert!(tail.contains("hasher.write_u64(mask)"));
    assert_eq!(
        ABILITY_BEHAVIOR_BITS.map(|(bit, _)| bit),
        [1 << 0, 1 << 1, 1 << 2, 1 << 3, 1 << 4, 1 << 5, 1 << 6],
        "reason=stable_bit_order"
    );
}

/// 缺表 / 中性夹具逐字节回落 C15 链；code 列为空时不写回落键。
#[test]
fn neutral_and_missing_table_fall_back_to_c15_chain() {
    let bare = freeze_definitions(&ContentDefs::default()).expect("reason=bare_ok");
    assert!(bare.ability_behaviors().is_empty(), "reason=no_segment");
    // 中性夹具两次构造内容身份逐字节一致，空表不追加任何定义哈希段。
    assert_eq!(
        bare.content_hash(),
        freeze_definitions(&ContentDefs::default())
            .expect("reason=bare_again")
            .content_hash(),
        "reason=byte_exact_neutral_identity"
    );
    let no_code = content(
        vec![ability(ALIAS_FIRST, "")],
        vec![row(ALIAS_FIRST, MASK_FIRST)],
    );
    let defs = freeze_definitions(&no_code).expect("reason=no_code_freeze_ok");
    assert_eq!(defs.ability_behaviors().len(), 1, "reason=alias_key_only");
    assert_eq!(
        defs.ability_behaviors().get(&definition_id(ALIAS_FIRST)),
        Some(&MASK_FIRST)
    );
    assert_eq!(
        definition_id(ALIAS_FIRST),
        *defs
            .ability_behaviors()
            .keys()
            .next()
            .expect("reason=one_key")
    );
    assert_ne!(
        bare.content_hash(),
        defs.content_hash(),
        "reason=truth_is_real"
    );
    assert!(primitives(&defs, ALIAS_FIRST).contains(&EffectKind::Channel));
    assert!(
        primitives(&bare, ALIAS_FIRST).is_empty(),
        "reason=no_primitive"
    );
}

/// FNV 派生键（alias 键与 code 回落键）碰撞 MUST 显式拒绝、不静默覆盖。
#[test]
fn fnv_derived_key_collision_is_rejected() {
    let colliding = content(
        vec![ability(&format!("code:{CODE}"), CODE)],
        vec![row(&format!("code:{CODE}"), MASK_FIRST)],
    );
    let error = freeze_definitions(&colliding).expect_err("reason=collision_rejected");
    assert_eq!(
        error,
        InjectError::AbilityBehaviorKeyCollision {
            key: semantic_code()
        },
        "reason=explicit_collision_error"
    );
    assert!(
        error.to_string().is_ascii(),
        "reason=english_structured_error"
    );
    // 元断言：换成不碰撞的 alias 后同一份行可正常注入，拒绝不是恒真。
    let safe = content(
        vec![ability(ALIAS_FIRST, CODE)],
        vec![row(ALIAS_FIRST, MASK_FIRST)],
    );
    let defs = freeze_definitions(&safe).expect("reason=safe_freeze_ok");
    assert_eq!(
        defs.ability_behaviors().len(),
        2,
        "reason=alias_and_code_keys"
    );
    assert_ne!(
        definition_id(ALIAS_FIRST),
        semantic_code(),
        "reason=distinct_derived_keys"
    );
}

/// `AbilityBehaviorRow` 列结构位表与内核 `ABILITY_BEHAVIOR_BITS` 逐位一致。
#[test]
fn behavior_row_bits_match_core_bit_table() {
    let content_bits = [
        BEHAVIOR_BIT_DAMAGE,
        BEHAVIOR_BIT_SUMMON_UNIT,
        BEHAVIOR_BIT_DISPEL,
        w3_content::BEHAVIOR_BIT_REVEAL,
        w3_content::BEHAVIOR_BIT_AREA_DAMAGE,
        w3_content::BEHAVIOR_BIT_POINT_TARGET,
        BEHAVIOR_BIT_CHANNEL,
    ];
    assert_eq!(
        ABILITY_BEHAVIOR_BITS.map(|(bit, _)| bit),
        content_bits,
        "reason=column_structure_bits"
    );
    let kinds: Vec<EffectKind> = ABILITY_BEHAVIOR_BITS
        .iter()
        .map(|(_, kind)| *kind)
        .collect();
    assert_eq!(kinds.len(), 7, "reason=seven_primitives");
    assert_ne!(MASK_FIRST, MASK_LAST, "reason=structure_is_not_constant");
}
