## ADDED Requirements

### Requirement: 四族技能全量端到端 CPU 回归链

系统 SHALL 以里程碑级独立回归把四族技能清单派生、`code_id` 语义码分派、`resolve_effects_with_semantics` 效果链、`admits` / `wave_schedule` / `WAVE_BUDGET_REENTRY_RULES` / `AURA_BUFF_SEMANTICS` / `run_ai_casting` 串成一条端到端 CPU 回归链，MUST 按稳定键序断言且不引入独立随机源 / `f64` / 墙钟增量；回归链 MUST NOT 新增权威运行态字段、MUST NOT 改 `SNAPSHOT_VERSION`（当前 29）/ `SIM_VERSION` / `PROTOCOL_VERSION`。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S3` / `S4`；ADR 0002 / 0004 / 0005。

#### Scenario: 四族技能清单与语义码分派

- **WHEN** 回归以合成夹具与本机导出表派生出的四族技能清单为输入，逐 code 调用 `semantics_by_code` / `action_slots_by_code`
- **THEN** 每个 code MUST 命中唯一静态表条目或按已登记口径显式回落，四族分类 / 英雄槽位 / 等级需求按稳定键序一致，且 MUST NOT 出现第二套查表口径

#### Scenario: 效果链到结算链的闭环

- **WHEN** 回归对代表 code 装配 `resolve_effects_with_semantics` 效果链并消费 `admits` / `wave_schedule` / `WAVE_BUDGET_REENTRY_RULES` / `AURA_BUFF_SEMANTICS` / `run_ai_casting`
- **THEN** 效果链 MUST 由单一出口产出、波次与光环按 30 Hz 整数帧推进、AI 决策按稳定键序提交，且链上任一环 MUST NOT 静默降级或反写表现层

### Requirement: 反向验证（改坏验红）与 determinism 重跑

系统 SHALL 为里程碑级回归提供缺陷态反例元断言，证明在「语义表缺一条 / 效果链出口被旁路 / 波次预算不消费」的缺陷态下回归必失败、修复态必通过；并 MUST 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与 `cargo test --workspace`，三版本号与 golden hash MUST 保持不变。业务规则 `R12.2` / `R12.4` / `R6`，ADR 0002 §5 / §6；结论按 `CODEBUDDY.md §5` 反向验证口径。

#### Scenario: 缺陷态反例元断言

- **WHEN** 回归内构造与正确语义相反的局部反例（缺表 / 错序 / 越权回落）
- **THEN** 该反例 MUST 在缺陷态触发断言失败，修复态 MUST 通过，且 MUST NOT 以「全绿」冒充反向验证证据

#### Scenario: determinism 与全量测试

- **WHEN** 在 Debian13 VM 执行 `determinism` 与 `cargo test --workspace`
- **THEN** 结果 MUST 全绿，`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍为 29，快照头部 `defs_hash` / `content_hash` 与 `compute_state_hash` 口径不变

### Requirement: 里程碑级文档同步诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md` §14 第 5 条给出「## 规则文档同步」结论并同步 R6 技能独立行末列与 §15 变更记录，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 给出「## 移植文档同步」与「## 源码分析同步」结论（落盘去向或无需同步依据）、MUST NOT 预填执行结论与验证数字、MUST NOT 把参考项目结论冒充本项目已验证事实；真窗口人工验收 / CI 双平台 / 双平台 golden hash 比对一律如实登记「待人工 / 待 VM」、AI 不代签。业务规则 `R6` / `R12.2` / `R12.4`，1.0 范围 `S1` / `S3` / `S4`；`CODEBUDDY.md §3` / §8 / §9 / §10。

#### Scenario: 三类同步结论与门禁

- **WHEN** change 收尾时核对 `decision-memo.md` 的三类同步小节与 `docs/INDEX.md` / 分组索引登记
- **THEN** 每类结论 MUST 存在且非空、给出落盘去向或无需同步依据，`python tools/scripts/check_porting_docs.py` / `check_analysis_docs.py` / `check_development_docs.py` 与 `verify_all.py` 的 Python 部分 MUST 通过

#### Scenario: 人工验收不代签

- **WHEN** 回归与 CPU 门禁给出全绿结果
- **THEN** 结论 MUST NOT 写成「规则已完整实现 / 已人工验收」，真窗口 `8.x` 清单与 CI 双平台 MUST 保持未标通过状态
