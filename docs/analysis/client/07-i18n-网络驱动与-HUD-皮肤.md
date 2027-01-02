---
status: 在写
owner: client-owner
crates: crates/w3-client/ crates/w3-net/
updated: 2027-01-02
---

# 07 i18n、网络驱动与 HUD 皮肤

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；UI 文案规则见 `CODEBUDDY.md §3`，网络会话见 [net/02](../net/02-会话与-relay-广播.md)。

## 1. 背景

客户端集成层还有三条横向链路：UI 文案国际化、网络会话驱动、程序化 HUD 皮肤。本篇回答「它们如何与权威状态解耦、底栏皮肤如何按只读 `HudModel` 绘制顶栏 chrome / 英雄头像列 / 命令卡 / 英雄面板 / 训练进度」，覆盖 `i18n.rs` / `net_driver.rs` / `hud_skin.rs`（`crates/w3-client/src/hud_skin.rs:225`；`crates/w3-client/src/hud_skin.rs:325`；`crates/w3-client/src/hud_skin.rs:932`；`crates/w3-client/src/hud_skin.rs:1037`）。

## 2. 结论

`[已核]` `i18n.rs` 的 `Texts` / `UiLocale` / `texts(locale)` / `menu_texts(locale)` / `ZH` / `ASCII` / `MenuTexts` / `MENU` 把 UI 文案做成编译期常量表；中文与 ASCII 两套文案按 locale 选择（`crates/w3-client/src/i18n.rs:12`；`crates/w3-client/src/i18n.rs:193`；`crates/w3-client/src/i18n.rs:200`；`crates/w3-client/src/i18n.rs:217`；`crates/w3-client/src/i18n.rs:314`；`crates/w3-client/src/i18n.rs:415`）。

`[已核]` `net_driver.rs` 的 `NetSessionDriver<T: Transport>` 把 `ClientSession` 与 `RtsMatch` 缝在一起：`new` / `with_definitions` 构造，`sim` / `session` / `session_mut` / `rejoin` / `rejoin_mut` 是只读 / 可变视图（`crates/w3-client/src/net_driver.rs:57`；`crates/w3-client/src/net_driver.rs:77`；`crates/w3-client/src/net_driver.rs:113`；`crates/w3-client/src/net_driver.rs:139`；`crates/w3-client/src/net_driver.rs:144`；`crates/w3-client/src/net_driver.rs:154`）。

`[取舍]` `hud_skin.rs` 的 `HUD_CARD_COLUMNS` / `HUD_CARD_ROWS` / `HUD_CARD_SLOTS` / `MINIMAP_PROCEDURAL_GRID` 与 `ConsoleLayout` / `procedural_minimap_backdrop` / `bottom_region_rects` / `skin_palette` 是程序化皮肤与布局；UI 文案不进日志、不进权威状态、不进状态哈希（`CODEBUDDY.md §3`）（`crates/w3-client/src/hud_skin.rs:21`；`crates/w3-client/src/hud_skin.rs:27`；`crates/w3-client/src/hud_skin.rs:139`；`crates/w3-client/src/hud_skin.rs:271`；`crates/w3-client/src/hud_skin.rs:1281`；`crates/w3-client/src/hud_skin.rs:1286`）。

`[已核]` 截图对照补齐后，`hud_skin.rs` 的 `draw_console` 按只读 `HudModel` 分区绘制：`draw_resource_strip` 显示 `gold` / `lumber` / `supply_used/supply_cap`、昼夜时钟与维护费档位，`draw_top_buttons` 给出 `Quests` / `Menu` / `Allies` / `Chat` 与胜者文本，`draw_hero_column` 绘制左侧英雄头像 / 等级 / HP-MP 双条，`draw_minimap_region` 消费小地图视野遮罩与标记；`draw_command_region` 按 `command_buttons` 绘制 12 格（空格禁用态、不复用为英雄装备格），动态图标优先 `skin.dynamic_icon(view.icon_index)`、缺图标回退 `command_icon`，禁用格只显示 tooltip 不提交命令；`draw_hero_panel` 绘制肖像 / 双条 / 技能网格 / 独立六格背包，`draw_training_progress` 绘制训练进度与队列格（`crates/w3-client/src/hud_skin.rs:225`；`crates/w3-client/src/hud_skin.rs:325`；`crates/w3-client/src/hud_skin.rs:384`；`crates/w3-client/src/hud_skin.rs:454`；`crates/w3-client/src/hud_skin.rs:774`；`crates/w3-client/src/hud_skin.rs:899`；`crates/w3-client/src/hud_skin.rs:932`；`crates/w3-client/src/hud_skin.rs:1037`；`crates/w3-client/src/hud_skin.rs:1185`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `w3-client/i18n` | UI 文案常量与 locale 选择 | `crates/w3-client/src/i18n.rs:193` |
| `w3-client/net_driver` | 会话与对局的驱动接缝 | `crates/w3-client/src/net_driver.rs:57` |
| `w3-client/hud_skin` | 程序化皮肤与 HUD 布局 | `crates/w3-client/src/hud_skin.rs:139` |
| `w3-net/session` | `ClientSession` | `crates/w3-net/src/session.rs:51` |
| `w3-core/sim_match` | `RtsMatch` 对局主体 | `crates/w3-core/src/sim_match.rs:431` |

`[已核]` `NetSessionDriver::sim()` 返回 `&RtsMatch`，`session()` 返回 `&ClientSession<T>`，驱动层不复制权威状态；`rejoin` 暴露重连控制器供断线重连（`crates/w3-client/src/net_driver.rs:139`；`crates/w3-client/src/net_driver.rs:144`；`crates/w3-client/src/net_driver.rs:154`）。

## 4. 调用链

`[已核]` 链路为「`ClientSession` 帧应用 → `NetSessionDriver` 驱动 → `RtsMatch` 权威状态 → 只读视图 → `hud_skin` 布局 / `i18n` 文案 → egui HUD」；`with_definitions` 在构造时注入冻结定义（`crates/w3-client/src/net_driver.rs:113`；`crates/w3-core/src/sim_match.rs:425`；`crates/w3-client/src/i18n.rs:200`）。

来源锚：`crates/w3-client/src/net_driver.rs:77`、`crates/w3-client/src/hud_skin.rs:21`

```mermaid
flowchart TD
    SESSION[ClientSession 帧应用] --> DRIVER[NetSessionDriver 驱动接缝]
    DRIVER --> SIM[RtsMatch 权威状态]
    DEF[with_definitions 冻结定义] --> DRIVER
    SIM --> VIEW[WorldView EntityView 只读视图]
    VIEW --> LAYOUT[ConsoleLayout bottom_region_rects]
    VIEW --> SKIN[procedural_minimap_backdrop skin_palette]
    I18N[texts menu_texts ZH ASCII] --> HUD[egui HUD]
    LAYOUT --> HUD
    SKIN --> HUD
```

上图节点对应 `crates/w3-client/src/net_driver.rs:77` 的驱动构造、`crates/w3-client/src/hud_skin.rs:21` 的命令卡布局与 `crates/w3-client/src/i18n.rs:200` 的文案选择，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `SESSION` / `DRIVER` / `SIM` | 会话、驱动与对局 | `crates/w3-net/src/session.rs:81` |
| `VIEW` | 只读视图 | `crates/w3-core/src/sim_match.rs:425` |
| `LAYOUT` / `SKIN` | 程序化皮肤 | `crates/w3-client/src/hud_skin.rs:271` |
| `I18N` / `HUD` | 文案与呈现 | `crates/w3-client/src/i18n.rs:217` |

底栏皮肤按只读 `HudModel` 分区绘制，禁用命令格与英雄装备格严格分离（`crates/w3-client/src/hud_skin.rs:932`）。

来源锚：`crates/w3-client/src/hud_skin.rs:225`、`crates/w3-client/src/hud_skin.rs:932`

```mermaid
flowchart TD
    MODEL[HudModel 只读快照投影] --> CONSOLE[draw_console ConsoleLayout]
    CONSOLE --> STRIP[draw_resource_strip gold lumber supply clock]
    STRIP --> TOP[draw_top_buttons Quests Menu Allies Chat upkeep]
    CONSOLE --> HEROCOL[draw_hero_column 头像等级 HP MP 双条]
    CONSOLE --> MINI[draw_minimap_region 视野遮罩与标记]
    CONSOLE --> CMD[draw_command_region 12 格与禁用态]
    CMD --> ICON[skin.dynamic_icon command_icon]
    CONSOLE --> HERO[draw_hero_panel 技能网格六格背包]
    CONSOLE --> TRAIN[draw_training_progress 队列进度]
    TOP --> EGUI[egui 只读呈现]
    HEROCOL --> EGUI
    MINI --> EGUI
    CMD --> EGUI
    HERO --> EGUI
    TRAIN --> EGUI
```

上图节点对应 `crates/w3-client/src/hud_skin.rs:225` 的底栏入口与 `crates/w3-client/src/hud_skin.rs:932` 的命令区绘制，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `CONSOLE` / `STRIP` / `TOP` | 顶栏资源、时钟与维护费 chrome | `crates/w3-client/src/hud_skin.rs:225`；`crates/w3-client/src/hud_skin.rs:325`；`crates/w3-client/src/hud_skin.rs:384` |
| `HEROCOL` / `MINI` | 英雄头像列与小地图遮罩 | `crates/w3-client/src/hud_skin.rs:454`；`crates/w3-client/src/hud_skin.rs:774` |
| `CMD` / `ICON` | 12 格按钮、禁用态与动态图标 | `crates/w3-client/src/hud_skin.rs:899`；`crates/w3-client/src/hud_skin.rs:932` |
| `HERO` / `TRAIN` | 英雄面板与训练进度 | `crates/w3-client/src/hud_skin.rs:1037`；`crates/w3-client/src/hud_skin.rs:1185` |

## 5. 算法语义

`[已核]` `texts(locale)` / `menu_texts(locale)` 是 `const fn`，`ZH` / `ASCII` / `MENU` 是编译期常量表；`HUD_CARD_SLOTS` 由列 × 行派生，`MINIMAP_PROCEDURAL_GRID = 32` 是程序化小地图网格（`crates/w3-client/src/i18n.rs:200`；`crates/w3-client/src/i18n.rs:208`；`crates/w3-client/src/i18n.rs:217`；`crates/w3-client/src/hud_skin.rs:25`；`crates/w3-client/src/hud_skin.rs:27`）。

`[已核]` `ConsoleLayout::with_projection` 从同一份只读 FDF 投影表装配三分区矩形、小地图开孔与稳定序槽位，空投影与 `new` 逐字节等价；`paint_skin` / `paint_skin_crop` 在 `TextureId` 缺失时不绘制（由程序化皮肤兜底），`paint_button_border` 只取 `human-activebutton.png` 四条边 UV（`edge = 0.18`）给可用按钮叠边框、中心留空给 i18n 标签；`draw_command_region` 在真值视图为空时按既有 12 格定义表构造兼容视图，`response.clicked() && !disabled` 才写 `interaction.command_hotkey` / `compat_action(view.command)`，禁用格不生成命令（R13.1）（`crates/w3-client/src/hud_skin.rs:153`；`crates/w3-client/src/hud_skin.rs:66`；`crates/w3-client/src/hud_skin.rs:92`；`crates/w3-client/src/hud_skin.rs:941`；`crates/w3-client/src/hud_skin.rs:1025`）。

`[取舍]` `NetSessionDriver` 用泛型 `T: Transport` 抽象传输，`session_mut` / `rejoin_mut` 是驱动侧可变入口但不持有权威状态；缺字体时以 ASCII 文案回落，属显式降级（`crates/w3-client/src/net_driver.rs:149`；`crates/w3-client/src/net_driver.rs:159`；`crates/w3-client/src/i18n.rs:314`）。

## 6. 局限与已知缺口

`[待核]` 内置 `epaint_default_fonts` 不含 CJK 字形，CJK 由本机合法导出字体运行时提供；字体许可证拍板归人工（`crates/w3-client/src/i18n.rs:314`）。

`[待核]` 真窗口双端联机 / 断线重连端到端实证归人工 / VM、AI 不代签；UI 文案不进日志与哈希（`crates/w3-client/src/net_driver.rs:154`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| 文案结构 | `crates/w3-client/src/i18n.rs:12` |
| locale 与选择函数 | `crates/w3-client/src/i18n.rs:193` |
| 中文 / ASCII 文案 | `crates/w3-client/src/i18n.rs:217` |
| 网络驱动结构 | `crates/w3-client/src/net_driver.rs:57` |
| 驱动构造 | `crates/w3-client/src/net_driver.rs:77` |
| HUD 布局常量 | `crates/w3-client/src/hud_skin.rs:21` |
| 程序化皮肤 | `crates/w3-client/src/hud_skin.rs:271` |
| `draw_console` / `draw_resource_strip` / `draw_top_buttons` | `crates/w3-client/src/hud_skin.rs:225`；`crates/w3-client/src/hud_skin.rs:325`；`crates/w3-client/src/hud_skin.rs:384` |
| `draw_hero_column` / `draw_clock` / `draw_minimap_region` | `crates/w3-client/src/hud_skin.rs:454`；`crates/w3-client/src/hud_skin.rs:556`；`crates/w3-client/src/hud_skin.rs:774` |
| `paint_skin` / `paint_skin_crop` / `paint_button_border` | `crates/w3-client/src/hud_skin.rs:66`；`crates/w3-client/src/hud_skin.rs:78`；`crates/w3-client/src/hud_skin.rs:92` |
| `draw_command_region` / `command_icon` | `crates/w3-client/src/hud_skin.rs:899`；`crates/w3-client/src/hud_skin.rs:932` |
| `draw_hero_panel` / `draw_training_progress` | `crates/w3-client/src/hud_skin.rs:1037`；`crates/w3-client/src/hud_skin.rs:1185` |
