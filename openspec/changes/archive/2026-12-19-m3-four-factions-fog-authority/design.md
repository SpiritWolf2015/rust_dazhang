# Design — m3-four-factions-fog-authority

## Context

M1「真值与定义层拓扑」与 M2「订单 / 行为状态机与碰撞 / 寻路玩家分槽」均已归档，M3 的两个前置就绪（见 `proposal.md` 的 Why）。`w3-core` 已有 `FrozenDefinitions` 分层查表、`faction_mechanics` 昼夜 / 隐身权威集合、M2 新增的 `order_behavior` 顶层权威状态与四处同步范式；`openspec/specs/fog-of-war/spec.md` 末尾「口径变更登记（2026-12-18 用户拍板，待 M3 批次 delta 合并）」已明确：P8.5e 的表现层只读派生口径被 supersede，由 M3 的 `## MODIFIED Requirements` 合并收口。本 change 不另立帧阶段，30 Hz 整数帧、`SimFixed` Q47.16、稳定 `EntityId` 序与 `ExecuteFrame → PlayerId → Sequence → Arrival` 排序键不变（ADR 0002）。

## Goals / Non-Goals

- Goals：四族定义层承接与 U3 判据；迷雾 / 视野网格按玩家视角分槽成为权威状态并满足 ADR 0002 四处同步；`fog-of-war` 历史口径收口；表现层只读消费、不另立第二套网格。
- Non-Goals：不接通完整 JASS VM / 触发器与 AI 六类行为（归 M6）；不做能力 / 效果层全量（归 M4）；不做世界内容余项（归 M5）；不做地图编辑器 / 战役 / Mod API / 官方战网（N1–N6 / ADR 0003）；不改 `R-x.y` 规则条文正文；不新增玩家命令变体或扩展 `WorldView` / `EntityView`。

## Decisions

### D1 迷雾权威态按玩家视角分槽，由唯一状态所有者持有

依据 R10.5 / §0.3 T3 / `WC3-MELEE-RULES.md` §15 2026-12-18 拍板行（`[已核]` 拍板结论）与 `openspec/specs/fog-of-war/spec.md:197` 口径变更登记段。三态网格 / 当前可见 / 已探索层按 `PlayerId` 分槽落 `BTreeMap` 稳定键序，每帧固定工作量、稳定 `EntityId` 序结算，字段进四处同步。
备选：① 保留 P8.5e 表现层只读派生 —— 否决，与用户 2026-12-18 拍板直接冲突；② 各客户端各算一套"权威"网格 —— 否决，联机两端会读成不同结果、违反唯一状态所有者硬红线。
ADR 0002 影响：新增权威状态字段 MUST 同时进 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()`，并 bump 三版本号、旧版本明确拒绝、golden hash 按新实现如实重取；无 delta / 墙钟 / 渲染帧率 / `f32` / `f64`，命令排序键与帧阶段不变。

### D2 四族完整化走运行时导出定义 + U3 判据，数值不冻结

依据 S3 / R2 / R4 与 `docs/roadmap/1.0-gameplay-milestones.md` §8 M3 行（`[已核]` 结构契约）；M1 已确立按 `DefId` FNV 运行时派生注入 `FrozenDefinitions` 的先例。四族工人 / 建筑树 / 科技 / 英雄 / 特色单位的分类与解锁链经既有分层查表进入权威结算，暗夜夜间隐身与昼夜接到既有 `faction_mechanics` 权威集合。
备选：① 编译期冻结真值表进仓库 —— 否决，违反 ADR 0001 / ADR 0004 资产边界；② 只做已有两族 —— 否决，S3 要求四族功能做完且 M3 验收线明确 U3 判据。
ADR 0002 影响：默认中性时既有逐帧结算逐字节不变、不新增帧阶段 / 排序键；数值真值以本机合法导出表为准、运行时注入、不入库、不冻结进权威定义（`[待核]` 数值，ADR 0001 / 0004 / §14）。

### D3 `fog-of-war` 历史口径由 MODIFIED 合并收口，不追溯改写历史正文

依据 `openspec/specs/fog-of-war/spec.md:197` 口径变更登记段与「归档件四件套 / 历史主 spec 文字不追溯改写」先例。本 change 的 `specs/fog-of-war/spec.md` 用 `## MODIFIED Requirements` 完整改写与权威态冲突的 6 个 requirement（标题保留以匹配合并、正文首句明确 supersede），归档合并后主 spec 自相矛盾消除。
备选：① 直接改写历史主 spec 正文 —— 否决，破坏归档件历史沿革；② 只新增 capability 不动旧 spec —— 否决，主 spec 仍留「MUST NOT 进权威状态」与拍板冲突。
ADR 0002 影响：无新增契约，仅规格收口；实现侧仍按 D1 走 ADR 0002 全套。

### D4 表现层只读消费权威派生，不另立第二套网格

依据 R10.5 / R13.6 与 §0.3 T3（`[已核]` 边界）。迷雾 HUD / 小地图 / 雾遮罩只经 owned 只读投影取得权威派生，键位 / 命令卡 / 相机操作不生成权威命令，隔离回归保持哈希 / 快照逐字节一致。
备选：① 表现层另立网格做视觉插值 —— 否决，第二套网格与唯一写入者要求冲突；② 表现层直接读 `Snapshot` 可变集合 —— 否决，暴露可变内部集合。
ADR 0002 影响：只读投影不进哈希 / 快照 / `first_difference()`；权威派生本身已由 D1 覆盖。

## 参考项目对照

> 按 `docs/references/UPSTREAM.md`「按任务类型的强制参考矩阵」，本 change 命中 T1 / T3 / T4 / T5（主），T7 按「交叉参考注记」可选交叉，T2（M2 已归档）/ T6（线格式不变）仅作边界。`@S` = `core/src/com/etheller/warsmash/viewer5/handlers/w3x/simulation/`、`@U` = `core/src/com/etheller/warsmash/util/`（`docs/roadmap/1.0-gameplay-milestones.md:32`）；锚按固定提交 `f9e0aeed` / `305ea3a75` 只读实开，参考项目一律只读、不复制代码（ADR 0001）。

- **WarsmashModEngine**（AGPLv3，T4 主参考，`[已核]`）：每玩家一份 `CPlayerFogOfWar` 构造注入 `CPlayer`、双 buffer（fog / detection）+ 三态网格、`updateFogOfWar()` 每帧按玩家 → 单位 → 修饰符重算，`pathfindingProcessors[MAX_PLAYERS]` 同构分槽；四族 / 科技是数据分类字段而非白名单（`CUnitRace` 的 race 字段、`CUpgradeData` 的 `race` / `Requires` / `maxlevel` 列、`CSimulation` 构造注入 5 张 `C*Data`）。锚：`@S/players/CPlayer.java:77,79-80`；`@S/CSimulation.java:87-92,139-155,196-199,497-508`；`@S/players/vision/CPlayerFogOfWar.java:11-17,72-83,109-121`；`@S/trigger/enumtypes/CFogState.java:5-8`；`@S/data/CUnitRace.java:7-16`；`@U/WarsmashConstants.java:86-92`；`@S/data/CUpgradeData.java:34,42`；`WC3-MELEE-RULES.md:367`。借鉴：按玩家视角分槽、三态网格 + 已探索层 + 当前可见集合 + detection 层、每帧相位序、race 分类字段 / 查表分层 / 科技需求列 / 定义层 tier 解锁。不借鉴：AGPLv3 只借语义、不复制代码、不引入 Java / LibGDX / Netty 依赖；不借 `ByteBuffer` / `float` 坐标、`PATHING_RATIO=4` / `GRID_STEP=128` / `MAX_PLAYERS=28` / `1/20f` delta（里程碑 `:42`）；NAGA / DEMON / CRITTERS 扩展种族不作 1.0 四族；硬编码 `distance <= 16f` 猜测值（`WC3-MELEE-RULES.md:388`）与 `50,80` / `0.00,0.30` fallback（`:383,365`）明确不得借鉴。
- **vera20k**（GPLv3 + Section 7，T1 主参考，`[已核]`）：逐帧全状态哈希 + 回放重算校验（`--replay-verify` recorded state hashes checked during playback、`native_checksums` per-frame、watcher 对齐各玩家 checksum）。锚：`vera20k/docs/Networking.md:250-253,486,599`；`src/sim/world/world_hash.rs` 既有锚另见 `openspec/specs/fog-of-war/spec.md:25,114`。借鉴：各端逐帧哈希 / 快照一致与回放逐帧校验方法；2026-12-18 拍板后其 fog 进哈希做法由「对照差异、不借鉴」改为按权威态口径借鉴结构语义。不借鉴：RA2 专属部分与自有 `W3N1` 之外的线格式（ADR 0005）；Section 7 附加条款仅真复制代码时进入（ADR 0001:30，本次不复制）。
- **godot_warcraft3**（MIT，T3 / T5 主参考，`[已核]`）：U3 判据与 Melee 初始化动作表结构、批次判据、动作表昼夜开关语义、数值读 Def 不写死。锚：`docs/design/game/FACTION_UNIT_ROSTERS.md:4-5,9,226-230,232-238`；`docs/design/game/ORIGINAL_GAMEPLAY_FRAMEWORK.md:481`；`docs/design/game/ROADMAP.md:12,74-92`。不借鉴：其**原创三族**单位名 / 数值不是经典复刻（`WC3-MELEE-RULES.md:387`）、Godot / GDScript 不复制、派生 JSON / PNG 不入库（ADR 0001；`UPSTREAM.md:55-84`）；T4 明记「Melee 初始化动作表语义不在 Warsmash 固定提交内」。
- **rts_kernel_cs**（MIT，T2 边界，`[取舍]`）：不采用 `double` 路线与「不承诺跨平台确定性」。锚：`src/Rts.Kernel/SimulationTypes.cs:3`、`README.zh.md:7`、ADR 0002:15,18,78。本 change 不新做移动 / 寻路，迷雾权威态一律 `SimFixed` Q47.16 / 30 Hz 整数帧。
- **openwar3**（MIT，T7 可选交叉，`[待核]`）：仅借回放 / 联机状态校验工程实践（`replayHash.ts` state check、`replayState.ts` 每游戏秒状态轨）。锚：`docs/REFERENCES.md:3-5`、`docs/replays.md:5-15`、`docs/multiplayer.md:1-5`、`UPSTREAM.md:33-36`。其 README / docs 自述与实测结论一律 `[待核]`、不作本项目已验证事实、不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；不复制代码、不引入依赖、不作子模块，不得据其声称 ADR 0002 跨平台确定性已达成。
- **参考缺口（如实登记，不臆造）**：① 迷雾权威态四处同步的字段名 / 三版本号 bump 值 / golden hash / 旧版本拒绝码 / 表现层只读派生视图形状是 ADR 0002 / 0005 + R10.5 拍板的自有契约（`WC3-MELEE-RULES.md:57,229`），五个参考项目无答案，由本 design 自定；② 四族开局 / 主力组合清单与真值 `[待核]`（本机合法 1.27a 导出表 / 原版客户端人工核对；`docs/porting/warsmash/details/08-开局布阵与拾取添加混合语义.md:45,79` 明确固定提交只证装载链、不证 `MeleeStartingUnits*`）；③ 网格分辨率 / 三态编码 / detection 层是否进哈希属本项目取舍，回到人拍板。完整 JASS VM / 触发器与 AI 行为原语接通归 M6，本 change 不臆造行为真值；既有 porting 标注的 `[待核]` 项按 `CODEBUDDY.md §3` 保留原有核实状态。

## Risks / Trade-offs

- [Risk] 迷雾权威态字段若漏进任一处同步，会造成联机两端哈希分歧且快照恢复漂移 → Mitigation：ADR 0002 四处同步清单 + `first_difference()` 独立诊断名 + 缺陷态改坏验红（让字段漏进哈希 / 快照必失败）+ 双实例逐帧哈希回归。
- [Risk] `fog-of-war` 主 spec 6 个 MODIFIED requirement 若只改正文不改场景，归档合并会丢失既有 Scenario → Mitigation：每个 MODIFIED 块携带完整 requirement（含全部场景）改写，`openspec validate` 与归档前比对逐条复核。
- [Risk] 三版本号 bump 与 golden hash 重取若沿用旧值，会让旧快照 / 回放 / 包静默进入新权威流 → Mitigation：旧版本在解码 payload 前明确拒绝、保留既有 v21→v22 先例回归形态、golden hash 连跑两次实跑重取。
- [Risk] 四族条目数值若取合成猜测值，会被误当经典真值 → Mitigation：结构参数保持合成中性 / `[待核]`，数值真值以本机合法导出表为准、不冻结进权威定义（ADR 0001 / 0004）。
- [Trade-off] 四族完整化只落定义层承接与 U3 判据，不接通能力 / 效果层全量（归 M4）与 JASS AI（归 M6），M3 验收只覆盖「四族承接 + 迷雾权威态」的确定性与回归，不冒充 1.0 玩法完整。

## Migration Plan

按 ADR 0002 全套：新增迷雾分槽权威字段 → 四处同步 → `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 同步 bump → 旧版本明确拒绝 → golden hash 按新实现连跑两次实跑重取（不沿用旧值）→ `cargo test -p w3-core --test determinism` 与 `cargo test --workspace` 全绿 → `cargo fmt --all -- --check` → `python tools/scripts/verify_all.py`；ADR 0002 复核记录与规则文档 §15 / 附录覆盖对照同步。`fog-of-war` 主 spec 的 MODIFIED 收口在归档合并阶段完成。回滚：撤销实现并恢复三版本号，旧快照拒绝逻辑保留。

## Open Questions

无。行为原语真值接通归 M6，不改变本 change 的规格、方案与任务分解；若实施期发现必须新增 `CommandKind` 变体或扩展 `WorldView` / `EntityView`，MUST 回规格门重审，不静默扩范围。
