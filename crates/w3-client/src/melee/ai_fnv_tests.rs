//! `AiScript` 批次 B 回归（change `p20-fnv-melee-rewrite`）：
//! FNV 单路径目标取键 + `CODEBUDDY.md §5` 形态①反向验证。
//!
//! 全部为 A 组内联合成 fixture（零资产、CI 可复现，`decision-memo.md`
//! C11 白名单），不读本机导出数据；`FrozenDefinitions` 的键由 FNV-1a 32
//! 散列生成，MUST NOT 把合成整数段常量当作可玩链路目标。

use std::collections::BTreeSet;

use w3_core::{
    AbilityDef, DefId, EntityId, FrozenDefinitions, GameplayCommandKind, ItemDef, MatchConfig,
    RtsMatch, UnitDef, UpgradeDef,
};

use super::AiScript;
use crate::accumulator::{LOGIC_FPS, TICKS_PER_LOGIC_FRAME};
use crate::app::StepDriver;
use crate::client::FixedStepClient;
use crate::melee::driver::MeleeDriver;
use crate::melee::setup::{AI_PLAYER, AiLayout, AiScriptTargets, synthetic_world};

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

/// 可移动战斗单位（`speed_raw > 0`，分类登记命中，R1.4 / D5）。
fn movable_unit(speed: i64) -> UnitDef {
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

/// 建筑 / 资源点（`speed_raw == 0`，MUST NOT 成为训练目标，R1.4）。
fn immovable_unit() -> UnitDef {
    UnitDef {
        hp: 500,
        mana: 0,
        speed_raw: 0,
        damage: 0,
        range_raw: 0,
        supply: 0,
        train_frames: 0,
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

/// 合法 FNV 定义集合：8 个单位键（`BTreeMap` 升序后最小 1 个为建筑、
/// 其余为可移动单位）+ 2 个技能 + 2 个升级 + 1 个物品。
/// 建筑键按数值排在最前，使「按裸散列序盲取」缺陷态必然取到建筑，
/// 而「分类登记过滤」正式态跳过它（判别力锚，D1 Risks / D5）。
fn fnv_definitions() -> FrozenDefinitions {
    let mut unit_keys: Vec<DefId> = (0..8)
        .map(|index| fnv(&format!("fnv.ai.unit.{index}")))
        .collect();
    unit_keys.sort_unstable();
    unit_keys.dedup();
    assert!(
        unit_keys.len() >= 5,
        "reason=fixture_needs_five_distinct_unit_keys"
    );
    let units: Vec<(DefId, UnitDef)> = unit_keys
        .iter()
        .enumerate()
        .map(|(index, &def_id)| {
            let unit = if index == 0 {
                immovable_unit()
            } else {
                movable_unit(3 + index as i64)
            };
            (def_id, unit)
        })
        .collect();
    let abilities: Vec<(DefId, AbilityDef)> = ["fnv.ai.ability.a", "fnv.ai.ability.b"]
        .iter()
        .map(|key| (fnv(key), ability()))
        .collect();
    let upgrades: Vec<(DefId, UpgradeDef)> = ["fnv.ai.upgrade.a", "fnv.ai.upgrade.b"]
        .iter()
        .map(|key| (fnv(key), upgrade()))
        .collect();
    let items: Vec<(DefId, ItemDef)> = vec![(
        fnv("fnv.ai.item.a"),
        ItemDef {
            hp_mod: 1,
            damage_mod: 1,
        },
    )];
    FrozenDefinitions::new(units, abilities, items, upgrades)
        .expect("melee ai tests: reason=fnv_definitions_valid")
}

/// 按对局真实摆放派生的实体布局（合成占位 `EntityId`，非合成段 `DefId`）。
fn layout() -> AiLayout {
    AiLayout {
        ai_hall: EntityId::new(7).expect("melee ai tests: reason=ai_hall"),
        ai_peasants: vec![
            EntityId::new(8).expect("melee ai tests: reason=peasant_a"),
            EntityId::new(9).expect("melee ai tests: reason=peasant_b"),
        ],
        ai_mine: EntityId::new(6).expect("melee ai tests: reason=ai_mine"),
        local_hall: EntityId::new(1).expect("melee ai tests: reason=local_hall"),
    }
}

fn fnv_match(defs: &FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: 0x5eed,
        logic_fps: LOGIC_FPS,
        content_hash: defs.content_hash(),
    };
    RtsMatch::create_with_definitions(config, synthetic_world(), defs.clone())
}

/// 装配层目标是否全部落在当前对局 `FrozenDefinitions` 的分类键集合内，
/// 且 4 个训练目标都是可移动单位（分类登记过滤，R1.4 / D5）。
fn targets_hit_definitions(defs: &FrozenDefinitions, targets: &AiScriptTargets) -> bool {
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let ability_keys: BTreeSet<DefId> = defs.abilities().keys().copied().collect();
    let upgrade_keys: BTreeSet<DefId> = defs.upgrades().keys().copied().collect();
    let train = [targets.soldier, targets.ranged, targets.siege, targets.hero];
    train.iter().all(|def_id| {
        unit_keys.contains(def_id)
            && defs
                .units()
                .get(def_id)
                .is_some_and(|unit| unit.speed_raw > 0)
    }) && ability_keys.contains(&targets.harass_ability)
        && ability_keys.contains(&targets.hero_ability)
        && upgrade_keys.contains(&targets.weapons_upgrade)
        && upgrade_keys.contains(&targets.armor_upgrade)
}

// ---------------------------------------------------------------------------
// 2.2 FNV 路径 AiScript 回归
// ---------------------------------------------------------------------------

#[test]
fn fnv_ai_targets_all_hit_injected_definitions() {
    let defs = fnv_definitions();
    let targets = AiScriptTargets::from_definitions(&defs)
        .expect("melee ai tests: reason=from_definitions_ok");
    assert!(
        targets_hit_definitions(&defs, &targets),
        "reason=all_targets_hit_definitions"
    );
    // 由 `AiScript::from_definitions` 生成的命令，其三类目标 MUST 全部命中
    // 当前对局定义（FNV 空间装配全链路同源，R12.4 / R13.1）。
    let script =
        AiScript::from_definitions(&defs, layout(), 300).expect("melee ai tests: reason=script_ok");
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    let ability_keys: BTreeSet<DefId> = defs.abilities().keys().copied().collect();
    let upgrade_keys: BTreeSet<DefId> = defs.upgrades().keys().copied().collect();
    let mut saw_train = false;
    let mut saw_cast = false;
    let mut saw_research = false;
    for command in &script.commands {
        match command.kind {
            GameplayCommandKind::Train { unit_def, .. } => {
                assert!(
                    unit_keys.contains(&unit_def),
                    "reason=train_target_hits_definitions id={unit_def}"
                );
                saw_train = true;
            }
            GameplayCommandKind::Cast { ability, .. } => {
                assert!(
                    ability_keys.contains(&ability),
                    "reason=cast_target_hits_definitions id={ability}"
                );
                saw_cast = true;
            }
            GameplayCommandKind::Research { upgrade } => {
                assert!(
                    upgrade_keys.contains(&upgrade),
                    "reason=research_target_hits_definitions id={upgrade}"
                );
                saw_research = true;
            }
            _ => {}
        }
    }
    assert!(
        saw_train && saw_cast && saw_research,
        "reason=three_command_kinds_present"
    );
}

#[test]
fn fnv_ai_commands_are_frame_frozen_and_ordered() {
    let defs = fnv_definitions();
    let a = AiScript::from_definitions(&defs, layout(), 600).expect("melee ai tests: reason=a_ok");
    let b = AiScript::from_definitions(&defs, layout(), 600).expect("melee ai tests: reason=b_ok");
    assert_eq!(a, b, "reason=same_inputs_same_script");
    assert!(!a.commands.is_empty(), "reason=script_not_empty");
    assert!(
        a.commands
            .iter()
            .all(|command| command.player_id == AI_PLAYER),
        "reason=all_commands_belong_to_ai_player"
    );
    let mut seen = BTreeSet::new();
    for command in &a.commands {
        let key = (
            command.execute_frame.value(),
            command.player_id,
            command.sequence,
        );
        assert!(seen.insert(key), "reason=sort_key_is_unique");
    }
    assert!(a.commands.windows(2).all(|pair| {
        (
            pair[0].execute_frame.value(),
            pair[0].player_id,
            pair[0].sequence,
        ) <= (
            pair[1].execute_frame.value(),
            pair[1].player_id,
            pair[1].sequence,
        )
    }));
    // `SetAi` / `Leave` 与空 horizon 的既有隔离行为不退化。
    assert!(
        a.commands
            .iter()
            .any(|c| matches!(c.kind, GameplayCommandKind::SetAi { enabled: false }))
    );
    assert!(
        a.commands
            .iter()
            .any(|c| matches!(c.kind, GameplayCommandKind::Leave { .. }))
    );
    assert!(
        AiScript::from_definitions(&defs, layout(), 0)
            .expect("melee ai tests: reason=zero_horizon_ok")
            .commands
            .is_empty(),
        "reason=zero_horizon_is_empty"
    );
}

/// FNV 全链路：AI 脚本 `commands` 喂给批次 A 的
/// `MeleeDriver::from_real_match` 接缝，两台装配推进若干帧逐帧哈希一致，
/// 且 `driver.definitions()` 与注入定义同源（spec「全链路同源」Scenario）。
#[test]
fn fnv_ai_full_chain_two_drivers_are_deterministic() {
    let defs = fnv_definitions();
    let enemy_hall = EntityId::new(7).expect("melee ai tests: reason=enemy_hall");
    let script =
        AiScript::from_definitions(&defs, layout(), 240).expect("melee ai tests: reason=script_ok");
    let mut a = MeleeDriver::from_real_match(
        FixedStepClient::from_match(fnv_match(&defs)),
        enemy_hall,
        script.commands.clone(),
    );
    let mut b = MeleeDriver::from_real_match(
        FixedStepClient::from_match(fnv_match(&defs)),
        enemy_hall,
        script.commands,
    );
    assert_eq!(
        a.definitions().content_hash(),
        defs.content_hash(),
        "reason=driver_definitions_match_injected"
    );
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

/// 未命中定义 MUST 显式报错、不产生半初始化脚本（R12.7 / R13.1 /
/// `fnv-melee-assembly` spec「空间混用被显式拒绝」Scenario）。
#[test]
fn fnv_ai_missing_definition_is_explicitly_rejected() {
    let empty = FrozenDefinitions::empty();
    let error = AiScript::from_definitions(&empty, layout(), 300)
        .err()
        .expect("melee ai tests: reason=must_fail");
    assert!(
        error.contains("reason=insufficient_trainable_units"),
        "reason=explicit_missing_definition_error error={error}"
    );
    // 元断言防退化：完整定义集合 MUST 成功，证明错误不是恒真。
    assert!(
        AiScript::from_definitions(&fnv_definitions(), layout(), 300).is_ok(),
        "reason=complete_definitions_succeed"
    );
}

// ---------------------------------------------------------------------------
// 2.3 形态①反向验证（CODEBUDDY.md §5）
// ---------------------------------------------------------------------------

/// 反向验证·缺陷态一「目标改回合成整数段常量」：把 8 个目标换成
/// `1 / 101 / 8101` 一类合成段数值，喂给**同一个**判据
/// `targets_hit_definitions`，正式态 MUST 通过、缺陷态 MUST 失败。
/// 元断言证明判据有判别力（不是恒真）。
#[test]
fn reverse_validation_synthetic_targets_miss_definitions() {
    let defs = fnv_definitions();
    let formal =
        AiScriptTargets::from_definitions(&defs).expect("melee ai tests: reason=formal_ok");
    assert!(
        targets_hit_definitions(&defs, &formal),
        "reason=formal_targets_hit_definitions"
    );

    // 缺陷态：合成整数段常量（不在 FNV 定义键集合内）。
    let degenerate = AiScriptTargets {
        soldier: 1,
        ranged: 101,
        siege: 102,
        hero: 110,
        harass_ability: 10,
        hero_ability: 11,
        weapons_upgrade: 21,
        armor_upgrade: 22,
    };
    assert!(
        !targets_hit_definitions(&defs, &degenerate),
        "reason=synthetic_targets_must_miss_fnv_definitions"
    );
    // 元断言：正式态仍通过，证明缺陷被抓出而非判据失效。
    assert!(
        targets_hit_definitions(&defs, &formal),
        "reason=formal_still_passes_meta_assertion"
    );
    // 缺陷态经真实 `assemble` 生成的命令目标同样 MUST 不命中定义。
    let degenerated_commands = AiScript::assemble(degenerate, layout(), 300).commands;
    let unit_keys: BTreeSet<DefId> = defs.units().keys().copied().collect();
    assert!(
        degenerated_commands.iter().any(|c| matches!(
            c.kind,
            GameplayCommandKind::Train { unit_def, .. } if !unit_keys.contains(&unit_def)
        )),
        "reason=degenerate_script_targets_miss_definitions"
    );
}

/// 缺陷态二「按裸散列序盲取而非分类过滤」：直接取 `units()` 全部键
/// （含 `speed_raw == 0` 的建筑）按数值升序前 4 个，不按分类登记过滤。
fn bare_hash_pick(defs: &FrozenDefinitions) -> Vec<DefId> {
    defs.units().keys().copied().take(4).collect()
}

/// 反向验证·缺陷态二：正式态按「分类登记（`speed_raw > 0`）+ 稳定序」
/// 取键 MUST 排除建筑；缺陷态裸散列序 MUST 把最小键的建筑取成训练目标。
/// 元断言证明两类取键结果不同、且正式态目标全部可移动。
#[test]
fn reverse_validation_bare_hash_order_picks_building() {
    let defs = fnv_definitions();
    let formal =
        AiScriptTargets::from_definitions(&defs).expect("melee ai tests: reason=formal_ok");
    let formal_train: BTreeSet<DefId> = [formal.soldier, formal.ranged, formal.siege, formal.hero]
        .into_iter()
        .collect();
    assert!(
        formal_train.iter().all(|def_id| defs
            .units()
            .get(def_id)
            .is_some_and(|unit| unit.speed_raw > 0)),
        "reason=formal_targets_are_all_movable"
    );

    let bare = bare_hash_pick(&defs);
    let smallest_key = defs
        .units()
        .keys()
        .next()
        .copied()
        .expect("melee ai tests: reason=units_not_empty");
    assert!(
        defs.units()
            .get(&smallest_key)
            .is_some_and(|unit| unit.speed_raw == 0),
        "reason=smallest_key_is_immovable_fixture"
    );
    assert!(
        bare.contains(&smallest_key),
        "reason=bare_hash_order_picks_building"
    );
    assert!(
        !formal_train.contains(&smallest_key),
        "reason=classification_filter_excludes_building"
    );
    // 元断言：缺陷态与正式态取键结果不同，证明分类过滤不是恒真装饰。
    assert_ne!(
        bare.into_iter().collect::<BTreeSet<DefId>>(),
        formal_train,
        "reason=bare_pick_differs_from_classified_pick"
    );
}
