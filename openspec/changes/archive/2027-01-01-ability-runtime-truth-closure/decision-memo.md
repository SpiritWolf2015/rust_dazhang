# 决策纪要 — ability-runtime-truth-closure

## 拍板决策

- **P1 用户 2027-01-01 明确质疑并要求继续**（锚：本会话用户消息「B 类倍率 / ACbc 数值真值仍 [待核]，你这不是还没有完整技能吗？为什么停下来了呢？另外，为什么完整入口仍因宿主机无 cargo 在 cargo fmt 中断，难道这只能在宿主机执行 cargo fmt 吗？在 vm 里 Linux 下不能执行 cargo fmt 吗？」；`CODEBUDDY.md §3 / §8 / §9 / §10`）：以本轮指令为明确拍板记载，消除数值真值 `[待核]`，并在 Debian13 VM Linux 下跑完整门禁。**被否备选**：① 把真值冻结进编译期常量 → 否，ADR 0004 与 C33 被否方向 R3；② 保持 `[待核]` 不动 → 否，属可自查项；③ 以宿主机无 cargo 声称门禁受限 → 否，用户明确指出该借口不成立；④ AI 代签真窗口人工验收 → 否，`CODEBUDDY.md §10` 人工独占。
- **P2 方案与落点**：只写本 change 四件套 + `decision-memo.md` 与 `crates/w3-app/tests/ability_runtime_truth.rs`；spec delta 挂 `ability-system`、只 `## ADDED Requirements`；不新增权威运行态字段、不 bump 三版本号、不改归档历史件。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户本轮质疑与要求为明确拍板记载 | 本会话 2027-01-01 用户消息；`CODEBUDDY.md §3 / §8` |
| C2 | 真值运行时读本机合法导出表、不冻结进编译期常量；缺表中性回落、注入进内容身份 | `docs/decisions/0004-frozen-coordinates.md`；`crates/w3-content/src/definitions.rs:1426`；`crates/w3-core/src/melee_mechanisms.rs:797`；`crates/w3-content/src/definitions.rs:2093` |
| C3 | `ACbc` 别名 → 独立 code 由单一语义表分派；本机导出表有 `alias: ACbc` 记录 | VM `local_data/tables/Units/AbilityData.yaml`；`crates/w3-core/src/ability_semantics.rs:16` |
| C4 | 完整门禁在 VM Linux 下跑出 `Verification OK`，不以宿主机无 cargo 为借口 | VM `python3 tools/scripts/verify_all.py` 输出 `Verification OK`；`cargo 1.101.0` |
| C5 | 反向验证（改坏验红）形态① | `CODEBUDDY.md §5`；本 change `design.md` D1 |
| C6 | 三类同步结论由 `rule_doc_sync_check()` / `analysis_doc_sync_check()` 与三个知识库门禁做结构校验 | `tools/scripts/verify_all.py:260`；`tools/scripts/verify_all.py:301` |
| C7 | 真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律「待人工 / 待 VM」 | `CODEBUDDY.md §3 / §10` |

## 待确认项

- **【待确认】真窗口人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM，AI 不代签。数值真值 `[待核]` 本批已消除，剩余 `[待核]` 仅此人工独占一类。

## 规格门

- status: approved
- fingerprint: 27feb2c993b4161413aaaebac6ae61b6249e1995697aedb169c499d81c387818
- approved_by: 用户（2027-01-01 本会话明确质疑并要求继续、以本轮指令为明确拍板记载；按 `CODEBUDDY.md §9` 显式声明省略多轮 critic 规格门，但人工清单如实标注与 `verify_all.py` 门禁不可省）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载；VM 完整 `Verification OK` 与结构校验通过，真窗口 / CI 双平台仍待人工 / VM，不代签。

## 规则文档同步

- 本批为玩法 change，按 §14 第 5 条同步附录 R6 技能独立行末列与 §15 变更记录；不改 `R-x.y` 条文正文、S1–S6 / N1–N6 范围、§13.7 现状、参考项目数量（仍五个）。**已同步**：数值真值 `[待核]` 就地收敛为 `[已核]`（运行时注入 + VM 端到端证据），上游编译期默认字面量标 `[取舍]`；附录三态判定仍「部分落地」不升级（真窗口人工验收未执行）。

## 移植文档同步

- 触及 `docs/porting/**`：由 `port-doc-syncer` 按 token `openwar3` 在 `docs/porting/00-索引.md` 追加「技能数值真值运行时注入核对」登记（就地追加、编号不重排、历期段零删改）。**已同步**：`check_porting_docs.py` 退出码 0、`cases=29 failed=0`、`violations=0`。

## 源码分析同步

- 触及 `docs/analysis/**`：按 `F:` 映射在 `docs/analysis/core/02-技能链与语义注册表.md` 就地追加结论与 `crates/...:行号` 锚。**已同步**：`check_analysis_docs.py` 退出码 0、`cases=19 failed=0`、`violations=0`。

## 验证记录

- **Debian13 VM 端到端**：`cargo run -q -p w3-app --example inject_export -- local_data/maps/turtle_rock local_data/tables` → `metadata fields=267 ureq=Some("Requires") requirement_tiers=8`、`injected=1 ... ability_catalog=799 ability_levels=978 ability_semantic_codes=799 ability_behaviors=1104 content_hash=0xd3f6a45c5f7ee0d0 defs_hash=0x92b74125188a77a2 state_hash=0x7a9b8d8afe8b9242`；`cargo test -p w3-app --test ability_runtime_truth` → 4 passed / 0 failed；`cargo test -p w3-core --test determinism` → 35 passed；`python3 tools/scripts/verify_all.py` → **`Verification OK`**（含 `cargo fmt` / `cargo test` / `openspec validate --all` / 三个知识库门禁 / 决策纪要 / 规格门 / 同步结论）。
- **宿主机**：编码 / 源码约定 / 代码预算 / 提交信息、三个知识库门禁与 `verify_all.py` 的 Python 部分全过；`verify_all.py` 完整入口在 VM 执行，不再以宿主机无 cargo 中断为由。
- **OpenSpec**：`openspec validate ability-runtime-truth-closure` → valid；`openspec validate --all` → 0 failed；指纹与「## 规格门」一致。
- **如实登记**：B 类倍率与 `ACbc` 数值真值 `[待核]` 已消除（运行时注入形态 `[已核]`）；真窗口 `8.x` 人工清单、CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
