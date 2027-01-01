# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.7 指定本子 change 承接 **INSANE 引擎特权与不作弊口径**。三档差异已由 `ai-difficulty-semantics` 分账为「Easy 全在脚本守卫、Insane 全在引擎特权、Normal 两者皆无」，但 `w3-core` 尚无 `bypassFog` 一类只读知识门与 DEPOSIT 端双倍采集收益的权威结算边界，令人发狂档仍只有语义表中的 `engine_privilege()` 布尔列、没有任何特权行为。两项特权是作弊，用户 2027-01-01 明确要求实现三档电脑 AI 故纳入实现范围（总纲 P4 / K10），但 MUST 严格限定为「基于权威迷雾分槽的只读知识门」与「DEPOSIT 端入账乘一次」。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R10.5`（迷雾 / 视野为 `w3-core` 按玩家视角分槽的权威状态、进哈希 / 快照 / `first_difference()` / 恢复）、`R3.2`（维护费）与 `R9.3`（交互走既有命令面与资源结算），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 倍率运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `run_ai` 决策接缝内新增 INSANE 引擎特权层：以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/aiPlayer.ts:331-352`（`readonly difficulty` / `bypassFog = difficulty === MELEE_INSANE`）、`:376-425`（`knows` / `detects` 门与「不门控敌方主基地、野怪营地、己方城镇」的注释）、`src/game/rts.ts:1465-1480`（`startMeleeAI` 只对 INSANE 调 `setHarvestBonus`）、`src/sim/world.ts:5376-5386`（`harvestBonus` 玩家→倍率映射与「只在 DEPOSIT」注释）、`:29876-29879`（DEPOSIT 结算乘一次且仍穿 `upkeepShare` / `afterTax`）、`docs/melee-ai.md:246-263`（Insane is entirely in the ENGINE、两项特权）、`docs/computer-plus.md:160-175`（It does not cheat、Computer+ 两档都不取特权）为只读对照，用 Rust 重写等价语义。
- `bypassFog` MUST 只作**基于 `R10.5` 权威迷雾分槽的只读知识门**：只作用于「地图从未承诺的敌方扩张是否可见 / 该扩张是否有塔」两问；敌方主基地、野怪营地、己方城镇属地图已知数据、MUST NOT 受该门控；迷雾 / 视野网格仍是 `w3-core` 按玩家视角分槽的**权威状态**，MUST 进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、`first_difference()` 与恢复，特权 MUST NOT 反写 `RtsMatch`、不另立第二套网格、不改写迷雾权威态；表现层只读消费。
- DEPOSIT 端双倍采集收益 MUST 只在入账乘一次且仍穿既有 `upkeepShare` / `afterTax` 的 `R3.2` 维护费 / 税收结算；MUST NOT 改 pickup 端携带量、矿点枯竭时程或资源点权威状态；倍率 `[待核]` 按 ADR 0004 运行时注入、不冻结进编译期玩法常量。
- 特权 MUST 只经 `ai_difficulty_rules.rs` 的 `engine_privilege()` / `difficulty_rule()` 精确查表命中 `Insane`，`Newbie` / `Normal` 与未注入态 MUST 完全不享有；决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流。优先不新增权威运行态字段、不 bump 三版本号；若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变。
- 新增 CPU 回归：`engine_privilege()` 三档分账、`bypassFog` 只读知识门的两问与地图已知数据不受门控、迷雾权威态进哈希 / 快照 / `first_difference()` / 恢复、DEPOSIT 端乘一次且穿维护费 / 税收、形态①反例元断言（反写迷雾权威态 / 另立第二套网格 / 特权越权回落 / 乘两次 / 决策进帧流必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「INSANE 引擎特权与基于权威迷雾分槽的只读知识门」requirement，与既有两条及同批子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/ai_insane_privileges*.rs` 一类模块与 `run_ai` 只读消费接缝、`lib.rs` 加 `pub mod`，同模块外置 `*_tests.rs`；不改 `w3-net` 协议 / `MeleeConfig`、不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；迷雾权威分槽只读消费、不新增第二套网格；未注入态 golden hash 不变；倍率注入值经 `defs_hash` / `content_hash` 同源核对。
