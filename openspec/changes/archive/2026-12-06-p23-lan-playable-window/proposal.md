# Proposal

## Why

1.0 的唯一对局形态是局域网联机对战（S1，含真人 VS AI 敌人玩家，R12.1 / R12.7），但 `crates/w3-client/src/net_driver.rs` 的 `NetSessionDriver`（已实现 `StepDriver` / `FrameProducer`）只被集成测试消费，`ClientApp::new` 的生产调用点只有本地开发夹具 `examples/melee.rs` 与合成窗口 `examples/playable.rs`；`crates/w3-net/examples/lockstep_client.rs` 虽是「人工联机验收客户端」，却把 socket 硬编码 `UdpTransport::bind("127.0.0.1:0")`，只能本机三终端 loopback 演示。结果是「人工联机对战测试」无真人可玩窗口可执行、1.0 验收线「打完一局 1v1 Melee」不可达（S1 / R11.1 / R11.4 / R12.4）。用户 2026-12-05 会话在指出该缺口后明确要求「继续新建change朝1.0版本继续迭代开发」，本 change 承接该缺口（P6 之后的 1.0 竖切，关联 ADR 0002 / 0003 / 0004 / 0005）。

## What Changes

- 新增局域网联机可玩窗口 `examples/lan_melee.rs`：参数化 `<bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`，构造 `UdpTransport` + `ClientSession` + `NetSessionDriver` 并接进 `ClientApp`，使两端真人可在真实导出地图 / 地形 / HUD 上联机对战；UDP 绑定地址由命令行提供，支持跨机 LAN。
- `NetSessionDriver` 新增带冻结定义的装配入口：联机对局用 `RtsMatch::create_with_definitions` 注入本机导出 FNV `FrozenDefinitions` 与经 `combine_content_hash` 组合的 `content_hash`，两端 seed / world / defs 同源；不改既有 `new` 签名行为（A 组 `tests/lockstep.rs` / `tests/rejoin_fallback.rs` 零退化）。
- 开局冻结命令夹具经 relay 帧流同步：`injection.spawn_commands` 与 AI 席位 `SetAi{enabled:true}` 由装配层经 `ClientSession::submit_input` 上行同一 `CommandBatch`，各端由 `w3_net::apply_frame` 唯一推进点执行，MUST NOT 本地静默 `submit_command` / `submit_gameplay_command`（R12.2 / R12.7 / ADR 0005 §4）。
- 联机 AI 席位沿用主 spec 已拍板契约：`w3-core` 既有 `run_ai` 各端确定性重算为唯一决策源，`AiScript` 外部命令脚本只留在本地夹具 `melee.rs`，不做双模式、不注入联机帧流（`ai-player-lockstep/spec.md`）。
- 回放：联机一局可经 `w3_app::save_replay` / `load_replay` 保存 / 加载，`Replay` 只含整数命令与 `defs_hash` / `content_hash`，MUST NOT 含导出数据 / 资产（S2 / R12.4）。
- CPU 回归：双 `NetSessionDriver` 经内存 relay 帧流逐帧哈希一致、`first_difference() == None`、胜负结算唯一、回放逐帧一致，并含 `CODEBUDDY.md §5` 形态①改坏验红。
- **BREAKING**：无。既有 `ClientApp::new` / `FixedStepClient` / `MeleeDriver` / `NetSessionDriver::new` 签名与行为不变；`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动，三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。

## Capabilities

### New Capabilities

- `lan-playable-window`: 局域网联机可玩窗口的装配、跨机 UDP 入口、开局冻结命令夹具、联机对局定义同源、回放与 CPU / 人工验收边界。

### Modified Capabilities

- `playable-client`: 补 1 条「联机 `NetSessionDriver` 复用同一 `ClientApp` 呈现管线且唯一推进点仍是 `apply_frame`」的 Requirement。
- `ai-player-lockstep`: 补 1 条「联机可玩窗口的 AI 席位经 `run_ai` 且不注入 `AiScript`」的 Requirement。
- `fnv-melee-assembly`: 补 1 条「联机对局按真实导出 FNV 冻结定义装配且两端同源」的 Requirement。
- `playable-window-entry`: 补 1 条「联机窗口入口参数化且跨机可连」的 Requirement。

## Impact

- 代码：`crates/w3-client/src/net_driver.rs`（新增装配入口）、`crates/w3-client/examples/lan_melee.rs`（新增）、`crates/w3-client/src/melee/`（新增联机装配层夹具与 `*_tests.rs`）；`openspec/changes/p23-lan-playable-window/**` 文档。
- 依赖：零新增依赖；`w3-client` 已有 `w3-net` / `w3-render` / `w3-content` / `w3-app` 向下依赖，不引入环。
- 确定性：ADR 0002 契约不变（30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 17）；新增权威状态字段为零；relay 的 `sleep(33ms)` 墙钟只决定广播节拍、不进客户端权威状态。
- 资产 / 法律：ADR 0001 零资产入库，真实导出数据留玩家本机、由 gitignored `config.toml` / 命令行路径提供；参考项目只读不复制代码（ADR 0001 / `UPSTREAM.md`）。
- 人工边界：真窗口 / 打完一局 1v1 Melee / 跨机 LAN 实机验收归人工，CPU 回归不冒充；push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。
