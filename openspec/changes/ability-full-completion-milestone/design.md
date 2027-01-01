## 决策

### D1 本 change 定位为伞 change（总纲），不自行实现功能

用户 2027-01-01 明确纠正：本 change 是「剩下给新建子 change 来按照 `openwar3` 完整技能功能的总 change」。故总纲只定义剩余工作分解、子 change 序列、验收与归档条件；具体实现由子 change 承担。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`，核实状态 `[取舍]`（本项目流程决策）。

- **ADR 0002 影响**：总纲不写 Rust、不新增权威状态字段、不进哈希 / 快照；跨平台确定性不受影响。
- **备选**：① 继续把总 change 当实施型 change 写单条回归 → 否，用户本轮明确纠正「写的什么狗屁」；② 把全部技能功能塞进一个 change → 否，单文件代码预算 / 规格锁定 / 逐批验收都不允许；③ 以里程碑文档 §4 直接当总纲、不建 change → 否，`CODEBUDDY.md §8` 要求新基础能力走 OpenSpec 四件套。
- **架构原则**：单一职责（总纲只编排）、CAR P（组合优于继承）、显式失败不静默降级。

### D2 子 change 按 openwar3 子系统与 1.0 技能要求正交划分

十类子模块各自对应 `openwar3` 的一组可核验锚与本项目一个 Rust 落点，避免跨主题堆放。业务规则 `R6`，核实状态 `[已核]`（锚见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md` 与 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 十维对照）。

- **ADR 0002 影响**：每个子 change 若新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号；总纲不预判具体批次是否 bump。
- **备选**：① 按时间顺序随意拆 change → 否，C1–C36 先例已证明会重复收敛；② 按 crate 拆 → 否，技能功能主要集中 `w3-core`，无法正交。
- **架构原则**：高内聚 / 低耦合、按稳定语义边界划分。

### D3 归档条件与人工边界

全部子 change 归档、验收线达标、人工清单由人工 / VM 给结论后才归档总 change。业务规则 `R6`，核实状态 `[取舍]`；`CODEBUDDY.md §9 / §10`。

- **ADR 0002 影响**：归档只合并 delta specs 到主 specs，不改权威状态 / 哈希 / 快照。
- **备选**：① 提前归档总 change → 否，与「最终这个总 change 全做完归档」不符；② AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **架构原则**：文档与代码同步是硬条款；能自查先自查。

## 架构设计原则对照

- 正确性 / 确定性优先：总纲不触碰 ADR 0002 契约，子 change 各自守四处同步。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者。
- 分层依赖：`w3-core` 零依赖；子 change 不改上层依赖方向。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、不复制 TypeScript 源文件；`W3AndroidEngine`（AGPLv3）只作 JASS2 / FDF 补充参考。

## 参考项目对照

本总纲命中 `docs/references/UPSTREAM.md` 矩阵 T4，按「参考优先级」以 `openwar3` 为**唯一玩法 / 技能语义主参考**；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 逐 code 分派与语义表 | `openwar3/src/sim/spells.ts:1696`（`SPELL_HANDLERS`，固定提交 `f66d2830`） | 十类子模块的功能边界与语义形状 | 不复制 TypeScript 源文件、不引入依赖 / 子模块；四字符 rawcode 属 ADR 0001 允许的引擎自研逻辑常量 |
| K2 `[已核]` 数据 / 条件 / AI | `openwar3/src/data/objectData.ts:825,1005` / `abilities.ts:1031` / `ai/casting.ts:605` / `sim/world.ts:23104-23133` | `useSpecific`、九槽装载、决策分层、波次调度 | 不借鉴 `Math.pow` / `f64` / 独立随机流 / `tick(dt)` 浮点秒制，数值真值运行时读本机导出表（ADR 0004） |
| K3 `[取舍]` 补充参考 | `W3AndroidEngine`（AGPLv3，`UPSTREAM.md:14`） | JASS2 / FDF 格式语义仅作旁证 | 优先级低于 `openwar3`、不得复制 Java 代码；冲突时 MUST 取 `openwar3` |
| K4 `[已核]` 确定性契约 | [ADR 0002](../decisions/0002-determinism.md) / `CODEBUDDY.md §5` | 30 Hz 整数帧、稳定排序、状态哈希、四处同步 | 不据上游自述声称跨平台确定性已达成 |

文档状态标记按 `CODEBUDDY.md §3`：`[待核]` 只留数值真值与真窗口人工验收 / CI 双平台两类；「## 参考项目对照」MUST 复用既有已核锚，不臆造、不堆免责套话。

## Open Questions

- B 类倍率真值、`ACbc` 独立 code 真值仍 `[待核]`：由 `content-owner` + 人工以本机合法导出表 / 原版客户端核对后运行时注入、不冻结进编译期常量（ADR 0004），AI 不代签。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对归人工 / VM；`WC3-MELEE-RULES.md` 附录 R6 覆盖判定升级属人工拍板。
