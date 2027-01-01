# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.3 指定本子 change 承接三档电脑玩家的**建造 / 训练 / 升级决策**。当前 `w3-core::run_ai` 在注入难度后只按 `ai_difficulty_schedule.rs` 派生日程、中性回落仍只发 `Gather`，不会填 build array、不会按 `SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 三类 row 分派、也没有 newbie 只研 1 级与塔、二三级生产、第二英雄门槛等脚本守卫，AI 玩家仍无法建造 / 训练 / 升级。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R1.1`（实体分类：建筑 / 资源点 MUST NOT 响应 `Move`）与 `R3.2`（资源与维护费口径），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- 在 `w3-core` 既有 `run_ai` 决策接缝内新增建造决策层：以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/aiPlayer.ts:641-727`（`initBuildArray` / `setBuildAll` / `setBuildRow` / `setBuildNext` / `setBuildUpgr`）、`:860`（`runBuildLoop`）、`:1372-1394`（`placeStructure` / `produce` / `research`）、`src/ai/scriptAi.ts:948-964`（`OneBuildLoop` native 顺序）、`src/ai/index.ts:248-266`（`buildPass` 顺序）、`src/ai/human.ts:40-57,76-144`（四族建造行样板）为只读对照，用 Rust 重写等价语义：build array 稳定序、`SetBuildUnit` / `SetBuildUpgr` / `SetBuildExpand` 三类 row、逐个 row 的「已达数量即跳过 / 买不起的第一个单位 row 停止 / 升级 row 买不起则跳过」顺序、产出的命令经既有 `validate_gameplay_command` + `apply_gameplay` 同一门。
- 三档差异只经 `ai_difficulty_rules.rs` 的 `script_guard()` / `difficulty_rule()` 精确查表表达：newbie 只研 1 级升级与塔、不放二三级生产与第二英雄；normal / insane 走同一建造顺序、无脚本守卫；`[待核]` 阈值 / 数量 / 升级等级一律按 ADR 0004 运行时注入、不冻结进编译期玩法常量。
- 决策 MUST 落在既有 `run_ai` 各端重算接缝内，沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流；优先不新增权威运行态字段、不 bump 三版本号。若确需新增权威字段，MUST 写清 `CODEBUDDY.md §5` 四处同步（状态哈希 / 快照 / 恢复 / `first_difference()`）、`SNAPSHOT_VERSION` 29→30、golden hash 重取与反向验证改坏验红，未新增字段按「内核零改动不 bump」先例处理。
- 未注入难度态的 `run_ai` 中性回落（只发 `Gather`）MUST 逐字节不变；整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 哈希口径不变；`R1.1` 不可移动实体 MUST NOT 出现在 `Move` 命令 Scenario 中。
- 新增 CPU 回归：build array 稳定序与三类 row 分派、newbie 守卫与二三级生产 / 第二英雄门槛、注入 / 未注入逐字节分界、形态①反例元断言（决策进帧流 / 第二套决策源 / 越权回落必失败）。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-difficulty`: 新增「建造 / 训练 / 升级决策的 build array 与难度守卫」requirement，与既有两条（语义表 / 冻结定义注入）不重复。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；后续实施落 `crates/w3-core/src/ai_build_order*.rs` 一类模块与 `run_ai` 只读消费接缝，`lib.rs` 加 `pub mod`，同模块外置 `*_tests.rs`；不复制 `openwar3` TypeScript 源文件、不引入依赖 / 子模块、不写资产。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/verify_all.py` 在 Debian13 VM 侧执行并回传结论。
- 确定性：不改变帧阶段 / 命令排序 / 哈希编码 / 快照字段集合；新增权威状态字段时按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号，未注入态 golden hash 不变。
