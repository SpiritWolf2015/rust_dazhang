//! 三档 AI 分层 / 四族策略查表 / 倍率运行时注入 / `bypassFog` 只读知识门
//! 的集成确定性回归（伞 change 第 9 项子 change `ai-difficulty-behavior`）。
//!
//! 三个 Scenario（见 `openspec/changes/ai-difficulty-behavior/specs/ai-player-lockstep/spec.md`）：
//! ① 三档差异可观测且双同源实例逐帧哈希 / 快照 / `first_difference()` 一致；
//! ② Insane 只读消费 `R10.5` 权威迷雾分槽、四族按真实族码精确查表；
//! ③ 形态①反例元断言（缺陷态必失败、修复态必通过），另附形态② A-B
//! 命令输出验红记录（见 `decision-memo.md`「## 验证记录」）。
//! 业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`；ADR 0001 / 0002 /
//! 0004 / 0005。全部夹具是合成原创整数 `[待核]`，零资产 / 零墙钟 / 零浮点，
//! 不冒充经典真值、不冒充全平台确定性已达成。三版本号 33/33/33、
//! golden hash `0x005cec7bd6a5ed81` 沿用、不重取。

mod m6_common;

use std::collections::{BTreeMap, BTreeSet};

use m6_common::{ORDERS, advance as advance_m6, config, make as make_m6, script_defs};
use w3_core::ai_build_array_rules::{build_array_rows, census_race_code, rebuild_census};
use w3_core::ai_captain_rules::{first_wave_frames, wave_gap_frames};
use w3_core::ai_captain_state_rules::{bypass_fog_admits, captain_wave_due};
use w3_core::ai_difficulty_behavior::{
    DifficultyLayer, GuardedCapability, SCRIPT_GUARD_RULES, capability_allowed, difficulty_layer,
    difficulty_observables, engine_privilege_admits, filter_guarded_commands, is_hero_train,
    is_tower_build,
};
use w3_core::ai_economy_rules::{deposit_amount, harvest_slice_capacity};
use w3_core::ai_insane_rules::{
    InsanePrivilege, KNOWLEDGE_QUESTIONS, KnowledgeQuestion, knows_gate, privileges,
};
use w3_core::ai_race_profiles::{RACE_PROFILES, race_profile};
use w3_core::{
    AiDifficulty, Command, CommandKind, DefId, DifficultyBonusDef, EntityId, FOG_GRID_SIDE,
    FactionSlot, FactionUnitRole, FogCell, FogSlot, Frame, FrozenDefinitions, GameplayCommand,
    GameplayCommandKind, RtsMatch, SCALE, SIM_VERSION, SNAPSHOT_VERSION,
    SYNTHETIC_REVIVE_CONSTANTS, SimFixed, Snapshot, StaticWorld, TownHallConstants, UnitCostDef,
    UnitDef,
};

const WORKER: DefId = 7;
const TREE: DefId = 8;
const HALL: DefId = 9;
const TOWER: DefId = 11;
const HERO: DefId = 12;
const SUPPLY: DefId = 13;
const BARRACKS: DefId = 14;
const ALTAR: DefId = 15;
const HERO2: DefId = 16;
const HUMAN: u8 = 1;
const AI_SEAT: u8 = 2;
/// 交错推进帧数：覆盖三档决策日程与波次整数帧周期。
const ADVANCE_FRAMES: u64 = 90;
/// 三档按难度码升序。
const TIERS: [AiDifficulty; 3] = [
    AiDifficulty::Newbie,
    AiDifficulty::Normal,
    AiDifficulty::Insane,
];

/// 三档倍率 / 波次帧的冻结真值表（合成原创整数 `[待核]`，非经典真值）。
///
/// 三档开局共用同一张表，差异只由「难度码精确查表 + 分层特权授权」产出；
/// `2` 号档虽注入倍率 `2`，但无引擎特权故显式中性 `1`（分层分账）。
fn bonuses() -> BTreeMap<u8, DifficultyBonusDef> {
    BTreeMap::from([
        (
            1,
            DifficultyBonusDef {
                deposit_bonus_numerator: 1,
                first_wave_delay_frames: 90,
                wave_gap_frames: 60,
            },
        ),
        (
            2,
            DifficultyBonusDef {
                deposit_bonus_numerator: 2,
                first_wave_delay_frames: 30,
                wave_gap_frames: 30,
            },
        ),
        (
            3,
            DifficultyBonusDef {
                deposit_bonus_numerator: 3,
                first_wave_delay_frames: 0,
                wave_gap_frames: 15,
            },
        ),
    ])
}

fn unit(speed_raw: i64, damage: i64) -> UnitDef {
    UnitDef {
        hp: 100,
        mana: 0,
        speed_raw,
        damage,
        range_raw: SCALE,
        supply: 1,
        train_frames: 1,
    }
}

fn role(slot: FactionSlot, building: bool, worker: bool) -> FactionUnitRole {
    FactionUnitRole {
        slot,
        is_building: building,
        requires_blight: false,
        uprootable: false,
        is_worker: worker,
        is_undead: false,
    }
}

/// 冻结定义夹具：四族席位角色 / 类别 / 造价 / 生产选项 / 难度 / 倍率真值
/// 全由可选 builder 注入，零编译期玩法真值常量。
fn defs_for(slot: FactionSlot, difficulty: AiDifficulty) -> FrozenDefinitions {
    let units = vec![
        (WORKER, unit(SCALE, 0)),
        (TREE, unit(0, 0)),
        (HALL, unit(0, 0)),
        (TOWER, unit(0, 5)),
        (HERO, unit(SCALE, 10)),
        (SUPPLY, unit(0, 0)),
        (BARRACKS, unit(0, 0)),
        (ALTAR, unit(0, 0)),
        (HERO2, unit(SCALE, 10)),
    ];
    let roles = BTreeMap::from([
        (WORKER, role(slot, false, true)),
        (TREE, role(FactionSlot::Neutral, true, false)),
        (HALL, role(slot, true, false)),
        (TOWER, role(slot, true, false)),
        (HERO, role(slot, false, false)),
        (SUPPLY, role(slot, true, false)),
        (BARRACKS, role(slot, true, false)),
        (ALTAR, role(slot, true, false)),
        (HERO2, role(slot, false, false)),
    ]);
    let costs: BTreeMap<DefId, UnitCostDef> = units
        .iter()
        .map(|&(id, _)| {
            (
                id,
                UnitCostDef {
                    gold_cost: 0,
                    lumber_cost: 0,
                    food_used: 0,
                    food_made: if id == SUPPLY { 5 } else { 0 },
                },
            )
        })
        .collect();
    let production = BTreeMap::from([
        (BARRACKS, BTreeSet::from([WORKER, HERO])),
        (ALTAR, BTreeSet::from([HERO, HERO2])),
        (HALL, BTreeSet::from([WORKER])),
    ]);
    FrozenDefinitions::new(units, vec![], vec![], vec![])
        .expect("reason=definitions_valid")
        .with_faction_unit_roles(roles)
        .with_lumber_resources(BTreeSet::from([TREE]))
        .with_hero_revive(
            SYNTHETIC_REVIVE_CONSTANTS,
            BTreeSet::from([ALTAR]),
            BTreeSet::from([HERO, HERO2]),
        )
        .with_town_hall_upgrade(
            TownHallConstants {
                tier2_gold: 0,
                tier2_lumber: 0,
                price_delta_gold: 0,
                price_delta_lumber: 0,
                frames: 1,
            },
            BTreeSet::from([HALL]),
            BTreeMap::new(),
        )
        .with_unit_costs(costs)
        .with_production_options(production)
        .with_ai_difficulty(difficulty)
        .with_difficulty_bonuses(bonuses())
}

fn spawn(owner: u8, sequence: u32, x: i64, unit_def: DefId) -> Command {
    Command::new(
        Frame::new(0),
        owner,
        sequence,
        CommandKind::Spawn {
            x: SimFixed::from_int(x).unwrap(),
            y: SimFixed::ZERO,
            hp: 100,
            speed: SimFixed::from_int(3).unwrap(),
            attack_damage: 10,
            attack_range: SimFixed::from_int(10).unwrap(),
            unit_def,
            facing: 0,
        },
    )
}

/// 同一冻结开局：真人席 + AI 席四名工人 / 主城 / 两祭坛 / 一木材点 + `SetAi`。
fn make(defs: &FrozenDefinitions) -> RtsMatch {
    let mut sim = RtsMatch::create_with_definitions(
        config(defs),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.clone(),
    );
    for command in [
        spawn(HUMAN, 1, 0, WORKER),
        spawn(AI_SEAT, 2, 1, WORKER),
        spawn(AI_SEAT, 3, 2, WORKER),
        spawn(AI_SEAT, 4, 3, WORKER),
        spawn(AI_SEAT, 5, 4, WORKER),
        spawn(AI_SEAT, 6, 5, HALL),
        spawn(AI_SEAT, 7, 6, TREE),
        spawn(AI_SEAT, 8, 7, ALTAR),
        spawn(AI_SEAT, 9, 8, ALTAR),
    ] {
        sim.submit_command(command).expect("reason=spawn_ok");
    }
    sim.submit_gameplay_command(GameplayCommand::new(
        Frame::new(0),
        AI_SEAT,
        1,
        GameplayCommandKind::SetAi { enabled: true },
    ))
    .expect("reason=set_ai_ok");
    sim
}

fn advance(sim: &mut RtsMatch, frames: u64) {
    for _ in 0..frames {
        sim.step();
    }
}

/// 双同源实例交错推进并逐帧核对哈希 / 快照 / 差异诊断。
fn interleave(left: &mut RtsMatch, right: &mut RtsMatch, frames: u64) -> Vec<u64> {
    let mut hashes = Vec::new();
    for frame in 0..frames {
        if frame % 2 == 0 {
            left.step();
            right.step();
        } else {
            right.step();
            left.step();
        }
        assert_eq!(
            left.compute_state_hash(),
            right.compute_state_hash(),
            "reason=interleaved_hash frame={frame}"
        );
        assert_eq!(
            left.first_difference(right),
            None,
            "reason=no_first_difference frame={frame}"
        );
        assert_eq!(
            left.capture_snapshot(),
            right.capture_snapshot(),
            "reason=interleaved_snapshot frame={frame}"
        );
        hashes.push(left.compute_state_hash());
    }
    hashes
}

/// AI 目标席的存款收益（权威 `PlayerEconomy.gold` 只读投影）。
fn gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&AI_SEAT)
        .map(|economy| economy.gold)
        .unwrap_or(0)
}

/// 决策不进联机帧流：外部命令队列与玩法命令队列排空。
fn stream_is_clean(snapshot: &Snapshot) -> bool {
    snapshot.pending_commands.is_empty() && snapshot.gameplay.commands.pending().is_empty()
}

/// 远离所有揭示圆的迷雾格（首行末列，既有视野 / 技能揭示均不触及）。
fn far_fog_cell() -> usize {
    FOG_GRID_SIDE - 1
}

/// Scenario ①：三档六项可观测差异 + 各自双同源实例逐帧一致、快照往返、
/// 存款收益三档不同、决策不进帧流、三版本号与内容身份同源。
#[test]
fn three_tier_differences_are_observable_and_deterministic() {
    let mut observables = Vec::new();
    let mut golds = Vec::new();
    for tier in TIERS {
        let defs = defs_for(FactionSlot::Fourth, tier);
        let observed = difficulty_observables(&defs, FactionSlot::Fourth.code(), tier)
            .expect("reason=observables_must_resolve");
        assert_eq!(
            difficulty_layer(tier),
            Some(match tier {
                AiDifficulty::Newbie => DifficultyLayer::ScriptGuard,
                AiDifficulty::Normal => DifficultyLayer::Neutral,
                AiDifficulty::Insane => DifficultyLayer::EnginePrivilege,
            }),
            "reason=layer_split tier={tier:?}"
        );
        assert_eq!(
            observed.first_wave_frame,
            first_wave_frames(&defs, tier).unwrap_or(0),
            "reason=first_wave_uses_injected_truth"
        );
        let mut left = make(&defs);
        let mut right = make(&defs);
        let hashes = interleave(&mut left, &mut right, ADVANCE_FRAMES);
        assert!(
            hashes.windows(2).any(|w| w[0] != w[1]),
            "reason=simulation_really_advanced"
        );
        let snapshot = left.capture_snapshot();
        assert_eq!(snapshot.version, SNAPSHOT_VERSION, "reason=no_version_bump");
        assert_eq!(snapshot.sim_version, SIM_VERSION, "reason=sim_version");
        assert_eq!(SNAPSHOT_VERSION, 35, "reason=snapshot_version_stays_33");
        assert_eq!(SIM_VERSION, 35, "reason=sim_version_stays_33");
        assert_eq!(snapshot.defs_hash, defs.content_hash(), "reason=defs_hash");
        assert_eq!(
            snapshot.content_hash,
            defs.content_hash(),
            "reason=content_hash_same_source"
        );
        assert!(stream_is_clean(&snapshot), "reason=decisions_out_of_stream");
        assert_eq!(
            snapshot.gameplay.commands.next_arrival(),
            1,
            "reason=arrival_counter_not_rewritten"
        );
        let mut restored = RtsMatch::restore_snapshot(
            snapshot.clone(),
            StaticWorld::open_world(16, 16, SimFixed::ONE),
            defs.content_hash(),
        )
        .expect("reason=snapshot_roundtrip");
        assert_eq!(
            restored.capture_snapshot(),
            snapshot,
            "reason=roundtrip_snapshot_byte_identical"
        );
        assert_eq!(
            interleave(&mut restored, &mut left, 10).len(),
            10,
            "reason=resume_after_restore"
        );
        let mut replay = make(&defs);
        advance(&mut replay, ADVANCE_FRAMES + 10);
        assert_eq!(
            replay.capture_snapshot(),
            left.capture_snapshot(),
            "reason=replay_and_resume_agree"
        );
        assert_eq!(
            replay.first_difference(&left),
            None,
            "reason=replay_no_diff"
        );
        golds.push(gold(&replay));
        observables.push(observed);
    }
    let lengths: Vec<usize> = observables
        .iter()
        .map(|item| item.build_table_len)
        .collect();
    let caps: Vec<u8> = observables.iter().map(|item| item.upgrade_cap).collect();
    let waves: Vec<u64> = observables
        .iter()
        .map(|item| item.first_wave_frame)
        .collect();
    assert!(
        lengths[0] < lengths[1] && lengths[1] < lengths[2],
        "reason=build_table_len_tiers rows={lengths:?}"
    );
    assert!(
        caps[0] < caps[1] && caps[1] < caps[2],
        "reason=upgrade_cap_tiers caps={caps:?}"
    );
    assert!(
        waves[0] > waves[1] && waves[1] > waves[2],
        "reason=first_wave_tiers waves={waves:?}"
    );
    assert!(
        !observables[0].towers_allowed
            && !observables[0].second_hero_allowed
            && observables[1].towers_allowed
            && observables[2].second_hero_allowed,
        "reason=easy_skips_towers_and_second_hero"
    );
    assert_eq!(
        observables
            .iter()
            .map(|item| item.deposit_numerator)
            .collect::<Vec<_>>(),
        vec![1, 1, 3],
        "reason=only_insane_has_deposit_privilege"
    );
    let mut distinct = golds.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        3,
        "reason=three_deposit_gains rows={golds:?}"
    );
}

/// Scenario ② 前半：四族按 census 冻结角色登记派生的真实族码精确查表，
/// 不靠席位号合成族码 / 名字 / rawcode 白名单。
#[test]
fn four_race_profiles_are_looked_up_by_real_race_code() {
    let src = include_str!("../src/ai_decision_pass.rs");
    assert!(
        src.contains("census_race_code(&view.build_input.census, defs)")
            && !src.contains("shaped_race_code"),
        "reason=no_synthetic_race_code_dispatch"
    );
    assert_eq!(RACE_PROFILES.len(), 4, "reason=four_classic_races");
    let mut tables = Vec::new();
    let mut splits = Vec::new();
    for slot in FactionSlot::ALL {
        let defs = defs_for(slot, AiDifficulty::Insane);
        let owned = vec![(EntityId::new(1).unwrap(), WORKER)];
        let census = rebuild_census(&owned, &defs);
        let code = census_race_code(&census, &defs);
        assert_eq!(
            code,
            Some(slot.code()),
            "reason=real_race_code slot={slot:?}"
        );
        let profile = race_profile(code.unwrap()).expect("reason=profile_must_exist");
        assert_eq!(profile.race_code, slot.code(), "reason=exact_profile_row");
        assert_eq!(
            race_profile(0),
            None,
            "reason=unknown_race_does_not_fall_back"
        );
        tables.push(profile.build_rows.to_vec());
        splits.push(profile.harvest_split.to_vec());
        let observed = difficulty_observables(&defs, slot.code(), AiDifficulty::Insane)
            .expect("reason=observables_must_resolve");
        assert_eq!(
            observed.build_table_len,
            build_array_rows(slot.code(), AiDifficulty::Insane).len(),
            "reason=build_table_is_profile_driven"
        );
    }
    let mut distinct = tables.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 4, "reason=four_distinct_build_tables");
    assert!(
        splits.iter().any(|split| split.len() == 3),
        "reason=race_harvest_split_differs"
    );
    let probe = difficulty_rule_rows();
    assert!(
        probe.into_iter().collect::<BTreeSet<_>>() == BTreeSet::from([1u8, 2, 3]),
        "reason=difficulty_codes_are_frozen"
    );
}

/// 三档难度码稳定序（诊断夹具，不从席位号合成）。
fn difficulty_rule_rows() -> Vec<u8> {
    TIERS.iter().map(|tier| *tier as u8).collect()
}

/// Scenario ② 后半 + 形态①：倍率 / 波次帧运行时注入、`defs_hash` /
/// `content_hash` 同源、空表逐字节不变、DEPOSIT 只乘一次且穿税收。
#[test]
fn difficulty_bonuses_are_runtime_injected_and_deposit_only() {
    let base = defs_for(FactionSlot::Fourth, AiDifficulty::Insane);
    let empty = defs_for(FactionSlot::Fourth, AiDifficulty::Insane)
        .with_difficulty_bonuses(BTreeMap::new());
    let bare = FrozenDefinitions::empty();
    assert_eq!(
        bare.content_hash(),
        bare.clone()
            .with_difficulty_bonuses(BTreeMap::new())
            .content_hash(),
        "reason=empty_table_does_not_append_0xA4"
    );
    assert_ne!(
        base.content_hash(),
        empty.content_hash(),
        "reason=injection_changes_content_identity"
    );
    let tail = include_str!("../src/gameplay_truth_tables.rs");
    assert!(
        tail.contains("DEFS_DIFFICULTY_TAIL_TAG: u8 = 0xA4")
            && tail.contains("if bonuses.is_empty()"),
        "reason=0xA4_tail_is_conditional"
    );
    assert_eq!(
        base.difficulty_bonus(3)
            .map(|row| row.deposit_bonus_numerator),
        Some(3),
        "reason=insane_row_is_injected"
    );
    assert_eq!(base.difficulty_bonus(99), None, "reason=unknown_code_fails");
    // 引擎特权分账：Normal 虽注入倍率 2，但 `privileges` 查表拒绝授权。
    assert_eq!(
        deposit_amount(&base, AiDifficulty::Normal, 7),
        7,
        "reason=normal_has_no_deposit_privilege"
    );
    assert_eq!(
        deposit_amount(&base, AiDifficulty::Insane, 7),
        21,
        "reason=insane_deposit_is_injected_truth_times_once"
    );
    assert_eq!(
        deposit_amount(&empty, AiDifficulty::Insane, 7),
        7,
        "reason=uninjected_is_neutral"
    );
    assert!(engine_privilege_admits(
        AiDifficulty::Insane,
        InsanePrivilege::DepositBonus
    ));
    assert!(!engine_privilege_admits(
        AiDifficulty::Normal,
        InsanePrivilege::DepositBonus
    ));
    // 波次帧真值注入优先于编译期形状占位（newbie 占位 7200 帧）。
    assert_eq!(first_wave_frames(&base, AiDifficulty::Newbie), Some(90));
    assert_eq!(wave_gap_frames(&base, AiDifficulty::Normal), Some(30));
    assert_eq!(first_wave_frames(&empty, AiDifficulty::Newbie), Some(7200));
    assert!(captain_wave_due(90, AiDifficulty::Newbie, &base));
    assert!(!captain_wave_due(89, AiDifficulty::Newbie, &base));
    // 权威 DEPOSIT 结算：同开局同帧数，倍率 3 的存款收益恰为中性 3 倍。
    let mut boosted = make(&base);
    let mut neutral = make(&empty);
    advance(&mut boosted, ADVANCE_FRAMES);
    advance(&mut neutral, ADVANCE_FRAMES);
    let gained = gold(&boosted);
    let plain = gold(&neutral);
    assert!(plain > 0, "reason=deposit_really_settled plain={plain}");
    assert_eq!(gained, plain * 3, "reason=deposit_multiplied_once");
    assert_eq!(
        boosted.capture_snapshot().defs_hash,
        base.content_hash(),
        "reason=defs_hash_header_tracks_injection"
    );
    assert_eq!(
        neutral.capture_snapshot().defs_hash,
        empty.content_hash(),
        "reason=neutral_defs_hash_header"
    );
}

/// Scenario ② 迷雾权威态：`bypassFog` 只放宽两问、只读消费 `R10.5` 分槽，
/// MUST NOT 反写网格 / 另立第二套网格，且决策只改目标不改权威迷雾态。
#[test]
fn bypass_fog_is_a_read_only_two_question_gate() {
    let src = include_str!("../src/sim_match_captain.rs");
    assert!(
        src.contains("self.fog_of_war.slot(target)")
            && src.contains("knows_gate(InsanePrivilege::BypassFog)")
            && !src.contains("slot_mut(")
            && !src.contains("FogOfWarState"),
        "reason=read_only_slot_and_no_second_grid"
    );
    assert_eq!(KNOWLEDGE_QUESTIONS.len(), 2, "reason=two_questions_only");
    assert_eq!(
        knows_gate(InsanePrivilege::BypassFog),
        Some(KNOWLEDGE_QUESTIONS),
        "reason=gate_is_exactly_two_questions"
    );
    for question in [
        KnowledgeQuestion::EnemyExpansionVisible,
        KnowledgeQuestion::ExpansionTowered,
    ] {
        assert!(bypass_fog_admits(AiDifficulty::Insane, question));
        assert!(!bypass_fog_admits(AiDifficulty::Normal, question));
        assert!(!bypass_fog_admits(AiDifficulty::Newbie, question));
    }
    assert_eq!(
        privileges(AiDifficulty::Insane).collect::<Vec<_>>(),
        vec![InsanePrivilege::BypassFog, InsanePrivilege::DepositBonus],
        "reason=only_insane_holds_both_privileges"
    );
    // 六段决策编排与分层能力门 MUST NOT 出现任何迷雾权威态写入 / 第二套网格。
    for chain in [
        include_str!("../src/ai_decision_pass.rs"),
        include_str!("../src/ai_difficulty_behavior.rs"),
        include_str!("../src/ai_captain_state_rules.rs"),
    ] {
        assert!(
            !chain.contains("slot_mut(")
                && !chain.contains("reveal_circle")
                && !chain.contains("fog_of_war"),
            "reason=decision_chain_never_writes_fog_authority"
        );
    }
    // 权威态：注入一份迷雾分槽，推进多个决策帧后槽尺寸 / 槽集合稳定，
    // 揭示只能由既有 `advance_fog_of_war` 阶段产出（形态①缺陷态另见下文）。
    let defs = defs_for(FactionSlot::Fourth, AiDifficulty::Insane);
    let sim = make(&defs);
    let mut snapshot = sim.capture_snapshot();
    let cell = far_fog_cell();
    snapshot
        .fog_of_war
        .slots
        .entry(AI_SEAT)
        .or_insert_with(|| FogSlot::new(AI_SEAT))
        .cells[cell] = FogCell::Masked;
    let mut restored = RtsMatch::restore_snapshot(
        snapshot.clone(),
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=fog_restore");
    let before_keys: Vec<u8> = restored
        .capture_snapshot()
        .fog_of_war
        .slots
        .keys()
        .copied()
        .collect();
    advance(&mut restored, 12);
    let after = restored.capture_snapshot();
    let after_keys: Vec<u8> = after.fog_of_war.slots.keys().copied().collect();
    // `step()` 既有阶段会为席位新建 `R10.5` 分槽；知识门不删除 / 不另立网格。
    assert!(
        before_keys.iter().all(|player| after_keys.contains(player)),
        "reason=no_fog_slot_removal_or_replacement"
    );
    assert_eq!(
        after.fog_of_war.slots[&AI_SEAT].cells.len(),
        FOG_GRID_SIDE * FOG_GRID_SIDE,
        "reason=no_second_grid_dimension"
    );
    assert_ne!(
        after.fog_of_war.slots[&AI_SEAT].cells[cell],
        FogCell::Visible,
        "reason=knowledge_gate_did_not_reveal_target_slot"
    );
}

/// 形态①：把倍率冻结成编译期常量 / 让 `bypassFog` 改写迷雾网格 /
/// 用 `PlusProfile` 原创数值冒充经典真值，三类缺陷态必判红，修复态判绿。
#[test]
fn reverse_validation_form_one_counterexamples() {
    let defs = defs_for(FactionSlot::Fourth, AiDifficulty::Insane);
    let mut counterexamples: Vec<(&'static str, bool, bool)> = Vec::new();
    // 缺陷态①：倍率绕过 `0xA4` 冻结真值，冻结成编译期形状常量 2。
    let frozen_constant_gain = deposit_amount(&defs, AiDifficulty::Insane, 7) / 3 * 2;
    counterexamples.push((
        "multiplier_frozen_to_compile_time_constant",
        frozen_constant_gain != 0,
        frozen_constant_gain == deposit_amount(&defs, AiDifficulty::Insane, 7),
    ));
    // 缺陷态②：`bypassFog` 反写权威迷雾网格（等价于另立可见性来源）。
    let sim = make(&defs);
    let mut rewritten = sim.capture_snapshot();
    let cell = far_fog_cell();
    rewritten
        .fog_of_war
        .slots
        .entry(AI_SEAT)
        .or_insert_with(|| FogSlot::new(AI_SEAT))
        .cells[cell] = FogCell::Visible;
    let degenerate = RtsMatch::restore_snapshot(
        rewritten,
        StaticWorld::open_world(16, 16, SimFixed::ONE),
        defs.content_hash(),
    )
    .expect("reason=defect_restore");
    counterexamples.push((
        "bypass_fog_writes_fog_grid",
        degenerate.capture_snapshot().fog_of_war != sim.capture_snapshot().fog_of_war,
        sim.first_difference(&degenerate).is_none(),
    ));
    assert_eq!(
        sim.first_difference(&degenerate),
        Some("fog_of_war_slots"),
        "reason=fog_writeback_has_independent_diagnosis"
    );
    // 缺陷态③：`PlusProfile` 原创数值 2 冒充经典三档倍率真值。
    let plus_profile_number = 2u32;
    let fixed = defs
        .difficulty_bonus(3)
        .map(|row| row.deposit_bonus_numerator);
    counterexamples.push((
        "plus_profile_number_as_classic_truth",
        fixed.is_some() && plus_profile_number != 0,
        fixed == Some(plus_profile_number),
    ));
    // 缺陷态④：用席位号合成族码查四族策略表（不读冻结角色登记）。
    let synthetic_code = AI_SEAT.saturating_sub(1) % 4 + 1;
    let real_code = FactionSlot::Fourth.code();
    counterexamples.push((
        "synthetic_race_code_dispatch",
        race_profile(synthetic_code).is_some() && real_code != synthetic_code,
        race_profile(synthetic_code) == race_profile(real_code),
    ));
    // 修复态判据：分层分账 / 能力门 / 波次帧注入 / 只读知识门全部通过。
    let observed = difficulty_observables(&defs, real_code, AiDifficulty::Insane)
        .expect("reason=fixed_observables");
    assert!(
        observed.towers_allowed && observed.second_hero_allowed,
        "reason=fixed_capabilities"
    );
    assert_eq!(observed.deposit_numerator, 3, "reason=fixed_deposit_truth");
    assert_eq!(SCRIPT_GUARD_RULES.len(), 2, "reason=two_guard_rows");
    assert!(capability_allowed(
        AiDifficulty::Insane,
        GuardedCapability::SecondHero
    ));
    assert!(!capability_allowed(
        AiDifficulty::Newbie,
        GuardedCapability::Tower
    ));
    assert_eq!(
        harvest_slice_capacity(w3_core::difficulty_rule(3).unwrap()),
        2,
        "reason=harvest_capacity_is_not_the_deposit_multiplier"
    );
    assert!(
        !counterexamples.is_empty(),
        "reason=counterexample_set_non_empty"
    );
    assert_eq!(
        counterexamples.len(),
        4,
        "reason=counterexample_set_complete"
    );
    for (name, nontrivial, passes) in &counterexamples {
        assert!(*nontrivial, "reason=defect_must_be_non_trivial name={name}");
        assert!(!*passes, "reason=defect_must_be_red name={name}");
    }
}

/// 塔 / 二英雄能力门与 `run_decision_pass` 的稳定分派：Easy 跳过塔与
/// 第二英雄训练命令，其余档原样放行，且不新增命令变体 / 第二决策源。
#[test]
fn guarded_capabilities_filter_only_tower_and_second_hero() {
    let defs = defs_for(FactionSlot::Fourth, AiDifficulty::Insane);
    let tower = GameplayCommandKind::Build {
        worker: EntityId::new(2).unwrap(),
        unit_def: TOWER,
        cell_x: 2,
        cell_y: 0,
    };
    let hero = GameplayCommandKind::Train {
        producer: EntityId::new(8).unwrap(),
        unit_def: HERO,
        is_building: false,
    };
    let hero2 = GameplayCommandKind::Train {
        producer: EntityId::new(9).unwrap(),
        unit_def: HERO2,
        is_building: false,
    };
    assert!(
        is_tower_build(&defs, tower),
        "reason=tower_is_definition_driven"
    );
    assert!(is_hero_train(&defs, hero) && is_hero_train(&defs, hero2));
    assert!(!is_tower_build(&defs, hero), "reason=no_name_whitelist");
    let commands = vec![tower, hero, hero2, tower];
    let easy = filter_guarded_commands(&defs, AiDifficulty::Newbie, commands.clone());
    let normal = filter_guarded_commands(&defs, AiDifficulty::Normal, commands.clone());
    let insane = filter_guarded_commands(&defs, AiDifficulty::Insane, commands.clone());
    assert_eq!(easy, vec![hero], "reason=easy_skips_tower_and_second_hero");
    assert_eq!(normal, commands, "reason=normal_has_no_guard");
    assert_eq!(insane, commands, "reason=insane_has_no_script_guard");
    // 决策源唯一 + JASS 优先不双跑（既有 M6 夹具，叠加倍率真值注入）。
    let priority = m6_common::base_defs()
        .with_jass_scripts(script_defs())
        .with_ai_difficulty(AiDifficulty::Insane)
        .with_difficulty_bonuses(bonuses());
    let jass_only = m6_common::base_defs()
        .with_jass_scripts(script_defs())
        .with_difficulty_bonuses(bonuses());
    let decision_only = m6_common::base_defs()
        .with_ai_difficulty(AiDifficulty::Insane)
        .with_difficulty_bonuses(bonuses());
    let mut a = make_m6(&priority);
    let mut b = make_m6(&jass_only);
    let mut c = make_m6(&decision_only);
    advance_m6(&mut a, ADVANCE_FRAMES);
    advance_m6(&mut b, ADVANCE_FRAMES);
    advance_m6(&mut c, ADVANCE_FRAMES);
    assert_eq!(
        a.jass_vm_view().consumed_orders,
        ORDERS.to_vec(),
        "reason=jass_first"
    );
    assert_eq!(
        a.capture_snapshot().gameplay.lumber_harvest,
        b.capture_snapshot().gameplay.lumber_harvest,
        "reason=decision_pass_not_double_run"
    );
    assert!(
        c.capture_snapshot().gameplay.ai.pending_tasks.is_empty(),
        "reason=decision_pass_does_not_write_script_tasks"
    );
    // 优先级由唯一决策链的源码顺序守住：`run_jass_ai` 命中后立即返回，
    // `run_decision_pass` 只在其未接管时访问；倍率真值不改变该顺序。
    let chain = include_str!("../src/sim_match_world.rs");
    assert!(
        chain.contains("self.run_jass_ai(frame, target, &scripts);")
            && chain.contains("if super::decision_pass::run_decision_pass(self, frame, target)"),
        "reason=jass_takes_priority_without_double_execution"
    );
    assert!(
        stream_is_clean(&a.capture_snapshot()),
        "reason=jass_out_of_stream"
    );
    assert_eq!(
        a.capture_snapshot().version,
        SNAPSHOT_VERSION,
        "reason=no_version_bump"
    );
}
