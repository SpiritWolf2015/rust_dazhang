---
status: 在写
owner: client-owner
crates: crates/w3-client/
updated: 2027-01-02
---

# 02 HUD 与 FDF 布局

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；FDF / 界面格式的上游语义见 `docs/porting/warsmash/details/09-FDF声明式文法与UI装载链.md`，合规边界见 ADR 0001。

## 1. 背景

HUD 与命令卡是 M8 完整 UI 对齐的主战场。本篇回答「egui HUD 资源与 FDF 声明式文法如何承接、命令卡如何分域、真值目录与按钮 / 英雄面板只读视图怎样派生」，覆盖 `hud.rs` / `fdf_layout.rs` / `melee/command_card.rs` / `melee/truth_command_card.rs` / `command_button_view.rs` / `hero_panel.rs`（`crates/w3-client/src/melee/truth_command_card.rs:1`；`crates/w3-client/src/command_button_view.rs:1`；`crates/w3-client/src/hero_panel.rs:1`）。

## 2. 结论

`[已核]` `hud.rs` 定义 `HudSkinTextures`（`get` / `set` / `len` / `is_empty`）、`HudAssets` 与 `HudAssetError`，把本机导出的 UI 皮肤贴图映射成 egui 纹理；`real_map.rs` 的 `HUD_SKIN_SLOTS` 给出 31 个皮肤槽位（`crates/w3-client/src/hud.rs:57`；`crates/w3-client/src/hud.rs:77`；`crates/w3-client/src/hud.rs:142`；`crates/w3-client/src/hud.rs:149`；`crates/w3-client/src/real_map.rs:94`）。

`[已核]` `fdf_layout.rs` 是自研最小 FDF 文法子集：`NORM_UNITS = 1_000_000` / `NORM_WIDTH` / `NORM_HEIGHT` 归一化单位，`FdfFrameClass` 四类帧、`FramePoint` 与 `parse` / `rect_fraction` 提供声明式锚点解析（`crates/w3-client/src/fdf_layout.rs:26`；`crates/w3-client/src/fdf_layout.rs:34`；`crates/w3-client/src/fdf_layout.rs:43`；`crates/w3-client/src/fdf_layout.rs:69`；`crates/w3-client/src/fdf_layout.rs:86`）。

`[取舍]` `melee/command_card.rs` 把命令卡做成 4×3 网格：`GRID_WIDTH` / `GRID_HEIGHT` / `CARD_SLOTS` / `slot(x, y)`，`CardId` / `CardCommand` / `ButtonDef` / `CommandCard` 是分域结构；UI 文案走 i18n、不进日志 / 权威状态 / 状态哈希（`CODEBUDDY.md §3`）（`crates/w3-client/src/melee/command_card.rs:40`；`crates/w3-client/src/melee/command_card.rs:47`；`crates/w3-client/src/melee/command_card.rs:80`；`crates/w3-client/src/melee/command_card.rs:145`）。

`[已核]` `melee/truth_command_card.rs` 用 `CommandCatalog::from_truth` 由 `w3_content::CommandCardTruth` 与 `ProductionCosts` 派生命令卡目录，替换编译期 `1xx–4xx` 常量表；`place_buttons` 按 `Buttonpos` 偏好落 4×3 格位、冲突按稳定顺序顺延、超 12 格显式丢弃并以英文 `key=value` 日志记录；`icon_indices` 按路径升序分配动态图标表下标（容量 `MAX_COMMAND_ICONS = 256`，超出显式丢弃），`load_production_costs` 从本机 `UnitBalance.yaml` / `AbilityData.yaml` 派生费用真值，缺表缺列保持中性 0（`crates/w3-client/src/melee/truth_command_card.rs:23`；`crates/w3-client/src/melee/truth_command_card.rs:55`；`crates/w3-client/src/melee/truth_command_card.rs:117`；`crates/w3-client/src/melee/truth_command_card.rs:144`；`crates/w3-client/src/melee/truth_command_card.rs:230`）。

`[已核]` `command_button_view.rs` 与 `hero_panel.rs` 是纯只读表现层投影：`derive_command_buttons` 从 `Snapshot` 玩家经济与选中实体派生 12 格 `CommandButtonView`，禁用原因按「冷却 → 黄金 → 木材 → 人口 → 法力」稳定顺序判定且禁用格不生成命令；`derive_training_progress` 从权威 `production` 队列派生 `Training (Ns)` 进度与等待队列格；`derive_hero_panel` 仅在选中存活英雄时产出 `HeroPanelView`（肖像 / HP-MP 双条 / 等级 / 最多 4 格技能网格 / 独立六格 `BAG_SLOTS` 背包），非英雄返回 `None`、不显示装备格也不复用 4×3 命令卡空槽，全部字段不反写权威态 / 不进哈希与快照（`crates/w3-client/src/command_button_view.rs:16`；`crates/w3-client/src/command_button_view.rs:98`；`crates/w3-client/src/command_button_view.rs:164`；`crates/w3-client/src/command_button_view.rs:219`；`crates/w3-client/src/hero_panel.rs:17`；`crates/w3-client/src/hero_panel.rs:66`；`crates/w3-client/src/hero_panel.rs:175`；`crates/w3-client/src/hud.rs:1825`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `hud` | egui 皮肤纹理与 HUD 资源 | `crates/w3-client/src/hud.rs:142` |
| `fdf_layout` | FDF 文法子集与布局解算 | `crates/w3-client/src/fdf_layout.rs:34` |
| `melee/command_card` | 命令卡网格与按钮定义 | `crates/w3-client/src/melee/command_card.rs:145` |
| `real_map` | 本机 UI 明文与皮肤槽位 | `crates/w3-client/src/real_map.rs:197` |
| `melee/defs` | 命令卡分类常量 | `crates/w3-client/src/melee/defs.rs:136` |
| `melee/truth_command_card` | 真值目录、格位顺延与图标索引 | `crates/w3-client/src/melee/truth_command_card.rs:27`；`crates/w3-client/src/melee/truth_command_card.rs:55`；`crates/w3-client/src/melee/truth_command_card.rs:230` |
| `command_button_view` | 12 格按钮禁用态与训练队列只读视图 | `crates/w3-client/src/command_button_view.rs:44`；`crates/w3-client/src/command_button_view.rs:98` |
| `hero_panel` | 英雄面板与独立六格背包只读视图 | `crates/w3-client/src/hero_panel.rs:46`；`crates/w3-client/src/hero_panel.rs:66` |

`[已核]` `HudSkinTextures::get` / `set` 与 `HudSkinImages::get` / `set` 分别是纹理 ID 与图像资源的只读装配面；`HudAssetError` 让缺资源显式报错而非静默回落（`crates/w3-client/src/hud.rs:77`；`crates/w3-client/src/real_map.rs:230`；`crates/w3-client/src/hud.rs:149`）。

## 4. 调用链

`[已核]` 链路为「本机 FDF / 皮肤明文 → `FramePoint::parse` / `rect_fraction` 声明式解算 → `HudSkinImages` / `HudSkinTextures` 资源装配 → `CommandCard` 网格 → egui HUD 只读呈现」；命令卡动作再经 `CardCommand` 进入输入翻译（`crates/w3-client/src/fdf_layout.rs:69`；`crates/w3-client/src/real_map.rs:230`；`crates/w3-client/src/melee/command_card.rs:102`）。

来源锚：`crates/w3-client/src/hud.rs:57`、`crates/w3-client/src/melee/command_card.rs:47`

```mermaid
flowchart LR
    FDF[本机 FDF 界面明文] --> PARSE[FramePoint parse rect_fraction]
    SKIN[本机皮肤贴图] --> IMAGES[HudSkinImages 资源装配]
    PARSE --> LAYOUT[FdfFrameClass 四类帧]
    IMAGES --> TEXTURES[HudSkinTextures egui 纹理]
    LAYOUT --> CARD[CommandCard 4x3 网格]
    TEXTURES --> HUD[egui HUD 只读呈现]
    CARD --> INPUT[CardCommand 输入翻译]
```

上图节点对应 `crates/w3-client/src/fdf_layout.rs:69` 的锚点解析、`crates/w3-client/src/hud.rs:57` 的皮肤纹理与 `crates/w3-client/src/melee/command_card.rs:47` 的网格常量，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `PARSE` / `LAYOUT` | 声明式文法与四类帧 | `crates/w3-client/src/fdf_layout.rs:34` |
| `IMAGES` / `TEXTURES` | 皮肤资源与纹理 | `crates/w3-client/src/real_map.rs:197` |
| `CARD` / `INPUT` | 命令卡与动作 | `crates/w3-client/src/melee/command_card.rs:102` |
| `HUD` | HUD 资源集合 | `crates/w3-client/src/hud.rs:142` |

真值命令卡到 HUD 的只读派生链由 `HudModel::with_presentation_views` 汇合（`crates/w3-client/src/hud.rs:1825`）。

来源锚：`crates/w3-client/src/hud.rs:1825`、`crates/w3-client/src/hud_skin.rs:932`

```mermaid
flowchart TD
    TRUTH[w3_content CommandCardTruth] --> CATALOG[CommandCatalog::from_truth place_buttons]
    COSTS[ProductionCosts 与 icon_indices] --> CATALOG
    CATALOG --> SNAP[Snapshot 只读快照与选中集]
    SNAP --> BUTTONS[derive_command_buttons 禁用原因]
    SNAP --> TRAIN[derive_training_progress 队列进度]
    SNAP --> HERO[derive_hero_panel 六格背包]
    BUTTONS --> VIEW[HudModel with_presentation_views]
    TRAIN --> VIEW
    HERO --> VIEW
    VIEW --> DRAW[draw_command_region draw_hero_panel draw_training_progress]
```

上图节点对应 `crates/w3-client/src/melee/truth_command_card.rs:230` 的真值目录、`crates/w3-client/src/hud.rs:1825` 的视图汇合与 `crates/w3-client/src/hud_skin.rs:932` 的命令区绘制，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `CATALOG` / `COSTS` | 真值目录、格位顺延与费用 / 图标索引 | `crates/w3-client/src/melee/truth_command_card.rs:55`；`crates/w3-client/src/melee/truth_command_card.rs:117`；`crates/w3-client/src/melee/truth_command_card.rs:230` |
| `BUTTONS` / `TRAIN` | 禁用态与训练进度只读投影 | `crates/w3-client/src/command_button_view.rs:98`；`crates/w3-client/src/command_button_view.rs:219` |
| `HERO` | 英雄面板与六格背包只读投影 | `crates/w3-client/src/hero_panel.rs:66`；`crates/w3-client/src/hero_panel.rs:175` |
| `VIEW` / `DRAW` | HUD 视图装配与底栏绘制 | `crates/w3-client/src/hud.rs:1825`；`crates/w3-client/src/hud_skin.rs:932`；`crates/w3-client/src/hud_skin.rs:1037` |

## 5. 算法语义

`[已核]` `NORM_UNITS` / `NORM_WIDTH` / `NORM_HEIGHT` 把 FDF 坐标归一化成整数比例，`rect_fraction` 返回 `(i32, i32)`，`slot(x, y)` 把 4×3 网格折成槽位号；全部整数 / 结构化，不进权威状态（`crates/w3-client/src/fdf_layout.rs:26`；`crates/w3-client/src/fdf_layout.rs:86`；`crates/w3-client/src/melee/command_card.rs:47`）。

`[取舍]` `CATEGORY_SLOT_BASE` 给命令卡分类稳定位，`CardId` / `ButtonDef` 把 UI 按钮与语义命令分离；FDF 文法只借上游语义、不复制 Java 实现（`crates/w3-client/src/melee/defs.rs:136`；`crates/w3-client/src/melee/command_card.rs:80`）。

`[已核]` `place_buttons` 以偏好格 `preferred` 为起点按 `(start + step) % CARD_SLOTS` 线性探测空位，同格绝不重复、后者不覆盖前者；`truth_lookup` 按「目标 `DefId` → 技能别名 `DefId` → `alias` 映射的 `code` `DefId`」稳定顺序查可选格位 / 热键 / 图标，`label_from_icon` 仅从图标路径尾段剥离 `BTN` / `DISBTN` 前缀得展示名，缺项用中性回退名；`button_disabled` 依次检查冷却、金、木、人口（`supply_used + unit.supply > supply_cap`）、法力与商店库存；`derive_inventory` 由 `ItemShopState.bags` 的六个实例 `EntityId` 查 `CreepCampState.item_instances` 得图标与 `charges` 数量，全为表现层只读拷贝（`crates/w3-client/src/melee/truth_command_card.rs:55`；`crates/w3-client/src/melee/truth_command_card.rs:104`；`crates/w3-client/src/melee/truth_command_card.rs:181`；`crates/w3-client/src/command_button_view.rs:164`；`crates/w3-client/src/hero_panel.rs:175`）。

## 6. 局限与已知缺口

`[待核]` 本机无 `.fdf` / `.toc` / `.jui` / 字体载体与字体许可证拍板回人拍板；缺项时以英文结构化日志显式降级到程序化皮肤与 `default_fonts` + ASCII（`crates/w3-client/src/fdf_layout.rs:26`）。

`[待核]` 真窗口像素对齐人工验收归人工 / VM、AI 不代签；UI 文案不进日志与哈希（`crates/w3-client/src/hud.rs:142`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 皮肤纹理结构 | `crates/w3-client/src/hud.rs:57` |
| HUD 资源与错误 | `crates/w3-client/src/hud.rs:142` |
| FDF 归一化常量 | `crates/w3-client/src/fdf_layout.rs:26` |
| 四类帧与锚点解析 | `crates/w3-client/src/fdf_layout.rs:34` |
| 命令卡网格 | `crates/w3-client/src/melee/command_card.rs:40` |
| 命令卡结构 | `crates/w3-client/src/melee/command_card.rs:145` |
| `ButtonSpec` / `place_buttons` / `MAX_COMMAND_ICONS` | `crates/w3-client/src/melee/truth_command_card.rs:23`；`crates/w3-client/src/melee/truth_command_card.rs:27`；`crates/w3-client/src/melee/truth_command_card.rs:55` |
| `icon_indices` / `load_production_costs` / `truth_lookup` | `crates/w3-client/src/melee/truth_command_card.rs:117`；`crates/w3-client/src/melee/truth_command_card.rs:144`；`crates/w3-client/src/melee/truth_command_card.rs:181` |
| `CommandCatalog::from_truth` / `build_producer_card` / `build_worker_cards` | `crates/w3-client/src/melee/truth_command_card.rs:230`；`crates/w3-client/src/melee/truth_command_card.rs:259`；`crates/w3-client/src/melee/truth_command_card.rs:314` |
| `ButtonDisableReason` / `derive_command_buttons` / `button_disabled` | `crates/w3-client/src/command_button_view.rs:16`；`crates/w3-client/src/command_button_view.rs:98`；`crates/w3-client/src/command_button_view.rs:164` |
| `derive_training_progress` / `TrainingProgressView` | `crates/w3-client/src/command_button_view.rs:64`；`crates/w3-client/src/command_button_view.rs:219` |
| `HeroPanelView` / `derive_hero_panel` / `derive_inventory` | `crates/w3-client/src/hero_panel.rs:46`；`crates/w3-client/src/hero_panel.rs:66`；`crates/w3-client/src/hero_panel.rs:175` |
| `HudModel::with_presentation_views` 汇合入口 | `crates/w3-client/src/hud.rs:1825` |
