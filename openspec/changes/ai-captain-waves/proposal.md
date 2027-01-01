# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.5 指定本子 change 承接三档电脑玩家的 **captain / 进攻波次 / 英雄与复活**。当前 `w3-core::run_ai` 的中性回落只发 `Gather`，没有 captain 编组、`pickTarget` 六级目标阶梯、newbie 首波延迟 / 波间隔、也没有「死去的英雄作为 build row 并按复活价计价」的形状，AI 玩家不会进攻、不会出英雄。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R9.3`（交互走既有命令面与资源结算）、`R1.1`（实体分类：建筑 / 资源点 MUST NOT 响应 `Move`）与 `R3.2`（资源与维护费口径），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `run_ai` 决策接缝内新增 captain / 波次决策层：以 `openwar3` 固定提交 `f66d2830` 的 `docs/melee-ai.md:64-98`（A dead hero is a build row, and it is priced as a REVIVAL）、`:189-205`（The captain 与 `SingleMeleeAttack` 六级 ladder、35% 撤退 / 70% 复原）、`src/ai/index.ts:37-40`（`NEWBIE_FIRST_WAVE_DELAY=240` / `NEWBIE_WAVE_GAP=60`）、`:272-404`（`attackPass` / `tickIdle` / `pickTarget`）、`src/ai/aiPlayer.ts:2402-2419`（`pickMeleeHero` 三英雄池与洗牌形状）为只读对照，用 Rust 重写等价语义：单个 captain 编组、六级 `pickTarget` 阶梯的稳定次序、`FormGroup` 编队门槛、英雄作为 build row 且按复活价而非基地价计价、newbie 首波延迟与波间隔换算整数帧。
- 三档差异只经 `ai_difficulty_rules.rs` 的 `script_guard()` / `difficulty_rule()` 精确查表表达：newbie 首波延迟 / 波间隔 / `expSeen` 扩张耐心仅由查表读出，`[待核]` 秒数 / 次数 / 英雄等级 / 复活系数一律按 ADR 0004 运行时注入、不冻结进编译期玩法常量；`R1.1` 不可移动实体 MUST NOT 出现在 `Move` 命令 Scenario 中，编组 / 进攻命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门。
- 决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流（英雄池洗牌只读既有 match-owned 主 LCG 当前值、不推进）。优先不新增权威运行态字段、不 bump 三版本号；若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变。
- 新增 CPU 回归：六级 ladder 稳定序与编队门槛、newbie 首波 / 波间隔整数帧换算、英雄作为 build row 按复活计价且复活中计入队列、形态①反例元断言（决策进帧流 / 第二套随机流 / 越权回落 / 复活按基地价计价必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「captain 进攻波次与英雄复活计价的六级目标阶梯」requirement，与既有两条及同批子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/ai_captain*.rs` 一类模块与 `run_ai` 只读消费接缝、`lib.rs` 加 `pub mod`，同模块外置 `*_tests.rs`；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；未注入态 golden hash 不变；`pickTarget` 与编组遍历按稳定 `EntityId` / `PlayerId` 序，不引入墙钟与浮点 dt。
