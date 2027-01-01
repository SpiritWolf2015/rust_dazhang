## 决策

### D1 建造决策落在既有 `run_ai` 重算接缝、不新增决策源

`ai_difficulty_injection` 已由子 change 2 规格门拍板形态①「冻结定义只读分派」，`run_ai` 从 `FrozenDefinitions` 只读消费难度并派生 `AiState` 既有日程字段。本批把 build array、`SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 三类 row 与 `runBuildLoop` 的稳定顺序接入同一接缝，产出的命令仍经 `validate_gameplay_command` + `apply_gameplay` 同一门。业务规则 `R12.7` / `R12.2`，核实状态 `[取舍]`（本项目架构决定；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已裁决「各端重算 + 同步规则」）。参考对照报告取伞 change `ai-computer-full-completion-milestone` 的 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）与本子 change 逐锚复核，结论有缺口一律回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；AI 决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义重算同一 build array，不引入墙钟 / 浮点 dt / 私有随机流，不新增待验证面。
- **备选**：① 权威侧算好建造命令注入 lockstep 帧流、其余端重放 → 否，与 §0.3 T5 已裁决口径及 `R12.2` 相悖；② 另立 `AiBuildPlanner` 独立决策线程 → 否，形成第二套 AI 决策源；③ 改 `MeleeConfig` 携带建造计划 → 否，ADR 0005 canonical 与三版本号代价。
- **架构原则**：唯一状态所有者、显式失败不静默降级、DIP（决策器只读注入）、SRP（建造层单一职责）。

### D2 build array 三类 row 与稳定消费顺序

`openwar3/src/ai/aiPlayer.ts:641-727` 的 `initBuildArray` / `setBuildAll` / `setBuildRow` / `setBuildNext` / `setBuildUpgr`、`:860` 的 `runBuildLoop` 与 `openwar3/src/ai/scriptAi.ts:948-964` 的 `OneBuildLoop` 给出「一个 push 口 + 三类 row + 逐个消费」的形状；`openwar3/src/ai/index.ts:248-266` 的 `buildPass` 给出「维修 → 采集切分 → 填 array → 消费 → 技能点」的稳定顺序；`openwar3/src/ai/aiPlayer.ts:1372-1394` 的 `placeStructure` / `produce` / `research` 给出 row 到命令的转换。核实状态 `[已核]`（固定提交 `f66d2830` 逐锚打开）；顺序换算成整数帧周期，不照搬 `BUILD_PERIOD=2` 浮点秒。业务规则 `R12.7` / `R1.1`，`R1` 可移动性过滤 MUST 复用。

- **ADR 0002 影响**：row 序与 `EntityId` 序稳定、无哈希新段；`R1.1` 建筑 / 资源点 MUST NOT 响应 `Move`。跨平台确定性影响：稳定遍历序消除平台间容器迭代差。
- **备选**：① 用浮点秒 dt 与分数错峰错开各族 pass → 否，ADR 0002 整数帧；② 按当前资源动态重排 build array → 否，会引入帧内不稳定序；③ 每个 row 直接写权威状态 → 否，绕过既有命令门。
- **架构原则**：正确性 / 确定性优先、LoD（只经既有门）、CARP（组合现有命令门与查表）。

### D3 三档差异只走 `script_guard()` 查表，数值 `[待核]` 运行时注入

`openwar3/src/ai/aiPlayer.ts:726` 的 `difficulty !== MELEE_NEWBIE || level === 1` 与 `openwar3/src/ai/human.ts:40-57,76-144` 的建造行给出 newbie 只研 1 级、塔、二三级生产与第二英雄门槛的脚本守卫形状；`openwar3/docs/melee-ai.md:221-246` 明确「Easy 全在脚本、Insane 全在引擎、Normal 两者皆无」。本批只接语义形状（哪些决策被守卫挡住），数量 / 等级 / 资源阈值一律 `[待核]` 由 ADR 0004 运行时读本机合法导出表注入，不冻结编译期玩法常量。核实状态 `[已核]`（分账结论）与 `[待核]`（数值真值：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）。业务规则 `R12.7` / `R3.2`。

- **ADR 0002 影响**：只读冻结定义派生、不新增权威运行态字段、不进哈希 / 快照、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：无平台相关数值解析，注入值经 `defs_hash` / `content_hash` 同源核对。
- **备选**：① 把 `INSANE_HARVEST_FACTOR=2` 一类社区经验值写死进常量表 → 否，ADR 0004；② 用 Computer+ `PlusProfile` 数值当经典三档 → 否，Computer+ 是原创增强 AI；③ 散落 `if difficulty == ...` → 否，无法查表 / 反例验证。
- **架构原则**：OCP（新增难度不改判据）、冻结输入边界、显式失败不静默降级。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：决策进 `CommandBatch` / 第二套决策源 / newbie 越权回落 / 注入未进 `defs_hash` / 不可移动实体收到 `Move` 全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排；`openwar3` 的浮点秒 / 分数错峰一律换算整数帧周期。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；决策不反写旁路。
- 分层依赖：`w3-core` 零依赖，不反向依赖 `w3-content` / `render` / `ui` / `audio` / `net`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考，兼 AI 施法 / 条件逻辑）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `src/ai/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K1–K12 的已核锚，缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` build array 与三类 setter 汇入一个 push 口 | `openwar3/src/ai/aiPlayer.ts:641-727` | `initBuildArray` / `setBuildAll` / `setBuildRow` / `setBuildNext` / `setBuildUpgr` 的稳定形状、`makeable` 丢弃不可用 row | 不照搬 TypeScript 类结构；`makeable` 的 edition 判定真值 `[待核]` 读本机导出表，不复制源文件（MIT 只读、ADR 0001） |
| K2 `[已核]` 建造循环与 row 到命令的转换 | `openwar3/src/ai/aiPlayer.ts:860,1372-1394` | `runBuildLoop` 逐个消费、`placeStructure` / `produce` / `research` 的 row → 命令分层 | 不经 `host.execute` 旁路；本项目复用既有 `validate_gameplay_command` + `apply_gameplay` 同一门，`R1.1` 不可移动实体不进 `Move` |
| K3 `[已核]` `OneBuildLoop` native 顺序 | `openwar3/src/ai/scriptAi.ts:948-964` | 「维修 → 采集切分 → 消费 build array」的顺序、脚本填 row 与引擎消费分离的接缝 | 本项目用自有整数 VM 与 `JassScriptDefinitions`，不引入其解释器；不改 R12.7 已拍板「决策器内部形态为 JASS 脚本解释」 |
| K4 `[已核]` `buildPass` 稳定顺序 | `openwar3/src/ai/index.ts:248-266` | 维修 → `peonAssignment` → `applyHarvest` → `buildSequence` → `runBuildLoop` → `spendSkillPoints` 的稳定次序 | `BUILD_PERIOD=2` / `ATTACK_PERIOD=1` 浮点秒与分数错峰换算整数帧；不改 `step()` 帧阶段、不新增旁路 |
| K5 `[已核]` 四族建造行样板与 newbie 守卫 | `openwar3/src/ai/human.ts:40-57,76-144` | `setSkills` / `setupForce` / `forceLevel` 与升级行、由 `meleeDifficulty()` 表达的 newbie 门槛形状 | 四族完整策略表由 `ai-four-race-profiles` 承接；数值 / 等级阈值 `[待核]` 按 ADR 0004，不冻结编译期常量 |
| K6 `[已核]` newbie 升级上限分账 | `openwar3/src/ai/aiPlayer.ts:726`、`openwar3/docs/melee-ai.md:221-246` | 「Easy 全在脚本守卫、Insane 全在引擎特权、Normal 两者皆无」的三档分账、easy 只研 1 级 | 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文；引擎特权由 `ai-insane-privileges` 承接，不混入建造层 |
| K7 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；不引入私有 Park–Miller 随机流，优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-build-order-decisions`、`python tools/scripts/verify_all.py --fingerprint ai-build-order-decisions` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
