# Spec Delta

## ADDED Requirements

### Requirement: 三类文档同步收口与总纲归档条件（ai-behavior-milestone-closure / R12.7 / S1）

系统 SHALL 仅在 11 个子 change 全部归档并合并主 specs、总纲 tasks 全勾、EI 实跑可观测行为链证据齐全、三类文档同步结论齐全、真窗口 `8.x` 与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给出结论后，才允许归档伞 change `ai-behavior-full-completion-milestone`；MUST NOT 以 CPU 回归 / 离屏截图 / `model fallback` 计数冒充已人工验收，AI 不代签。 本 requirement MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释决策形态、MUST NOT 新增第二决策源（§0.3 T5 / `R12.7`）。业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 归档前逐项核对

- **WHEN** 提出归档总纲或本收口 change
- **THEN** MUST 逐项核对 11 个子 change 归档状态、主 specs 合并结果、总纲 `tasks.md` §1 / §2 / §3 勾选、三类文档同步结论与人工验收清单，缺一项即不得归档

#### Scenario: 人工清单不代签

- **WHEN** CPU 回归与宿主机 Python 结构门禁全绿
- **THEN** 真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc MUST 保持「待人工 / 待 VM」标注，未标通过的一律不冒充通过（`CODEBUDDY.md §3 / §10`）

#### Scenario: 形态①反向验证（改坏验红）

- **WHEN** 刻意少归档一个子 change 或漏一类文档同步结论后尝试归档总纲
- **THEN** 形态①反向验证（缺陷态归档条件 MUST 失败、修复态通过）MUST 由 `tasks.md` §3 与 `verify_all.py` 门禁输出证明，保留命令输出证据（`CODEBUDDY.md §5`）
