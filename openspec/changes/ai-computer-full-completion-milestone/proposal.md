# Proposal

## Why

用户 2027-01-01 明确拍板：按此前「依 `openwar3` 源码设计用 Rust 重写完整实现技能」的同样方法，**完整实现 AI 电脑玩家**，也就是 WC3 里简单（Computer (Easy) / `MELEE_NEWBIE`）、中等（`MELEE_NORMAL`）、令人发狂（`MELEE_INSANE`）三档电脑的 AI 功能；先新建一个**总 change / 伞 change**，再多次提交、多个子 change，中途不停，直到总 change 全做完归档。当前联机 Melee 的 AI 只由 `w3-core::run_ai` 对 Idle 单位发 `Gather`，不会建造 / 训练 / 升级 / 扩张 / 出英雄 / 进攻，三档难度未落地；`docs/roadmap/1.0-gameplay-milestones.md` §1 明确把「AI 全量行为」列为真正缺口，`CODEBUDDY.md §1` 与 `WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R12.4` 规定「AI 玩家全部功能属 1.0 必做」且 AI 决策在 `w3-core` 各端确定性重算、MUST NOT 作为独立命令注入联机 `CommandBatch`。阶段定位沿用 P0–P6 已归档地基之后的 1.0 玩法收口，1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）与 ADR 0003 第一次修订（AI 玩家全部功能纳入 1.0）/ 第七次修订（完整 JASS VM + 触发器、AI 决策器内部形态为 JASS 脚本解释覆盖 R12.7 六类行为）是本 change 的直接范围依据；不新增里程碑编号，由既有 M6（`docs/roadmap/1.0-gameplay-milestones.md` §4 的 AI 六类行为 / 完整 JASS VM）承接 AI 全量行为收口，不走 M4 技能全量。资产与法律边界按 ADR 0001（`openwar3` MIT 单向兼容、只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖），确定性按 ADR 0002，数值真值按 ADR 0004 运行时读本机导出表，联机帧流按 ADR 0005。

## What Changes

- **本 change 只做总纲**：定义「按 `openwar3` 固定提交 `f66d2830` 的 AI 源码设计完整实现三档电脑玩家」的剩余功能分解、子 change 序列、每批验收判据、总 change 归档条件与进度跟踪口径；MUST NOT 以总 change 自身的一条回归冒充 AI 功能已完整实现（用户本次明确沿用上一个伞 change 的做法）。
- **子 change 序列**（按 `openwar3/src/ai/` 子系统、`docs/melee-ai.md` / `docs/computer-plus.md` 与 1.0 AI 要求正交划分，逐个新建 / 实施 / 归档）：
  1. `ai-difficulty-semantics`：三档难度语义注册表（`MELEE_NEWBIE=1` / `MELEE_NORMAL=2` / `MELEE_INSANE=3`、脚本守卫 / 引擎特权分账、newbie 首波延迟 / 波间隔 / 升级上限的形状列），Rust 静态表 + 精确查表 + 形态①反例元断言。静态表只登记三档枚举 / 难度码与**合成中性形状**，`INSANE_HARVEST_FACTOR` / 波次秒数一类 `[待核]` 倍率与阈值不冻结进编译期玩法常量，由 ADR 0004 运行时注入读本机合法导出表。
  2. `ai-difficulty-injection`：难度档注入接缝，形态二选一由子 change 2 规格门按实际需要拍板——① 冻结定义只读分派（由 `MeleeConfig` / 本机导出数据派生，进 `defs_hash` / `content_hash`，不新增权威运行态字段、不 bump 三版本号）；② 新增 `AiState.difficulty` 或复用 `pending_tasks` 稳定键段，则按 `CODEBUDDY.md §5` 四处同步（哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红。两形态 MUST 满足「各端 `run_ai` 重算可读同一输入」。
  3. `ai-build-order-decisions`：建造 / 训练 / 升级决策（build array、`SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 语义、newbie 只研 1 级与塔 / 二三级生产 / 第二英雄门槛）。
  4. `ai-economy-decisions`：采集 / 维修 / 扩张决策（harvest slices 累积有序、`SetPeonsRepair` 全难度无条件、INSANE 双倍收益在 deposit 结算而不改变矿点枯竭）。
  5. `ai-captain-waves`：captain / 进攻波次 / 英雄与复活（newbie 首波四分钟与每波间隔、英雄作为 build row 按复活计价）。
  6. `ai-casting-decisions`：施法决策分层（`tryCast`、独立 pass 时钟、友敌池、命令卡序、不作弊可用性门）。
  7. `ai-insane-privileges`：INSANE 引擎特权与不作弊口径（`bypassFog` / `knows` 门、双倍采集收益；明确地图已知的敌方主基地与野怪营地不受该门约束）。
  8. `ai-four-race-profiles`：四族 AI 策略表（human / orc / elf / undead 建造行与 Computer+ `profile` / `plan` / `power` / `races` 对照）。
  9. `ai-determinism-regression`：三档确定性回归（双实例逐帧哈希、快照往返、`first_difference()`、golden hash、决策不进联机帧流）。
  10. `ai-milestone-closure`：汇总验收、三类文档同步收口与总 change 归档。
- **每批子 change** 自带四件套 + `decision-memo.md`、按 `openwar3` 固定提交 `f66d2830` 的逐锚对照、Rust 实现 + CPU 回归 + 形态①反向验证、规则 / 移植 / 源码分析三类文档同步结论；不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文正文、不新增里程碑编号、S1–S6 / N1–N6 不变。
- **确定性硬约束**：AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源；新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 同时进入状态哈希与快照并 bump 三版本号，未新增字段按既有「内核零改动不 bump」先例处理。
- **归档条件**：全部 10 个子 change 归档并合并主 specs、总纲 tasks 全勾、三档 AI CPU 回归与 `cargo test -p w3-core --test determinism` 全绿、`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给结论后，才归档本总 change；AI 不代签人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以总纲 requirements 记录「三档 AI 子 change 序列与进度跟踪」「总 change 归档条件与验收」两条；不改既有 requirement 语义，具体实现型 requirements 由各子 change 的 delta 提供。

## Impact

- 本 change 只写 `openspec/changes/ai-computer-full-completion-milestone/` 四件套 + `decision-memo.md` 与后续进度勾选；不写 Rust 源码、不改主 specs 正文（由子 change 归档时合并）。
- 文档：进度登记落在 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `decision-memo.md`「验证记录」；三类文档同步结论由子 change 各自承担，总 change 收口时汇总。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；`cargo fmt` / `cargo test` 由各子 change 在 Debian13 VM 侧执行并回传结论。
- 确定性：总纲不触碰 ADR 0002 契约；各子 change 新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 同时进入状态哈希与快照并 bump 三版本号。
