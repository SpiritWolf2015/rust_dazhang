# 上游参考项目（只读）

本文件固定五个只读参考项目的**本地路径、提交与用途**。它们不是本仓库的子模块，代码不进入本仓库；借鉴边界见 [ADR 0001](../decisions/0001-license.md)、[ADR 0003](../decisions/0003-scope.md) 与 `NOTICE.md`。

> **区分**：本目录另有 [`WC3-MELEE-RULES.md`](WC3-MELEE-RULES.md)——那是本项目**自己整理的 WC3 对战业务规则基线**（1.0 范围与 `R-x.y` 规则编号），**不是上游参考项目**。玩法实现 / review / 单测引用该文的规则编号；参考项目对照仍按本文件的「按任务类型的强制参考矩阵」执行。两者互补：`reference-researcher` 查「参考项目怎么做」，业务规则文档定「系统该做什么」（`CODEBUDDY.md` §9）。

## 固定参考版本

| 项目 | 本地路径 | 固定提交 | 上游 | 许可证 |
|---|---|---|---|---|
| `vera20k` | `D:/gzcData/learn/projects/rust/open_rts/vera20k/` | `305ea3a75` | https://github.com/YuriPlanet/vera20k | GPLv3 + Section 7 附加条款 |
| `godot_warcraft3` | `D:/gzcData/learn/projects/rust/open_rts/godot_warcraft3/` | `18b7a70` | https://github.com/LiGameAcademy/godot_warcraft3 | MIT |
| `rts_kernel_cs` | `D:/gzcData/learn/projects/rust/open_rts/rts_kernel_cs/` | `edb8790` | https://github.com/LiGameAcademy/rts_kernel_cs | MIT |
| `W3AndroidEngine` | `D:/gzcData/learn/projects/rust/open_rts/W3AndroidEngine/` | `99a61a06` | https://github.com/nikoltu/W3AndroidEngine.git | AGPLv3 |
| `openwar3` | `D:/gzcData/learn/projects/rust/open_rts/openwar3/` | `f66d2830` | https://github.com/elevchyt/openwar3.git | MIT |

`godot_warcraft3` 与 `rts_kernel_cs` 是 2026-11-07 记录时的本地 HEAD；`vera20k` 已于 2026-11-17 升级复核后更新（见下「2026-11-17 升级复核」小节）；`openwar3` 是 2026-12-18 准入复核时记录的本地 HEAD（末次提交 2026-12-17，Release 0.4.50），详见下「2026-12-18 准入复核」小节；`W3AndroidEngine` 是 2026-12-30 克隆时的本地 HEAD（提交日期 2026-12-28，`v0.7.405`），替代原 `WarsmashModEngine` 席位，详见下「2027-01-01 上游替换复核」小节。这些提交仅用于定位参考；升级时显式更新本表并重新核对相关文档。

### 2026-11-17 升级复核（vera20k）

- **变更**：`vera20k` 本地 HEAD 由 `7942296fb`（2026-11-07，PR #4035）前进至 `305ea3a75a3a146f1a24cc0d6eeef0f19fa6015f`（2026-11-17，PR #4566）；旧提交是新 HEAD 的**祖先**，属正常前进、非换分支。区间含 531 个 PR、3324 文件变更。另三个参考项目 HEAD 与开头「固定参考版本」表格一致、未变动。
- **路径复核**：T1 / T6 引用的 `src/net/`（`lockstep.rs` / `reliable.rs` / `command_exchange.rs` / `event_packet.rs` 等）、`services/relay-protocol/`（`src/link/`、`src/envelope.rs`、`src/journal.rs`）、`docs/Networking.md`、`LEGAL.md`、`LICENSE-GPL`、`docs/` 在新 HEAD 下全部仍存在；矩阵 T1 / T6 条目的「具体路径」列与「各自提供什么」段中 `vera20k` 条目的引用继续有效，**无需改动**。
- **许可证复核**：`LEGAL.md` 新增 `## Code from Ares` / `## Code from Phobos` 两节（对应 `LICENSES/Ares.txt`、`docs/phobos.md`），即上游引入 Ares / Phobos 第三方代码来源；Section 7 附加条款与「只有真的复制其代码时才随之进入」的结论未变。本项目**不复制** `vera20k` 代码，按 ADR 0001 该变化**不影响本项目合规姿态**，「各自提供什么」段的结论不变。若将来按 `ADR 0001:19` 与 `vera20k` 交换代码，MUST 先按 ADR 0001 复核点重新评估新增的 Ares / Phobos 第三方代码许可兼容性；本次不涉及代码交换，仅登记。
- **相关文档核对结论**：`NOTICE.md:17`（不含提交号、借鉴内容仍成立）、`openspec/config.yaml:21`（只列项目名与许可证）、`docs/decisions/0001` / `0002` / `0003`（历史决策记录、语义结论未变）、`docs/references/WC3-MELEE-RULES.md`（2026-11-17 的 T3 / T4 / T5 只读调研未从 `vera20k` 取证）、`openspec/changes/archive/` 下含 `vera20k` 引用的归档文件（历史快照）——**均无需改动**。
- **证据锚标注**：`ADR 0001:14` 的 `README.md:142` 行号基于 2026-11-07 提交；新 HEAD `README.md` 为 154 行、行号可能偏移，但引用仍指向 `LEGAL.md` 法律声明、语义未变。按「ADR 记为什么决定、不删改原决策」保留原锚，**不据本次升级改写任何 ADR**。

### 2026-12-18 准入复核（openwar3）

用户 2026-12-18 拍板删除第五个只读参考项目 `ConcordRTS`、新增 `openwar3` 由矩阵 T7 承接（编号不重排），并同步权威层与 `docs/porting/**` 推导层。以下为只读核实的第一手事实与证据锚，不作二次推断。

- **来源与固定提交**：真实 git 仓库，上游 `https://github.com/elevchyt/openwar3.git`；本地 HEAD = `f66d2830aa7445d04331296106a581ecafc3541f`（短 `f66d2830`，2026-12-17 `Release 0.4.50`）。与现有四项目同级（`C:/open_rts/openwar3`）；固定提交见本文开头表格。
- **定位**：`README.md:1,4-8`——「A recreation of the **Warcraft III** engine in TypeScript」，零暴雪资产、运行时读取玩家自备安装，支持经典 TFT 1.17–1.31.1（推荐 1.29）；`CONTRIBUTING.md:3-5` 自述复刻 TFT 1.30.4、目标是「as close to the original game as possible」。与本项目同为 WC3 复刻，资产合规模型一致（运行时读本机合法客户端、资产不入库）。
- **许可证结论**：`LICENSE:1-3` 为 **MIT**（Copyright (c) 2026 OpenWar3）；`README.md` Legal 段「Original code, no copyrighted assets. Game files are read locally and never uploaded. Licensed under the MIT License」。MIT 与本项目 GPLv3 单向兼容；按 ADR 0001 只读参考、不复制代码、不引入依赖、不作 git 子模块即可合规，**无需走 `ADR 0001:66-73` 复核点重评**（与 AGPLv3 席位不同，2027-01-01 起该席位为 `W3AndroidEngine`）。
- **零资产边界**：`README.md:4-6`「Ships zero Blizzard assets」、Legal 段「Game files are read locally and never uploaded」；`CONTRIBUTING.md` 要求把安装目录 `Warcraft III/` 置于仓库根且 gitignore，`pnpm data:extract` 导出的 `.slk` / `.txt` / `.j` / `.fdf` 明文数据留本机仓库外、不入库（与 ADR 0001 / 本机导出数据口径一致）。
- **借鉴与 WC3 事实来源边界**：借的是**运行时读取合法客户端的 VFS / 多版本兼容（MPQ 与 CASC 双挂载）、跨平台桌面交付、联机权威与重连 / relay 房间、回放收集与状态校验、不作弊 AI、命令卡热键与 HUD 交互、子系统文档化取证方法**等工程实践；`docs/REFERENCES.md:3-5` 自述「treat references as hypotheses — verify format/behavior claims against the real game data」。**WC3 玩法 / JASS / 格式语义仍以矩阵 T3 / T4 / T5 为准，业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威**：openwar3 的实测 / 自述结论一律 `[待核]`、不得冒充本项目已验证事实，不得据其声称 ADR 0002 跨平台确定性已达成；只读、不复制代码、不引入依赖、不作 git 子模块。
- **可核验锚清单（已只读打开）**：`README.md`、`CONTRIBUTING.md`、`LICENSE`、`docs/README.md:13-88`（九组子系统文档索引）、`docs/REFERENCES.md`、`docs/wc3-data-formats.md`、`docs/casc.md`、`docs/camera.md`、`docs/multiplayer.md`、`docs/replays.md`、`docs/computer-plus.md`、`docs/melee-ai.md`、`docs/hotkeys.md`、`src/vfs/`、`src/data/`、`src/jass/`、`src/sim/`、`src/game/replay*.ts`、`src/ai/plus/`、`server/relay.mjs`、`server/rooms.mjs`、`replays-server/server.mjs`。
- **本轮同步范围**：按本文「维护」段同步 `CODEBUDDY.md`、本文、`NOTICE.md`、`README.md`、`openspec/config.yaml`（context 与 `rules.design` 措辞）、`reference-researcher` 等 agent 定义与矩阵 T7；`docs/porting/**` 推导层按「知识库文档须与代码同步更新、就地刷新正文与锚」就地更新口径；`docs/references/REVERSE-ENGINEERING-WORKFLOW.md` 的「五个只读参考项目」清单同步。
- **明确不改清单与已知限制（如实登记，不冒充已全量对齐）**：`openspec/changes/archive/**` 归档历史快照、以及 `docs/decisions/**` 中记载历史矩阵口径的原文按先例零改动、不追溯改写；归档历史件残留的 `ConcordRTS` / RA2/YR 边界措辞属**已知限制**，由后续独立 change 收口。`WarsmashModEngine` 本地 HEAD 已前进到 `74c12571`（2026-12-18），与当时的固定提交 `f9e0aeed` 的口径差沿用既有 `[待核]` 登记、不写死任一为已核（该席位已于 2027-01-01 由 `W3AndroidEngine` 取代，本条为历史登记）。历期先例：不为凑数全量改写历史文件（Q10 先例），残留措辞如实标注为已知限制。

## 各自提供什么

- **`vera20k`**：确定性 lockstep、定点数、命令队列、全状态哈希、UDP 可靠层与 relay 架构、crate 拆分与依赖纪律。其 `src/net/` 与 `services/relay-protocol` 是 P4 的设计参考；RA2 专属部分（gamemd 原生地址、INI 规则、SHP/VXL 资产、2D 等距渲染）不借鉴实现。注意其 `LEGAL.md` 附加条款：**只有真的复制其代码时**才随之进入（见 ADR 0001）。
- **`godot_warcraft3`**：WC3 数据 / 资产格式规格与合规模型。关键文档：`docs/data/PIPELINE.md`、`docs/data/WC3_ASSET_PATHS.md`、`docs/data/CONTENT_PACKS.md`、`docs/architecture/ASSET_LANES.md`、`docs/architecture/MAP_DATA.md`、`docs/design/asset-convert/`（MDX 骨骼与蒙皮、BLP、粒子 PE2、挂点拼装）。工具：`tools/mpq-extract`、`tools/slk-export`、`tools/map-parse`、`tools/asset-convert`。
- **`rts_kernel_cs`**：模拟内核契约（`docs/FRAMEWORK.md`、`docs/NAVIGATION.md`、`docs/MOVEMENT.md`）、移动 / 寻路 / 编队语义，以及游戏仓库 `docs/architecture/RTS_KERNEL.md` 的帧阶段与快照契约。注意其 `double` 数值路线与"不承诺跨平台确定性"**不被本项目采用**（见 [ADR 0002](../decisions/0002-determinism.md)）。
- **`W3AndroidEngine`**（AGPLv3，Java 17 / LibGDX 的「Warsmash Reforged」，`WarsmashModEngine` 的下游分支）：含 JASS2 解释器与触发器文法（`jassparser/`）、FDF / 界面解析（`fdfparser/`）、CASC 与 MPQ 数据源、`core/assets/abilityBehaviors/*.json` 与 `MutableObjectData.java` 的对象数据分层、相机 / 场景 / UI 格式，以及 Android / Windows / macOS 启动器。作为 JASS 文法、FDF / 地图与 UI 格式、对象数据分层与相机组织的**补充参考**（矩阵 T4 次参考；WC3 玩法 / 技能语义主参考是 `openwar3`，见「参考优先级」小节）。其许可证为 **AGPLv3**，与本项目 GPLv3 不同：只借鉴设计，**不得复制 Java 代码**、不引入依赖 / 子模块；若将来需要引入其代码，须按 [ADR 0001](../decisions/0001-license.md) 复核点重新评估许可证兼容性，不得直接并入。
- **`openwar3`**（MIT，TypeScript 的 WC3 引擎复刻，矩阵 **T4 主参考** 与 T7）：`src/sim/spells.ts` 的 `SPELL_HANDLERS` / `SpellApi` 技能语义注册表与分派、`src/data/` 的 `useSpecific` 四列路由与槽位真值、`src/ai/` 的条件逻辑与不作弊 AI 施法决策、`KNOWN_ABILITIES` / alias / 波次 / 目标允许判据，是**这段时间完整实现技能功能模块的设计来源**（用户 2027-01-01 拍板，见「参考优先级」）；另借运行时读取玩家自备合法客户端的 VFS / 多版本兼容（MPQ 与 CASC 双挂载、`.build.info` 判别）、跨平台桌面交付（Windows / Linux / macOS，Electron / Capacitor）、联机 host 权威 / 多人重连 / relay 房间与 WebRTC 信令、回放收集与逐游戏秒状态校验、命令卡热键编辑 / 控制组 / observer HUD、每子系统一份深潜文档的取证方法（`docs/README.md` / `docs/REFERENCES.md` / `docs/multiplayer.md` / `docs/replays.md` / `docs/computer-plus.md` / `docs/casc.md` / `docs/camera.md`）。按用户 2026-12-26 拍板，允许以其 MIT 实现逻辑为参照**用 Rust 重写等价功能**、不复制源文件，见 ADR 0001 同日复核记录与 `NOTICE.md`；**优先级高于 `W3AndroidEngine`**，玩法 / 技能语义冲突时以本项目的实现结构为准并回到 [`WC3-MELEE-RULES.md`](WC3-MELEE-RULES.md) 唯一权威与本机导出表数值真值（ADR 0004）：WC3 数据格式主参考仍 T3 `godot_warcraft3`、场景 HUD 主参考仍 T5；其 README / docs 的实测与自述结论一律 `[待核]`、不作本项目已验证事实，不得据其声称 ADR 0002 跨平台确定性已达成；MIT 与本项目 GPLv3 单向兼容，只读、不复制代码、不引入依赖、不作 git 子模块。准入复核与证据锚见上「2026-12-18 准入复核」小节。

## 本机游戏客户端

- 路径：`D:/soft/game/war3/1.27a`（经典 MPQ 客户端，非 Reforged/CASC）。
- 实测归档：`war3.mpq`（**注意小写 w**）、`War3x.mpq`、`War3xLocal.mpq`、`War3Patch.mpq`；**无 `Data/` 目录**，符合 `godot_warcraft3/README.md:13` 与 `PIPELINE.md:49` 的要求。
- 未发现 `War3Local.mpq`（`CONTENT_PACKS.md:29` 的覆盖顺序含它）。若 P1 的 SLK 导出出现基础单位本地化字符串缺失，先查这里。
- 跨平台注意：Windows 大小写不敏感，但 Rust 读取 MPQ / 路径时须**大小写不敏感匹配**（已写入 `config.toml.example` 注释）。

## 导出数据（仓库外，不提交）

| 目录（本机） | 内容 |
|---|---|
| `C:/open_rts/godot_warcraft3/assets/slk-exported/` | SLK 表 JSON、UnitFunc / Strings、UI txt |
| `C:/open_rts/godot_warcraft3/assets/map-parsed/<slug>/` | `summary.json`、`info.json`、`terrain.json`、`terrain-heightfield.json`、`units.json`、`doodads.json`、`strings.json` 等 |
| `C:/open_rts/godot_warcraft3/assets/asset-converted/` | PNG / GLTF / `.scn` / PathTextures / Sound |

**当前状态（2026-11-07）**：已运行 `dev-setup` 的 `slk` 与 `maps` 步骤，生成 **42 张 SLK 表**与 **Echo Isles 地图 JSON**（129×97 顶点、97 单位、2491 装饰物）。`extract` 步骤因单个 `Units/Undead/Ghoul/GhoulWarcry1.wav` 解包失败而以 exit 2 退出（上游把任何单文件失败当致命错误），但 17,490 个文件已成功写入 staging，因此用 `--only` 跳过 extract 完成导出：

```bash
cd /c/open_rts/godot_warcraft3
# 首次：install + extract（extract 会报 1 个错误，数据已写入 staging）
node tools/dev-setup.mjs --game-dir "D:/soft/game/war3/1.27a" --only install --only extract --only slk --only maps --maps echoisles
# 之后重导 SLK / 地图（跳过 extract）：
node tools/dev-setup.mjs --game-dir "D:/soft/game/war3/1.27a" --only slk --only maps --maps echoisles
```

端到端验证（本机，`w3-content/examples/load_export.rs`）：

```bash
cd /c/open_rts/rust_dazhang
cargo run -p w3-content --example load_export -- \
  "C:/open_rts/godot_warcraft3/assets/map-parsed/echoisles" \
  "C:/open_rts/godot_warcraft3/assets/slk-exported/Units/UnitBalance.json"
```

结果：`heightfield 129x97 = 12513 vertices`、`units 97`、`doodads 2491`、`UnitBalance 61 cols / 836 rows`，P1 读取器无需改动即可解析真实 schema。

这些目录里的 JSON / PNG / GLB 属于**从 MPQ 派生的资产**，一律不得提交进本仓库（`.gitignore` 已排除）；运行时通过 `config.toml` 的本机路径读取。本项目 P1 的回归测试仍用合成 fixture，不依赖真实导出文件。

## 合规

工具与解析代码入库；资产留在玩家本机；仓库不含任何暴雪资产或派生文件。五个参考项目均为只读、不复制代码；其中 `W3AndroidEngine` 为 AGPLv3，与本项目 GPLv3 组合有条件，仅作设计参考（详见「2027-01-01 上游替换复核」）。`openwar3` 为 MIT，与本项目 GPLv3 单向兼容，按 ADR 0001 只读参考、不复制代码、不引入依赖、不作 git 子模块即可合规，无需 ADR 复核点重评；其仓库零暴雪资产、游戏文件只在本机读取且不上传，`README.md` Legal 段自述「Original code, no copyrighted assets」（详见「2026-12-18 准入复核」小节）。上游依据：`godot_warcraft3/docs/data/LEGAL.md`；本项目依据：`README.md` 免责声明、[ADR 0001](../decisions/0001-license.md)。

## 按任务类型的强制参考矩阵（工作流内建）

> 本节是**工作流规则**，不是背景资料。`reference-researcher` 与各 owner 在动笔 / 动手前 MUST 按本表定位参考；`spec-steward` MUST 把对照结论写进 `design.md` 的「参考项目对照」小节；`critic` 按清单第 12 项复核。所有参考均为**只读**，路径与固定提交见本文开头表格；不复制代码（ADR 0001）。项目目标为复刻经典 WC3，参考项目是语义与格式的权威来源。**按「参考优先级」小节，`openwar3` 优先级高于 `W3AndroidEngine`**：`openwar3` 是 T4 玩法 / 技能语义主参考兼 T7 工程实践参考，**不得凭记忆或「我觉得 WC3 是这样」下结论**，WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威、数值真值仍读本机导出表（ADR 0004）。

### 任务类型 → 参考项目

| # | 任务类型 | 主参考 | 具体路径（相对项目根） | 借鉴什么 | 禁止 / 边界 | 负责 agent |
|---|---|---|---|---|---|---|
| T1 | 确定性内核 / lockstep / 状态哈希 / 命令排序 / 快照 | `vera20k` | `src/net/`、`services/relay-protocol/`、`docs/` | 定点数、命令队列、全状态哈希、帧编排、crate 拆分与依赖纪律 | RA2 专属部分（gamemd 原生地址、INI、SHP/VXL、2D 等距）不借鉴实现；GPLv3 + Section 7 附加条款**只有真的复制代码时**才进入（ADR 0001） | `sim-owner` / `net-owner` |
| T2 | 移动 / 寻路 / 编队 / 帧阶段语义 | `rts_kernel_cs` | `docs/FRAMEWORK.md`、`docs/MOVEMENT.md`、`docs/NAVIGATION.md`、`src/`、`tests/` | 移动积分、网格 A\*、编队落点、帧阶段与只读视图契约 | **`double` 数值路线与「不承诺跨平台确定性」不采用**（ADR 0002）；C# 实现不复制 | `sim-owner` / `client-owner` |
| T3 | WC3 数据格式 / SLK / 地图解析 / 资产管线 | `godot_warcraft3` | `docs/data/PIPELINE.md`、`WC3_ASSET_PATHS.md`、`CONTENT_PACKS.md`、`docs/architecture/ASSET_LANES.md`、`MAP_DATA.md`、`docs/design/asset-convert/`、`tools/mpq-extract|slk-export|map-parse|asset-convert/` | 42 张 SLK 表 schema、地图 JSON 维度、MDX 骨骼 / 蒙皮、BLP、粒子 PE2、挂点拼装、三车道（视觉 / 数据 / 地图）分工 | 资产与派生 JSON / PNG 一律不入库（ADR 0001）；Godot / GDScript 与 C# 桥接实现不复制 | `content-owner` / `asset-pipeline` |
| T4 | 玩法语义 / JASS / 技能 / 单位行为 / FDF UI / 经典规则 | **`openwar3`（主）** / `W3AndroidEngine`（补充） | `openwar3`：`src/sim/spells.ts`（`SPELL_HANDLERS` / `SpellApi` / 共享 handler / 波次与目标允许）、`src/data/{objectData,abilities}.ts`（`useSpecific` 四列路由 / `ALIAS_TARGETS` / 槽位真值）、`src/ai/{casting,index}.ts` 与 `src/ai/plus/`、`src/jass/`、`docs/wc3-data-formats.md`；`W3AndroidEngine`：`jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/*.json`、`resources/Scripts/Abilities/{Human,Orc}/`、`core/src/com/etheller/warsmash/units/manager/MutableObjectData.java`（`urac` / `arac` / `frac` / `grac` race 字段）、`resources/Scripts/melee.jui`（**JASS UI 帧定义，仅作 FDF / UI 格式参考**） | 技能语义注册表与分派 / 条件逻辑 / AI 施法 / 全量动作 × 槽位真值消费（这段时间技能功能模块的设计来源）、单位 / 科技 / 物品数据分层与 race 分类字段、JASS2 文法与 FDF / UI 格式；**Melee 初始化动作表语义不在 `W3AndroidEngine` 固定提交内**，见 `godot_warcraft3/docs/design/game/ROADMAP.md` §0 / §2-C | **优先级 `openwar3` 高于 `W3AndroidEngine`**：玩法 / 技能语义冲突时 MUST 取 `openwar3`，不得用 AGPLv3 的 Java 实现覆盖其结论；`W3AndroidEngine` 为 **AGPLv3，只借鉴设计语义、不得复制任何代码**，引入代码须按 ADR 0001 复核点重新评估；`openwar3` 为 MIT，允许用 Rust 重写等价逻辑、不复制源文件；两者结论均不作 WC3 业务规则事实来源（唯一权威 `WC3-MELEE-RULES.md`）与数值真值来源（ADR 0004） | 全体（尤其 `sim-owner` / `spec-steward`） |
| T5 | 场景装配 / 相机 / HUD / Melee 初始化 / 3D 呈现 | `godot_warcraft3` | `packages/{foundation,content,gameplay,map,rts_content}/`、`apps/game/`、`docs/design/game/{ROADMAP,GAMEPLAY_VERTICAL,HUD,COMBAT_SYSTEM,UNIT_AI,ABILITY_SYSTEM,BUILD_SYSTEM}.md`、`docs/roadmap/{NEXT,ROADMAP,CLASSIC_RULES_BASELINE,ITEMS_AND_MELEE_AI_PLAN}.md`、`docs/design/game/FACTION_UNIT_ROSTERS.md` | A→D→F→E 阶段节奏、F0–F10 人族竖切顺序、Melee Bootstrap 原生动作表、N1 / N2 / N4 收尾与第二种族最小集、U0–U3 灰盒批次与「每族两种开局 + 两种主力组合」判据、数值读 Def 不写死 | 其**原创三族**单位名 / 数值（`FACTION_UNIT_ROSTERS.md`）不是经典人族 / 兽族复刻，只借结构与批次判据；`double` 路线不采用 | `client-owner` / `spec-steward` |
| T6 | 网络传输 / UDP 可靠层 / relay 广播重传 | `vera20k` | `src/net/`、`services/relay-protocol/` | 可靠层、断线重连、帧编排、序列号与校验设计 | 本项目自有 `W3N1` 25 字节帧头与 protobuf payload 契约（ADR 0005）为准，不照搬其线格式 | `net-owner` |
| T7（`openwar3` token → `docs/porting/openwar3/`，`openwar3-archaeologist` 只读考古 / `port-doc-syncer` 落盘） | 运行时读取合法客户端的 VFS / 多版本兼容、跨平台交付、联机重连与回放、AI 与 HUD 交互工程实践 | `openwar3` | `docs/README.md`、`docs/REFERENCES.md`、`docs/wc3-data-formats.md`、`docs/casc.md`、`docs/camera.md`、`docs/multiplayer.md`、`docs/replays.md`、`docs/computer-plus.md`、`docs/melee-ai.md`、`docs/hotkeys.md`、`src/vfs/`、`src/data/`、`src/game/replay*.ts`、`src/ai/plus/`、`server/`、`replays-server/` | 运行时 VFS 与 CASC/MPQ 双挂载 / 多版本兼容口径、跨平台桌面交付、host 权威与多人重连 / relay 房间、回放收集与状态校验、不作弊 AI、命令卡热键与 observer HUD、子系统文档化取证方法（结论须标 `[待核]`、以真实游戏数据复核） | **T4 玩法 / 技能语义主参考同为 `openwar3` 且优先级高于 `W3AndroidEngine`**（见「参考优先级」小节），但 WC3 数据格式主参考仍 T3 `godot_warcraft3`、场景 HUD 主参考仍 T5；业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威、数值真值仍读本机导出表（ADR 0004）；其 README / docs 实测与自述结论不作本项目已验证事实，不得据其声称 ADR 0002 跨平台确定性已达成；MIT 与本项目 GPLv3 单向兼容，只读、不复制代码、不引入依赖、不作子模块 | `net-owner` / `client-owner` / `sim-owner` |

> **交叉参考注记**：T1 / T6 可**可选交叉参考** T7 `openwar3` 的 `docs/multiplayer.md`、`docs/replays.md`、`server/` 与 `src/game/replay*.ts` 作为联机 / 回放工程实践对照，但各自的主参考与禁止边界不变；**T4 以 `openwar3` 为玩法 / 技能语义主参考**（用户 2027-01-01 拍板，取代原 `WarsmashModEngine` 席位，`W3AndroidEngine` 退为补充），T3 数据格式与 T5 场景 HUD 的主参考仍分别是 `godot_warcraft3` 与 `godot_warcraft3`，不以 T4 结论覆盖；凡与 `WC3-MELEE-RULES.md` 的 `R-x.y` 或本机导出表数值真值冲突，一律标 `[待核]` 回到人拍板。

### 触发时机（不是「想起来才查」）

1. **提案阶段**（`spec-steward` 委派 `reference-researcher`）：凡涉及 T1–T7 的 change，MUST 在写 `design.md` 前产出「参考对照报告」——本次参考了哪个项目的哪部分、借鉴了什么、明确不借鉴什么（含许可证理由），每条结论带 `file:line` 或参考项目内可核验路径锚。
2. **成文**：`design.md` MUST 有「## 参考项目对照」小节，逐条引用报告结论；`decision-memo.md` 的承重约束若来自参考项目，锚 MUST 指向本矩阵条目或参考项目内可核验路径。
3. **实现阶段**（各 owner）：遇到玩法 / 格式 / 内核语义疑问时，MUST 先按本表定位参考再动手；不得凭记忆下结论。
4. **复审**（`critic` 清单第 12 项）：核对照是否真实、锚能否打开、是否误把 `W3AndroidEngine`（AGPLv3）代码或 `double` 路线带进来、是否把参考项目的原创设定冒充经典复刻；T4 / T7 命中时另核优先级与边界——是否按 `openwar3` 高于 `W3AndroidEngine` 取主参考、是否把 `openwar3` 的 README / docs 实测或自述结论当本项目已验证事实、是否把其实现结构冒充 WC3 玩法 / 数值 / 规则的事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）、是否误把 MIT 当作需 ADR 复核点重评的 AGPLv3 类项目。
5. **参考项目也没有答案**：如实登记「参考缺口」，回到用户拍板，不臆造。

### 维护

- `docs-owner` 维护本矩阵与 `NOTICE.md` 的参考登记；参考项目升级（固定提交变化）时按本文开头表格显式更新并重新核对相关文档。
- 新增任务类型或参考路径，MUST 同步本表、`CODEBUDDY.md` §9 与 `reference-researcher` 定义；**不允许只在某次会话里口头引用**（这正是「说一次查一次」要杜绝的）。
- 新增 / 替换参考项目时，MUST 同步「准入复核」小节（来源 / 固定提交 / 许可证 / 零资产 / 来源声明 / 借鉴与事实来源边界 / 可核验锚清单 / 明确不改清单与已知限制）、11 个文件（`CODEBUDDY.md`、`UPSTREAM.md`、`NOTICE.md`、`README.md`、六个 agent 定义共 10 个，由 `docs-owner` 落盘；加 `openspec/config.yaml` 由 `spec-steward` 同步）与矩阵任务类型，并在 `NOTICE.md` 登记许可证；优先级变动 MUST 同步「参考优先级」小节与矩阵 T4 / T7；`docs/porting/**` 推导层按「知识库文档须与代码同步更新」就地刷新口径。归档历史件残留措辞按「2027-01-01 上游替换复核」小节的不改清单如实登记为已知限制、由后续独立 change 收口，不冒充已全量对齐。

## 参考优先级（2027-01-01 用户拍板）

- 矩阵按任务类型定主参考；**同一任务类型命中多个候选时按本小节裁决**，不靠「我记得某项目是这样」下结论。
- **`openwar3` 优先级高于 `W3AndroidEngine`**。Reason: 用户 2027-01-01 拍板——这段时间完整实现技能功能模块的代码提交都参考 `openwar3` 项目源码的设计来写，`openwar3` 的 WC3 复刻完成度比 `W3AndroidEngine` 高很多。Scope: 凡 WC3 玩法 / 技能 / 单位行为 / JASS 语义与格式口径出现两项目结论冲突的 change，MUST 先取 `openwar3`，`W3AndroidEngine` 只作补充与旁证；不得用后者的 Java 实现覆盖前者结论。
- **落地方式**：矩阵 T4 主参考改为 `openwar3`（技能语义注册表 / `SPELL_HANDLERS` / 条件逻辑 / AI 施法 / 运行时数据读取），`W3AndroidEngine` 降为 JASS 文法 / FDF / 对象数据分层 / 相机与 UI 格式的**补充参考**；T7 仍登记 `openwar3` 的跨平台交付 / 联机重连 / 回放 / AI 与 HUD 交互工程实践，与 T4 共用同一项目、不新增席位（仍为五个）。
- **许可证叠加**：`openwar3` 为 MIT、与 GPLv3 单向兼容，按用户 2026-12-26 拍板允许以其实现逻辑为参照**用 Rust 重写等价功能**（ADR 0001 同日复核记录、`NOTICE.md`）；`W3AndroidEngine` 为 AGPLv3，只读语义、不复制代码，优先级低亦不改变该边界。
- **不变项**：T1 / T2 / T3 / T5 / T6 主参考各自不变；`WC3-MELEE-RULES.md` 仍是 WC3 业务规则唯一权威、玩法 change 仍 MUST 引用 `R-x.y`；数值真值仍运行时读本机导出表、不冻结进编译期常量（ADR 0004）；ADR 0002 跨平台确定性待验证项不因优先级调整而声称达成。

## 2027-01-01 上游替换复核（W3AndroidEngine 取代 WarsmashModEngine）

用户 2027-01-01 拍板删除第五席只读参考项目 `WarsmashModEngine`、替换为其下游开源项目 `W3AndroidEngine`，并调整优先级为 **`openwar3` 高于 `W3AndroidEngine`**（理由见上「参考优先级」小节）。以下为只读核实的第一手事实与证据锚，不作二次推断。

- **来源与固定提交**：真实 git 仓库，上游 `https://github.com/nikoltu/W3AndroidEngine.git`；本地 HEAD = `99a61a061def88b42ff2b8ee115851f80aaa7b80`（短 `99a61a06`，2026-12-28 `v0.7.405`）。固定提交见本文开头表格第 14 行，沿用原席位以保持既有 `UPSTREAM.md:14` 锚有效。
- **下游关系**：`README.md:45` 自述「Warsmash Reforged is a continuation of Retera's [Warsmash](https://github.com/Retera/WarsmashModEngine) engine for Windows, macOS (community-supported) and Android」，`README.md:351-353` Credits 段致谢 Retera 与 Warsmash 引擎；`README.md:16` 标注 Java 17 / JASS2 / GLSL，`README.md:14` 标注 AGPL-3.0。故 `docs/porting/` 的 `warsmash` token 与目录语义仍成立，本轮保留其名字与编号、不重排。
- **许可证结论**：根目录 `LICENSE:1-3` 为 **AGPLv3** 全文（GNU AFFERO GENERAL PUBLIC LICENSE Version 3），`README.md:14` 徽章 `Licence: AGPL-3.0`。与本项目 GPLv3 组合有条件；按 ADR 0001 **只借鉴设计语义、不复制 Java 代码、不引入依赖 / 子模块**，若将来决定引入其代码 MUST 先按 `ADR 0001:66-73` 复核点重评。与原 `WarsmashModEngine` 同为 AGPLv3，合规姿态不变。
- **零资产边界**：`README.md:19-26` IMPORTANT 段自述「This project contains no game content」、模型 / 贴图 / 声音 / 地图 / 战役只从玩家自备合法 W3 副本在运行时读取、不随 APK / 桌面构建分发；`README.md:185-186` 记录 1.29.2 及更早 MPQ（实验性）、1.30.4 / 1.31.1 CASC 与 Reforged 版本支持。与 ADR 0001 零资产模型一致，资产与派生数据仍一律不入库。
- **借鉴与 WC3 事实来源边界**：借的是 JASS2 解释器 / 触发器语法（`jassparser/`）、FDF / 界面解析（`fdfparser/`）、对象数据与技能行为结构（`core/src/com/etheller/warsmash/units/manager/MutableObjectData.java`、`core/assets/abilityBehaviors/*.json`、`resources/Scripts/Abilities/`）、CASC / MPQ 数据源、相机 / 场景 / UI 格式与 Android / 桌面启动器工程组织。**WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威，数值真值仍运行时读玩家本机合法导出表（ADR 0004）**；其 README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实，不得据其声称 ADR 0002 跨平台确定性已达成。按「参考优先级」小节，WC3 玩法 / 技能语义冲突时以 `openwar3` 为准，不用其 Java 实现覆盖 `openwar3` 结论。
- **可核验锚清单（已只读打开）**：`README.md`、`LICENSE`、`jassparser/`、`fdfparser/`、`core/assets/abilityBehaviors/`（含 `auras.json` / `Chains.json` / `Summons.json` 等）、`resources/Scripts/Abilities/{Human,Orc}/`、`resources/Scripts/melee.jui`、`core/src/com/etheller/warsmash/units/manager/MutableObjectData.java`、`core/src/com/etheller/warsmash/parsers/jass/Jass2.java`、`core/src/com/etheller/warsmash/viewer5/`、`shared/src/com/etheller/warsmash/networking/WarsmashServer.java`。
- **本轮同步范围**：按本文「维护」段同步 `CODEBUDDY.md`、本文、`NOTICE.md`、`README.md`、`docs/INDEX.md`、`openspec/config.yaml`、`docs/references/REVERSE-ENGINEERING-WORKFLOW.md`、`openspec/decision-memo.template.md`、全部 subagent 定义与矩阵 T4 / T7；`docs/porting/**` 推导层把锚根与固定提交从 `WarsmashModEngine` / `f9e0aeed` 就地切换到 `W3AndroidEngine` / `99a61a06`，保留 `warsmash` token 与目录、编号不重排。
- **明确不改清单与已知限制（如实登记，不冒充已全量对齐）**：`openspec/changes/archive/**` 归档历史快照、`openspec/changes/` 下 17 个 active change 的四件套（改任一 artifact 会触发规格锁定指纹失配、须由 `spec-steward` 重走规格门，本轮不解锁）、`docs/decisions/**` 中记载历史矩阵口径的原文、`docs/references/WC3-MELEE-RULES.md` 附录「参考项目佐证锚」（2026-11-17 历史只读取证的 `路径:行号` 证据锚）、`crates/**` 源码注释里的历史语义出处按 Q10 / 2026-12-18 先例零改动、不追溯改写，残留 `WarsmashModEngine` 措辞属**已知限制**、由后续独立 change 收口。`docs/porting/**` 的上游锚已于同日逐锚复核收口：以 `git show 99a61a061def88b42ff2b8ee115851f80aaa7b80:<path>` 对切根后的 131 个唯一锚逐项核对，按同符号自证 / 稀有标识符实测重定位 / 文档语境符号核定 / 缩写路径补全 / 历史拆分版注记五类处置，最终 127 个 `W3AndroidEngine/` 前缀锚全部可打开且含实质代码符号（`unopenable=0`、`no_code_symbol=0`），逐锚刷新表见 `docs/porting/00-索引.md`「2027-01-01 上游替换与锚迁移」；fork 拆分出的新文件（`UnitNatives.java` / `MeleeUIInput.java` / `CameraNatives.java`）与已删除的 `INFINITE_CAMERA_RATES` 均按新提交实测落位，不把旧行号硬套回旧文件。
