# Design — m8-full-ui-alignment

## Context

M1–M7 已全部归档（`docs/roadmap/1.0-gameplay-milestones.md:57`），M7 归档提交 `4813de9` 已 push、`openspec list --json` 无 active change、主 specs 56 个。M0–M7 串行收口后用户 2026-12-20 拍板「正式扩 1.0 范围 + M8」，把 1.0 人工验收第 5 项「像素 / 视觉对齐」暴露的 UI 差距立项为 M8（见 `proposal.md` Why 与 `decision-memo.md` P1–P3）。

本 change 的地基在仓库内而非从零新建：`w3-export` 已有 MPQ 解包 + SLK/txt/YAML/PNG/glTF/MDX/音效导出（`openspec/specs/native-asset-export/spec.md`），`crates/w3-client/src/real_map.rs:327` 已有按 31 个 `HUD_SKIN_SLOTS`（`:88`）运行时读本机 UI PNG 的皮肤链路，`crates/w3-client/src/menu/ui.rs` 已有只读 `MenuState` → `MenuAction` 菜单层，`crates/w3-client/src/i18n.rs:9-10` 明确「中文上屏留后续独立 change」。当前 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套 24、golden hash `0x04767bcef9797bc6`（`crates/w3-core/src/snapshot.rs:205-206` / `crates/w3-net/src/packet.rs:105` / `crates/w3-core/examples/golden_hash.rs:1004`），M6 / M7 零新增权威字段未 bump。

**本轮实测的参考缺口/事实**：本机与 Debian13 VM 的 `local_data` 零 `*.fdf` / `*.jui` / `*.toc`，`w3-export` 无 FDF / 字体导出能力，`config.toml.example` 无对应键，VM `local_data/textures/UI` 实测 1571 张真实导出 PNG。合法客户端确有 `.fdf` 明文可导出是 `openwar3`（MIT，**T7**）`CONTRIBUTING.md:31-42` 的 `[待核]` 自述结论，`UPSTREAM.md:34` 属「2026-12-18 准入复核（openwar3）」段（`:27-38`），**不是** `godot_warcraft3`（T3/T5）的 `CONTRIBUTING.md`；`godot_warcraft3` 导出管线的 `.fdf` / `.ttf` / `.otf` passthrough 与 `Fonts/` 镜像只作结构对照（`copy-passthrough.js:75-89,92`、`ASSET_LANES.md:45-49`）。`WarsmashModEngine` `fdfparser/` 是矩阵 T4 的 FDF / UI 格式语义 `[已核]` 只读参考（`UPSTREAM.md:101`、`FDF.g4:10-27,29-47,49-79,84-93,101-107,125-148`、`GameUI.java:97,133,224-240`）。`hud_skin.rs:1-5` 明确「不是通用 FDF 布局解析器」，`real_map.rs:84-88`「导出器只产 PNG；绘制层按控制台的分片裁切四张皮肤，不读取 FDF」。

因此本 change 的地基决策是「**把已有 PNG 拼图地基升级为 FDF 驱动的只读布局派生 + 菜单皮肤 + CJK 字体/i18n**」，不是重建 UI 框架或另立第二状态所有者。架构原则以 SRP / OCP / LSP / DIP / ISP / LoD / CARP 与 ADR 0002 分层边界为准：`w3-core` 唯一状态所有者、表现层只读消费、参考项目只读不复制代码。规则源为 `WC3-MELEE-RULES.md` §13 R13.1 / R13.6 / R13.7 与 §1 R1.4（`[取舍]` / `[待核]` 口径见各 Decision 末尾标注）。

> MODIFIED delta 的身份键说明：各 MODIFIED requirement 的历史 `### Requirement:` / `#### Scenario:` 标题作 OpenSpec 归档合并身份键、字面保留不代表本 change 的行为断言；行为口径一律以各 Scenario 的 THEN 与本 change 新正文为准（参照主 `openspec/specs/gameplay-systems/spec.md:10` 与 M6 / M7 归档件先例）。

## Goals / Non-Goals

**Goals:**

- 把 FDF / 界面明文与本机客户端导出字体接进自研离线导出器与运行时读取层，产出稳定的表现层只读布局投影（R13.7 / S1–S6）。
- 把前置菜单从 egui 默认控件升级为用本机导出 UI PNG + FDF 布局投影拼装的经典皮肤，保持菜单动作链路与 i18n 边界不变（R13.1 / R13.6）。
- 让中文 i18n 文案通过本机导出字体上屏，且不进日志 / 权威状态 / FNV-1a 状态哈希 / 快照 / `first_difference()`（ADR 0002 §5 / `CODEBUDDY.md §3`）。
- 就地订正 `rts-command-hud` / `playable-window-entry` 两条与拍板冲突的字体禁令，按 §14 第 2 条注明日期与依据。
- CPU 回归 + 形态①元断言 / 形态② A-B 对照反向验证，`cargo test -p w3-core --test determinism -- --nocapture` 与工作区回归全绿；实施期确需新增权威字段时才按 ADR 0002 §6-8 走全套。

**Non-Goals:**

- 不做 N1 纯本地单机对局、N2 地图编辑器、N3 自定义地图、N4 剧情战役、N5 官方战网、N6 暴雪资产入库；不静默纳入 C 类待拍板边界（R3.5 / R5.5 / R11.3 / R13.1 grid 布局支持程度 / R13.5 / R13.7，§14 第 2 条）。
- 不重建 UI 框架、不引入通用游戏引擎（Bevy 等）、不引入第二份 `RtsMatch` / 第二套呈现管线、不改 `w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView`。
- 不复制 `WarsmashModEngine`（AGPLv3）`fdfparser/` 代码、不引入 Java / LibGDX / Netty 依赖；不把 FDF 明文 / UI PNG / 字体 / 录像样本提交进仓库做 fixture（ADR 0001）。
- 不以 CPU 回归 / 离屏截图 / 同机结果代签真窗口「像素 / 视觉对齐」人工验收；不无条件 bump 三版本号。

## Decisions

### D1 FDF / 字体导出与解析分层，不并入内容读取层或内核

`w3-export` SHALL 新增从本机合法 MPQ 导出 FDF / 界面明文与本机客户端导出字体的能力（可选本机导出目录、由 gitignored 配置提供路径），解析与布局派生 SHALL 落在 `w3-content` / `w3-client` 表现层，**离线导出能力与运行时读取层分离**，MUST NOT 把 MPQ 解析并入内容读取层、MUST NOT 让 `w3-core` 反向依赖导出组件（`openspec/specs/native-asset-export/spec.md` 既有分层 / `CODEBUDDY.md §9`）。导出产物 MUST NOT 入库或随发行物分发（ADR 0001 路径 A / ADR 0004）。FDF 字段语义 / 键名 `[待核]`（R13.7 `[取舍]` / §14 第 2 条），由人工 / VM 用本机合法导出数据或原版客户端核对消除，不冻结进权威定义。

- 备选 A（被否）：把 FDF / 字体解析直接塞进 `w3-client` 菜单绘制层 —— 违反 SRP 与既有离线/运行时分层，`native-asset-export` 已有禁令。
- 备选 B（被否）：把 FDF 布局冻结成编译期常量或提交导出表 —— 违反 ADR 0001 路径 A / ADR 0004 与 §14 第 2 条。
- 备选 C（被否）：不读 FDF、仅用 PNG 拼图近似（用户拍板否决，见 `decision-memo.md` P1）。
- ADR 0002 关联 / 跨平台确定性：导出与解析全为离线 / 表现层只读整数数据，不新增权威状态字段、不扩展哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）、不引入 `f64` 权威坐标或 `HashMap` 迭代顺序；导出器在 Windows / Linux 大小写敏感差异沿用 `native-asset-export` 既有双平台导出回归口径，不新增跨平台风险。
- 架构原则：SRP（导出器只负责离线字节解包与落盘）、DIP（运行时依赖冻结定义而非本机路径常量）、CARP（复用既有 `HUD_SKIN_SLOTS` 查表与 `load_paths` 配置解析）。

### D2 FDF 布局投影为表现层只读派生，稳定序且内容身份敏感

布局投影 SHALL 自研解析框架节点 / 锚点 / 继承 / 分辨率无关布局，按稳定序产出只读矩形与皮肤槽位映射；MUST NOT 进入权威状态、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()`，MUST NOT 反写 `RtsMatch`（ADR 0002 §5 / R13.6）。布局消费 MUST 复用既有 30 Hz 整数帧累加器接缝，MUST NOT 接受 delta / 墙钟 / 渲染帧率（R13.6 / ADR 0002 §2-3）。判据 MUST 按 `CODEBUDDY.md §5` 形态①证明在缺陷态会失败、修复后通过（测试内反例元断言防恒真）。

- 备选 A（被否）：把布局矩形写进 `Snapshot` 或状态哈希以保证「可见性」 —— 引入第二份权威态、违反 ADR 0002 §5 与唯一状态所有者。
- 备选 B（被否）：用 `HashMap` 迭代 / 墙钟 / 渲染帧率决定锚点顺序 —— 破坏稳定序与跨平台确定性。
- ADR 0002 关联 / 跨平台确定性：纯整数表现层只读派生、零新增权威字段，哈希字段集合与本地对局一致、无需扩展哈希 / 快照；双平台 golden hash 比对仍归人工 / VM，不声称全平台达成。
- 架构原则：SRP（布局解析单一职责）、OCP（缺源降级为显式契约而非静默迁移）、LoD（表现层只消费 owned 投影）。

### D3 菜单皮肤只换呈现，不动只读 `MenuState` → `MenuAction` 链路

前置菜单 SHALL 用本机导出 UI PNG 与 FDF 布局投影拼装经典皮肤，替换 egui 默认控件外观；`crates/w3-client/src/menu/ui.rs` 的只读状态消费与动作产出、`crates/w3-client/src/menu/window.rs` 的 winit + egui-wgpu overlay 宿主 MUST 保持既有契约，MUST NOT 新增命令来源标记、MUST NOT 改变选族 / 颜色 / 队伍 / 血量百分比 / 地图选项字段（S1 / R13.1 / R13.6）。皮肤资源 MUST NOT 入库（ADR 0001）。

- 备选 A（被否）：为经典皮肤新写一套窗口宿主 / 事件循环 —— 与 `playable-window-entry`「不新写宿主事件循环」及 LSP 冲突。
- 备选 B（被否）：把菜单动作改成皮肤状态驱动 —— 破坏只读菜单状态与 i18n 边界，可能反写权威态。
- ADR 0002 关联 / 跨平台确定性：菜单是纯表现层、不进状态哈希 / 快照，egui 家族版本与 `default_fonts` 既有口径不变（不引入新依赖）。
- 架构原则：ISP（不扩展表现层接口）、OCP（外观替换不改动作契约）、CARP（复用既有 UI PNG 槽位与拼图绘制）。

### D4 CJK 字体与中文 i18n 走运行时本机合法导出，许可证人工核对

系统 SHALL 运行时加载玩家本机合法客户端导出字体（用户拍板，见 `decision-memo.md` P2），路径由 gitignored 本机配置提供、MUST NOT 入库、MUST NOT 冻结进编译期常量或权威定义；i18n 文案 SHALL 由 ASCII 扩为中文，MUST NOT 进入任何 `log` 记录 / 权威状态 / 状态哈希（`CODEBUDDY.md §3` / R13.6）。字体许可证与 GPLv3 兼容性、ADR 0001 复核结论 SHALL 由程序员本人核对并在 `NOTICE.md` 登记（`CODEBUDDY.md §10` 人工独占），AI MUST NOT 代签；缺字体 / 解码失败 MUST 以英文结构化 `key=value` 日志明确报告并降级到 `default_fonts` + ASCII 文案，MUST NOT 改变模拟推进。据此就地订正 `rts-command-hud`「MUST NOT 使用 MPQ 派生字体」与 `playable-window-entry`「MUST NOT 运行时读取本机字体路径」两条历史禁令（§14 第 2 条，日期 2026-12-20、依据用户拍板）；「不向仓库提交字体文件 / 导出数据不入库」红线不放宽。

- 备选 A（被否）：系统开源 OFL 字体（AI 推荐、用户未选）/ 保持 ASCII —— 见 `decision-memo.md` P2。
- 备选 B（被否）：把字体文件提交进仓库做 fixture 或随发行物分发 —— 违反 ADR 0001 / R12.6 / `CODEBUDDY.md §6`。
- ADR 0002 关联 / 跨平台确定性：字体与文案纯表现层只读、不进哈希 / 快照，不改 30 Hz 帧推进与命令稳定排序；许可证核对结论属人工责任，不据字体来源声称确定性已验证。
- 架构原则：DIP（输入 / 文案依赖冻结定义而非本机路径常量）、OCP（字体注入不改 12 格命令卡与 R1.4 过滤）、诚实边界（许可证结论不代签）。

### D5 缺源与非法格式显式降级、零资产零权威增量

系统 SHALL 在 FDF / 字体 / UI PNG 缺源或非法时以英文结构化 `key=value` 日志明确报告并逐项 / 逐槽降级到既有程序化皮肤与内置字体，既有行为逐字节不变；MUST NOT 静默伪造布局、MUST NOT panic、MUST NOT 反复应用已提交帧（ADR 0002 / `CODEBUDDY.md §3`）。表现层 MUST 只读消费权威派生、MUST NOT 反写模拟状态，零 FDF 明文 / UI PNG / 字体 / 录像样本入库（ADR 0001 / R12.6）。

- 备选 A（被否）：缺源时静默回落合成默认假装数据齐全 —— 与 `content-import` 既有「缺表显式报错」口径及显式失败红线冲突。
- 备选 B（被否）：为通过测试放宽资产扫描或提交导出样本 —— 违反 ADR 0001 / `CODEBUDDY.md §6`。
- ADR 0002 关联 / 跨平台确定性：降级只改变只读投影、哈希字段集合不变，快照往返 / 旧版本拒绝回归不因降级路径改变。
- 架构原则：OCP（版本拒绝 / 缺源降级为显式契约）、SRP（唯一状态所有者）。

### D6 ADR 0002 / 0005 契约零改动、零资产；仅实施期确有需要才走全套

`SimFixed` Q47.16、30 Hz 整数帧、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照、唯一状态所有者与 `W3N1` 25B 头 + protobuf canonical 一律不变；当前三版本号全套 24、golden hash `0x04767bcef9797bc6`。仅在实施期确需新增权威状态字段 / 改线格式时，MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，按 ADR 0002 §6-8 / ADR 0005 §3 bump 全套、旧版本明确拒绝、golden hash 两次实跑重取并写复核记录；否则按 M1 第八块 / M6 / M7「内核零改动不 bump」先例不 bump 并登记理由。

- 备选 A（被否）：无条件 bump 三版本号与重取 golden hash —— 无哈希布局变化时违反 M6 / M7 先例且牵动全仓版本断言。
- 备选 B（被否）：实施期自行放宽四件套或跳过规格门 —— `verify_all.py` 指纹失配即触发规格解锁重审（`CODEBUDDY.md §9`）。
- ADR 0002 关联 / 跨平台确定性：零新增权威字段时哈希字段集合与本地对局一致；若触发 bump，双平台逐字节比对与 macOS / ARM64 仍「待人工 / 待 VM」，不标通过。
- 架构原则：LSP（既有快照 / 命令契约不被破坏）、SRP（唯一状态所有者）。

### D7 参考对照、范围与移植文档同步边界、MODIFIED 合并收口历史口径

`design.md`「## 参考项目对照」按 `UPSTREAM.md` 矩阵 T4 / T5（Warsmash FDF / UI 语义）、T3 / T5（godot_warcraft3 运行时读取 / HUD）、T7（openwar3 可选交叉）逐条复用已核锚；T1 / T6（vera20k 网络）与 T2（`double` 路线）不命中、不采用。P3 拍板的范围文档同步（`WC3-MELEE-RULES.md` §0 / §13.7 / §15、ADR 0003、`docs/roadmap/1.0-gameplay-milestones.md` 新增 M8 与 §8 进度登记）按 §14 第 2 条注明日期与依据、只在 apply 收尾执行，不追溯改写归档件；七份 delta spec 归档时合并进主 specs 并就地订正与收口冲突的过时口径（M3–M7 归档先例，`[取舍]`）。`docs/porting/warsmash/` 的考古结论由 `port-doc-syncer` 按 token 在归档前就地回写（details 条目 / 最近索引 / 对照表），不跨 token 堆放。

- 备选 A（被否）：把参考结论写成新考古报告并回写 `docs/porting/**` 却不按 token 映射 —— `CODEBUDDY.md §9` 禁止跨 token 堆放。
- 备选 B（被否）：追溯改写归档 change 四件套与历史主 spec 文字 —— 历期先例零改动、不追溯回填。
- 备选 C（被否，对应 `decision-memo.md` P3 被否备选①）：作为不改范围条文的 1.0 收尾补丁、只在 §15 / §13.7 / 里程碑 §8 追加 —— 用户拍板「正式扩 1.0 范围 + M8」，不选。
- 备选 D（被否，对应 `decision-memo.md` P3 被否备选②）：归入长期像素级复刻迭代、与 1.0 范围脱钩 —— 与「1.0 版本添加」不符，不选。
- ADR 0002 关联 / 跨平台确定性：参考项目只读、不复制代码、不引入依赖，openwar3 README / docs 自述结论 MUST NOT 冒充本项目已验证事实，ADR 0002 / 0005 契约不得据此放宽；对确定性契约与分层依赖零影响。
- 架构原则：DIP（权威层与推导层分离）、诚实边界（参考缺口如实登记、回到人拍板）。

## 参考项目对照

按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」与 reference-researcher 报告，本 change 命中 **T4 / T5**（WarsmashModEngine FDF / UI 格式语义）、**T3 / T5**（godot_warcraft3 导出管线 / HUD 结构）、**T7**（openwar3 可选交叉，按 `UPSTREAM.md:106` 结论 `[待核]`）；**T1 / T6 不命中**（vera20k 网络传输与本 change 无关）、**T2 不命中**（`double` 路线不采用，ADR 0002）。矩阵锚 `UPSTREAM.md:96-104`、交叉边界 `:106`、触发时机 `:110-114`；逐条复用既有已核锚（含 `WC3-MELEE-RULES.md:365` R3.2 机制佐证锚），不臆造、不堆免责套话：

| 参考项目 / 路径 | 借鉴了什么（含状态） | 明确不借鉴什么（含许可证理由） | 可核验锚 |
|---|---|---|---|
| `WarsmashModEngine`（AGPLv3）`fdfparser/antlr-src/FDF.g4`、`.../parsers/fdf/datamodel/`（T4 / T5） | `[已核]` 声明式 FDF 文法：`Frame` / `String` / `Texture` / `Layer` 四类帧、9 个 `FRAMEPOINT_*`、`SetPoint` / `Anchor` / `Font` / `INHERITS` / `WITHCHILDREN`、命名模板表 + 字段覆盖 | AGPLv3 **只借设计语义、不复制任何代码**、不引入 Java / LibGDX / ANTLR 依赖；`FrameDefinition.java:22-26` 自承 prototype、不作原版 FDF 事实；若结论需要代码 MUST 标注「须按 ADR 0001 复核点重新评估」 | `UPSTREAM.md:14,101`；`FDF.g4:10-27,29-47,49-79,84-93,101-107,125-148`；`datamodel/FrameClass.java:3-8`、`FramePoint.java:3-13`、`FrameDefinition.java:27-49`、`FrameTemplateEnvironment.java:6-28`；`0001-license.md:17,59,71,97` |
| `WarsmashModEngine`（AGPLv3）`core/.../parsers/fdf/GameUI.java`、`.../frames/`、`resources/Scripts/melee.jui`（T4 / T5） | `[已核]` 0.8×0.6 归一化 4:3 坐标空间、9 点锚 + 相对 SetPoint 装配后统一 `FramePositionBounds` 解算、TOC 逐行装载 → 模板名 inflate；`[取舍]` 具体坐标 / 尺寸真值 `[待核]` 须本机导出核对 | LibGDX `FitViewport` / `BitmapFont` / `SpriteBatch` 实现不复制；`melee.jui` 仅作 FDF / UI 格式参考、不作 JASS 语义源；`0.8/0.6` 只作结构语义、不冻结进权威定义（ADR 0001 / 0004） | `GameUI.java:97,133,224-240,285-317,371-388`；`AbstractRenderableFrame.java:15-32,41-48`；`SetPoint.java:48,53`；`UIFrame.java:22-26`；`melee.jui:25-31,36-49,56-72`；`WarsmashGdxFDFTestRenderScreen.java:136-137,561-585`；`UPSTREAM.md:101` |
| `WarsmashModEngine`（AGPLv3）`.../parsers/fdf/{GameSkin,DynamicFontGeneratorHolder,DataSourceFDFParserBuilder}.java`、`resources/UI/FrameDef/**`、`resources/Scripts/common.jui`（T4 / T5） | `[已核]` 皮肤表键名 → 本机 DataSource 文件、**字体运行时从本机游戏数据源取且仓库不自带字体**（对位用户拍板②）、`.jui` 客户端专用 VM 与联机 VM 分层（对位 ADR 0002 表现层只读派生） | `FreeTypeFontGenerator` / `DataSourceFileHandle` / ANTLR 实现不复制；`SmashUI/*.fdf` 是 Warsmash 自有覆盖、其数值 / `"MasterFont"` / `"NightElf"` 不作经典真值；`.jui` 非暴雪 `.j`；AGPLv3 同上 | `GameUI.java:126-131,140-176,624-639`；`DynamicFontGeneratorHolder.java:22-36`；`DataSourceFDFParserBuilder.java:16-32`；`SmashFrameDef.toc:1-4`；`SmashConsoleUI.fdf:1-45`；`TimeOfDayIndicator.fdf:2-6`；`ToolTip.fdf:16-39`；`common.jui:1-18,60,71,81,101-111`；`UPSTREAM.md:101`；`WC3-MELEE-RULES.md:365` |
| `godot_warcraft3`（MIT）`tools/asset-convert/src/copy-passthrough.js`、`docs/architecture/ASSET_LANES.md`、`docs/data/PIPELINE.md`、`docs/data/LEGAL.md`、`.gitignore`（T3 / T5） | `[已核]` `.fdf` / `.ttf` / `.otf` 原样 passthrough + `Fonts` / `font` 整目录镜像、UI txt 进数据车道、三车道分工与运行时覆盖顺序、零资产入库由 gitignore + 合规文档 + 本机路径三者共同构成（是本项目「无载体」的**结构对照**） | Node / `koffi` / StormLib / GDScript 与 Godot Autoload 不复制、依赖不引入；派生 JSON / PNG / GLTF 一律不入库（ADR 0001）；原创三族单位名 / 数值不借 | `copy-passthrough.js:1-5,10-14,31-45,75-89,92,110-155,177-200,221-223`；`ASSET_LANES.md:11-17,23-41,45-49,53-58`；`PIPELINE.md:10-31,49-52,62,103-121,192-227`；`LEGAL.md:3,7-8,16-27,31`；`.gitignore:25,40,44`；`UPSTREAM.md:84,100` |
| `godot_warcraft3`（MIT）`docs/design/game/HUD.md`、`docs/data/WC3_ASSET_PATHS.md`（T3 / T5） | `[已核]` HUD「只读展示 / 权威在别处」分层、命令卡 4×3 与选中驱动、`UI/FrameDef` / `UI/Console/<种族>` / `UI/Glues` / `UI/*Strings.txt` / `Fonts/` 逻辑路径分类；`[取舍]` 只借结构与分工 | **AOE4 向三分栏布局明确不复刻 WC3 Console 皮肤**（`HUD.md:13`），不作本 change 布局真值；`Fonts/` 注「Godot 侧是否直接使用另议」，不据此断言本机含 CJK 字形；原创三族不借；UI 文案走 i18n 不进状态 | `HUD.md:13,15-23,29-42,94-113`；`WC3_ASSET_PATHS.md:46,55,200-216,309-311,340-341`；`ASSET_LANES.md:16`；`UPSTREAM.md:102`；`WC3-MELEE-RULES.md:261,317,387` |
| `openwar3`（MIT）`docs/{wc3-data-formats,REFERENCES,casc,README}.md`、`src/vfs/{layered,profiles,version,edition}.ts`、`src/ui/fdf/{parser,layout,library}.ts`、`src/ui/gameFont.ts`、`CONTRIBUTING.md`（T7 可选交叉） | `[待核]` 只读工程实践：分层 VFS / MPQ·CASC 双挂载 / `.build.info` 判别 / 同路径后覆盖 / 版本 gate / 经 VFS 读 FDF 与逐字形字体回退 / `pnpm data:extract` 把 `.fdf` 明文解包到仓库外本机目录（结论须 `[待核]` 回到人拍板） | **不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源**（`UPSTREAM.md:92,106`），业务规则仍以 `WC3-MELEE-RULES.md` 唯一权威；README / docs 实测与自述不冒充本项目已验证事实；不得据其声称 ADR 0002 跨平台确定性已达成；TS / Electron / OFL 字体不复制、不引入依赖、不作子模块；**不借 bundled OFL 字体**（与用户拍板②冲突，`[取舍]`）；MIT 与 GPLv3 单向兼容、无需 ADR 0001 复核点重评 | `UPSTREAM.md:15,27-38,33-36,46,88,104,106`；`CONTRIBUTING.md:31-42,44-54`；`.gitignore:7-8`；`LICENSE:1-3`；`README.md:6-10`；`wc3-data-formats.md:1-10,12-35,43-53`；`REFERENCES.md:3-6,12,17`；`casc.md:3-11,15-29`；`src/vfs/layered.ts:3-9,15-23`；`profiles.ts:1-8,16-31`；`src/ui/fdf/parser.ts:1-20`、`layout.ts:4-11`、`library.ts:7-17,30-35`；`src/ui/gameFont.ts:4-18,25-32`；`0001-license.md:49,66-73` |

**参考缺口（如实登记、回到人拍板、不臆造）**：本项目 `local_data/` 当前无 FDF / 界面明文载体、自研导出器不产 FDF 与字体（本轮实测，见 `decision-memo.md` C3 / C4；`UPSTREAM.md:55-84` 既有导出清单亦无 `.fdf` / `.toc` / `.jui` / 字体条目）。属上游无载体、需人拍板、不臆造的契约细节：① `w3-export` 新增导出应发哪些逻辑路径、落到 `local_data/` 的哪个子目录与形态（原样 passthrough vs 可注释 YAML）、`config.toml.example` 键名与大小写匹配规则；② `.toc` / `.jui` / `war3skins.txt` / `UI/*Strings.txt` 是否在本次导出范围内及皮肤表字段 → 字体文件名 → 本机路径的解析契约；③ 本机 1.27a 客户端 `Fonts/` 是否含覆盖 CJK 的 TTF 与具体 cmap 覆盖（须本机合法导出核对，若确无 CJK 字体则回退策略属用户拍板项）；④ FDF 归一化坐标到 wgpu / winit 视口的映射与解算时机（具体数值 / 尺寸真值 `[待核]`）；⑤ i18n 文案键 ↔ 本机导出游戏字符串的映射与回退；⑥ 菜单皮肤各族是否全量（C 类待拍板范围 / 架构）。FDF 字段语义 / 锚点数值 `[待核]` 由人工或 VM 用本机合法导出数据或原版客户端核对消除（`[待核]` 只限数值真值与人工验收两类，`CODEBUDDY.md §3`）；字体许可证与 GPLv3 兼容性、ADR 0001 复核结论属**人工独占待拍板**（`CODEBUDDY.md §10`），不并入 `[待核]`、不代签。`UPSTREAM.md:114`「参考项目也没有答案：如实登记参考缺口，回到用户拍板，不臆造」。真窗口「像素 / 视觉对齐」七类人工清单归人工，不声称跨平台确定性已达成。本 change 的考古对照报告按 `docs/porting/00-索引.md` 的 token → 目录映射落到 `docs/porting/warsmash/`，归档前由 `port-doc-syncer` 完成就地回写。

## Risks / Trade-offs

- **FDF / 字体无本机载体与零资产张力** → 扩展导出器新增可选本机导出目录、运行时读、不入库；缺源中性回落保证既有行为逐字节不变，但注入真值下的完整回归须待本机导出数据可用时由人工 / VM 执行；字段语义 `[待核]`、`[取舍]` 近似需人工拍板后升级。
- **字体许可证与 ADR 0001 复核** → 本机客户端导出字体属 MPQ 派生资产，许可证 / GPLv3 兼容性 / `NOTICE.md` 登记由程序员本人核对（`CODEBUDDY.md §10` 人工独占），AI 不代签；核对结论前不把字体提交进仓库或冻结进权威定义。
- **ADR 0002 全套成本** → 若实施期确需新增权威字段 / 改线格式，三版本号 24→25 与 golden hash 重取会牵动全仓版本断言（M3 / M4 先例），反向验证（形态① / ②）不可省；否则按 M6 / M7 先例不 bump 并登记理由。
- **范围文档同步面广** → P3 拍板「正式扩 1.0 范围 + M8」牵动 `WC3-MELEE-RULES.md` §0 / §13.7 / §15、ADR 0003、里程碑分布与 §8 进度登记；按 §14 第 2 条逐处注明日期与依据，S1–S6 / N1–N6 既有编号不改、N1–N6 不放开、参考项目数量仍五个。
- **历史口径就地订正** → 七份 delta（含两条与拍板冲突的字体禁令）归档合并时按 M3–M7 先例就地订正与收口冲突措辞，不追溯改写归档件；归档历史快照残留的历史版本号按身份键说明不作本 change 的行为断言。
- **许可证边界** → `WarsmashModEngine` 为 AGPLv3 只读语义参考、零代码复制；`openwar3` 为 MIT 只读参考、不作 WC3 玩法 / 格式 / 数值 / 规则事实来源，五个参考项目均不引入依赖、不作子模块。

## Migration Plan

- 无需跨版本迁移：新增 FDF / 字体导出目录为**可选**本机配置键，缺项按 D5 显式降级到既有程序化皮肤 / `default_fonts`，旧 v24 及更早快照 / 回放 / 网络包在触发版本 bump 时按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供垫片（ADR 0002 §7-8 / ADR 0005 §3）。
- **BREAKING** 仅指导出产物与 `config.toml` 契约：已有导出产物通过重新导出迁移，不改运行时 API 与三版本号；`config.toml.example` 与 `NOTICE.md` 按变更如实同步。
- 归档时把七份 delta spec（新增 `fdf-ui-layout` / `classic-menu-skin` / `cjk-i18n`，MODIFIED `native-asset-export` / `content-import` / `rts-command-hud` / `playable-window-entry`）合并进主 specs 并就地收口历史口径；`decision-memo.md` 的「## 规则文档同步」在 apply 收尾更新 §0 / §13.7 / §15 与附录覆盖对照 R13 行末列，并把 M8 / ADR 0003 同步结论一并登记。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收 / 字体许可证拍板由人工执行（`CODEBUDDY.md §4 / §10`）。

## Open Questions

- 本机导出 FDF / 界面明文的具体目录布局与字段键名、锚点 / 继承的数值口径 → `[待核]`，由人工 / VM 用本机合法导出数据或原版客户端核对消除；属制度性真值核对，不改 specs 的行为口径、方案或任务分解（`UPSTREAM.md:114` / §14 第 2 条）。
- 本机客户端导出字体的许可证结论与 `NOTICE.md` 登记措辞 → 由程序员本人核对并拍板（`CODEBUDDY.md §10` 人工独占），AI 不代签；结论不影响「运行时读、不入库」的实现口径。
- 真窗口「像素 / 视觉对齐」七类人工清单、CI 双平台 / 双平台 golden hash 比对、macOS / ARM64 / 其它 rustc 版本确定性 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过。
- N3 自定义地图 / N4 剧情战役边界是否重评 → 待用户拍板（ADR 0003 第七次修订），本 change 不静默放开。

以上均属制度性真值核对、许可证人工核对与人工验收两类，不构成需要在成文期拍板的方案分歧；范围、方案与真值口径已由用户 2026-12-20 三项拍板、§0.3 T5 已拍板三口径与 ADR 0001–0005 站稳。
