---
status: 在写
owner: client-owner
crates: crates/w3-client/
updated: 2027-01-01
---

# 02 HUD 与 FDF 布局

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；FDF / 界面格式的上游语义见 `docs/porting/warsmash/details/09-FDF声明式文法与UI装载链.md`，合规边界见 ADR 0001。

## 1. 背景

HUD 与命令卡是 M8 完整 UI 对齐的主战场。本篇回答「egui HUD 资源与 FDF 声明式文法如何承接、命令卡如何分域」，覆盖 `hud.rs` / `fdf_layout.rs` / `melee/command_card.rs`。

## 2. 结论

`[已核]` `hud.rs` 定义 `HudSkinTextures`（`get` / `set` / `len` / `is_empty`）、`HudAssets` 与 `HudAssetError`，把本机导出的 UI 皮肤贴图映射成 egui 纹理；`real_map.rs` 的 `HUD_SKIN_SLOTS` 给出 31 个皮肤槽位（`crates/w3-client/src/hud.rs:57`；`crates/w3-client/src/hud.rs:77`；`crates/w3-client/src/hud.rs:142`；`crates/w3-client/src/hud.rs:149`；`crates/w3-client/src/real_map.rs:94`）。

`[已核]` `fdf_layout.rs` 是自研最小 FDF 文法子集：`NORM_UNITS = 1_000_000` / `NORM_WIDTH` / `NORM_HEIGHT` 归一化单位，`FdfFrameClass` 四类帧、`FramePoint` 与 `parse` / `rect_fraction` 提供声明式锚点解析（`crates/w3-client/src/fdf_layout.rs:26`；`crates/w3-client/src/fdf_layout.rs:34`；`crates/w3-client/src/fdf_layout.rs:43`；`crates/w3-client/src/fdf_layout.rs:69`；`crates/w3-client/src/fdf_layout.rs:86`）。

`[取舍]` `melee/command_card.rs` 把命令卡做成 4×3 网格：`GRID_WIDTH` / `GRID_HEIGHT` / `CARD_SLOTS` / `slot(x, y)`，`CardId` / `CardCommand` / `ButtonDef` / `CommandCard` 是分域结构；UI 文案走 i18n、不进日志 / 权威状态 / 状态哈希（`CODEBUDDY.md §3`）（`crates/w3-client/src/melee/command_card.rs:40`；`crates/w3-client/src/melee/command_card.rs:47`；`crates/w3-client/src/melee/command_card.rs:80`；`crates/w3-client/src/melee/command_card.rs:145`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `hud` | egui 皮肤纹理与 HUD 资源 | `crates/w3-client/src/hud.rs:142` |
| `fdf_layout` | FDF 文法子集与布局解算 | `crates/w3-client/src/fdf_layout.rs:34` |
| `melee/command_card` | 命令卡网格与按钮定义 | `crates/w3-client/src/melee/command_card.rs:145` |
| `real_map` | 本机 UI 明文与皮肤槽位 | `crates/w3-client/src/real_map.rs:197` |
| `melee/defs` | 命令卡分类常量 | `crates/w3-client/src/melee/defs.rs:136` |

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

## 5. 算法语义

`[已核]` `NORM_UNITS` / `NORM_WIDTH` / `NORM_HEIGHT` 把 FDF 坐标归一化成整数比例，`rect_fraction` 返回 `(i32, i32)`，`slot(x, y)` 把 4×3 网格折成槽位号；全部整数 / 结构化，不进权威状态（`crates/w3-client/src/fdf_layout.rs:26`；`crates/w3-client/src/fdf_layout.rs:86`；`crates/w3-client/src/melee/command_card.rs:47`）。

`[取舍]` `CATEGORY_SLOT_BASE` 给命令卡分类稳定位，`CardId` / `ButtonDef` 把 UI 按钮与语义命令分离；FDF 文法只借上游语义、不复制 Java 实现（`crates/w3-client/src/melee/defs.rs:136`；`crates/w3-client/src/melee/command_card.rs:80`）。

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
