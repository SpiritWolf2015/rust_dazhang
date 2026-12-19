# Tasks

## 1. 四族完整化与 U3 判据

- [x] 1.1 按运行时本机合法导出定义承接四族工人 / 建筑树 / 科技 / 英雄 / 特色单位的分类与解锁链，经既有 `FrozenDefinitions` 分层查表进入权威结算；条目真值不冻结进权威定义、不入库（ADR 0001 / ADR 0004）。验证：四族分类 / 解锁链 CPU 回归、双实例逐帧哈希一致。
- [x] 1.2 把暗夜夜间隐身与昼夜相位接到既有权威昼夜时钟与隐身目标判定集合，默认中性不改变逐字节行为，按整数帧与稳定 `EntityId` 顺序结算（R10.2 / R10.4 / S3）。验证：昼夜 / 夜间隐身回归 + 反向验证（改坏验红）通过。
- [x] 1.3 补每族 2 种开局 + 2 种主力组合的 U3 判据 CPU 回归与反向验证：刻意把分类查表改成不稳定顺序 / 让夜间隐身漏接稳定序，断言对应回归必失败、恢复后必通过，并加测试内反例元断言防恒真。验证：保留 A-B 对照命令输出，`cargo test -p w3-core` 全绿。

## 2. 迷雾权威态与 ADR 0002 全套

- [x] 2.1 在 `w3-core` 新增迷雾 / 视野按玩家视角分槽的顶层权威状态，槽位顺序稳定、每帧固定工作量与稳定 `EntityId` 序结算揭示 / 降级 / 已探索层单调累积；既有 `fog-of-war` 历史口径由 `## MODIFIED Requirements` 合并收口。验证：多视角双实例逐帧哈希一致、`cargo test -p w3-core --test determinism` 全绿。
- [x] 2.2 把新增权威字段同步进 `compute_state_hash()`、`capture_snapshot()` / `restore_snapshot()`、`first_difference()` 四处，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`、旧版本在解码 payload 前明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用旧值）；全仓版本断言同步。验证：快照往返与旧版本拒绝回归通过、golden hash 复核记录写入 `docs/decisions/0002-determinism.md`。
- [x] 2.3 表现层只读消费权威派生、MUST NOT 另立第二套网格或反写权威状态；补该组 CPU 回归 + 反向验证（让分槽字段漏进哈希 / 快照、把揭示顺序改成不稳定顺序），断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加元断言防恒真。验证：A-B 对照输出 + `crates/w3-render/tests/isolation.rs` 隔离回归全绿、`cargo test --workspace --no-fail-fast` 全绿、`cargo fmt --all -- --check` 通过。
- [x] 2.4 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并补迷雾权威态逐帧哈希 / 快照双实例回归与旧版本拒绝回归；记录 golden hash 两次实跑输出与 A-B 对照输出到 `decision-memo.md`。验证：确定性硬门禁全绿、复核记录与实跑值一致。

## 3. 规格与活文档同步

- [x] 3.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R2 / R4 / R10 对应行末列实现状态与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量。验证：`decision-memo.md` 的「## 规则文档同步」小节给出结论、`openspec validate --specs` 通过。
- [x] 3.2 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无导出数据入库、编码基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。验证：门禁输出与人工清单登记在 `decision-memo.md`。

## Workflow follow-up

- 归档时把三份 delta spec 的 ADDED / MODIFIED 合并进主 specs，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
