//! M5 世界内容真值注入与零资产 CPU 判据（R7.3 / R7.4 / R8.2 / R8.6 /
//! ADR 0001 / ADR 0004 / §14）。
//!
//! 全部经 `w3-core` 公开 API 的确定性生产路径：`create_with_definitions`
//! → `capture_snapshot()` 注入只读状态 → `restore_snapshot()` →
//! `submit_gameplay_command` → `step()`。全部 fixture 为合成原创整数
//! `[待核]`、零文件 IO、零资产；注入真值只模拟运行时本机合法导出数据的
//! 分层查表结果，MUST NOT 冻结原版字段名 / 四字符 rawcode / 具体数值
//! （ADR 0001 / 0004）。

mod item_shop_common;
use item_shop_common::*;

use w3_core::{
    Command, CommandKind, Frame, FrozenDefinitions, GROUND_ITEM_ID_BASE, GameplayCommand,
    GameplayCommandKind, MeleeMechanismsConstants, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW, SYNTHETIC_REPURCHASE_RATIO_PERCENT, SimFixed,
    StaticWorld, synthetic_item_shop_definitions,
};

/// 由「运行时注入真值」构造冻结定义：货架解锁帧 / 回购比例 / 交互距离 /
/// 掉落等级梯度步进都由调用方给定，模拟装配层从本机合法导出表分层查表
/// 得到的整数值；缺源表时由 [`neutral_defs`] 提供中性回落。
fn truth_defs(unlock_frame: u64, ratio: i64, radius: i64, drop_step: i64) -> FrozenDefinitions {
    let mut shops = synthetic_item_shop_definitions();
    shops.constants.town_portal_cast_frames = 2;
    if let Some(shelf) = shops.shelves.get_mut(&SHELF_CONSUMABLE) {
        shelf.unlock_frame = unlock_frame;
    }
    let mut mechanisms = MeleeMechanismsConstants::default();
    mechanisms.repurchase_ratio_percent = ratio;
    mechanisms.repurchase_interact_radius_raw = radius;
    mechanisms.combat.tier_drop_unlock_step = drop_step;
    FrozenDefinitions::new(vec![], vec![], vec![], vec![])
        .unwrap()
        .with_item_shop(shops)
        .with_melee_mechanisms(mechanisms)
}

/// 中性回落：无任何运行时真值注入（合成原创编译期整数 `[待核]`）。
fn neutral_defs() -> FrozenDefinitions {
    defs()
}

/// 用给定冻结定义创建正式对局（frame-0 出生三名玩家单位后推进一帧）。
fn create_sim(frozen: FrozenDefinitions) -> (RtsMatch, u64) {
    let content = frozen.content_hash();
    let mut sim = RtsMatch::create_with_definitions(
        w3_core::MatchConfig {
            seed: SEED,
            logic_fps: 30,
            content_hash: content,
        },
        StaticWorld::default(),
        frozen,
    );
    for sequence in 1..=3u32 {
        sim.submit_command(Command::new(
            Frame::new(0),
            PLAYER,
            sequence,
            CommandKind::Spawn {
                x: SimFixed::from_raw(SHOP_X),
                y: SimFixed::from_raw(SHOP_Y),
                hp: 100,
                speed: SimFixed::from_int(3).unwrap(),
                attack_damage: 0,
                attack_range: SimFixed::from_int(10).unwrap(),
                unit_def: 0,
                facing: 0,
            },
        ))
        .unwrap();
    }
    sim.step();
    (sim, content)
}

/// 注入一件在包的消耗品实例，返回其稳定实例 `EntityId`。
fn with_consumable_bag(sim: &RtsMatch, content: u64) -> (RtsMatch, w3_core::EntityId) {
    let instance = bag_instance(0);
    let prepared = with_state(sim, content, |snapshot| {
        inject_bag(snapshot, hero(), &[ITEM_CONSUMABLE]);
        snapshot.creep_camps.next_ground_item_id = GROUND_ITEM_ID_BASE + 1000;
    });
    (prepared, instance)
}

/// 售卖命令（既有命令面，R9.3 / R13.6）。
fn sell(frame: u64, sequence: u32, instance: w3_core::EntityId) -> GameplayCommand {
    GameplayCommand::new(
        Frame::new(frame),
        PLAYER,
        sequence,
        GameplayCommandKind::SellItem {
            hero: hero(),
            instance,
            shop: SHOP,
        },
    )
}

/// R7.4 注入真值真正决定成交价；中性回落与未注入逐字节一致。
#[test]
fn injected_repurchase_ratio_truth_drives_settlement_and_neutral_fallback_is_identical() {
    let run = |frozen: FrozenDefinitions| {
        let (sim, content) = create_sim(frozen);
        let (mut sim, instance) = with_consumable_bag(&sim, content);
        let before = gold(&sim);
        sim.submit_gameplay_command(sell(1, 1, instance)).unwrap();
        step_n(&mut sim, 1);
        let snapshot = sim.capture_snapshot();
        let record = snapshot
            .melee_mechanisms
            .repurchases
            .get(&instance)
            .copied();
        (gold(&sim) - before, record, sim.compute_state_hash())
    };
    let (low_price, low_record, _) = run(truth_defs(
        0,
        20,
        SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW,
        0,
    ));
    let (high_price, high_record, _) = run(truth_defs(
        0,
        80,
        SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW,
        0,
    ));
    assert!(
        low_price > 0 && high_price > low_price,
        "reason=truth_changes_price"
    );
    assert_eq!(low_record.map(|r| r.price), Some(low_price));
    assert_eq!(high_record.map(|r| r.price), Some(high_price));
    assert_eq!(low_record.map(|r| r.ratio_percent), Some(20));
    assert_eq!(high_record.map(|r| r.ratio_percent), Some(80));
    // 元断言防恒真：成交价确实来自注入比例，而非恒定的登记价。
    let shops = synthetic_item_shop_definitions();
    assert_eq!(
        shops.effective_sell_price_with_ratio(ITEM_CONSUMABLE, 20),
        Some(low_price),
        "reason=price_is_ratio_derived"
    );
    assert_eq!(
        shops.effective_sell_price_with_ratio(ITEM_CONSUMABLE, 80),
        Some(high_price),
        "reason=price_is_ratio_derived"
    );

    let neutral = neutral_defs();
    let fallback = truth_defs(
        0,
        SYNTHETIC_REPURCHASE_RATIO_PERCENT,
        SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW,
        0,
    );
    assert_eq!(
        neutral.content_hash(),
        fallback.content_hash(),
        "reason=neutral_defs_hash"
    );
    let (_, _, neutral_hash) = run(neutral);
    let (_, _, fallback_hash) = run(fallback);
    assert_eq!(neutral_hash, fallback_hash, "reason=neutral_state_hash");
}

/// R7.4 注入交互距离真值真参与判定：距离外显式拒单、不改资源 / 背包。
#[test]
fn injected_repurchase_radius_truth_rejects_out_of_range_without_partial_writes() {
    let (sim, content) = create_sim(truth_defs(0, 50, SCALE, 0));
    let mut sim = with_state(&sim, content, |snapshot| {
        inject_bag(snapshot, hero(), &[ITEM_CONSUMABLE]);
        // 把英雄移到注入交互半径之外（Q47.16 整数域）。
        if let Some(position) = snapshot.positions.iter_mut().find(|p| p.entity == HERO_ID) {
            position.x = SHOP_X + 20 * SCALE;
        }
    });
    let instance = bag_instance(0);
    let before = gold(&sim);
    sim.submit_gameplay_command(sell(1, 1, instance)).unwrap();
    step_n(&mut sim, 1);
    let snapshot = sim.capture_snapshot();
    assert_eq!(gold(&sim), before, "reason=no_gold_write");
    assert!(
        snapshot.melee_mechanisms.repurchases.is_empty(),
        "reason=no_repurchase"
    );
    assert!(
        snapshot
            .item_shop
            .bags
            .get(&hero())
            .unwrap()
            .slot_of(instance)
            .is_some()
    );
    assert!(
        sim.item_shop_state()
            .facts
            .values()
            .any(|f| f.kind == w3_core::ItemShopFactKind::Rejected)
    );
}

/// R7.3 时间解锁 / R8.6 市场刷新 / R8.2 掉落梯度共用既有确定性消费序列，
/// 双实例交错逐帧哈希与快照一致，快照恢复后从 N+1 继续。
#[test]
fn unlock_refresh_and_drop_gradient_share_one_deterministic_consumption_sequence() {
    let frozen = truth_defs(5, 50, SYNTHETIC_REPURCHASE_INTERACT_RADIUS_RAW, 2);
    let (base, content) = create_sim(frozen);
    let prepared = with_state(&base, content, |snapshot| {
        snapshot.gameplay.players.entry(PLAYER).or_default().gold = 1000;
        snapshot.item_shop.stock.insert(SHELF_CONSUMABLE, 3);
        snapshot.creep_camps.next_ground_item_id = GROUND_ITEM_ID_BASE + 1000;
    });
    let build = || {
        let mut sim = RtsMatch::restore_snapshot(
            prepared.capture_snapshot(),
            StaticWorld::default(),
            content,
        )
        .unwrap();
        for command in [
            buy(1, 1, SHELF_CONSUMABLE), // 解锁前：拒单
            refresh(2, 1, 41),           // 市场刷新消费随机码
            refresh(2, 2, 41),           // 同批次重复投递：幂等
            buy(6, 1, SHELF_CONSUMABLE), // 解锁后：成交
        ] {
            sim.submit_gameplay_command(command).unwrap();
        }
        sim
    };
    let mut a = build();
    let mut b = build();
    for frame in 0..8 {
        if frame % 2 == 0 {
            a.step();
            b.step();
        } else {
            b.step();
            a.step();
        }
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=frame_{frame}"
        );
        assert_eq!(a.first_difference(&b), None);
        assert_eq!(
            a.capture_snapshot(),
            b.capture_snapshot(),
            "reason=snapshot_{frame}"
        );
    }
    let sa = a.capture_snapshot();
    // 时间解锁真值：解锁前拒单、解锁后成交，且刷新批次只消费一次。
    assert_eq!(
        sa.item_shop.refresh_batches.len(),
        1,
        "reason=refresh_idempotent"
    );
    assert_eq!(
        sa.item_shop.refresh_draws.len(),
        1,
        "reason=one_consumption"
    );
    assert!(
        sa.item_shop
            .stock
            .get(&SHELF_CONSUMABLE)
            .copied()
            .unwrap_or(0)
            < 3
    );
    assert_eq!(
        sa.creep_camps.rng_state,
        b.capture_snapshot().creep_camps.rng_state
    );
    assert_eq!(
        sa.creep_camps.rng_draws,
        b.capture_snapshot().creep_camps.rng_draws
    );
    // 帧 N 捕获 / 销毁 / 恢复后继续跑到帧 M，与未中断实例逐帧一致。
    let mut restored = RtsMatch::restore_snapshot(sa, StaticWorld::default(), content).unwrap();
    for _ in 0..4 {
        a.step();
        restored.step();
        assert_eq!(a.compute_state_hash(), restored.compute_state_hash());
        assert_eq!(a.capture_snapshot(), restored.capture_snapshot());
        assert_eq!(restored.first_difference(&a), None);
    }
}

/// R8.2 掉落等级梯度查表：注入步进改变内容身份、默认中性返回 `None`；
/// 反例元断言证明该判据不是恒真（形态①）。
#[test]
fn drop_gradient_lookup_is_definition_driven_with_non_tautological_meta_assertion() {
    let neutral = MeleeMechanismsConstants::default();
    assert_eq!(
        neutral.combat.tier_drop_set_limit(3),
        None,
        "reason=neutral_step"
    );
    let mut injected = neutral.clone();
    injected.combat.tier_drop_unlock_step = 2;
    assert_eq!(injected.combat.tier_drop_set_limit(1), Some(2));
    assert_eq!(injected.combat.tier_drop_set_limit(3), Some(6));
    // 元断言：把梯度查表改成恒定上限会令上面两条断言失败。
    let degenerate = |tier: u8| Some(usize::from(tier));
    assert_ne!(degenerate(3), injected.combat.tier_drop_set_limit(3));
    // 注入值改变内容身份，联机两端定义不一致由既有内容身份校验拒绝。
    assert_ne!(
        truth_defs(0, 50, SCALE, 0).content_hash(),
        truth_defs(0, 50, SCALE, 2).content_hash()
    );
    // 本 change 不新增权威字段：三版本号与快照形状保持 v24。
    assert_eq!(SNAPSHOT_VERSION, 24);
    assert_eq!(SIM_VERSION, 24);
}

/// 零资产与数据驱动静态断言（R1.2 / R9.1 / §14 第 2 条 / ADR 0001）：
/// 仓库源码零 MPQ 派生表名 / 四字符 rawcode / 原版字段名，中立建筑结算
/// 入口无建筑名白名单特判，12 张必需表契约不被已删结构表复活。
#[test]
fn zero_asset_and_no_name_whitelist_static_assertions() {
    const SOURCES: &[&str] = &[
        include_str!("../src/gameplay.rs"),
        include_str!("../src/item_shop.rs"),
        include_str!("../src/creep.rs"),
        include_str!("../src/faction_neutral.rs"),
        include_str!("../src/sim_match_items_faction.rs"),
        include_str!("../src/sim_match_world.rs"),
        include_str!("../src/melee_mechanisms.rs"),
    ];
    const FORBIDDEN: &[&str] = &[
        "CampScripts.yaml",
        "DropTables.yaml",
        "NeutralCategories.yaml",
        "DefIdAliases.yaml",
        "ngme",
        "nmrk",
        "PawnItemRate",
        "PawnItemRange",
        "goldCost",
        "stockMax",
        "building_name ==",
        "name ==",
    ];
    for source in SOURCES {
        for token in FORBIDDEN {
            assert!(!source.contains(token), "reason=forbidden_token_{token}");
        }
    }
    // 数据驱动分派：类别与服务码一一对应，MUST NOT 依赖名字特判。
    for (kind, service) in w3_core::NeutralBuildingKind::ALL
        .iter()
        .zip(w3_core::NeutralService::ALL.iter())
    {
        assert!(kind.supports(*service));
        assert_eq!(kind.code(), service.code());
    }
}

/// R7.6 专门边界（M6 收口）：道具 abilList / 效果继续走既有 `EffectDef`
/// 组合与 `Settlement` 单一所有者；M6 的整数 VM 只在 `run_ai` 接缝产出
/// 既有玩法命令值，MUST NOT 由 VM 直接执行任意 JASS 技能或反写效果层。
#[test]
fn r76_item_effects_stay_in_effectdef_composition_with_vm_command_plane() {
    const EFFECT_SOURCES: &[&str] = &[
        include_str!("../src/item_shop.rs"),
        include_str!("../src/creep.rs"),
        include_str!("../src/sim_match_items_faction.rs"),
        include_str!("../src/ability_effect.rs"),
        include_str!("../src/ability_system.rs"),
    ];
    for source in EFFECT_SOURCES {
        assert!(
            !source.contains("JassVm"),
            "reason=no_jass_vm_in_effect_layer"
        );
        assert!(
            !source.contains("jass_vm"),
            "reason=no_jass_vm_in_effect_layer"
        );
        assert!(
            !source.contains("TriggerVm"),
            "reason=no_trigger_vm_in_effect_layer"
        );
    }
    // VM 只产出既有命令面，不新增技能直调 / 表现层反写旁路。
    let vm = include_str!("../src/jass_vm.rs");
    assert!(
        vm.contains("GameplayCommandKind"),
        "reason=vm_uses_command_plane"
    );
    assert!(
        vm.contains("EffectDef"),
        "reason=vm_uses_effect_composition"
    );
    for token in [
        "execute_jass_skill",
        "jass_ability",
        "use std::collections::HashMap",
        "std::time::",
        "f64::",
        "f32::",
        "DefaultHasher",
    ] {
        assert!(!vm.contains(token), "reason=forbidden_vm_token_{token}");
    }
    let world = include_str!("../src/sim_match_world.rs");
    assert!(
        world.contains("validate_gameplay_command"),
        "reason=same_validation_entry"
    );
    assert!(
        world.contains("apply_gameplay"),
        "reason=same_command_entry"
    );
    // 编译期类型证据：货架与掉落表效果字段都是既有 `EffectDef` 组合。
    let shops = synthetic_item_shop_definitions();
    let shelf_effect: w3_core::EffectDef = shops
        .shelf(SHELF_CONSUMABLE)
        .expect("synthetic shelf")
        .effect;
    assert_eq!(shelf_effect.kind, w3_core::EffectKind::Heal);
    let mut table = w3_core::DropTable::default();
    table.effects.insert(ITEM_CONSUMABLE, shelf_effect);
    assert_eq!(table.effects.get(&ITEM_CONSUMABLE), Some(&shelf_effect));
    // 元断言：源码里确实存在 `EffectDef` 组合入口，避免断言空转恒真。
    assert!(include_str!("../src/item_shop.rs").contains("EffectDef"));
}
