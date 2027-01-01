## 决策

### D1 经济决策落在既有 `run_ai` 重算接缝、不新增决策源

承接子 change 2 规格门拍板的形态①「冻结定义只读分派」，把 harvest slices、`SetPeonsRepair`、`applyHarvest` 与扩张决策接入 `run_ai` 从 `defs` 只读消费难度的同一接缝；采集 / 维修 / 扩张命令仍经 `validate_gameplay_command` + `apply_gameplay` 同一门。业务规则 `R12.7` / `R12.2` / `R9.3`，核实状态 `[取舍]`（本项目架构决定；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已裁决）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义重算同一切片分配序，不引入墙钟 / 浮点 dt / 私有随机流，不新增待验证面。
- **备选**：① 权威侧算好采集命令注入 lockstep 帧流 → 否，与 §0.3 T5 及 `R12.2` 相悖；② 另立经济决策线程 → 否，第二套 AI 决策源；③ 改 `MeleeConfig` 携带采集计划 → 否，ADR 0005 canonical 与三版本号代价。
- **架构原则**：唯一状态所有者、显式失败不静默降级、DIP（决策器只读注入）、LoD（只经既有门）。

### D2 harvest slices 累积有序、维修先于采集切分

`openwar3/docs/melee-ai.md:100-179` 明确「Harvest slices are cumulative and ORDERED」与「`SetPeonsRepair` — every melee computer repairs, at every difficulty」；`openwar3/src/ai/aiPlayer.ts:1873-1889` 的 `harvestGold` / `harvestWood` / `applyHarvest` 给出「按声明次序的 plan、已在对的岗位就继续做、plan 是 TARGET 不是 order」；`:2250` 的 `applyRepairs` 与 `openwar3/src/ai/index.ts:335-370` 的 `buildPass` 给出维修先于采集切分的次序。核实状态 `[已核]`（固定提交 `f66d2830` 逐锚打开）；`R1.1` 可移动性过滤与 `R9.3` 命令面 MUST 复用。

- **ADR 0002 影响**：切片序与 `EntityId` 序稳定、无哈希新段；已在岗不重派避免每帧反复下令造成的帧内不稳定。跨平台确定性影响：稳定遍历序消除平台间容器迭代差。
- **备选**：① 每帧按当前资源重排切片 → 否，不稳定序；② 把维修放到采集切分之后 → 否，工人会被走回矿点再拉走，与上游次序和稳定序要求不符；③ 直接写工人权威状态 → 否，绕过既有命令门。
- **架构原则**：正确性 / 确定性优先、SRP（经济层单一职责）、CARP（组合既有命令门与查表）。

### D3 INSANE 收益只在 DEPOSIT 入账乘一次并穿维护费 / 税收，倍率 `[待核]`

`openwar3/src/sim/world.ts:29876-29899` 的 `harvestBonus` 注释与 `const gold = this.afterTax(u.owner, "gold", Math.floor(w.carryGold * factor * this.upkeepShare(u.owner)))` 明确倍率只在 DEPOSIT 端乘一次且仍穿 `upkeepShare` / `afterTax`；`openwar3/src/ai/ids.ts:402` 的 `INSANE_HARVEST_FACTOR=2`、`openwar3/docs/melee-ai.md:246-263` 与 `openwar3/docs/computer-plus.md:160-175` 自述该数值来自社区 / 安装外。故本项目只接「DEPOSIT 一次性入账、仍穿 `R3.2` 维护费 / 税收、不改 pickup 携带量与矿点枯竭时程」的形状，倍率标 `[待核]` 由 ADR 0004 运行时注入。核实状态 `[已核]`（结算形状）与 `[待核]`（倍率真值：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）。业务规则 `R12.7` / `R3.2` / `R9.3`。

- **ADR 0002 影响**：优先复用既有资源结算权威态、不新增权威运行态字段、不进哈希 / 快照新段、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：整数 `SimFixed` Q47.16 数学与既有 `afterTax` 口径不变，注入值经 `defs_hash` / `content_hash` 同源核对。
- **备选**：① 在 pickup 端把携带量翻倍 → 否，会改矿点枯竭时程、与「同一趟挖矿付双倍」不符；② 在资源入账后再补发一次 → 否，乘两次且绕过维护费；③ 把 `2` 冻结进编译期玩法常量 → 否，ADR 0004；④ 用 Computer+ `PlusProfile` 数值 → 否，Computer+ 是原创增强 AI。
- **架构原则**：冻结输入边界、唯一状态所有者、显式失败不静默降级。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：收益乘两次 / 改 pickup 携带量或矿点枯竭 / 决策进 `CommandBatch` / 第二套决策源 / 倍率冻结进常量 / 不可移动实体收到 `Move` 全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定序；`openwar3` 的浮点秒 / 分数错峰一律换算整数帧周期。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；INSANE 收益不另立第二套资源账本。
- 分层依赖：`w3-core` 零依赖，不反向依赖 `w3-content` / `render` / `ui` / `audio` / `net`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/computer-plus.md` / `src/ai/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K1–K12 的已核锚，缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` harvest slices 累积有序与城镇即矿点 | `openwar3/docs/melee-ai.md:100-179` | 「切片相加、顺序即优先级、已在对的岗位先计入」；城镇按索引、DEPOT 判定形状 | 各族金矿「进矿 / 驻守 / 缠绕」差异真值 `[待核]` 读本机导出表；不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文，不复制文档 / 源文件（MIT 只读、ADR 0001） |
| K2 `[已核]` 采集 plan 按声明次序、是 TARGET 而非 order | `openwar3/src/ai/aiPlayer.ts:1873-1889` | `harvestGold` / `harvestWood` 累积 push、`applyHarvest` 按序取最近可胜任的未分配工人、已在岗不重派 | 不照搬 TypeScript 类结构；`issueGoldWork` 的种族命令形状只借语义、经本项目既有命令门落地 |
| K3 `[已核]` `SetPeonsRepair` 全难度无条件且先于采集切分 | `openwar3/src/ai/aiPlayer.ts:2250`、`openwar3/src/ai/index.ts:335-370`、`openwar3/docs/melee-ai.md:100-179` | 维修 crew 先占名额、余下工人再按切片分配；三档无条件执行 | 不新增难度滑块或第二套资源账本；维修阈值 / 人数 `[待核]` 按 ADR 0004，`R9.3` 交互走既有命令面与资源结算 |
| K4 `[已核]` INSANE 收益只在 DEPOSIT 乘一次且穿维护费 / 税收 | `openwar3/src/sim/world.ts:29876-29899`、`openwar3/docs/melee-ai.md:246-263`、`openwar3/docs/computer-plus.md:160-175` | `harvestBonus` 作用于 DEPOSIT、`afterTax` / `upkeepShare` 仍生效；矿点按所有人的时程枯竭 | 不改 pickup 携带量 / 矿点权威状态、不乘两次；`INSANE_HARVEST_FACTOR=2` 是社区经验值 `[待核]`，按 ADR 0004 运行时注入、不冻结编译期常量（`openwar3/src/ai/ids.ts:387-402`） |
| K5 `[已核]` 决策分 pass 与稳定顺序 | `openwar3/src/ai/index.ts:25-56,167-173,335-370`、`openwar3/src/ai/casting.ts:45` | 建造 / 进攻 / 施法独立时钟与本批经济决策的稳定次序 | 浮点秒周期与分数错峰换算整数帧；不改 `step()` 帧阶段、不新增旁路 |
| K6 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；不引入私有 Park–Miller 随机流（`openwar3/src/ai/aiPlayer.ts:331-352`），优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-economy-decisions`、`python tools/scripts/verify_all.py --fingerprint ai-economy-decisions` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
