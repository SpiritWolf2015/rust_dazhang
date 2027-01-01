//! War3 风格总入口：主菜单 → 局域网大厅 → 新建 / 加入 → 房间 → 对局。
//!
//! 用法：`cargo run -p w3-client --example war3_lan`
//! 房主需先启动显式 Melee Relay：
//! `cargo run -p w3-relay -- 0.0.0.0:9000 2 --melee --startup-deadline 900`
//! 房间发现走独立 UDP 广播端口，不进 lockstep 帧流；导出数据目录、
//! Relay / 绑定地址、选族 / 颜色 / 队伍 / 血量百分比与地图选项都在菜单里
//! 设置，不硬编码本机路径（ADR 0001 / ADR 0004）。

use w3_client::melee::lan_launch::run_match;
use w3_client::menu::run_menu;

fn main() {
    w3_net::init_logging();
    let config = run_menu().unwrap_or_else(|error| {
        log::error!(target: "w3_client", "menu failed: error={}", error);
        panic!("war3_lan: reason=menu_failed error={error}");
    });
    if let Some(config) = config {
        log::info!(
            target: "w3_client",
            "menu launch: player={} label={} relay={} race={:?} revealed={} referee={} ai_difficulty={:?} computer_difficulties={:?}",
            config.player_name,
            config.label,
            config.relay,
            config.local_race,
            config.revealed_map,
            config.referee,
            config.ai_difficulty,
            config.computer_difficulties,
        );
        run_match(&config);
    }
}
