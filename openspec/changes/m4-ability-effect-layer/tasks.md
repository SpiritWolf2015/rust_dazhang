# Tasks

## 1. 效果组合与技能升级链承接

- [ ] 1.1 把多 `EffectDef` 组合序列按稳定码序与稳定 `EntityId` 顺序结算到既有 `BehaviorCatalog` 注册表与 `AbilitySystemState` 权威运行态（buff / 冷却 / zone / 召唤 / 链式 / 被动 proc / 变身 / 光环 / 点目标 / 随机消费），随机只从本帧唯一主 LCG 后继状态派生；不新增帧阶段 / 排序键 / 命令变体、不反写表现层（R6 / R5 / R7.6 / ADR 0002 §2-4）。验证：组合序列双实例逐帧哈希 / 快照一致、`cargo test -p w3-core` 全绿。
- [ ] 1.2 把既有 `HeroState` 技能点 / 等级 / 已学技能等级接到确定性命令面与升级链（等级阈值 / 6 级大招解锁 / 学习上限 / 冷却递减），经 `FrozenDefinitions` 分层查表承接四族技能分类与解锁链；条目真值不冻结进权威定义、不入库（S3 / R6.1 / R6.4 / R2 / R4 / ADR 0001 / ADR 0004）。验证：升级链 / 分类解锁 CPU 回归、双实例逐帧哈希一致。
- [ ] 1.3 把既有 7×8 克制矩阵查表与空中 / 溅射判据接到效果组合结算的伤害 / 目标过滤环节，保持 `SimFixed` Q47.16 整数数学与稳定 `EntityId` 序；R5.5 高地加成等待拍板项 MUST NOT 静默纳入（R5.1–R5.6 / §14 第 2 条 / ADR 0002 / ADR 0004）。验证：R5 消费 CPU 回归 + 双实例逐帧哈希一致。

## 2. 四族技能全量 CPU 判据与反向验证

- [ ] 2.1 补四族技能全量 CPU 判据：以合成 / 注入的四族定义构造每族技能学习 / 升级 / 效果组合脚本，推进到可判定帧，断言技能分类 / 升级链 / 效果组合按稳定 `EntityId` 顺序确定性产出、双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`（S3 / R6 / R12.4 / ADR 0002）。验证：`cargo test -p w3-core` 四族技能全量回归全绿。
- [ ] 2.2 补反向验证（改坏验红）：刻意把组合序列改成不稳定顺序 / 让分类查表改成不稳定顺序 / 让升级链漏接稳定序，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加测试内反例元断言防恒真（形态①）；保留 A-B 对照命令输出（形态②）。验证：`cargo test -p w3-core` 全绿、A-B 输出登记在 `decision-memo.md`。
- [ ] 2.3 补 R7.6 边界与零资产回归：道具 abilList / 效果一律走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 直接执行任意 JASS 技能或引入 JASS / wtg 触发器；仓库零 MPQ 派生名称 / 四字符 rawcode / 数值字面量（R7.6 / N5 / ADR 0001 / ADR 0003）。验证：`git ls-files` 资产扫描 + 注入链路 CPU 回归。

## 3. ADR 0002 全套与确定性验收（实施期确需新增权威字段时）

- [ ] 3.1 若新增权威状态字段，同步进 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处，并 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 23）、旧版本在解码 payload 前明确拒绝、golden hash 按新实现连跑两次实跑重取（不沿用旧值）；全仓版本断言同步（ADR 0002 §6-8 / ADR 0005 §3 / M3 v23 先例）。验证：快照往返与旧版本拒绝回归通过、golden hash 复核记录写入 `docs/decisions/0002-determinism.md`。
- [ ] 3.2 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并补效果组合 / 升级链逐帧哈希 / 快照双实例回归与旧版本拒绝回归；记录 golden hash 两次实跑输出与 A-B 对照输出到 `decision-memo.md`。验证：确定性硬门禁全绿、复核记录与实跑值一致。
- [ ] 3.3 表现层只读消费权威派生、MUST NOT 反写权威状态；补该组 CPU 回归 + 反向验证（让字段漏进哈希 / 快照、把揭示顺序改成不稳定顺序），断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加元断言防恒真。验证：`cargo test --workspace --no-fail-fast` 全绿、`crates/w3-render/tests/isolation.rs` 隔离回归全绿、`cargo fmt --all -- --check` 通过。

## 4. 规格与活文档同步

- [ ] 4.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R5 / R6 对应行末列实现状态与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S 编号 / 参考项目数量。验证：`decision-memo.md` 的「## 规则文档同步」小节给出结论、`openspec validate --specs` 通过。
- [ ] 4.2 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无导出数据入库、编码基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。验证：门禁输出与人工清单登记在 `decision-memo.md`。

## Workflow follow-up

- 归档时把三份 delta spec 的 ADDED / MODIFIED 合并进主 specs（含 `ability-system` / `full-melee-mechanisms` 的 MODIFIED 收口），并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
