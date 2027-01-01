## 决策

### D1 收口 change 只做汇总验收编排，不自行实现功能或冒充完成

伞 change `proposal.md:23` 的归档条件与 `tasks.md` §3 已列明十个子 change 归档、主 specs 合并、总纲 tasks 全勾、CPU 回归全绿、三类文档同步结论与人工清单；本子 change 只把这些判据编排为可核对的收口流程与验收线。业务规则 `R12.7` / `R12.2` / `R12.4`，核实状态 `[取舍]`（本项目流程决定；`CODEBUDDY.md §8 / §9 / §10`、伞 change `design.md` D4）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：收口只合并 delta specs 与文档结论，不触碰权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合；不新增权威运行态字段、不 bump 三版本号；未注入态中性回落逐字节不变。跨平台确定性影响：无代码改动即无新增待验证面，双平台 golden hash 比对仍属人工 / VM 结论。
- **备选**：① 用本 change 自身一条回归宣称「AI 功能已完整实现」→ 否，用户此前已明确纠正过伞 change 定位、CPU 回归不冒充规则已完整实现；② 提前归档伞 change → 否，与「一直做完总 change 归档为止」不符；③ AI 代签人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **架构原则**：单一职责（收口只编排）、显式失败不静默降级、诚实边界。

### D2 汇总验收判据按「归档状态 / 主 specs / tasks / 门禁 / 结论」五类可核对

收口 MUST 核对 `openspec list` / `openspec list --specs` 的十个子 change 归档状态与主 specs 合并结果（含主 `openspec/specs/ai-difficulty/spec.md`）、总纲 `tasks.md` §1 / §2 / §3 全勾、三档 AI CPU 回归与 `cargo test -p w3-core --test determinism` / `cargo fmt --all -- --check` / 三个知识库门禁 / `python tools/scripts/verify_all.py` 全绿、决策源唯一与不入联机帧流及形态①反例元断言结论齐全。核实状态 `[取舍]`（本项目验收线；`CODEBUDDY.md §5 / §7`、ADR 0002 复核记录、`openspec/specs/cross-platform-determinism/spec.md`）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`defs_hash` / `content_hash` / golden hash 口径不变；`R10.5` 迷雾权威分槽仍进 FNV-1a 哈希 / `SNAPSHOT_VERSION` 快照 / `first_difference()` / 恢复。跨平台确定性影响：Windows 与 Debian 12 x86_64 / rustc 1.99.1 已过离线 golden hash 逐字节比对，macOS / ARM64 / 其它 rustc 版本仍属待验证项、不声称全平台达成。
- **备选**：① 只核对 tasks 勾选不看归档状态 → 否，勾选可由局部改动伪造；② 只跑全绿不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；③ 把「待人工 / 待 VM」写成已通过 → 否，AI 不代签。
- **架构原则**：正确性 / 确定性优先、显式失败不静默降级。

### D3 三类文档同步收口按 owner 分工与就地更新口径

`docs/references/WC3-MELEE-RULES.md` 是玩法需求源（§14 第 5 条：只追加实现状态、不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量）；`docs/porting/**` 是 L3 推导层（`docs/porting/00-索引.md` 九段结构 / front matter / 编号不重排 / `openwar3` token → 目录映射）；`docs/analysis/**` 是 L3' 推导层（`docs/analysis/00-索引.md` 七段结构 / `F:` owner 映射 / mermaid 围栏）。故收口由 `docs-owner` / `port-doc-syncer` / `analysis-doc-syncer` 按各自边界落盘，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」由主 agent / `docs-owner` 同步。核实状态 `[已核]`（`CODEBUDDY.md §9`、`openspec/config.yaml` context 与 `rules.tasks`；`docs/INDEX.md` 权威等级登记）。业务规则 `R12.7`。

- **ADR 0002 影响**：三类文档为推导层 / 需求源、不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照（ADR 0001 / ADR 0002）；收口不改 `crates/` 权威状态。跨平台确定性影响：无代码改动，三个知识库门禁（`check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py`）复核结构与锚可打开性。
- **备选**：① 由本子 change 越界写 `docs/**` → 否，`spec-steward` 可写范围仅 `openspec/` 与 `docs/decisions/`；② 把推导层结论写成权威事实 → 否，`docs/INDEX.md` 权威等级登记；③ 归档后补同步 → 否，`CODEBUDDY.md §9` 要求 tasks 全勾之后、归档之前完成同步。
- **架构原则**：分层依赖、文档与代码同步是硬条款、SRP（各 owner 边界）。

### D4 人工清单如实标注与形态①收口反例

人工清单 MUST 如实标注「待人工 / 待 VM」：`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记；收口回归 MUST 含形态①反例元断言（未归档判可归档 / 三类结论缺失判收口完成 / 人工清单被 AI 代签 / 决策进帧流 / 第二套决策源 / 注入未进 `defs_hash` / 未注入态被改写全部验红）。核实状态 `[取舍]`（`CODEBUDDY.md §3 / §10` 状态标记纪律、`§5` 反向验证硬门禁）。业务规则 `R12.7` / `R12.2` / `R12.4`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 全绿、golden hash 未注入态不变；回归只作只读验收。跨平台确定性影响：CI 双平台 `verify_all.py` 与双平台 golden hash 逐字节比对属人工 / VM 结论，AI 不代签。
- **备选**：① 用 CPU 回归冒充真窗口人工清单通过 → 否，`WC3-MELEE-RULES.md` §13.7；② 只跑全绿不做反例 → 否，`CODEBUDDY.md §5`；③ 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、诚实边界。

## 架构设计原则对照

- 正确性 / 确定性优先：收口不触碰 ADR 0002 契约，五类判据均指向既有门禁与归档状态。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；收口不新增权威状态 / 随机流。
- 分层依赖：三类文档为推导层 / 需求源、不进状态哈希 / 快照；`docs/porting/**` 与 `docs/analysis/**` 互不替代。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `docs/computer-plus.md` / `src/ai/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；T4 玩法 / 技能语义主参考取 `openwar3`，冲突时按 `UPSTREAM.md`「参考优先级」裁决。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实、不得据其声称 ADR 0002 跨平台确定性已达成。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K1–K12 的已核锚，缺口如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 三档难度与分层语义收口对照 | `openwar3/src/ai/ids.ts:383-385,387-402`、`openwar3/docs/melee-ai.md:221-266` | 三档枚举与「Easy 脚本守卫 / Insane 引擎特权 / Normal 皆无」分账，作收口核对三档闭环的对照 | 倍率 / 波次秒数 `[待核]` 按 ADR 0004，不冻结编译期常量；不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 |
| K2 `[已核]` 经典四族策略主参考锚集（总纲 K12） | `openwar3/src/ai/human.ts:22,40,57,133-134,352-373`、`openwar3/src/ai/orc.ts:19,37,56,161-162,362-382`、`openwar3/src/ai/elf.ts:29,56,72,178-179,367-404`、`openwar3/src/ai/undead.ts:29,54,73,146-147,336-396`、`openwar3/src/ai/index.ts:6-9,67-87`、`openwar3/docs/melee-ai.md:16-25` | 收口时 `docs/porting/openwar3/**` details 条目与 `docs/analysis/core/**` 对照的锚来源 | `src/ai/plus/` 只作对照、不得当经典四族主参考；不复制 TypeScript 代码、不引入依赖 / 子模块（MIT 只读、ADR 0001） |
| K3 `[已核]` 决策分 pass 与脚本接缝 | `openwar3/src/ai/index.ts:25-56,91-122,248-266`、`openwar3/src/ai/casting.ts:45`、`openwar3/src/ai/script.ts:12-30,31-77`、`openwar3/src/ai/scriptAi.ts:862-880,948-990` | 收口核对决策源唯一 / 稳定顺序与脚本接缝覆盖的对照 | 浮点秒 / 分数错峰换算整数帧；不改 `step()` 帧阶段、不引入其解释器 |
| K4 `[已核]` 不作弊与 INSANE 特权分账 | `openwar3/docs/melee-ai.md:509-522`、`openwar3/docs/computer-plus.md:160-175`、`openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:5376-5386,29876-29879` | 收口核对知识门 / DEPOSIT 端入账与不作弊口径结论的对照 | 不借 authority-side 单端决策 + 命令下发；`bypassFog` 只作基于权威迷雾分槽的只读知识门、不改写迷雾权威态（`WC3-MELEE-RULES.md:231` R10.5） |
| K5 `[已核]` 子系统文档化取证方法 | `openwar3/docs/README.md:13-88`、`openwar3/docs/REFERENCES.md:3-5`、`openwar3/docs/melee-ai.md:64-98,189-205` | 收口时 `docs/porting/openwar3/**` 就地刷新 details 条目 / 最近索引 / 对照表的取证方法对照 | 其 README / docs 自述结论一律 `[待核]`、不作本项目已验证事实；推导层不得覆盖权威层 |
| K6 `[取舍]` 决策源落点与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 结论 18 的「不能只放冻结定义」是 `[取舍]` 判断、非承重约束；优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-milestone-closure`、`python tools/scripts/verify_all.py --fingerprint ai-milestone-closure` 回填指纹、`python tools/scripts/check_encoding.py`。
- 收口期：`openspec list` / `openspec list --specs`、`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、`python tools/scripts/check_porting_docs.py`、`python tools/scripts/check_analysis_docs.py`、`python tools/scripts/check_development_docs.py`、`python3 tools/scripts/verify_all.py`；三类文档同步结论逐批齐全、形态①反例回归验红 / 修复态命令输出保留。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；`docs/references/WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级由人工拍板。
