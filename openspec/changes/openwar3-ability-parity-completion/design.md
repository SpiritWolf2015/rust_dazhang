## 决策

### D1 以 199 个 SPELL_HANDLERS 键为只读对照基准

把 `openwar3` 固定提交 `f66d2830` 的 `SPELL_HANDLERS` 键按字母序稳定排列成编译期常量，回归断言本项目静态表全量承接。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`，核实状态 `[已核]`（`git show f66d2830:src/sim/spells.ts` 与 `crates/w3-core/src/` 的 `code_id` 集合差集为 0）。

- **ADR 0002 影响**：常量与回归只读、不新增权威状态字段 / 不引入 `f64` / 独立随机源 / 墙钟；三版本号与 golden hash 不变。
- **备选**：① 运行时读取本机 openwar3 仓库做对照 → 否，CI / VM 无该只读仓库、会引入对本机路径的依赖；② 复制上游 handler 实现 → 否，ADR 0001 不复制 TypeScript 源文件；③ 只写文档结论不做回归 → 否，`CODEBUDDY.md §5` 反向验证要求可机械复核证据。
- **架构原则**：单一职责（回归只验证）、依赖倒置（只依赖 `w3-core` 公共 API）、只读参考不复制代码。

### D2 反向验证采用形态①反例元断言

缺表 / 伪造键 / 重复键三类局部反例让旧实现必失败、修复态必通过。业务规则 `R12.2` / `R12.4`，核实状态 `[已核]`；`CODEBUDDY.md §5`。

- **ADR 0002 影响**：反例只在测试态构造，不进权威状态 / 哈希 / 快照。
- **备选**：① 只跑全绿 → 否，「仅全绿不构成验证」；② 改坏被测源码 → 否，代价高于反例元断言。
- **架构原则**：显式失败不静默降级。

### D3 三类文档同步与人工边界

按 `WC3-MELEE-RULES.md` §14 第 5 条、`openspec/config.yaml` 的 `rules.tasks` 与 `CODEBUDDY.md §9` 给出三类结论并同步索引。业务规则 `R6`，核实状态 `[取舍]`。

- **ADR 0002 影响**：文档与门禁不进权威状态 / 哈希 / 快照。
- **备选**：① 只在 decision-memo 写「无需同步」→ 否，本批确实改动三类文档面；② 把真窗口清单标通过 → 否，`CODEBUDDY.md §10` 人工独占。
- **架构原则**：文档与代码同步是硬条款。

## 架构设计原则对照

- 正确性 / 确定性优先：只读回归不触碰 ADR 0002 契约。
- 唯一状态所有者：`w3-core` 仍为权威状态持有者，回归不新增字段。
- 分层依赖：`w3-core` 零依赖；测试层不反向影响 `src/`。
- 只读参考不复制代码：`openwar3`（MIT）只借逐 code 语义键与设计，不复制 TypeScript 源文件；`W3AndroidEngine`（AGPLv3）只作 JASS2 / FDF 补充参考。

## 参考项目对照

本批命中 `docs/references/UPSTREAM.md` 矩阵 T4，按「参考优先级」以 `openwar3` 为**唯一玩法 / 技能语义主参考**；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 199 个逐 code 分派键 | `openwar3/src/sim/spells.ts:1696`（`git show f66d2830:<path>` 实测） | `SPELL_HANDLERS` 键表作全量承接对照基准 | 不复制 TypeScript 源文件、不引入依赖 / 子模块；四字符 rawcode 属 ADR 0001 允许的引擎自研逻辑常量 |
| K2 `[已核]` 槽位真值与分派结构 | `openwar3/src/data/objectData.ts:825,1005` / `src/data/abilities.ts:1031` | `useSpecific` 四列路由、九槽装载顺序 | 不借鉴 `Math.pow` / `f64` / 独立随机流，数值真值运行时读本机导出表（ADR 0004） |
| K3 `[取舍]` 补充参考 | `W3AndroidEngine`（AGPLv3，`UPSTREAM.md:14`） | JASS2 / FDF 格式语义仅作旁证 | 优先级低于 `openwar3`、不得复制 Java 代码；冲突时 MUST 取 `openwar3` |
| K4 `[已核]` 确定性契约 | [ADR 0002](../decisions/0002-determinism.md) / `CODEBUDDY.md §5` | 30 Hz 整数帧、稳定排序、状态哈希、四处同步 | 不据上游自述声称跨平台确定性已达成 |

文档状态标记按 `CODEBUDDY.md §3`：`[待核]` 只留数值真值与真窗口人工验收 / CI 双平台两类，写清「谁、用什么、怎么消」；「## 参考项目对照」MUST 复用既有已核锚，不臆造、不堆免责套话。

## Open Questions

- B 类倍率真值、`ACbc` 独立 code 真值仍 `[待核]`：由 `content-owner` + 人工以本机合法导出表 / 原版客户端核对后运行时注入、不冻结进编译期常量（ADR 0004），AI 不代签。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对归人工 / VM。
