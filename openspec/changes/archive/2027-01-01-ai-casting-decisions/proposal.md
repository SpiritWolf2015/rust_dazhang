# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.6 指定本子 change 承接三档电脑玩家的**施法决策分层**。当前 `w3-core` 既有 `run_ai_casting` / `sim_match_ai_casting.rs` 接缝只覆盖部分施法形状，没有 `tryCast` 的规则分派、独立 pass 时钟、友敌池（`own` / `foes` / `seenFoes`）、命令卡序与「不作弊可用性门」，三档 AI 的施法决策仍不闭合。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R10.5`（迷雾 / 视野是按玩家视角分槽的权威状态、进哈希 / 快照 / `first_difference()` / 恢复，表现层只读消费）、`R9.3`（交互走既有命令面与资源结算）与 `R1.1`（实体分类），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 复用并扩展 `w3-core` 既有 `run_ai_casting` / `sim_match_ai_casting.rs` 接缝：以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/casting.ts:45`（`CAST_PERIOD=0.5` 独立时钟）、`:226`（`CAST_RULES` 注册表）、`:497-524`（`AiCaster.pass` 的 `own` / `foes` / `seenFoes` 友敌池与 `armAutocasts` → `tickDefend` → `tryCast` 顺序）、`:605-623`（`tryCast` 的能力遍历与 `castUseError` 可用性门）、`docs/melee-ai.md:268-334`（Spells — the one part with no script to port、命令卡 / 合法性由 sim 判定）为只读对照，用 Rust 重写等价语义：施法决策独立 pass 时钟换算 30 Hz 整数帧、按稳定 `EntityId` 序构造友敌池、命令卡序稳定、能力遍历先过 `castUseError` 一类既有可用性门再择目标。
- 「不作弊可用性门」MUST 由既有技能 / 命令校验门回答魔力、冷却、升级前置、Targets Allowed、目标阵营与「是否有尸体」等，AI MUST NOT 比玩家的点击更宽松；`R10.5` 迷雾为按玩家视角分槽的**权威状态**，`seenFoes` 一类可见性判断 MUST 只读消费该权威分槽、不反写 `RtsMatch`、不另立第二套网格或 `bypassFog` 门（`bypassFog` 由 `ai-insane-privileges` 承接）。
- 决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；施法命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门。优先不新增权威运行态字段、不 bump 三版本号；若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变；`[待核]` 周期 / 阈值 / 目标评分按 ADR 0004 运行时注入、不冻结编译期玩法常量。
- 新增 CPU 回归：独立 pass 时钟整数帧换算与稳定序、友敌池与命令卡序、不作弊可用性门（非法目标 / 冷却 / 魔力不足 MUST 拒绝）、形态①反例元断言（决策进帧流 / 第二套决策源 / 绕过可用性门 / 反写迷雾权威态必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「施法决策分层与不作弊可用性门」requirement，与既有两条及同批子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/sim_match_ai_casting.rs` 既有接缝与同模块外置 `*_tests.rs`，必要时加 `ai_casting*.rs` 模块、`lib.rs` 加 `pub mod`；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；迷雾权威分槽只读消费、不新增第二套网格；未注入态 golden hash 不变。
