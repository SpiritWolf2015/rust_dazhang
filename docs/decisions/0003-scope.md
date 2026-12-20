# ADR 0003：项目范围与分期（Melee 优先）

- **状态**：Accepted（2026-11-14 部分修订：战争迷雾 / 隐身纳入 1.0；2026-11-25 部分修订：明确长期目标为像素级复刻 War3、引入 clean-room 反编译证据流程试点；2026-11-27 部分修订：p18 承接「机制全量 + 三版本号 9→10 全套契约」，见文末「修订记录」）
- **日期**：2026-11-07（决策）/ 2026-11-14（修订）
- **相关**：[ADR 0001](0001-license.md)、[ADR 0002](0002-determinism.md)；`README.md` 范围表

## 背景（Context）

目标是"用 Rust 复刻经典 RTS"，但"复刻"可以指从 Melee 对战一直到含 JASS 自定义地图的完整生态，后者规模远超小团队可交付范围。三个参考项目恰好都在这条线上留了空白：

- `vera20k`：完整复刻 `gamemd.exe` 的 RA2 玩法与联机，但全部绑死 RA2 数据 / 资产 / 2D 渲染，无可移植的游戏逻辑抽象层。
- `godot_warcraft3`：有成熟的 WC3 资产 / 数据管线（MPQ → SLK JSON → BLP/MDX → 地图 JSON），但触发器 / JASS 列为远期 `N∞`（`docs/roadmap/NEXT.md:35`），联机未实现。
- `rts_kernel_cs`：纯 C# 模拟内核契约与移动 / 寻路语义，但明确"网络通信、完整移动规则、战斗、经济、技能等仍有待开发"（`README.md:7`），且不承诺跨平台确定性。

结论：**三者都没有 JASS / 触发器 VM，也都没有可直接搬用的 WC3 战斗 / 经济 / 技能实现**。第一版必须主动收缩范围，否则会卡在最大的空白上。

## 决策（Decision）

### 目标

第一版交付：**确定性模拟内核 + 命令帧同步联机 + Melee 对战**（不含自定义地图脚本）。玩法、数据与资产兼容性以"玩家自备正版经典客户端"为前提（合规边界见 [ADR 0001](0001-license.md) 与 `README.md` 免责声明）。

### 分期

| 阶段 | 交付 | 状态 |
|---|---|---|
| P0 | 定点数、整数帧、实体 ID、命令队列、状态哈希、快照、三类确定性验收 | **已完成**（commit `d7a4e19`） |
| P1 | 读 `godot_warcraft3` 导出的 `slk-exported/` 与 `map-parsed/` JSON，加载一张地图的地形与摆放；**过渡期不写 Rust 原生 MPQ / SLK / MDX 解析器** | **已完成**（归档 `2026-11-07-p1-content-import`） |
| P2 | 模拟竖切：选中 → 移动 → 攻击；移植八方向寻路、动态障碍、朝向 / 坡度、群体编队语义，并换成 [ADR 0002](0002-determinism.md) 的定点数学 | **已完成**（归档 `2026-11-08-p2-simulation-vertical-slice`；坐标契约见 [ADR 0004](0004-frozen-coordinates.md)） |
| P3 | wgpu 3D 渲染：glTF / MDX 骨骼动画、高度场地形、队伍色、粒子 / 挂点（转换规格取自 `godot_warcraft3/docs/design/asset-convert/`） | **已完成并归档**（归档 `2026-11-08-p3-wgpu-3d-renderer`，主 `3d-rendering` spec 已更新） |
| P4 | 移植 lockstep + UDP 可靠层 + 自建 lobby / relay；双客户端同图对战、逐帧 checksum 对比 | **已完成并归档**（归档 `2026-11-08-p4-lockstep-networking`；双客户端逐帧哈希一致，真实 UDP 双进程实机验收通过，主 `lockstep-networking` spec 已更新） |
| P5 | 技能 / 英雄 / 物品 / 科技 / 经济 / 采集 / 建造 / 生产 / 胜负（契约参考 `RTS_ABILITY_SYSTEM.md` 的三层模板 + 效果组合） | **已完成并归档**（commit `d9f5321`，13/13 tasks，已 push；归档 `2026-11-09-p5-gameplay-systems`，主 `gameplay-systems` spec 已建立） |
| P6 | 可玩客户端集成层（交互 / UI / 固定 30 Hz 步进 / 联机 session 接入）：复用既有 `winit 0.30` + `wgpu 30` + `w3-render`，补齐输入→命令、HUD、交互相机与本地 / 联机共用呈现管线；**集成收尾，不新增玩法阶段**（见 change `p6-playable-client`） | **已完成并归档**（归档 `2026-11-10-p6-playable-client`，主 `playable-client` spec 已建立；54/55 tasks，9.9 归档已执行；commit `f5c0555` 已 push） |

### 明确不做（第一版）

- **不引入通用游戏引擎（Bevy 等）**：其 ECS 自动并行调度、异步系统完成顺序与 `f32` / `f64` `Transform` 会与 [ADR 0002](0002-determinism.md) 的整数帧、稳定 `EntityId` / 命令排序、定点权威状态（禁止浮点进入权威状态 / 快照 / 状态哈希）直接冲突；可玩客户端复用既有 `winit 0.30` + `wgpu 30` + `w3-render`，至多加一个轻量 UI 依赖（见 change `p6-playable-client` 的 D1）。
- **JASS / wtg 触发器 VM、自定义地图、战役与过场**：三者皆无实现，属独立大工程；须单独立项后再开 ADR。
- 战争迷雾 / 隐身反隐体系：后续单独机制，不挤进第一版。（**本条已被 2026-11-14 修订 supersede**：1.0 改为纳入，见文末「修订记录」；原文保留以存决策历史。）
- Mod API、配置热更新、跨版本存档迁移、跨运行时（.NET / Godot）兼容。
- 与官方战网 / BNET 兼容；联机只走自建 lobby / relay。
- Godot 宿主、GDScript、Node 场景树；本项目为 Rust + wgpu / winit 自研。
- 原生 `gamemd.exe` 的 Event 线格式（那是 `vera20k` 的 RA2 协议，不复用）。
- 任何暴雪资产的提交或分发。

### 规模与帧率

- P0–P2 以 **10 名玩家 / 300 活跃单位**为验证规模（沿用 `rts_kernel_cs` 的保守起点，`RTS_KERNEL.md:14`）。
- **20,000 单位 / 30 玩家**是 `vera20k` 展示的远期规模目标，**不在第一版承诺**；若要提升，需按 [ADR 0002](0002-determinism.md) 复核点重新做性能与确定性验证，并评估 data-oriented 改造。
- 逻辑帧率 **30 Hz** 已由 ADR 0002 冻结；变更需新 ADR + 全量重放验证。
- 地图 / 单位上限等由内容数据决定，不硬编码进内核。

### 合规

沿用 `godot_warcraft3` 与 `vera20k` 一致的模型：仓库只提交工具与解析代码；MPQ 及其派生文件（含导出的 SLK / 地图 JSON、PNG / GLB / 音效）一律不入库；运行时按 `config.toml` 的本机路径读取。项目名 `rust_dazhang` 为原创通用词，`README.md` 带免责声明。

## 备选方案（Alternatives considered）

| 方案 | 结论 | 理由 |
|---|---|---|
| 第一版即完整复刻（含 JASS / 自定义地图 / 战役） | 否决 | 三个上游都没做触发器 VM；WC3 的 3D + JASS 复杂度显著高于 RA2 2D，范围不可控。 |
| 直接 fork `vera20k` 改造成 WC3 | 否决 | 165 万行中约 97% 绑死 RA2（gamemd 地址、INI、SHP/VXL、2D 渲染、retail 校验），且 GPLv3 附加条款随之进入。 |
| 继续用 Godot 宿主 | 否决 | 目标已定为 Rust 自研引擎；Godot 项目只作为格式规格与导出数据来源。 |
| 先写全套 Rust 原生格式解析器 | 暂缓 | P1 先读现成导出 JSON 让核心跑通，站稳后再逐个替换——这是三个项目之间唯一现成可对接的数据接口。 |

## 后果（Consequences）

**正面**：范围可交付、每阶段有明确验收；P0 已建立确定性基线；合规边界清晰；三个上游各取所长而不背其技术债。

**负面 / 需明确接受**：

- 第一版**不能运行原作自定义地图**，与"完整复刻 WC3"存在明显差距；需在 `README.md` 与对外表述中如实说明。
- P1 依赖 `godot_warcraft3` 的导出 JSON 作为外部输入，其 schema 变化会影响本项目；该依赖须在 P1 记录版本与本地路径（`docs/references/UPSTREAM.md`，待补）。
- 远期规模目标与 30 Hz 帧率存在潜在冲突，提升规模前必须复核。
- JASS 一旦启动，需要单独的方法论（脚本 VM、原生函数支持矩阵），不能靠现有内核契约推导。

## 复核点

- 用户或贡献者要求自定义地图 / 战役支持；
- 规模目标提升至 20,000 单位或玩家数超过 10；
- `godot_warcraft3` 导出格式变化，或决定自研解析器；
- 决定引入战争迷雾、JASS 或跨版本存档（**「决定引入战争迷雾」一项已于 2026-11-14 触发并完成复核**，见下「修订记录」）。

## 修订记录

### 2026-11-14：战争迷雾 / 隐身纳入 1.0（用户拍板）

- **触发**：上述复核点「决定引入战争迷雾」。用户 2026-11-14 拍板把战争迷雾 / 隐身纳入项目 1.0 范围；1.0 业务规则单一权威为 `docs/references/WC3-MELEE-RULES.md` §0（S3「4 种族功能做完」需暗夜夜间隐身 / 昼夜 R10 / R2，§0.3 T2）。
- **决议**：上节「明确不做」中「战争迷雾 / 隐身反隐体系：后续单独机制，不挤进第一版」一条自本修订起被 supersede，改为**纳入 1.0**；其余「明确不做」条目（JASS / wtg VM、自定义地图、战役、Mod API、官方战网、Godot 宿主等）**不变**。原文保留不删，以存决策历史。
- **约束（承 §决策 / ADR 0002）**：迷雾 / 视野 MUST 为**表现层只读派生**，MUST NOT 进入权威状态 / 状态哈希 / 快照；`w3-core` 零改动、不新增权威状态字段、`SNAPSHOT_VERSION`（当前 3）不变。这与 P8 路线图 `docs/roadmap/P8-human-orc-melee.md` P8.5e「迷雾 MUST NOT 进权威状态 / 哈希 / 快照」一致。
- **范围澄清（同日，一并记录）**：用户再澄清 1.0「局域网联机对战」含「真人 VS AI 敌人玩家」，AI 玩家全部功能属 1.0 必做，「不做单机对战」收敛为仅不做纯本地单机对局形态；`openspec/config.yaml` 的「第一版范围之外」清单相应移除迷雾 / 隐身。1.0 范围口径以 `WC3-MELEE-RULES.md` §0 为准，本 ADR 只记「为什么决定」。
- **未变**：30 Hz 整数帧、10 名玩家 / 300 活跃单位验证规模、零资产边界、自建 lobby / relay、其余复核点均沿用原决策。

### 2026-11-25：明确长期目标为像素级复刻 War3，1.0 为短期目标（用户拍板）

- **触发**：用户 2026-11-25 明确拍板：本项目最终目标是「像素级复刻 War3」，1.0（局域网联机 Melee 对战）只是短期目标。此前「是否引入 REA / 反编译工作流验证 War3」讨论的结论为不引入，四条理由之一是「目标错配」（认为 1.0 是功能正确性目标、不是像素对齐）；用户以该长期目标质疑此条。重估结论：「目标错配」一条在**长期呈现层对齐**口径下**不再成立，应予撤回**——反编译 / 抓帧对齐的水面绘制顺序、透明排序、遮挡剔除、粒子、动画混合、原版 UI 观感，确实与「像素级复刻」对位。但「不引入反编译 / REA 整套工作流」的**结论整体不翻盘**，理由改由**当前阶段 + 合规姿态 + 可复现门禁 + 已有更高信噪比的替代路径**支撑，不再以「最终目标不是像素级」为依据。
- **决议**：
  - 「目标」与分期表的 **1.0 范围不变**：第一版仍为确定性模拟内核 + 命令帧同步联机 + Melee 对战（含真人 VS AI 玩家、回放、四族、道具、野怪、中立建筑、战争迷雾 / 隐身），业务规则单一权威仍为 `docs/references/WC3-MELEE-RULES.md` §0。
  - **新增长期方向**：项目最终目标为「像素级复刻 War3」，含呈现层像素对齐（绘制顺序、透明排序、遮挡剔除、粒子、动画混合、原版 UI 观感）；1.0 是达成该目标前的短期里程碑，不是目标上限。
  - 「明确不做（第一版）」与「合规」两节既有条目**全部不变**：JASS / 触发器 VM、自定义地图、战役、官方战网、任何暴雪资产的提交或分发仍不做；MPQ 及其派生文件仍一律不入库，运行时按 `config.toml` 本机路径读取。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - 长期目标属呈现层对齐，MUST NOT 解释为放宽 [ADR 0001](0001-license.md) 合规边界：工具合规 ≠ 用法合规 ≠ 产物可入库；反编译 / 抓帧若将来引入，产物 MUST 为只读 / 离线 / 本机 / 不入库，且不得进入任何仓库 artifact。
  - [ADR 0002](0002-determinism.md) 确定性门禁不变：表现层仍为只读派生，不得进入权威状态 / 状态哈希 / 快照；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 不因本修订 bump；状态哈希、golden hash、determinism 验收口径不变。反编译产出的是「视觉 oracle」，不是 ADR 0002 要求的「可冻结、机器可判、可进 CI 的业务逻辑 oracle」，只能用于离屏 / 人眼对照。
- **呈现层对齐的既定路径（本修订不新增工具链）**：本机正版客户端导出资产（`godot_warcraft3` 管线，见分期表 P3）+ `crates/w3-render` 离屏 `render_headless_rgba` / `render_headless_rgba_with_textures` 像素对照 + 真窗口人工验收 + 五个只读参考项目。反编译 / REA 整套工作流**截至本修订仍未引入**；若将来确需，须先按本 ADR 复核点单独立项、走规格门并由人拍板试点边界。
- **复核点补充**：「决定引入反编译 / 抓帧 / REA 类逆向流程」或「决定把像素级复刻拆分为独立阶段 ADR」时，须重新评估本 ADR 与 ADR 0001 / ADR 0002 的边界；本条仅记于本节，不改动正文「## 复核点」清单。
- **流程说明**：本修订属纯文档 / 规则改动、目标与方向已清楚，按 `CODEBUDDY.md` §9「目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门」显式声明省略 OpenSpec 规格门，不新建 change、不成文四件套。
- **未变**：30 Hz 整数帧、10 名玩家 / 300 活跃单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、其余复核点。

### 2026-11-25（第二次修订）：引入 clean-room 反编译证据流程试点（用户拍板）

- **触发**：用户 2026-11-25 明确「已决定本项目引入反编译 War3 的工作流」，并选择「ADR 修订 + 形态 A 试点」。同日第一次修订（见上一小节）明文写「反编译 / REA 整套工作流截至本修订仍未引入」，本次拍板推翻该状态；按「由人拍板的修订记录承接」，以本小节承接状态翻转，第一次修订原文一字不改、不静默改写。
- **决议**：
  - 新增「呈现层证据流程」作为长期目标（像素级复刻 War3）的承接手段：以 clean-room 方式从 WC3 原生二进制取得**行为规格**（绘制顺序、透明排序、遮挡剔除、粒子、动画播放混合、UI 观感等呈现层行为），用于呈现层像素对齐；明确这是**视觉 oracle / 行为规格**，不是可编译进项目的代码，也不是 [ADR 0002](0002-determinism.md) 口径的业务逻辑 oracle。
  - 形态 A 试点：`craft-anything`（MIT OR Apache-2.0）作为**本机外部工具**（CLI / MCP）运行，不入库 / 不复制代码 / 不作为 crate 依赖 / 不登记 `NOTICE.md`；反编译产物（伪 C、调用图、行为规格、证据记录）存**仓库外本机证据目录**，生产侧与消费侧只通过主仓库只读文档交接。
  - 消费侧沿用既有呈现层路径：`crates/w3-render` 离屏 `render_headless_rgba` / `render_headless_rgba_with_textures` + ViewImage + 真窗口人工验收作视觉 oracle。该外部工具无 MPQ / BLP / MDX / SLK 专用解析器，WC3 资产与数据表仍以 `godot_warcraft3` 导出管线为准。
  - 试点先限**单个呈现特性**，具体特性选择由后续试点 change 的规格门拍板；按「工作流改进先试点再固化」，验证闭环后再决定是否推广，本修订不固化任何模板 / 规则。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - [ADR 0001](0001-license.md)：零资产入库、MPQ 及其派生文件不入库、不复制上游代码、不绕过 EULA / DRM / 登录 / 反作弊；仅用于用户合法自备的经典客户端，`README.md` 免责声明继续有效。反编译产物一律「只读 / 离线 / 本机 / 不入库 / 不随发行物分发」。
  - [ADR 0002](0002-determinism.md)：反编译证据 MUST NOT 进入权威状态 / 状态哈希 / 快照 / golden hash / determinism 验收 / CI 门禁；不因本修订 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`；`w3-core` 零改动；表现层仍为只读派生。
  - 1.0 范围、分期表、「明确不做（第一版）」清单、业务规则单一权威 `docs/references/WC3-MELEE-RULES.md` §0 全部不变。
- **复核点补充**：「决定引入外部逆向工具的代码 / 依赖 / 接入 CI」时，MUST 回到 [ADR 0001](0001-license.md) 复核点重新评估许可证兼容性并登记 `NOTICE.md`；本条仅记于本节，不改动正文「## 复核点」清单。
- **流程说明**：本修订属纯文档 / 规则改动，按 `CODEBUDDY.md` §9「目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门」显式声明省略 OpenSpec 规格门，如实声明、不冒充已过规格门；批准依据为用户 2026-11-25 `AskUserQuestion` 明确拍板，非 AI self-approve、非沉默授权。本修订不新建 change、不成文四件套、不 archive、不写 `status: approved` / 指纹到任何 decision-memo；`verify_all.py` 门禁不可省。p15 试点 change 的四件套成文属后续独立任务。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、其余复核点。

### 2026-11-26（第三次修订）：把 clean-room 一手明文数据取证范围正式扩到业务规则机制性结论（用户拍板）

- **触发**：用户已拍板引入 clean-room 反编译 / 一手数据取证流程（本 ADR 第二次修订、`p15-presentation-evidence-workflow` 形态 A 试点、`p16-reverse-engineering-workflow` 流程说明文档），但此前所有产出都停在「流程规范 / 证据脚本 / 文档」，**一行游戏代码没动**；用户明确不满并要求「真改 `w3-core`」，授权「规格门 → 真改 `w3-core`」走完整 `CODEBUDDY.md §9` 串联。2026-11-26 已产出两份**仓库外**证据台账（事实源为用户合法自备经典客户端经 `godot_warcraft3` 导出的**明文** JASS（`common.j` / `Blizzard.j`）与 MiscGame / MiscData / SLK 导出表），并已按 `docs/references/WC3-MELEE-RULES.md §14` 第 2 条拍板把 R6.5「满级英雄参与经验分摊」写进规则文档（commit `9f2d3e7`，§15 有该行）。第二次修订明文「试点先限**单个呈现特性**」（`:116`），本次把取证范围正式扩到**业务规则机制性结论**，属范围变更；按「由人拍板的修订记录承接」，以本小节承接范围扩展，第二次修订原文一字不改、不静默改写。
- **决议**：
  - 取证范围从「单个呈现特性 / 视觉 oracle」正式扩到「业务规则机制性结论」：把一手明文数据核对出的 `R-x.y` **机制结构 / 布尔开关 / 公式族**（R6.1 经验 / R6.3 复活 / R6.5 分摊 / R7.4 售卖 / R8.5 leash / R5.3 克制矩阵等）落进 `crates/w3-core` 的需求规格，由 change `p17-melee-mechanism-alignment` 承接成文、规格门批准后由 `sim-owner` 在 apply 阶段落代码。ADR 记「为什么决定」、OpenSpec 记「系统该做什么」（`CODEBUDDY.md §8`），两者不互相替代。
  - **只落机制结构、不冻结真值**：具体数值一律 `[待核]`、用合成占位值表达、不冻结进权威定义（`docs/references/WC3-MELEE-RULES.md:353` 附录「核实约定」、`:374-391` 附录「参考缺口与防误用清单」、ADR 0001 / ADR 0004）；不写本机绝对路径、原版具体数值 / 字段名 / rawcode / 技能名；参考项目只作机制锚 / 方法论，不作 WC3 数值事实源。
  - 证据台账（仓库外 / 人工确认项 / 行号可能漂移）与明文一手数据一律留本机仓库外、不入库、不分发、不冒充「已入库 / 已逐行核验」。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - [ADR 0001](0001-license.md)：仓库不含任何暴雪资产 / MPQ 派生数据 / 反编译产物；不复制上游代码、不绕过 EULA / DRM / 登录 / 反作弊；仅用于用户合法自备的经典客户端，`README.md` 免责声明继续有效；产物一律「只读 / 离线 / 本机 / 不入库 / 不随发行物分发」。
  - [ADR 0002](0002-determinism.md)：`SimFixed` Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION`（当前 9）定义的快照四处同步、单 LCG、表现层只读派生不反写；**证据 MUST NOT 进入权威状态 / 状态哈希 / 快照 / golden hash / determinism 验收 / CI 门禁**；若最终实现动了权威状态字段集合，MUST 四处同步（`compute_state_hash` / `capture_snapshot` / `restore_snapshot` / `first_difference`）+ 跑 `cargo test -p w3-core --test determinism` + 反向验证（改坏验红）。本修订不因扩范围放宽确定性门禁、不 bump 三版本号、不新增 `GameplayCommandKind`。
  - **1.0 范围不变**：S1–S6 / N1–N6、分期表、「明确不做（第一版）」清单、业务规则单一权威 `docs/references/WC3-MELEE-RULES.md §0` 全部不变；长期目标为像素级复刻 War3、1.0 为短期目标的口径不变（2026-11-25 第一次修订）。**不因取证范围扩展放宽 ADR 0001 / ADR 0002 的任何红线**。
- **复核点补充**：「决定引入外部逆向工具的代码 / 依赖 / 接入 CI」「决定把取证范围再扩到原版数值真值冻结」时，MUST 回到 [ADR 0001](0001-license.md) 复核点重新评估许可证兼容性与零资产边界、并按 [ADR 0002](0002-determinism.md) 重走确定性门禁；本条仅记于本节，不改动正文「## 复核点」清单。
- **流程说明**：本修订属纯文档 / 规则改动、目标与方向已清楚，按 **`CODEBUDDY.md` §9**「目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门」显式声明省略 OpenSpec 规格门，如实声明、不冒充已过规格门；该省略条款的出处是 **§9（Subagent 工作流 / 规格门串联）**，不是 §8（OpenSpec 四件套成文顺序与一致性），此前两次修订易踩此引用坑，本小节明确订正。批准依据为用户 2026-11-26 明确授权（仓库外证据 / 人工确认项），非 AI self-approve、非沉默授权。本修订本身不新建 change、不成文四件套、不 archive、不写 `status: approved` / 指纹到任何 decision-memo；`verify_all.py` 门禁不可省。p17 change 的四件套成文与规格门（用户已授权「规格门 → 真改 `w3-core`」，走完整 §9 串联：参考对照报告 → 四件套 → 规格门由人拍板 → apply 落代码 → 代码门 → 提交）属后续独立流程、由人拍板，与本修订省略规格门不冲突。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、五个只读参考项目矩阵、其余复核点。

### 2026-11-27（第四次修订）：p18 承接「机制全量 + 三版本号 9→10 全套契约」（用户拍板）

- **触发**：第三次修订（`:125-138`，尤其 `:134`）明文「本修订不因扩范围放宽确定性门禁、不 bump 三版本号、不新增 `GameplayCommandKind`」，是当时 change `p17-melee-mechanism-alignment`「最小可验收闭环」的范围边界。用户 2026-11-27 明确拍板三项：① 新 change `p18-full-melee-mechanisms` 范围＝「机制全量 + 文档订正」、不是原版数值真值冻结，所有数值 `[待核]` + 合成占位；② `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 的 9→10 全套 bump 由 p18 独占承接（p13 不再单独 bump）；③ 本轮终点＝规格门批准 + 锁定指纹，apply 落 `crates/` 是后续独立会话。这三点把 p17 顺延的机制全量（改权威状态字段集合）与三版本号 bump 正式纳入范围，属范围变更；按「由人拍板的修订记录承接」，以本小节承接，第三次修订原文一字不改、不静默改写。
- **决议**：
  - p18 承接 p17 顺延清单：三类经验机制运行时接线、R6.3 买活半血无蓝、R6.1 经验阈值分档表、R5.3 攻击类型 × 护甲类型克制矩阵、R7.4 回购价公式、R8.5 野怪三级 leash，以及 p17 代码门 R1 / R2 / R4 / R5 / R6 / R7 六项文档 / 测试订正；业务规则需求源仍为 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y`（ADR 记「为什么决定」、OpenSpec 记「系统该做什么」，`CODEBUDDY.md §8`）。
  - **bump 9→10 是遵循门禁、不是放宽红线**：按 [ADR 0002](0002-determinism.md)，新增权威状态字段 MUST 四处同步（`compute_state_hash` / `first_difference` / `capture_snapshot` / `restore_snapshot`）进 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的 v10 快照、golden hash 如实重取、旧 v9 快照 / 回放按 `UnsupportedVersion` / `SimVersionMismatch` 明确拒绝、`cargo test -p w3-core --test determinism` 重跑 + `CODEBUDDY.md §5` 反向验证（改坏验红）；按 [ADR 0005](0005-protobuf-payload.md) §3，`w3net.proto` 只追加 tag / `reserved 14 to 32` 保持、payload 双向穷尽映射、relay 版本拒绝、canonical 往返、CI 双平台生成代码字节一致（待人工 / VM）。这是**收紧并履行**既有确定性门禁，不是放宽。
  - **是否新增 `GameplayCommandKind`** 仍为 p18 规格门待确认项、不臆造；若新增则连带 proto tag / relay / canonical 全套，不旁路 ADR 0005 §3。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - [ADR 0001](0001-license.md)：零资产入库、MPQ 及派生文件不入库、不复制上游代码、不绕 EULA / DRM / 登录 / 反作弊；仅用于用户合法自备经典客户端，`README.md` 免责声明继续有效；仓库外一手明文数据只作机制锚、不入库 / 不分发 / 不冒充已核验，产物一律「只读 / 离线 / 本机 / 不入库 / 不随发行物分发」，证据 MUST NOT 进权威状态 / 状态哈希 / 快照 / golden hash / determinism 验收 / CI 门禁。
  - [ADR 0002](0002-determinism.md)：`SimFixed` Q47.16、30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 顺序、FNV-1a 状态哈希、单 LCG、表现层只读派生不反写全部不变；表现层证据仍不进权威状态。
  - **1.0 范围 S1–S6 / N1–N6、「明确不做（第一版）」清单、业务规则单一权威 `docs/references/WC3-MELEE-RULES.md §0`、五个只读参考项目矩阵（`WarsmashModEngine` AGPLv3 只借语义、`ConcordRTS` GPL-3.0-only 不作 WC3 事实来源）、长期目标「像素级复刻 War3」且 1.0 为短期目标的口径（2026-11-25 第一次修订）全部不变**；不因本次范围变更放宽 ADR 0001 / ADR 0002 的任何红线，不因 bump 声称跨平台确定性已达成（macOS / ARM64 / 其它 rustc / Debian 侧逐字节比对仍待 VM / 人工）。
- **复核点补充**：「决定把取证范围再扩到原版数值真值冻结」时，MUST 回到 [ADR 0001](0001-license.md) 复核点重新评估零资产边界、并按 [ADR 0002](0002-determinism.md) 重走确定性门禁；本条仅记于本节，不改动正文「## 复核点」清单。
- **流程说明**：本修订属纯文档 / 规则改动、目标与方向已清楚，按 **`CODEBUDDY.md` §9**「目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门」显式声明省略 OpenSpec 规格门，如实声明、不冒充已过规格门；该省略条款出处是 §9（Subagent 工作流 / 规格门串联）、不是 §8（OpenSpec 四件套成文顺序与一致性），沿用第三次修订 `:137` 的订正。批准依据为用户 2026-11-27 本会话三项明确拍板，非 AI self-approve、非沉默授权。本修订本身不新建 change、不成文四件套、不 archive、不写 `status: approved` / 指纹到任何 decision-memo；`verify_all.py` 门禁不可省。p18 change 的四件套成文与规格门（由人拍板）属后续独立流程，与本修订省略规格门不冲突。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、五个只读参考项目矩阵、其余复核点。

### 2026-11-28（第五次修订）：bump 归属前提翻转与 p13 承接 10→11 全套（用户拍板）

- **触发**：第四次修订（`:140-153`，尤其 `:142`）明文「`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 的 9→10 全套 bump 由 p18 独占承接（p13 不再单独 bump）」，其语境**严格限定 9→10 这一跃迁**——p18 已完成 9→10 全套、三版本号权威值曾为 10，该条不构成对后续版本跃迁的永久禁止。用户 2026-11-28 经 `AskUserQuestion` 明确拍板：p13 承接 **10→11 全套**（详见 `openspec/changes/p13-ability-full-roster/decision-memo.md`「## apply 拍板与规格重审登记」与「## apply 执行登记」）。前提翻转按「由人拍板的修订记录承接」以本小节承接状态变更；**第四次修订 `:142` 原文一字不改、不静默改写**（ADR「只追加、不改写」体例），亦不改文件头部「状态」行、前四次修订原文与 `WC3-MELEE-RULES.md` 任何条文。本小节亦为 `critic` 规格门重审 residual R4 的兑现记录。
- **决议**：
  - p13 承接 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 10→11 全套（三版本号权威值 11 / 11 / 11），含全仓消费者同步、旧 v10 快照 / 回放 / 包 / relay 明确拒绝、`w3net.proto` 仅追加 `PROTOCOL_VERSION` 11 修订注释（tag 65 未使用、无新增命令变体）、golden hash 按 v11 如实重取、ADR 0002 / 0005 复核记录；属**遵循** ADR 0002 §6-7 与 ADR 0005 §3 门禁、非放宽红线。
  - **范围 N1–N6 不做、尤其 N5 JASS / wtg 触发器 VM 不变**：S1–S6 / N1–N6、分期表、「明确不做（第一版）」清单、业务规则单一权威 `docs/references/WC3-MELEE-RULES.md §0`、五个只读参考项目矩阵、长期目标「像素级复刻 War3」且 1.0 为短期目标的口径全部不变；本修订只订正 bump 归属语境、不新增 / 不扩大 1.0 范围。
- **红线不变（承 ADR 0001 / ADR 0002）**：零资产入库、MPQ 及派生文件不入库、不复制上游代码、不绕 EULA / DRM / 登录 / 反作弊；技能清单常量表席位为合成结构占位、不冒充经典具名技能、不含导出真值 / 四字符 rawcode / 数值，数值一律 `[待核]` 合成占位、不冻结原版真值。`SimFixed` Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的 v11 快照四处同步、单 LCG、表现层只读派生不反写全部不变；不因 bump 声称跨平台 / 双平台确定性已达成（Debian 12 / macOS / ARM64 / 其它 rustc 逐字节比对仍待 VM / 人工）。
- **流程说明**：本修订属纯文档 / 规则改动、目标与方向已清楚，按 **`CODEBUDDY.md` §9**「目标与方向已清楚的小改动、纯文档 / 规则改动可显式声明省略规格门」显式声明省略 OpenSpec 规格门，如实声明、不冒充已过规格门；该省略条款出处是 §9（Subagent 工作流 / 规格门串联）、不是 §8（OpenSpec 四件套成文顺序与一致性），沿用第四次修订 `:152` 的订正。批准依据为用户 2026-11-28 `AskUserQuestion` 明确拍板，非 AI self-approve、非沉默授权。本修订本身不新建 change、不成文四件套、不 archive、不写 `status: approved` / 指纹到任何 decision-memo；`verify_all.py` 门禁不可省。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、其余复核点。

### 2026-12-03（第六次修订）：自研原生 MPQ / SLK / BLP / MDX 导出管线承接复核点（用户拍板）

- **触发**：正文「## 复核点」`:81`「`godot_warcraft3` 导出格式变化，或决定自研解析器」由 change `native-mpq-yaml-export` 触发；分期表 `:28`「P1 过渡期不写 Rust 原生 MPQ / SLK / MDX 解析器」与备选方案 `:64`「先写全套 Rust 原生格式解析器：暂缓」两条过渡期前提随之翻转。按惯例**只追加修订记录、不改正文**：`:28` / `:64` 原文、文件头「状态」行与前五次修订原文一字不改、保留以存决策历史。
- **决议**：
  - 新建离线 crate `crates/w3-export/`（B1–B4 已实施）：纯读玩家本机经典客户端 MPQ 字节，自研 MPQ v1 解包、SYLK / txt 表、地图、BLP1→PNG、MDX→glTF、音效与 Huffman / IMA ADPCM / baseline JPEG 解码，零新增运行时依赖、不依赖 `w3-core`、不运行 war3 游戏、不调用 Windows API / DLL；Linux 只要能读到 MPQ 即可导出。
  - 读取层磁盘表与 16 张必需表 / fixture / 生成脚本产物切可注释 YAML（`serde_yml`），派生 PNG / glTF / 音效与地图产物一律落 git 排除的 `local_data/`；彻底不依赖上游 Node 导出工具链。B5 为文档收口与归档前置。
  - ADR 记「为什么决定」、OpenSpec 记「系统该做什么」（`CODEBUDDY.md §8`）；本修订只记前提翻转与承接关系，不代替 `native-mpq-yaml-export` 的四件套与 delta spec。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - [ADR 0001](0001-license.md)：仓库不含暴雪资产、不含 MPQ 派生 JSON / PNG / GLB / 音效；导出数据留玩家本机、由 gitignored `config.toml` 提供路径；五个只读参考项目只作格式规格与方法论参考、不复制代码；同一用户自有设备间复制不是对第三方分发、不放宽零资产边界。
  - [ADR 0002](0002-determinism.md)：导出器属离线工具，`w3-core` 零改动、不新增权威状态字段；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 保持 17、golden hash `0xdefcd1bb1abd39b1` 不重取；表现层只读派生不反写、证据不进状态哈希 / 快照 / determinism 验收 / CI 门禁。
  - 1.0 范围 S1–S6 / N1–N6、「明确不做（第一版）」清单、业务规则单一权威 `docs/references/WC3-MELEE-RULES.md §0`、五个只读参考项目矩阵、长期目标「像素级复刻 War3」且 1.0 为短期目标的口径全部不变。
- **流程说明**：本修订**不**属「纯文档改动省略规格门」的小改动——它由已过规格门的 change `native-mpq-yaml-export` 的 `tasks.md` 6.4 承接，规格门已由用户 2026-12-03 会话拍板回填 `status: approved` + 指纹 `b88f0960…`（见该 change 的 `decision-memo.md`「## 规格门」）；批准依据为用户本会话明确授权执行 B5（仓库外人工确认项），非 AI self-approve、非沉默授权。本修订只追加修订记录、不新建 change、不成文四件套、不 archive、不 push；`python tools/scripts/verify_all.py` 门禁不可省。主 `openspec/specs/content-import/spec.md` 的 Purpose 同步（JSON → YAML）同批落盘，其 Requirements 的 `.json` 措辞由归档时 `specs/content-import/spec.md` 的 `## MODIFIED Requirements` 合并覆盖，本批不手动改。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、其余复核点。


### 2026-12-18（第七次修订）：完整 JASS VM + 触发器纳入 1.0（用户拍板）

- **触发**：用户 2026-12-18 经 `AskUserQuestion` 在「JASS 形态」界定上明确拍板「完整 JASS VM + 触发器」，把正文 `## 明确不做（第一版）` `:38`「JASS / wtg 触发器 VM、自定义地图、战役与过场：三者皆无实现，属独立大工程；须单独立项后再开 ADR」中的 **JASS / wtg 触发器 VM** 一项自本修订起 supersede；按惯例**只追加修订记录、不改正文与既有修订记录**。`docs/references/WC3-MELEE-RULES.md` §0.2 N5 已同步收敛、§15 登记拍板决策行。
- **决议**：
  - 完整 JASS VM + 触发器纳入 1.0：脚本运行时读玩家本机合法客户端导出的 `common.j` / `Blizzard.j` / melee AI 脚本，执行能力覆盖触发器 / 原生函数子集到完整 VM 形态；AI 决策器内部形态改为 JASS 脚本解释，覆盖 R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算）。
  - `openspec/specs/ai-player-lockstep/spec.md` 补 JASS VM 契约；`docs/roadmap/1.0-gameplay-milestones.md` 的 M6 扩为「JASS VM + 触发器 + 六类行为」、M3 扩为「四族 + 迷雾权威化」；`openspec/specs/fog-of-war/spec.md` 与 `openspec/config.yaml` context 同步。
  - ADR 记「为什么决定」、OpenSpec 记「系统该做什么」（`CODEBUDDY.md §8`）；本修订只记范围变更，不代替后续 change 的四件套与 delta spec。
- **红线不变（承 ADR 0001 / ADR 0002）**：
  - [ADR 0001](0001-license.md)：仓库不含暴雪资产、不含 MPQ 派生 JSON / PNG / GLB / 音效，JASS 脚本一律运行时读本机、不入库；`WarsmashModEngine`（AGPLv3）只借语义、不复制代码、不引入 Java / LibGDX / Netty 依赖；GPLv3 不变。
  - [ADR 0002](0002-determinism.md)：30 Hz 整数帧、`SimFixed` Q47.16、稳定命令排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照四处同步、唯一状态所有者不动；JASS VM MUST NOT 引入墙钟 / 浮点权威态 / 第二大状态所有者；迷雾权威化按 0002 复核流程四处同步 + bump；§0.3 T5「各端 `run_ai` 重算、决策不进联机 `CommandBatch`」不变。
  - **N3 自定义地图 / N4 剧情战役仍属 1.0 不做**：本次拍板只放开 JASS VM + 触发器能力，不等于开放 RPG 自定义地图 / 剧情战役形态；两者边界是否随 VM 能力重评如实登记为**待拍板**，不静默放开（不拿沉默当授权）。
- **流程说明**：本修订属 1.0 目标迭代内的范围变更，按用户 2026-12-18 拍板「按 1.0 迭代砍流程口径直接落盘权威层、不走规格门」执行（不建 OpenSpec change / 省略规格门与决策纪要 / 不跑多轮 critic）；按 `WC3-MELEE-RULES.md §14` 第 2 条注明日期与依据，且不冒充任何代码 / 权威状态 / 版本号 / golden hash 已变更。
- **未变**：10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、长期目标「像素级复刻 War3」且 1.0 为短期目标的口径、其余复核点。

### 2026-12-20（第八次修订）：完整 UI 对齐纳入 1.0 范围并新增 M8（用户拍板）

- **触发**：M0–M7 全部归档后，1.0 人工验收第 5 项「像素 / 视觉对齐」暴露 UI 差距（前置菜单为 egui 默认控件、对局 HUD 为 PNG 开孔 + 程序化色块 + 默认字体 ASCII 文案）。用户 2026-12-20 拍板「1.0版本添加完整 UI 对齐（FDF 布局解析、菜单皮肤、CJK 字体/i18n），新建change实现」，并经同会话 `AskUserQuestion` 在范围口径上拍板「正式扩 1.0 范围 + M8」（见 change `m8-full-ui-alignment` 的 `decision-memo.md` P3）。按 `WC3-MELEE-RULES.md §14` 第 2 条注明**日期（2026-12-20）与依据（用户拍板）**；按惯例**只追加修订记录、不改正文与既有修订记录行**。
- **决议**：
  - 正式把**完整 UI 对齐**（FDF 布局解析、菜单经典皮肤、CJK 字体 / i18n 上屏）纳入 **1.0 范围**并**新增 M8 里程碑**；`docs/references/WC3-MELEE-RULES.md` 的 §0 范围表述 / §13.7 现状补记 / §15 变更记录（仅追加一行）/ 附录「规则 → 实现覆盖对照」R13 行末列、`docs/roadmap/1.0-gameplay-milestones.md` 的 M8 行 / §8 进度登记与 `config.toml.example` 新增键由 `docs-owner` 同步，本 ADR 修订记录由 `spec-steward` 同步。ADR 记「为什么决定」、OpenSpec 记「系统该做什么」（`CODEBUDDY.md §8`），本修订不代替 `m8-full-ui-alignment` 的四件套与 delta spec。
  - FDF / 界面明文与本机客户端导出字体走**运行时读玩家本机合法导出、不入库**（ADR 0001 路径 A / ADR 0004）；`WarsmashModEngine`（AGPLv3）`fdfparser/` 只借 FDF / UI 格式语义、不复制代码、不引入 Java / LibGDX / Netty 依赖；字体许可证与 GPLv3 兼容性、ADR 0001 复核结论与 `NOTICE.md` 登记属人工独占（`CODEBUDDY.md §10`），AI 不代签、不臆造结论。
- **红线不变（承 ADR 0001 / ADR 0002）**：零资产入库，FDF 明文 / UI PNG / 字体 / 导出数据 / 录像样本一律不入库；`SimFixed` Q47.16、30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、唯一状态所有者与 `W3N1` 25B 头 + protobuf canonical 全部不变，表现层只读派生不反写；M8 属纯表现层 / 离线导出器、零新增权威状态字段，三版本号（当前 24）与 golden hash `0x04767bcef9797bc6` 不 bump / 不重取。**N1–N6 不放开、S1–S6 与 N1–N6 既有条文编号不改、参考项目数量仍五个、不静默纳入 C 类待拍板边界**（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7，§14 第 2 条）；长期目标「像素级复刻 War3」且 1.0 为短期目标的口径不变（2026-11-25 第一次修订）。
- **流程说明**：本修订由已过规格门的 change `m8-full-ui-alignment` 承接（规格门 `status: approved` + 指纹 `0a181fdb…` 已锁定），属玩法 change「正式扩 1.0 范围」的 ADR 侧同步；按 `openspec/config.yaml` rules 与 §14 第 5 条在 apply 收尾执行，不追溯改写归档件、不新建 change / 不成文四件套 / 不 archive / 不 push；`python tools/scripts/verify_all.py` 门禁不可省。真窗口「像素 / 视觉对齐」人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」、不标通过，远端同步由人工执行（`CODEBUDDY.md §10`）。
- **未变**：30 Hz 整数帧、10 玩家 / 300 单位验证规模、零资产边界、自建 lobby / relay、P0–P6 分期状态、其余复核点。
