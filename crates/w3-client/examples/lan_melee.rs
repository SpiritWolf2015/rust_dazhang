//! 局域网 Melee 联机 CLI 入口（保留 p26 验收命令形态）。
//!
//! 用法：`cargo run -p w3-client --example lan_melee -- <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`
//! Relay：`cargo run -p w3-relay -- 0.0.0.0:9000 2 --melee`
//! 菜单总入口见 `war3_lan`；两者共用 `melee::lan_launch::run_match`。

use w3_client::melee::Race;
use w3_client::melee::lan_launch::run_match;
use w3_client::menu::{
    DEFAULT_PLAYER_NAME, Handicap, LaunchConfig, MapIdentity, PlayerColor, RoomSlot,
};

fn main() {
    w3_net::init_logging();
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 6 {
        eprintln!("usage: lan_melee <bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>");
        std::process::exit(2);
    }
    let label: u8 = args[3].parse().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "player id parse failed: error={}", error);
        panic!("lan_melee: reason=player_id_invalid error={error}");
    });
    let config = LaunchConfig {
        bind: args[1].clone(),
        relay: args[2].clone(),
        label,
        map_dir: args[4].clone(),
        defs_dir: args[5].clone(),
        player_name: DEFAULT_PLAYER_NAME.into(),
        local_race: Race::Human,
        color: PlayerColor::Red,
        team: 1,
        handicap: Handicap::Full,
        revealed_map: false,
        // CLI 开发夹具无房主会话票据：保持默认人族双席，不走按族派生。
        slots: vec![RoomSlot::for_index(0), RoomSlot::for_index(1)],
        session_id: 0,
        room_slot: label.saturating_sub(1),
        // CLI 夹具无房主权威摘要：装配前同源校验豁免。
        expected_identity: MapIdentity::default(),
    };
    run_match(&config);
}
