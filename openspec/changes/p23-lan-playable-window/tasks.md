# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）。按「组 1 冻结定义装配入口 → 组 2 开局命令夹具与 AI 席位 → 组 3 跨机可玩窗口与回放 → 组 4 门禁 / 代码门 / 收尾」顺序推进；`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。每批自带 `CODEBUDDY.md §5` 形态①反向验证、门禁与**本地中文提交**；push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. NetSessionDriver 冻结定义装配入口与 CPU 回归

- [ ] 1.1 在 `crates/w3-client/src/net_driver.rs` 新增带冻结定义的装配入口（如 `with_definitions(seed, content_hash, world, defs, session)`），内部改用 `RtsMatch::create_with_definitions`；既有 `NetSessionDriver::new` 签名行为一字不改，`StepDriver` / `FrameProducer` 实现与「唯一推进点 `apply_frame`」契约不变。验证：`cargo check -p w3-client --lib` exit 0。
- [ ] 1.2 新增 `*_tests.rs` 零资产 fixture 回归：同一 `FrozenDefinitions` / `StaticWorld` / seed 装配双 `NetSessionDriver`，断言 `sim.definitions().content_hash()` 相等、`capture_snapshot()` 的 `defs_hash` / `content_hash` 相等、内容身份不一致显式拒绝；A 组 `tests/lockstep.rs` / `tests/rejoin_fallback.rs` 既有产出逐字节不变。验证：`cargo test -p w3-client --lib net_driver` 全绿、零 warning。
- [ ] 1.3 形态①反向验证（`CODEBUDDY.md §5`）：测试内构造缺陷态把一端 defs / seed 换成不同内容，经同一生产装配路径注入同一「同源身份」判据，证明缺陷态必失败、正式态必通过，元断言防恒真。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 1.4 本批门禁与本地中文提交：`cargo fmt --all` / `--check`、`cargo test -p w3-client --lib`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`，本地中文提交（英文 type 前缀）。验证：命令输出全绿、提交描述中文。

## 2. 开局冻结命令夹具经 relay 帧流同步与 run_ai AI 席位

- [ ] 2.1 新增装配层联机开局夹具模块（如 `crates/w3-client/src/melee/lan_setup.rs`）：从 `w3_app::inject_map_with_definitions` 的 `Injection` 取 `spawn_commands`，与 AI 席位 `SetAi{enabled:true}` 组成冻结开局命令夹具，全部经 `ClientSession::submit_input` 上行同一 `CommandBatch`；MUST NOT 本地静默 `submit_command` / `submit_gameplay_command`、MUST NOT 注入 `AiScript` 外部命令、不做双模式。验证：`cargo check -p w3-client --lib` exit 0。
- [ ] 2.2 新增 `*_tests.rs` 回归：双端点经内存 relay 帧流消费冻结开局帧，断言两端 `CommandBatch` 一致、只含开局夹具与真人命令、无 AI 决策命令、`apply_frame` 每帧恰好一次无参 `step()`、两端逐帧 `compute_state_hash()` 相等且 `first_difference()` 为 `None`、`run_ai` 按整数帧对空闲单位发 `Gather` 不写回命令队列。验证：`cargo test -p w3-client --lib lan_` 全绿、零 warning。
- [ ] 2.3 形态①反向验证：缺陷态把开局 `Spawn` / `SetAi` 改为一端本地静默提交、或把 `AiScript` 命令注入联机帧流，经同一装配与推进路径注入同一判据，证明两端命令流不一致 / 双份 AI 命令在缺陷态必失败。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 2.4 本批门禁与本地中文提交：fmt / `cargo test -p w3-client --lib` / 编码 / 源码约定 / 代码规模，本地中文提交。验证：命令输出全绿、提交描述中文。

## 3. 跨机联机可玩窗口与回放

- [ ] 3.1 新增 `crates/w3-client/examples/lan_melee.rs`：参数 `<bind-address> <relay-addr> <player-id> <map-dir> <defs-dir>`，用 `UdpTransport::bind(bind)` + `ClientSession::new` + 组 1 冻结定义装配入口 + `ClientApp::new` 接出真人可玩窗口；复用 `real_map::assemble_from` / `CommandCatalog::from_definitions` 既有表现层装配；`ClosureLayout::derive` 依赖提交 Spawn 后 `read_view()`、联机窗口启动期视图为空 MUST NOT 直接调用，`entity_defs` / 动态模型绑定沿用既有显式回退或首帧后经 `InputState::set_entity_defs` 运行时注入、不预测 `EntityId`、不静默造假关联（design D6 诚实边界）；参数缺失 / 地址无效 / 导出数据无效 MUST 显式报错。验证：`cargo check -p w3-client --example lan_melee` exit 0。
- [ ] 3.2 回放接线：联机一局可经 `w3_app::save_replay` / `load_replay` 保存 / 加载，`Replay` 只含整数命令与 `defs_hash` / `content_hash`、MUST NOT 含导出数据 / 资产；命令由 `ClientSession` / relay 帧流同源取得，不新建第二份命令真值源。验证：`cargo check -p w3-client --example lan_melee` exit 0。
- [ ] 3.3 CPU 回归补「一局闭环」断言：冻结真人命令流推进到摧毁 AI 席位全部建筑，断言 `resolve_victory` 唯一胜者 / 结算帧 / 只结算一次、双实例逐帧哈希与 `capture_snapshot()` 一致、回放逐帧哈希与原局一致；`entity_defs` / 动态模型绑定等表现层只读派生不进权威状态 / 哈希 / 快照。验证：`cargo test -p w3-client --lib lan_` 全绿、零 warning。
- [ ] 3.4 CPU 断言与形态①反向验证：补「参数不足 / `bind`·`relay` 地址解析失败 / 导出目录无效 → 英文结构化日志显式退出、不静默回退合成 demo 或 `127.0.0.1` 硬编码」的零资产 CPU 断言；构造缺陷态把窗口入口回退为回环硬编码 / 静默回退参数 / 不启用 `run_ai` / 本地静默提交开局命令，经同一路径注入同一「跨机可连 + 一局可打完」判据（含命令可达性、参数失败显式性与胜负结算），证明缺陷态（尤其静默回退态）必失败、正式态必通过。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 3.5 本批门禁与本地中文提交：fmt / `cargo test -p w3-client --lib` / `cargo check -p w3-client --example lan_melee` / `cargo test --workspace`（`CARGO_BUILD_JOBS=1`）/ 编码 / 源码约定 / 代码规模，本地中文提交。验证：命令输出全绿；`openspec validate --all` 的 `>500 字 requirement` 类 WARNING 属**存量主 spec**、与本 change delta 无关（`validate p23 --strict` 干净无 warning），如实标注、不冒充无告警。

## 4. 全量门禁、规则文档同步、代码门与收尾

- [ ] 4.1 A 组组合夹具零退化：`cargo test -p w3-client --test interaction --test melee_loop --test melee_loop_stages --test command_hotkeys --test p8_hud_presentation --test fog_of_war_hud --test gold_mine_assembly --test lockstep --test rejoin_fallback` 全绿；`cargo test -p w3-client --lib` 全绿、零 warning。验证：`fixtures_exit=0`。
- [ ] 4.2 确定性 / 全量门禁复核：`cargo fmt --all` / `--check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism` 31 passed、`cargo run -p w3-core --example golden_hash` `0xdefcd1bb1abd39b1`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`、`python tools/verify_all.py --fingerprint p23-lan-playable-window`（与规格门记录一致）、全量 `python tools/verify_all.py` `Verification OK`。验证：命令输出全绿、指纹与规格门记录一致、不触发 §8 规格解锁。
- [ ] 4.3 **规则文档同步核对**（玩法 change 收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节按 §14 第 5 条回答是否需同步 `docs/references/WC3-MELEE-RULES.md`——须明确判据「联机可玩窗口是否构成 S1 / R12 / R11 的**实现态增量**、需按附录三态判定在对应覆盖行末列留痕」，不以「未改条文」一律判无需同步；若判需同步，仅在相关 R 覆盖行末列与 §15 追加「联机可玩窗口实现状态」、MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号、MUST NOT 把「design 引用 `R-x.y`」冒充「规则已实现」；真窗口 8.x 人工清单仍「未执行 / 待人工」、不标通过；D3 口径差按 §14 第 2 条回到人拍板、不静默改规则。验证：小节非空且结论真实、`git diff -- docs/references/WC3-MELEE-RULES.md` 与结论一致。
- [ ] 4.4 `critic` 代码门（全清单）复核：确定性契约、状态所有权、架构设计原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项、整体调用路径（开局命令 / 回放 / `entity_defs` 全部消费者）。验证：`critic` 报告 `blocker = 0`；勾选 1.x–4.x、追加 `decision-memo.md` 实施证据后做本地中文提交（描述中文、英文 type 前缀）。
- [ ] 4.5 完成判据与本地中文提交：`openspec validate p23-lan-playable-window --strict` 通过、`git status --short`（确认无 `local_data/` / MPQ 派生资产被跟踪）、`python tools/verify_all.py` `Verification OK`、`git log -1 --oneline` 描述为中文。验证：全绿且工作区干净；`openspec archive p23-lan-playable-window -y` 由人在 CI 通过后执行并复核主 spec `lan-playable-window` 已新建、4 个 modified capability 各并列追加 1 条 Requirement。
- [ ] 4.6 交付人工联机对战测试命令与观察项：在 `decision-memo.md` 实施证据或 `tasks.md` Workflow follow-up 给出仓库内**真实可执行**的 `w3-relay` + 两窗口启动命令（含 `<bind-address>` / `<relay-addr>` / `<player-id>` / `<map-dir>` / `<defs-dir>` 全部参数）、逐帧 hash / 胜负 / 回放观察项与人工清单；真窗口 / 跨机 LAN / 打完一局 1v1 Melee 一律「未执行 / 待人工」、不标通过；D3 口径差仍待裁决、不因本 change 批准被裁定。验证：命令与 `examples/lan_melee.rs` 实际参数一致、清单未标通过。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/verify_all.py`）、真窗口人工观察 / 跨机 LAN / 打完一局 1v1 Melee 验收归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive p23-lan-playable-window -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 spec 与 4 个 modified capability 已追加。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 真窗口人工清单未执行一律如实标注「未执行 / 待人工」，不以 CPU 回归或离屏截图冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）；不把联机窗口 CPU 回归冒充 S1 验收达成、不声称跨平台确定性达成。
