//! 块二十二「金矿实体来源并切换装配层」CPU 确定性回归。
//!
//! 路径 A (b) 拍板形状的装配层收尾：块二十一已在 `w3-core` 落地 R3.3 单矿
//! 上限 + R1.5 储量 / 耗尽（默认中性 0、`mine == EntityId::NONE` 回落既有
//! 全局近似），但 client / relay 装配层当时仍发未指定 mine 命令。本块把
//! `MeleeSetup` frame-0 已 `Spawn` 的真实金矿实体（`local_mine` /
//! `ai_mine`）填进三条装配层采集路径：开局 `gameplay_commands`、AI 外部
//! 脚本 `AiScript`、真人交互 `InputState::gather_commands`（经注入），使
//! 注入金矿真值常量后单矿逻辑在真实客户端脚本里生效；未注入 / 默认中性
//! 时既有行为逐字节不变（ADR 0001 / 0002 / 0004）。
//!
//! 全部为合成原创整数 fixture、合成视图，不读任何真实导出数据、不开 GPU
//! 窗口、不引入墙钟。含 `CODEBUDDY.md §5` 形态①反向验证：正式装配脚本
//! 「每条 `Gather` 指向真实矿」通过、退化脚本（mine 清零）必失败 + 元断言
//! 防恒真；另以「缺陷态改坏验红」临时把三处装配点改回 `NONE` 实跑验红。

use std::collections::BTreeMap;

use w3_client::melee::{
    AI_PLAYER, AiScript, EntityKind, LOCAL_PLAYER, MeleeSetup, Race, synthetic_definitions,
    synthetic_world,
};
use w3_client::{
    ClientApp, ClientCommand, FixedStepClient, InputAction, InputState, MovabilityMap, ScreenMapper,
};
use w3_core::{
    CombatConstants, EntityId, EntityView, FrozenDefinitions, GameplayCommand, GameplayCommandKind,
    MatchConfig, MeleeMechanismsConstants, RtsMatch, SCALE, StaticWorld, WorldView,
};
use w3_render::{ModelLibrary, TerrainMesh, TerrainVertex};

const SEED: u64 = 0x5eed;
const CONTENT_HASH: u64 = 0xC0FFEE;
/// 合成金矿储量初值（原创整数，非任何原版数值）。
const RESERVE: i64 = 1000;
/// 合成每帧采集量（原创整数，非任何原版数值）。
const PER_TICK: i64 = 3;

fn terrain() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 128.0,
        origin: [0.0, 0.0],
        cliff_layers: 0,
        water_level: 0.0,
    }
}

/// 注入金矿真值常量的定义层（路径 A：运行时注入、真值不入库）。
fn injected_defs(max_workers: i64, initial: i64, per_tick: i64) -> FrozenDefinitions {
    let mut constants = MeleeMechanismsConstants::default();
    constants.combat = CombatConstants {
        gold_mine_initial: initial,
        gold_mine_max_workers: max_workers,
        gold_mine_per_tick: per_tick,
        ..CombatConstants::default()
    };
    synthetic_definitions().with_melee_mechanisms(constants)
}

/// 按开局脚本装配一局：提交全部 `Spawn` 与开局 `Gather`。
fn build_sim(setup: &MeleeSetup, defs: FrozenDefinitions) -> RtsMatch {
    let config = MatchConfig {
        seed: SEED,
        logic_fps: 30,
        content_hash: defs.content_hash(),
    };
    let mut sim = RtsMatch::create_with_definitions(config, synthetic_world(), defs);
    for command in &setup.commands {
        sim.submit_command(*command)
            .expect("reason=spawn_command_rejected");
    }
    for command in &setup.gameplay_commands {
        sim.submit_gameplay_command(*command)
            .expect("reason=opening_gather_rejected");
    }
    sim
}

/// 在 `build_sim` 之上一次性提交真实 `AiScript` 外部命令（与
/// `MeleeDriver::new` 同口径），供单矿逻辑在 AI 脚本路径结算。
fn build_with_ai(setup: &MeleeSetup, defs: FrozenDefinitions, horizon: u64) -> RtsMatch {
    let mut sim = build_sim(setup, defs);
    for command in AiScript::new(setup, horizon).commands {
        sim.submit_gameplay_command(command)
            .expect("reason=ai_command_rejected");
    }
    sim
}

/// 逐帧推进到并执行 `frame`（frame 0 在第一次 `step()` 执行）。
fn step_to(sim: &mut RtsMatch, frame: u64) {
    for _ in 0..=frame {
        sim.step();
    }
}

/// 命令流里全部 `Gather` 的 `(player, unit, mine)`。
fn gather_mines(commands: &[GameplayCommand]) -> Vec<(u8, EntityId, EntityId)> {
    commands
        .iter()
        .filter_map(|command| match command.kind {
            GameplayCommandKind::Gather { unit, mine } => Some((command.player_id, unit, mine)),
            _ => None,
        })
        .collect()
}

/// 金矿权威状态（剩余储量 / 采集单位 → 目标矿绑定）。
fn mine_state(sim: &RtsMatch) -> (BTreeMap<EntityId, i64>, BTreeMap<EntityId, EntityId>) {
    let state = sim.capture_snapshot().melee_mechanisms;
    (state.gold_mine_remaining, state.gold_mine_workers)
}

fn ai_gold(sim: &RtsMatch) -> i64 {
    sim.capture_snapshot()
        .gameplay
        .players
        .get(&AI_PLAYER)
        .map(|economy| economy.gold)
        .unwrap_or(0)
}

/// 跑完真实 AI 脚本后的 AI 黄金（同一套装配、只变注入上限）。
fn ai_gold_after(setup: &MeleeSetup, defs: FrozenDefinitions) -> i64 {
    let mut sim = build_with_ai(setup, defs, 60);
    step_to(&mut sim, 60);
    ai_gold(&sim)
}

/// 交互 `Gather`：构造合成视图全屏框选 3 个农民、按 `G` 采集，
/// 返回每条命令的 `mine`。`injected = None` 表示装配层未注入（默认回落）。
fn interactive_gather_mines(injected: Option<EntityId>) -> Vec<EntityId> {
    let view = WorldView {
        tick: 4,
        rng: 0,
        entities: (1..=3)
            .map(|id| EntityView {
                id,
                x: 0,
                y: 0,
                facing: 0,
                speed: 3 * SCALE,
                hp: 60,
                owner: LOCAL_PLAYER,
                alive: true,
                has_target: false,
            })
            .collect(),
    };
    let mut boxes = BTreeMap::new();
    for id in 1..=3u64 {
        boxes.insert(id, ([100.0, 100.0], [140.0, 140.0]));
    }
    let mapper = ScreenMapper::new(1280.0, 720.0, 256.0, [0.0, 0.0], 1.0).with_entity_boxes(boxes);
    let mut input = InputState::new(LOCAL_PLAYER);
    if let Some(mine) = injected {
        input.set_local_mine(mine);
    }
    let map = MovabilityMap::new();
    input
        .apply(
            InputAction::SelectStart([0.0, 0.0]),
            &view,
            &mapper,
            &[],
            &map,
        )
        .expect("reason=select_start_rejected");
    input
        .apply(
            InputAction::SelectEnd([1280.0, 720.0]),
            &view,
            &mapper,
            &[],
            &map,
        )
        .expect("reason=select_end_rejected");
    let commands = input
        .apply(InputAction::Gather, &view, &mapper, &[], &map)
        .expect("reason=gather_rejected");
    commands
        .iter()
        .filter_map(|command| match command {
            ClientCommand::Gameplay(GameplayCommand {
                kind: GameplayCommandKind::Gather { mine, .. },
                ..
            }) => Some(*mine),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// 一、装配脚本 mine 正确性（块二十二改动本身）
// ---------------------------------------------------------------------------

#[test]
fn opening_gather_targets_real_mines() {
    let setup = MeleeSetup::new();
    assert_eq!(
        setup.gameplay_commands.len(),
        2,
        "reason=two_opening_gathers"
    );
    let mines = gather_mines(&setup.gameplay_commands);
    assert_eq!(mines.len(), 2, "reason=two_opening_gathers");
    assert_eq!(
        mines[0],
        (LOCAL_PLAYER, setup.local_peasants[0], setup.local_mine),
        "reason=local_gather_targets_local_mine"
    );
    assert_eq!(
        mines[1],
        (AI_PLAYER, setup.ai_peasants[0], setup.ai_mine),
        "reason=ai_gather_targets_ai_mine"
    );
    assert_ne!(setup.local_mine, EntityId::NONE, "reason=mine_not_none");
    assert_ne!(setup.ai_mine, EntityId::NONE, "reason=mine_not_none");
    assert_ne!(setup.local_mine, setup.ai_mine, "reason=two_distinct_mines");
    // `mine` 指向 frame-0 已 `Spawn` 的真实金矿实体。
    assert_eq!(
        setup.kinds.get(&setup.local_mine.value()),
        Some(&EntityKind::GoldMine),
        "reason=local_mine_is_spawned_gold_mine"
    );
    assert_eq!(
        setup.kinds.get(&setup.ai_mine.value()),
        Some(&EntityKind::GoldMine),
        "reason=ai_mine_is_spawned_gold_mine"
    );
}

#[test]
fn opening_gather_mines_are_race_independent() {
    let baseline = MeleeSetup::new();
    for local in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
        for ai in [Race::Human, Race::Orc, Race::Undead, Race::NightElf] {
            let setup = MeleeSetup::with_races(local, ai);
            assert_eq!(
                setup.gameplay_commands, baseline.gameplay_commands,
                "reason=opening_bytes_race_independent local={local:?} ai={ai:?}"
            );
        }
    }
}

#[test]
fn ai_script_gather_all_target_ai_mine() {
    let setup = MeleeSetup::new();
    let script = AiScript::new(&setup, 600);
    let gathers: Vec<_> = script
        .commands
        .iter()
        .filter(|c| matches!(c.kind, GameplayCommandKind::Gather { .. }))
        .collect();
    assert!(!gathers.is_empty(), "reason=ai_script_has_gathers");
    for command in gathers {
        match command.kind {
            GameplayCommandKind::Gather { mine, .. } => assert_eq!(
                mine, setup.ai_mine,
                "reason=every_ai_gather_targets_ai_mine"
            ),
            _ => unreachable!("reason=filtered_to_gather"),
        }
    }
    // 帧冻结外部脚本：同一装配两次构造逐字节一致（mine 稳定）。
    assert_eq!(script, AiScript::new(&setup, 600), "reason=deterministic");
}

// ---------------------------------------------------------------------------
// 二、交互采集注入（默认回落 / 注入生效 / 只读访问器 / ClientApp 转发）
// ---------------------------------------------------------------------------

#[test]
fn interactive_gather_default_falls_back_to_none() {
    let mines = interactive_gather_mines(None);
    assert!(!mines.is_empty(), "reason=interactive_gathers_generated");
    assert!(
        mines.iter().all(|mine| *mine == EntityId::NONE),
        "reason=uninjected_falls_back_to_legacy_approximation"
    );
}

#[test]
fn interactive_gather_uses_injected_local_mine() {
    let setup = MeleeSetup::new();
    let mines = interactive_gather_mines(Some(setup.local_mine));
    assert_eq!(mines.len(), 3, "reason=one_gather_per_selected_peasant");
    assert!(
        mines.iter().all(|mine| *mine == setup.local_mine),
        "reason=injected_mine_used_for_every_gather"
    );
}

#[test]
fn set_local_mine_and_default_mine_roundtrip() {
    let mine = EntityId::new(5).unwrap();
    let mut input = InputState::new(LOCAL_PLAYER);
    assert_eq!(
        input.default_mine(),
        EntityId::NONE,
        "reason=new_defaults_to_none"
    );
    let built = input.clone().with_local_mine(mine);
    assert_eq!(built.default_mine(), mine, "reason=with_local_mine");
    input.set_local_mine(mine);
    assert_eq!(input.default_mine(), mine, "reason=set_local_mine");
}

#[test]
fn client_app_with_local_mine_forwards_to_input() {
    let setup = MeleeSetup::new();
    let driver = FixedStepClient::new(SEED, CONTENT_HASH, StaticWorld::default());
    let app = ClientApp::new(driver, terrain(), ModelLibrary::default(), 0);
    assert_eq!(
        app.input().default_mine(),
        EntityId::NONE,
        "reason=uninjected_app_defaults_to_none"
    );
    let app = app.with_local_mine(setup.local_mine);
    assert_eq!(
        app.input().default_mine(),
        setup.local_mine,
        "reason=client_app_forwarded_injection"
    );
}

// ---------------------------------------------------------------------------
// 三、真实内核接线（注入金矿真值常量）
// ---------------------------------------------------------------------------

#[test]
fn injected_assembly_initializes_mine_state() {
    let setup = MeleeSetup::new();
    let mut sim = build_sim(&setup, injected_defs(5, RESERVE, PER_TICK));
    step_to(&mut sim, 0);
    let (remaining, workers) = mine_state(&sim);
    assert!(
        remaining.contains_key(&setup.local_mine),
        "reason=local_mine_reserve_initialized"
    );
    assert!(
        remaining.contains_key(&setup.ai_mine),
        "reason=ai_mine_reserve_initialized"
    );
    assert_eq!(
        workers.get(&setup.local_peasants[0]),
        Some(&setup.local_mine),
        "reason=local_worker_bound"
    );
    assert_eq!(
        workers.get(&setup.ai_peasants[0]),
        Some(&setup.ai_mine),
        "reason=ai_worker_bound"
    );
    assert!(
        *remaining.get(&setup.local_mine).unwrap() < RESERVE,
        "reason=reserve_consumed_by_opening_gather"
    );
}

#[test]
fn injected_ai_script_binds_workers_and_consumes_reserve() {
    let setup = MeleeSetup::new();
    let mut sim = build_with_ai(&setup, injected_defs(5, RESERVE, PER_TICK), 60);
    step_to(&mut sim, 60);
    let (remaining, workers) = mine_state(&sim);
    for &unit in &setup.ai_peasants {
        assert_eq!(
            workers.get(&unit),
            Some(&setup.ai_mine),
            "reason=every_ai_peasant_bound_to_ai_mine unit={}",
            unit.value()
        );
    }
    assert!(
        *remaining.get(&setup.ai_mine).unwrap() < RESERVE,
        "reason=ai_script_gathers_consume_reserve"
    );
}

#[test]
fn single_mine_cap_effective_in_assembly() {
    let setup = MeleeSetup::new();
    let capped = ai_gold_after(&setup, injected_defs(1, RESERVE, PER_TICK));
    let uncapped = ai_gold_after(&setup, injected_defs(5, RESERVE, PER_TICK));
    assert!(
        capped < uncapped,
        "reason=single_mine_cap_limits_ai_assembly capped={capped} uncapped={uncapped}"
    );
    assert!(capped > 0, "reason=capped_still_earns_gold");
}

#[test]
fn neutral_assembly_leaves_mine_state_empty() {
    let setup = MeleeSetup::new();
    let mut sim = build_with_ai(&setup, synthetic_definitions(), 60);
    step_to(&mut sim, 60);
    let (remaining, workers) = mine_state(&sim);
    assert!(
        remaining.is_empty(),
        "reason=neutral_max_workers_zero_falls_back"
    );
    assert!(
        workers.is_empty(),
        "reason=neutral_path_writes_no_mine_state"
    );
}

// ---------------------------------------------------------------------------
// 四、确定性 / 内容身份 / 快照往返
// ---------------------------------------------------------------------------

#[test]
fn double_instance_frame_hashes_identical() {
    let setup = MeleeSetup::new();
    let mut a = build_with_ai(&setup, injected_defs(2, RESERVE, PER_TICK), 60);
    let mut b = build_with_ai(&setup, injected_defs(2, RESERVE, PER_TICK), 60);
    for _ in 0..=60 {
        a.step();
        b.step();
        assert_eq!(
            a.compute_state_hash(),
            b.compute_state_hash(),
            "reason=identical_defs_and_assembly_scripts"
        );
        assert_eq!(a.first_difference(&b), None, "reason=no_state_divergence");
    }
}

#[test]
fn snapshot_roundtrip_preserves_mine_state() {
    let setup = MeleeSetup::new();
    let mut sim = build_with_ai(&setup, injected_defs(2, RESERVE, PER_TICK), 60);
    step_to(&mut sim, 60);
    let content = sim.definitions().content_hash();
    let snapshot = sim.capture_snapshot();
    let restored =
        RtsMatch::restore_snapshot(snapshot, synthetic_world(), content).expect("reason=restore");
    let (r1, w1) = mine_state(&sim);
    let (r2, w2) = mine_state(&restored);
    assert_eq!(r1, r2, "reason=reserve_survives_roundtrip");
    assert_eq!(w1, w2, "reason=worker_binding_survives_roundtrip");
    assert_eq!(
        sim.compute_state_hash(),
        restored.compute_state_hash(),
        "reason=hash_survives_roundtrip"
    );
    assert_eq!(
        sim.first_difference(&restored),
        None,
        "reason=no_divergence"
    );
}

#[test]
fn content_hash_sensitive_to_injected_gold_mine_constants() {
    assert_ne!(
        injected_defs(2, RESERVE, PER_TICK).content_hash(),
        injected_defs(5, RESERVE, PER_TICK).content_hash(),
        "reason=max_workers_enters_defs_hash"
    );
    assert_ne!(
        injected_defs(2, RESERVE, PER_TICK).content_hash(),
        injected_defs(2, RESERVE + 1, PER_TICK).content_hash(),
        "reason=initial_reserve_enters_defs_hash"
    );
}

// ---------------------------------------------------------------------------
// 五、形态①反向验证（装配脚本 mine 正确性）+ 元断言防恒真
// ---------------------------------------------------------------------------

/// 正式装配脚本 `Gather` 合集：开局两条 + 真实 `AiScript` 的采集命令。
fn assembly_gathers(setup: &MeleeSetup) -> Vec<GameplayCommand> {
    let mut commands = setup.gameplay_commands.clone();
    commands.extend(
        AiScript::new(setup, 60)
            .commands
            .into_iter()
            .filter(|c| matches!(c.kind, GameplayCommandKind::Gather { .. })),
    );
    commands
}

/// 形态①不变量：装配脚本非空且每条 `Gather` 都指向本席位真实金矿
/// （`local_mine` / `ai_mine`、非 `EntityId::NONE`）。
fn assembly_targets_real_mines(setup: &MeleeSetup, commands: &[GameplayCommand]) -> bool {
    let gathers = gather_mines(commands);
    !gathers.is_empty()
        && gathers.iter().all(|(_, _, mine)| {
            *mine != EntityId::NONE && (*mine == setup.local_mine || *mine == setup.ai_mine)
        })
}

#[test]
fn reverse_validation_formal_assembly_passes() {
    let setup = MeleeSetup::new();
    assert!(
        assembly_targets_real_mines(&setup, &assembly_gathers(&setup)),
        "reason=formal_assembly_targets_real_mines"
    );
}

#[test]
fn reverse_validation_degenerate_fails_with_meta_assertion() {
    let setup = MeleeSetup::new();
    let formal = assembly_gathers(&setup);
    // 退化态：把装配脚本每条 Gather 的 mine 清零（等价块二十二三处装配点
    // 被改回 EntityId::NONE），喂给同一判据，必失败。
    let degenerate: Vec<GameplayCommand> = formal
        .iter()
        .map(|command| {
            let mut command = *command;
            if let GameplayCommandKind::Gather { mine, .. } = &mut command.kind {
                *mine = EntityId::NONE;
            }
            command
        })
        .collect();
    assert!(
        assembly_targets_real_mines(&setup, &formal),
        "reason=formal_still_passes"
    );
    assert!(
        !assembly_targets_real_mines(&setup, &degenerate),
        "reason=degenerate_must_fail"
    );
    // 元断言：正式态与退化态命令字节可分辨，防「缺陷态必失败」退化成恒真。
    assert_ne!(
        formal, degenerate,
        "reason=degenerate_must_differ_from_formal"
    );
}
