//! 局域网 Melee 联机 CLI 入口（保留 p26 验收命令形态）。
//!
//! 用法：`cargo run -p w3-client --example lan_melee -- <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir> [ai-difficulty]`
//! 可选难度也可由环境变量 `W3_AI_DIFFICULTY` 提供，取值 `newbie` / `normal` / `insane`
//! （大小写不敏感）；命令行第 6 参数优先，两者皆缺省时不注入、行为与既有中性回落一致。
//! 裁判观战 + 双电脑形态由环境变量给出：`W3_REFEREE=1`（裁判位只读观战）、
//! `W3_COMPUTER_DIFFICULTY=insane`（两电脑槽难度，newbie|normal|insane）、
//! `W3_COMPUTER_RACE=random`（两电脑槽选族，random|human|orc|undead|nightelf）。
//! 非法值以英文 `key=value` 显式失败，不静默回落；难度 / 选族都是跨端同源显式
//! 启动参数，不放 gitignored 本机配置，避免两端内容身份分叉（ADR 0001 / ADR 0004）。
//! Relay：`cargo run -p w3-relay -- 0.0.0.0:9000 0 --melee`
//! 菜单总入口见 `war3_lan`；两者共用 `melee::lan_launch::run_match`。

use w3_client::melee::Race;
use w3_client::melee::lan_launch::{
    AI_DIFFICULTY_ENV, COMPUTER_DIFFICULTY_ENV, COMPUTER_RACE_ENV, REFEREE_ENV, SEED,
    parse_computer_race, parse_launch_difficulty, parse_referee_flag, run_match,
};
use w3_client::menu::{
    DEFAULT_PLAYER_NAME, Handicap, LaunchConfig, MapIdentity, PlayerColor, RoomSlot, SlotKind,
};
use w3_core::AiDifficulty;

/// 解析可选命令行参数 / 环境变量中的三档 AI 难度；命令行优先，缺省不注入。
fn launch_difficulty(args: &[String]) -> Option<AiDifficulty> {
    let explicit = args
        .get(6)
        .cloned()
        .or_else(|| std::env::var(AI_DIFFICULTY_ENV).ok());
    parse_launch_difficulty(explicit.as_deref()).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "ai difficulty parse failed: error={}", error);
        panic!("lan_melee: {error}");
    })
}

/// 读取一个可选环境变量；未设置返回 `None`，空值保留以便解析层显式拒绝。
fn env_value(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn main() {
    w3_net::init_logging();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!(
            "usage: lan_melee <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir> [ai-difficulty]"
        );
        std::process::exit(2);
    }
    if args.len() > 7 {
        log::error!(target: "w3_client", "too many arguments: count={}", args.len() - 1);
        panic!(
            "lan_melee: reason=too_many_arguments count={} expected=5|6",
            args.len() - 1
        );
    }
    let label: u8 = args[3].parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "player id parse failed: error={}", error);
        panic!("lan_melee: reason=player_id_invalid error={error}");
    });
    let referee = parse_referee_flag(env_value(REFEREE_ENV).as_deref()).unwrap_or_else(|error| {
        log::error!(target: "w3_client", "referee flag parse failed: error={}", error);
        panic!("lan_melee: {error}");
    });
    let computer_race = parse_computer_race(env_value(COMPUTER_RACE_ENV).as_deref())
        .unwrap_or_else(|error| {
            log::error!(target: "w3_client", "computer race parse failed: error={}", error);
            panic!("lan_melee: {error}");
        });
    let computer_difficulty = parse_launch_difficulty(
        env_value(COMPUTER_DIFFICULTY_ENV).as_deref(),
    )
    .unwrap_or_else(|error| {
        log::error!(target: "w3_client", "computer difficulty parse failed: error={}", error);
        panic!("lan_melee: {error}");
    });
    let mut difficulty = launch_difficulty(&args);
    if difficulty.is_none() {
        difficulty = computer_difficulty;
    }
    let race = computer_race.unwrap_or(Race::Human);
    let mut slots = vec![RoomSlot::for_index(0), RoomSlot::for_index(1)];
    if referee {
        for slot in &mut slots {
            slot.race = race;
            slot.difficulty = computer_difficulty;
            // 电脑槽 MUST 带难度：未注入难度时不伪造 Computer 类型。
            slot.kind = if computer_difficulty.is_some() {
                SlotKind::Computer
            } else {
                SlotKind::Open
            };
        }
    }
    let config = LaunchConfig {
        bind: args[1].clone(),
        relay: args[2].clone(),
        label,
        map_dir: args[4].clone(),
        defs_dir: args[5].clone(),
        player_name: DEFAULT_PLAYER_NAME.into(),
        local_race: race,
        color: PlayerColor::Red,
        team: 1,
        handicap: Handicap::Full,
        revealed_map: false,
        // 裁判观战夹具用权威槽位表承载随机种族 / 三档电脑难度；
        // 非观战 CLI 夹具无房主会话票据，保持默认人族双席不变。
        slots,
        session_id: 0,
        room_slot: label.saturating_sub(1),
        // CLI 夹具无房主权威摘要：装配前同源校验豁免。
        expected_identity: MapIdentity::default(),
        // 显式启动参数（命令行 / 环境变量）折进只读装配配置；缺省为 None。
        ai_difficulty: difficulty,
        computer_difficulties: if referee {
            [computer_difficulty; 2]
        } else {
            [None, None]
        },
        referee,
        seed: SEED,
    };
    run_match(&config);
}
