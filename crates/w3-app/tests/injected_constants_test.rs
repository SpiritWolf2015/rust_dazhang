//! 全量机制常量注入回归（块一）：本机导出 misc 表 → `from_slk_tables` →
//! `freeze_definitions` → 内核 7 段冻结常量。
//!
//! 全部为合成 fixture（内容层自定义列名 + 原创整数），不读任何真实导出数据、
//! 不入库、不打印真值（ADR 0001 / 0004）。验证三件事：
//! ① 缺表 / 缺列逐字段回落 `SYNTHETIC_*`，`content_hash` 与既有 fallback
//!    逐字节一致、既有行为不变；② 注入值逐段覆盖常量并改变 `content_hash`；
//! ③ `CODEBUDDY.md §5` 形态①反向验证：漏注入退化态必失败、正式态必通过，
//!    元断言防「缺陷态必失败」退化成恒真。

use w3_app::inject::freeze_definitions;
use w3_content::{DefinitionTables, SlkTable, from_slk_tables};
use w3_core::{
    AttackMode, CombatConstants, FrozenDefinitions, SYNTHETIC_ABILITY_SYSTEM_CONSTANTS,
    SYNTHETIC_BUYBACK_CONSTANTS, SYNTHETIC_CREEP_CONSTANTS, SYNTHETIC_FACTION_MECHANICS,
    SYNTHETIC_ITEM_SHOP_CONSTANTS, SYNTHETIC_REVIVE_CONSTANTS, SYNTHETIC_TOWN_HALL_CONSTANTS,
};

/// 覆盖 7 段的合成注入补丁（每段至少 2 个字段）。
const MISC_JSON: &str = r#"{
  "records": [{
    "revive_gold_base": 111, "revive_frames_cap": 222,
    "town_hall_tier2_gold": 333, "town_hall_frames": 44,
    "faction_day_frames": 555, "faction_stealth_detect_radius": 666,
    "faction_opening_phase_offset_frames": 120,
    "ability_zone_frames": 77, "ability_proc_modulus": 88, "ability_rng_mix_salt": 99,
    "item_shop_bag_slots": 6, "item_shop_sell_ratio_percent": 42,
    "item_shop_town_portal_cast_frames": 13,
    "creep_acquisition_range_raw": 1234, "creep_camp_tier_0": 9,
    "creep_day_frames": 500, "creep_ai_decision_period": 6,
    "melee_buyback_lumber_base": 10, "melee_buyback_lumber_cap": 200
  }]
}"#;

fn table(json: &str) -> SlkTable {
    serde_json::from_str(json).expect("reason=synthetic_slk_table_is_valid")
}

fn freeze(misc: Option<&SlkTable>) -> FrozenDefinitions {
    let content = from_slk_tables(&DefinitionTables {
        misc,
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_ok");
    freeze_definitions(&content).expect("reason=freeze_definitions_ok")
}

#[test]
fn missing_misc_table_falls_back_to_synthetic_without_changing_content_hash() {
    let fallback = freeze(None);
    let empty = FrozenDefinitions::empty();
    assert_eq!(
        fallback.content_hash(),
        empty.content_hash(),
        "reason=missing_table_must_not_change_defs_hash"
    );
    assert_eq!(fallback.revive_constants(), &SYNTHETIC_REVIVE_CONSTANTS);
    assert_eq!(
        fallback.town_hall_constants(),
        &SYNTHETIC_TOWN_HALL_CONSTANTS
    );
    assert_eq!(fallback.faction_mechanics(), &SYNTHETIC_FACTION_MECHANICS);
    assert_eq!(
        fallback.ability_system().constants,
        SYNTHETIC_ABILITY_SYSTEM_CONSTANTS
    );
    assert_eq!(
        fallback.item_shop().constants,
        SYNTHETIC_ITEM_SHOP_CONSTANTS
    );
    assert_eq!(fallback.creep_constants(), &SYNTHETIC_CREEP_CONSTANTS);
    assert_eq!(
        fallback.melee_mechanisms().buyback,
        SYNTHETIC_BUYBACK_CONSTANTS
    );
}

#[test]
fn all_seven_constant_segments_are_injected_and_change_content_hash() {
    let misc = table(MISC_JSON);
    let injected = freeze(Some(&misc));
    let fallback_hash = freeze(None).content_hash();
    assert_ne!(
        injected.content_hash(),
        fallback_hash,
        "reason=injection_changes_defs_hash"
    );

    // 复活：注入 2 字段，未注入字段保持 SYNTHETIC。
    assert_eq!(injected.revive_constants().gold_base, 111);
    assert_eq!(injected.revive_constants().frames_cap, 222);
    assert_eq!(
        injected.revive_constants().lumber_base,
        SYNTHETIC_REVIVE_CONSTANTS.lumber_base
    );
    // 主城升级。
    assert_eq!(injected.town_hall_constants().tier2_gold, 333);
    assert_eq!(injected.town_hall_constants().frames, 44);
    // 族特色机制。
    assert_eq!(injected.faction_mechanics().day_frames, 555);
    assert_eq!(injected.faction_mechanics().stealth_detect_radius, 666);
    // 块十六：R10.2 开局相位偏移补丁列注入生效。
    assert_eq!(
        injected.faction_mechanics().opening_phase_offset_frames,
        120
    );
    // 技能系统（只替换 constants，清单保持）。
    assert_eq!(injected.ability_system().constants.zone_frames, 77);
    assert_eq!(injected.ability_system().constants.proc_modulus, 88);
    assert_eq!(injected.ability_system().constants.rng_mix_salt, 99);
    // 商店 / 道具。
    assert_eq!(injected.item_shop().constants.bag_slots, 6);
    assert_eq!(injected.item_shop().constants.sell_ratio_percent, 42);
    assert_eq!(injected.item_shop().constants.town_portal_cast_frames, 13);
    // 野怪剩余常量。
    assert_eq!(injected.creep_constants().acquisition_range_raw, 1234);
    assert_eq!(injected.creep_constants().camp_tiers[0], 9);
    assert_eq!(injected.creep_constants().day_frames, 500);
    assert_eq!(injected.creep_constants().ai_decision_period, 6);
    // 买活木材段。
    assert_eq!(injected.melee_mechanisms().buyback.lumber_base, 10);
    assert_eq!(injected.melee_mechanisms().buyback.lumber_cap, 200);
}

/// 形态①不变量：正式注入态 MUST 同时满足「哈希变化 + 复活基数被覆盖」。
fn injection_is_effective(defs: &FrozenDefinitions, fallback_hash: u64) -> bool {
    defs.content_hash() != fallback_hash && defs.revive_constants().gold_base == 111
}

#[test]
fn reverse_validation_omitted_patch_formal_passes_the_assertion() {
    let injected = freeze(Some(&table(MISC_JSON)));
    let fallback_hash = freeze(None).content_hash();
    assert!(
        injection_is_effective(&injected, fallback_hash),
        "reason=formal_injection_is_effective"
    );
}

#[test]
fn reverse_validation_omitted_patch_degenerate_fails_the_same_assertion() {
    let injected = freeze(Some(&table(MISC_JSON)));
    let fallback_hash = freeze(None).content_hash();
    // 退化态：misc 表存在但补丁列全部缺失（模拟「漏注入」）。
    let degenerate = freeze(Some(&table(r#"{"records":[{}]}"#)));
    assert!(
        injection_is_effective(&injected, fallback_hash),
        "reason=formal_still_passes"
    );
    assert!(
        !injection_is_effective(&degenerate, fallback_hash),
        "reason=degenerate_omitted_patch_must_fail"
    );
    assert_eq!(
        degenerate.content_hash(),
        fallback_hash,
        "reason=omitted_patch_collapses_to_fallback_hash"
    );
    // 元断言：正式态与退化态 MUST 可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        injected.revive_constants().gold_base,
        degenerate.revive_constants().gold_base,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 块二四个机制常量的合成注入补丁（平铺一行多列，验证 `flatten` 解析
/// 与 app 层 `freeze_mechanisms` → 内核 `CombatConstants` 全链路）。
const COMBAT_JSON: &str = r#"{
  "records": [{
    "combat_gather_gold_base": 10,
    "combat_upkeep_low_threshold": 5,
    "combat_upkeep_high_threshold": 9,
    "combat_upkeep_low_percent": 70,
    "combat_upkeep_high_percent": 40,
    "combat_splash_radius_raw": 655360,
    "combat_splash_falloff_percent": 50,
    "combat_bounce_targets": 2,
    "combat_bounce_falloff_percent": 50,
    "combat_attack_mode_0": 1,
    "combat_attack_mode_1": 2,
    "combat_attack_mode_2": 0,
    "combat_attack_mode_3": 0,
    "combat_flying_0": 0,
    "combat_flying_1": 1,
    "combat_flying_2": 0,
    "combat_flying_3": 0,
    "combat_defense_auto_engage": 1,
    "combat_defense_acquisition_range_raw": 262144,
    "combat_hero_auto_level": 1,
    "combat_hero_level_cap": 10,
    "combat_hero_hp_per_level": 12,
    "combat_hero_damage_per_level": 4,
    "combat_hero_mana_per_level": 6,
    "combat_hero_str_per_level": 2,
    "combat_hero_agi_per_level": 3,
    "combat_hero_int_per_level": 4,
    "combat_hp_per_str": 5,
    "combat_mana_per_int": 6,
    "combat_armor_per_agi": 7,
    "combat_armor_reduction_percent_per_point": 8,
    "combat_build_placement_check": 1,
    "combat_tier_xp_percent": 20,
    "combat_tier_gold_percent": 30,
    "combat_creep_sleep_blocks_attacks": 1,
    "combat_kill_unit_xp": 25,
    "combat_gather_lumber_base": 7,
    "combat_max_parallel_gatherers": 3,
    "combat_victory_requires_buildings": 1,
    "combat_stealth_blocks_attacks": 1,
    "combat_mine_gold_per_settle": 9,
    "combat_regen_hp_per_tick": 5,
    "combat_corpse_consume_hp": 12,
    "combat_moon_well_auto_restore": 1,
    "combat_rooted_ancients_block_move": 1,
    "combat_sight_blocker_radius_raw": 65536,
    "combat_xp_settlement_gate": 1,
    "combat_xp_per_hero_tier_factor": 1,
    "combat_aura_regen_hp_per_tick": 7,
    "combat_aura_regen_mana_per_tick": 5,
    "combat_zone_damage_per_tick": 6,
    "combat_zone_regen_hp_per_tick": 3,
    "combat_upkeep_lumber_low_percent": 80,
    "combat_upkeep_lumber_high_percent": 55,
    "combat_building_kill_xp_switch": 0,
    "combat_summon_kill_xp_factor": 25,
    "combat_damage_per_str": 3,
    "combat_tier_drop_unlock_step": 1,
    "combat_upkeep_row_index": 1,
    "combat_upkeep_row_0_low": 12,
    "combat_upkeep_row_0_high": 34,
    "combat_upkeep_row_1_low": 56,
    "combat_upkeep_row_1_high": 78,
    "combat_upkeep_row_2_low": 91,
    "combat_upkeep_row_2_high": 123,
    "combat_gold_mine_initial": 250,
    "combat_gold_mine_max_workers": 5,
    "combat_gold_mine_per_tick": 10,
    "combat_chain_bounce_damage_per_tick": 7,
    "combat_point_target_damage_per_tick": 11,
    "combat_point_target_radius_raw": 13,
    "combat_transform_damage_per_state_code": 17,
    "combat_transform_regen_hp_per_state_code": 19,
    "combat_passive_proc_damage_per_tick": 21,
    "combat_passive_proc_random_regen_hp_per_tick": 23,
    "combat_buff_category_damage_per_tick": 27,
    "combat_buff_category_regen_hp_per_tick": 29
  }]
}"#;

#[test]
fn combat_constants_patch_is_injected_into_frozen_definitions() {
    let fallback = freeze(None);
    assert_eq!(
        fallback.melee_mechanisms().combat,
        CombatConstants::default(),
        "reason=missing_table_keeps_neutral_combat_defaults"
    );

    let injected = freeze(Some(&table(COMBAT_JSON)));
    let combat = &injected.melee_mechanisms().combat;
    assert_eq!(combat.gather_gold_base, 10);
    assert_eq!(combat.upkeep_low_threshold, 5);
    assert_eq!(combat.upkeep_high_threshold, 9);
    assert_eq!(combat.upkeep_low_percent, 70);
    assert_eq!(combat.upkeep_high_percent, 40);
    assert_eq!(combat.splash_radius_raw, 655360);
    assert_eq!(combat.splash_falloff_percent, 50);
    assert_eq!(combat.bounce_targets, 2);
    assert_eq!(combat.bounce_falloff_percent, 50);
    assert_eq!(combat.attack_modes[0], AttackMode::Splash);
    assert_eq!(combat.attack_modes[1], AttackMode::Bounce);
    assert!(combat.flying_by_attack_type[1]);
    assert!(combat.defense_auto_engage);
    assert_eq!(combat.defense_acquisition_range_raw, 262144);
    // 块三：R6.1 经验自动升级 / 等级上限 / R6.4 属性成长补丁。
    assert!(combat.hero_auto_level);
    assert_eq!(combat.hero_level_cap, 10);
    assert_eq!(combat.hero_hp_per_level, 12);
    assert_eq!(combat.hero_damage_per_level, 4);
    assert_eq!(combat.hero_mana_per_level, 6);
    // 块四：R6.4 三属性派生 / 护甲减伤补丁。
    assert_eq!(combat.hero_str_per_level, 2);
    assert_eq!(combat.hero_agi_per_level, 3);
    assert_eq!(combat.hero_int_per_level, 4);
    assert_eq!(combat.hp_per_str, 5);
    assert_eq!(combat.mana_per_int, 6);
    assert_eq!(combat.armor_per_agi, 7);
    assert_eq!(combat.armor_reduction_percent_per_point, 8);
    // 块五：R4.6 建造占位校验 / R8.2 营地分级收益补丁。
    assert!(combat.build_placement_check);
    assert_eq!(combat.tier_xp_percent, 20);
    assert_eq!(combat.tier_gold_percent, 30);
    // 块六：R8.4 野怪夜间睡眠 / R6.1 击杀敌方单位经验补丁。
    assert!(combat.creep_sleep_blocks_attacks);
    assert_eq!(combat.kill_unit_xp, 25);
    // 块七：R3.1 木材采集 / R3.3 并行采集工人数上限补丁。
    assert_eq!(combat.gather_lumber_base, 7);
    assert_eq!(combat.max_parallel_gatherers, 3);
    // 块八：R11.1 摧毁全部建筑判胜 / R10.4 隐身目标免被攻击补丁。
    assert!(combat.victory_requires_buildings);
    assert!(combat.stealth_blocks_attacks);
    // 块九：R1.5 金矿结算产金 / R10.3 回血实际恢复生命补丁。
    assert_eq!(combat.mine_gold_per_settle, 9);
    assert_eq!(combat.regen_hp_per_tick, 5);
    // 块十：R1.5 食尸回血 / R3.4 月亮井恢复补丁。
    assert_eq!(combat.corpse_consume_hp, 12);
    assert!(combat.moon_well_auto_restore);
    // 块十一：R1.2 扎根古树不可移动 / R5.6 视线阻挡补丁。
    assert!(combat.rooted_ancients_block_move);
    assert_eq!(combat.sight_blocker_radius_raw, 65536);
    // 块十二：R6.1 / R6.5 三类经验机制真正参与入账补丁。
    assert!(combat.xp_settlement_gate);
    assert!(combat.xp_per_hero_tier_factor);
    // 块十三：R7.1 / R6 光环受益集真正参与结算补丁。
    assert_eq!(combat.aura_regen_hp_per_tick, 7);
    assert_eq!(combat.aura_regen_mana_per_tick, 5);
    // 块十四：R5 / R6 区域状态真正参与结算补丁。
    assert_eq!(combat.zone_damage_per_tick, 6);
    assert_eq!(combat.zone_regen_hp_per_tick, 3);
    // 查漏补缺：R3.2 木材维护费 / R6.5 建筑击杀与召唤物折减补丁。
    assert_eq!(combat.upkeep_lumber_low_percent, 80);
    assert_eq!(combat.upkeep_lumber_high_percent, 55);
    assert_eq!(combat.building_kill_xp_switch, 0);
    assert_eq!(combat.summon_kill_xp_factor, 25);
    // 块十五：R6.4 力量→攻击换算补丁。
    assert_eq!(combat.damage_per_str, 3);
    // 块十七：R8.2 营地等级 → 掉落梯度解锁步长补丁。
    assert_eq!(combat.tier_drop_unlock_step, 1);
    // 块十八：R3.2 维护费阈值 fallback 三行 + 选行索引补丁（合成原创整数）。
    assert_eq!(combat.upkeep_row_index, 1);
    assert_eq!(combat.upkeep_row_low, [12, 56, 91]);
    assert_eq!(combat.upkeep_row_high, [34, 78, 123]);
    // 块二十一：R1.5 / R3.3 单矿采集补丁（合成原创整数）。
    assert_eq!(combat.gold_mine_initial, 250);
    assert_eq!(combat.gold_mine_max_workers, 5);
    assert_eq!(combat.gold_mine_per_tick, 10);
    // 块二十三：R5 / R6 链式弹跳 / 点目标结算补丁（合成原创整数）。
    assert_eq!(combat.chain_bounce_damage_per_tick, 7);
    assert_eq!(combat.point_target_damage_per_tick, 11);
    assert_eq!(combat.point_target_radius_raw, 13);
    // 块二十四：R6 变身状态按 state_code 分档补丁（合成原创整数）。
    assert_eq!(combat.transform_damage_per_state_code, 17);
    assert_eq!(combat.transform_regen_hp_per_state_code, 19);
    // 块二十八：R6 被动 proc / Buff 分类结算补丁（合成原创整数）。
    assert_eq!(combat.passive_proc_damage_per_tick, 21);
    assert_eq!(combat.passive_proc_random_regen_hp_per_tick, 23);
    assert_eq!(combat.buff_category_damage_per_tick, 27);
    assert_eq!(combat.buff_category_regen_hp_per_tick, 29);
    assert_ne!(
        injected.content_hash(),
        fallback.content_hash(),
        "reason=combat_injection_changes_defs_hash"
    );

    // 元断言：中性退化态（空记录表）MUST 回落中性、与注入态可分辨。
    let degenerate = freeze(Some(&table(r#"{"records":[{}]}"#)));
    assert_eq!(
        degenerate.melee_mechanisms().combat,
        CombatConstants::default(),
        "reason=empty_record_collapses_to_neutral"
    );
    assert_ne!(
        injected.melee_mechanisms().combat,
        degenerate.melee_mechanisms().combat,
        "reason=degenerate_must_differ_from_formal"
    );
}

/// 块三十 R5.3 整表注入链路：本机导出 `Misc/UnitCombatTypes.yaml` →
/// `from_slk_tables` → `freeze_definitions` → 内核 `with_unit_type_codes`。
/// 非正主键稳定跳过、重复主键 keep-first；缺表回落空表、defs_hash 不变。
#[test]
fn unit_combat_types_table_is_injected_into_frozen_definitions() {
    const COMBAT_JSON: &str = r#"{
      "records": [
        {"unitDef": 9001, "attackType": 5, "armorType": 2},
        {"unitDef": 9002, "attackType": 1, "armorType": 6},
        {"unitDef": 0, "attackType": 3, "armorType": 3},
        {"unitDef": 9001, "attackType": 9, "armorType": 9}
      ]
    }"#;
    let tbl = table(COMBAT_JSON);
    let content = from_slk_tables(&DefinitionTables {
        unit_combat_types: Some(&tbl),
        destructibles: None,
        ..DefinitionTables::default()
    })
    .expect("reason=from_slk_tables_with_combat_types_ok");
    // 内容层解析：2 行有效（0 跳过、重复 9001 keep-first）。
    assert_eq!(
        content.unit_combat_types.len(),
        2,
        "reason=non_positive_and_duplicate_rows_collapse"
    );
    let defs = freeze_definitions(&content).expect("reason=freeze_definitions_ok");
    assert_eq!(
        defs.combat_type_codes(9001),
        Some((5, 2)),
        "reason=keep_first_wins_for_duplicate_def_id"
    );
    assert_eq!(
        defs.combat_type_codes(9002),
        Some((1, 6)),
        "reason=second_row_injected"
    );
    assert_eq!(
        defs.combat_type_codes(9999),
        None,
        "reason=unregistered_def_id_returns_none"
    );
    // 缺表回落：空表让 combat_type_codes 全 None、defs_hash 与既有 fallback 一致。
    let fallback = freeze(None);
    assert_eq!(
        fallback.combat_type_codes(9001),
        None,
        "reason=missing_table_falls_back_to_empty_codes"
    );
    assert_ne!(
        defs.content_hash(),
        fallback.content_hash(),
        "reason=unit_type_codes_injection_changes_defs_hash"
    );
}

/// 块三十一 R10.3：月亮井存量份数常量注入链路（内容层 misc 表 →
/// `from_slk_tables` → `freeze_definitions` → `CombatConstants`）。
#[test]
fn moon_well_charges_patch_is_injected_into_frozen_definitions() {
    const JSON: &str = r#"{
      "records": [{"combat_moon_well_charges": 7}]
    }"#;
    let injected = freeze(Some(&table(JSON)));
    assert_eq!(
        injected.melee_mechanisms().combat.moon_well_charges,
        7,
        "reason=moon_well_charges_injected"
    );
    // 缺表 / 缺列回落中性 0，既有行为逐字节不变；注入值改变 defs_hash。
    let fallback = freeze(None);
    assert_eq!(
        fallback.melee_mechanisms().combat.moon_well_charges,
        0,
        "reason=missing_column_falls_back_to_neutral"
    );
    assert_ne!(
        injected.content_hash(),
        fallback.content_hash(),
        "reason=moon_well_charges_injection_changes_defs_hash"
    );
}

/// 块三十三 R6.4：攻速双常量注入链路（内容层 misc 表 → `from_slk_tables` →
/// `freeze_definitions` → `CombatConstants`）。
#[test]
fn attack_speed_constants_patch_is_injected_into_frozen_definitions() {
    const JSON: &str = r#"{
      "records": [{
        "combat_base_attack_interval_frames": 30,
        "combat_agi_attack_speed_percent_per_point": 2
      }]
    }"#;
    let injected = freeze(Some(&table(JSON)));
    let combat = &injected.melee_mechanisms().combat;
    assert_eq!(
        combat.base_attack_interval_frames, 30,
        "reason=base_interval_injected"
    );
    assert_eq!(
        combat.agi_attack_speed_percent_per_point, 2,
        "reason=agi_percent_injected"
    );
    // 注入后的纯函数：敏捷 50 × 2% = 100% → 间隔减半到 15 帧。
    assert_eq!(
        combat.attack_interval(50),
        15,
        "reason=injected_formula_shortens_interval"
    );
    // 缺表 / 缺列回落中性 0（不启用攻速门控），注入值改变 defs_hash。
    let fallback = freeze(None);
    assert_eq!(
        fallback
            .melee_mechanisms()
            .combat
            .base_attack_interval_frames,
        0,
        "reason=missing_base_interval_falls_back_to_neutral"
    );
    assert_eq!(
        fallback
            .melee_mechanisms()
            .combat
            .agi_attack_speed_percent_per_point,
        0,
        "reason=missing_agi_percent_falls_back_to_neutral"
    );
    assert_eq!(
        fallback.melee_mechanisms().combat.attack_interval(50),
        0,
        "reason=neutral_disables_attack_speed_gate"
    );
    assert_ne!(
        injected.content_hash(),
        fallback.content_hash(),
        "reason=attack_speed_constants_change_defs_hash"
    );
}
