# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.8 指定本子 change 承接**四族 AI 策略表**。当前 `w3-core::run_ai` 的中性回落只发 `Gather`，`ai_difficulty_rules.rs` 只有三档难度形状，没有经典四族的建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件分派，AI 玩家无法按种族选用不同策略。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R1.1`（实体分类：建筑 / 资源点 MUST NOT 响应 `Move`）、`R3.2`（资源与维护费）与 `R9.3`（交互走既有命令面与资源结算），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）与 `S3`（4 个种族功能做完）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产；四字符 rawcode / 技能名等字符串常量属引擎自研逻辑、不受零资产红线约束）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `run_ai` 决策接缝内新增四族策略表：以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/human.ts:22,40,57,133-134,352-373`（`HUMAN_AI: MeleeScript`）、`src/ai/orc.ts:19,37,56,161-162,362-382`（`ORC_AI`）、`src/ai/elf.ts:29,56,72,178-179,367-404`（`ELF_AI`）、`src/ai/undead.ts:29,54,73,146-147,336-396`（`UNDEAD_AI`）、`src/ai/index.ts:6-9,67-87`（`AI_SCRIPT_RACES` / `AI_SCRIPT_FOR`，暗夜文件名 `elf.ai`）、`docs/melee-ai.md:16-25`（三层表：Strategy / Library / Natives）、总纲 K12 为**经典四族策略层语义主参考**，用 Rust 重写等价语义：按族精确查表分派建造行、英雄池、技能数组、采集切分与进攻条件，四族表按稳定族码序、无重复，未知族 MUST 显式失败不静默回落；`SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 等 row 由 `ai-build-order-decisions` 的 build array 消费、本批只提供按族策略行。
- Computer+ `src/ai/plus/{profile,plan,power,races}.ts` 与 `docs/computer-plus.md` **只作工程手法对照**（「难度差异集中成一张 profile 表」），MUST NOT 当经典四族或经典三档的语义主参考、不得把其原创数值当 WC3 数值；定制地图 AI 不属 1.0 Melee 范围、不移植。
- 决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；`R1.1` 不可移动实体 MUST NOT 出现在 `Move` 命令 Scenario 中，策略行产出的命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门。优先不新增权威运行态字段、不 bump 三版本号；若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变；`[待核]` 建造数量 / 等级 / 阈值按 ADR 0004 运行时注入、不冻结编译期玩法常量。
- 新增 CPU 回归：四族表按族码稳定序与精确查表、按族分派的建造行 / 英雄池 / 技能数组 / 采集切分 / 进攻条件两端同源、Computer+ 只作对照不被当主参考、形态①反例元断言（决策进帧流 / 第二套决策源 / 未知族静默回落 / 把 PlusProfile 数值当经典真值必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「四族 AI 经典策略表与按族稳定分派」requirement，与既有两条及同批子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/ai_race_profiles*.rs` 一类模块与 `run_ai` 只读消费接缝、`lib.rs` 加 `pub mod`，同模块外置 `*_tests.rs`；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；未注入态 golden hash 不变；按族分派只依赖冻结定义中的稳定族码，不引入平台相关解析。
