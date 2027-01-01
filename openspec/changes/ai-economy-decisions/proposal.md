# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.4 指定本子 change 承接三档电脑玩家的**采集 / 维修 / 扩张决策**。当前 `w3-core::run_ai` 的中性回落只发 `Gather`，没有 harvest slices 累积有序的采集切分、没有 `SetPeonsRepair` 的全难度无条件维修、也没有把 INSANE 双倍采集收益限定在 DEPOSIT 入账且仍穿 `upkeepShare` / `afterTax` 的结算口径，AI 玩家的经济闭环仍缺。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R3.2`（维护费按人口档折减采金）、`R1.1`（实体分类：金矿 / 树木 / 建筑 MUST NOT 响应 `Move`）与 `R9.3`（交互走既有命令面与资源结算、不新增旁路写入），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `run_ai` 决策接缝内新增经济决策层：以 `openwar3` 固定提交 `f66d2830` 的 `docs/melee-ai.md:100-179`（Harvest slices are cumulative and ORDERED、`SetPeonsRepair` 全难度、A town is a gold mine）、`src/ai/aiPlayer.ts:1873-1889`（`harvestGold` / `harvestWood` / `applyHarvest` 有序 plan）、`:2250`（`applyRepairs`）、`src/ai/index.ts:335-370`（`buildPass` 内的 `applyRepairs` → `peonAssignment` → `applyHarvest` 次序）、`src/sim/world.ts:29876-29899`（`harvestBonus` 只在 DEPOSIT 端乘一次且仍穿 `upkeepShare` / `afterTax`）为只读对照，用 Rust 重写等价语义：采集切片累积有序、已在正确岗位的单位不重复下令、`SetPeonsRepair` 全难度无条件且先于采集切分、维修 crew 先占用名额再分配余下工人。
- INSANE 双倍采集收益 MUST 只在 DEPOSIT 入账乘一次，且仍穿既有 `upkeepShare` / `afterTax` 维护费 / 税收结算（`R3.2`）；MUST NOT 改 pickup 端携带量、矿点枯竭时程或资源点权威状态；倍率 `[待核]` 按 ADR 0004 运行时注入、不冻结编译期玩法常量。
- 决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；采集 / 维修 / 扩张命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门。优先不新增权威运行态字段、不 bump 三版本号；若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变；`R1.1` 不可移动实体 MUST NOT 出现在 `Move` 命令 Scenario 中。
- 新增 CPU 回归：harvest slices 累积有序与已在岗不重派、`SetPeonsRepair` 全难度无条件与 crew 先占名额、INSANE 收益只在 DEPOSIT 乘一次且穿维护费 / 税收、形态①反例元断言（收益乘两次 / 改 pickup 携带量或矿点枯竭 / 决策进帧流 / 第二套决策源必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「采集维修扩张决策与 INSANE 收益的 DEPOSIT 端一次性入账」requirement，与既有两条及后续子 change 的 requirement 不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/ai_economy*.rs` 一类模块与 `run_ai` 只读消费接缝、`lib.rs` 加 `pub mod`，同模块外置 `*_tests.rs`；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；未注入态 golden hash 不变；`defs_hash` / `content_hash` 仍是注入值的同源核对点。
