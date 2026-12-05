# Spec Delta

## ADDED Requirements

### Requirement: 联机窗口入口参数化且跨机 LAN 可连

系统 SHALL 新增 `examples/lan_melee.rs` 作为局域网联机真人可玩窗口入口，`UdpTransport::bind` 地址与 relay 地址 MUST 由命令行参数提供，使两端可绑定各自本机 LAN 地址经 `cargo run -p w3-relay -- <bind-address> <player-count>` 跨机连入；MUST NOT 把客户端 socket 硬编码为 `127.0.0.1:0`（S1 / R12.1 / ADR 0005）。

#### Scenario: 跨机 LAN 两端连入（R12.1）

- **WHEN** relay 绑定可达地址、两端以各自 `<bind-address>` 与同一 `<relay-addr>`、不同 `<player-id>` 启动
- **THEN** `Hello → Welcome` 成功、lobby 收齐后权威帧广播到两端、两端逐帧哈希一致；`crates/w3-net/examples/lockstep_client.rs` 的回环硬编码不被复用

#### Scenario: 人工测试命令真实可执行（§14 第 5 条）

- **WHEN** 收尾给出人工联机对战测试命令
- **THEN** 命令指向本 change 新增的窗口与既有 relay bin，参数齐全、无「当前不支持 / 待补入口」的占位；真窗口 / 跨机实机 / 打完一局人工清单仍「未执行 / 待人工」、不标通过
