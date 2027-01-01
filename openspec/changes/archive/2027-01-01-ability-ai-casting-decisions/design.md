## 决策

### D1 承接AI 施法决策相位、可用性门与友敌池分区为编译期静态表 + 纯函数

按 `openwar3/src/ai/casting.ts:605,613,618`（`tryCast` / 决策分层 / 独立 pass 时钟）、`:681,691,715-731`（`pickTarget` 友敌池 / `score`）、`src/ai/plus/casting.ts:46-70,1228`（ROLE 优先级） 登记 `AI_CAST_PHASES` / `AiCastPhase` / `cast_phase()`。业务规则 `R6`，核实状态 `[取舍]`（形状分类为本项目回归夹具口径，锚由 `git show f66d2830:<path>` 实测）。

- **ADR 0002 影响**：只读常量与纯函数，不新增权威状态字段、不引入 `f64` / 独立随机源；三版本号与 golden hash 不变。
- **备选**：① 塞进既有大文件 → 否，单文件代码预算与单一职责；② 复制上游实现 → 否，ADR 0001 不复制 TypeScript 源文件；③ 以真窗口观察代替 CPU 回归 → 否，人工验收属人工独占。
- **架构原则**：单一职责、显式失败不静默降级、只读参考不复制代码。

### D2 反向验证形态①与三类文档同步

缺表 / 重复反例让旧实现必失败；三类结论按 `CODEBUDDY.md §9` 同步。业务规则 `R12.2` / `R12.4`，核实状态 `[取舍]`。

- **ADR 0002 影响**：反例与文档不进权威状态 / 哈希 / 快照。
- **备选**：① 只跑全绿 → 否，「仅全绿不构成验证」；② 把真窗口清单标通过 → 否，`CODEBUDDY.md §10` 人工独占。

## 架构设计原则对照

- 正确性 / 确定性优先：只读回归不触碰 ADR 0002 契约；唯一状态所有者仍为 `w3-core`。
- 分层依赖：新模块只依赖 `ability_semantics::code_id` 与 `gameplay::DefId`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑；`W3AndroidEngine`（AGPLv3）只作补充参考。

## 参考项目对照

本批命中 `docs/references/UPSTREAM.md` 矩阵 T4，按「参考优先级」以 `openwar3` 为唯一玩法 / 技能语义主参考。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 子模块形状 | `openwar3/src/ai/casting.ts:605,613,618`（`tryCast` / 决策分层 / 独立 pass 时钟）、`:681,691,715-731`（`pickTarget` 友敌池 / `score`）、`src/ai/plus/casting.ts:46-70,1228`（ROLE 优先级）（`git show f66d2830:<path>` 实测） | AI 施法决策相位、可用性门与友敌池分区的形状分区 | 不复制 TypeScript 源文件；code 键为本项回归夹具代表键、`[取舍]` 非上游语义真值对应 |
| K2 `[取舍]` 补充参考 | `W3AndroidEngine`（AGPLv3，`UPSTREAM.md:14`） | JASS2 / FDF 格式语义旁证 | 优先级低于 `openwar3`、不得复制 Java 代码 |
| K3 `[已核]` 确定性契约 | [ADR 0002](../decisions/0002-determinism.md) / `CODEBUDDY.md §5` | 30 Hz 整数帧、稳定排序、状态哈希、四处同步 | 不据上游自述声称跨平台确定性已达成 |

文档状态标记按 `CODEBUDDY.md §3`：「## 参考项目对照」MUST 复用既有已核锚，不臆造、不堆免责套话。

## Open Questions

- B 类倍率真值、`ACbc` 独立 code 真值仍 `[待核]`；真窗口 `8.x` 人工清单、CI 双平台、双平台 golden hash 比对归人工 / VM。
