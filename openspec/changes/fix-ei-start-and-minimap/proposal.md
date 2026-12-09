# Proposal

> 本轮只成文、不实施代码（apply 是后续独立会话）。用户 2026-12-09 人工验收发现两处缺陷并明确要求修复；leader 已按 `CODEBUDDY.md §8/§9` 走完 `reference-researcher` 参考对照（命中 `UPSTREAM.md` 矩阵 T3 / T5），报告结论逐条落在 `design.md`「## 参考项目对照」。规格门由人拍板、AI 不 self-approve，状态以 `decision-memo.md`「## 规格门」为准。

## Why

用户 2026-12-09 执行 `python tools/dazhang.py smoke -- --windows 1` 后人工验收判定两处缺陷（「这就是位置错了」「用真地图啊」，仓库文件外证据 / 人工确认项）：① 初始主城落在分矿位置而非 EI 地图 2 个初始出生点；② 小地图显示模糊（程序化纯色格底而非真实底图）。用户明确否定「拉远复核」的处置，要求按缺陷修，并要求「用真地图」（真实小地图底图）。这两处**不是**刚归档 `export-gltf-texture-case` 引入的回归（该 change 只修 glTF 贴图 URI 大小写，`openspec/changes/archive/` 历史快照）。

本 change 属玩法 change：开局 / 出生点属 **S1**（局域网联机对战，含真人 VS AI 敌人玩家）与 **S2**（回放逐帧哈希一致）；小地图迷雾 / 图标属 **S3**（4 种族功能做完，迷雾 / 隐身纳入 1.0）与 **S2**；不纳入 **N1–N6**（`WC3-MELEE-RULES.md:25-30,40-49`），尤其 N5 JASS / wtg 触发器 VM。需求源为该文的 **R1.1**（实体分类：主城建筑 / 金矿资源点）、**R1.4**（可移动性过滤，本 change 不生成 `Move`）、**R1.5**（采集，起始矿 / 分矿）、**R4.1**（城镇大厅是资源送回点）、**R10.1 / R10.5**（迷雾与表现层只读派生）、**R11.5**（重开沿用相同冻结定义与开局脚本）、**R12.1 / R12.2 / R12.4 / R12.7**（联机形态 / 命令帧同步 / 回放确定性 / AI 席位）、**R13.4**（`Alt`+`G` 小地图发信号）、**R13.5**（镜头平移 / 旋转 / 缩放界面键）、**R13.6**（表现层只读派生与确定性契约）、**R13.7**（现状差距如实登记）。规则编号引用只作需求依据，MUST NOT 冒充规则已实现（附录三态判定 / §14 第 5 条）。

## What Changes

- **主城落点与开局相机单源化**：冒烟入口链（`tools/lan_smoke.py` → `w3-client --example lan_melee` → `lan_launch.rs` / `lan_setup.rs` / `lan_start.rs` / `lan_seats.rs` 的 `SeatPlan::from_map` 与 `camera_pan(seat)`）统一把两席主城与一次性开局镜头焦点落在真实导出的 2 个 `sloc` 初始出生点；消除单机 `melee` 夹具硬编码 `LOCAL_START` / `AI_START` 与联机路径口径不一致（`setup.rs:34-60` / `camera.rs:31-35`）。依据 S1 / R1.1 / R4.1 / R11.5 / R12.1 / R12.7 / R13.5；轴向口径（是否 y 翻转 / `centerOffset` 符号 / 是否改判主城落点）属**参考缺口**，按 §8 回到人拍板，不在本轮臆造（`decision-memo.md` 待确认项 Q1）。
- **CPU 回归锁定轴向口径**：以一条 CPU 回归断言锁定「权威坐标 ↔ 地形 / 树 / 金矿 ↔ 相机 ↔ 小地图归一化轴」共用同一 WC3 坐标系与缩放口径（ADR 0004:24-26 f64 原样冻结、不平移），含 `CODEBUDDY.md §5` 形态①反向验证（改坏验红），**不再要求人工拉远复核**（用户已明确否定）。依据 R1.1 / R10.5 / R13.6。
- **真实小地图底图**：按参考对照「两级来源」（真实底图优先、缺图实时栅格化）把 HUD 小地图从 `MINIMAP_PROCEDURAL_GRID=32` 的逐格纯色底改为由本机合法导出地形 / 地表数据栅格化的真实底图（256 画布 / Nearest / 写入 Y 翻转），底图 / 单位点 / 视口框 / 迷雾叠加共用同一归一化轴；程序化底仅在缺图时显式降级并保留英文 `key=value` 日志（`reason=export_has_no_war3mapMap_png fallback=procedural_backdrop`）。依据 S3 / R10.1 / R10.5 / R13.4 / R13.7；栅格化产物一律留玩家本机、不入库（ADR 0001 / `UPSTREAM.md:92`）。留边锚冲突属**参考缺口**，按 §8 回到人拍板（Q2）。
- **BREAKING 边界（无）**：不新增 / 不改动 `w3-core` 权威状态、命令面、proto、`W3N1` 帧头、快照形状、`first_difference()`；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 **19** 不 bump、`REPLAY_VERSION` 仍 3、golden hash 不重取（沿用已批准「以改动前 HEAD 为准」口径；`crates/w3-core/examples/golden_hash.rs:950-953` 登记的 `0xe0710a1e0964aeef` 与实跑 `0x7a88bbf91c4e2e65` 的既有漂移不收口）。`config.toml.example:21-24` 的 `minimap_image` 仍为可选键、不新增强制配置，既有公开 API / 装配入口签名不变；主城落点与底图观感变化属缺陷修复、不破坏契约。
- **验收边界**：真窗口人工清单一律「待人工 / 不标通过」；本机 wgpu `acquire frame: Outdated` 登记为已知环境限制；参考缺口如实登记、不臆造。

## Capabilities

### New Capabilities

<!-- 无。本 change 只修改既有 capability，不新增近重复 capability（已按 `openspec list --specs` 与 `openspec instructions specs` 核对）。 -->

### Modified Capabilities

- `lan-playable-window`: ADDED 两条 requirement —— 「初始主城与开局镜头落在真实 `sloc` 出生点」与「CPU 回归锁定轴向口径」；沿用该 capability 既有「屏幕与指令主体均由本席派生」「地图槽位稳定映射并保留中立归属」契约（R1.1 / R10.5 / R12.1 / R12.7 / ADR 0004）。
- `rts-command-hud`: ADDED 两条 requirement —— 「真实小地图底图与显式降级」「小地图归一化轴与权威坐标对齐」；沿用该 capability 既有「小地图」「HUD 只读派生与不改确定性」契约（R10.1 / R10.5 / R13.4 / R13.6 / ADR 0002）。

> 两处 delta 均指向既有主 spec，不写 `## Purpose`（既有 capability 已有 Purpose，delta 的 Purpose 被忽略）。

## Impact

- **路线图阶段口径**：`CODEBUDDY.md §1` 记 P0–P6 全部已实施并归档；本 change **不属 P0–P5 新分期**，是 P6 可玩客户端之后的**维护 / 人工验收缺陷修复**（用户 2026-12-09 验收发现）。`config.yaml rules.proposal` 的「标明路线图阶段（P0-P5）」据此如实登记，不臆造新阶段编号。
- **ADR**：0001（资产 / 法律：真实底图栅格化产物与导出 PNG / JSON 一律不入库、`minimap_image` 可选、`WarsmashModEngine` AGPLv3 未命中、MIT `godot_warcraft3` 与 GPLv3 单向兼容 `:49`）、0002（确定性硬门禁：表现层只读派生、零权威状态改动、三版本号 19 不 bump、golden hash 不重取、形态①反向验证、跨平台确定性仍为待验证项不得声称达成）、0004（冻结坐标：f64 原样 1:1 冻结不平移、`centerOffset` 由 `origin` 承担）、0005（`W3N1` / proto canonical 约束不变、本 change 不触线格式）。ADR 记「为什么决定」、spec 记「系统该做什么」（`CODEBUDDY.md §8`）。
- **确定性契约**：`crates/w3-core/` 零改动，权威状态 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（当前 19）快照 / `first_difference()` / 30 Hz 整数帧 / `SimFixed` Q47.16 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / 稳定 `EntityId` 顺序全部不变；表现层与装配层只读派生、MUST NOT 反写模拟状态（R10.5 / ADR 0002 §5）。完成判据含重跑 `cargo test -p w3-core --test determinism`（零改动下的回归基线）与 `python tools/verify_all.py`。
- **资产 / 法律边界**：零暴雪资产、零 MPQ 派生 JSON / PNG / GLB / 音效入库；`war3mapMap.png` / `.blp` / `.tga`、`minimap.json`、导出 YAML / PNG 只留玩家本机、经 gitignored `config.toml` 读取（ADR 0001 / `UPSTREAM.md:92`）；五个参考项目只读、不复制代码，T7 `ConcordRTS` 明定不适用（`UPSTREAM.md:114`）。
- **代码 / 系统（apply 阶段，本轮只成文）**：定性边界为 `w3-client`（表现层 / 装配层）、可能的 `w3-export`（若栅格化由导出器产出 PNG）与 `openspec/`。按 `CODEBUDDY.md §9` owner 表如实登记**单一 owner = `client-owner`**（可写 `crates/w3-client/` / `crates/w3-render/`）；`w3-export` 栅格化路径在 §9 表中无对应 owner、不臆造，登记为 `decision-memo.md` 待确认项 Q3。一个 change 一个 owner，不同时改多个 owner 的文件。
- **依赖**：不新增第三方依赖；许可证核对点无需重评（仅触及 MIT `godot_warcraft3`，ADR 0001:49）。
