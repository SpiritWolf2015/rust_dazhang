## 决策

### D1 施法决策复用既有 `run_ai_casting` 接缝、不新增决策源

`w3-core` 已有 `run_ai_casting` / `sim_match_ai_casting.rs` 接缝，本批把 `tryCast` 分层、独立 pass 时钟、友敌池、命令卡序、不作弊可用性门接入同一接缝，沿用子 change 2 规格门拍板的形态①「冻结定义只读分派」；施法命令仍经 `validate_gameplay_command` + `apply_gameplay` 同一门。业务规则 `R12.7` / `R12.2` / `R9.3`，核实状态 `[取舍]`（本项目架构决定；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已裁决；总纲 K5 / K9 已登记既有施法接缝）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义重算同一友敌池与规则表，不引入墙钟 / 浮点 dt / 私有随机流，不新增待验证面。
- **备选**：① 权威侧算好施法命令注入 lockstep 帧流 → 否，与 §0.3 T5 及 `R12.2` 相悖；② 另立 `AiCaster` 决策线程 / 第二套施法接缝 → 否，第二套 AI 决策源且丢弃既有 `sim_match_ai_casting.rs`；③ 改 `MeleeConfig` 携带施法计划 → 否，ADR 0005 canonical 代价。
- **架构原则**：唯一状态所有者、显式失败不静默降级、DIP（决策器只读注入）、CARP（复用既有接缝）。

### D2 独立 pass 时钟、友敌池与规则表稳定序

`openwar3/src/ai/casting.ts:45` 的 `CAST_PERIOD=0.5` 与 `:497-524` 的 `AiCaster.pass` 给出「与 2s 建造 / 1s 进攻并列的半秒独立时钟、`own` / `foes` / `seenFoes` 友敌池、`armAutocasts` → `tickDefend` → `tryCast` 顺序、上一 pass 血量快照作被攻击信号」；`:226` 的 `CAST_RULES` 与 `:605-623` 的 `tryCast` 给出「按能力稳定遍历、查规则表、未知 code 不施法」的形状。核实状态 `[已核]`（固定提交 `f66d2830` 逐锚打开）；`CAST_PERIOD=0.5` 浮点秒换算 30 Hz 整数帧周期，不照搬分数错峰。业务规则 `R12.7` / `R1.1`。

- **ADR 0002 影响**：友敌池与能力遍历按稳定 `EntityId` 序、规则表按 code 精确查表；不改 `step()` 帧阶段、不新增旁路。跨平台确定性影响：稳定遍历序消除平台间容器迭代差，整数帧周期消除浮点 dt 累积差。
- **备选**：① 照搬 0.5 秒浮点 dt → 否，ADR 0002；② 直接用世界单位迭代序构造池 → 否，容器序不稳定；③ 把规则表散落 `if code == ...` → 否，无法查表 / 反例验证。
- **架构原则**：正确性 / 确定性优先、OCP（新增 code 不改判据）、SRP（施法层单一职责）。

### D3 不作弊可用性门与迷雾权威分槽只读消费

`openwar3/docs/melee-ai.md:268-334` 的 Spells 段明确「Legality is asked of the sim」——`castUseError` / `castError` 决定魔力、冷却、升级前置、Targets Allowed、极性、是否有尸体，「chooser only decides WHICH of the legal targets, so it can never be more permissive than the button」；`openwar3/src/ai/casting.ts:605-623` 的 `tryCast` 在择目标前先问 `castUseError`。本项目把该门接到既有技能 / 命令校验门；`seenFoes` 一类可见性只读消费 `R10.5` 按玩家视角分槽的**权威迷雾状态**（进 FNV-1a 哈希 / 快照 / `first_difference()` / 恢复），不反写 `RtsMatch`、不另立第二套网格；`bypassFog` 只读知识门由 `ai-insane-privileges` 承接、不在本批引入。核实状态 `[已核]`（不作弊门结论与权威分槽口径：`WC3-MELEE-RULES.md:231` R10.5、`:59` T3；`openspec/specs/authoritative-fog-of-war/spec.md`）与 `[待核]`（周期 / 阈值 / 目标评分：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）。业务规则 `R12.7` / `R10.5` / `R9.3`。

- **ADR 0002 影响**：优先复用既有权威态、不新增权威运行态字段、不进哈希 / 快照新段、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：只读消费权威分槽不引入新派生网格，注入值经 `defs_hash` / `content_hash` 同源核对。
- **备选**：① AI 自设一套更宽松的可用性判断 → 否，作弊且与「同一命令门」相悖；② 把迷雾当表现层只读派生、另立第二套网格 → 否，`R10.5` / §0.3 T3 已 supersede 旧句（总纲 C9 / R6）；③ 在本批提前引入 `bypassFog` → 否，越出本子 change 边界且会与 `ai-insane-privileges` 重复收敛；④ 冻结社区经验阈值 → 否，ADR 0004。
- **架构原则**：唯一状态所有者、只读派生不反写权威状态、显式失败不静默降级。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：决策进 `CommandBatch` / 第二套决策源或随机流 / 绕过可用性门 / 反写迷雾权威态 / 注入未进 `defs_hash` / 不可移动实体收到 `Move` 全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定序；`CAST_PERIOD=0.5` 与建造 / 进攻浮点秒周期一律换算整数帧。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；迷雾不另立第二套网格。
- 分层依赖：`w3-core` 零依赖，表现层只读消费权威派生、不反写模拟状态。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考、`src/ai/{casting,index}.ts` 与 AI 施法 / 条件逻辑）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/hotkeys.md`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K1–K12 的已核锚（含 K5 / K9 / K10），缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 施法独立 pass 时钟 | `openwar3/src/ai/casting.ts:45`、`openwar3/docs/melee-ai.md:268-285` | `CAST_PERIOD=0.5` 与建造 / 进攻 pass 并列的独立时钟形状 | 0.5 秒浮点 dt 换算 30 Hz 整数帧；不改 `step()` 帧阶段、不照搬分数错峰 |
| K2 `[已核]` 规则表与能力稳定遍历 | `openwar3/src/ai/casting.ts:226,605-623` | `CAST_RULES` 按 code 查表、`tryCast` 先过滤等级 / 冷却 / 被动 / 自动施法再择目标 | 不照搬 TypeScript 类结构；技能语义键真值以本机导出表为准（ADR 0004），不复制源文件（MIT 只读、ADR 0001） |
| K3 `[已核]` 友敌池与 pass 顺序 | `openwar3/src/ai/casting.ts:497-524` | `own` / `foes` / `seenFoes` 分层、`armAutocasts` → `tickDefend` → `tryCast` 稳定顺序、上一 pass 血量快照作被攻击信号 | 池构造改用稳定 `EntityId` 序，不用世界容器迭代序；`seenFoes` 只读消费 `R10.5` 权威迷雾分槽、不另立网格 |
| K4 `[已核]` 不作弊可用性门与命令卡序 | `openwar3/docs/melee-ai.md:320-334`、`openwar3/src/ai/casting.ts:605-623` | `castUseError` / `castError` 决定魔力 / 冷却 / 升级前置 / Targets Allowed / 极性 / 尸体，「chooser 只决定哪个合法目标」 | AI MUST NOT 比玩家点击更宽松，所有施法仍经既有 `validate_gameplay_command` + `apply_gameplay` 同一门；不借 `RtsController.execute` 旁路（`R9.3`） |
| K5 `[已核]` 不作弊与 INSANE 特权分账 | `openwar3/docs/melee-ai.md:509-522`、`openwar3/docs/computer-plus.md:160-175` | 「where it runs, and why it cannot cheat」与「Computer+ takes neither, at any difficulty」 | `bypassFog` / 双倍收益属引擎特权、由 `ai-insane-privileges` 承接，本批不提前引入；`bypassFog` 只作基于权威迷雾分槽的只读知识门，不改写迷雾权威态 |
| K6 `[已核]` 决策分 pass 与顺序 | `openwar3/src/ai/index.ts:25-56,167-173,248-266`、`openwar3/src/ai/casting.ts:45` | 三条独立时钟与稳定顺序 | 浮点秒周期换算整数帧；不新增第二套 AI 决策源 / 随机流 |
| K7 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-casting-decisions`、`python tools/scripts/verify_all.py --fingerprint ai-casting-decisions` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
