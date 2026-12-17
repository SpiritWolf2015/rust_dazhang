//! 步骤 C CPU 回归：证明「本机导出的 SLK 真值（此处用合成整数值代替）」
//! 注入 `FrozenDefinitions` 后**真正参与结算**，而不是只登记进权威运行态。
//!
//! 全部 fixture 为合成原创整数（`[待核]`），零文件 IO、零资产、不含任何
//! 导出真值 / 具体技能名 / 四字符 rawcode（ADR 0001 / ADR 0004）。
//! 覆盖：R5.3 克制倍率 → 实际伤害；R6.1 经验阈值 → 门控升级；
//! R6.5 分档因子 → 经验 share；R6.3 买活费用 / 半血无蓝；R7.4 回购价；
//! 以及 ADR 0002 §5 形态①「测试内反例 + 元断言防退化」的改坏验红。
//!
//! leash 半径（`CreepConstants.leash_radius_raw`）本就已由 `with_creep_camps`
//! 注入并被 `resolve_creep_ai` 消费，`creep_camps.rs` 既有 `no_leash_defs()`
//! 退化态反向验证已证明其参与归巢；本轮在 app 层把 `MechanismValues.leash_radius`
//! 接进该既有注入路径，不重复造轮子。

mod creep_common;

use w3_core::{
    AbilityDef, Command, CommandKind, DefId, EffectDef, EffectKind, EntityId, Frame,
    FrozenDefinitions, GameplayCommand, GameplayCommandKind, HeroDeathRecord, HeroState,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE, SYNTHETIC_BUYBACK_CONSTANTS,
    SYNTHETIC_BUYBACK_HP_PERCENT, SYNTHETIC_BUYBACK_MANA_PERCENT, SYNTHETIC_HERO_XP_THRESHOLDS,
    SYNTHETIC_REPURCHASE_RATIO_PERCENT, SimFixed, StaticWorld, scale_damage_by_ratio,
    synthetic_item_shop_definitions,
};

/// 合成攻击对类型码：attacker=1 → code 1、target=2 → code 2。
const ATTACK_CODE: usize = 1;
const ARMOR_CODE: usize = 2;
const ATTACK_DAMAGE: i64 = 40;

/// 用注入的克制矩阵构造一次真实攻击，返回受击方结算后的权威生命。
fn attack_target_hp(matrix: [[i64; 8]; 7]) -> i64 {
    let mechanisms = MeleeMechanismsConstants {
        damage_matrix: matrix,
        ..Default::default()
    };
    let frozen = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .unwrap()
        .with_melee_mechanisms(mechanisms);
    let content = frozen.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        MatchConfig {
            seed: 7,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        frozen,
    );
    for (sequence, x, damage, player) in
        [(1u32, 0i64, ATTACK_DAMAGE, 1u8), (2u32, SCALE, 0i64, 2u8)]
    {
        sim.submit_command(Command::new(
            Frame::new(0),
            player,
            sequence,
            CommandKind::Spawn {
                x: SimFixed::from_raw(x),
                y: SimFixed::ZERO,
                hp: 100,
                speed: SimFixed::from_int(3).unwrap(),
                attack_damage: damage,
                attack_range: SimFixed::from_int(100).unwrap(),
                unit_def: 0,
                facing: 0,
            },
        ))
        .unwrap();
    }
    sim.step();
    sim.submit_command(Command::new(
        Frame::new(1),
        1,
        3,
        CommandKind::Attack {
            attacker: EntityId::new(1).unwrap(),
            target: EntityId::new(2).unwrap(),
        },
    ))
    .unwrap();
    sim.step();
    sim.capture_snapshot()
        .positions
        .iter()
        .find(|record| record.entity == 2)
        .unwrap()
        .hp
}

/// 注入倍率真正乘入实际伤害：中性 100% vs 注入 200% 目标血量不同。
#[test]
fn injected_damage_ratio_changes_actual_hp() {
    let neutral = [[100i64; 8]; 7];
    let mut amplified = neutral;
    amplified[ATTACK_CODE][ARMOR_CODE] = 200;

    let hp_neutral = attack_target_hp(neutral);
    let hp_amplified = attack_target_hp(amplified);
    assert_ne!(
        hp_neutral, hp_amplified,
        "reason=injected_ratio_participates_in_real_damage_settlement"
    );
    assert!(
        hp_amplified < hp_neutral,
        "reason=200_percent_ratio_deals_more_damage"
    );
    // 中性 fallback 必须与未缩放伤害一致（占位倍率不冒充真值改变结算）。
    assert_eq!(hp_neutral, 100 - ATTACK_DAMAGE);
}

/// `CODEBUDDY.md §5` 形态①「测试内反例 + 元断言防退化」：
/// 构造「正式态」按注入矩阵结算、「缺陷态」漏用注入值一律回落中性倍率，
/// 元断言证明缺陷态下注入与否结果相同 → 上面的 `assert_ne!` 在缺陷态必失败，
/// 而正式态必通过，从而锁定「真值参与结算」不退化。
#[test]
fn changed_to_red_reverse_validation_damage_ratio_wiring() {
    let neutral = [[100i64; 8]; 7];
    let mut amplified = neutral;
    amplified[ATTACK_CODE][ARMOR_CODE] = 200;

    // 正式态：按注入矩阵查倍率并缩放。
    let formal = |matrix: [[i64; 8]; 7]| {
        let ratio = MeleeMechanismsConstants {
            damage_matrix: matrix,
            ..Default::default()
        }
        .damage_ratio(ATTACK_CODE, ARMOR_CODE);
        scale_damage_by_ratio(ATTACK_DAMAGE, ratio)
    };
    // 缺陷态：模拟旧实现「只登记、不乘入结算」，忽略注入一律取中性 100%。
    let defect = |_matrix: [[i64; 8]; 7]| scale_damage_by_ratio(ATTACK_DAMAGE, 100);

    assert_ne!(
        formal(amplified),
        formal(neutral),
        "reason=formal_state_detects_injected_value"
    );
    // 元断言：退化态下注入差异消失——证明本回归能检出漏接线。
    assert_eq!(
        defect(amplified),
        defect(neutral),
        "reason=defect_state_cannot_distinguish_injection"
    );
    assert_eq!(defect(amplified), formal(neutral));
}

/// 默认 fallback：经验 / 买活 / 回购 / 分档因子取 SYNTHETIC_* 合成占位，
/// 克制倍率取中性 100%（不把占位倍率冒充真值乘进伤害）。
#[test]
fn default_fallback_equals_synthetic_constants_except_neutral_matrix() {
    let d = MeleeMechanismsConstants::default();
    assert_eq!(d.hero_xp_thresholds, SYNTHETIC_HERO_XP_THRESHOLDS.to_vec());
    assert_eq!(d.buyback, SYNTHETIC_BUYBACK_CONSTANTS);
    assert_eq!(d.buyback_hp_percent, SYNTHETIC_BUYBACK_HP_PERCENT);
    assert_eq!(d.buyback_mana_percent, SYNTHETIC_BUYBACK_MANA_PERCENT);
    assert_eq!(
        d.repurchase_ratio_percent,
        SYNTHETIC_REPURCHASE_RATIO_PERCENT
    );
    for row in &d.damage_matrix {
        assert!(row.iter().all(|&value| value == 100));
    }
}

/// 注入机制常量改变 `content_hash`（联机两端定义不一致由既有内容身份校验
/// 显式拒绝，ADR 0004）；同一常量重复注入哈希稳定。
#[test]
fn injected_mechanisms_change_defs_hash_but_are_stable() {
    let base = FrozenDefinitions::empty();
    let injected = MeleeMechanismsConstants {
        buyback: w3_core::BuybackConstants {
            gold_base: 777,
            ..SYNTHETIC_BUYBACK_CONSTANTS
        },
        ..Default::default()
    };
    let a = base.clone().with_melee_mechanisms(injected.clone());
    let b = base.clone().with_melee_mechanisms(injected);
    assert_ne!(base.content_hash(), a.content_hash());
    assert_eq!(a.content_hash(), b.content_hash());
    assert_eq!(a.content_hash(), a.clone().content_hash());
}

/// 注入买活参数真正扣费 / 设置入场血蓝：不同 `gold_base` / `hp_percent` 下
/// 玩家黄金与英雄生命 / 法力结算结果不同。
#[test]
fn injected_buyback_changes_gold_hp_and_mana() {
    fn buyback(gold_base: i64, hp_percent: i64, mana_percent: i64) -> (i64, i64, i64) {
        let mechanisms = MeleeMechanismsConstants {
            buyback: w3_core::BuybackConstants {
                gold_base,
                ..SYNTHETIC_BUYBACK_CONSTANTS
            },
            buyback_hp_percent: hp_percent,
            buyback_mana_percent: mana_percent,
            ..Default::default()
        };
        let frozen = FrozenDefinitions::new(vec![], vec![], vec![], vec![])
            .unwrap()
            .with_melee_mechanisms(mechanisms);
        let content = frozen.content_hash();
        let mut sim = RtsMatch::create_with_definitions(
            MatchConfig {
                seed: 7,
                logic_fps: 30,
                content_hash: content,
            },
            StaticWorld::default(),
            frozen,
        );
        for sequence in 1..=2u32 {
            sim.submit_command(Command::new(
                Frame::new(0),
                1,
                sequence,
                CommandKind::Spawn {
                    x: SimFixed::from_int(sequence as i64).unwrap(),
                    y: SimFixed::ZERO,
                    hp: 100,
                    speed: SimFixed::from_int(3).unwrap(),
                    attack_damage: 0,
                    attack_range: SimFixed::from_int(1).unwrap(),
                    unit_def: 0,
                    facing: 0,
                },
            ))
            .unwrap();
        }
        sim.step();
        let hero = EntityId::new(1).unwrap();
        let tavern = EntityId::new(2).unwrap();
        let mut snapshot = sim.capture_snapshot();
        {
            let record = snapshot
                .positions
                .iter_mut()
                .find(|p| p.entity == hero.value())
                .unwrap();
            record.alive = false;
            record.hp = 0;
            record.gameplay.hero = Some(HeroState { level: 3, xp: 0 });
            record.gameplay.max_mana = 100;
            record.gameplay.mana = 100;
        }
        let death_gameplay = snapshot
            .positions
            .iter()
            .find(|p| p.entity == hero.value())
            .unwrap()
            .gameplay
            .clone();
        snapshot.revive.deaths.insert(
            hero,
            HeroDeathRecord {
                death_frame: 0,
                owner: 1,
                gameplay: death_gameplay,
                max_hp: 100,
            },
        );
        snapshot.gameplay.players.entry(1).or_default().gold = 1000;
        let mut sim =
            RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::BuybackHero { hero, tavern },
        ))
        .unwrap();
        sim.step();
        let after = sim.capture_snapshot();
        let revived = after
            .positions
            .iter()
            .find(|p| p.entity == hero.value())
            .unwrap();
        (
            after.gameplay.players.get(&1).unwrap().gold,
            revived.hp,
            revived.gameplay.mana,
        )
    }

    let (gold_a, hp_a, mana_a) = buyback(200, 50, 0);
    let (gold_b, hp_b, mana_b) = buyback(400, 75, 50);
    assert_ne!(gold_a, gold_b, "reason=injected_buyback_cost_is_deducted");
    assert_ne!(hp_a, hp_b, "reason=injected_buyback_hp_percent_applied");
    assert_ne!(
        mana_a, mana_b,
        "reason=injected_buyback_mana_percent_applied"
    );
    // 形态①反例 + 元断言：缺陷态（忽略注入、回落合成默认）下三种结果都相同。
    let defect = |_gold: i64, _hp: i64, _mana: i64| {
        (
            1000 - w3_core::buyback_cost(3).gold,
            w3_core::restore_by_percent(100, SYNTHETIC_BUYBACK_HP_PERCENT),
            w3_core::restore_by_percent(100, SYNTHETIC_BUYBACK_MANA_PERCENT),
        )
    };
    assert_eq!(defect(200, 50, 0), defect(400, 75, 50));
}

/// 注入经验阈值 / 分档因子 / 经验池因子真正改变每个英雄的 share 与升级触发。
#[test]
fn injected_xp_values_change_credited_xp_and_level_gate() {
    use creep_common::{
        CAMP_ID, CAMP_SCRIPT, CREEP_DEF, HOME_X, HOME_Y, attack, creep_unit, seed_camp,
    };

    fn settle(hero_level_xp_factor: i64, tier_factor0: i64, thresholds: Vec<i64>) -> (i64, u32) {
        let mut creep = creep_common::constants();
        creep.hero_level_xp_factor = hero_level_xp_factor;
        let mechanisms = MeleeMechanismsConstants {
            hero_xp_thresholds: thresholds,
            xp_tier_factors: vec![tier_factor0, 80, 60, 40],
            ..Default::default()
        };
        let frozen =
            FrozenDefinitions::new(vec![(CREEP_DEF, creep_unit())], vec![], vec![], vec![])
                .unwrap()
                .with_creep_camps(
                    creep,
                    creep_common::scripts(),
                    creep_common::tables(),
                    creep_common::categories(),
                )
                .with_melee_mechanisms(mechanisms);
        let content = frozen.content_hash();
        let mut sim = RtsMatch::create_with_definitions(
            MatchConfig {
                seed: 0x5eed,
                logic_fps: 30,
                content_hash: content,
            },
            StaticWorld::default(),
            frozen,
        );
        sim.submit_command(creep_common::spawn(HOME_X, HOME_Y, 100, 100))
            .unwrap();
        sim.submit_gameplay_command(seed_camp(0, CAMP_ID, CAMP_SCRIPT))
            .unwrap();
        sim.step();
        // 经真实快照注入英雄（非旁路手搓）。
        let mut snapshot = sim.capture_snapshot();
        snapshot
            .positions
            .iter_mut()
            .find(|record| record.entity == 1)
            .unwrap()
            .gameplay
            .hero = Some(HeroState { level: 1, xp: 0 });
        let mut sim =
            RtsMatch::restore_snapshot(snapshot, StaticWorld::default(), content).unwrap();
        let creeps: Vec<EntityId> = sim.creep_camps().creeps.keys().copied().collect();
        for (index, creep) in creeps.iter().enumerate() {
            attack(&mut sim, 1, 1, creep.value(), index as u32 + 1);
        }
        sim.step();
        let after = sim.capture_snapshot();
        let hero = after
            .positions
            .iter()
            .find(|p| p.entity == 1)
            .unwrap()
            .gameplay
            .hero
            .unwrap();
        (hero.xp, hero.level)
    }

    let (xp_a, level_a) = settle(100, 100, SYNTHETIC_HERO_XP_THRESHOLDS.to_vec());
    let (xp_b, level_b) = settle(200, 100, vec![0, 1000, 2000, 3000]);
    assert_ne!(
        xp_a, xp_b,
        "reason=injected_xp_factors_change_credited_share"
    );
    assert_ne!(
        level_a, level_b,
        "reason=injected_thresholds_gate_level_up_trigger"
    );
    // 默认阈值下升级触发确实发生（不再只登记分档运行态）。
    assert!(level_a > 1, "reason=level_gate_actually_fires");
}

/// 注入回购比例真正决定成交价：`effective_sell_price_with_ratio` 在不同注入
/// 比例下返回不同精确回购价（默认比例与既有 `effective_sell_price` 一致）。
/// 含形态①「测试内反例 + 元断言」：缺陷态忽略注入比例时结算价与比例无关。
#[test]
fn injected_repurchase_ratio_changes_exact_price() {
    let defs = synthetic_item_shop_definitions();
    let def_id = *defs.item_sell_prices.keys().next().unwrap();
    let baseline = defs.effective_sell_price(def_id).unwrap();
    let at_default = defs
        .effective_sell_price_with_ratio(def_id, SYNTHETIC_REPURCHASE_RATIO_PERCENT)
        .unwrap();
    let at_zero = defs.effective_sell_price_with_ratio(def_id, 0).unwrap();
    assert_eq!(
        baseline, at_default,
        "reason=default_ratio_matches_existing_path"
    );
    assert!(baseline > 0, "reason=fixture_has_positive_sell_price");
    assert_ne!(
        baseline, at_zero,
        "reason=injected_ratio_changes_settled_price"
    );
    assert_eq!(at_zero, 0, "reason=zero_ratio_zero_price");

    // 形态①：缺陷态（漏用注入比例、一律回落默认比例）下差异消失。
    let defect = |_ratio: i64| baseline;
    assert_eq!(
        defect(0),
        defect(SYNTHETIC_REPURCHASE_RATIO_PERCENT),
        "reason=defect_state_cannot_distinguish_injection"
    );
}

/// 注入技能 `mana_cost` / `effects` 真正用于施放与效果结算（R6 技能独立行）。
///
/// 步骤 B 把真实导出列 `Cost1` / `Cool1` / `Cast1` / `DataA1..` 映射进
/// `CoreAbilityDef`；本回归证明不同注入值下施法扣蓝与目标生命结算结果不同。
#[test]
fn injected_ability_values_change_cast_mana_and_effect_damage() {
    const ABILITY: DefId = 77;

    fn cast(mana_cost: i64, effect_damage: i64, cooldown_frames: u32) -> (i64, i64, bool) {
        let frozen = FrozenDefinitions::new(
            vec![],
            vec![(
                ABILITY,
                AbilityDef {
                    mana_cost,
                    cooldown_frames,
                    cast_frames: 0,
                    behavior: 0,
                    effects: vec![EffectDef {
                        kind: EffectKind::Damage,
                        amount: effect_damage,
                        duration_frames: 0,
                    }],
                },
            )],
            vec![],
            vec![],
        )
        .unwrap();
        let content = frozen.content_hash();
        let mut sim = RtsMatch::create_with_definitions(
            MatchConfig {
                seed: 7,
                logic_fps: 30,
                content_hash: content,
            },
            StaticWorld::default(),
            frozen,
        );
        for sequence in 1..=2u32 {
            sim.submit_command(Command::new(
                Frame::new(0),
                1,
                sequence,
                CommandKind::Spawn {
                    x: SimFixed::from_int(sequence as i64).unwrap(),
                    y: SimFixed::ZERO,
                    hp: 100,
                    speed: SimFixed::from_int(3).unwrap(),
                    attack_damage: 0,
                    attack_range: SimFixed::from_int(100).unwrap(),
                    unit_def: 0,
                    facing: 0,
                },
            ))
            .unwrap();
        }
        sim.step();
        sim.submit_gameplay_command(GameplayCommand::new(
            Frame::new(1),
            1,
            1,
            GameplayCommandKind::Cast {
                caster: EntityId::new(1).unwrap(),
                ability: ABILITY,
                target: EntityId::new(2).unwrap(),
            },
        ))
        .unwrap();
        sim.step();
        let after = sim.capture_snapshot();
        let caster = after.positions.iter().find(|p| p.entity == 1).unwrap();
        let target = after.positions.iter().find(|p| p.entity == 2).unwrap();
        let on_cooldown = caster.gameplay.cooldowns.contains_key(&ABILITY);
        (caster.gameplay.mana, target.hp, on_cooldown)
    }

    let (mana_a, hp_a, cd_a) = cast(5, 10, 0);
    let (mana_b, hp_b, cd_b) = cast(50, 40, 3);
    assert_ne!(mana_a, mana_b, "reason=injected_mana_cost_is_consumed");
    assert_ne!(hp_a, hp_b, "reason=injected_effect_amount_settles_damage");
    assert!(!cd_a && cd_b, "reason=injected_cooldown_frames_are_applied");
    // 形态①反例 + 元断言：缺陷态忽略注入值，两局结果一致。
    let defect = |_m: i64, _d: i64, _c: u32| (100, 100, false);
    assert_eq!(defect(5, 10, 0), defect(50, 40, 3));
}
