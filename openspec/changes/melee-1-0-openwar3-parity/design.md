# Design

## Context

在 `mint27-01` 上以 1.27a 全量真实导出数据运行 `lan_melee` 后，四个实测缺口（右键采集无响应、主基地无农民训练、命令卡空槽被误读为英雄装备栏、开局金木人口全 0）暴露出「内核完整、交互与真值接线最小化闭环」的系统性差距。本设计的 motivation 见 `proposal.md - Why`，行为契约见 `specs/` 下五个 delta。

盘点结论（三份只读调研报告 `reference-researcher` / `openwar3-archaeologist` / `source-analysis-researcher` 交叉核对）：

| 业务模块 | 本项目现状 | `openwar3` (`f66d2830`) 完整度 | 关键锚 |
|---|---|---|---|
| 开局经济 / 人口 / 维护费 | 最小化闭环：`PlayerEconomy::default()` 全 0，`initialize_player_economy()` 仅投影人口 | 完整：脚本 `MeleeStartingResources` + 无脚本回退 | `crates/w3-core/src/sim_match_player_economy.rs:36-48`；`openwar3/src/render/mapViewer.ts:5076` |
| 右键采集金 / 木往返 | 缺失：`ContextAction` 仅 Attack/Move；LAN 未注入 `local_mine` | 完整：`SimOrder`/`WorkerState` 往返与特化 | `crates/w3-client/src/input.rs:856-861`；`openwar3/src/sim/world.ts:29490,29860` |
| 主基地训练 / 命令卡 / 热键 | 最小化闭环：`1xx–4xx` 编译期表，仅 Footman/Ranged，商店卡误映射 `Gather` | 完整：`Trains`/`Builds`、`Buttonpos` 冲突顺延、三套热键 | `crates/w3-client/src/melee/command_card.rs:293-321`；`openwar3/src/render/mapViewer.ts:16680` |
| 4×3 空槽 vs 六格英雄背包 | 命令卡空槽与背包分离但空槽易误读 | 完整：命令卡 `.empty` 与 2×3 背包分区 | `crates/w3-client/src/hud_skin.rs:679-729`；`crates/w3-client/src/hud.rs:1880-1898` |
| 训练队列 / 取消 / 建造 / 升级 / 科技 | 内核完整、UI 未接 | 完整：授权侧校验 + 队列 + 退款 | `crates/w3-core/src/sim_match_world.rs:532-554`；`openwar3/src/game/authority.ts:1346,1443` |
| 移动 / 寻路 / 编队 / 战斗 / 技能 | 内核完整；技能 HUD 只读投影 | 完整：`SPELL_HANDLERS` ~300 条 + `SpellApi` | `crates/w3-core/src/ability_semantics.rs:1-11`；`openwar3/src/sim/spells.ts:1696` |
| 四族真值分类 | `w3-app` 按导出 `race`/`isbldg`/`Aroo` 分类；客户端仍编译期常量 | 完整：对象数据分层 + race 字段 | `crates/w3-app/src/real_melee.rs:15-26`；`openwar3/src/data/objectData.ts:750` |
| 物品 / 商店 / 野怪 / 中立建筑 | 内核完整、客户端仅只读文本 | 完整：地面 / 携带物品、商店、野怪 leash、中立施法 | `crates/w3-core/src/item_shop.rs:1-17`；`openwar3/src/sim/world.ts:1165,32686` |
| 迷雾 / 隐身 | 内核完整且为权威态（R10.5） | 完整三态位图，但架构冲突（见 R2） | `crates/w3-core/src/fog_of_war.rs:1-17`；`openwar3/src/sim/vision.ts:23,267` |
| AI / JASS VM | 内核完整 | 完整：MeleeAi + Computer+、JASS 解释器 | `crates/w3-core/src/ai_decision_pass.rs:1-28`；`crates/w3-core/src/jass_vm.rs:1-21`；`openwar3/src/ai/index.ts:131` |
| 联机 / relay / 回放 / 确定性 | 完整（lockstep + `W3N1`） | 完整但 host 权威架构不兼容（见 R1） | `crates/w3-net/src/frame.rs:1-19`；`openwar3/docs/multiplayer.md:15` |

归纳：本项目 `w3-core` / `w3-net` 基础完备，**1.0 收口主要缺口集中在开局经济真值、资源点订单与采集往返、真值驱动命令卡与四族交互接线**；其余模块以「内核已有、UI 未接或真值未注入」为主。

## 截图对照补充（openwar3 demoscreens vs 本项目 VM 实测）

对照 `openwar3/public/demoscreens/game1.avif`（人族基地 / 兵营训练中）、`game2.avif`（多英雄团战 / 雪地）与本项目 `lan_melee` 实测截图 `vb-screen3.png`（已解码为 PNG 便于比对），补充识别出下列「最小化闭环 / 未实现」表现层功能：

| 视觉项 | `openwar3` 截图 | 本项目现状 | 归因与补充能力 |
|---|---|---|---|
| 顶栏控件 | `Quests` / `Menu(F10)` / `Allies(F11)` / `Chat(F12)`、昼夜时钟 `04:45`/`00:15`、维护费 `Low Upkeep`、金 / 木 / 人口 | 仅金 / 木 / 人口三个数字，其余全缺 | `melee-hud-chrome`；`crates/w3-client/src/hud_skin.rs:324-383` |
| 英雄头像列 | 左侧带等级 5 / 6 的英雄头像与血蓝条 | 缺失 | `melee-hud-chrome`；R6 / R13.5 |
| 小地图 | 彩色地形 + 探索遮罩 + 单位 / 建筑 / 资源点标记 + 按钮 | 暗色栅格底图，缺视野遮罩与标记 | `melee-hud-chrome`；R10.5 权威雾只读投影 |
| 英雄面板 | 肖像 + HP/MP（967/1000、390/390）+ 技能网格 + 独立 `Inventory` 六格（图标 / 数量） | 命令卡空槽被误读为装备格；英雄技能 / 背包未成面板 | `hero-inventory-and-abilities`；`crates/w3-client/src/hud.rs:1880-1898` 仅只读文本 |
| 训练进度 / 队列 | `Training (22s)` 进度条 + 队列 `4 5 6 7` | 缺失 | `hero-inventory-and-abilities`；R4.1 / R13.1 |
| 命令卡图标 / 禁用态 | 4×3 真实图标 + 热键角标 + 冷却 / 资源不足禁用 | 蓝色空槽 + 少量热键字母 | `melee-presentation-parity`；`crates/w3-client/src/hud_skin.rs:679-729` |
| 单位状态视觉 | 绿血条、选中绿圈、英雄等级徽章与蓝条、建筑血条 | 2.5px 队伍色点遍布全场 + 选中框 + 血条，缺蓝条 / 等级 / 绿圈 | `melee-presentation-parity`；`crates/w3-client/src/hud.rs:1608` |
| 地表与地图 | 草地 / 泥土 / 雪地混合，多地图切换 | 单一暗褐色泥土平铺，仅 EchoIsles 一张地图导出 | `melee-presentation-parity`；`tileset_dir` 仅指向 LordaeronSummer |
| 战斗反馈 | 技能光环、弹道、命中粒子、施法特效 | 无特效投影 | `melee-presentation-parity`（只读投影，不进哈希） |

上述均属 S1 / S3 / S4 / R3.2 / R4.1 / R6 / R7 / R10.5 / R13.x 的 1.0 范围，不改 S1–S6 / N1–N6；不追求像素级美术对齐（见 Non-Goals），但必须补齐可辨识的玩法信息与交互闭环。

## Goals / Non-Goals

**Goals:**
- 达成 S1–S6 的真实可玩闭环，消除四个实测 bug 及同源的最小化闭环模块。
- 以 `openwar3` 的完整设计为参照，用 Rust 重写等价逻辑（不复制 TS），保持 `w3-core` 唯一状态所有权与 ADR 0002 确定性。
- 数值真值全部运行时读本机合法导出表或拍板规则文档，不冻结编译期常量（ADR 0004）。

**Non-Goals:**
- 不引入 `openwar3` 的 host 单模拟权威、60Hz 全量快照下发与「Determinism not required for sync」。
- 不做 N1–N6（自定义地图、战役、Mod API、官方战网等）。
- 本轮不实现纯视觉像素级对齐的美术打磨；FDF / 皮肤 / CJK 维持既有只读派生口径。

## Decisions

### D1 开局经济真值通道（R3.1 / R3.2 / R3.4；[已核] 开局 500 金 / 150 木与 R3.2 维护费三档 0% / 30% / 60% 及阈值；`[待核]` 维护费在 1.27a 导出表中的列映射 → 谁：`sim-owner` + `content-owner`，用什么：`local_data/tables/**` 与 `Units/MiscGame.txt`，怎么消：第一 / 二批前核对登记，缺列则按 R3.2 已核阈值经真值注入落地、回到人拍板）

在 `FrozenDefinitions` 增加可选开局经济真值段，经 `w3-content` 解析、`w3-app` 注入、`w3-core` 帧零初始化 `PlayerEconomy` 的 gold / lumber / supply_used / supply_cap 与维护费档位，并同步进入 FNV-1a 状态哈希与快照（ADR 0002）。开局黄金 **500** / 木材 **150** 已由用户 2027-01-02 拍板采用 1.27a 原版实测值并写回 `WC3-MELEE-RULES.md` R3.1（§14 第 2 条），经真值注入通路落地、**不冻结编译期常量**（ADR 0004）。
- 备选 A：直接写死 500 金 / 150 木 → 否决（ADR 0004 / 无导出列支撑）。
- 备选 B：完全由地图 `war3map.j` 的 `MeleeStartingResources` 驱动（照 `openwar3`）→ 当前 `w3-export` 不解析地图 JASS 脚本，作为后续 JASS VM 接线方向，不阻塞本轮。
- 确定性影响：新增字段入哈希与快照，三版本号同步 bump、golden hash 重取，`cargo test -p w3-core --test determinism` 必过。

### D2 右键资源点采集与往返权威态（R1.4 / R3.3；[已核] 机制）

客户端 `ContextAction` 增加资源点拾取分支：选中工人且右键命中金矿 / 树木时分别发 `Gather` / `HarvestLumber`，绑定真实实体（LAN 装配注入 `local_mine` 及附近树实体）。`w3-core` 完善 `Gather` / `HarvestLumber` 的趋近、采集、携载、送回、入账状态机与金矿储金，参考 `openwar3/src/sim/world.ts:29490,29860` 的状态划分，全部 `SimFixed` 整数帧实现。金矿 / 树木 / 建筑在 `Move` 生成中继续按 R1.4 过滤。
- 备选 A：仅修 `G` 键绑定 `local_mine` → 否决（不解决右键与树木）。
- 备选 B：沿用 `w3-client` 表现层维护携木量 → 否决（违反唯一状态所有者 / ADR 0002）。
- 确定性影响：采集往返状态入哈希与快照，回归须构造缺陷态验证改坏验红（`CODEBUDDY.md` §5）。

### D3 真值驱动命令卡与空槽 / 背包分离（R13.1–R13.3；`[待核]` 键位与 `Buttonpos` 真值 → 谁：`client-owner`，用什么：`CommandStrings.txt` / `HumanUnitStrings.txt` / `CustomKeys.txt` 与本机导出表，怎么消：第三批前实测核对，缺列按 R13.1 登记参考缺口并回到人拍板）

`CommandCatalog` 由 `FrozenDefinitions` 中的 `Trains` / `Builds` / `Buttonpos` / 热键派生（替代 `command_card_targets.rs:92-137` 的 `1xx–4xx` 常量表）；格位按 `Buttonpos` 偏好 + 稳定顺序冲突顺延，超 12 丢弃；主基地提供农民训练，商店卡修正 `Gather` 误映射。4×3 空槽画禁用态，六格英雄背包保持独立区域表现层只读。命令卡与热键不进权威状态（ADR 0002）。
- 备选 A：在 `Producer` 卡补一个硬编码农民按钮 → 否决（四族真值不可持续，违反 ADR 0004）。
- 备选 B：将英雄 6 格装备栏画进命令卡空槽 → 否决（语义错位，违反 R13.1 / R7）。

### D4 四族业务闭环分批接线（S3 / R2 / R4.1 / R6–R10）

内核已有能力按「开局经济+采集 → 命令卡+四族生产/建造/科技 → 英雄技能/物品/商店/野怪/中立 → 迷雾隐身/AI/JASS 收口」分批接入真实入口；技能语义对照 `openwar3/src/sim/spells.ts:1696` 的 `SPELL_HANDLERS` / `SpellApi` 注册表用 Rust 重写；`[待核]` 数值 → 谁：`sim-owner`，用什么：本机 `AbilityData.slk` / `UnitBalance.slk` / `MiscGame.txt`，怎么消：第四批前逐项注入并登记，缺项标参考缺口回人拍板，不冻结。迷雾保持 `w3-core` 权威态进哈希（R10.5），不采纳 `openwar3` 按接收者裁剪。
- 备选 A：一次全量重写全部模块 → 否决（规格锁定、确定性回归与 golden hash 风险不可控）。
- 备选 B：照搬 `W3AndroidEngine`（AGPLv3）Java 语义 → 否决（参考优先级低于 `openwar3`，AGPLv3 组合风险）。

### D5 完整 HUD chrome 与英雄面板（截图对照；[已核] 截图；`[待核]` 图标与热键真值 → 谁：`client-owner`，用什么：`local_data/textures/UI` / `fdf_dir` / `fonts_dir` 实测映射，怎么消：第三批前核对图标槽与热键映射并登记，缺项按 R13.1 回人拍板）

参照 `openwar3/src/ui/hud.ts:80,510,1570,2460` 与 `openwar3/src/render/mapViewer.ts:16680,16725` 的分区结构，用 Rust 补齐顶栏菜单 / 时钟 / 维护费 / 英雄头像列、小地图视野遮罩与标记、英雄肖像 / 双条 / 技能网格 / 六格背包与训练进度条；所有数据从只读快照派生，不进权威状态与哈希（ADR 0002）。删去 `crates/w3-client/src/hud.rs:1608` 对全场单位绘制 2.5px 队伍色点的行为，改为仅选中 / 调试态显示。
- 备选 A：仅把空槽补上图标不建独立英雄面板 → 否决（与 `openwar3` 截图及 R7 / R13.5 语义不符，仍混淆命令卡与背包）。
- 备选 B：把英雄装备格 / 训练进度写入权威状态 → 否决（违反 ADR 0002 唯一状态所有者与只读表现边界）。

### D6 地表混合与只读战斗表现（截图对照；`[待核]` 多地图 tileset 真值 → 谁：`content-owner` + `client-owner`，用什么：`w3-export` 对多地图导出与 `local_data/textures/TerrainArt` 实测，怎么消：第三批前核对各地图 tileset 集合并登记，缺项按 R10.1 回人拍板）

依据导出地图的地形数据混合多 tileset 贴图（草 / 泥土 / 雪地），按地图切换地表集合；命令卡加载本机合法 UI PNG 图标与热键 / 禁用态，单位显示血条、绿圈、英雄等级与蓝条，并从只读快照 / 事实事件投影光环与弹道反馈（R6 / R10.5 / R13.1 / R13.6）。不追求像素级视觉对齐与粒子美术复刻。
- 备选 A：继续单色泥土平铺 + 全场色点 → 否决（与真实截图差距大、掩蔽单位辨识）。
- 备选 B：把视觉特效状态纳入哈希与回放 → 否决（ADR 0002 要求表现层只读派生）。

## 参考项目对照

命中矩阵 T4（主参考 `openwar3`）、T7（`openwar3` 工程实践）、T1/T6 守 ADR 0002/0005。固定提交 `f66d2830`（MIT，`UPSTREAM.md:15,46`）；本地工作树 HEAD 已前进至 `9eea70c3`，下表所有 `openwar3` 行号锚均以 `git show f66d2830:<path>` 实测为准，不采信新提交行号漂移。

| 借鉴项 | 参考项目与路径锚 | 借鉴什么 | 明确不借鉴 / 理由 |
|---|---|---|---|
| 开局资源与人口 | `openwar3/src/render/mapViewer.ts:5076`、`openwar3/src/game/authority.ts:650`、`openwar3/src/data/gameplayConstants.ts:1050` | `MeleeStartingResources` 入口顺序与资源/人口/维护费槽位 | 上游代码中 750/500 金、200/150 木等常量本身 `[已核]`（可打开上述锚核对），但作为本项目数值真值已由用户 2027-01-02 拍板 500 金 / 150 木并写回 R3.1（不再是 `[待核]`）；其它数值仍读本机导出表（ADR 0004） |
| 采集往返 | `openwar3/src/sim/world.ts:29490,29860`、`openwar3/src/sim/world.ts:1531` | `SimOrder` / `WorkerState` 选矿/伐木→携载→送回→维护费入账状态机；不死 / 暗夜特化结构 | TS 浮点与事件钩子实现；须 `SimFixed` 重写并入哈希 / 快照（ADR 0002） |
| 训练与生产 | `openwar3/src/game/authority.ts:1346,1443`、`openwar3/src/sim/world.ts:7451` | 数据驱动队列、资源/食物/科技校验、取消退款 | `GameAuthority` 宿主侧结构；本项目权威态只在 `w3-core` |
| 命令卡与热键 | `openwar3/src/render/mapViewer.ts:16680,16725`、`openwar3/src/data/hotkeys.ts:32` | 4×3 格位、`Buttonpos` 冲突顺延、超 12 丢弃、legacy/grid/custom 热键、空槽与 2×3 背包分区 | DOM / Manila 渲染；空槽不得复用为英雄装备栏 |
| 战斗与技能 | `openwar3/src/sim/spells.ts:36,1696`、`openwar3/src/data/abilities.ts:666,1630` | `SPELL_HANDLERS` / `SpellApi` 注册表、`KNOWN_ABILITIES` / `ALIAS_TARGETS` 分派、波次与目标允许 | 不复制 TS 源文件；按 ADR 0001 用 Rust 重写等价逻辑 |
| AI / 物品 / 野怪 / 中立 / 迷雾 / JASS | `openwar3/src/ai/index.ts:131`、`openwar3/src/ai/casting.ts:497`、`openwar3/src/sim/world.ts:32686`、`openwar3/src/sim/vision.ts:23,267`、`openwar3/src/jass/interpreter.ts:409,529` | 不作弊 AI 分层、物品槽 / 商店货架 / 野怪 leash、视野三态位图、JASS 解释器分层 | `docs/*.md` 自述实测结论 `[待核]`（谁：`reference-researcher`；用什么：本机 1.27a 客户端与 `w3-export` 实测；怎么消：逐项核对并登记，不替代真窗口人工验收）；迷雾按接收者裁剪不采纳（R10.5 要求权威态进哈希）；JASS VM 须守 ADR 0002 无墙钟 / 无浮点权威态 |
| 联机与回放 | `openwar3/src/game/replay.ts:44,292`、`openwar3/src/game/replayHash.ts:13`、`openwar3/docs/multiplayer.md:15` | 命令漏斗、重连 / 快照、回放收集与逐游戏秒状态校验的工程实践 | **不采纳** host 单模拟权威 + 60Hz 全量快照下发与「Determinism not required for sync」（ADR 0002 / 0005） |

合规边界：仅触及 MIT 的 `openwar3`（与 GPLv3 单向兼容），允许用 Rust 重写等价逻辑、不复制源文件、不引入依赖 / 子模块；未触及 AGPLv3 的 `W3AndroidEngine` 与 `vera20k` Section 7；`openwar3` 的 README / docs 自述结论不冒充本项目已验证事实。参考缺口：① 无 lockstep / 跨平台确定性方案（T1/T6 仍需 ADR 0002/0005 与 `vera20k`）；② 无面向 Rust `SimFixed` 的 JASS VM 权威态 / 快照契约；③ 1.27a MPQ 与 openwar3 1.30.4/CASC 主路径差异 `[待核]`（谁：`asset-pipeline`；用什么：本机 `/public/war3-1.27a` 四归档与 `w3-export` 实测；怎么消：在实施第一 / 三批前核对导出表列可得性并登记结论，不据上游 1.30.4 口径推断）。

## Risks / Trade-offs

- **导出表缺开局金木列** → 500 金 / 150 木已由用户 2027-01-02 拍板并写回 `WC3-MELEE-RULES.md` R3.1，经真值注入落地；后续若发现地图脚本 `MeleeStartingResources` 覆盖规则，按 §14 第 2 条回到人拍板，不静默改写。
- **三版本号 bump 与 golden hash 重取** → 每批落地必须同步 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 并重取 golden hash，确认 `cargo test -p w3-core --test determinism` 全绿；跨版本回放兼容性按既有 ADR 0002 口径处理。
- **命令卡真值列缺失** → 若 1.27a 导出表无 `Buttonpos` / `Trains` 完整列，按 `UPSTREAM.md` 触发时机登记「参考缺口」并回到人拍板，不静默回落硬编码四族表。
- **软件渲染性能** → 当前 VM 3D 加速关闭、llvmpipe 导致 `catch-up limit exceeded`；可另行开启 VirtualBox 3D 加速改善验收体验，不影响确定性契约。

## Migration Plan

1. 开局金木真值（500 金 / 150 木）与四批范围已于 2027-01-02 拍板；由 `critic` 审规格门并由人批准（回填指纹）。
2. 分四批实施（每批独立 commit、独立确定性门禁与回归反向验证；保持用户 2027-01-02 拍板的四批范围，截图对照补充项并入第三 / 四批，与 `tasks.md` 第 2–6 组顺序一致）：
   - 第一批（tasks 2）：开局经济真值（R3.1 / R3.2 / R3.4）
   - 第二批（tasks 3）：采集订单与往返（R1.4 / R3.3）
   - 第三批（tasks 4 + 6）：真值驱动命令卡、顶栏 chrome（时钟 / 维护费 / 菜单 / 英雄头像列）、小地图视野遮罩与标记、英雄面板（肖像 / 双条 / 技能 / 六格背包 / 训练进度）、地表混合与单位状态视觉（R4.1 / R6 / R7 / R10.5 / R13.x）
   - 第四批（tasks 5）：四族交互 / 物品 / 野怪 / 中立 / 迷雾 / AI / JASS 收口与只读战斗表现反馈（S3–S6 / R6.1 / R6.4 / R10.5）
3. 每批后由 `port-doc-syncer` 与 `analysis-doc-syncer` 分别同步 `docs/porting/openwar3/` 与 `docs/analysis/**`，`critic` 代码门复跑 `cargo fmt --all -- --check` 与 `python tools/scripts/verify_all.py`。
4. 真窗口人工验收与 CI 双平台由人工执行，AI 不代签。

## Open Questions

无。规格门两项待确认已于 2027-01-02 由用户拍板：① 开局金木采用 1.27a 原版实测 **500 金 / 150 木**并写入 `WC3-MELEE-RULES.md` R3.1；② 按本节 Migration Plan 四批推进。实施期发现的新 `[待核]` 真值缺口按 `UPSTREAM.md` 触发时机登记并回到人拍板，不静默定稿。
