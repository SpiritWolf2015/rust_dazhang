# 决策纪要 — ai-difficulty-injection（总纲 §2.2）

## 拍板决策

- **P1 规格门拍板难度承接形态①「冻结定义只读分派」**（锚：总纲 `design.md` D3 / K11、`tasks.md` 2.2、C8 与「待确认项：难度字段形态」把二选一交由本子 change 规格门；用户 2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」为方向拍板记载）：难度作为开局冻结输入进 `FrozenDefinitions`，非空才追加 `defs_hash` 编码段，各端同源；不新增权威运行态字段、不 bump 三版本号、不改 `w3-net` 协议。**被否备选**：① 新增 `AiState.difficulty` → 否，须 `SNAPSHOT_VERSION` 29→30 全套 + golden hash 重取，且难度本非逐帧可变；② 复用 `pending_tasks` 键段 → 否，挤占既有 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE` 稳定键序；③ 改 `MeleeConfig` 协议字段 → 否，ADR 0005 canonical 与三版本号代价，本批不需要。
- **P2 沿用 `with_jass_scripts` 定义层注入先例**（锚：`crates/w3-core/src/gameplay.rs:470-495,645-675,971-980`）：空段逐字节不变、非空如实改变内容身份，不引入第二套身份链。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 不新增权威运行态字段、不 bump 三版本号、`AiState` 四处同步不变 | `CODEBUDDY.md §5`；ADR 0002；`crates/w3-core/src/gameplay.rs:1800-1832` |
| C2 | 未注入态 `defs_hash` / `content_hash` / golden hash 与 `run_ai` 中性回落逐字节不变 | `crates/w3-core/src/sim_match_world.rs:1539-1588`；本 change `specs/ai-difficulty/spec.md` 中性回落 Scenario |
| C3 | AI 决策不进联机 `CommandBatch`、不新增第二套随机流、无旁路写权威状态 | `WC3-MELEE-RULES.md` §0.3 T5 / `R12.7`；`openspec/specs/ai-player-lockstep/spec.md:7-20` |
| C4 | 参考优先级 `openwar3` 高于 `W3AndroidEngine`，业务规则唯一权威仍是 `WC3-MELEE-RULES.md` | `docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」；本 change `design.md`「## 参考项目对照」 |
| C5 | 回归 MUST 含形态①反例元断言 | `CODEBUDDY.md §5`；本 change spec 形态① Scenario |
| C6 | 内联 `#[cfg(test)] mod tests` 外置统一 `*_tests.rs` 配 `#[path]` | `CODEBUDDY.md §2` 代码规模预算 |

## 待确认项

- **【待确认】数值真值 `[待核]`**：决策周期形状、波次帧、倍率等仍按 ADR 0004 运行时注入，不冻结进编译期玩法常量；由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。
- **【待确认】房间难度选择的协议/UI 接线**：本批不改 `MeleeConfig` / `PROTOCOL_VERSION`，三档由冻结定义注入；房间 UI 选难度若纳入 1.0 需后续按 ADR 0005 单独立项拍板，不静默放宽。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM。

## 规则文档同步

- 本批只加冻结定义注入接缝，不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录覆盖对照：**无需同步**（依据：不改条文、不改参考项目数量、不把注入接缝冒充规则已完整实现）。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。

## 移植文档同步

- 本批**未触及** `docs/porting/**`，按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径登记；`openwar3` AI 考古 / 参考对照结论由 `port-doc-syncer` 在后续子 change 按 token 同步。

## 源码分析同步

- 本批**未触及** `docs/analysis/**`，按豁免口径登记「无需同步 + 依据」；`crates/w3-core/src/gameplay.rs` / `sim_match_world.rs` 的改动待 `source-analysis-researcher` / `analysis-doc-syncer` 在收口批次统一更新 `core/` 分组篇目与锚。

## 规格门

- status: approved
- fingerprint: 7c5161e00af2399e78392b661cd457b2c441aa3cafc63bbfe8bd981c7ce8170c
- approved_by: 用户（2027-01-01 本会话明确指令「还是新建一个总 change，然后多次提交、多个子 change，中途不要停下来一直做完总 change 归档为止」，以本轮指令为明确方向拍板记载；形态①由本子 change 规格门依总纲 D3 授权拍板）
- date: 2027-01-01
- reason: 总纲 D3 / K11 已把形态二选一授权本子 change 规格门拍板；参考对照与考古报告已出带固定提交锚的结论；决策链内容与人工验收仍待后续批次。

## 验证记录

- **Debian13 VM 实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test -p w3-core --lib difficulty_injection -- --nocapture` 4 passed（注入改 hash / 两端同源、中性回落逐字节不变、三档日程稳定序、形态①反例元断言）；`cargo test -p w3-core --lib` 118 passed；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed（golden hash 未变）；`python3 tools/scripts/verify_all.py` → `Verification OK`；`check_code_budget.py` 423 个 Rust 文件无超阈值项。
- **如实登记**：真窗口人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
