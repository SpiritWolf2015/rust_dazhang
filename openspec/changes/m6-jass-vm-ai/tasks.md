# Tasks

## 1. JASS VM / 触发器运行时与真值承接

- [ ] 1.1 把运行时玩家本机合法导出的 JASS 脚本（`common.j` / `Blizzard.j` / 地图 JASS / melee AI 脚本）经既有 `w3-content` / `w3-app` 注入通路与 `FrozenDefinitions` 分层查表接到脚本身份与原生函数登记，经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部；MUST NOT 重建 M1 已删的 4 张自定义结构表 / 冻结脚本清单进权威定义 / 入库，缺源脚本时中性回落且既有行为逐字节不变（R7.6 / R12.7 / ADR 0001 / ADR 0004 / §14）。验证：注入真值与中性回落双路径 CPU 回归、`git ls-files` 资产扫描零命中、`cargo test -p w3-core` 全绿。
- [ ] 1.2 把 JASS 解释执行与触发器事件 / 条件 / 动作、原生函数子集落进既有 30 Hz 帧阶段与 `SimFixed` Q47.16 整数域，按稳定触发序与稳定 `EntityId` 序数据驱动分派，复用既有 `GameplayCommandQueue → step → apply_gameplay` 命令面与 `Settlement` 单一所有者；MUST NOT 按脚本名 / rawcode 白名单特判、MUST NOT 新增绕过 `step()` 的旁路写入；R7.6 道具效果继续走 `EffectDef` 组合（R1.2 / R1.4 / R7.6 / R9.3 / R13.6 / ADR 0002 §2-5）。验证：触发器闭环与拒单回归、双实例逐帧哈希 / 快照一致、无名字白名单特判静态断言。
- [ ] 1.3 解释执行 / 触发器分派复用既有 match-owned 整数 LCG + `seed` 随快照 + `rng_state` / `rng_draws` / `next_rng_seq` 消费序列，与注入脚本登记组合；事件幂等、不新增第二套随机流 / 墙钟 / `f64` / `HashMap` 迭代顺序 / 表现层独立随机源（R8.6 / R12.4 / ADR 0002 §4 / ADR 0003 第七次修订）。验证：同 seed 可复现与快照恢复后从 N+1 继续回归、R7.6 边界与零资产静态断言。

## 2. AI 六类行为闭环 CPU 判据与反向验证

- [ ] 2.1 在既有 `run_ai` / `AiState.pending_tasks` 接缝上以 JASS 脚本决策覆盖 R12.7 六类行为（建造 / 训练 / 进攻 / 战斗 / 清野 / 结算），复用 `SetAi` / `validate_gameplay_command` 同源校验入口与决策日程；六类结果 MUST 真改权威状态、按稳定 `EntityId` 序只结算一次、内部命令不写回队列 / 不注入重放，各端重算且决策 MUST NOT 进联机 `CommandBatch`（S1 / R12.2 / R12.7 / §0.3 T5 / ADR 0005 §4）。验证：六类行为闭环双实例交错逐帧 `compute_state_hash()` / `capture_snapshot()` 一致、`first_difference()` 为 None、`cargo test -p w3-core` 全绿、`crates/w3-render/tests/isolation.rs` 隔离回归全绿。
- [ ] 2.2 补反向验证（改坏验红）：刻意把触发序 / 抽取消费顺序改成不稳定顺序、让随机流或决策态字段漏接哈希 / 快照、让触发事件重复投递、把分派改成名字白名单、把脚本决策注入联机命令帧流，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加测试内反例元断言防恒真（形态①）；保留 A-B 对照命令输出（形态②，登记在 `decision-memo.md`）。验证：`cargo test -p w3-core` 全绿、A-B 输出与逐字节恢复记录登记。
- [ ] 2.3 补已核 / 待核分界与零资产回归：本机已核真值带 `路径:行号` 锚、本机无编码数据的脚本清单 / 原生函数子集条目数保持 `[待核]` 不冻结、等待拍板项（N3 / N4 边界重评）不静默纳入；仓库零脚本 / MPQ 派生表 / 四字符 rawcode / 原版字段名 / 具体数值，12 张必需表契约不变（R8.2 / §14 第 2 条 / ADR 0001 / 0004）。验证：静态断言与 `git ls-files` 资产扫描、`openspec validate --all` 通过。

## 3. ADR 0002 全套与确定性验收（实施期确需新增权威字段时）

- [ ] 3.1 若新增权威状态字段（VM 执行游标 / 触发器登记 / 决策队列等），同步进 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本在解码 payload 前明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用 v24 值）、全仓版本断言与包版本字节断言同步；不改 `w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView`（ADR 0002 §2-3、§6-8 / ADR 0005 §3 / M4 v24 先例）；未新增权威字段时按 M1 第八块先例不 bump 并登记理由。验证：快照往返与旧版本拒绝回归通过、复核记录写入 `docs/decisions/0002-determinism.md` 与 `crates/w3-core/examples/golden_hash.rs`。
- [ ] 3.2 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并补世界内容 / AI 决策权威态逐帧哈希 / 快照双实例回归与旧版本拒绝回归；记录 golden hash 两次实跑输出与 A-B 对照输出到 `decision-memo.md`。验证：确定性硬门禁全绿、复核记录与实跑值一致。
- [ ] 3.3 表现层只读消费权威派生、MUST NOT 反写权威状态；补该组 CPU 回归与形态① / ②反向验证（让字段漏进哈希 / 快照、把揭示 / 抽取顺序改成不稳定顺序），断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加元断言防恒真；真人 VS AI 一局 1v1 Melee 闭环与回放逐帧一致判据（R11.1 / R11.4 / R12.4 / R12.6）。验证：`cargo test --workspace --no-fail-fast` 全绿、`cargo fmt --all -- --check` 通过。

## 4. 规格与活文档同步

- [ ] 4.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R12（当前「部分落地」）/ R7 / R13 对应行末列实现状态与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量（仍五个）。验证：`decision-memo.md` 的「## 规则文档同步」小节给出结论、`openspec validate --specs` 通过。
- [ ] 4.2 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无脚本 / 导出数据入库、编码 / 源码约定 / 代码规模基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。验证：门禁输出与人工清单登记在 `decision-memo.md`。

## Workflow follow-up

- 归档时把四份 delta spec（新增 `jass-vm-triggers` / `ai-jass-decisions` + `ai-player-lockstep` 的 MODIFIED）合并进主 specs（含 MODIFIED 收口），并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
