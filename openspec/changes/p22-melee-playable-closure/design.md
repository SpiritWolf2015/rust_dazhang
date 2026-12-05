# Design

## Context

`p20-fnv-melee-rewrite`（归档 `2026-12-04-p20-fnv-melee-rewrite`）把可玩对局装配成单条 FNV 路径：`create_real_match`（`crates/w3-client/src/melee/real_match.rs:39`）由本机导出地图 + 16 张 SLK 表装配 `RtsMatch`，`MeleeDriver::from_real_match`（`driver.rs:56`）、`AiScript::from_definitions`（`ai.rs:89`）、`AiLayout` / `AiScriptTargets`（`setup.rs:569,594,637`）、`CommandCatalog::from_definitions` / `ClientApp::with_command_catalog`（`examples/melee.rs:77-100`）接缝均落地并各有 CPU 回归。`p21-keybt-fnv-normalization`（归档 `2026-12-04-p21-keybt-fnv-normalization`）把 `KeyB`/`KeyT` 与 HUD 兼容动作归一到 `Hotkey` 键表、消除合成段 `DefId` 旁路。

但**唯一 Melee 可玩入口 `crates/w3-client/examples/melee.rs:91` 仍用 `FixedStepClient::from_match(real.sim)`**：p20 铺好的 `MeleeDriver` / `AiScript` / `AiLayout` / `entity_defs` / 动态模型绑定接缝全部未被消费 → AI 对手缺位、敌方主城身份未派生、胜负结算未接线。主 spec `fnv-melee-assembly`（「真实导出对局可打完一局」）、`melee-match`（「FNV 空间装配的一局 Melee 对战可装配并打完」）已声明契约但实现缺位；p20/p21 两轮代码门 `critic` 反复把「生产 example 尚未接线、不冒充打完一局」登记为 residual R5。用户验收线是「能打完一局 1v1 Melee」（`WC3-MELEE-RULES.md` §0.1 S1 / R11.1 / R12.7），2026-12-04 拍板方向「可玩入口闭环接线」+ 完整 OpenSpec 流程。

约束：`w3-core` / `w3-app` 注入链路零改动（ADR 0002 / 0004）；真实摆放 `inject_map` 的 Spawn 全为 `unit_def: 0`（`w3-app/src/inject.rs:1268-1290`）、`EntityId` 由 `entities.spawn()` 从 1 递增（`w3-core/src/entity.rs:31-40`）、命令按 `ExecuteFrame→PlayerId→Sequence→Arrival` 排序，故 EntityId 顺序 ≠ `map.units` 原始顺序；`UnitPlacement`（`w3-content/src/placements.rs:15-31`）带 `type_id`（FourCC）/`owner`/`position`；`RtsMatch::read_view()` 返回含 `id`/`owner`/`x`/`y` 的 `EntityView`（`w3-core/src/sim_match.rs:390`）。这些决定「布局派生」必须走装配层只读关联而非预测 ID。

## Goals / Non-Goals

**Goals:**
- 让唯一可玩入口接上帧冻结 AI 对手脚本、按真实摆放派生 `AiLayout` / `enemy_hall` / `entity_defs` / 动态模型绑定，使主 spec 已声明的「真实导出对局可打完一局」在实现上成立（R11.1 / R12.7）。
- 零资产、CI 可复现的 CPU 回归证明「开局布置 → 采集 → 建造 / 训练 → AI 对手行动 → 摧毁敌方主城 → 胜负结算」闭环 + 双实例逐帧哈希一致 + 形态①改坏验红。
- `w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动、三版本号 17 / golden hash `0xdefcd1bb1abd39b1` 不变、A 组夹具零退化。

**Non-Goals:**
- **不碰联机侧 AI 注入**：`AiScript` 外部帧冻结脚本只进本地开发夹具窗口 `MeleeDriver`，MUST NOT 进联机 `CommandBatch` / relay 广播、不做「双模式可切换」（`ai-player-lockstep/spec.md:8-10,17-20`、`lockstep-networking/spec.md:12` 已明确否决）；不冒充 1.0 联机对战（S1）验收达成。
- **不改 `w3-app::inject_map` 的 Spawn `unit_def`**（保持零改动）；不重取 golden hash、不改 `content_hash` / 快照口径。
- **不重排 / 不新增相机键位、不新增权威状态 / 命令面 / proto tag**；不改既有 `ClientApp::new` / `FixedStepClient::from_match` 签名与行为。
- **不接线 `AiScript` 到联机 lockstep、不裁决 §0.3 T5 / R12.7 口径差**（交规格门 / 人拍板，见 Open Questions）；不改写 `WC3-MELEE-RULES.md` 规则条文（§14 第 2 条）。
- 不宣称「打完一局 1v1 Melee」已人工验收；真窗口 / 打完一局人工观察归人工、不标通过。

## Decisions

### D1 可玩入口改接 `MeleeDriver::from_real_match`（关联 ADR 0002 §3 / R11.1 / R12.7）

`melee.rs` 由 `FixedStepClient::from_match(real.sim)` 改为 `MeleeDriver::from_real_match(inner, enemy_hall, ai_commands)`：`enemy_hall` 由 D2 派生，`ai_commands` 由 D3 的 `AiScript::from_definitions` 产出。`MeleeDriver::advance_ticks` 每逻辑帧 `read_view()` 检测 `ai_hall` 存活，消失即按冻结帧号提交 `Leave{player:AI_PLAYER}` → 既有 `resolve_victory` 结算（`driver.rs:102-135`），命令全部经既有 `submit_gameplay_command` 入队、稳定排序键不变。纯装配层接线，`w3-core` 零 diff、不新增权威状态 / 命令面 / proto tag、不进哈希 / 快照 / `first_difference()`。对跨平台确定性：无新增浮点 / 权威状态路径，不扩大也不缩小 ADR 0002 已验证范围。

- **备选 1（被否）**：保留 `FixedStepClient::from_match`，在 `ClientApp` 内另加 AI 命令注入回调。否决：与既有 `MeleeDriver` 胜负检测重复、违反 SRP、A 组 `playable.rs` 行为易分叉。
- **备选 2（被否）**：改 `MeleeDriver::new` 签名让 example 走合成 `MeleeSetup`。否决：`new` 被 A 组 `tests/melee_loop.rs` / `melee_loop_stages.rs` 基线帧哈希保护，且真实对局无 `MeleeSetup`；`from_real_match` 是 p20 专为单路径准备的接缝。
- **备选 3（被否）**：把 AI 脚本送进联机帧流 / 做双模式。否决：`ai-player-lockstep` 主 spec 已明确否决（C9），本 change 只做本地开发夹具。

### D2 装配层从真实摆放派生 `AiLayout` / `enemy_hall` / `entity_defs`（关联 ADR 0004 冻结输入 / R1.4 / R10.5）

新增装配层纯函数（如 `melee/closure_layout.rs`），输入 `ParsedMap`（`UnitPlacement`：`type_id` FourCC / `owner` / `position`）+ 提交 `Spawn` 后的 `read_view()` 实体视图 + 当前 `FrozenDefinitions`，输出 `ClosureLayout { ai_hall, ai_peasants, ai_mine, local_hall, enemy_hall, entity_defs }`：

1. 按 `UnitPlacement.type_id` FourCC 分类（**参考** `real_map.rs:190-206` `unit_marker` 的 FourCC 分类**方法**，其自身粒度较粗、只区分 `ngol` 金矿 / `sloc` 出生点 / `n*` 中立建筑 / `_ => Building`，**不区分工人与主城**；`htow`/`hbar` 主城、`hpea` 农民的细分由 `ClosureLayout` **新增**），按 `owner_to_player(unit.owner)`（`inject.rs:1225`）分席位（本地 `LOCAL_PLAYER=1` / AI `AI_PLAYER=2`，`setup.rs:30-32`）。
2. **EntityId 关联 MUST 用提交后 `read_view()` 读回**：按冻结坐标（`freeze_f64` 1:1 不平移，`inject.rs:1273-1274`）+ `owner` 与 `EntityView.id` 精确匹配，MUST NOT 复现内核排序规则预测 ID、MUST NOT 硬编码 12 个合成开局 ID（C7 / `driver.rs:50-55`）。
3. `entity_defs`（`BTreeMap<u64, DefId>`，键为 `EntityView.id` 的 `u64` 值，与 `ClientApp::with_entity_defs` 签名 `app.rs:325` 一致；`AiLayout` 内的 `EntityId` 经 `.value()` 投影）按摆放 FourCC → `definition_id(type_id)`（FNV-1a 32，`inject.rs:80-93`）派生，供 `ClientApp::with_entity_defs` 注入 HUD / 输入翻译侧；表现层只读、不进权威状态 / 哈希 / 快照（R10.5 / ADR 0002 §5）。
4. 动态实体模型绑定：把真实摆放 `type_id` 关联到 `real_map.entity_models` 键（`real_map.rs:275`），缺键沿用既有 `default` 程序化几何回退，`ModelLibrary::insert("default", …)` 保留。
5. 缺必需摆放（无 AI 主城 / 无 AI 农民 / 无金矿 / 双方主城不可区分）MUST 显式报错、不静默回退合成默认（ADR 0004 / `openspec/config.yaml:45` 显式失败硬红线）。

> **诚实边界**：`definition_id(type_id)` 得到的 FNV 键是否与 SLK 表 `def.id` 主键一致，取决于本机导出表主键口径；`EntityView` 无 `def_id`、真实摆放 Spawn 为 `unit_def:0`。故 `entity_defs` 只作**表现层分类派生**（命令卡 / HUD），MUST NOT 冒充「权威实体与冻结定义的精确关联」；训练命令的 `unit_def` 是训练目标 `DefId`（与 `defs.units()` 同源、`complete_production` 查表必命中，非与 producer「分属两个空间」），真正待实证的是 `tier_requirement_met → current_town_hall_tier(player)` 是否因主城 `unit_def:0` 登记而拒绝训练（C8 / `critic` 规格门 R2），由 CPU 回归实证、不臆造（见 Risks）。

- **备选 1（被否）**：改 `inject_map` 让 Spawn 带 FNV `unit_def`。否决：触碰 `w3-app` 冻结输入链路与 `content_hash` / 快照口径、需重取 golden hash、超出装配层接线范围；`def.id` ↔ 摆放 `type_id` 映射未经本机真值核对。
- **备选 2（被否）**：按 `map.units` 索引 +1 预测 EntityId。否决：命令按 `PlayerId→Sequence` 排序后 EntityId 顺序 ≠ 原始索引（C7），属确定性契约的内部实现细节、装配层复现易错且回归脆弱。
- **备选 3（被否）**：`entity_defs` 用合成整数段常量表。否决：违反 p20 B 组清零 / FNV 单路径（R13.1 / ADR 0004），重演 p21 消除的旁路。

### D3 接 `AiScript::from_definitions` 帧冻结脚本（关联 ADR 0002 §3 / R12.7）

`AiScript::from_definitions(real.sim.definitions(), layout.into_ai_layout(), horizon_frames)` 产出开局一次性入队、带固定 `ExecuteFrame`/`PlayerId`/`Sequence` 的外部命令脚本：`Gather`（农民→金矿）、`Train`（主城→FNV 键目标）、`Research`、`Cast`、`SetAi{enabled:false}`（关内核 `run_ai`、单一命令源）、末尾 `Leave` 结算（`ai.rs:98-241`）。`AiScriptTargets::from_definitions` 从当前对局 `FrozenDefinitions` 按「分类登记 + 稳定序」取 8 类目标（`units` 需 `speed_raw>0` ≥4、`abilities` ≥2、`upgrades` ≥2），不足显式报错（`setup.rs:594-631`）。全部目标 `DefId` 落在同一 FNV 键集合内、不引用合成整数段常量。命令经既有 `submit_gameplay_command` 入队、按 `ExecuteFrame→PlayerId→Sequence→Arrival` 稳定排序，与墙钟调用粒度无关（ADR 0002 §3）。

- **备选 1（被否）**：启用内核 `run_ai` 让 AI 各帧自发决策。否决：联机侧才是 `run_ai` 单一源（C9）；本地开发夹具沿用 p20 既有帧冻结脚本语义、`SetAi{false}` 显式关闭内部 AI，避免双份命令。
- **备选 2（被否）**：沿用合成段 `MeleeSetup::ai_script_targets()`。否决：`real.sim` 无 `MeleeSetup`、且违反 FNV 单路径（R13.1 / p20 C11 B 组）。

### D4 CPU 回归与形态①反向验证（关联 CODEBUDDY.md §5 / ADR 0002 §8）

新增 `*_tests.rs`（A 组内联零资产 fixture，FNV-1a 32 生成定义键 + 真实结构摆放，不读本机资产）：① `AiLayout` / `entity_defs` 按 FourCC + owner + `read_view()` 精确派生、缺摆放显式失败；② 入口接 `MeleeDriver` 后推进「采集→训练→摧毁主城→`resolve_victory` 唯一胜负」闭环；③ 双实例逐帧哈希一致 / `first_difference() = None`；④ A 组 `playable.rs` / `tests/**` 夹具零退化；⑤ 形态①反向验证——缺陷态（入口回退通用步进客户端 / 布局硬编码合成段 ID）经真实生产路径注入同一判据必失败、正式态必通过，元断言防恒真（改坏验红 A-B 对照）。既有 `AiScript` / `MeleeDriver` / `CommandCatalog` 的 FNV 回归（批次 A/B/C/D、p21）不退化。

- **备选（被否）**：只做集成测试不做改坏验红。否决：`CODEBUDDY.md §5` 要求涉及命令目标 / 确定性输入链的回归 MUST 证明缺陷态失败；本 change 虽不改 `w3-core`，但 AI 命令目标属确定性输入链，按同一纪律执行。

### D5 联机侧边界与口径差如实登记（关联 ADR 0005 / R12.7 / §14 第 2 条）

本 change 只在本地开发夹具窗口用 `AiScript` 外部脚本，联机 `CommandBatch` 只承载真人命令、AI 由 `run_ai` 各端重算（`ai-player-lockstep` / `lockstep-networking` 主 spec）。`WC3-MELEE-RULES.md:59`（§0.3 T5「架构未定 / 待确认」）与 `:251`（R12.7「2026-11-29 已拍板」）口径不一、且 R12.7「命令注入 lockstep 帧流」与 `lockstep-networking/spec.md:12`「MUST NOT 作为独立命令注入」措辞张力：主 spec 契约与 R12.7 拍板结论**并非已统一口径**，本 change 边界按主 spec 契约表述、不沿用「架构未定」旧措辞，且**本 change 边界不依赖联机侧口径裁决**（联机侧口径仍未裁决）；张力**交规格门 / 人拍板、不自行解读、不改规则条文**（§14 第 2 条，`critic` 规格门 R7）。

- **备选（被否）**：本 change 顺手统一两路径 / 改规则文档口径。否决：改条文须人拍板、四件套已锁定、参考项目无直接答案（参考缺口 3），超出范围。

## 参考项目对照

按 `docs/references/UPSTREAM.md:100-122`「按任务类型的强制参考矩阵」与 `reference-researcher` 2026-12-04 只读报告，本 change **命中 T1（边界）/ T4（边界）/ T5（主）/ T7（受限，仅 T1 侧可选交叉参考）**，**T2 / T3 / T6 不命中**。

| 项目（许可证） | 借鉴（带锚） | 明确不借鉴（含许可证理由） |
|---|---|---|
| `godot_warcraft3`（MIT，T5 主参考） | `docs/design/game/ROADMAP.md:10-23`（§0 八步动作表含「创建对战初始单位（主城+农民）」「对电脑跑 AI 脚本」「强制对战胜负条件」）、`:74-92`（§2-C P0/P1/P2 子集）、`:103-127`（§2-F F0–F10 竖切）——借「开局动作表逐项落地 + 阶段批次验证」组织 CPU 回归剧本；`docs/design/game/MELEE_AI.md:15-23`（双方 sloc 唯一分配、`owner=0/1` 各刷主城与工人、`MeleeVictoryRules` 建筑清场判定、`UnitOrder.Source.PLAYER_AI`）、`docs/roadmap/ITEMS_AND_MELEE_AI_PLAN.md:59-63,137-140`（历史缺口「只为 `local_player` 建库存」→ 修法「命令显式接收 `command_owner`、双方独立 `PlayerStock`」）、`:182,207`（A4 胜负三态 / 只触发一次 / 重开无残留 / 自动验收查退出码不只 grep PASS）——借「owner 隔离 + 双方各一主城 + 按真实摆放派生敌方主城 + 胜负只结算一次」的**结构判据**；`docs/design/game/SCENE_BOOTSTRAP.md:27-48`（统一强类型 `setup(...)` 拓扑、不依赖 `_ready` 自动装配）、`HUD.md:11-23`（Present 只展示、权威库存 / 选中在别处）、`GAMEPLAY_VERTICAL.md:93`（造价 / 时间一律读 Def、不写死）——借「装配层集中接线、表现层只读、数值来自冻结 Def」 | 不借 Godot / GDScript 实现；`GAMEPLAY_VERTICAL.md:74-91` 的 `htow/hpea/Hamg/hfoo` 是 godot **自有锁定 ID**、不作本项目 FNV 键来源；`FACTION_UNIT_ROSTERS.md:4-5,9` 原创三族名称 / 数值 / 造价明确「种子、非平衡承诺」、绝不作经典 WC3 事实来源；`MELEE_AI.md` 是 **spawn 时指定** sloc，本项目是 **spawn 后从真实摆放反查派生**，机制不同只借判据；`ITEMS_AND_MELEE_AI_PLAN.md:209` 自承未启动完整对战视觉验收，不作本项目已验证事实。MIT 与 GPLv3 兼容、零复制零依赖 |
| `vera20k`（GPLv3 + Section 7，T1 边界） | `src/net/lockstep.rs:1-6`（Simulation owns `OutList`/`DoList` command_queue）、`src/net/command_exchange.rs:130`（「no independently dispatched command collection」）、`src/sim/command_queue.rs:136-178`（按序 `try_push`/`take_prefix`）——借「命令携带帧号 / 序列号、稳定排序、队列单一所有权」结构判据核对 D3 四元组不破坏 ADR 0002 §3 | 不借 RA2 原生 `gamemd` 地址 / `MaxAhead` / IPX 线格式（`lockstep.rs:12-55`）；本项目线格式以自有 `W3N1` + protobuf 为准（ADR 0005）；GPLv3 + Section 7 附加条款**只有真的复制其代码时才进入**（`UPSTREAM.md:50` / `0001-license.md:30`），本次不复制、不触发 |
| `WarsmashModEngine`（AGPLv3，T4 边界） | 仅借「单位 / 技能行为分层与按种族分组」的**设计语义**（`UPSTREAM.md:109`） | **AGPLv3，只借鉴设计语义、不得复制任何 Java / LibGDX 代码、不引入依赖**；固定提交内**无 Melee 初始化动作表 / AI 脚本 / 胜负结算语义锚**（实测 `jassparser/` 检索 `MeleeStarting\|MeleeVictory\|StartMeleeAI\|ConfigureMelee` 零匹配、`resources/Scripts/melee.jui:14-47` 仅 FDF/UI 帧定义），语义锚重定向到 T5 `godot_warcraft3 ROADMAP §0/§2-C`（与 `UPSTREAM.md:109` 矩阵自带注记一致）；引入代码须按 ADR 0001 复核点重评（`0001-license.md:66-73`）；JASS / FDF 解析本期明确不做（`0003-scope.md:38`） |
| `ConcordRTS`（GPL-3.0-only，T7 受限） | 仅 T1 边界侧**可选交叉参考**「确定性内核与表现层分离」架构判据：`README.md:13`（无窗口核心复用同一套模拟 / 命令 / 快照恢复）、`:44`（权威更新顺序与确定性哈希）、`API.md:306,316`（共享生产会话）——仅用于复核「零 `w3-core` 改动、表现层只读不反写」（ADR 0002 §5） | **T5 主体 MUST NOT 引 `ConcordRTS`**（`UPSTREAM.md:114`）；RA2/YR 专属 SHP/VXL/TMP/MIX/INI 格式、规则 / 地图 / 单位 / 科技 / 数值 / 键位、战役、Westwood Online、2D 等距渲染绝不作 WC3 玩法 / 格式 / 数值 / 规则事实来源（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；`README.md:22-30,47,58` 的「开发验收完成 N 项」「逐字节一致」「662 项结构夹具通过」等**作者自述不作本项目已验证事实**；**不声称跨平台确定性已达成**（ADR 0002 仍为待验证项、`CODEBUDDY.md §5` 仅 Windows + Debian 12 x86_64 部分验证、macOS/ARM64/其它 rustc 待验）；GPL-3.0-only 与本项目 GPLv3 **同许可族**，只读 / 不复制 / 不引入依赖 / 不作子模块即合规、**无需** ADR 0001 复核点重评（`UPSTREAM.md:33,96`） |
| `rts_kernel_cs`（MIT，T2 不命中边界） | 无 | `README.zh.md:7` 自承「尚不承诺跨平台确定性」、`:21` Windows 优先；其 `double` 路线按 ADR 0002:15,78 明确否决、不采用；C# 实现不复制 |

**参考缺口（五参考项目无直接答案，交规格门 / 人拍板、不臆造）**：① FNV 空间接线（`DefId = FNV-1a 32 over 导出表字符串主键`、`EntityId→DefId` 关联、动态实体模型绑定、从 `create_real_match` 真实 `Spawn` 反查主城）是 p20 自建接缝，五项目无对应物；② `WarsmashModEngine` 固定提交内 Melee 初始化 / AI / 胜负语义锚缺失，T4 可用语义实际由 T5 文档提供；③ 「外部帧冻结命令脚本」与「联机 `run_ai` 各端重算」的长期关系 / 是否最终统一，五项目无答案，本次不静默合并；④ 「打完一局 1v1 Melee」验收口径可借 godot A0–A4 闭环与 A4 胜负三态 / 只触发一次 / 查退出码的**判据结构**，但它是单机 Godot 闭环、非 ADR 0002 逐帧哈希口径 CPU 回归，真窗口人工观察归人工、不冒充已完成。

零代码复制、零新增依赖、零资产入库（ADR 0001）；参考项目只读（`UPSTREAM.md:118-121`），锚由 `reference-researcher` 2026-12-04 只读核实（仓库外本机路径均已逐一打开、无「无法打开」项）。

## Risks / Trade-offs

- [Risk] **主城 `unit_def:0` 登记与 `tier_requirement_met` 的命中待实证**：`enqueue_production` 校验 `is_actionable(producer, player)` + `tier_requirement_met(player, unit_def)`（`sim_match_items_faction.rs:4-55`）；训练命令的 `unit_def` 是训练目标 `DefId`（与 `defs.units()` 同源、`complete_production` 查表必命中，`sim_match_world.rs:1215-1244`），真实摆放 Spawn 的 `unit_def:0` 只影响 producer 主城自身的定义登记，`current_town_hall_tier(player)` 是否因此把 tier 计为 0 而拒绝训练待实证（`critic` 规格门 R2）→ Mitigation：apply 阶段 CPU 回归精确化具体机制，若命中显式拒绝则如实登记为已知限制或回到人拍板，MUST NOT 静默改 `w3-core`（C8 / 待确认项）。
- [Risk] **`definition_id(type_id)` 与 SLK 表 `def.id` 主键口径未必一致** → Mitigation：`entity_defs` 只作表现层分类派生、不冒充权威关联（D2 诚实边界）；命令卡 / HUD 选中分类若因缺关联回退通用 `Combat`，沿用 `CommandCatalog::kind_of` 既有显式回退、不 panic、如实登记为已知限制。
- [Risk] **`read_view()` 坐标关联在冻结 1:1 之外的精度漂移** → Mitigation：`freeze_f64` 明确 1:1 不平移（`inject.rs:1273-1274`），关联按 `owner` + 冻结坐标精确匹配；同坐标多实体用 `creation_number` / 稳定序去重，缺唯一匹配显式报错。
- [Risk] 本机导出表缺必需摆放 / 类别（`AiScriptTargets` 需 ≥4 可移动单位 / ≥2 技能 / ≥2 升级）→ Mitigation：沿用 p20 既有「显式报错、不静默回退合成默认」（ADR 0004）；CI 无本机资产靠内联 fixture 跑回归。
- [Risk] 装配层接线被误当成第二条可玩路径 / 联机 AI 注入 → Mitigation：D5 明确边界、`AiScript` 外部脚本只在本地 `MeleeDriver` 一次性入队、不进 `CommandBatch`；`critic` 清单 11① 核所有 `InputAction`/AI 命令消费者。
- [Risk] 跨平台确定性被误声称达成 → Mitigation：`w3-core` 零 diff、无新增权威状态 / 浮点路径；ADR 0002 待验证项（macOS / ARM64 / 其它 rustc）不因本 change 改变。

## Migration Plan

1. 规格门批准后按 `tasks.md` 组 1（装配层布局派生模块 + `*_tests.rs`）→ 组 2（`melee.rs` 接 `MeleeDriver` / `AiScript` / `entity_defs` / 动态模型绑定）→ 组 3（一局闭环 CPU 回归 + A 组夹具）→ 组 4（全量门禁 + 规则文档同步 + `critic` 代码门 + 本地中文提交）顺序推进；每批 CPU 回归 / 门禁 / 本地中文提交。
2. 回滚：单批独立 commit，`git revert` 即可；`FixedStepClient::from_match` / `ClientApp::new` / `MeleeDriver::new` / A 组夹具始终保留、签名行为不变。
3. 归档：代码门 `critic` + 人工 push / CI 双平台后由人执行 `openspec archive p22-melee-playable-closure -y`；新建主 spec `melee-playable-closure`（3 条 Requirement），3 个 modified capability 各并列追加 1 条 ADDED Requirement、不修改既有条。

## Open Questions

- **联机侧 AI 注入口径差（§0.3 T5「待确认」vs R12.7「2026-11-29 已拍板」；R12.7「命令注入 lockstep 帧流」vs `lockstep-networking/spec.md:12`「MUST NOT 独立注入」）**：主 spec 契约与 R12.7 拍板结论**并非已统一口径**，本 change 不裁决、不改写规则条文，边界按主 spec 契约表述且**不依赖联机侧口径裁决**（联机侧口径仍未裁决）；**交规格门由人拍板**（`WC3-MELEE-RULES.md` §14 第 2 条，`critic` 规格门 R7）。口径本身（用户「可玩入口闭环接线」+「完整 OpenSpec」）已明确、不重开议题。
- **AI 训练目标 FNV 键与 `unit_def:0` producer 的 tier / 定义校验命中**：由 apply 阶段 CPU 回归实证（Risks 第 1 条）；若判需调整，回到人拍板、注明日期与依据、不静默改 `w3-core`。
- 上述两项均**不改变本 change 的 specs / 方案 / 任务拆分**（本地夹具窗口接线范围由 C9 直接锁定），故按 `openspec instructions design` 允许登记为 deferrable、拍板前不动代码。
