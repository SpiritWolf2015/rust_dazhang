---
status: 在写
owner: port-doc-syncer
token: warsmash
updated: 2026-12-20
---

# 09 FDF 声明式文法与 UI 装载链（M8 考古对照结论）

> **本轮同步说明**：本文件按 [`../00-索引.md`](../../00-索引.md) 写作约定取 08 之后下一个空号 09、就地更新、编号不重排，是 `docs/INDEX.md` 权威等级表的 **L3 推导层、非权威**；只记录对上游固定提交的只读考古推导与取舍，不覆盖 `CODEBUDDY.md` / `docs/references/WC3-MELEE-RULES.md` / ADR / `openspec/specs`，与权威冲突时回到人拍板、不静默改规则。输入为 `warsmash-archaeologist` 本轮对话内产出的《M8 FDF / UI 考古对照报告》，上游 token `warsmash`、固定提交 `f9e0aeed4be372d6016519d0e97b384aa873f374`（`docs/references/UPSTREAM.md:14`）、矩阵 T4 / T5（`docs/references/UPSTREAM.md:101-102`），落盘任务 `openspec/changes/m8-full-ui-alignment/tasks.md:29`。最近索引见 [`warsmash/00-索引.md`](../00-索引.md)，分层索引见 [`docs/INDEX.md`](../../../INDEX.md)。
> **锚缩写与状态**：`W/` = `WarsmashModEngine/`（全路径相对项目根，篇内锚可据此直接打开）；全部 `W/` 锚由 `git show f9e0aeed4be372d6016519d0e97b384aa873f374:<path>` 实测，属固定提交 `[已核]`（约定 `docs/porting/00-索引.md:57-66`）。`[取舍]` 写明借鉴 / 不借鉴的理由与边界；`[待核]` 只留「数值真值需本机合法导出核对」与「真窗口人工验收」两类并写清「谁、用什么、怎么消」；`【待确认】` 不写成确定结论、不拿沉默当授权（`CODEBUDDY.md §3`）。
> **合规边界**：AGPLv3 只读语义参考，只借鉴设计语义、不复制代码、不引入 Java / LibGDX / ANTLR 依赖（`docs/references/UPSTREAM.md:45`；`docs/decisions/0001-license.md:17,59,71,97`）；本文件**不贴上游代码片段**，只在 §5 / §9 给「符号名 + 锚」对照表与推导示意，不贴可编译完整实现 / MPQ 派生数值表 / 资产 / 内部涉密资料。`openwar3` 按 `docs/references/UPSTREAM.md:106` 在 T3 / T4 / T5 不作语义主参考、不作 WC3 业务规则事实来源；`vera20k` 本主题无新命中、不作回写 token、零虚构。

## 1. 背景

`m8-full-ui-alignment`（用户 2026-12-20 拍板「1.0 版本添加完整 UI 对齐」）命中 `UPSTREAM.md` 矩阵 T4 / T5 的 `WarsmashModEngine` FDF / UI 格式语义（`docs/references/UPSTREAM.md:101-102`）。`tasks.md` 5.3 要求 apply 期由 `warsmash-archaeologist` 出带 `路径:行号` 锚的考古对照报告后，由 `port-doc-syncer` 按 token `warsmash` 完成 details 条目 / 最近索引 / 对照表就地回写（`openspec/changes/m8-full-ui-alignment/tasks.md:29`；`.../decision-memo.md:60-63`）。本文件回答「上游 FDF 声明式文法、布局解算、TOC 逐行装载、皮肤键名与字体运行时读取、`.jui` 专用 VM 分别是什么语义，以及本项目 `crates/w3-client/src/fdf_layout.rs` 对齐了哪些结构」。本文件是归档前移植文档同步、`docs/porting/**` 为非权威推导层，不作规格门 / 代码门 / 真窗口人工清单依据，不回填 / 不改写 `openspec/` 与 `crates/`（`docs/porting/00-索引.md:10,86`）。

## 2. 结论

`[已核]` 固定提交给出六组可对照语义：① 声明式文法 `program→statement→frame`，四类帧（`W/fdfparser/antlr-src/FDF.g4:10-27,29-47,49-79,84-93,101-107,125-148`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameClass.java:3-8`）、9 个 `FRAMEPOINT_*`（`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FramePoint.java:3-13`）、`SetPoint` / `Anchor` / `Font` / `INHERITS` / `WITHCHILDREN` 各有产生式，命名模板表 `idToFrame` / `idToDecoratedString` + `inheritFrom(...,withChildren)` 复制 flags / 字段并可选子帧、`set` / `add` 覆盖后再 `templates.put(name,…)`（`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:27-53`；`W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,45-51,59-69,72-114`；`W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionFieldVisitor.java:113-155`）。

`[已核]` ② 布局解算：`FitViewport(0.8f,0.6f)` 定 4:3 归一化、`convertX/Y` 按 `/0.8f`、`/0.6f` 换算（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,1573-1598,1624-1626`）；9 点锚按 L/R/T/B/C 优先级 + 相对 `SetPoint`（目标帧点 + 偏移）装配，`positionBounds` 统一求 `renderBounds` 并递归 `innerPositionBounds`（`W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:15-32,41-48,263-329`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/UIFrame.java:22-26`；`W/core/src/com/etheller/warsmash/WarsmashGdxFDFTestRenderScreen.java:136-137,561-585`；`W/resources/Scripts/common.jui:100-102,105-111`；`W/resources/Scripts/melee.jui:69-72`）。

`[已核]` ③ TOC 逐行装载 → 模板名 inflate：`loadTOCFile` 每行 `build(line)` → `visit(program())`（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240`；`W/core/src/com/etheller/warsmash/parsers/fdf/DataSourceFDFParserBuilder.java:16-32`；`W/resources/UI/FrameDef/SmashFrameDef.toc:1-4`）；`createFrame` / `createSimpleFrame` 用 `templates.getFrame(name)` → `inflate` 递归 `getInnerFrames()`（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:285-317,371-388`；`W/resources/Scripts/common.jui:60,62-71,81`；`W/resources/Scripts/melee.jui:25-31,36-49,56-60`；`W/resources/UI/FrameDef/SmashUI/TimeOfDayIndicator.fdf:2-6`；`W/resources/UI/FrameDef/SmashUI/ToolTip.fdf:16-39`）。

`[已核]` ④ 皮肤表键名 → 本机 DataSource 文件：`loadSkin` 读 `UI\war3skins.txt` + `Units\Command*.txt`，`Default→userSkin→CustomSkin` 覆盖、`getSkinField` 带 `_V<GAME_VERSION>` 回退（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:126-131,140-179,242-263`；`W/core/src/com/etheller/warsmash/parsers/fdf/GameSkin.java:6-21`）；字体运行时 `skin.getField(font)` → `dataSource.has` → `FreeTypeFontGenerator(DataSourceFileHandle)`，`FrameFont` 向父定义回退，仓库不自带字体（`W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:624-639`；`W/resources/UI/FrameDef/SmashUI/ToolTip.fdf:31,39`；`W/resources/UI/FrameDef/SmashUI/UnitPortrait.fdf:10`）。

`[已核]` ⑤ `.jui` 是客户端专用 modified JASS VM：handle 多经网络同步，UI 入标准 VM 会 desync，故用 `.jui` 而非暴雪 `.j`（`W/resources/Scripts/common.jui:1-18`）。`[取舍]` 对位 `docs/decisions/0002-determinism.md` 表现层只读派生；本项目不实现 JASS VM，`.jui` 仅作格式参考。

`[取舍]` ⑥ 与本项目 `crates/w3-client/src/fdf_layout.rs` 对照（逐项锚见 §5 / §9）：已对齐 `BTreeMap` 稳定序（`crates/w3-client/src/fdf_layout.rs:16,289-320`）、继承环检测（`crates/w3-client/src/fdf_layout.rs:310,660-676`）、`FdfLayout::degraded` 显式降级（`crates/w3-client/src/fdf_layout.rs:198,218`）、`toc_order`（`crates/w3-client/src/fdf_layout.rs:359-389`）、`inflate_frame`（`crates/w3-client/src/fdf_layout.rs:678`）、`frame_class` 四类（`crates/w3-client/src/fdf_layout.rs:479-485`）、`parse_header` 的 INHERITS / WITHCHILDREN（`crates/w3-client/src/fdf_layout.rs:489-535`）；明确不借鉴上列 Java / LibGDX / ANTLR 组件与 `SmashUI` 自有数值，理由与边界见 §7。

`[已核]` 与 `R-x.y` 的关系：`R13.1` / `R13.6` / `R13.7` / `R1.4` 是 `docs/references/WC3-MELEE-RULES.md` 的需求源，本文件上游语义只作格式参考，**不把 Warsmash 语义写成「`R-x.y` 已实现」**、不静默改规则（`CODEBUDDY.md §9`；`docs/porting/00-索引.md:86`）。

## 3. 关键类

| 类 / 模块 | 角色 | 锚 |
|---|---|---|
| `FDF.g4` | ANTLR 声明式文法：`program` / `statement` / `frame` / `frame_element` / `frame_point` / `frame_type_qualifier` 产生式与 `INHERITS` `WITHCHILDREN` `SETPOINT` `ANCHOR` 词法 | `W/fdfparser/antlr-src/FDF.g4:10-27,29-47,49-79,84-93,101-107,125-148` |
| `FrameClass` / `FramePoint` | 四类帧枚举 `Frame` / `String` / `Texture` / `Layer`；9 点 `TOPLEFT`…`BOTTOMRIGHT` | `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameClass.java:3-8`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FramePoint.java:3-13` |
| `FrameDefinition` | 帧定义数据：`flags` / `nameToField` / `setPoints` / `anchors` / `innerFrames`；`inheritFrom` 按 `withChildren` 复制、`set` / `add` 覆盖 | `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:27-53,40-46,48-53` |
| `FrameTemplateEnvironment` | 命名模板表 `idToFrame` / `idToDecoratedString`，`put` / `getFrame` / `getDecoratedString` | `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28` |
| `FrameDefinitionVisitor` / `FrameDefinitionFieldVisitor` | visit 递归把产生式落成 `FrameDefinition` 与字段 visitor | `W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,45-51,59-69,72-114`；`W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionFieldVisitor.java:113-155` |
| `GameUI` | 装载 / 布局 / 皮肤 / 字体总入口：`loadTOCFile` / `createFrame` / `createSimpleFrame` / `inflate` / `loadSkin` / `getSkinField` / `convertX/Y` | `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,224-240,285-317,371-388,140-179,242-263,624-639,1573-1598,1624-1626` |
| `SetPoint` / `AbstractRenderableFrame` / `UIFrame` | 相对 `SetPoint`（目标帧点 + 偏移）与 `positionBounds` → `renderBounds` 递归 | `W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:15-32,41-48,263-329`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/UIFrame.java:22-26` |
| `GameSkin` / `DynamicFontGeneratorHolder` / `DataSourceFDFParserBuilder` | 皮肤键名表、字体运行时生成器、DataSource 逐行解析器构造 | `W/core/src/com/etheller/warsmash/parsers/fdf/GameSkin.java:6-21`；`W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`W/core/src/com/etheller/warsmash/parsers/fdf/DataSourceFDFParserBuilder.java:16-32` |
| `common.jui` / `melee.jui` / `*.toc` / `*.fdf` | 客户端专用 VM 声明、`FramePositionBounds` 语义、TOC 逐行清单与 `SmashUI` 帧定义样例 | `W/resources/Scripts/common.jui:1-18,60,62-71,81,100-102,105-111`；`W/resources/Scripts/melee.jui:4,25-31,36-49,56-60,69-72`；`W/resources/UI/FrameDef/SmashFrameDef.toc:1-4` |

`[已核]` 上表锚全部由固定提交 `f9e0aeed4be372d6016519d0e97b384aa873f374` 实测（`docs/references/UPSTREAM.md:14`）；`W/resources/Scripts/common.jui:1-18` 自述属客户端专用 VM，不作暴雪 `.j` 事实来源。

## 4. 核心函数与调用链

`[已核]` 装载链：`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240` 的 `loadTOCFile` 对 TOC 每行经 `W/core/src/com/etheller/warsmash/parsers/fdf/DataSourceFDFParserBuilder.java:16-32` 的 `build(line)` 构造 `FDFParser`，再由 `W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,45-51,59-69,72-114` 的 `visit(program())` 把帧定义写进 `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28` 命名模板表；TOC 清单见 `W/resources/UI/FrameDef/SmashFrameDef.toc:1-4`，样例定义见 `W/resources/UI/FrameDef/SmashUI/TimeOfDayIndicator.fdf:2-6` 与 `W/resources/UI/FrameDef/SmashUI/ToolTip.fdf:16-39`。

`[已核]` 创建链：`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:285-317` 的 `createFrame` / `createSimpleFrame` 以 `templates.getFrame(name)` 取模板，交 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:371-388` 的 `inflate` 递归 `getInnerFrames()` 生成 `UIFrame`；字段覆盖顺序由 `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:40-46,48-53` 的 `inheritFrom` → `set` / `add` 决定。

`[已核]` 布局链：`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,1573-1598,1624-1626` 的 `FitViewport(0.8f,0.6f)` 与 `convertX/Y` 把 FDF 归一化值换到视口世界尺寸，`W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:263-329` 的 `positionBounds` 求 `renderBounds` 并递归 `innerPositionBounds`，`W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54` 给相对偏移，`W/resources/Scripts/common.jui:100-102,105-111` 给 `FramePositionBounds` 语义标签。

`[已核]` 皮肤 / 字体链：`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:126-131,140-179` 的 `loadSkin` 组装 `W/core/src/com/etheller/warsmash/parsers/fdf/GameSkin.java:6-21` 的 `GameSkin`，`:242-263` 的 `getSkinField` 带 `_V<GAME_VERSION>` 回退；`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:624-639` 的 `FrameFont` 向父定义回退后交 `W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36` 的 `getFontGenerator` 运行时按 `dataSource.has` 生成字体，仓库不自带字体文件。

## 5. 算法语义

`[已核]` 逐步语义只给「证据锚 + 语义结论」，不逐字复制上游实现（`docs/porting/00-索引.md:67,84`）：文法在 `W/fdfparser/antlr-src/FDF.g4:10-27,29-47,49-79` 按 `program` → `statement` → `frame` → `frame_element` 分层，`:84-93` 枚举 9 个帧点、`:101-107` 枚举三类 `frame_type_qualifier`、`:125-148` 给 `INHERITS` / `WITHCHILDREN` / `SETPOINT` / `ANCHOR` 与 `FRAMEPOINT_*` 词法；继承在 `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:40-46` 先 `flags` / `nameToField` 全量并入、仅 `withChildren` 时并 `innerFrames`，再由 `:48-53` 的 `set` / `add` 覆盖；布局在 `W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:263-329` 对 9 点按 L/R/T/B/C 优先级取坐标并叠加 `W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54` 的相对偏移。

`[已核]` 符号名 + 锚对照（仅语义对照、不贴可编译完整实现，约定 `docs/porting/00-索引.md:80-85`）：`FrameDefinitionVisitor.visitFrameSubTypeDefinition` 见 `W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:72-91`；`AbstractRenderableFrame.positionBounds` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:263-327`；`GameUI.loadTOCFile` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240`；`DynamicFontGeneratorHolder.getFontGenerator` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`common.jui` 的 `FramePositionBounds` 见 `W/resources/Scripts/common.jui:105-111`。

`[已核]` 装载 → 布局 → 皮肤链推导示意（锚 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240,285-317,371-388,1573-1598,140-179,624-639`）：

```mermaid
flowchart TD
  A[loadTOCFile 逐行 build] --> B[visit program 写模板表]
  B --> C[createFrame getFrame name]
  C --> D[inflate 递归 innerFrames]
  D --> E[FitViewport 0.8x0.6 与 convertX/Y]
  E --> F[positionBounds 9 点 + SetPoint]
  G[loadSkin 皮肤键名表] --> H[getSkinField _V 回退]
  H --> I[getFontGenerator dataSource.has]
  I --> J[运行时字体 不入库]
  K[jui 客户端专用 VM] -.只读表现层.-> F
```

- 逐锚说明表：`A`→`B` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240` 与 `W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,45-51,59-69,72-114`；`B`→`D` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:285-317,371-388` 与 `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28`；`E`→`F` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,1573-1598` 与 `W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:263-329`；`G`→`J` 见 `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:140-179,242-263,624-639` 与 `W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`K` 虚线节点见 `W/resources/Scripts/common.jui:1-18`，对位 `docs/decisions/0002-determinism.md` 表现层只读派生。

`[取舍]` 本项目侧结构对照（仅结构、非实现蓝图）：`crates/w3-client/src/fdf_layout.rs:16,289-320` 以 `BTreeMap` 固定序替代 Java `HashMap` 不定序；`:310,660-676` 的 `check_inheritance` 做继承环检测、`:198,218` 的 `degraded` / `is_degraded` 显式降级、`:359-389` 的 `toc_order` 定逐行顺序、`:678` 的 `inflate_frame` 做模板名 inflate、`:479-485` 的 `frame_class` 给四类帧、`:489-535` 的 `parse_header` 解析 INHERITS / WITHCHILDREN，与上游 `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:40-46` 的 `inheritFrom` 语义同向。

### 5.1 FDF 装载 → 创建 → 布局交互时序图

`[已核]` 图 5.1 补 §5 已有流程图的交互细节：`loadTOCFile` 逐行 `build(line)` 构造 `FDFParser`，`visit(program())` 把帧定义写进 `FrameTemplateEnvironment` 命名模板表；`createFrame` 取模板后 `inflate` 递归 `getInnerFrames()`，`FrameDefinition` 先 `inheritFrom` 再由 `set` / `add` 覆盖；`FitViewport` / `convertX/Y` 与 `positionBounds` 9 点 + `SetPoint` 完成布局（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240,285-317,371-388,1573-1598`、`W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,72-114`、`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:40-46,48-53`；`docs/porting/00-索引.md:74`）。

```mermaid
sequenceDiagram
  participant T as TOC 清单
  participant G as GameUI
  participant P as FDFParser / FrameDefinitionVisitor
  participant E as FrameTemplateEnvironment
  participant F as UIFrame 实例
  T->>G: loadTOCFile 逐行
  G->>P: DataSourceFDFParserBuilder.build(line)
  P->>P: visit(program()) 分层 program / statement / frame
  P->>E: 写命名模板表
  G->>E: createFrame 取 getFrame(name)
  E->>G: FrameDefinition inheritFrom 全量并入
  G->>F: inflate 递归 getInnerFrames
  F->>F: set / add 覆盖字段
  G->>F: FitViewport 0.8x0.6 与 convertX/Y
  F->>F: positionBounds 9 点加 SetPoint 相对偏移
```

| 图消息 / 参与者 | 上游锚 | 状态 |
|---|---|---|
| 装载与文法 | `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240`、`W/fdfparser/antlr-src/FDF.g4:10-27` | `[已核]` |
| 模板环境 | `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28` | `[已核]` |
| 创建与继承 | `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:285-317,371-388`、`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:40-46` | `[已核]` |
| 布局 | `W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:263-329`、`W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54` | `[已核]` |

## 6. 为什么

`[已核]` 上游把 UI 定义放进客户端专用 modified JASS VM 并另取 `.jui` 扩展名，原因是 handle 多经网络同步、把 UI 放进标准 game JASS VM 会 desync（`W/resources/Scripts/common.jui:1-18`）；把字体生成放到运行时 `dataSource.has(fontName)` 而非仓库内置，理由是字体名经皮肤表键名间接指向本机 DataSource 文件（`W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`W/core/src/com/etheller/warsmash/parsers/fdf/GameSkin.java:6-21`）。

`[取舍]` **推断**：「UI 定义属表现层只读派生、不得进权威状态 / 哈希 / 快照」与 `docs/decisions/0002-determinism.md` 同向，故本项目可只借格式语义而不动模拟内核；此句为语义推断、不是上游自述（`docs/porting/00-索引.md:52-53,64`；`W/resources/Scripts/common.jui:1-18`）。`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:22-26` 自承该类是「包办一切的傻类 / 原型」，故其字段组织不作原版 FDF 事实、仅作结构对照。

## 7. 优点 / 局限 / 坑点

- **优点** `[已核]`：四类帧 / 9 点 / 字段覆盖 / 命名模板表 / 逐行 TOC / 模板名 inflate / 皮肤键名 → 本机文件各有唯一落点（`W/fdfparser/antlr-src/FDF.g4:84-93,101-107`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28`；`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:224-240,285-317,371-388,140-179`）。
- **局限** `[已核]`：`FrameDefinition` 自承原型性质（`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:22-26`）；`SmashUI/*.fdf` 数值与 `"MasterFont"` / `"NightElf"`（`W/resources/Scripts/melee.jui:4`）属 Warsmash 自有样例，**不作经典真值**（`W/resources/UI/FrameDef/SmashUI/ToolTip.fdf:16-39`；`docs/references/WC3-MELEE-RULES.md`）。
- **局限** `[待核]`（数值真值需本机导出数据核对，写清「谁、用什么、怎么消」）：`FitViewport(0.8f,0.6f)` 与 `convertX/Y` 的 `/0.8f`、`/0.6f` 是上游实现事实（`W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,1573-1598`），但其是否经典 FDF 4:3 归一化真值、以及具体坐标 / 尺寸数值，须由 `content-owner` / 资产管线在本机合法客户端导出 `.fdf` / `.toc` / `.jui` 后逐项核对，不冻结进权威定义、不由文档擅自定真值（`docs/references/UPSTREAM.md:14`；`CODEBUDDY.md §3`）。
- **坑点** `[已核]`：不借 ANTLR 生成链、`FitViewport` / `BitmapFont` / `SpriteBatch` / `FreeTypeFontGenerator` / `DataSourceFileHandle`、以及 `SmashUI` 自有数值（`W/fdfparser/antlr-src/FDF.g4:10-27`；`W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`）；本项目 `crates/w3-client/src/fdf_layout.rs:198,218` 的显式降级即「无本机载体时不静默伪造」的对应处置。
- `[取舍]` 不借鉴 AGPLv3 完整实现 / Java / LibGDX / ANTLR 依赖、不贴 MPQ 派生数值表 / 资产 / 内部涉密资料；AGPLv3 只借语义、不复制代码、不触发 ADR 0001 复核点「决定引入 AGPLv3 代码」（`docs/references/UPSTREAM.md:45`；`docs/decisions/0001-license.md:17,59,71,97`）。`vera20k` 本主题无新命中、不作回写 token、零虚构；`openwar3` 按 `docs/references/UPSTREAM.md:106` 在 T3 / T4 / T5 不作语义主参考、不作 WC3 业务规则事实来源。

## 8. 迁移提示

`[取舍]` 对本项目 `crates/` 的建议（**仅建议，不写实现**）：FDF 布局解析继续留在 `crates/w3-client/src/fdf_layout.rs:16,289-320` 的客户端表现层，`BTreeMap` 稳定序 / 继承环检测 / 显式降级 / `toc_order` / `inflate_frame` 结构已对齐上游语义；皮肤键名 → 本机文件与字体运行时读取对位 M8 拍板② / ADR 0001 路径 A（`docs/decisions/0001-license.md:17,59`），字体属 MPQ 派生资产、运行时读本机合法导出、不入库。布局解算结果 / 皮肤键名 / 字体句柄 / 菜单动作 MUST NOT 进 FNV-1a 状态哈希或 `SNAPSHOT_VERSION` 定义的快照，表现层不得反写模拟状态（`docs/decisions/0002-determinism.md`）；`.jui` 仅作格式参考，本项目不实现 JASS VM（`W/resources/Scripts/common.jui:1-18`）。具体契约以 `openspec/specs/rts-command-hud/spec.md` 与 `openspec/changes/m8-full-ui-alignment/design.md` 为准；本文件不回填 / 不改写 `openspec/` 与 `crates/`（`docs/porting/00-索引.md:86`）。

## 9. 源码定位

| 锚（`W/` = `WarsmashModEngine/`，固定提交 `f9e0aeed4be372d6016519d0e97b384aa873f374`，`docs/references/UPSTREAM.md:14`） | 支撑结论 |
|---|---|
| `W/fdfparser/antlr-src/FDF.g4:10-27,29-47,49-79,84-93,101-107,125-148` | 文法分层 / 四类 / 9 点 / 关键字（§2 / §3 / §5） |
| `W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameClass.java:3-8`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FramePoint.java:3-13`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameTemplateEnvironment.java:6-28`；`W/fdfparser/src/com/etheller/warsmash/parsers/fdf/datamodel/FrameDefinition.java:22-26,27-53,40-46,48-53` | datamodel 枚举 / 模板表 / 继承覆盖（§2 / §3 / §5 / §6） |
| `W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionVisitor.java:33-42,45-51,59-69,72-91,72-114`；`W/fdfparser/src/com/etheller/warsmash/fdfparser/FrameDefinitionFieldVisitor.java:113-155` | visit 递归与字段 visitor（§2 / §3 / §4 / §5） |
| `W/core/src/com/etheller/warsmash/parsers/fdf/GameUI.java:97,133,126-131,140-179,224-240,242-263,285-317,371-388,624-639,1573-1598,1624-1626` | 装载 / 布局 / 皮肤 / 字体主入口（§2 / §3 / §4 / §5 / §7） |
| `W/core/src/com/etheller/warsmash/parsers/fdf/frames/SetPoint.java:44-54`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/AbstractRenderableFrame.java:15-32,41-48,263-327,263-329`；`W/core/src/com/etheller/warsmash/parsers/fdf/frames/UIFrame.java:22-26`；`W/core/src/com/etheller/warsmash/WarsmashGdxFDFTestRenderScreen.java:136-137,561-585` | 9 点锚 / 相对 SetPoint / positionBounds（§2 / §3 / §4 / §5） |
| `W/core/src/com/etheller/warsmash/parsers/fdf/GameSkin.java:6-21`；`W/core/src/com/etheller/warsmash/parsers/fdf/DynamicFontGeneratorHolder.java:22-36`；`W/core/src/com/etheller/warsmash/parsers/fdf/DataSourceFDFParserBuilder.java:16-32` | 皮肤键名 / 字体运行时 / 逐行解析（§2 / §3 / §4 / §6） |
| `W/resources/Scripts/common.jui:1-18,60,62-71,81,100-102,105-111`；`W/resources/Scripts/melee.jui:4,25-31,36-49,56-60,69-72` | 客户端专用 VM / FramePositionBounds / UI 帧定义（§2 / §5 / §6） |
| `W/resources/UI/FrameDef/SmashFrameDef.toc:1-4`；`W/resources/UI/FrameDef/SmashUI/TimeOfDayIndicator.fdf:2-6`；`W/resources/UI/FrameDef/SmashUI/ToolTip.fdf:16-39,31,39`；`W/resources/UI/FrameDef/SmashUI/UnitPortrait.fdf:10` | TOC 清单 / 帧定义 / 字体键名样例（§2 / §3 / §4） |
| `crates/w3-client/src/fdf_layout.rs:16,198,218,289-320,310,359-389,479-485,489-535,660-676,678` | 本项目结构对照（§2 / §5 / §8） |
| `docs/references/UPSTREAM.md:14,45,101-102,106`；`docs/decisions/0001-license.md:17,59,71,97`；`docs/decisions/0002-determinism.md`；`docs/porting/00-索引.md:45-55,57-66,70-75,77-86`；`openspec/changes/m8-full-ui-alignment/tasks.md:29` | 固定提交 / 矩阵 / 许可证 / 确定性 / 九段结构 / 任务来源（全篇） |

`[待核]` 数值真值与 `【待确认】` 参考缺口（不写成确定结论）：本机与 Debian13 VM 无 `.fdf` / `.toc` / `.jui` / 字体载体（`openspec/changes/m8-full-ui-alignment/decision-memo.md:12`），坐标 / 尺寸真值须由 `content-owner` / 资产管线在本机合法客户端导出后核对（§7）；FDF / HUD 真窗口像素对齐由人工在真窗口比对、不代签、不冒充「已人工验收」（`CODEBUDDY.md §3`；`docs/decisions/0002-determinism.md`）；是否补齐本机导出载体、以及字体许可证拍板属 `【待确认】` 回到人拍板，不拿沉默当授权。全部 `W/` 锚由 `git show f9e0aeed4be372d6016519d0e97b384aa873f374:<path>` 实测（`docs/references/UPSTREAM.md:14`）；本文件为 L3 推导层、不覆盖权威层，不回填 / 不改写 `openspec/` 与 `crates/`（`docs/porting/00-索引.md:10,86`）。横向对照登记见 [`comparison/00-索引.md`](../../comparison/00-索引.md) 与 [`reports/00-索引.md`](../../reports/00-索引.md)。
