## 决策

### D1 四族策略表落在既有 `run_ai` 重算接缝、只作按族查表分派

承接子 change 2 规格门拍板的形态①「冻结定义只读分派」，把四族策略行作为冻结定义层的只读查表分派接入 `run_ai` 同一接缝；策略行仍由 `ai-build-order-decisions` 的 build array 消费，不另立第二套建造决策源。业务规则 `R12.7` / `R12.2` / `R9.3`，核实状态 `[取舍]`（本项目架构决定；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已裁决）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`，特别是 K12 经典四族主参考锚集与 K6 Computer+ 对照边界）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；按族分派只依赖冻结定义中的稳定族码、不引入平台相关解析；决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义查表得到同一策略行，不新增待验证面。
- **备选**：① 权威侧算好四族策略命令注入 lockstep 帧流 → 否，与 §0.3 T5 及 `R12.2` 相悖；② 每族一份独立决策线程 → 否，第二套 AI 决策源且无法逐批验收；③ 改 `MeleeConfig` 携带策略表 → 否，ADR 0005 canonical 代价。
- **架构原则**：唯一状态所有者、显式失败不静默降级、OCP（新增族不改判据）、DIP（决策器只读注入）。

### D2 经典四族 `.ts` 为策略层语义主参考，Computer+ 只作对照

`openwar3/docs/melee-ai.md:16-25` 的三层表明确 Strategy 层就是 `human.ai` / `orc.ai` / `elf.ai` / `undead.ai`，而上文四个 `.ts` 是它们的逐行移植；`openwar3/src/ai/index.ts:6-9,67-87` 的 `AI_SCRIPT_RACES` / `AI_SCRIPT_FOR` 给出 `elf.ai` 文件名与族映射；总纲 K12 已核实四族锚集。相对地 `src/ai/plus/{profile,plan,power,races}.ts` 与 `docs/computer-plus.md` 是原创增强 AI（`openwar3/docs/melee-ai.md:6-9`、`src/ai/plus/index.ts:62-75`），只借「难度差异集中成一张 profile 表」的工程手法，其数值自述非 WC3 数值。核实状态 `[已核]`（固定提交 `f66d2830` 逐锚打开；总纲 K6 / K12）。业务规则 `R12.7`，1.0 范围 `S3`。

- **ADR 0002 影响**：四族表按稳定族码序、精确查表、未知族显式失败；静态表不进权威状态 / 哈希 / 快照。跨平台确定性影响：稳定族码序消除平台间枚举 / 容器差异，数值真值仍按 ADR 0004 运行时注入。
- **备选**：① 用 `PlusProfile` / `plan` / `power` 当经典四族策略真值 → 否，Computer+ 是原创增强 AI；② 把定制地图 AI（`customMaps.ts` 一类）纳入 → 否，不属 1.0 Melee 范围；③ 用字符串族名做哈希键 → 否，稳定族码更可诊断。
- **架构原则**：正确性 / 确定性优先、OCP、只读参考不复制代码（ADR 0001：四字符 rawcode / 技能名等字符串常量属引擎自研逻辑、不受零资产红线约束）。

### D3 五组形状按族可查、`[待核]` 数值运行时注入

四族 `MeleeScript` 的五组形状——`buildSequence`（建造行）、`heroes`（英雄池）、`setSkills`（技能数组）、`peonAssignment`（采集切分）、`attackFlags` / `firstWaveReady` / `openingDone`（进攻条件）——由 `openwar3/src/ai/human.ts:22,40,57,133-134,352-373`、`orc.ts:19,37,56,161-162,362-382`、`elf.ts:29,56,72,178-179,367-404`、`undead.ts:29,54,73,146-147,336-396` 可逐锚读出。本项目只接形状与按族分派，具体建造数量 / 等级 / 阈值 `[待核]` 由 ADR 0004 运行时注入。核实状态 `[已核]`（形状）与 `[待核]`（数值真值：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）。业务规则 `R12.7` / `R3.2` / `R1.1`。

- **ADR 0002 影响**：优先复用既有 `AiState` 日程与 build array 字段、不新增权威运行态字段、不进哈希 / 快照新段、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：注入值经 `defs_hash` / `content_hash` 同源核对，不新增平台相关数值解析。
- **备选**：① 把四族数量 / 阈值冻结进编译期玩法常量 → 否，ADR 0004；② 每族复制一份 TypeScript 逻辑 → 否，不复制源文件（ADR 0001）；③ 各族策略行直接写权威状态 → 否，绕过既有命令门。
- **架构原则**：冻结输入边界、唯一状态所有者、CARP（组合既有 build array 与查表）。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：决策进 `CommandBatch` / 第二套决策源或随机流 / 未知族静默回落 / 把 `PlusProfile` 数值当经典真值 / 注入未进 `defs_hash` / 不可移动实体收到 `Move` 全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定族码 / `EntityId` 序；`openwar3` 浮点秒 / 分数错峰一律换算整数帧周期。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；策略行不另立第二套建造决策源。
- 分层依赖：`w3-core` 零依赖，不反向依赖 `w3-content` / `render` / `ui` / `audio` / `net`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/computer-plus.md` / `src/ai/plus/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；T4 玩法 / 技能语义主参考取 `openwar3`，冲突时按 `UPSTREAM.md`「参考优先级」裁决。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K6 / K12 的已核锚（K12 即经典四族策略主参考锚集），缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 三层表与经典四族策略层 | `openwar3/docs/melee-ai.md:16-25`、`openwar3/docs/melee-ai.md:6-9` | Strategy / Library / Natives 三层分工；四族 `.ts` 是 `human.ai` / `orc.ai` / `elf.ai` / `undead.ai` 的逐行移植，是经典策略层语义主参考 | 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文；`src/ai/plus/` 只作对照、不得当经典四族主参考；不复制文档 / 源文件（MIT 只读、ADR 0001） |
| K2 `[已核]` 族 → 脚本名映射 | `openwar3/src/ai/index.ts:6-9,67-87`、`openwar3/src/ai/ids.ts:1-9` | `AI_SCRIPT_RACES` / `AI_SCRIPT_FOR`，暗夜为 `elf.ai` 而非 `nightelf.ai` | 不照搬 TypeScript 结构；本项目按稳定族码查表，不做字符串文件名解析 |
| K3 `[已核]` 人族策略表形状 | `openwar3/src/ai/human.ts:22,40,57,133-134,352-373` | `HUMAN_AI: MeleeScript` 的 `heroes` / `setSkills` / `setupForce` / `forceLevel` / `buildSequence` / `attackFlags` / `firstWaveReady` / `openingDone` 形状 | 数值真值 `[待核]` 按 ADR 0004；不复制源文件、不引入依赖 / 子模块 |
| K4 `[已核]` 兽族 / 暗夜 / 亡灵策略表形状 | `openwar3/src/ai/orc.ts:19,37,56,161-162,362-382`、`openwar3/src/ai/elf.ts:29,56,72,178-179,367-404`、`openwar3/src/ai/undead.ts:29,54,73,146-147,336-396` | `ORC_AI` / `ELF_AI` / `UNDEAD_AI` 的同构五组形状与各族差异位置 | 数值 / 阈值 `[待核]`；不把四族 `.ts` 的每行阈值冻结进编译期常量，不复制 TypeScript 代码 |
| K5 `[已核]` Computer+ 只作对照 | `openwar3/src/ai/plus/profile.ts:1-30`、`openwar3/docs/computer-plus.md:160-175`、`openwar3/src/ai/plus/index.ts:62-75`、伞 change 总纲 K6 | 「难度差异集中成一张 profile 表」的工程手法对照 | Computer+ 是原创增强 AI、其数值自述非 WC3 数值，MUST NOT 当经典四族 / 经典三档语义主参考；定制地图 AI 不属 1.0 Melee 范围、不移植 |
| K6 `[已核]` 决策分 pass 与稳定顺序 | `openwar3/src/ai/index.ts:25-56,167-173,248-266`、`openwar3/src/ai/casting.ts:45` | 建造 / 进攻 / 施法独立时钟与稳定顺序 | 浮点秒周期换算整数帧；不改 `step()` 帧阶段、不新增旁路 |
| K7 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-four-race-profiles`、`python tools/scripts/verify_all.py --fingerprint ai-four-race-profiles` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
