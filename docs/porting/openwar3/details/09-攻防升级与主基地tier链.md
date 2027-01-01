---
status: 在写
owner: port-doc-syncer
token: openwar3
updated: 2027-01-02
---

# 09 攻防升级与主基地 tier 链（`setBuildUpgr` / `upgradeExisting` / `Research`）

> 本文件是 [`docs/INDEX.md`](../../../INDEX.md) 权威等级表的 **L3 推导层、非权威**，只记录对 `openwar3` 固定提交 `f66d2830`（`docs/references/UPSTREAM.md:15`，MIT，矩阵 T4 主参考 + T7）的**只读考古推导、对照与取舍**，不覆盖 `CODEBUDDY.md`、`docs/references/WC3-MELEE-RULES.md`、ADR 与 `openspec/specs/`。总入口 [`../../00-索引.md`](../../00-索引.md)，token 索引 [`../00-索引.md`](../00-索引.md)，参考对照底稿 `openspec/changes/ai-research-and-tiers/design.md:46,52-55`，横向对照目录 [`../../comparison/00-索引.md`](../../comparison/00-索引.md)。全部上游锚写 `openwar3/<path>:<行号>` 或 `<项目>/<path>:<行号>`，均由本机 checkout 的 `git show f66d2830:<path> | nl -ba` / `git show 18b7a70:docs/roadmap/NEXT.md | nl -ba` / `git show 305ea3a75:<path> | nl -ba` 逐锚实测可打开（`bad=0`），不沿用旧提交行号、不按已前进的工作树 HEAD `9eea70c3` 取行号（`docs/references/UPSTREAM.md:38`）；图按符号名定位、行号只作复核入口（`docs/porting/00-索引.md:71-75`）。MIT 与 GPLv3 单向兼容，按 ADR 0001 2026-12-26 复核记录允许用 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块（`docs/decisions/0001-license.md:17,59`）；K3 对照项目 `godot_warcraft3`（`18b7a70`，`docs/references/UPSTREAM.md:100`，MIT，矩阵 T3）、K4 对照 token `vera20k`（`305ea3a75`，`docs/references/UPSTREAM.md:11`，GPLv3 + Section 7，矩阵 T1，`docs/references/UPSTREAM.md:98`）按既有 token→目录映射登记；`W3AndroidEngine`（AGPLv3，`docs/references/UPSTREAM.md:14`）本主题无新命中、只作既有边界参考且优先级低于 `openwar3`（`docs/references/UPSTREAM.md:122-128`）。

## 1. 背景

伞 change `ai-behavior-full-completion-milestone` 第 7 项子 change `ai-research-and-tiers` 的 `tasks.md` §3.3 要求按上游 token `openwar3` 完成 details 条目 / 最近索引 / 对照表回写（`openspec/changes/ai-research-and-tiers/tasks.md:19`）。本篇回答四个上游结构问题：**四族攻防升级行怎样按调用顺序声明且被主城 tier 分层门控、tier 为什么是既有主城的升级而不是新建筑、研发与 tier 升级在预算循环和权威侧各走哪一道门、以及定义层 tier 分层解锁与内核帧编排的对照边界在哪里**；对应 `openspec/changes/ai-research-and-tiers/design.md:52-55` 的 K1 / K2 / K3 / K4 结论。业务规则仍以 `docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1` 与 §0.3 T5 为唯一权威（`docs/references/WC3-MELEE-RULES.md:61,253`），数值真值仍运行时读玩家本机合法导出表（ADR 0004）；`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-23`）一律不作本项目已验证事实（`docs/references/UPSTREAM.md:46,106`）。K3 属矩阵 T3 数据分层边界、K4 属 T1 内核确定性 / 全状态哈希边界（`docs/references/UPSTREAM.md:98,100`），按既有 token→目录映射登记，不改权威矩阵。

### 1.1 一图速览（先看这张，再看分图）

`[已核]` 图 1.1 把全篇串起来：四族脚本 `doUpgrades` / `buildSequence` 按调用顺序写 `setBuildUpgr` 与 `setBuildUnit` 行（`openwar3/src/ai/human.ts:66-130`、`openwar3/src/ai/orc.ts:165-211`），`buildPass` 把 `buildSequence` 排在 `runBuildLoop` 之前（`openwar3/src/ai/index.ts:248-266`），`setProduce` 先试 `upgradeExisting` 再回落 `placeStructure`（`openwar3/src/ai/aiPlayer.ts:1095-1132`），本项目 `select_research` / `select_town_hall_upgrade` 从冻结真值取候选后仍走 `validate_gameplay_command` + `apply_gameplay` 同一门（`crates/w3-core/src/ai_research_tier_rules.rs:152,173`；`crates/w3-core/src/ai_decision_pass.rs:334-505`）。

```mermaid
flowchart LR
  SCRIPT["四族脚本 doUpgrades / buildSequence 按调用顺序推 BuildRow"]
  TIER["townCountDone KEEP / CASTLE / TREE_AGES 门槛"]
  PASS["buildPass: buildSequence 后 runBuildLoop"]
  LOOP["runBuildLoop: startUpgrade / startUnit / startExpansion"]
  PRODUCE["setProduce: upgradeExisting 先于 placeStructure"]
  AUTH["authority: research / upgradebuilding 判据与扣费"]
  QUEUE["BuildingState.queue: research / upgrade 作业"]
  DONE["tickBuildings 到期 setResearchLevel / morphUnit"]
  OUR["ResearchAdmission owned 只读投影"]
  RULES["select_research / select_town_hall_upgrade"]
  GATE["validate_gameplay_command 加 apply_gameplay 同一门"]
  SCRIPT --> TIER --> PASS --> LOOP --> PRODUCE --> AUTH --> QUEUE --> DONE
  PRODUCE -.->|"只借路由顺序"| OUR
  AUTH -.->|"只借准入形状"| OUR
  OUR --> RULES --> GATE
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 四族升级行与 tier 门槛 | `setBuildUpgr` / `setBuildUnit` / `KEEP` / `CASTLE` | `openwar3/src/ai/human.ts:66-130`、`openwar3/src/ai/orc.ts:88-158` | `[已核]` |
| pass 内顺序 | `buildPass` / `buildSequence` / `runBuildLoop` | `openwar3/src/ai/index.ts:244-266` | `[已核]` |
| 预算与生产路由 | `startUpgrade` / `setProduce` / `upgradeExisting` / `placeStructure` | `openwar3/src/ai/aiPlayer.ts:860-895,1095-1132,1276-1296` | `[已核]` |
| 权威侧判据与队列 | `research` / `upgradebuilding` / `enqueueResearch` / `enqueueUpgrade` | `openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:7347-7366` | `[已核]` |
| 完成落地 | `tickBuildings` / `setResearchLevel` / `morphUnit` | `openwar3/src/sim/world.ts:9656-9698` | `[已核]` |
| 本项目纯函数准入 | `ResearchAdmission` / `select_research` / `select_town_hall_upgrade` | `crates/w3-core/src/ai_research_tier_rules.rs:36,152,173`；`crates/w3-core/src/ai_decision_pass.rs:459-487` | `[取舍]` |

## 2. 结论

`[已核]` **K1：四族升级行是「按调用顺序累积的有序 `BUILD_UPGRADE` 行」，等级目标由主城 tier 分层门控**：`setBuildUpgr(level, item)` 在 `setBuildAll` 后 push 一条 `{ type: BUILD_UPGRADE, qty: level, item, town: -1 }`，newbie 难度只留 `level === 1`（`openwar3/src/ai/aiPlayer.ts:723-748`；`:641-651`）；`doUpgrades` 先读 `townCountDone(KEEP)` / `townCountDone(CASTLE)` 再分支出 1 / 2 / 3 级武器护甲行，人族 `UPG_WOOD` 随 `KEEP` / `CASTLE` 升 1 / 2 级、`UPG_ARMOR` / `UPG_MELEE` / `UPG_RANGED` / `UPG_LEATHER` 按 `smithDone` ∧ `keepDone` ∧ `castleDone` 逐级累加（`openwar3/src/ai/human.ts:66-130`）；兽族以 `fortressDone` / `strongholdDone` 三分支选 1 / 2 / 3 级（`openwar3/src/ai/orc.ts:88-158`）；暗夜以 `agesDone` / `eternityDone` 嵌套给 `UPG_STR_MOON` / `UPG_MOON_ARMOR` 等升级加层（`openwar3/src/ai/elf.ts:99-175`）；不死以 `hallsDone` / `citadelDone` 给 `UPG_CR_ATTACK` 等四行加层（`openwar3/src/ai/undead.ts:88-143`）。`buildSequence` 里升级行与建筑行**混排在同一条有序阶梯**：人族 `KEEP` 行之后紧跟 `UPG_DEFEND` / `UPG_ARMOR` / `UPG_MELEE`，`townCountDone(KEEP) < 1` 即 return，之后才 `CASTLE` 与 2 级 `UPG_ARMOR` / `UPG_WOOD`（`openwar3/src/ai/human.ts:132-207`；`:183-193`）；兽族 `STRONGHOLD` 前后穿插 `UPG_ORC_MELEE` 1 / 2 级（`openwar3/src/ai/orc.ts:165-211`；`:201-208`）；暗夜 `TREE_AGES` 之后才 `UPG_STR_MOON` / `UPG_MOON_ARMOR`（`openwar3/src/ai/elf.ts:183-217`；`:208-213`）；不死 `NECROPOLIS_2` 与 `UPG_CANNIBALIZE` / `UPG_FIEND_WEB` 交错（`openwar3/src/ai/undead.ts:150-180`；`:165-174`）。

`[已核]` **K2：tier 是既有主城的 UPGRADE，不是另建一座；研发与 tier 升级共用一条预算阶梯但路由不同**：`setProduce` 注释明写三件事共用一个名字——单位在 `Trains` 列表训练、结构由工人 `Builds` 放置、tier（`KEEP` / `STRONGHOLD` / `TREE_AGES`）是**已有建筑的升级**且「the upgrade route is tried first」，否则 AI 永远停在 tier 1（`openwar3/src/ai/aiPlayer.ts:1095-1132`）；`runBuildLoop` 逐行遇 `BUILD_UPGRADE` 走 `startUpgrade`（买不起只跳过、不 halt），遇 `BUILD_UNIT` 走 `startUnit`（首个买不起即 return，`releaseStall` 是唯一放行阀）（`openwar3/src/ai/aiPlayer.ts:860-895`；`:1001-1029`）；`startUpgrade` 用 `upgradeLevelOrQueued` 取下一级、查 `host.upgrades.cost(id, next)`、`setUpgrade` 成功后才从 `totalGold` / `totalWood` 扣费，避免同行预算被重复花掉（`openwar3/src/ai/aiPlayer.ts:1031-1060`）；`setUpgrade` 只挑完工、队列空且 `tech.researches(b.typeId)` 含该 id 的建筑下发 `c: "research"`（`openwar3/src/ai/aiPlayer.ts:1410-1419`）。`upgradeExisting` 从 `upgradeCandidates` 取 `c: "upgradebuilding"`，`upgradeSources` / `rowCost` 用 `tech.get(b.typeId).upgrade` 判「这一行是否本来就是升级」并按两座建筑的**差价**计价（`openwar3/src/ai/aiPlayer.ts:1276-1296`；`:1310-1368`）；`holdForUpgrades` 把本 pass 打算升级的主城从 `trainUnits` 池里摘出，使该主城在 tier 行被读到时是 IDLE（`openwar3/src/ai/aiPlayer.ts:951-999`）；`buildPass` 的稳定顺序是 `peonAssignment` → `buildSequence` → `runBuildLoop` → `spendSkillPoints` → `entangleMines`（`openwar3/src/ai/index.ts:244-266`）。

`[已核]` **K3：定义层 tier 分层解锁只作机制与数据分层对照，不锚升级费用**：`godot_warcraft3` 的冲刺表把「主城 Keep `htow→hkee`」与「铁匠武器 / 护甲升级」分别登记为 `building_upgrade` 与 `Rhme/Rhar/...` + `TechPresence` 加成两条独立功能项（`godot_warcraft3/docs/roadmap/NEXT.md:66-67`），矩阵 T3 边界见 `docs/references/UPSTREAM.md:100`；本项目定义层把 `tier_requirements` 作为「`DefId` → 所需 tier」的冻结需求链、`upgrades` 作为冻结升级类别表，两者都按稳定 `DefId` 序进 `compute_defs_hash` 的定义身份（`crates/w3-core/src/gameplay.rs:435-439`；`:606-625`）。K3 **只锚机制与数据分层、不锚任何升级费用**，资产与派生数据不入库（`docs/decisions/0001-license.md:17,59`）。

`[已核]` **K4：帧编排 / 全状态哈希只作设计对照，ADR 0002 契约一律不触碰**：`vera20k` 的 `VERSION` 先于 payload 解码的 `peek` 版本拒绝门禁、`FrameInfo` / `FrameInfoCompareGate` 带内比较、`CHECKSUM_INTERVAL` 采样与 `LAYER_RULES` 依赖纪律是一套自有 lockstep 工程实践（`vera20k/services/relay-protocol/src/envelope.rs:9,29,160-161`；`vera20k/src/sim/command_queue/checksum.rs:17,97,155,228`；`vera20k/services/relay-protocol/src/sequenced.rs:56-58`；`vera20k/src/architecture_guards.rs:27-40`），`src/net/` 为目录级对照锚（`docs/references/UPSTREAM.md:98`）；RA2 专属格式 / 数值不作 WC3 事实来源，本项目以 `docs/decisions/0002-determinism.md` 的 Q47.16 定点数 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照与 `docs/decisions/0005-protobuf-payload.md:34-44` 的 canonical 线格式为准。

`[取舍]` **本项目 v32 真值研发链只借「升级行顺序语义 + tier 分层前置 + 单一准入门」**：`ai_research_tier_rules.rs` 是 201 行纯函数规则层，`ResearchAdmission` 为 owned 只读投影，`ResearchCandidate` / `TierUpgradeCandidate` 为全整数候选，`resolve_research_row` 从 `upgrade_costs()` × `tier_requirements` 双真值登记的 `BTreeMap` 稳定 `DefId` 序取首个命中，`research_admission` 六道门（需求链非空 / 已登记需求 / 当前 tier ≥ 需求 tier / 费用真值且 `required_tier` 满足 / 未完成且无进行中 / 金木足额）逐条只读冻结真值，`select_research` 与 `select_town_hall_upgrade` 各取首个通过者（`crates/w3-core/src/ai_research_tier_rules.rs:36,49,62,76,84,96,113,152,173`）；主城链由 `TownHallTier::successor` + `TownHallConstants::cost(T2/T3)` + `tier_chain_unlocks` 组成，目标 tier 有链登记解锁项才放行、`town_hall_queue` 幂等（`crates/w3-core/src/ai_research_tier_rules.rs:173`；`crates/w3-core/src/sim_match_world.rs:1109,1138,1149`）。费用取 `UpgradeCostDef.gold_cost_base` / `lumber_cost_base`（`crates/w3-core/src/gameplay_truth_tables.rs:55,113,139,144`），`research()` 与决策侧共用 `research_admission` 同一门并复核 `tier_requirement_met`、按真值扣 gold / lumber（`crates/w3-core/src/sim_match_items_faction.rs:206,242,265`；`crates/w3-core/src/sim_match_world.rs:1059`）；`Research` / `UpgradeTownHall` 是既有命令面、经 `validate_gameplay_command` 同一门，空 `tier_requirements` 显式拒单、不产生部分写入、不把空需求链当恒 true 放行（`crates/w3-core/src/ai_research_tier_rules.rs:76,113`；`crates/w3-core/src/ai_build_array_rules.rs:530-545,573-598,674-679`）。数值 `[待核]` 由 `with_upgrade_costs` / `with_town_hall_upgrade` 运行时注入，并经 `0xA2` 定义哈希尾段进 `defs_hash` / `content_hash`（`crates/w3-core/src/gameplay.rs:700-706,810`；`crates/w3-core/src/gameplay_truth_tables.rs:113`）；以上只作对照登记，**不作 WC3 玩法 / 数值 / 规则事实来源、不冒充「`R-x.y` 已实现」**（`docs/references/WC3-MELEE-RULES.md:61`）。

`[待核]` 只留两类并写清「谁、用什么、怎么消」（`CODEBUDDY.md §3`）：① **数值真值**（升级 ID / 费用 / 前置 / tier 门槛，`openwar3/src/ai/human.ts:75-111`；`openwar3/src/ai/aiPlayer.ts:1031-1060`）由 `content-owner` + **人工**用玩家本机合法导出表与原版客户端 tooltip / 实战观测核对后按 ADR 0004 运行时注入、不冻结进编译期常量；② **真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / `cargo test -p w3-core --test determinism`** 由**人工 / VM**逐项给结论，AI 不代签（`openspec/changes/ai-research-and-tiers/tasks.md:15-17,23`）。`[已核]` 只表示固定提交锚可打开 + 上游自身机制已读，不冒充本项目已验证事实或 WC3 规则 / 数值真值（`docs/porting/00-索引.md:58-67`）。

## 3. 关键类

| 类 / 模块 | 职责 | 上游锚 | 状态 |
|---|---|---|---|
| 四族 `*.ts` 升级函数 | `doUpgrades` 按主城 tier 分层出 `setBuildUpgr(level, item)` 行 | `openwar3/src/ai/human.ts:66-130`、`openwar3/src/ai/orc.ts:88-158`、`openwar3/src/ai/elf.ts:99-175`、`openwar3/src/ai/undead.ts:88-143` | `[已核]` |
| 四族 `*.ts` 建造阶梯 | `buildSequence` 把 `setBuildUpgr` 与 `setBuildUnit` 混排成同一条有序行 | `openwar3/src/ai/human.ts:132-207`、`openwar3/src/ai/orc.ts:165-211`、`openwar3/src/ai/elf.ts:183-217`、`openwar3/src/ai/undead.ts:150-180` | `[已核]` |
| `aiPlayer.ts`：行结构 | `BuildRow` / `buildList` / `BuildRow.type` 四类 / `upgradeHold` | `openwar3/src/ai/aiPlayer.ts:94-101,311,327-329` | `[已核]` |
| `aiPlayer.ts`：行写入 | `initBuildArray` / `setBuildAll` / `makeable` / `setBuildUnit` / `setBuildUpgr` / `setBuildUpgrSaved` / `researchDue` | `openwar3/src/ai/aiPlayer.ts:641-651,656-697,723-748,750-760` | `[已核]` |
| `aiPlayer.ts`：预算与分派 | `runBuildLoop` / `holdForUpgrades` / `startUnit` / `startUpgrade` / `rowCost` / `setProduce` / `upgradeExisting` / `placeStructure` / `setUpgrade` | `openwar3/src/ai/aiPlayer.ts:860-895,951-999,1001-1029,1031-1060,1095-1132,1276-1296,1310-1368,1371-1375,1410-1419` | `[已核]` |
| `index.ts` | `buildPass` 的同 pass 稳定顺序 | `openwar3/src/ai/index.ts:244-266` | `[已核]` |
| `authority.ts` | `jobCost` / `research` / `upgradebuilding` 的等级派生、前置与差价扣费 | `openwar3/src/game/authority.ts:123-136,1443-1504` | `[已核]` |
| `world.ts`：队列 | `enqueueResearch` / `enqueueUpgrade` / `playerResearching` / `isUpgrading` / `tickBuildings` / `payJobFood` | `openwar3/src/sim/world.ts:7347-7366,7377-7408,9532-9538,9656-9698` | `[已核]` |
| K3 / K4 对照 | `godot_warcraft3` 冲刺表的 `building_upgrade` / 铁匠升级项；`vera20k` 版本拒绝与带内比较 | `godot_warcraft3/docs/roadmap/NEXT.md:66-67`；`vera20k/services/relay-protocol/src/envelope.rs:9,29`；`docs/references/UPSTREAM.md:98,100` | `[已核]` / `[取舍]` |
| 本项目 `ai_research_tier_rules.rs` | `ResearchAdmission` / `ResearchCandidate` / `TierUpgradeCandidate` 与六个纯函数准入 | `crates/w3-core/src/ai_research_tier_rules.rs:36,49,62,76,84,96,113,152,173` | `[取舍]` |

### 3.1 字段形状与所有权边界（组织图）

`[已核]` 图 3.1 用类 / 字段名表达「脚本行 → 有序 `BuildRow` → 预算与准入 → 权威侧队列 → 定义身份」的五层边界（`openwar3/src/ai/aiPlayer.ts:94-101,641-651,1031-1060,1095-1132`；`openwar3/src/sim/world.ts:7347-7366`）；虚线表示本项目是另一套整数帧权威态契约、只作形状对照（`crates/w3-core/src/ai_research_tier_rules.rs:36,113`）。

```mermaid
flowchart TD
  SCRIPT["四族脚本：doUpgrades / buildSequence"]
  ROWS["AiPlayer：buildList / BuildRow / type 与 qty"]
  TECH["AiPlayer：makeable / techMeets / researchDue"]
  BUDGET["AiPlayer：startUpgrade / startUnit / rowCost"]
  ROUTE["AiPlayer：setProduce / upgradeExisting / placeStructure"]
  EXEC["host.execute：research / upgradebuilding"]
  AUTH["Authority：researchLevel / meets / queueFull"]
  JOB["BuildingState.queue：research / upgrade"]
  OUT["tickBuildings：setResearchLevel / morphUnit"]
  OUR["ResearchAdmission：completed / in_progress / town_halls / town_hall_queue"]
  RULES["FrozenDefinitions：upgrade_costs / tier_requirements / town_hall"]
  OUTCOME["Vec&lt;GameplayCommandKind&gt;：Research / UpgradeTownHall"]
  SCRIPT -->|"按调用顺序 push"| ROWS
  TECH -->|"只留 makeable 行"| ROWS
  ROWS --> BUDGET --> ROUTE --> EXEC --> AUTH --> JOB --> OUT
  OUR -.->|"owned 只读投影"| RULES
  RULES -.->|"冻结真值准入"| OUTCOME
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 四族升级与建造行 | `setBuildUpgr` / `setBuildUnit` / `KEEP` / `STRONGHOLD` | `openwar3/src/ai/human.ts:183-193`；`openwar3/src/ai/orc.ts:201-208` | `[已核]` |
| 行结构与可造性 | `BuildRow` / `setBuildAll` / `makeable` / `researchDue` | `openwar3/src/ai/aiPlayer.ts:94-101,641-651,750-760` | `[已核]` |
| 预算与等级派生 | `startUpgrade` / `upgradeLevelOrQueued` / `rowCost` | `openwar3/src/ai/aiPlayer.ts:1031-1060,1310-1368` | `[已核]` |
| 三分派与预约 | `setProduce` / `upgradeExisting` / `holdForUpgrades` | `openwar3/src/ai/aiPlayer.ts:951-999,1095-1132,1276-1296` | `[已核]` |
| 权威侧判据 | `research` / `upgradebuilding` / `state.meets` | `openwar3/src/game/authority.ts:1443-1504` | `[已核]` |
| 队列字段形状 | `enqueueResearch` / `enqueueUpgrade` / `playerResearching` | `openwar3/src/sim/world.ts:7347-7366,7377-7408` | `[已核]` |
| 本项目只读投影 | `ResearchAdmission` / `FrozenDefinitions` / `GameplayCommandKind` | `crates/w3-core/src/ai_research_tier_rules.rs:36,113`；`crates/w3-core/src/gameplay.rs:435-439` | `[取舍]` |

## 4. 核心函数与调用链

`[已核]` 上游调用方向单一：`buildPass` 内 `script.buildSequence(ai)` 填 `buildList` → `ai.runBuildLoop()` 逐行 `startUnit` / `startUpgrade` → `setProduce` 先 `upgradeExisting` 后 `placeStructure` 或 `trainUnits` → `host.execute` 下发 `c: "research"` / `c: "upgradebuilding"`（`openwar3/src/ai/index.ts:244-266`；`openwar3/src/ai/aiPlayer.ts:860-895,1095-1132,1410-1419,1276-1296`）；权威侧判据（等级派生 / `state.meets` / `queueFull` / 金木足额）先于 `enqueueResearch` / `enqueueUpgrade`，后者只管计时，`tickBuildings` 到期 `queue.shift()` 后按 `job.kind` 走 `setResearchLevel` 或 `morphUnit`（`openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:7347-7366,9656-9698`）。成功后 `census.delete(id)` 让同 pass 后续行看到已被占用的计数（`openwar3/src/ai/aiPlayer.ts:1130`）。

`[取舍]` 本项目方向同样是单向：`decision_view` 从既有 `PlayerEconomy.upgrades` / `research` 单槽、`TownHallUpgradeState` 与 census 构造 owned `ResearchAdmission`，`push_build` 只取 `build_pass_due(frame)` 并调 `run_build_loop`，`Research` / `Expand` 分支分别落 `research_admission` 真值准入与 `select_town_hall_upgrade`，空链显式拒单不回落放置（`crates/w3-core/src/ai_decision_pass.rs:90,172,309,334-505,459-487`；`crates/w3-core/src/ai_build_array_rules.rs:372,431,443,530-545,552,573-598,599-620,654-683`）；`run_decision_pass` 最后逐条经 `validate_gameplay_command` + `apply_gameplay` 同一门，无入队 / 无重放注入 / 无第二决策源，`run_jass_ai` 注入仍优先、不双跑（`crates/w3-core/src/sim_match_world.rs:1547-1560,1659`）。

### 4.1 从升级行到完成队列的时序（时序图）

`[已核]` 图 4.1 复现「同一次 pass 先填行、后按预算消费」与「研发 / tier 升级都只在权威侧判据后入计时队列、到期统一完成」的先后（`openwar3/src/ai/index.ts:244-266`；`openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:9656-9698`）；本项目半边以虚线注释表达同一建造 pass 内的冻结真值准入与单一校验门（`crates/w3-core/src/ai_build_array_rules.rs:552,573-598`）。

```mermaid
sequenceDiagram
  participant P as buildPass
  participant L as runBuildLoop/startUpgrade
  participant S as setProduce/upgradeExisting
  participant E as host.execute
  participant A as Authority
  participant W as SimWorld
  participant Q as BuildingState.queue
  participant C as tickBuildings
  P->>L: buildSequence 填好 buildList
  L->>L: upgrades.cost 与 rowCost 预算
  L->>S: setUpgrade 或 setProduce
  S->>E: research / upgradebuilding
  E->>A: researchLevel / meets / queueFull
  A->>W: 扣费后 enqueueResearch 或 enqueueUpgrade
  W->>Q: 只管 timeLeft 计时
  Q->>C: 到期 queue.shift 后完成
  P->>E: spendSkillPoints 在建造循环之后
  Note over P,C: 本项目 push_build 只读投影后走同一校验门
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| pass 顺序 | `buildPass` / `buildSequence` / `runBuildLoop` / `spendSkillPoints` | `openwar3/src/ai/index.ts:244-266` | `[已核]` |
| 预算与等级派生 | `startUpgrade` / `upgradeLevelOrQueued` / `rowCost` | `openwar3/src/ai/aiPlayer.ts:1031-1060,1310-1368` | `[已核]` |
| 研发 / 升级两条缝 | `setUpgrade` / `setProduce` / `upgradeExisting` | `openwar3/src/ai/aiPlayer.ts:1095-1132,1276-1296,1410-1419` | `[已核]` |
| 权威侧判据与扣费 | `research` / `upgradebuilding` / `upgrades.cost` | `openwar3/src/game/authority.ts:1443-1504` | `[已核]` |
| 入队与完成 | `enqueueResearch` / `enqueueUpgrade` / `tickBuildings` | `openwar3/src/sim/world.ts:7347-7366,9532-9538,9656-9698` | `[已核]` |
| 本项目单一门 | `push_build` / `set_produce` / `research_admission` | `crates/w3-core/src/ai_build_array_rules.rs:552,573-598`；`crates/w3-core/src/ai_research_tier_rules.rs:113` | `[取舍]` |

## 5. 算法语义

### 5.1 研发准入与 tier 链分支（流程图）

`[已核]` 图 5.1 逐分支展开上游一行 `BUILD_UPGRADE` 与一行 `BUILD_UNIT` 的处置：升级行走 `startUpgrade` 且买不起只跳过，单位行走 `startUnit` 且首个买不起 halt，建筑行由 `setProduce` 先试 `upgradeExisting` 再回落 `placeStructure`（`openwar3/src/ai/aiPlayer.ts:860-895,1001-1029,1031-1060,1095-1132,1276-1296,1371-1375`）；本项目把四类分支压成 `research_admission` 六道门 + `tier_chain_unlocks` 逐级解锁，且绝不引入 `Map` 组织或名字 / rawcode 白名单（`crates/w3-core/src/ai_research_tier_rules.rs:76,84,96,113,152,173`）。

```mermaid
flowchart TD
  ROW["buildList 本行 BuildRow"] --> TYPE{"row.type"}
  TYPE -->|"BUILD_UPGRADE"| UP["startUpgrade: upgradeLevelOrQueued 取下一级"]
  UP --> UCOST["upgrades.cost(id, next) 查价"]
  UCOST --> UAFFORD{"totalGold / totalWood 够"}
  UAFFORD -->|"否"| SKIP["跳过本行且不 halt"]
  UAFFORD -->|"是"| SETUP["setUpgrade 挑空闲研发建筑"]
  SETUP --> RESEARCH["c: research 下发"]
  TYPE -->|"BUILD_UNIT"| UNIT["startUnit: rowCost 计价"]
  UNIT --> U2{"affordQty 至少 1"}
  U2 -->|"否"| HALT["首个 halt 后 return"]
  U2 -->|"是"| PROD["setProduce(affordQty, id, town)"]
  PROD --> ISBLD{"def.isBuilding"}
  ISBLD -->|"否"| TRAIN["trainUnits 空队列生产者"]
  ISBLD -->|"是"| UPG["upgradeExisting 试既有主城"]
  UPG -->|"失败"| PLACE["placeStructure 选工人与格"]
  UPG -->|"成功"| UPGCMD["c: upgradebuilding"]
  RESEARCH --> AUTH["Authority 派生等级 / 前置 / 扣费"]
  UPGCMD --> AUTH
  AUTH --> ENQ["enqueueResearch 或 enqueueUpgrade 只管计时"]
  OUR{"本项目: tier_chain_is_registered"} -->|"空链"| REJECT["显式拒单不回落放置"]
  OUR -->|"非空"| ADM["research_admission 六道门"]
  ADM --> OURCMD["Research / UpgradeTownHall 经同一校验门"]
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 升级行跳过语义 | `runBuildLoop` / `startUpgrade` / `setBuildUpgr` | `openwar3/src/ai/aiPlayer.ts:723-748,860-895,1031-1060` | `[已核]` |
| 单位行 halt 语义 | `startUnit` / `releaseStall` / `rowCost` | `openwar3/src/ai/aiPlayer.ts:1001-1029,1310-1368` | `[已核]` |
| 升级优先路由 | `setProduce` / `upgradeExisting` / `placeStructure` | `openwar3/src/ai/aiPlayer.ts:1095-1132,1276-1296,1371-1375` | `[已核]` |
| 权威侧等级派生 | `research` / `upgradebuilding` / `state.meets` | `openwar3/src/game/authority.ts:1443-1504` | `[已核]` |
| 入队只管计时 | `enqueueResearch` / `enqueueUpgrade` | `openwar3/src/sim/world.ts:7347-7366` | `[已核]` |
| 本项目六道门 | `tier_chain_is_registered` / `research_admission` / `select_research` | `crates/w3-core/src/ai_research_tier_rules.rs:76,113,152` | `[取舍]` |

### 5.2 研发与 tier 升级作业的状态（状态图）

`[已核]` 图 5.2 把上游「权威侧判据 → 入队 → `job.timeLeft -= dt` → 到期 shift → research 落等级 / upgrade 变形」与本项目只读消费的两组权威键序并列（`openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:7347-7366,9656-9698`）；本项目不新增权威状态字段，状态只作形状对照（`crates/w3-core/src/ai_research_tier_rules.rs:36,173`）。

```mermaid
stateDiagram-v2
  [*] --> Checked: research / upgradebuilding 判据通过
  Checked --> Enqueued: 扣费后 enqueueResearch / enqueueUpgrade
  Enqueued --> Ticking: job.timeLeft 每帧递减
  Ticking --> Ticking: payJobFood 对非单位作业恒放行
  Ticking --> Shifted: timeLeft 到 0 且 queue.shift
  Shifted --> Researched: kind 为 research 走 setResearchLevel
  Shifted --> Morphed: kind 为 upgrade 走 morphUnit
  Researched --> [*]: noteResearch finish 事件
  Morphed --> [*]: noteUpgrade finish 事件
  state 本项目只读投影 {
    [*] --> Completed: PlayerEconomy.upgrades 稳定 DefId 序
    [*] --> InProgress: PlayerEconomy.research 单槽
    [*] --> Halls: census.town_halls 稳定 EntityId 序
    [*] --> Queued: TownHallUpgradeState.town_hall_queue
    Queued --> Skipped: 不重复扣费与不重复入队
  }
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 队列联合类型 | `BuildJob` / `BuildingState.queue` | `openwar3/src/sim/world.ts:7347-7366` | `[已核]` |
| 判据与队列上限 | `research` / `upgradebuilding` / `queueFull` / `playerResearching` | `openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:7377-7408` | `[已核]` |
| 逐帧完成 | `tickBuildings` / `payJobFood` / `queue.shift` | `openwar3/src/sim/world.ts:9532-9538,9656-9698` | `[已核]` |
| 本项目三组键序 | `completed` / `in_progress` / `town_halls` / `town_hall_queue` | `crates/w3-core/src/ai_research_tier_rules.rs:36,173`；`crates/w3-core/src/ai_decision_pass.rs:459-487` | `[取舍]` |
| 不新增权威字段 | `ResearchAdmission` / `TierUpgradeCandidate` | `crates/w3-core/src/ai_research_tier_rules.rs:36,62` | `[取舍]` |

### 5.3 不借边界（边界图）

`[取舍]` 图 5.3 用独立子图把「可借形状」与「绝不借」分开：不借浮点秒周期 / 升级 ID 与费用真值 / `Map` 组织 / `host.execute` 权威侧命令注入 / host-authoritative 单端模拟 + delta snapshot / Computer+ 原创数值 / 自有随机流（`openwar3/src/ai/index.ts:244-266`；`openwar3/src/ai/aiPlayer.ts:1310-1368`；`openwar3/docs/multiplayer.md:15-20`；`openwar3/src/ai/plus/profile.ts:20-23`）。

```mermaid
flowchart TD
  subgraph BORROW["可借：形状与顺序"]
    B1["四族升级行按调用顺序声明"]
    B2["等级目标由主城 tier 分层门控"]
    B3["tier 是既有主城的升级而非新建筑"]
    B4["研发与升级共用预算阶梯但路由不同"]
    B5["权威侧等级派生而非命令携带等级"]
    B6["定义层需求链与费用表分层"]
  end
  subgraph FORBID["绝不借：数值 / 时钟 / 权威侧"]
    F1["tick(dt) 与 BUILD_PERIOD 浮点秒"]
    F2["upgrades.cost 数值与 rawcode 白名单"]
    F3["buildList / Map / census 组织"]
    F4["host.execute 与 c: research 注入"]
    F5["host-authoritative 单端模拟与 delta snapshot"]
    F6["Computer+ 原创 profile 数值"]
    F7["自有 Park-Miller 随机流"]
  end
  B1 -.->|"只借行顺序"| F1
  B2 -.->|"只借门槛形状"| F2
  B3 -.->|"只借路由顺序"| F3
  B5 -.->|"改由单一校验门承担"| F4
  BORROW -.->|"ADR 0002 整数帧契约"| FORBID
```

| 图节点 / 边 | 对应符号 | 上游锚 | 状态 |
|---|---|---|---|
| 升级行与 tier 门槛 | `setBuildUpgr` / `townCountDone` / `KEEP` | `openwar3/src/ai/human.ts:66-130,183-193`；`openwar3/src/ai/aiPlayer.ts:723-748` | `[已核]` / `[取舍]` |
| 升级优先与等级派生 | `setProduce` / `upgradeExisting` / `researchLevel` | `openwar3/src/ai/aiPlayer.ts:1095-1132`；`openwar3/src/game/authority.ts:1462-1479` | `[已核]` / `[取舍]` |
| 浮点秒周期 | `tick(dt)` / `BUILD_PERIOD` / `ATTACK_PERIOD` | `openwar3/src/ai/index.ts:244-266` | `[取舍]` 不借 |
| 费用与等级真值 | `upgrades.cost` / `rowCost` / `upgradeCost` | `openwar3/src/ai/aiPlayer.ts:1031-1060,1310-1368` | `[待核]` 真值 / 不借 |
| 权威侧注入与单端模拟 | `host.execute` / `RtsController.execute` / delta snapshot | `openwar3/src/ai/aiPlayer.ts:1410-1419`；`openwar3/docs/multiplayer.md:15-20` | `[取舍]` 不借 |
| 原创增强 AI | `PlusProfile` 自述 / `setBuildUpgrSaved` | `openwar3/src/ai/plus/profile.ts:20-23`；`openwar3/src/ai/aiPlayer.ts:723-748` | `[取舍]` 不借 |
| 本项目整数帧契约 | `build_pass_due(frame)` / `validate_gameplay_command` | `crates/w3-core/src/ai_build_array_rules.rs:431,552`；`crates/w3-core/src/ai_decision_pass.rs:459-487`；`docs/decisions/0002-determinism.md` | `[取舍]` |

## 6. 为什么

`[已核]` 上游把「tier 行必须先试升级路由」的理由写在 `setProduce` 注释里：经典脚本以 `SetBuildUnit(1, KEEP)` 请求 tier，若读成「新建一座 Keep」，AI 就永远停在 tier 1（`openwar3/src/ai/aiPlayer.ts:1095-1132`）；`holdForUpgrades` 的注释进一步说明「worker rows sit above the tier row in every build order」，工人行每 pass 重新填满主城队列，导致 `upgradeExisting` 找不到 IDLE 候选、`placeStructure` 又被拒（没有工人会造 Stronghold），所以本 pass 必须把候选主城从训练池里摘出（`openwar3/src/ai/aiPlayer.ts:951-999`）。这些都是**上游自己的原因陈述**，不是本项目对 WC3 规则的推断（`docs/references/WC3-MELEE-RULES.md:61`）。

`[已核]` 升级行不 halt、单位行 halt 的不对称也有原文：`runBuildLoop` 文件头注释写「An upgrade row that can't be afforded is skipped rather than halting — `StartUpgrade`'s false return is discarded by the caller, and that asymmetry is deliberate in the original」（`openwar3/src/ai/aiPlayer.ts:855-895`）；`startUpgrade` 的注释写「An upgrade that STARTED has spent its gold, so the rows under it must not be told they still have it」，否则同 pass 会把同一笔金子再花在士兵上、下一 pass 才发现银行空了（`openwar3/src/ai/aiPlayer.ts:1031-1060`）；`rowCost` 的注释写 tier 升级在权威侧按**差价**收费（Stronghold 700/375 减 Great Hall 385/185 = 315/190），若按整行价预算会让所有电脑停在 tier 1 存两倍于实际所需的钱（`openwar3/src/ai/aiPlayer.ts:1310-1368`；`openwar3/src/game/authority.ts:1493-1503`）。

`[已核]` 等级不由命令携带的理由写在权威侧 `research` 分支：升级价格随等级上涨，客户端自带等级会「buy level 3 at level 1's price」，故 `next = researchLevel + 1` 由权威状态派生，并用 `playerResearching` / `state.meets` / `researchCap` 三道门挡住重复排队与前置不满足（`openwar3/src/game/authority.ts:1443-1504`；`openwar3/src/sim/world.ts:7377-7408`）；`setBuildUpgr` 的注释则说明 newbie 只研 1 级是脚本文件自身的规则、不是简化实现（`openwar3/src/ai/aiPlayer.ts:723-748`）。

`[取舍]` **以下属推断、显式标注、不冒充上游事实**：本项目把 `buildList` / `Map` 与字符串 id 换成 `upgrade_costs` × `tier_requirements` 双真值 `BTreeMap` 稳定 `DefId` 序，把 `tick(dt)` 秒制换成 30 Hz 整数帧门，是为守 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序与 FNV-1a 状态哈希（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/ai_research_tier_rules.rs:96,152`）；把 `host.execute` 权威侧命令注入换成 `validate_gameplay_command` + `apply_gameplay` 同一门，是为守 §0.3 T5 / `R12.7` 各端 `run_ai` 重算、决策不进联机 `CommandBatch`（`docs/references/WC3-MELEE-RULES.md:61,253`；`crates/w3-core/src/ai_build_array_rules.rs:650-683`）。这是本项目设计决定，不是对上游动机的断言。

## 7. 优点 / 局限 / 坑点

`[取舍]` **优点**：一条 `setProduce` 缝把「训练 / 建造 / tier / 研发」都收在同一命令门，与 `host.execute` 单一接缝自洽（`openwar3/src/ai/aiPlayer.ts:1095-1132,1410-1419`）；本项目 `research_admission` 把六道门做成决策侧与权威侧共用的纯函数、`ResearchAdmission` 让决策编排只拿 owned 只读投影，并把升级行从静态 `resolve_row_target` 解析（`RowTarget::Upgrade` 显式 `None`）改为 `resolve_build_row` 经 `select_research` 按当前合格行挑选、`RowResolution::Skip` 不升级为整条建造循环的 halt，行为可回归（`crates/w3-core/src/ai_research_tier_rules.rs:36,96,113,152`；`crates/w3-core/src/ai_build_array_rules.rs:372,530-545,674-679`）；专项回归 `crates/w3-core/src/ai_research_tier_rules_tests.rs:1` 与 `crates/w3-core/tests/ai_research_and_tiers.rs:1` 覆盖空链拒单、未注入中性夹具逐字节不变与双真值注入态。

`[取舍]` **局限 / 已知限制**：上游 `setBuildUpgrSaved` / `researchDue` 的「为研发攒钱」行、`releaseStall` 死端放行阀、`setBuildNext` 的相对形计数、`replacedBy` 的单位替换、`hireAtTavern` 的中性货架都不在本篇真值研发链内（`openwar3/src/ai/aiPlayer.ts:699-748,750-760,860-895,1142-1145`；`openwar3/src/ai/aiPlayer.ts:1184-1199`）；`BuildJob` 的 `rite` / `offering` 分支与表现层 `rallyKind` 不进本篇（`openwar3/src/sim/world.ts:7347-7366`）。`tier_chain_unlocks` 只查冻结需求链稳定键序、`town_halls` 取 census 稳定 `EntityId` 序，属**本项目语义形状**，真值列缺失时仍只查冻结定义、MUST NOT 用名字白名单或 `rank` 取模代替（`crates/w3-core/src/ai_research_tier_rules.rs:84,96,173`）。

`[取舍]` **坑点**：空 `tier_requirements` 显式拒单、不产生部分写入、不把空需求链当恒 true 放行；`Research` 费用与前置由 `research_admission` 与 `research()` 同源判定并按真值扣费，`submit_town_hall_upgrade` 在真值注入态要求目标 tier 有链登记解锁项、`town_hall_queue` 幂等，MUST NOT 新增第二套研发 / tier 状态或冻结编译期升级费用（`crates/w3-core/src/ai_research_tier_rules.rs:76,113`；`crates/w3-core/src/sim_match_items_faction.rs:206,242,265`；`crates/w3-core/src/sim_match_world.rs:1109,1138,1149`）；引用上游**实现结构** `[已核]` 时不得升格为语义权威性，按 `docs/references/UPSTREAM.md:106` 本项目业务规则唯一权威仍 `WC3-MELEE-RULES.md`（`docs/references/UPSTREAM.md:122-128`）。本项目零新增权威运行态字段 / 命令变体 / 帧阶段 / 随机流 / 排序键 / 第二决策源，六段稳定 pass 与 `DECISION_PASS_ORDER` 不变、`run_ai_casting` 单一接缝不变，三版本号 32/32/32 与 golden hash `0x2c8ca6a04f24c921` 沿用、不 bump（`crates/w3-core/src/snapshot.rs:340-341`；`crates/w3-core/src/ai_decision_pass.rs:90`）。

`[待核]` 只留两类并写清「谁、用什么、怎么消」（`CODEBUDDY.md §3`）：① **数值真值**（升级 ID / `gold_cost_base` · `lumber_cost_base` / 前置 `required_tier` / tier 门槛，`openwar3/src/ai/human.ts:75-111`；`crates/w3-core/src/gameplay_truth_tables.rs:55,113`）由 `content-owner` + **人工**用玩家本机合法导出表与原版客户端 tooltip / 实战观测核对后按 ADR 0004 运行时注入、不冻结进编译期常量；② **真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / `cargo test -p w3-core --test determinism`** 由**人工 / VM**逐项给结论，AI 不代签（`openspec/changes/ai-research-and-tiers/tasks.md:15-17,23`）。

`【待确认】` **三项显式列质疑点、不写成确定结论**（`docs/porting/00-索引.md:58-67`）：① 上游「升级行买不起只跳过、单位行首个买不起 halt」的不对称（`openwar3/src/ai/aiPlayer.ts:860-895`）在本项目 `select_research` 按稳定 `DefId` 序取首个通过者、`set_produce` 空链显式拒单不回落放置的口径下（`crates/w3-core/src/ai_research_tier_rules.rs:152`；`crates/w3-core/src/ai_build_array_rules.rs:530-545,674-679`），是否仅作机制对照而无需引入放行阀（谁：**人工**；用什么：`docs/references/WC3-MELEE-RULES.md` §0.3 T5 / `R12.7` 与 `docs/references/UPSTREAM.md:114`；怎么消：回到人拍板后再改实现，不静默改规则）；② `upgradeCost` 差价计价（`openwar3/src/game/authority.ts:1493-1503`）与本项目 `TownHallConstants::cost(T2/T3)` 注入真值（`crates/w3-core/src/ai_research_tier_rules.rs:173`）的口径差，是否需要独立人工确认（谁：**content-owner** + **人工**；用什么：玩家本机合法导出表与原版客户端 tooltip / 实战观测；怎么消：按 ADR 0004 核对真值后运行时注入、不冻结编译期常量）；③ 空需求链显式拒单、目标 tier 有链登记解锁项才放行与 `0xA2` 定义哈希尾段注入态，是否一同人工验收（谁：**人工 / VM**；用什么：真窗口 8.x 清单、双平台 golden hash 逐字节比对与 `cargo test -p w3-core --test determinism`；怎么消：逐项给结论后回写，AI 不代签、不拿沉默当授权）（`crates/w3-core/src/gameplay.rs:700-706`；`crates/w3-core/tests/ai_research_and_tiers.rs:1`）。

## 8. 迁移提示

- 表现层只读消费、`w3-core` 不依赖 `w3-content` / `render` / `ui` / `audio` / `net`；`decision_view` 必须是唯一状态所有者的 owned 只读投影，不得反写权威态（`crates/w3-core/src/ai_decision_pass.rs:334-505`；`docs/decisions/0002-determinism.md`）。
- 新增权威状态字段 MUST 同时进入 `compute_state_hash()` / 快照 / `first_difference()` / 恢复四处同步；本主题以「零新增字段」为边界，30 Hz 整数帧、`SimFixed` Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 快照契约一律不触碰、不提议修改（`docs/decisions/0002-determinism.md`；`crates/w3-core/src/ai_research_tier_rules.rs:11-24`；`crates/w3-core/src/snapshot.rs:340-341`）。
- 整数帧周期沿用 `build_period_frames() = 60` / `attack_period_frames() = 30`，`BUILD_PERIOD` / `ATTACK_PERIOD` 浮点秒与 `tick(dt)` 三时钟只作换算来源、不进实现、不改 `step()` 帧阶段（`crates/w3-core/src/ai_build_array_rules.rs:45,47,67`；`openwar3/src/ai/index.ts:244-266`）；`tier_chain_unlocks` 与稳定 `DefId` 序属 `[取舍]` 语义形状，不作 WC3 数值真值来源（`crates/w3-core/src/ai_research_tier_rules.rs:84,96`）。
- `run_jass_ai` 注入仍优先、不双跑 `run_decision_pass`；`Research` / `UpgradeTownHall` 内部命令经同一 `validate_gameplay_command` + `apply_gameplay` 门、不入队 / 不注入重放 / 不写回外部批（`crates/w3-core/src/sim_match_world.rs:1547-1560,1659`；`crates/w3-core/src/ai_build_array_rules.rs:573-598,650-683`）。不作 WC3 玩法 / 数值 / 规则事实来源、不把上游语义写成「`R-x.y` 已实现」（`docs/references/WC3-MELEE-RULES.md:61`；`docs/porting/00-索引.md:87`）。
- K4 `vera20k` 的 lockstep / 状态哈希 / 帧序结论**只作设计对照**，不照搬线格式、不采用 RA2 专属格式 / 数值，MUST NOT 触碰或提议修改 ADR 0002 契约与 ADR 0005 canonical 线格式（`vera20k/src/sim/command_queue/checksum.rs:17,97`；`docs/decisions/0005-protobuf-payload.md:34-44`）。

## 9. 源码定位

| 组 | 可核验锚（`token/相对路径:行号`，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`） | 状态 |
|---|---|---|
| K1 四族升级行与 tier 门槛 | `openwar3/src/ai/human.ts:66-130,132-207,183-193`；`openwar3/src/ai/orc.ts:88-158,165-211,201-208`；`openwar3/src/ai/elf.ts:99-175,183-217,208-213`；`openwar3/src/ai/undead.ts:88-143,150-180,119-136,165-174` | `[已核]` |
| K2 行结构 / 预算 / 三分派 | `openwar3/src/ai/aiPlayer.ts:94-101,311,327-329,510-527,641-651,656-697,723-748,750-760,860-895,951-999,1001-1029,1031-1060,1095-1132,1130,1276-1296,1310-1368,1371-1375,1410-1419`；`openwar3/src/ai/index.ts:244-266` | `[已核]` |
| K3 权威侧与队列状态 | `openwar3/src/game/authority.ts:123-136,1443-1504,1481-1504,1462-1479,1493-1503`；`openwar3/src/sim/world.ts:5304,7347-7366,7377-7408,9532-9538,9656-9698` | `[已核]` |
| K3 定义层分层解锁对照 | `godot_warcraft3/docs/roadmap/NEXT.md:66-67`（`18b7a70`）；`crates/w3-core/src/gameplay.rs:435-439,606-625`；`docs/references/UPSTREAM.md:100` | `[已核]` / `[取舍]` |
| K4 帧编排 / 全状态哈希对照 | `vera20k/services/relay-protocol/src/envelope.rs:9,29,160-161`；`vera20k/src/sim/command_queue/checksum.rs:17,97,155,228`；`vera20k/services/relay-protocol/src/sequenced.rs:56-58`；`vera20k/src/architecture_guards.rs:27-40`；`docs/references/UPSTREAM.md:98` | `[已核]` / `[取舍]` |
| 不借边界 | `openwar3/docs/multiplayer.md:15-20`；`openwar3/src/ai/plus/profile.ts:20-23`；`docs/references/UPSTREAM.md:38,45,104,106,114,122-128`；`docs/decisions/0001-license.md:17,59` | `[取舍]` |
| 本项目纯函数规则 | `crates/w3-core/src/ai_research_tier_rules.rs:11-24,36,49,62,76,84,96,113,152,173`；`crates/w3-core/src/ai_research_tier_rules_tests.rs:1`；`crates/w3-core/tests/ai_research_and_tiers.rs:1`；`crates/w3-core/src/lib.rs:54` | `[取舍]` |
| 本项目决策编排 | `crates/w3-core/src/ai_decision_pass.rs:90,172,309,334-505,459-487`；`crates/w3-core/src/ai_build_array_rules.rs:35,372,431,443,530-545,552,573-598,599-620,654-683`；`crates/w3-core/src/ai_hero_training_rules.rs:93` | `[取舍]` |
| 本项目真值与权威结算 | `crates/w3-core/src/gameplay_truth_tables.rs:55,113,139,144`；`crates/w3-core/src/gameplay.rs:407,446,645-646,700-706,810,1211,1225`；`crates/w3-core/src/sim_match_items_faction.rs:206,242,265`；`crates/w3-core/src/sim_match_world.rs:1059,1109,1138,1149,1204,1547-1560,1659` | `[取舍]` |
| 本项目契约锚 | `crates/w3-core/src/snapshot.rs:340-341`；`docs/decisions/0002-determinism.md`；`docs/decisions/0005-protobuf-payload.md:34-44`；`docs/references/WC3-MELEE-RULES.md:61,253`；`openspec/changes/ai-research-and-tiers/design.md:46,52-55`；`openspec/changes/ai-research-and-tiers/tasks.md:19` | `[取舍]` |

`[已核]` 上表上游锚全部由本机 checkout 的 `git show <固定提交>:<path> | nl -ba` 逐锚实测可打开（`bad=0`），工作树 HEAD `9eea70c3` 已前进、行号按固定提交取、不沿用旧提交行号、不编造行号（`docs/references/UPSTREAM.md:38`）；`[已核]` 只表示固定提交锚可打开 + 上游自身机制已读，不冒充本项目已验证事实或 WC3 规则 / 数值真值（`docs/porting/00-索引.md:58-67`）。不贴上游代码片段、不贴可编译完整实现、不贴 MPQ 派生数值表 / 资产（`docs/porting/00-索引.md:78-87`）。落盘去向登记见 [`../../reports/00-索引.md`](../../reports/00-索引.md) 第 47 条、总入口 [`../../00-索引.md`](../../00-索引.md) 与 [`../../comparison/00-索引.md`](../../comparison/00-索引.md) 本轮对照登记；[`docs/INDEX.md`](../../../INDEX.md):72 的 L3（openwar3）逐文件登记由 `docs-owner` 同步（越界、本 agent 不改）。
