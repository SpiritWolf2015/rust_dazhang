## 决策

### D1 承接驱散族集合与 survivesDispel 判据为编译期静态表 + 纯函数

按 `openwar3` `src/sim/spells.ts:1303` / `:1352-1356` 登记 `DISPEL_CODES` / `DISPEL_CALL_SITES` / `DispelSurvivor` / `survives_dispel()`。业务规则 `R6`，核实状态 `[已核]`（`git show f66d2830:src/sim/spells.ts` 实测）。

- **ADR 0002 影响**：只读常量与纯函数，不新增权威状态字段、不引入 `f64` / 独立随机源 / 墙钟；三版本号与 golden hash 不变。
- **备选**：① 放进既有 `ability_spellapi_rules.rs` → 否，单文件代码预算与单一职责；② 运行时读取 buff 状态做判定 → 否，本批只承接静态语义形状，不新增权威运行态；③ 复制上游 `survivesDispel` 代码 → 否，ADR 0001 不复制 TypeScript 源文件。
- **架构原则**：单一职责、显式失败不静默降级、只读参考不复制代码。

### D2 反向验证采用形态①反例元断言

缺表 / 重复 / 例外混淆三类局部反例让旧实现必失败、修复态必通过。业务规则 `R12.2` / `R12.4`，核实状态 `[已核]`；`CODEBUDDY.md §5`。

- **ADR 0002 影响**：反例只在测试态构造，不进权威状态 / 哈希 / 快照。
- **备选**：① 只跑全绿 → 否，「仅全绿不构成验证」；② 改坏被测源码 → 否，代价高于反例元断言。

### D3 三类文档同步与人工边界

按 `WC3-MELEE-RULES.md` §14 第 5 条、`openspec/config.yaml` 的 `rules.tasks` 与 `CODEBUDDY.md §9` 给出三类结论并同步索引。业务规则 `R6`，核实状态 `[取舍]`。

- **ADR 0002 影响**：文档与门禁不进权威状态 / 哈希 / 快照。
- **备选**：① 只在 decision-memo 写「无需同步」→ 否，本批确实改动三类文档面；② 把真窗口清单标通过 → 否，`CODEBUDDY.md §10` 人工独占。

## 架构设计原则对照

- 正确性 / 确定性优先：只读回归不触碰 ADR 0002 契约；唯一状态所有者仍为 `w3-core`。
- 分层依赖：`w3-core` 零依赖；新模块只依赖 `ability_semantics::code_id` 与 `gameplay::DefId`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑；`W3AndroidEngine`（AGPLv3）只作 JASS2 / FDF 补充参考。

## 参考项目对照

本批命中 `docs/references/UPSTREAM.md` 矩阵 T4，按「参考优先级」以 `openwar3` 为**唯一玩法 / 技能语义主参考**；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 驱散族五个基 code | `openwar3/src/sim/spells.ts:1303`（`DISPEL_CODES`，`git show f66d2830:<path>` 实测） | 族集合与按 code 字面量稳定序的形状 | 不复制 TypeScript 源文件；四字符 rawcode 属 ADR 0001 允许的引擎自研逻辑常量 |
| K2 `[已核]` 四类存活与例外 | `openwar3/src/sim/spells.ts:1352-1356`（`survivesDispel`）、`:1306`（`worthDispelling`） | `undispellable` / AURA / 冰霜减速 / STUN 存活、`untilHealed` Sanctuary 例外 | 不借鉴上游 buff 运行时状态承载、不新增权威运行态字段 |
| K3 `[已核]` 8 处调用点 | `openwar3/src/sim/spells.ts`（`api.dispel`）；`docs/porting/openwar3/details/01-技能语义注册表与分派.md` 历期段 | 调用点与驱散族的包含关系 | 不造第二套分派口径，复用 `code_id` 与 `SpellApiAction::Dispel` |
| K4 `[取舍]` 补充参考 | `W3AndroidEngine`（AGPLv3，`UPSTREAM.md:14`） | JASS2 / FDF 格式语义仅作旁证 | 优先级低于 `openwar3`、不得复制 Java 代码 |

文档状态标记按 `CODEBUDDY.md §3`：`[待核]` 只留数值真值与真窗口人工验收 / CI 双平台两类；「## 参考项目对照」MUST 复用既有已核锚，不臆造、不堆免责套话。

## Open Questions

- B 类倍率真值、`ACbc` 独立 code 真值仍 `[待核]`：由 `content-owner` + 人工核对后运行时注入、不冻结进编译期常量（ADR 0004），AI 不代签。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对归人工 / VM。
