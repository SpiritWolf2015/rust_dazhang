# Proposal — m8-full-ui-alignment

## Why

M0–M7 已全部归档（`docs/roadmap/1.0-gameplay-milestones.md:57`），1.0 人工验收第 5 项「像素 / 视觉对齐」暴露 UI 差距：`war3_lan` 前置菜单是 egui 默认控件（`crates/w3-client/src/menu/ui.rs:29-47`、`crates/w3-client/src/menu/window.rs:66`），对局 HUD 只是「本机 PNG 开孔 + 程序化色块 + egui 内置默认字体 ASCII 文案」（`crates/w3-client/src/hud_skin.rs:1-5`、`crates/w3-client/src/real_map.rs:84-88`、`crates/w3-client/src/i18n.rs:9-10`）；`docs/references/WC3-MELEE-RULES.md` §13.7 已把「R13.7 与当前实现的差距 `[取舍]`」如实登记，里程碑 `:72` 把像素 / 视觉对齐列为真窗口人工验收项。用户 2026-12-20 拍板「1.0版本添加完整 UI 对齐（FDF 布局解析、菜单皮肤、CJK 字体/i18n），新建change实现」，正式扩 1.0 范围并新增 M8（按 §14 第 2 条注明日期与依据）。

本 change 属玩法 change，规则依据 `WC3-MELEE-RULES.md` §13 R13.1 / R13.6 / R13.7、§1 R1.4（建筑 / 资源点 MUST NOT 响应 `Move`，本 change 不改输入翻译链）与 1.0 范围 S1–S6；N1 纯本地单机对局 / N2 地图编辑器 / N3 自定义地图 / N4 剧情战役 / N5 官方战网 / N6 暴雪资产入库一律不放开（ADR 0003、`WC3-MELEE-RULES.md §0.2`）。路线图阶段：P0–P6 已实施并归档（`CODEBUDDY.md §1`），M1–M7 里程碑全部归档、无 active change，本 change 为用户拍板新增的 M8。

## What Changes

- **FDF 布局解析**：扩展 `w3-export` 从本机合法 MPQ 导出 FDF / 界面明文与本机客户端字体到 `local_data/`（新增可选本机导出目录与 gitignored `config.toml` 键），按 `WarsmashModEngine` `fdfparser/` 语义自研解析（AGPLv3 只读语义参考、不复制代码、不引入 Java / LibGDX / Netty 依赖），布局派生为表现层只读，MUST NOT 进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`。**BREAKING** 仅指导出产物与 `config.toml` 契约，不改运行时 API 与三版本号；缺源数据显式降级到既有程序化皮肤并以英文结构化 `key=value` 日志报告，不静默伪造布局。
- **菜单皮肤**：前置菜单由 egui 默认控件改为用本机导出 UI PNG（VM `local_data/textures/UI` 实测 1571 张真实导出 PNG）拼装的经典皮肤，保持只读 `MenuState` → `MenuAction` 链路与 i18n 边界不变（`crates/w3-client/src/menu/ui.rs`、`crates/w3-client/src/menu/window.rs`），所有皮肤资源运行时读玩家本机、不入库。
- **CJK 字体 / i18n**：运行时加载本机客户端导出字体（用户拍板，ADR 0001 路径 A：运行时读玩家本机合法导出、不入库），`crates/w3-client/src/i18n.rs` 文案由 ASCII 扩为中文，UI 文案 MUST NOT 进日志 / 权威状态 / 状态哈希（`CODEBUDDY.md §3`）；字体许可证与 ADR 0001 资产边界复核结论如实登记（许可证变更属人工独占）。字体 / 皮肤不可用时显式降级、MUST NOT 改变模拟推进。
- **就地订正既有禁令**：`openspec/specs/rts-command-hud/spec.md`「MUST NOT 使用 MPQ 派生字体或向仓库提交字体文件；中文上屏（CJK 字形）SHALL 留后续独立 change」与 `openspec/specs/playable-window-entry/spec.md`「MUST NOT 运行时读取本机字体路径（ADR 0001）」与本次拍板冲突，按 §14 第 2 条注明日期与依据就地收口为主 spec MODIFIED delta，不追溯改写归档件；「不向仓库提交字体文件 / 导出数据不入库」红线不放宽。
- **1.0 范围与里程碑同步**：`WC3-MELEE-RULES.md` §0 范围 / §13.7 现状补记 / §15 变更记录、`docs/decisions/0003-scope.md`、`docs/roadmap/1.0-gameplay-milestones.md` 新增 M8 与 §8 进度登记；参考项目数量仍五个（`UPSTREAM.md` 矩阵），不改 S1–S6 与 N1–N6 既有条文编号。
- **确定性边界**：`crates/w3-core/` 预期零改动，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套 24、golden hash `0x04767bcef9797bc6` 不变；零新增权威状态字段，故 ADR 0002 §6-8 四处同步 / bump 全套 / golden hash 重取不触发（M1 第八块 / M6 先例）。

## Capabilities

### New Capabilities

- `fdf-ui-layout`: FDF / 界面明文的本机合法导出、自研解析与表现层只读布局派生（锚点 / 继承 / 分辨率无关布局），缺源数据中性回落、零资产入库。
- `classic-menu-skin`: 前置菜单经典皮肤拼装（本机导出 UI PNG），只读 `MenuState` → `MenuAction` 链路与 i18n 边界不变。
- `cjk-i18n`: 本机客户端导出字体的运行时加载与中文 i18n 文案，字体 / 文案不进日志 / 权威状态 / 哈希 / 快照。

### Modified Capabilities

- `native-asset-export`: 导出器覆盖从 MPQ 解包 + SLK/txt + 地图 + BLP→PNG + MDX→glTF + 音效扩展到 FDF / 界面明文与本机字体导出（新增可选本机导出目录、产物不入库）。
- `content-import`: 本机 gitignored 配置键从既有集合扩到 FDF / 字体目录，缺项显式降级、不静默回落合成默认。
- `rts-command-hud`: 就地订正「MUST NOT 使用 MPQ 派生字体」为「运行时读本机合法导出字体、不入库」，并把 HUD 布局改为 FDF 派生（仍只读、仍 12 格命令卡、R1.4 过滤不变）。
- `playable-window-entry`: 就地订正「MUST NOT 运行时读取本机字体路径」为「可选运行时读本机合法导出字体」，保留 `default_fonts` 中性回落与不复制字体文件进仓库。

## Impact

- 代码：`crates/w3-export/`（新增 FDF / 字体导出与解析单测）、`crates/w3-content/`（可选，新增布局 / 字体读取）、`crates/w3-client/`（`menu/ui.rs` / `menu/window.rs` 皮肤、`hud_skin.rs` 布局派生、`i18n.rs` 中文文案、`real_map.rs` 配置键与装配）、`config.toml.example`；`crates/w3-core/` 零改动，表现层 MUST NOT 反写权威状态。一个 change 一个 owner，apply 由对应 owner 串行批次承接。
- 验收：FDF 解析与布局派生的 CPU 回归（缺源中性回落 / 锚点 / 继承 / 稳定序）、菜单皮肤与 CJK 文案的只读边界回归、形态①元断言 / 形态② A-B 改坏验红、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`、编码 / 代码规模基线；真窗口「像素 / 视觉对齐」人工验收归人工逐项给结论，未标通过一律如实登记，不以 CPU 回归 / 离屏截图 / 同机结果代签。
- 资产 / 法律：FDF 明文、UI PNG、导出字体一律运行时读玩家本机合法导出、不入库（ADR 0001 路径 A / ADR 0004）；字体许可证与 GPLv3 兼容性、ADR 0001 复核记录由人工核对；`WarsmashModEngine`（AGPLv3）`fdfparser/` 仅借语义、不复制代码、不引入 Java / LibGDX / Netty 依赖；`openwar3`（MIT）只读工程实践、其 README / docs 自述结论不作本项目已验证事实（`UPSTREAM.md` 矩阵 T3 / T4 / T5 / T7）。
- 确定性：ADR 0002 六项契约与 ADR 0005 `W3N1` 25B 头 + protobuf canonical 一律不变；仅在实施期确需新增权威状态字段 / 改线格式时才按 ADR 0002 §6-8 / ADR 0005 §3 走四处同步、版本拒绝全套与 golden hash 实跑重取，否则按 M6 先例不 bump 并登记理由；macOS / ARM64 / 其它 rustc 版本确定性仍待人工 / 待 VM。
