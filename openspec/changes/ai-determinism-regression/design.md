## 决策

### D1 三档闭环回归只作只读验收、集中在既有 `tests/determinism.rs`

前六类子 change 各自接入 `run_ai` 决策接缝后，由本批把「双实例逐帧哈希、快照往返、`first_difference()`、golden hash、决策源唯一与不入联机帧流、形态①反例元断言」收成一条只读验收线，落 `crates/w3-core/tests/determinism.rs` 与同模块外置 `*_tests.rs`；不改 `run_ai` 决策语义、不新增权威字段、不 bump 三版本号。业务规则 `R12.2` / `R12.4` / `R12.7`，核实状态 `[取舍]`（本项目验收决定；`CODEBUDDY.md §5` / §7 命令速查、ADR 0002 复核记录）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：`SimFixed` Q47.16 整数数学、整数帧 30 Hz、`ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照（头部含 `defs_hash` / `content_hash`）一律不改，只加断言；未注入态 golden hash 不变。跨平台确定性影响：回归在 Debian13 VM 与 Windows 双平台可复跑，但 macOS / ARM64 / 其它 rustc 版本仍属待验证项、不声称全平台达成。
- **备选**：① 每类子 change 各自放一份全量闭环回归 → 否，重复且无法统一验收线；② 用真窗口 `8.x` 人工清单代替 CPU 回归 → 否，人工清单属人工独占、AI 不代签；③ 只跑全绿不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」。
- **架构原则**：SRP（回归层单一职责）、显式失败不静默降级、正确性 / 确定性优先。

### D2 决策源唯一与「不入联机帧流」作可断言判据

`openwar3/docs/melee-ai.md:509-522` 的「Where it runs, and why it cannot cheat」与 `openwar3/src/ai/index.ts:25-56,91-122,248-266` 的独立 pass 时钟给出「决策在哪一侧跑、按什么稳定顺序」的对照；本项目按 `WC3-MELEE-RULES.md:61` §0.3 T5 已裁决的「各端 `run_ai` 重算 + 同步规则」，把「`CommandBatch` / 回放字节与基线逐字节一致、不存在第二套 AI 决策源或随机流」写成可断言判据，沿用形态①「冻结定义只读分派」。核实状态 `[已核]`（上游口径锚）与 `[取舍]`（本项目架构裁决：总纲 K7 / K11）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：回归证明 AI 决策不进联机帧流即不引入新的命令排序 / 帧阶段 / 哈希字段；注入态身份变化只经 `defs_hash` / `content_hash` 核对。跨平台确定性影响：各端以同一冻结定义重算，回归两端同源是跨平台确定性的前置证据、不等于全平台已验证。
- **备选**：① 借 `openwar3` authority-side 单端决策 + `RtsController.execute` 命令下发 → 否，与 §0.3 T5 相悖；② 用口头约定代替逐字节断言 → 否，不可机械复核；③ 引入私有 Park–Miller 流再断言其确定性 → 否，新增随机流须进哈希 / 快照。
- **架构原则**：唯一状态所有者、冻结输入边界、只读派生不反写权威状态。

### D3 快照往返 / `first_difference()` / 迷雾权威分槽一并覆盖

`openwar3/src/ai/aiPlayer.ts:331-352,376-425` 的知识门与 `openwar3/src/ai/casting.ts:45,497-524` 的独立 pass / 友敌池说明 AI 决策会读取按玩家视角的可见性；本项目迷雾 / 视野是按玩家视角分槽的**权威状态**（`R10.5` / `WC3-MELEE-RULES.md:59` T3，进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复）。故回归 MUST 覆盖快照往返、`first_difference()` 独立诊断名与迷雾权威分槽四处同步，防止「知识门只读消费」被实现成第二套网格或旁路写权威态。核实状态 `[已核]`（权威态口径）与 `[取舍]`（回归覆盖清单决定）。业务规则 `R12.4` / `R10.5` / `R12.2`。

- **ADR 0002 影响**：不新增权威运行态字段、不新增哈希 / 快照段、不 bump 三版本号；若前序子 change 实施期新增权威字段，本回归 MUST 按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红一并复核。跨平台确定性影响：快照逐字节往返是跨平台 golden hash 比对的前置条件，不替代人工 / VM 的双平台比对。
- **备选**：① 只比状态哈希不比快照往返 → 否，恢复路径未覆盖；② 把迷雾当表现层只读派生 → 否，`R10.5` 已 supersede 旧句（总纲 C9 / R6）；③ 用 `first_difference()` 笼统断言有差异 → 否，需独立诊断名可定位。
- **架构原则**：唯一状态所有者、分层依赖、显式失败不静默降级。

### D4 反向验证（改坏验红）与跨平台边界如实登记

新增回归 MUST 含形态①反例元断言：决策进帧流 / 第二套决策源或随机流 / 注入未进 `defs_hash` / 快照漏字段 / 日程不稳定序 / 未注入态被改写全部验红，修复态通过；证据形态取「测试内构造反例并加元断言防退化」，保留命令输出。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：Windows 与 Debian 12 x86_64 / rustc 1.99.1 已过离线 golden hash 逐字节比对（ADR 0002 复核记录、`openspec/specs/cross-platform-determinism/spec.md`）；macOS / ARM64 / 其它 rustc 版本与双平台 golden hash 比对一律「待人工 / 待 VM」，AI 不代签。
- **备选**：① 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规；② 把 CPU 回归写成「跨平台确定性已达成」 → 否，与 ADR 0002 待验证项相悖。
- **架构原则**：显式失败不静默降级、诚实边界（不冒充人工验收）。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、FNV-1a 哈希与快照口径一律不改，只加断言。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；回归不新增权威状态 / 随机流。
- 分层依赖：`w3-core` 零依赖，回归只经既有只读接口消费权威派生。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑 / 口径对照、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考、`src/ai/{casting,index}.ts` 与 AI 施法 / 条件逻辑）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / 联机回放工程实践）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实、不得据其声称 ADR 0002 跨平台确定性已达成。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K3 / K5 / K7 / K8 / K10 / K11 的已核锚，缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 决策分 pass 与稳定顺序 | `openwar3/src/ai/index.ts:25-56,91-122,248-266`、`openwar3/src/ai/casting.ts:45` | 建造 / 进攻 / 施法独立时钟与 `buildPass` 顺序，作回归需覆盖的 pass 清单对照 | 浮点秒 dt 与分数错峰换算整数帧；不改 `step()` 帧阶段、不新增旁路；不复制源文件（MIT 只读、ADR 0001） |
| K2 `[已核]` 施法 pass 与友敌池顺序 | `openwar3/src/ai/casting.ts:45,497-524,605-623` | `AiCaster.pass` / `tryCast` 的稳定顺序与不作弊可用性门，作回归帧推进覆盖对照 | 池构造改用稳定 `EntityId` 序；不照搬 TypeScript 类结构 |
| K3 `[已核]` 不作弊与 authority-side 口径对照 | `openwar3/docs/melee-ai.md:509-522`、`openwar3/docs/computer-plus.md:160-175` | 「Where it runs, and why it cannot cheat」作「决策在哪侧跑」的对照；同一校验门、无旁路 | 不借 authority-side 单端决策 + `RtsController.execute` 命令下发（与 `WC3-MELEE-RULES.md:61` §0.3 T5 相悖）；本项目断言决策不进联机帧流 |
| K4 `[已核]` INSANE 知识门与权威迷雾分槽 | `openwar3/src/ai/aiPlayer.ts:331-352,376-425`、`openwar3/docs/melee-ai.md:246-263` | `bypassFog` / `knows` 只读知识门的两问，作回归覆盖迷雾权威分槽四处同步的对照 | 迷雾是按玩家视角分槽的**权威状态**（`WC3-MELEE-RULES.md:231` R10.5、`:59` T3），进 FNV-1a 哈希 / 快照 / `first_difference()` / 恢复；不另立第二套网格、不反写权威态 |
| K5 `[已核]` DEPOSIT 端入账与不作弊分账 | `openwar3/src/sim/world.ts:5376-5386,29876-29879`、`openwar3/src/game/rts.ts:1465-1480` | 倍率只在 DEPOSIT 乘一次且穿 `upkeepShare` / `afterTax`，作回归资源结算对照 | 倍率 `[待核]` 按 ADR 0004 运行时注入；不改 pickup 携带量 / 矿点枯竭时程 |
| K6 `[取舍]` 决策源落点与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch`；参考对照报告结论 18 作取舍判断 | 结论 18 的「不能只放冻结定义」是 `[取舍]` 判断、非承重约束；不引入私有 Park–Miller 随机流，优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-determinism-regression`、`python tools/scripts/verify_all.py --fingerprint ai-determinism-regression` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：重跑 `cargo test -p w3-core --test determinism -- --nocapture`（本批核心必选项）、`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变、保留验红 / 修复态命令输出。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；`docs/references/WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板。
