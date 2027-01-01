# 决策纪要 — ability-spell-handler-summons

## 拍板决策

- **P1 用户 2027-01-01 明确拍板「不断按照总 change 新建子 change 完整实现技能的子功能模块」**（锚：本会话用户消息；`CODEBUDDY.md §8 / §9`；伞 change 总纲 §2.2）：本 change 为总纲下第二个子 change，承接召唤 / 变形类 `summonSpell` / `summonMany` 形状。**被否备选**：① 继续把总 change 当实施型 change → 否，用户已纠正；② 塞进既有大文件 → 否，代码预算与单一职责；③ 复制上游 helper → 否，ADR 0001 不复制 TypeScript 源文件；④ AI 代签人工验收 → 否，`CODEBUDDY.md §10`。
- **P2 方案与落点**：只写本 change 四件套 + `decision-memo.md` 与 `crates/w3-core/src/ability_summon_rules.rs` / `ability_summon_rules_tests.rs` / `lib.rs`；spec delta 挂 `ability-system`、只 `## ADDED Requirements`；不新增权威运行态字段、不 bump 三版本号。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮指令为明确拍板记载 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §8 / §9` |
| C2 | 本 change 是总纲 §2.2 子 change，完成后只勾总纲对应项、不冒充总 change 完成 | `openspec/changes/ability-full-completion-milestone/tasks.md` §2.2 |
| C3 | `openwar3` 固定提交 `f66d2830` 的 `summonSpell` / `summonMany` 与调用点为逐锚核实 | `git show f66d2830:src/sim/spells.ts`（`:1231` / `:5202` / `:2319-2321` / `:4095-4138` / `:4446-4471`） |
| C4 | 三版本号仍 29，零新增权威状态字段、不进哈希 / 快照 | `crates/w3-core/src/snapshot.rs:288`；`CODEBUDDY.md §5` |
| C5 | 反向验证（改坏验红）形态① | `CODEBUDDY.md §5` |
| C6 | 三类同步结论由 `rule_doc_sync_check()` / `analysis_doc_sync_check()` 与三个知识库门禁做结构校验 | `tools/scripts/verify_all.py:260`；`tools/scripts/verify_all.py:301` |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」 | `CODEBUDDY.md §3 / §10` |

## 待确认项

- **【待确认】数值真值 `[待核]`**：B 类倍率、`ACbc` 独立 code 真值由 `content-owner` + 人工核对后运行时注入（ADR 0004），AI 不代签。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM。
- **【待确认】后续子 change**：总纲 §2.3–2.10 八个子模块尚未实施，总 change 不归档。

## 规格门

- status: approved
- fingerprint: 03b31b76cfd76ef4c0638d4c4ac55fb7845575c2162ec71d2876a7f082bc28bf
- approved_by: 用户（2027-01-01 本会话明确拍板按总纲不断新建子 change，以本轮指令为明确拍板记载；子 change 按 `CODEBUDDY.md §9` 显式声明省略多轮 critic 规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载；成文期结构校验与 `verify_all.py` 的 Python 部分通过，cargo 全量 / 真窗口 / CI 双平台一律待 VM / 人工，不代签。

## 规则文档同步

- 本批为玩法 change，按 §14 第 5 条同步附录 R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、S1–S6 / N1–N6 范围、§13.7 现状、参考项目数量（仍五个）。**已同步**：附录 R6 行末列追加同日召唤族承接结论、§15 追加同日行；附录三态判定仍「部分落地」不升级。

## 移植文档同步

- 触及 `docs/porting/**`：由 `port-doc-syncer` 按 token `openwar3` 在 `docs/porting/00-索引.md` 追加「召唤族形状承接（子 change 2.2）」登记（就地追加、编号不重排、历期段零删改）。**已同步**：`check_porting_docs.py` 退出码 0、`cases=29 failed=0`、`violations=0`。

## 源码分析同步

- 触及 `docs/analysis/**`：按 `F:` 映射命中 `crates/w3-core/` → `sim-owner` / `core/`，由 `analysis-doc-syncer` 在 `docs/analysis/core/06-技能分域与光环.md` 就地刷新结论与 `crates/...:行号` 锚。**已同步**：`check_analysis_docs.py` 退出码 0、`cases=19 failed=0`、`violations=0`。

## 验证记录

- **Debian13 VM**：`cargo test -p w3-core --lib ability_summon_rules` → 3 passed / 0 failed；`determinism` → 35 passed；`cargo fmt --all -- --check` → OK；VM 侧 `lib.rs` 仅追加模块声明用于验证、不回传覆盖宿主机版本。
- **宿主机**：编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分全过；完整入口在 `cargo fmt` 因宿主机无 cargo 中断。
- **OpenSpec**：`openspec validate ability-spell-handler-summons` → valid；`openspec validate --all` → 0 failed；指纹与「## 规格门」一致；总纲 `tasks.md` §2.2 已勾选。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对一律「待人工 / 待 VM」，AI 不代签。
