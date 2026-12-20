# manual-acceptance-closure Specification

## Purpose

定义 1.0 人工验收线的系统行为契约：统一清所有 change 的「真窗口 8.x 待人工」清单、人工逐项给结论、未标通过如实登记、不以 CPU 回归或离屏截图代签，并把双平台 golden hash 比对 / CI 双平台 / macOS·ARM64 归人工或 VM；承接里程碑 `:57,:71-73` 与 `CODEBUDDY.md §10` 人工责任边界。

## Requirements

### Requirement: 统一清真窗口 8.x 待人工清单（S1 / S2 / §14 第 5 条）

系统 SHALL 把历期 change 的「真窗口 8.x 待人工」清单汇总为一份人工逐项给结论的清单，覆盖同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台七类；每项 MUST 标「通过 / 未执行 / 待人工」三态之一并给出复跑方式，未标通过的一律如实登记（里程碑 `:57,:71-73` / S1 / S2 / R12.4 / §14 第 5 条）。清单是纯文档，不进权威状态 / 状态哈希 / 快照。

#### Scenario: 清单收口与人工逐项结论（S1 / S2 / R12.4 / §14 第 5 条）

- **WHEN** 收尾核对 `decision-memo.md` 的人工清单、`docs/references/WC3-MELEE-RULES.md` §15 变更记录与附录覆盖对照 R12（`:412`）/ R13（`:413`）行末列
- **THEN** 七类清单逐项有三态结论与复跑方式、无一项被静默删除或以「CPU 回归全绿」顶替；结论与规则文档末列口径一致，真窗口 8.x 人工清单 / CI 双平台一律「待人工 / 待 VM」、不标通过（S1 / S2 / R12.4 / §14 第 5 条 / 附录三态判定）

### Requirement: 未标通过不以 CPU 回归或离屏截图代签（§14 第 5 条 / ADR 0002）

CPU 回归、离屏 `render_headless_rgba` 截图、同机结果 MUST NOT 冒充真窗口人工验收通过或「规则已完整实现 / 已人工验收」；`decision-memo.md`、附录覆盖对照末列与 §15 变更记录 MUST 如实标注「未执行 / 待人工 / 待 VM」，按人拍板后才升级（S1 / S2 / R12.4 / R13.6 / §14 第 5 条 / 附录三态判定）。

#### Scenario: CPU 全绿但真窗口未执行仍登记待人工（R12.4 / R13.6 / §14 第 5 条）

- **WHEN** `cargo test --workspace`、`cargo test -p w3-core --test determinism -- --nocapture` 与 `openspec validate --all` 全绿，但真窗口 8.x 清单未由人工逐项观察
- **THEN** 验收结论仍为「未执行 / 待人工」，不以 CPU 判据 / 离屏截图 / 同机双窗结果代签；`git diff -- crates/w3-core/` 为空时不把零改动冒充验收通过，规则文档末列与纪要结论一致（R12.4 / R13.6 / §14 第 5 条 / ADR 0002）

### Requirement: 双平台 golden hash 与 CI 双平台归人工或 VM（ADR 0002 / CODEBUDDY.md §10）

双平台 golden hash 逐字节比对、CI 双平台 `python tools/scripts/verify_all.py`、macOS / 其它 CPU 架构（ARM64 等）/ 其它 rustc 版本确定性 SHALL 归人工或 VM 执行，AI MUST NOT 代签、不标通过；结论 MUST 收敛到「Windows 与 Debian 12 x86_64 / rustc 1.99.1 已验证」，MUST NOT 扩大为「全平台确定性已达成」（ADR 0002 复核记录 / `CODEBUDDY.md §2 / §5 / §10`）。

#### Scenario: 双平台比对与 CI 门禁归人工（ADR 0002 / CODEBUDDY.md §10）

- **WHEN** 收尾汇总 Windows 与 Debian 两端 golden hash 逐帧文本、CI matrix（`ubuntu-latest` / `windows-latest`）的 `verify_all.py` 输出，并复核 `docs/decisions/0002-determinism.md` 复核记录段
- **THEN** 比对由人工 / 独立流程执行、逐字节 diff 为零才登记；ADR 0002 只追加复核记录且明确 macOS / 其它 CPU 架构仍待验证，CI 双平台只验证工具链跨平台、不表述为模拟内核跨平台确定性已验证（ADR 0002 / `CODEBUDDY.md §2 / §4 / §10`）

### Requirement: 人工验收零资产与远端同步人工独占（ADR 0001 / CODEBUDDY.md §4 / §10）

人工验收产生的录像、截图、导出数据 MUST NOT 入库，导出数据留玩家本机由 gitignored `config.toml` 提供路径；`git push` / `fetch` / `pull` / `clone` 及任何远端同步命令 MUST 由人工执行，AI MUST NOT 代劳（S2 / R12.6 / ADR 0001 路径 A / `CODEBUDDY.md §4 / §10`）。

#### Scenario: 验收产物零入库与远端由人工执行（R12.6 / ADR 0001 / CODEBUDDY.md §4）

- **WHEN** 人工验收完成后核对 `git ls-files`、`git status --short` 与提交历史
- **THEN** 无 `*.mpq` / `*.blp` / `*.mdx` / `*.slk` / 派生 JSON / PNG / GLB / 录像样本 / 截图命中，`config.toml` 与密钥 / relay ticket 不入库；远端同步与 CI 发布由人工执行、AI 只做本地只读查询与本地提交（R12.6 / ADR 0001 / `CODEBUDDY.md §4 / §10`）
