## ADDED Requirements

### Requirement: 三档 AI 里程碑汇总验收与三类文档同步收口

系统 SHALL 按伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.10 / §3 与 `proposal.md` 归档条件汇总验收十个子 change：收口时 MUST 核对十个子 change 归档状态与主 specs 合并结果（含主 `openspec/specs/ai-difficulty/spec.md`）、总纲 `tasks.md` §1 / §2 / §3 全勾、三档 AI CPU 回归与 `cargo test -p w3-core --test determinism` / `cargo fmt --all -- --check` / 三个知识库门禁 / `python tools/scripts/verify_all.py` 全绿、决策源唯一与不入联机帧流及形态①反例元断言结论齐全；MUST NOT 以本 change 自身的一条回归或一句「已完成」冒充十个子 change 已实施 / 已归档 / `R12.7` 规则已完整实现 / 人工验收已通过。收口 MUST 由对应 owner 完成三类文档同步：① `docs/references/WC3-MELEE-RULES.md` §15 变更记录与附录「规则 → 实现覆盖对照」按该文 §14 第 5 条只追加实现状态、不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量；② `docs/porting/openwar3/**` 按上游 token 就地刷新 details 条目 / 最近 `00-索引.md` 登记 / 对照表（九段结构、front matter、编号不重排）；③ `docs/analysis/core/**` 按 `F:` owner 映射回写七段结构篇目与分组 `00-索引.md` 登记，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」同步。人工清单 MUST 如实标注：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记，AI 不代签；全部达标后才 MUST 归档伞 change。收口只合并 delta specs 与文档结论，MUST NOT 改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；系统 MUST 沿用形态①「冻结定义只读分派」，AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内、MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；未注入态中性 `Gather` 回落 MUST 逐字节不变。若前序子 change 实施期新增权威字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 十个子 change 归档与主 specs 合并核对

- **WHEN** 收口时执行 `openspec list` / `openspec list --specs` 并核对十个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾
- **THEN** 十个子 change MUST 全部归档、delta MUST 合并进主 specs、总纲 tasks §1 / §2 / §3 MUST 全勾，未完成项 MUST 保持未勾选并如实登记；三档 AI CPU 回归、`determinism`、`verify_all.py` 的 Python 部分结论齐全（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 三类文档同步收口与人工边界

- **WHEN** 收口时按三类文档同步清单核对 `docs/references/WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/openwar3/**`、`docs/analysis/core/**` 与 `docs/INDEX.md` 逐文件登记，并复查人工清单
- **THEN** 三类结论 MUST 逐批齐全、就地更新且编号不重排，`check_porting_docs.py` / `check_analysis_docs.py` 与 `verify_all.py` 的 Python 部分通过；真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 版本一律「待人工 / 待 VM」、附录 R12.7 覆盖判定升级属人工拍板，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」

#### Scenario: 形态①反例元断言（收口不冒充完成 / 不入帧流）

- **WHEN** 故意构造「十个子 change 未归档却判总 change 可归档」「三类文档同步结论缺失却判收口完成」「人工清单被 AI 代签」「AI 决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「注入未进 `defs_hash`」「未注入态被改写」缺陷态
- **THEN** 对应回归 / 门禁 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致，收口只合并 delta specs 与文档结论、不触碰 ADR 0002 契约（`R12.2` / `R12.4` / `R12.7`）
