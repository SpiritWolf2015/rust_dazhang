//! w3-relay 可执行入口：自建 lobby / 认证时钟服务。
//!
//! 普通用法：`cargo run -p w3-relay -- <bind-address> <player-count>`
//! 例：`cargo run -p w3-relay -- 127.0.0.1:9000 2`
//! 显式 Melee：`cargo run -p w3-relay -- <bind-address> <player-count> --melee`
//! `<player-count>` 在 Melee 下是**真人数**，只接受 1（`1=真人, 2=AI`）
//! 或 2（`1=真人, 2=真人`）；非法值 / 非 Melee / 错模式明确英文失败。

use std::env;
use std::time::Duration;

use w3_net::{UdpTransport, init_logging};
use w3_relay::{MeleeRelay, Relay};

/// 启动模式；普通 Relay 的既有参数语义不变。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RelayMode {
    Ordinary { player_count: u8 },
    Melee { human_count: u8 },
}

/// 严格解析 CLI；失败原因一律英文结构化 `key=value`。
fn parse_cli(args: &[String]) -> Result<(&str, RelayMode), String> {
    let address = args.first().map_or("127.0.0.1:9000", String::as_str);
    let count = args.get(1).map_or("2", String::as_str);
    let flags = &args[2..];
    let melee = flags.iter().any(|flag| flag == "--melee");
    for flag in flags {
        if flag != "--melee" {
            return Err(format!("unexpected argument: value={flag}"));
        }
    }
    if !melee {
        // 普通 Relay 保持既有宽松解析，不切换路径、不改默认人数。
        let player_count = count.parse::<u8>().unwrap_or(2);
        return Ok((address, RelayMode::Ordinary { player_count }));
    }
    let human_count = count
        .parse::<u8>()
        .map_err(|_| format!("invalid melee player count: value={count} expected=1|2"))?;
    if human_count != 1 && human_count != 2 {
        return Err(format!(
            "invalid melee player count: value={human_count} expected=1|2"
        ));
    }
    Ok((address, RelayMode::Melee { human_count }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_logging();
    let args: Vec<String> = env::args().skip(1).collect();
    let (address, mode) = parse_cli(&args)?;
    let transport = UdpTransport::bind(address)?;
    // relay 是帧时钟权威：这里的墙钟只决定帧包广播节拍，不进入客户端
    // 的确定性模拟状态（客户端只按收到的帧包推进，见 ADR 0002）。
    match mode {
        RelayMode::Ordinary { player_count } => {
            let mut relay = Relay::new(transport, player_count, 2);
            log::info!(target: "w3_relay", "listening: address={} players={} mode=ordinary", address, player_count);
            loop {
                relay.poll()?;
                relay.tick()?;
                std::thread::sleep(Duration::from_millis(33));
            }
        }
        RelayMode::Melee { human_count } => {
            let mut relay = MeleeRelay::new(transport, human_count, 2)?;
            log::info!(target: "w3_relay", "listening: address={} human_players={} mode=melee", address, human_count);
            loop {
                relay.poll()?;
                relay.tick()?;
                std::thread::sleep(Duration::from_millis(33));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn melee_accepts_one_or_two_humans() {
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "1", "--melee"])).unwrap(),
            ("127.0.0.1:9000", RelayMode::Melee { human_count: 1 })
        );
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "2", "--melee"])).unwrap(),
            ("127.0.0.1:9000", RelayMode::Melee { human_count: 2 })
        );
    }

    #[test]
    fn melee_rejects_illegal_counts_and_wrong_modes() {
        for value in ["0", "3", "255", "abc", "1.5", ""] {
            let error = parse_cli(&args(&["127.0.0.1:9000", value, "--melee"])).unwrap_err();
            assert!(error.contains("invalid melee player count"), "{error}");
        }
        assert!(
            parse_cli(&args(&["127.0.0.1:9000", "2", "--other"]))
                .unwrap_err()
                .contains("unexpected argument")
        );
        // 不带 --melee 是普通 Relay，不切换到 Melee 路径。
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "2"])).unwrap(),
            ("127.0.0.1:9000", RelayMode::Ordinary { player_count: 2 })
        );
    }
}
