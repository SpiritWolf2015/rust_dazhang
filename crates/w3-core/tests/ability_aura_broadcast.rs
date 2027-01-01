//! C23 D1–D3 专项回归：14 个 `AURA_BUFFS` 光环静态语义表（code 字面量
//! 稳定序 / 唯一 / 213 白名单 / 只映射既有 `BuffStat`(2)）、纯函数查表
//! 出口与等级派生、既有 `auras` 每帧消费点「每帧重算、不叠加」广播、
//! 稳定 `EntityId` 受益序、命中 / 未命中回落 C22 链、双实例逐帧哈希 /
//! 快照一致、`first_difference()` 为 `None`、四处同步与三版本号 25、
//! golden hash 两次实跑、R1.4 不可移动性不动。
//!
//! 形态①第一证据：测试内构造反例 + 元断言防退化，让「表非稳定序 /
//! 混入未登记 code / 每帧叠加 `stat_mods` / 受益集不稳定 / 新增
//! `EffectKind` 码 / 槽位错配 / 改坏四处同步」缺陷态必失败、新实现
//! 必通过；第二证据「刻意改坏被测代码 A-B 验红」由主 agent 在 VM 跑
//! （本文件只保证可失败）。全部为内联合成原创整数，零文件 IO（除只读
//! `include_str!` 源码身份断言）、零资产、零外部依赖、零 `f64` /
//! `HashMap` / 墙钟 / 独立随机源 / `tick(dt)` 浮点秒制、零新增权威
//! 运行态字段（ADR 0001 / 0002 / 0004 / 0005）。数值真值不冻结进编译期
//! 默认常量；244 条 ≠ 213 code，实现状态仍「部分落地」，不冒充 213 个
//! code 逐项对齐或已人工验收。[取舍] 已知限制：短期 Buff 在光环存续期
//! 呈有界滚动稳态（`<= duration + 1`），「不叠加」只针对永久 `stat_mods`
//! 账本恒 0，`buff_categories` 不登记广播 Buff。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::ability_semantics::{code_id, semantics_by_code};
use w3_core::{
    AURA_BUFF_SEMANTICS, AbilityDef, AbilityLevelDef, AuraBuffKind, AuraBuffSemantic, AuraState,
    BuffInstance, Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, FactionSlot,
    FactionUnitRole, Frame, FrozenDefinitions, MatchConfig, RtsMatch, SIM_VERSION,
    SNAPSHOT_VERSION, SPELLAPI_PRIMITIVE_RULES, SimFixed, StaticWorld, UnitDef,
    aura_beneficiary_plan, aura_broadcast_effect, aura_broadcast_effects, aura_buff_semantic,
    decode_effect_kind, effect_kind_code,
};

const ABILITY: DefId = 9819;
const BUILDING_DEF: DefId = 701;
const WORKER_DEF: DefId = 702;
const CASTER: u8 = 1;
const TARGET_OWNER: u8 = 2;
const START_HP: i64 = 100;
/// `AHad`：Devotion armour，主槽 0 的命中夹具。
const HIT_CODE: DefId = code_id("AHad");
/// `Aapl`：Disease Cloud，14 类中唯一主槽 1 的槽位配对夹具。
const SLOT_ONE_CODE: DefId = code_id("Aapl");
/// `AOae`：Endurance 双列，次槽 1 的形状夹具。
const SECONDARY_CODE: DefId = code_id("AOae");
/// 刻意不在 C9 的 213 真 code 白名单 / 静态表内的未登记 code 反例。
const UNREGISTERED_CODE: DefId = code_id("ZZZZ");
/// 白名单内但属 `unsummonBuilding` 运行时动作的剩余固有盲区 code。
const BLIND_SPOT_CODE: DefId = code_id("Auns");

/// 14 条按 code 字面量升序的期望字面量表（测试内夹具，非第二套查表）。
const AURA_LITERALS: &[&str] = &[
    "AEah", "AEar", "AHab", "AHad", "AOac", "AOae", "AUau", "AUav", "Aabr", "Aakb", "Aapl", "Aarm",
    "Aasl", "Aoar",
];

/// 双列 value2 次槽为 1 的三个 code（[取舍] 静态形状口径）。
const DOUBLE_SLOT_LITERALS: &[&str] = &["AOae", "AUau", "Aasl"];

/// 中性等级真值（全 0 为缺表 / 合成 fixture）。
fn level() -> AbilityLevelDef {
    AbilityLevelDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        duration_frames: 0,
        hero_duration_frames: 0,
        area_raw: 0,
        range_raw: 0,
        data: [0i64; 9],
        data_fixed: [0i64; 9],
        targs_mask: 0,
        unit_id: 0,
        buff_id: 0,
        effect_id: 0,
    }
}

/// 注入等级真值：主槽 7 / 次槽 13 / 持续 4 帧，金额与时效可区分。
fn truth() -> AbilityLevelDef {
    let mut truth = level();
    truth.data[0] = 7;
    truth.data[1] = 13;
    truth.duration_frames = 4;
    truth
}

fn unit_defs() -> Vec<(DefId, UnitDef)> {
    vec![
        (
            BUILDING_DEF,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 0,
                damage: 0,
                range_raw: 0,
                supply: 0,
                train_frames: 1,
            },
        ),
        (
            WORKER_DEF,
            UnitDef {
                hp: 100,
                mana: 0,
                speed_raw: 3 << 16,
                damage: 1,
                range_raw: 10 << 16,
                supply: 1,
                train_frames: 1,
            },
        ),
    ]
}

fn ability(semantic_code: DefId, levels: Vec<AbilityLevelDef>) -> AbilityDef {
    AbilityDef {
        mana_cost: 0,
        cooldown_frames: 0,
        cast_frames: 0,
        behavior: 0,
        effects: Vec::new(),
        semantic_code,
        levels,
    }
}

fn definitions(def: AbilityDef, roles: BTreeMap<DefId, FactionUnitRole>) -> FrozenDefinitions {
    FrozenDefinitions::new(unit_defs(), vec![(ABILITY, def)], Vec::new(), Vec::new())
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
}

fn role(is_building: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot: FactionSlot::First,
        is_building,
        requires_blight: false,
        uprootable: false,
        is_worker: !is_building,
        is_undead: false,
    }
}

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).expect("reason=fixed_conversion"),
            y: SimFixed::ZERO,
            hp: START_HP,
            speed: SimFixed::from_raw(3 << 16),
            attack_damage: 1,
            attack_range: SimFixed::from_int(10).expect("reason=fixed_conversion"),
            unit_def,
            facing: 0,
        },
    )
}

/// 生产接缝：注入冻结定义 + 三单位（1 / 2 同阵营、3 异阵营）并推进一帧。
fn seeded(def: AbilityDef, roles: BTreeMap<DefId, FactionUnitRole>) -> (RtsMatch, u64) {
    let defs = definitions(def, roles);
    let content = defs.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0, WORKER_DEF))
        .expect("reason=spawn_1");
    sim.submit_command(spawn(CASTER, 2, 4, WORKER_DEF))
        .expect("reason=spawn_2");
    sim.submit_command(spawn(TARGET_OWNER, 3, 8, WORKER_DEF))
        .expect("reason=spawn_3");
    sim.step();
    (sim, content)
}

/// 经真实 `capture_snapshot` / `restore_snapshot` 路径登记光环运行态，
/// 不旁路手搓权威字段（沿用 `aura_effects.rs` 先例）。
fn inject_auras(sim: RtsMatch, content: u64, auras: BTreeMap<u32, AuraState>) -> RtsMatch {
    let mut snapshot = sim.capture_snapshot();
    snapshot.gameplay.auras = auras;
    RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok")
}

fn aura_map() -> BTreeMap<u32, AuraState> {
    let mut auras = BTreeMap::new();
    auras.insert(
        1,
        AuraState {
            source: EntityId::new(1).expect("reason=entity_id"),
            ability: ABILITY,
            remaining: 20,
            side: 0,
            radius_raw: 0,
            duration_frames: 0,
        },
    );
    auras
}

fn buffs(sim: &RtsMatch, id: u64) -> Vec<BuffInstance> {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == id)
        .expect("reason=entity_present")
        .gameplay
        .buffs
        .clone()
}

fn stat_damage(sim: &RtsMatch, id: u64) -> i64 {
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == id)
        .expect("reason=entity_present")
        .gameplay
        .stat_mods
        .damage
}

/// 定义层不变量：表条目与期望字面量表逐项一致。
fn order_matches(semantics: &[AuraBuffSemantic], literals: &[&str]) -> bool {
    semantics.len() == literals.len()
        && semantics
            .iter()
            .zip(literals)
            .all(|(entry, literal)| entry.code == code_id(literal))
}

/// 定义层不变量：code 逐条唯一。
fn unique_codes(semantics: &[AuraBuffSemantic]) -> bool {
    let set: BTreeSet<DefId> = semantics.iter().map(|entry| entry.code).collect();
    set.len() == semantics.len()
}

/// 定义层不变量：全部 code 都在 213 真 code 白名单内。
fn all_in_whitelist(semantics: &[AuraBuffSemantic]) -> bool {
    semantics
        .iter()
        .all(|entry| semantics_by_code(entry.code).is_some())
}

/// 定义层不变量：14 类只映射既有 `BuffStat`(2)，无新增码。
fn only_existing_buff_stat(semantics: &[AuraBuffSemantic]) -> bool {
    semantics
        .iter()
        .all(|entry| entry.kind == EffectKind::BuffStat && effect_kind_code(entry.kind) == 2)
}

/// 定义层不变量：主槽 / 双列次槽布局与 [取舍] 口径一致。
fn slot_layout_matches(semantics: &[AuraBuffSemantic]) -> bool {
    semantics.iter().all(|entry| {
        let main = if entry.code == code_id("Aapl") { 1 } else { 0 };
        let secondary = if DOUBLE_SLOT_LITERALS
            .iter()
            .any(|literal| code_id(literal) == entry.code)
        {
            1
        } else {
            0
        };
        entry.value_slot == main && entry.secondary_slot == secondary
    })
}

/// 形态①反例：表混入未登记 code。
fn injected_unregistered() -> Vec<AuraBuffSemantic> {
    let mut broken = AURA_BUFF_SEMANTICS.to_vec();
    broken.push(AuraBuffSemantic {
        code: UNREGISTERED_CODE,
        kind: EffectKind::BuffStat,
        value_slot: 0,
        secondary_slot: 0,
        aura_kind: AuraBuffKind::Armor,
    });
    broken
}

/// 形态①反例：槽位错配（恒取 slot 0）的旧实现，仅作元断言、不作查表出口。
fn legacy_fixed_slot_zero(semantic: &AuraBuffSemantic, level: &AbilityLevelDef) -> EffectDef {
    EffectDef {
        kind: semantic.kind,
        amount: level.data[0],
        duration_frames: level.duration_frames,
    }
}

/// 形态①反例：每帧 `saturating_add` 到永久账本的旧实现。
fn legacy_accumulate(amount: i64, frames: usize) -> i64 {
    (0..frames).fold(0i64, |ledger, _| ledger.saturating_add(amount))
}

/// 点 A 不变量：重复帧不累积永久 `stat_mods` 账本。
fn stat_mods_not_accumulated(damage: i64) -> bool {
    damage == 0
}

/// 稳定 `EntityId` 序（受益集判据）。
fn stable_beneficiary_ids(ids: &[u64]) -> Vec<u64> {
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    sorted
}

/// 形态①反例：受益集不稳定的旧实现。
fn unstable_beneficiary_ids(ids: &[u64]) -> Vec<u64> {
    let mut reversed = ids.to_vec();
    reversed.reverse();
    reversed
}

fn is_stable_order(ids: &[u64]) -> bool {
    ids.windows(2).all(|pair| pair[0] < pair[1])
}

/// 四处同步不变量：`auras` 仍在状态哈希 / 差异诊断 / 容器内 / 快照结构中。
fn four_sync_intact(gameplay_src: &str, snapshot_src: &str) -> bool {
    gameplay_src.contains("hasher.write_u64(self.auras.len() as u64)")
        && gameplay_src.contains("return Some(\"auras\")")
        && gameplay_src.contains("pub auras: BTreeMap<u32, AuraState>")
        && snapshot_src.contains("pub gameplay: WorldGameplayState")
}

// ---------------------------------------------------------------------------
// 4.1：静态表 14 条稳定序 / 唯一 / 白名单 / 只映射既有 BuffStat
// ---------------------------------------------------------------------------

#[test]
fn semantics_are_fourteen_sorted_unique_whitelisted_and_only_buff_stat() {
    assert_eq!(AURA_BUFF_SEMANTICS.len(), 14, "reason=fourteen_entries");
    assert_eq!(AURA_LITERALS.len(), 14, "reason=fourteen_literals");
    assert!(
        order_matches(AURA_BUFF_SEMANTICS, AURA_LITERALS),
        "reason=code_literal_stable_order"
    );
    assert!(unique_codes(AURA_BUFF_SEMANTICS), "reason=unique_codes");
    assert!(
        all_in_whitelist(AURA_BUFF_SEMANTICS),
        "reason=all_in_213_whitelist"
    );
    assert!(
        only_existing_buff_stat(AURA_BUFF_SEMANTICS),
        "reason=only_existing_buff_stat_2"
    );
    assert!(
        slot_layout_matches(AURA_BUFF_SEMANTICS),
        "reason=slot_layout"
    );
    // 元断言：期望字面量表本身升序且唯一，防期望表退化成恒真。
    let mut sorted = AURA_LITERALS.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, AURA_LITERALS, "reason=literals_are_sorted");
    let unique: BTreeSet<&str> = AURA_LITERALS.iter().copied().collect();
    assert_eq!(unique.len(), 14, "reason=literals_are_unique");
    // 缺陷态 ①：表非稳定序必失败。
    let mut broken = AURA_BUFF_SEMANTICS.to_vec();
    broken.swap(2, 9);
    assert!(
        !order_matches(&broken, AURA_LITERALS),
        "reason=defect_order_must_fail"
    );
    assert!(
        order_matches(AURA_BUFF_SEMANTICS, AURA_LITERALS),
        "reason=formal_order_passes"
    );
    // 缺陷态 ②：混入未登记 code 必失败。
    let injected = injected_unregistered();
    assert!(
        !all_in_whitelist(&injected),
        "reason=defect_unregistered_must_fail"
    );
    assert_eq!(injected.len(), 15, "reason=defect_has_fifteen_entries");
    assert_eq!(aura_buff_semantic(UNREGISTERED_CODE), None);
}

// ---------------------------------------------------------------------------
// 4.1 / 4.2：查表出口纯函数与等级派生（金额 / 时效 / 槽位配对）
// ---------------------------------------------------------------------------

#[test]
fn lookup_and_derivation_are_pure_and_slot_paired() {
    for literal in AURA_LITERALS {
        let code = code_id(literal);
        let first = aura_buff_semantic(code).expect("reason=entry_present");
        let second = aura_buff_semantic(code).expect("reason=entry_present");
        assert_eq!(first, second, "reason=pure_lookup");
        assert_eq!(first.code, code, "reason=lookup_key_matches");
    }
    assert_eq!(
        aura_buff_semantic(UNREGISTERED_CODE),
        None,
        "reason=unregistered_code_has_no_semantic"
    );
    assert_eq!(
        aura_buff_semantic(BLIND_SPOT_CODE),
        None,
        "reason=blind_spot_code_has_no_semantic"
    );
    let truth = truth();
    let hit = aura_buff_semantic(HIT_CODE).expect("reason=hit_present");
    assert_eq!(
        aura_broadcast_effect(hit, &truth),
        EffectDef {
            kind: EffectKind::BuffStat,
            amount: truth.data[hit.value_slot as usize],
            duration_frames: truth.duration_frames,
        },
        "reason=derives_amount_and_duration"
    );
    let slot_one = aura_buff_semantic(SLOT_ONE_CODE).expect("reason=slot_one_present");
    assert_eq!(
        aura_broadcast_effect(slot_one, &truth).amount,
        truth.data[1],
        "reason=main_slot_one"
    );
    assert_ne!(
        aura_broadcast_effect(hit, &truth).amount,
        aura_broadcast_effect(slot_one, &truth).amount,
        "reason=slot_matters"
    );
    let secondary = aura_buff_semantic(SECONDARY_CODE).expect("reason=secondary_present");
    assert_eq!(secondary.secondary_slot, 1, "reason=double_column_shape");
    assert_eq!(
        aura_broadcast_effect(secondary, &truth).amount,
        truth.data[0],
        "reason=secondary_slot_is_shape_only"
    );
    // 缺陷态 ③：槽位错配（恒取 slot 0）必与正式派生不同。
    let legacy = legacy_fixed_slot_zero(slot_one, &truth);
    assert_eq!(legacy.amount, truth.data[0], "reason=defect_slot_zero");
    assert_ne!(
        aura_broadcast_effect(slot_one, &truth),
        legacy,
        "reason=defect_slot_pairing_must_fail"
    );
}

// ---------------------------------------------------------------------------
// 4.1 / 4.4：码表 / 三版本号 / 内容身份 / 244 条 / 37 变体不变
// ---------------------------------------------------------------------------

#[test]
fn versions_kind_table_rules_and_defs_hash_identity_stay_stable() {
    for code in 0..=20u8 {
        assert_eq!(
            effect_kind_code(decode_effect_kind(code).expect("reason=code_present")),
            code,
            "reason=stable_code_roundtrip"
        );
    }
    assert_eq!(decode_effect_kind(21), None, "reason=no_new_code");
    assert_eq!(SNAPSHOT_VERSION, 31, "reason=snapshot_version_26");
    assert_eq!(SIM_VERSION, 31, "reason=sim_version_26");
    // 只读源码身份断言（编译期 `include_str!`），不构成 crate 依赖、
    // 不改 `Cargo.toml` / 线格式；`w3-net` 侧本批零改动。
    let net_src = include_str!("../../w3-net/src/packet.rs");
    assert!(
        net_src.contains("pub const PROTOCOL_VERSION: u8 = 31;"),
        "reason=protocol_version_26"
    );
    let gameplay_src = include_str!("../src/gameplay.rs");
    assert!(
        !gameplay_src.contains("AURA_BUFF_SEMANTICS"),
        "reason=table_not_hashed"
    );
    assert!(
        !gameplay_src.contains("ability_aura_broadcast"),
        "reason=module_not_hashed"
    );
    assert!(
        gameplay_src.contains("hasher.write_u32(def.semantic_code)"),
        "reason=layout_unchanged"
    );
    assert_eq!(
        SPELLAPI_PRIMITIVE_RULES.len(),
        244,
        "reason=244_rules_unchanged"
    );
    let actions: BTreeSet<String> = SPELLAPI_PRIMITIVE_RULES
        .iter()
        .map(|rule| format!("{:?}", rule.action))
        .collect();
    assert_eq!(actions.len(), 37, "reason=37_variants_unchanged");
    let (sim, _) = match_with_hit();
    let snapshot = sim.capture_snapshot();
    assert_eq!(snapshot.version, 31, "reason=snapshot_header_version_26");
    assert_eq!(snapshot.sim_version, 31, "reason=snapshot_header_sim_26");
}

/// 命中夹具的快捷构造（注入等级真值、无阵营角色）。
fn match_with_hit() -> (RtsMatch, u64) {
    seeded(ability(HIT_CODE, vec![truth()]), BTreeMap::new())
}

// ---------------------------------------------------------------------------
// 4.2：每帧广播派生金额 / 时效与稳定 EntityId 受益序
// ---------------------------------------------------------------------------

#[test]
fn broadcast_plan_derives_from_auras_and_keeps_stable_order() {
    let defs = definitions(ability(HIT_CODE, vec![truth()]), BTreeMap::new());
    let source = EntityId::new(1).expect("reason=entity_id");
    let auras = vec![
        AuraState {
            source,
            ability: ABILITY,
            remaining: 20,
            side: 0,
            radius_raw: 0,
            duration_frames: 0,
        },
        AuraState {
            source: EntityId::new(2).expect("reason=entity_id"),
            ability: ABILITY,
            remaining: 20,
            side: 0,
            radius_raw: 0,
            duration_frames: 0,
        },
    ];
    let derived = aura_broadcast_effects(&auras, &defs, &BTreeMap::new());
    let truth = truth();
    assert_eq!(derived.len(), 2, "reason=two_auras_two_derived");
    assert!(
        derived.iter().all(|(_, effect)| *effect
            == EffectDef {
                kind: EffectKind::BuffStat,
                amount: truth.data[0],
                duration_frames: truth.duration_frames,
            }),
        "reason=derived_amount_and_duration"
    );
    // 缺表 / 未登记 code / 合成 fixture 纯函数层不派生，回落 C22 链。
    let unregistered = definitions(ability(UNREGISTERED_CODE, vec![truth]), BTreeMap::new());
    assert!(aura_broadcast_effects(&auras, &unregistered, &BTreeMap::new()).is_empty());
    let no_levels = definitions(ability(HIT_CODE, Vec::new()), BTreeMap::new());
    assert!(aura_broadcast_effects(&auras, &no_levels, &BTreeMap::new()).is_empty());
    let synthetic = definitions(ability(HIT_CODE, vec![level()]), BTreeMap::new());
    assert!(aura_broadcast_effects(&auras, &synthetic, &BTreeMap::new()).is_empty());
    // 受益集按稳定 EntityId 序（units 由 BTreeMap 键序传入）。
    let units = vec![
        (EntityId::new(1).expect("reason=id"), CASTER, true),
        (EntityId::new(2).expect("reason=id"), CASTER, true),
        (EntityId::new(3).expect("reason=id"), TARGET_OWNER, true),
    ];
    let plan = aura_beneficiary_plan(&derived, &units);
    assert_eq!(plan.len(), 4, "reason=two_auras_two_beneficiaries");
    assert_eq!(
        plan.iter().map(|(id, _)| id.value()).collect::<Vec<_>>(),
        vec![1, 2, 1, 2],
        "reason=stable_entity_order"
    );
    // 缺陷态：受益集不稳定（units 逆序）必与正式计划不同。
    let mut reversed = units.clone();
    reversed.reverse();
    assert_ne!(
        aura_beneficiary_plan(&derived, &reversed),
        plan,
        "reason=defect_unstable_units"
    );
}

#[test]
fn broadcast_derives_amount_duration_and_stable_beneficiaries() {
    let (sim, content) = match_with_hit();
    let mut sim = inject_auras(sim, content, aura_map());
    sim.step();
    let truth = truth();
    for id in [1u64, 2] {
        let buffs = buffs(&sim, id);
        assert_eq!(buffs.len(), 1, "reason=one_short_term_buff");
        assert_eq!(
            buffs[0],
            BuffInstance {
                kind: EffectKind::BuffStat,
                amount: truth.data[0],
                remaining: truth.duration_frames,
                undispellable: false,
                refresh_frames: 0,
            },
            "reason=derived_amount_and_duration"
        );
        assert_eq!(stat_damage(&sim, id), 0, "reason=stat_mods_not_accumulated");
    }
    assert!(
        buffs(&sim, 3).is_empty(),
        "reason=other_owner_is_not_beneficiary"
    );
    assert_eq!(
        sim.capture_snapshot()
            .gameplay
            .auras
            .get(&1)
            .expect("reason=aura_present")
            .remaining,
        19,
        "reason=retain_semantics_unchanged"
    );
}

#[test]
fn repeated_frames_do_not_accumulate_stat_mods() {
    let (sim, content) = match_with_hit();
    let mut sim = inject_auras(sim, content, aura_map());
    let truth = truth();
    for frame in 0..6 {
        sim.step();
        assert_eq!(
            stat_damage(&sim, 1),
            0,
            "reason=no_accumulation frame={frame}"
        );
        assert_eq!(
            stat_damage(&sim, 2),
            0,
            "reason=no_accumulation frame={frame}"
        );
        let buffs = buffs(&sim, 1);
        assert!(
            buffs.len() <= truth.duration_frames as usize + 1,
            "reason=short_term_buff_lifetime"
        );
        assert!(
            buffs
                .iter()
                .all(|buff| buff.remaining <= truth.duration_frames),
            "reason=remaining_bounded_by_duration"
        );
    }
    // 缺陷态 ④：每帧叠加永久账本的旧实现必累积、且必失败同一不变量。
    let legacy = legacy_accumulate(truth.data[0], 6);
    assert!(legacy > 0, "reason=defect_state_accumulates");
    assert_ne!(legacy, stat_damage(&sim, 1), "reason=defect_differs");
    assert!(
        !stat_mods_not_accumulated(legacy),
        "reason=defect_fails_invariant"
    );
    assert!(
        stat_mods_not_accumulated(stat_damage(&sim, 1)),
        "reason=formal_passes_invariant"
    );
}

#[test]
fn beneficiaries_follow_stable_entity_id_order() {
    let (sim, content) = match_with_hit();
    let mut auras = aura_map();
    auras.insert(
        2,
        AuraState {
            source: EntityId::new(2).expect("reason=entity_id"),
            ability: ABILITY,
            remaining: 20,
            side: 0,
            radius_raw: 0,
            duration_frames: 0,
        },
    );
    let mut sim = inject_auras(sim, content, auras);
    sim.step();
    // 两条光环按 BTreeMap 键序 × 稳定 EntityId 受益序各派生一条短期 Buff。
    assert_eq!(buffs(&sim, 1).len(), 2, "reason=two_auras_first_unit");
    assert_eq!(buffs(&sim, 2).len(), 2, "reason=two_auras_second_unit");
    assert!(buffs(&sim, 3).is_empty(), "reason=other_owner_excluded");
    let stable = stable_beneficiary_ids(&[3, 1, 2]);
    assert_eq!(stable, vec![1, 2, 3], "reason=stable_sort");
    // 缺陷态 ⑤：受益集不稳定必失败同一不变量。
    let unstable = unstable_beneficiary_ids(&[1, 2, 3]);
    assert_ne!(unstable, stable, "reason=defect_unstable_differs");
    assert!(
        !is_stable_order(&unstable),
        "reason=defect_fails_stable_invariant"
    );
    assert!(is_stable_order(&stable), "reason=formal_passes");
}

// ---------------------------------------------------------------------------
// 4.2：命中 / 未命中回落 C22 链（含未登记 code / 缺表 / 合成 fixture）
// ---------------------------------------------------------------------------

#[test]
fn hit_and_miss_fall_back_to_c22_chain() {
    let neutral = |code: DefId, levels: Vec<AbilityLevelDef>| {
        let (sim, content) = seeded(ability(code, levels), BTreeMap::new());
        let mut sim = inject_auras(sim, content, aura_map());
        for _ in 0..3 {
            sim.step();
        }
        sim
    };
    // 命中：广播派生短期 Buff，永久账本不叠加。
    let hit = neutral(HIT_CODE, vec![truth()]);
    assert!(!buffs(&hit, 1).is_empty(), "reason=hit_broadcasts");
    assert_eq!(stat_damage(&hit, 1), 0, "reason=hit_stat_mods_neutral");
    // 未命中四种：未登记 code / 固有盲区 / 缺表 / 合成 fixture。
    for (code, levels) in [
        (UNREGISTERED_CODE, vec![truth()]),
        (BLIND_SPOT_CODE, vec![truth()]),
        (HIT_CODE, Vec::new()),
        (HIT_CODE, vec![level()]),
    ] {
        let miss = neutral(code, levels);
        assert!(buffs(&miss, 1).is_empty(), "reason=miss_no_broadcast");
        assert_eq!(stat_damage(&miss, 1), 0, "reason=miss_keeps_stat_mods");
        assert_eq!(
            miss.capture_snapshot()
                .gameplay
                .auras
                .get(&1)
                .expect("reason=aura_present")
                .remaining,
            17,
            "reason=miss_only_retain_advances"
        );
    }
    // 元断言：命中态与未命中态 MUST 可分辨，防「回落」退化成恒真。
    assert_ne!(
        buffs(&hit, 1),
        buffs(&neutral(HIT_CODE, Vec::new()), 1),
        "reason=hit_and_miss_differ"
    );
}

// ---------------------------------------------------------------------------
// 4.3：双实例逐帧哈希 / 快照一致、差异诊断与快照往返
// ---------------------------------------------------------------------------

#[test]
fn dual_instance_hash_snapshot_and_first_difference() {
    let make = || {
        let (sim, content) = match_with_hit();
        inject_auras(sim, content, aura_map())
    };
    let mut first = make();
    let mut second = make();
    for frame in 0..12 {
        if frame % 2 == 0 {
            first.step();
            second.step();
        } else {
            second.step();
            first.step();
        }
        assert_eq!(
            first.compute_state_hash(),
            second.compute_state_hash(),
            "reason=dual_instance_hash frame={frame}"
        );
        assert_eq!(
            first.capture_snapshot(),
            second.capture_snapshot(),
            "reason=dual_instance_snapshot frame={frame}"
        );
        assert_eq!(
            first.first_difference(&second),
            None,
            "reason=no_divergence"
        );
    }
    let snapshot = first.capture_snapshot();
    let content = snapshot.content_hash;
    let restored = RtsMatch::restore_snapshot(snapshot.clone(), StaticWorld::default(), content)
        .expect("reason=snapshot_restore_ok");
    assert_eq!(first.compute_state_hash(), restored.compute_state_hash());
    assert_eq!(first.first_difference(&restored), None);
    assert_eq!(
        snapshot.gameplay.auras,
        restored.capture_snapshot().gameplay.auras,
        "reason=four_sync_auras_roundtrip"
    );
}

#[test]
fn golden_hash_two_runs_agree_and_truth_changes_identity() {
    let build_defs = || definitions(ability(HIT_CODE, vec![truth()]), BTreeMap::new());
    let first = build_defs().content_hash();
    let second = build_defs().content_hash();
    assert_eq!(first, second, "reason=golden_twice");
    let neutral = definitions(ability(HIT_CODE, vec![level()]), BTreeMap::new());
    assert_ne!(
        first,
        neutral.content_hash(),
        "reason=truth_changes_identity"
    );
    let other = definitions(ability(SECONDARY_CODE, vec![truth()]), BTreeMap::new());
    assert_ne!(first, other.content_hash(), "reason=code_changes_identity");
    assert_eq!(SNAPSHOT_VERSION, 31);
    assert_eq!(SIM_VERSION, 31);
}

// ---------------------------------------------------------------------------
// 4.3：R1.4 建筑 / 资源点不可移动性不动
// ---------------------------------------------------------------------------

#[test]
fn r1_4_buildings_never_gain_move_eligibility() {
    let roles: BTreeMap<DefId, FactionUnitRole> =
        [(BUILDING_DEF, role(true)), (WORKER_DEF, role(false))]
            .into_iter()
            .collect();
    let defs = definitions(ability(HIT_CODE, vec![truth()]), roles);
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 0x5eed,
            logic_fps: 30,
            content_hash: defs.content_hash(),
        },
        StaticWorld::default(),
        defs,
    );
    sim.submit_command(spawn(CASTER, 1, 0, BUILDING_DEF))
        .expect("reason=building_spawn");
    sim.submit_command(spawn(CASTER, 2, 2, WORKER_DEF))
        .expect("reason=worker_spawn");
    sim.step();
    let tables = sim.definition_tables();
    assert!(
        !tables.is_movable_def(BUILDING_DEF),
        "reason=building_not_movable"
    );
    assert!(tables.is_movable_def(WORKER_DEF), "reason=worker_movable");
    let selection = [
        EntityId::new(1).expect("reason=id"),
        EntityId::new(2).expect("reason=id"),
    ];
    assert_eq!(
        sim.movable_selection(&selection),
        vec![EntityId::new(2).expect("reason=id")],
        "reason=only_movable_units"
    );
    assert_ne!(
        sim.movable_selection(&selection),
        selection.to_vec(),
        "reason=filter_is_not_identity"
    );
}

// ---------------------------------------------------------------------------
// 4.4 / 5.2：形态①第一证据汇总（缺陷态必失败、新实现必通过）
// ---------------------------------------------------------------------------

#[test]
fn reverse_assertions_cover_defect_states() {
    // 缺陷态 ①：表非稳定序。
    let mut broken = AURA_BUFF_SEMANTICS.to_vec();
    broken.swap(0, 13);
    assert!(order_matches(AURA_BUFF_SEMANTICS, AURA_LITERALS));
    assert!(unique_codes(AURA_BUFF_SEMANTICS));
    assert!(
        !order_matches(&broken, AURA_LITERALS),
        "reason=defect_1_order"
    );
    // 缺陷态 ②：混入未登记 code / 只映射 BuffStat 被改坏。
    let injected = injected_unregistered();
    assert!(!all_in_whitelist(&injected), "reason=defect_2_inject");
    assert_eq!(aura_buff_semantic(UNREGISTERED_CODE), None);
    let mut wrong_kind = AURA_BUFF_SEMANTICS.to_vec();
    wrong_kind[0].kind = EffectKind::Damage;
    assert!(
        !only_existing_buff_stat(&wrong_kind),
        "reason=defect_2_mapping"
    );
    assert!(only_existing_buff_stat(AURA_BUFF_SEMANTICS));
    // 缺陷态 ③：新增 `EffectKind` 码（C2 码 0–20 之外）。
    assert_eq!(decode_effect_kind(21), None, "reason=defect_3_code");
    // 缺陷态 ④：每帧叠加永久账本。
    let legacy = legacy_accumulate(7, 4);
    assert_eq!(legacy, 28, "reason=defect_4_ledger");
    assert!(!stat_mods_not_accumulated(legacy), "reason=defect_4_fails");
    // 缺陷态 ⑤：受益集不稳定 / 槽位错配。
    let unstable = unstable_beneficiary_ids(&[1, 2, 3]);
    assert!(!is_stable_order(&unstable), "reason=defect_5_order");
    assert!(is_stable_order(&stable_beneficiary_ids(&[3, 1, 2])));
    let truth = truth();
    let slot_one = aura_buff_semantic(SLOT_ONE_CODE).expect("reason=slot_one_present");
    assert_eq!(
        legacy_fixed_slot_zero(slot_one, &truth).amount,
        truth.data[0],
        "reason=defect_5_slot"
    );
    assert_eq!(
        aura_broadcast_effect(slot_one, &truth).amount,
        truth.data[1],
        "reason=formal_slot_one"
    );
    // 缺陷态 ⑥：改坏 `auras` 四处同步（哈希 / 差异诊断 / 容器 / 快照）。
    let gameplay_src = include_str!("../src/gameplay.rs");
    let snapshot_src = include_str!("../src/snapshot.rs");
    assert!(
        four_sync_intact(gameplay_src, snapshot_src),
        "reason=four_sync_formal_passes"
    );
    let broken_hash = gameplay_src.replace("hasher.write_u64(self.auras.len() as u64)", "");
    assert!(
        !four_sync_intact(&broken_hash, snapshot_src),
        "reason=defect_6_hash_sync"
    );
    let broken_diff = gameplay_src.replace("return Some(\"auras\")", "");
    assert!(
        !four_sync_intact(&broken_diff, snapshot_src),
        "reason=defect_6_diff_sync"
    );
    let broken_snapshot = snapshot_src.replace("pub gameplay: WorldGameplayState", "");
    assert!(
        !four_sync_intact(gameplay_src, &broken_snapshot),
        "reason=defect_6_snapshot_sync"
    );
    // 正式态再确认：14 条 / 白名单 / 稳定序 / 只映射既有码全通过。
    assert_eq!(AURA_BUFF_SEMANTICS.len(), 14);
    assert!(all_in_whitelist(AURA_BUFF_SEMANTICS));
    assert!(slot_layout_matches(AURA_BUFF_SEMANTICS));
}
