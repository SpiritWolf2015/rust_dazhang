# Design

## Context

`p22-melee-playable-closure`（本地中文提交 `8d67957`，规格门 `status: approved`、指纹 `17550d0c…`）把 `ClosureLayout` / `MeleeDriver::from_real_match` / `AiScript::from_definitions` / `entity_defs` 接进**唯一** Melee 可玩入口 `examples/melee.rs`，但明确只做本地开发夹具窗口、不碰联机（C9 / D5）。本 change 承接其后的 1.0 竖切：把 `crates/w3-client/src/net_driver.rs` 的 `NetSessionDriver` 接进 `ClientApp`，让 1.0 唯一对局形态 S1 局域网联机对战（含真人 VS AI 敌人玩家，R12.1 / R12.7）真正有真人可玩窗口可执行。

约束：`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动（C10）；`w3_net::apply_frame` 是联机唯一模拟推进点（`net_driver.rs:155-196`）；线格式只传输入命令、`PROTOCOL_VERSION = 17`（`packet.rs:85` / ADR 0005）；`w3_app::inject_map_with_definitions` 产出 `StaticWorld` / `FrozenDefinitions` / `injection.content_hash`（`inject.rs:1304-1313`）；`w3_app::save_replay` / `load_replay` 已有（`replay.rs:180,186`）。relay 的 `sleep(33ms)` 墙钟只决定帧包广播节拍、不进客户端权威状态（`w3-relay/src/main.rs:22-30`），`cross-platform-determinism/spec.md:53-55` 明确否决用联机日志绝对 hash 充当跨平台基线。

## Goals / Non-Goals

**Goals:**
- 交付 `examples/lan_melee.rs`：参数化 UDP 绑定、真实导出 FNV 冻结定义、真实地形 / HUD、`NetSessionDriver` 接进 `ClientApp`，两端真人可经 `w3-relay` 跨机 LAN 联机对战（S1 / R12.1）。
- 开局冻结命令夹具（真实摆放 `Spawn` + `SetAi{enabled:true}`）经 `submit_input` 上行同一 `CommandBatch`、各端 `apply_frame` 唯一推进；AI 席位由 `run_ai` 各端确定性重算（R12.7 / R12.2）。
- 联机一局可保存 / 加载回放（S2 / R12.4），CPU 回归证明两端逐帧哈希一致、胜负唯一结算、回放一致，含 `CODEBUDDY.md §5` 形态①改坏验红。
- `w3-core` 零改动、三版本号 17 / golden hash `0xdefcd1bb1abd39b1` 不变、A 组夹具零退化。

**Non-Goals:**
- 不碰 `w3-core` / `w3-app` / `w3-net` / `w3-relay` 实现、不改 `w3net.proto` / proto tag / 帧头、不 bump `PROTOCOL_VERSION`、不重取 golden hash。
- 不把 `AiScript` 外部命令经 relay 注入联机帧流、不做双模式（`ai-player-lockstep/spec.md:17-20` 已否决）；不裁决 §0.3 T5 / R12.7 口径差（C9 / §14 第 2 条）。
- 不改既有 `ClientApp::new` / `NetSessionDriver::new` / `FixedStepClient` / `MeleeDriver` 签名与行为；不重排键位、不新增权威状态 / 命令面 / proto tag。
- 不做 S3–S6 四族 / 道具 / 野怪 / 中立建筑扩范围，不做地图编辑器 / RPG 自定义地图 / 剧情战役（N1–N6）。
- 不宣称「打完一局 1v1 Melee」已人工验收；真窗口 / 跨机 LAN 实机观察归人工、不标通过；不声称跨平台确定性达成（ADR 0002 待验证项不变）。

## Decisions

### D1 联机可玩窗口接 NetSessionDriver 进 ClientApp（关联 ADR 0002 §2-3/§5、R12.1 / R12.2）

`ClientApp<P: StepDriver + 'static>` 泛型已允许任一 `StepDriver` 复用同一 `Scene` / `GpuContext` / `Camera` / `FrameProducer`（`app.rs:157-168,258-260`）。新增 `examples/lan_melee.rs` 构造 `UdpTransport::bind(<bind-address>)` + `ClientSession::new(transport, Endpoint::Udp(relay), player_id, 0)` + `NetSessionDriver` 冻结定义装配入口（D2），传给 `ClientApp::new`；表现层装配复用 `real_map::assemble_from` / `CommandCatalog::from_definitions` / 既有 builder 链，不新写第二套呈现代码。纯装配层接线，`w3-core` 零 diff、不新增权威状态 / 命令面 / proto tag、不进哈希 / 快照 / `first_difference()`。对跨平台确定性：无新增浮点 / 权威状态路径，不扩大也不缩小 ADR 0002 已验证范围（Windows + Debian 12 x86_64）。

- **备选 1（被否）**：为联机另写一套窗口 / 渲染入口。否决：违反 SRP / 复用原则、与 `StepDriver` 接缝设计意图相悖（`app.rs:5,157`）。
- **备选 2（被否）**：联机窗口仍用 `FixedStepClient` 本地代跑、只把网络当观战。否决：两端命令流不一致导致 desync（ADR 0005 §4），且不满足 S1。
- **备选 3（被否）**：直接改 `ClientApp::new` 签名接收 session。否决：A 组 `tests/**` 与 `examples/melee.rs` 夹具零退化红线。

### D2 NetSessionDriver 新增冻结定义装配入口（关联 ADR 0004 冻结输入 / ADR 0002 §6-8、R12.4 / R13.1）

新增 `with_definitions(seed, content_hash, world, defs, session)`（名称以实现为准），内部改 `RtsMatch::create_with_definitions(config, world, defs)`，其余字段与 `new` 一致；`new` 保持 `create_with_world` 逐字节不变（`tests/lockstep.rs` / `tests/rejoin_fallback.rs` 基线保护）。`world` / `defs` / `content_hash` 取自 `w3_app::inject_map_with_definitions(&map, &defs)` 的 `Injection`，seed 两端由同一 CLI 常量或参数固定；`defs_hash` / `content_hash` 进快照头部校验（ADR 0002 §6-8），内容身份不一致显式拒绝、不静默继续（ADR 0004）。真实导出数据留玩家本机、不入库（ADR 0001）。

- **备选 1（被否）**：改 `NetSessionDriver::new` 签名增加 defs 参数。否决：A 组集成夹具编译期签名退化、违反「不改既有签名」红线。
- **备选 2（被否）**：联机对局不注入冻结定义、继续用 `create_with_world` + 合成段 DefId。否决：违反 p20/p21/p22 建立的 FNV 单路径（R13.1 / ADR 0004）。
- **备选 3（被否）**：改 `w3-app`/`w3-net` 让 session 携带 defs。否决：C10 零改动红线。

### D3 开局冻结命令夹具经 submit_input 上行、run_ai 为 AI 席位唯一源（关联 ADR 0005 §4 / ADR 0002 §3、R12.2 / R12.7）

装配层新增联机开局夹具模块（如 `melee/lan_setup.rs`）：取 `Injection.spawn_commands`（全部 `Frame::new(0)`、稳定 `Sequence`）与 `SetAi{enabled:true}` 组成冻结开局命令夹具，经 `ClientSession::submit_input` 上行同一 `CommandBatch`；`relay` 的 `FrameAssembler` 收齐各玩家输入后广播 `FrameCommands`（`w3-relay/src/lib.rs:260-290`），各端 `apply_frame` 按 `ExecuteFrame → PlayerId → Sequence → Arrival` 归并两类命令后恰好一次无参 `step()`（`net_driver.rs:25-31,155-196`）。`SetAi{enabled:true}` 启用 `w3-core` 既有 `run_ai` 作为 AI 席位唯一决策源；`AiScript`（`SetAi{enabled:false}`）只留本地夹具 `melee.rs`，二值互斥、不双重发命令（C4 / `ai-player-lockstep/spec.md:99`）。命令提交时机与墙钟粒度无关（ADR 0002 §3）。

- **备选 1（被否）**：本地静默 `submit_command` / `submit_gameplay_command` 提交开局 Spawn / SetAi。否决：两端 `CommandBatch` 不一致导致 desync（ADR 0005 §4 / C2）。
- **备选 2（被否）**：把 p22 的 `AiScript` 帧冻结脚本经 relay 广播注入联机帧流、或做双模式。否决：主 spec 明确「显式失败或不被接受」（`ai-player-lockstep/spec.md:17-20`）。
- **备选 3（被否）**：改 `w3-relay` 增加「开局帧注入」特权通道。否决：C10 零改动红线、且引入第二命令真值源。

### D4 跨机 UDP 绑定参数化（关联 ADR 0005 §3、R12.1）

`<bind-address>` 与 `<relay-addr>` 由命令行提供，`UdpTransport::bind(<bind-address>:0)` 使两端可绑定各自本机 LAN 地址；relay bin 已支持 `cargo run -p w3-relay -- <bind-address> <player-count>`（`w3-relay/src/main.rs:3-4,15-24`）。`Hello → Welcome` 后 lobby 收齐 `player_count` 才开始帧装配（`w3-relay/src/lib.rs:186-200,260-263`）。参数缺失 / 地址解析失败 / 导出数据无效 MUST 显式报错、不回落到 `127.0.0.1` 硬编码（ADR 0004 / `openspec/config.yaml:45`）。不改 `UdpTransport` 实现（C10）。对跨平台确定性：`UdpTransport::bind` 只决定端点可达性、不进入权威状态 / 帧序 / 命令排序（ADR 0002 §2-3/§5），不扩大也不缩小已验证范围。

- **备选 1（被否）**：沿用 `lockstep_client.rs` 的 `bind("127.0.0.1:0")`。否决：C5 硬缺口、只能本机 loopback，不满足 S1 / R12.1。
- **备选 2（被否）**：改 `w3-net::UdpTransport::bind` 默认绑定 `0.0.0.0`。否决：C10 零改动红线，且会改变既有 `lockstep_client` 行为。

### D5 回放与一局闭环 CPU 回归（关联 ADR 0002 §8 / `CODEBUDDY.md §5`、S2 / R11.1 / R11.4 / R12.4）

联机一局可经 `w3_app::save_replay` / `load_replay` 保存 / 加载；`Replay` 只含整数命令与 `defs_hash` / `content_hash`、MUST NOT 含导出数据 / 资产（`replay.rs:90,99,121`）。命令真值源取自 `ClientSession` / relay 帧流同源记录，MUST NOT 新建第二份命令序列。CPU 回归用内存 relay 双端点：冻结真人命令流推进到摧毁 AI 席位全部建筑，断言 `resolve_victory` 唯一胜者 / 结算帧 / 只结算一次、两端逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference() == None`、回放逐帧哈希与原局一致；`run_ai` 只按整数帧对空闲单位发 `Gather`、不写回命令队列（`ai-player-lockstep/spec.md:56-57`）。每批按 §5 形态①构造缺陷态并加元断言防退化（改坏验红 A-B 对照）。

- **备选（被否）**：只做集成测试不做改坏验红。否决：`CODEBUDDY.md §5` 要求涉及命令目标 / 确定性输入链的回归 MUST 证明缺陷态失败；`openspec/config.yaml` rules.tasks 同口径。

### D6 表现层 entity_defs 派生诚实边界（关联 ADR 0002 §5、R1.4 / R10.5 / R13.1）

联机窗口启动时 `read_view()` 为空（帧流未推进），p22 `ClosureLayout::derive` 依赖提交 Spawn 后读回视图，MUST NOT 直接复用、MUST NOT 预测 `EntityId` 或硬编码合成开局 ID（C7 / p22 design D2 备选 2）。本 change 的 `entity_defs` / 动态模型绑定沿用既有 `ClientApp` builder 显式回退（缺关联时 `CommandCatalog::kind_of` 回落通用卡、`Scene` 缺键回落 `default` 程序化几何），或开局首帧后经既有 `InputState::set_entity_defs` 运行时注入；纯表现层只读、不进权威状态 / 哈希 / 快照。具体口径由 apply 阶段 CPU 回归实证，如实登记为已知限制或回到人拍板，不静默造假关联。

- **备选 1（被否）**：按开局命令夹具排序预测 `EntityId`。否决：复现内核排序规则属确定性契约内部实现细节、装配层复现易错且回归脆弱（p22 design D2 备选 2）。
- **备选 2（被否）**：用 `melee::defs::*` 合成整数段常量表填 `entity_defs`。否决：违反 FNV 单路径（R13.1 / p20 C11 B 组）。

### D7 联机侧口径差如实登记、不依赖裁决（关联 ADR 0005 / §14 第 2 条、R12.7 / §0.3 T5）

`WC3-MELEE-RULES.md:59`（§0.3 T5「架构未定 / 待确认」）与 `:251`（R12.7「2026-11-29 已拍板」）口径不一、且 R12.7 与 `lockstep-networking/spec.md:12` 措辞张力：主 spec 契约与 R12.7 拍板结论**并非已统一口径**，本 change 边界按主 spec 契约表述（C4）、**不依赖联机侧口径裁决**，张力交规格门 / 人拍板、不自行解读、不改规则条文。V5 明确否决把该口径差当「不能实现联机玩法」的理由（会话记忆 `feedback_speed_and_no_false_blockers.md`）。对跨平台确定性：口径裁决属文档层，本 change 不新增权威状态 / 浮点 / 墙钟驱动的帧序路径（ADR 0002 §2-3/§5），不改变内核确定性契约。

- **备选（被否）**：本 change 顺手统一两路径 / 改规则文档口径。否决：改条文须人拍板、四件套已锁定、参考项目无直接答案、超出范围。

## 参考项目对照

按 `docs/references/UPSTREAM.md:100-122`「按任务类型的强制参考矩阵」与 `reference-researcher` 2026-12-05 只读报告，本 change **命中 T5 / T6（主）、T1 / T3 / T4（受限）、T7（交叉）**，**T2 不命中**。锚：`UPSTREAM.md:106`(T1)/`107`(T2)/`108`(T3)/`109`(T4)/`110`(T5)/`111`(T6)/`112`(T7)/`114`(T7 交叉)。理由：`NetSessionDriver` 接进 `ClientApp` 开窗口属 T5:110；参数化 UDP 绑定 / relay 帧流属 T6:111；`create_with_definitions` 冻结定义属 T1:106（不改 `w3-core` 权威状态）；内核与表现分离 / 验收方法论属 T7:112；T3:108 仅运行时注入真值、无格式解析；T4:109 仅开局 `Spawn`/`SetAi` 语义且该条明写「Melee 初始化动作表语义不在此仓库固定提交内」、转 T5；T2:107 无移动 / 寻路 / 帧阶段改动。

| 项目（许可证） | 借鉴（带锚） | 明确不借鉴（含许可证理由） |
|---|---|---|
| `vera20k`（GPLv3 + Section 7，T1 / T6 主参考） | `docs/en/Networking.md:353-356,363,793-797`、`:23-24,40` 与 `src/net/udp.rs:404-408`：单一模拟推进点、socket/session 与模拟所有权分离、AI 席位无网络身份 / 不注入帧流，lobby 开局前核对 build / rules / map 一致性；`services/relay-protocol/examples/relay_load.rs:15,41-56,79,233`、`docs/en/Networking.md:731-742`、`services/relay-protocol/src/journal.rs:1-2`：`<relay ipv4:port>` + `--bind IPV4` 参数化、headless 客户端复用生产 `ClientSession`、录像含版本 / 规则 / 地图 / seed / 初态且重放核对状态哈希（R12.4）——对位 D3 / D4 / D5 | 不借 RA2 专属 INI / SHP / VXL / 2D 等距、其 Event 线格式与 relay 协议（本项目以 ADR 0005 `W3N1` + protobuf 为准）；不借 netsim 压测 / ticket 签名 / JSON 诊断回放格式 / `--ra2-dir` 资产入口；GPLv3 + Section 7 附加条款**只有真的复制其代码时才进入**（`UPSTREAM.md:106` / `0001-license.md:30`），本次零复制、不触发 |
| `godot_warcraft3`（MIT，T5 主参考） | `docs/design/game/ROADMAP.md:12-23,65-92`、`docs/design/game/SCENE_BOOTSTRAP.md:191-200`、`apps/game/boot.gd:33,50,56`、`docs/design/game/MELEE_AI.md:7-8,29,79`：Melee 开局固定动作表、Spawn/SetAi 冻结夹具按固定动作表子集组织、双玩家开局 + owner 隔离判据、入口参数化与 `session_ready` 冒烟验收形态——对位 D3 与「入口参数化且跨机可连」判据 | 不借原创三族单位名 / 数值（`FACTION_UNIT_ROSTERS.md:1-4` 自称「种子、不是最终平衡承诺」）、Godot/GDScript 与 C# 桥接；`ROADMAP.md:143` 明把「联机 / 录像」列非目标、**无联机接线可抄**；派生 JSON / 资产不入库（`UPSTREAM.md:92,108` / ADR 0001）。MIT 与 GPLv3 兼容、零复制零依赖 |
| `WarsmashModEngine`（AGPLv3，T4 受限） | 仅借**设计语义**：`docs/explanation/networking.md:17-28`、`docs/explanation/lockstep-simulation.md:92,45-72,205-215`——relay 只转命令、各端独立定步长模拟、指令而非状态同步、barrier 回合（`UPSTREAM.md:109`） | **AGPLv3，只借鉴设计语义、不得复制任何 Java / LibGDX 代码、不引入依赖**；20Hz / 4 tick 预延迟 / `sessionToken` / 有序 UDP 线格式不作 WC3 或本项目格式事实；若结论需要代码 MUST 标「须按 ADR 0001 复核点重新评估」；Melee 初始化动作表语义不在该固定提交内（`UPSTREAM.md:109`），语义锚重定向 T5 |
| `ConcordRTS`（GPL-3.0-only，T7 交叉） | `src/network/lockstep/RuntimeMultiplayerRuntimeBridge.h:37-50,139-144`、`RuntimeMultiplayerLockstep.h:13-17,37-42`、`API.md:302,308,316,498`、`README.md:13,47-49`：窗口 / 联机 session / 权威模拟三层接线、确定性空输入 warm-up barrier 开局帧流（对位 D3）、共享生产会话 + headless 适配、回放封包校验值 / 拒绝尾随数据、有画·无画 + 双平台逐字节对照的**验收方法论** | **T5 主体 MUST NOT 引 `ConcordRTS`**（`UPSTREAM.md:114`）；RA2/YR 专属 SHP/VXL/TMP/MIX/INI 格式、规则 / 地图 / 单位 / 科技 / 数值 / 键位、战役、Westwood Online、2D 等距渲染绝不作 WC3 玩法 / 格式 / 数值 / 规则事实来源（`WC3-MELEE-RULES.md` 仍为唯一权威）；`README.md:22-30,47,58` 自述「开发验收完成 N 项」「逐字节一致」不作本项目已验证事实、**不声称跨平台确定性已达成**；`API.md:308` 明写不提供录像界面 / 自动录制；GPL-3.0-only 与本项目 GPLv3 同许可族，只读 / 不复制 / 不引入依赖 / 不作子模块即合规、**无需** ADR 0001 复核点重评（`UPSTREAM.md:33,96`） |
| `rts_kernel_cs`（MIT，T2 不命中） | 无 | `README.zh.md:7,21` 自承尚不承诺跨平台确定性、Windows 优先，`docs/FRAMEWORK.md:81` 的 `double` 路线按 ADR 0002:15,78 明确否决、不采用；C# 实现不复制 |

**参考缺口（五参考项目无直接答案，交规格门 / 人拍板、不臆造）**：① 五项目均无「`NetSessionDriver<T: Transport>` + `ClientApp<P: StepDriver>` 泛型接缝接进真窗口」的直接答案（`ROADMAP.md:143` 联机非目标、`ConcordRTS/API.md:316` 明说不是独立游戏 SDK），接缝由本项目四件套 / 人拍板；② 开局 `Spawn`/`SetAi` 冻结命令夹具经 relay 帧流同步无现成实现（`ROADMAP.md:85` 列 P2 远期、`UPSTREAM.md:109` 明说动作表不在 Warsmash 固定提交内，`vera20k/Networking.md:40,813-821` 只给开局一致性核对语义）；③ 跨机 LAN 真窗口人工验收判据、④ 回放 UI / 自动录制（`ConcordRTS/API.md:308`）五项目皆无 WC3 口径，需人拍板。

零代码复制、零新增依赖、零资产入库（ADR 0001）；参考项目只读（`UPSTREAM.md:118-121`），锚由 `reference-researcher` 2026-12-05 只读逐一打开核实、无「无法打开」项；无需 ADR 0001 复核点重评。

## Risks / Trade-offs

- [Risk] **联机窗口启动期视图为空**，`entity_defs` / 动态模型绑定无法按 p22 `read_view()` 派生 → Mitigation：D6 诚实边界，沿用既有显式回退或首帧后运行时注入，不预测 ID；若判构成表现层缺口，如实登记为已知限制、不静默改 `ClientApp` 契约。
- [Risk] **开局命令夹具的两类命令上行时序**：relay `FrameAssembler` 需收齐 `player_count` 个玩家输入才广播帧，若只有一端上行开局夹具、另一端首帧无输入会卡帧 → Mitigation：参照 `lockstep_client.rs:149-179` 的「每轮提交一条尚未提交的输入」范式，两端都按帧号持续上行（空命令亦可），CPU 回归用内存 relay 实证帧收齐；不按墙钟补帧、不无限阻塞（`net_driver.rs:22-23`）。
- [Risk] **`run_ai` 与真人命令的确定性重算**：`run_ai` 每帧对空闲单位发 `Gather`、不写回命令队列、不注入重放（`ai-player-lockstep/spec.md:57`）；若装配层误把 AI 内部命令注入帧流会破坏两端一致性 → Mitigation：D3 单一源、形态①改坏验红覆盖「本地静默注入 / 双模式」缺陷态。
- [Risk] **跨机 LAN 的 UDP 可达性 / 防火墙 / NAT**：本 change 只参数化绑定地址、不做打洞 / 穿透 / 认证（ADR 0003 自建 lobby / relay）→ Mitigation：人工验收清单明确「同网段可达地址 + 防火墙放行 UDP 端口」，属人工实机观察、不标通过；relay ticket / `.env` 不入库（`CODEBUDDY.md §6`）。
- [Risk] **CPU 回归被误当成 S1 验收达成** → Mitigation：停止条件第 5 条、`tasks.md` Workflow follow-up、真窗口 8.x 人工清单「未执行 / 待人工」；不拿联机日志绝对 hash 充当跨平台确定性基线（`cross-platform-determinism/spec.md:53-55`）。
- [Risk] **参考项目对自建 `NetSessionDriver` / 开局夹具 / 跨机入口无直接答案** → Mitigation：「## 参考项目对照」如实登记参考缺口、交规格门由人拍板、不臆造。

## Migration Plan

1. 规格门批准后按 `tasks.md` 组 1（冻结定义装配入口 + `*_tests.rs`）→ 组 2（开局命令夹具与 `run_ai` AI 席位）→ 组 3（跨机可玩窗口与回放）→ 组 4（全量门禁 + 规则文档同步 + `critic` 代码门 + 本地中文提交）顺序推进；每批 CPU 回归 / 门禁 / 本地中文提交。
2. 回滚：单批独立 commit，`git revert` 即可；`NetSessionDriver::new` / `ClientApp::new` / `FixedStepClient` / `MeleeDriver` / A 组夹具始终保留、签名行为不变。
3. 归档：代码门 `critic` + 人工 push / CI 双平台后由人执行 `openspec archive p23-lan-playable-window -y`；新建主 spec `lan-playable-window`，4 个 modified capability 各并列追加 1 条 ADDED Requirement、不修改既有条。

## Open Questions

- **联机侧 AI 注入口径差（§0.3 T5 / R12.7 / `lockstep-networking/spec.md:12`）**：主 spec 契约与 R12.7 拍板结论并非已统一口径，本 change 不裁决、不改写规则条文，边界按主 spec 契约表述且**不依赖联机侧口径裁决**；交规格门由人拍板（§14 第 2 条，p22 规格门 R7 同口径）。
- **联机窗口 `entity_defs` 派生口径与回放接线口径**：由 apply 阶段 CPU 回归实证（D6 / Risks 第 1 条）；若判需调整，回到人拍板、注明日期与依据、不静默改 `w3-core` / `w3-net` / `w3-relay`。
- 上述两项均**不改变本 change 的 specs / 方案 / 任务拆分**（范围由 C1–C10 直接锁定），按 `openspec instructions design` 允许登记为 deferrable、拍板前不动代码。
