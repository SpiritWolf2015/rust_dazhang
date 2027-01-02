# Proposal

## Why

在 mint27-01 上以 1.27a 真实导出数据跑起 `lan_melee` 窗口后，暴露出四个可直接复现的缺口：右键金矿 / 树木无采集响应（`crates/w3-client/src/input.rs:856-861`）、主基地命令卡只有步兵 / 火枪手无农民（`crates/w3-client/src/melee/command_card.rs:293-321`）、4×3 命令卡空槽被误认为英雄装备栏（`crates/w3-client/src/hud_skin.rs:679-729`）、开局金 / 木 / 人口全为 0（`crates/w3-core/src/gameplay.rs:1853-1866`，`initialize_player_economy()` 仅投影人口）。由此切入的全局盘点（`reference-researcher` / `openwar3-archaeologist` / `source-analysis-researcher` 三份只读报告）显示：本项目的 `w3-core` 在移动 / 战斗 / 技能 / 物品 / 野怪 / 迷雾 / AI / JASS VM / 联机 / 回放上已有完整确定性内核，但**开局经济、采集订单、命令卡与热键、四族真值入口、物品 / 商店 / 英雄 / 中性建筑交互仍停留在合成常量或最小化闭环**，尚不能直接达成 1.0 的 S1–S6 与 R3.1、R3.2、R3.3、R3.4、R4.1、R13.1–R13.3 等规则要求。

对照只读参考项目 `openwar3`（MIT，固定提交 `f66d2830`，`UPSTREAM.md` T4 主参考）：上述模块均有完整实现（开局资源 `openwar3/src/render/mapViewer.ts:5076`、采集往返 `openwar3/src/sim/world.ts:29490`、训练队列 `openwar3/src/game/authority.ts:1346`、命令卡 `openwar3/src/render/mapViewer.ts:16680`、技能注册表 `openwar3/src/sim/spells.ts:1696`、AI `openwar3/src/ai/index.ts:131`、物品 / 野怪 / 中立 / 迷雾隐身 / JASS 等），可按 ADR 0001 以其设计为参照用 Rust 重写等价逻辑、不复制源文件。本提案以四个实测 bug 为起点，规划 1.0 业务闭环收口（ADR 0002 / 0003 / 0004 / 0005；P0–P6 已归档，本次属 1.0 收口阶段）。

## What Changes

- **开局经济真值化**：新增开局金 / 木 / 人口上限与维护费的真值注入通路；开局 **500 金 / 150 木**已由用户 2027-01-02 拍板采用 1.27a 原版实测值并写回 `WC3-MELEE-RULES.md` R3.1（导出表无 `StartingGold` / `StartingLumber` 字段），经真值注入落地、不冻结进编译期常量（ADR 0004）；权威状态同步进 FNV-1a 哈希与快照（ADR 0002）。
- **资源点采集闭环**：右键点击金矿 / 树木生成 `Gather` / `HarvestLumber` 订单，LAN 装配注入本地席位金矿；完整往返（寻路→采集→携载→送回主城 / 锯木厂→入账 / 维护费）在 `w3-core` 落权威态，复用并完善既有 `LumberHarvestState` / `GameplayCommandKind::Gather|HarvestLumber`。
- **数据驱动命令卡**：以本机导出表的 `Trains` / `Builds` / `Buttonpos` / 热键真值替换 `command_card_targets.rs` 的 `1xx–4xx` 编译期表；主基地提供农民训练，商店卡不再误映射 `Gather`，4×3 命令卡空槽与六格英雄背包分离、禁用态与热键可区分；热键与命令卡为表现层只读派生。
- **四族交互接线**：将 `w3-core` / `w3-app` 已有的四族真值分类、建造 / 升级 / 科技 / 英雄技能 / 物品 / 商店 / 野怪 / 中立建筑 / 迷雾隐身能力，通过命令卡、热键与 HUD 只读投影接入真实可玩入口；按 `openwar3` 的 `SPELL_HANDLERS` / `SpellApi`、`Buttonpos` 冲突顺延、`SimOrder` 状态机与 `vision.ts` 三态位图语义用 Rust 重写设计。
- **完整 Melee HUD chrome（截图对照补充）**：补齐 `Quests / Menu(F10) / Allies(F11) / Chat(F12)` 顶栏按钮与交互、昼夜时钟、维护费档位文本、左侧英雄头像列（等级与血 / 蓝条）、小地图视野遮罩与单位 / 建筑 / 资源点标记；替换当前仅三个资源数字的顶栏与暗色点阵小地图（R3.2 / R10.5 / R13.5）。
- **英雄技能 / 背包与训练队列可视化（截图对照补充）**：补齐英雄肖像 + HP / MP 双条 + 等级、英雄技能按钮网格（图标 / 热键 / 冷却 / 禁用态）、独立六格 Inventory（物品图标与堆叠数量），以及生产建筑的 `Training (Ns)` 进度条与队列格；清除全场单位 2.5px 队伍色点干扰（R6 / R7 / R13.1 / R13.5）。
- **地表混合与只读战斗表现（截图对照补充）**：由单色泥土升级为多 tileset 地表混合（草 / 泥土 / 雪地）并按地图切换，补命令卡真实图标与禁用态、单位选中绿圈 / 英雄等级徽章 / 蓝条、技能光环与弹道等只读表现反馈；全部表现层派生不进权威状态与哈希（ADR 0002 / R10.5 / R13.1）。
- **不采纳的部分**：`openwar3` 的 host 权威 + 60Hz 全量快照下发、「Determinism not required for sync」与按接收者裁剪迷雾均不借鉴——本项目坚持 lockstep + `W3N1` 25 字节帧头 + protobuf payload（ADR 0002 / 0005）与 `w3-core` 权威迷雾网格（R10.5）。

## Capabilities

### New Capabilities
- `melee-opening-economy`: 开局黄金 / 木材 / 人口与维护费的权威初始化、真值来源与资源账本（R3.1 / R3.2 / R3.4）。
- `resource-gathering`: 金矿 / 树木右键目标拾取、订单生成与工人采集送回的权威往返闭环（R3.1 / R3.3 / R1.4）。
- `data-driven-command-card`: 由导出真值驱动的 4×3 命令卡、热键、禁用态、空槽与六格英雄背包分离（R13.1 / R13.2 / R13.3）。
- `melee-hud-chrome`: 顶栏菜单 / 时钟 / 维护费档位 / 英雄头像列与小地图视野遮罩及标记（R3.2 / R10.5 / R13.5）。
- `hero-inventory-and-abilities`: 英雄肖像、HP / MP 双条、等级、技能按钮网格、六格物品背包与生产训练进度 / 队列可视化（R6 / R7 / R13.5）。
- `melee-presentation-parity`: 多 tileset 地表混合、命令卡图标与热键 / 禁用态、单位状态视觉与只读战斗表现（R10.5 / R13.1）。

### Modified Capabilities
- `melee-match`: 开局经济与资源点采集纳入 Melee 对局权威状态、哈希与快照（R3.x / R4.1）。
- `rts-command-hud`: 顶栏资源 / 人口显示、命令卡与英雄背包分区、四族生产与技能交互入口（R13.x / R6 / R7）。
- `wc3-viewport-parity`: 追加地表混合与战斗表现维持视口 / 相机只读约束（ADDED，不改既有需求；R10.5 / R13.1）。

## Impact

- 触及 `crates/w3-core/`（权威经济、采集订单 / 状态、哈希、快照、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套同步与 golden hash 重取）、`crates/w3-content/`（开局与命令卡真值列解析）、`crates/w3-app/`（真值注入）、`crates/w3-client/`（输入 / 命令卡 / HUD）、必要时 `crates/w3-net/`（协议版本）。
- 确定性门禁（ADR 0002 / `CODEBUDDY.md` §5）：任何新增权威状态 MUST 同时进入状态哈希与快照，`cargo test -p w3-core --test determinism` 与回归反向验证（改坏验红）不可省；命令卡 / 热键 / FDF / CJK 文案保持表现层只读派生，不进哈希。
- 资产与法律（ADR 0001 / 0004）：参考 `openwar3` 仅借鉴设计、用 Rust 重写等价逻辑，不复制 TS 源文件、不引入依赖 / 子模块；仓库不含暴雪资产与 MPQ 派生数据，数值真值运行时读本机合法导出表。
- 1.0 范围（ADR 0003 / `WC3-MELEE-RULES.md` §0）：服务 S1–S6，不做 N1–N6；真窗口人工验收与 CI 双平台仍归人工，不代签。
