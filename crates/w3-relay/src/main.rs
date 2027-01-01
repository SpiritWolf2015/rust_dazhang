//! w3-relay 可执行入口：自建 lobby / 认证时钟服务。
//!
//! 普通用法：`cargo run -p w3-relay -- <bind-address> <player-count>`
//! 例：`cargo run -p w3-relay -- 127.0.0.1:9000 2`
//! 显式 Melee：`cargo run -p w3-relay -- <bind-address> <player-count> --melee`
//! 期限可配置：`cargo run -p w3-relay -- <bind-address> <player-count> --melee --startup-deadline <ticks>`
//! `<player-count>` 在 Melee 下是**真人数**，只接受 0（裁判观战 + 双 AI）、
//! 1（`1=真人, 2=AI`）或 2（`1=真人, 2=真人`）；非法值 / 非 Melee /
//! 错模式明确英文失败。
//! `--startup-deadline` 只作启动会话的失败上界，不进权威状态、不驱动
//! 30 Hz 累加器、不按墙钟补帧或空补（ADR 0002 / D4）。

use std::env;
use std::time::Duration;

use w3_net::melee::{DEFAULT_STARTUP_DEADLINE_TICKS, MeleeConfig};
use w3_net::{UdpTransport, init_logging};
use w3_relay::{MeleeRelay, Relay};

/// 启动模式；普通 Relay 的既有参数语义不变。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RelayMode {
    Ordinary {
        player_count: u8,
    },
    Melee {
        human_count: u8,
        startup_deadline: u64,
    },
}

/// 严格解析 CLI；失败原因一律英文结构化 `key=value`。
fn parse_cli(args: &[String]) -> Result<(&str, RelayMode), String> {
    let address = args.first().map_or("127.0.0.1:9000", String::as_str);
    let count = args.get(1).map_or("2", String::as_str);
    let flags = args.get(2..).unwrap_or_default();
    let mut melee = false;
    let mut deadline = None;
    let mut index = 0usize;
    while index < flags.len() {
        let flag = flags[index].as_str();
        match flag {
            "--melee" => {
                melee = true;
                index += 1;
            }
            "--startup-deadline" => {
                if deadline.is_some() {
                    return Err("duplicate startup deadline: flag=--startup-deadline".into());
                }
                let value = flags.get(index + 1).ok_or_else(|| {
                    "missing startup deadline value: flag=--startup-deadline expected=positive_u64"
                        .to_string()
                })?;
                let ticks = value.parse::<u64>().map_err(|_| {
                    format!("invalid startup deadline: value={value} expected=positive_u64")
                })?;
                if ticks == 0 {
                    return Err(format!(
                        "invalid startup deadline: value={ticks} expected=positive_u64"
                    ));
                }
                deadline = Some(ticks);
                index += 2;
            }
            _ => return Err(format!("unexpected argument: value={flag}")),
        }
    }
    if !melee {
        // 普通 Relay 保持既有宽松解析，不切换路径、不改默认人数。
        if deadline.is_some() {
            return Err("startup deadline requires melee mode: flag=--startup-deadline".into());
        }
        let player_count = count.parse::<u8>().unwrap_or(2);
        return Ok((address, RelayMode::Ordinary { player_count }));
    }
    let human_count = count
        .parse::<u8>()
        .map_err(|_| format!("invalid melee player count: value={count} expected=0|1|2"))?;
    // 值域由 `MeleeConfig::new` 单一权威派生；0 真人形态委托 `new(0)`，
    // 越界 / 非数字一律显式失败，不静默回落默认人数。
    MeleeConfig::new(human_count).map_err(|error| {
        format!("invalid melee player count: value={human_count} expected=0|1|2 error={error}")
    })?;
    Ok((
        address,
        RelayMode::Melee {
            human_count,
            startup_deadline: deadline.unwrap_or(DEFAULT_STARTUP_DEADLINE_TICKS),
        },
    ))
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
        RelayMode::Melee {
            human_count,
            startup_deadline,
        } => {
            let mut relay = MeleeRelay::with_deadline(transport, human_count, 2, startup_deadline)?;
            log::info!(target: "w3_relay", "listening: address={} human_players={} mode=melee startup_deadline_ticks={}", address, human_count, startup_deadline);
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
    fn melee_accepts_zero_one_or_two_humans() {
        let zero = MeleeConfig::new(0).unwrap();
        assert_eq!(zero.human_count, 0);
        assert_eq!(zero.seats, vec![1, 2]);
        assert_eq!(zero.roles, vec![w3_net::melee::SeatRole::Ai; 2]);
        assert_eq!(zero.ai_targets(), vec![1, 2]);
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "0", "--melee"])).unwrap(),
            (
                "127.0.0.1:9000",
                RelayMode::Melee {
                    human_count: 0,
                    startup_deadline: DEFAULT_STARTUP_DEADLINE_TICKS
                }
            )
        );
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "1", "--melee"])).unwrap(),
            (
                "127.0.0.1:9000",
                RelayMode::Melee {
                    human_count: 1,
                    startup_deadline: DEFAULT_STARTUP_DEADLINE_TICKS
                }
            )
        );
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "2", "--melee"])).unwrap(),
            (
                "127.0.0.1:9000",
                RelayMode::Melee {
                    human_count: 2,
                    startup_deadline: DEFAULT_STARTUP_DEADLINE_TICKS
                }
            )
        );
        assert_eq!(DEFAULT_STARTUP_DEADLINE_TICKS, 90);
    }

    #[test]
    fn melee_rejects_illegal_counts_and_wrong_modes() {
        for value in ["3", "255", "abc", "1.5", "", "-1"] {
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

    #[test]
    fn startup_deadline_is_configurable_with_short_and_long_values() {
        for (value, expected) in [("3", 3u64), ("900", 900u64), ("1", 1u64)] {
            assert_eq!(
                parse_cli(&args(&[
                    "127.0.0.1:9000",
                    "2",
                    "--melee",
                    "--startup-deadline",
                    value
                ]))
                .unwrap(),
                (
                    "127.0.0.1:9000",
                    RelayMode::Melee {
                        human_count: 2,
                        startup_deadline: expected
                    }
                )
            );
        }
        // 参数次序无关，只按标志名严格解析。
        assert_eq!(
            parse_cli(&args(&[
                "127.0.0.1:9000",
                "1",
                "--startup-deadline",
                "600",
                "--melee"
            ]))
            .unwrap()
            .1,
            RelayMode::Melee {
                human_count: 1,
                startup_deadline: 600
            }
        );
    }

    /// CLI 解析出的期限长短两档只交给 `with_deadline` / `tick()` 累计认证
    /// 时钟；短档到期以英文结构化原因失败，长档不失败，两者都不补帧。
    #[test]
    fn cli_deadline_drives_authenticated_startup_clock_only() {
        use w3_net::packet::PacketKind;
        use w3_net::transport::{LoopbackBus, LoopbackTransport};

        for (value, expected, should_fail) in [("3", 3u64, true), ("900", 900u64, false)] {
            let (_, mode) = parse_cli(&args(&[
                "127.0.0.1:9000",
                "2",
                "--melee",
                "--startup-deadline",
                value,
            ]))
            .unwrap();
            let RelayMode::Melee {
                human_count,
                startup_deadline,
            } = mode
            else {
                panic!("expected melee mode");
            };
            assert_eq!(startup_deadline, expected);
            let bus = LoopbackBus::shared();
            let mut relay = MeleeRelay::with_deadline(
                LoopbackTransport::new(0, &bus),
                human_count,
                2,
                startup_deadline,
            )
            .unwrap();
            // 只累计认证时钟 tick，读墙钟 / 驱动 30 Hz 累加器均不发生。
            for _ in 0..3 {
                let result = relay.tick();
                if matches!(relay.phase(), w3_relay::MeleePhase::Failed { .. }) {
                    assert!(should_fail, "value={value}");
                    assert!(result.is_err(), "timed out tick must report failure");
                    break;
                }
                result.unwrap();
            }
            if should_fail {
                assert!(matches!(relay.phase(), w3_relay::MeleePhase::Failed { .. }));
                let error = relay.poll().unwrap_err().to_string();
                assert!(error.contains("startup deadline reached"), "{error}");
                assert!(
                    error.contains("ticks=3") && error.contains("deadline=3"),
                    "{error}"
                );
            } else {
                assert_eq!(relay.phase(), &w3_relay::MeleePhase::Starting);
            }
            assert_eq!(relay.log().len(), 0, "no empty frame padding");
            assert_eq!(relay.current_frame(), 0);
            assert_eq!(PacketKind::Ready.tag(), 10, "wire format unchanged");
            // 无 Hello 时端点保持未登记，失败不来自墙钟超时降级。
            assert!(relay.lobby().players().is_empty());
        }
    }

    #[test]
    fn illegal_startup_deadline_fails_in_english() {
        for value in ["0", "-1", "1.5", "abc", "", "18446744073709551616"] {
            let error = parse_cli(&args(&[
                "127.0.0.1:9000",
                "2",
                "--melee",
                "--startup-deadline",
                value,
            ]))
            .unwrap_err();
            assert!(error.contains("invalid startup deadline"), "{error}");
            assert!(error.contains("expected=positive_u64"), "{error}");
        }
        assert!(
            parse_cli(&args(&[
                "127.0.0.1:9000",
                "2",
                "--melee",
                "--startup-deadline"
            ]))
            .unwrap_err()
            .contains("missing startup deadline value")
        );
        assert!(
            parse_cli(&args(&[
                "127.0.0.1:9000",
                "2",
                "--melee",
                "--startup-deadline",
                "3",
                "--startup-deadline",
                "4"
            ]))
            .unwrap_err()
            .contains("duplicate startup deadline")
        );
        assert!(
            parse_cli(&args(&["127.0.0.1:9000", "2", "--startup-deadline", "600"]))
                .unwrap_err()
                .contains("startup deadline requires melee mode")
        );
        // 普通 Relay 宽松解析不退化：人数非法仍回落默认值。
        assert_eq!(
            parse_cli(&args(&["127.0.0.1:9000", "abc"])).unwrap(),
            ("127.0.0.1:9000", RelayMode::Ordinary { player_count: 2 })
        );
    }
}
