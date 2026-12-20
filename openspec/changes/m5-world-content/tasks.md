# Tasks

## 1. 世界内容真值与中立建筑余项承接

- [x] 1.1 把 R7.3 地精商店固定清单 / 逐步解锁、R7.4 回购价 / 交互距离、R8.2 野怪等级 / `ChooseRandomItemEx` 掉落梯度经运行时玩家本机合法导出数据与既有 `DefinitionTables` 分层查表接到拾取 / 购买 / 售卖 / 清野 / 掉落结算链；MUST NOT 重建 M1 已删的 4 张自定义结构表 / 冻结真值进权威定义 / 入库，缺源表时中性回落且既有行为逐字节不变（R7.3 / R7.4 / R8.2 / ADR 0001 / ADR 0004 / §14）。验证：注入真值与中性回落双路径 CPU 回归、`git ls-files` 资产扫描零命中、`cargo test -p w3-core` 全绿。
- [x] 1.2 把 R9 表 8 类中立建筑余项接到既有 `NeutralBuildingState` 与 `NeutralBuildingKind` 定义层查表，复用 `activationRadius` / `interactionType` 数据驱动口径与既有命令面；中立建筑 MUST NOT 响应 `Move`、交互走既有资源结算、不新增旁路写入；招募 / 恢复 / 兑换 / 传送结果与交互计数按稳定 `EntityId` 序登记（R1 / R1.4 / R9.1 / R9.3 / R13.6 / ADR 0002 §5-8 / OCP / DIP）。验证：8 类交互闭环与拒单回归、双实例逐帧哈希 / 快照一致、无名字白名单特判静态断言。
- [x] 1.3 掉落抽取 / 市场随机刷新 / 商店时间解锁复用既有 match-owned 整数 LCG + `seed` 随快照 + `rng_state` / `rng_draws` / `next_rng_seq` 消费序列，与掉落等级梯度查表组合；死亡 / 刷新事件幂等、不新增第二套随机流 / 墙钟 / `f64` / `HashMap` 迭代顺序；道具效果继续走 `EffectDef` 组合、不引入 JASS VM / 触发器（R7.3 / R7.6 / R8.6 / R12.4 / ADR 0002 §4 / ADR 0003）。验证：同 seed 可复现与快照恢复后从 N+1 继续回归、R7.6 边界静态断言。

## 2. 世界内容闭环 CPU 判据与反向验证

- [x] 2.1 补拾取 / 购买 / 售卖 / 清野 / 中立交互四条闭环 CPU 判据：同一命令帧流两实例交错推进，断言权威结果按稳定 `EntityId` 序确定性产出、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，表现层只经 owned 只读投影消费、MUST NOT 反写（R7.2 / R7.3 / R8.3 / R9.3 / R12.4 / ADR 0002）。验证：`cargo test -p w3-core` 世界内容闭环回归全绿、`crates/w3-render/tests/isolation.rs` 隔离回归全绿。
- [x] 2.2 补反向验证（改坏验红）：刻意把抽取 / 刷新消费顺序改成不稳定顺序、让随机流或中立交互字段漏接哈希 / 快照、让死亡 / 刷新事件重复投递、把类别查表改成名字白名单，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加测试内反例元断言防恒真（形态①）；保留 A-B 对照命令输出（形态②，登记在 `decision-memo.md`）。验证：`cargo test -p w3-core` 全绿、A-B 输出与逐字节恢复记录登记。
- [x] 2.3 补已核 / 待核分界与零资产回归：本机已核真值带 `路径:行号` 锚、本机无编码数据的数值保持 `[待核]` 不冻结、等待拍板项不静默纳入；仓库零 MPQ 派生表 / 四字符 rawcode / 原版字段名 / 具体数值，12 张必需表契约不变（R8.2 / R8.5 / §14 第 2 条 / ADR 0001 / 0004）。验证：静态断言与 `git ls-files` 资产扫描、`openspec validate --all` 通过。

## 3. ADR 0002 全套与确定性验收（实施期确需新增权威字段时）

- [x] 3.1 若新增权威状态字段，同步进 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本在解码 payload 前明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用 v24 值）、全仓版本断言与包版本字节断言同步；不改 `w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView`（ADR 0002 §2-3、§6-8 / ADR 0005 §3 / M4 v24 先例）。验证：快照往返与旧版本拒绝回归通过、复核记录写入 `docs/decisions/0002-determinism.md` 与 `crates/w3-core/examples/golden_hash.rs`。
- [x] 3.2 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并补世界内容权威态逐帧哈希 / 快照双实例回归与旧版本拒绝回归；记录 golden hash 两次实跑输出与 A-B 对照输出到 `decision-memo.md`。验证：确定性硬门禁全绿、复核记录与实跑值一致。
- [x] 3.3 表现层只读消费权威派生、MUST NOT 反写权威状态；补该组 CPU 回归与形态① / ②反向验证（让字段漏进哈希 / 快照、把揭示 / 抽取顺序改成不稳定顺序），断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加元断言防恒真。验证：`cargo test --workspace --no-fail-fast` 全绿、`cargo fmt --all -- --check` 通过。

## 4. 规格与活文档同步

- [x] 4.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R7 / R8 / R9 对应行末列实现状态（尤其 `:409` R9 行仍为「部分落地」）与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量。验证：`decision-memo.md` 的「## 规则文档同步」小节给出结论、`openspec validate --specs` 通过。
- [x] 4.2 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无导出数据入库、编码 / 源码约定 / 代码规模基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。验证：门禁输出与人工清单登记在 `decision-memo.md`。

## Workflow follow-up

- 归档时把三份 delta spec 的 ADDED / MODIFIED 合并进主 specs（含 `item-shop-town-portal` / `creep-camps` 的 MODIFIED 收口），并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
