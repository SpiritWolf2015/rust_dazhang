## 决策

### D1 两项 INSANE 特权只作知识门与 DEPOSIT 入账，特权经 `engine_privilege()` 精确查表

`ai-difficulty-semantics` 已把三档分账为「Easy 全在脚本守卫、Insane 全在引擎特权、Normal 两者皆无」；本批只把 `Insane` 的两项引擎特权接进既有 `run_ai` 接缝，特权命中 MUST 经 `engine_privilege()` / `difficulty_rule()` 精确查表，沿用子 change 2 规格门拍板的形态①「冻结定义只读分派」。业务规则 `R12.7` / `R12.2`，核实状态 `[已核]`（`openspec/specs/ai-difficulty/spec.md:9-26`；`openwar3/docs/melee-ai.md:221-263`，固定提交 `f66d2830`）。两项特权是作弊、用户 2027-01-01 明确要求三档电脑 AI 故纳入实现范围（总纲 P4 / K10），但不静默放宽边界。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义查表命中同一特权，知识门只读、入账穿既有整数结算，不新增待验证面。
- **备选**：① 把特权做成连续倍率滑块 → 否，与三档离散分账及精确查表相悖；② 权威侧算好特权结果注入 lockstep 帧流 → 否，与 §0.3 T5 及 `R12.2` 相悖；③ 另立特权决策线程 → 否，第二套 AI 决策源。
- **架构原则**：唯一状态所有者、显式失败不静默降级、OCP（查表而非散落 if）、DIP（决策器只读注入）。

### D2 `bypassFog` 只作基于权威迷雾分槽的只读知识门

`openwar3/src/ai/aiPlayer.ts:331-352` 的 `bypassFog = difficulty === MELEE_INSANE`、`:376-425` 的 `knows` / `detects` 门与注释明确「只门控地图从未承诺的敌方扩张是否可见、该扩张是否有塔；敌方主基地、野怪营地、己方城镇是地图数据、不受门控」；`openwar3/docs/melee-ai.md:246-263` 与 `docs/computer-plus.md:160-175` 复核该分账。本项目迷雾 / 视野是按玩家视角分槽的**权威状态**（`R10.5` / `WC3-MELEE-RULES.md:59` T3，进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复），故 `bypassFog` MUST 只作基于该权威分槽的**只读知识门**、表现层只读消费、不反写 `RtsMatch`、不另立第二套网格、不改写迷雾权威态。核实状态 `[已核]`（权威态口径）与 `[取舍]`（本项目对只读门的落地决定；参考项目无答案）。业务规则 `R12.7` / `R10.5`。

- **ADR 0002 影响**：不新增权威运行态字段、不新增哈希 / 快照段、不 bump 三版本号；迷雾权威态四处同步保持原样。跨平台确定性影响：知识门是只读派生，不引入新权威状态即不引入跨平台哈希分歧面。
- **备选**：① 把迷雾当表现层只读派生、另立第二套网格 → 否，`R10.5` / §0.3 T3 已 supersede 旧句（总纲 C9 / R6）；② 让 `bypassFog` 改写视野网格「看得见」→ 否，反写权威态且改变迷雾哈希 / 快照；③ 门控敌方主基地 / 野怪营地 → 否，与上游注释和 `R12.7` 波次语义不符。
- **架构原则**：只读派生不反写权威状态、唯一状态所有者、分层依赖（表现层只读）。

### D3 DEPOSIT 端乘一次且穿维护费 / 税收，倍率 `[待核]` 运行时注入

`openwar3/src/game/rts.ts:1465-1480` 的 `startMeleeAI` 只对 `MELEE_INSANE` 调 `setHarvestBonus`；`openwar3/src/sim/world.ts:5376-5386` 定义玩家→倍率映射并注明「只在 DEPOSIT、矿点按所有人的时程枯竭」，`:29876-29879` 的结算 `afterTax(..., Math.floor(carry * factor * upkeepShare(...)))` 给出乘一次且仍穿 `upkeepShare` / `afterTax` 的形状；`INSANE_HARVEST_FACTOR=2`（`openwar3/src/ai/ids.ts:387-402`）自述为社区 / 安装外经验值。故本项目只接结算形状，倍率 `[待核]` 按 ADR 0004 运行时注入。核实状态 `[已核]`（结算形状）与 `[待核]`（倍率真值：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）。业务规则 `R12.7` / `R3.2` / `R9.3`。

- **ADR 0002 影响**：优先复用既有资源结算权威态、不新增权威运行态字段、不进哈希 / 快照新段、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：整数 `SimFixed` Q47.16 数学与既有 `afterTax` 口径不变，注入值经 `defs_hash` / `content_hash` 同源核对。
- **备选**：① pickup 端翻倍携带量 → 否，改矿点枯竭时程；② 入账后补发一次 → 否，乘两次且绕过维护费；③ 把 `2` 冻结进编译期玩法常量 → 否，ADR 0004；④ 借 Computer+ `PlusProfile` 数值 → 否，Computer+ 是原创增强 AI、明言两档都不取特权。
- **架构原则**：冻结输入边界、唯一状态所有者、显式失败不静默降级。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：反写迷雾权威态 / 另立第二套网格 / 地图已知数据被门控 / `Newbie` / `Normal` 越权享有特权 / 倍率冻结进常量 / 乘两次 / 决策进 `CommandBatch` / 第二套决策源全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定序；特权不引入浮点 dt / 私有随机流 / 墙钟。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；迷雾不另立第二套网格、资源不另立第二套账本。
- 分层依赖：`w3-core` 零依赖，表现层只读消费权威派生、不反写模拟状态。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/computer-plus.md` / `src/ai/plus/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K2 / K3 / K6 / K10 的已核锚，缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` INSANE 难度与 `bypassFog` 绑定 | `openwar3/src/ai/aiPlayer.ts:331-352` | `readonly difficulty` 由 seat 构造参数传入、`bypassFog = difficulty === MELEE_INSANE` 的离散分账 | 不照搬 TypeScript 类结构；本项目按 `engine_privilege()` 精确查表命中 `Insane`、不引入私有 Park–Miller 随机流（同段注释明确 AI 自有流，本项目不借） |
| K2 `[已核]` `knows` / `detects` 知识门与不受门控的地图数据 | `openwar3/src/ai/aiPlayer.ts:376-425` | 只门控「敌方扩张是否可见 / 是否有塔」两问、敌方主基地 / 野怪营地 / 己方城镇不受门控；`detects` 先于 `bypassFog` | 本项目迷雾是按玩家视角分槽的**权威状态**（`WC3-MELEE-RULES.md:231` R10.5、`:59` T3），`bypassFog` 只作基于权威分槽的只读知识门、不反写 `RtsMatch` / 不另立第二套网格 |
| K3 `[已核]` 特权只在 INSANE 席设置 | `openwar3/src/game/rts.ts:1465-1480` | `startMeleeAI` 仅对 `MELEE_INSANE` 调 `setHarvestBonus`，且注释明确作用于 CREDIT 而非 load | 不改 `MeleeConfig` / `w3-net` 协议；倍率 `[待核]` 按 ADR 0004 运行时注入，不冻结编译期常量 |
| K4 `[已核]` `harvestBonus` 与 DEPOSIT 端一次性入账 | `openwar3/src/sim/world.ts:5376-5386,29876-29879` | 玩家→倍率映射、只在 DEPOSIT 乘一次、`afterTax` / `upkeepShare` 仍生效、矿点按所有人时程枯竭 | 不改 pickup 携带量 / 矿点枯竭时程 / 资源点权威状态、不乘两次或绕过 `R3.2` 维护费 / 税收 |
| K5 `[已核]` Insane 全在引擎、两项特权 | `openwar3/docs/melee-ai.md:246-263`、`openwar3/src/ai/ids.ts:387-402` | 「Easy 全在脚本、Insane 全在引擎、Normal 两者皆无」与两项特权分账 | 两项特权是社区记载的作弊、不冒充 WC3 规则事实；`INSANE_HARVEST_FACTOR=2` 自述安装外来源、`[待核]` |
| K6 `[已核]` 不作弊口径与 Computer+ 对照 | `openwar3/docs/computer-plus.md:160-175`、`openwar3/docs/melee-ai.md:509-522` | 「It does not cheat」、Computer+ 两档都不取特权、差异集中在 `PlusProfile` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；`PlusProfile` 只作工程手法对照、不得当经典三档主参考（总纲 K6 / K12） |
| K7 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 优先级裁决按 `UPSTREAM.md`「参考优先级」；不新增第二套 AI 决策源 / 随机流 |

## 验证方式

- `openspec validate ai-insane-privileges`、`python tools/scripts/verify_all.py --fingerprint ai-insane-privileges` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变、迷雾权威态四处同步不被改写。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
