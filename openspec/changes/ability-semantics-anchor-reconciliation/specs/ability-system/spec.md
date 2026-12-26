# Spec Delta

## ADDED Requirements

### Requirement: 固定提交锚与技能语义表真值一致性

系统 SHALL 让技能语义注册表与全部考古锚对 `openwar3` 固定提交 `f66d2830` 逐条可复核，并对等级索引越界作显式钳位；相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` 与 `S3` / `S4` 为需求源，1.0 范围 S1–S6 不变。

#### Scenario: 表与锚按固定提交逐条可核

- **WHEN** 用 `git show f66d2830:src/sim/spells.ts` 重抽取 `SPELL_HANDLERS`（`:1696`）的 code 键与 handler body 首次 `d(lvl, i)`（助手 `:870`）索引
- **THEN** 表含 213 个唯一真 code 键、不含 `kind` / `opts` / `rank` 等对象字段伪键，按 code 稳定排序；`value_slot` 分布与固定提交 `d()` 索引一致（40 个非 0）；`code_id()` 与 `definition_id("code:<code>")` 逐字一致；全部文档锚为固定提交实测行号（验证见 `tasks.md` 1.2 / 2.2）

#### Scenario: 等级索引越界显式钳位

- **WHEN** `semantic_effects(def, level_index)` 收到超出 `def.levels` 范围的索引
- **THEN** 钳到末级并消费该等级真值，MUST NOT 静默返回零值效果链；`def.levels` 为空时返回空序列；零新增权威运行态字段、三版本号仍 24、golden hash 不变（ADR 0002，验证见 `tasks.md` 2.3）

#### Scenario: 不冒充内容身份校验已覆盖

- **WHEN** 核对静态 `ABILITY_SEMANTICS` 与 `compute_defs_hash` / `content_hash` 的关系
- **THEN** 如实登记「静态表不进定义哈希、两端静态表不同无法由内容身份校验显式拒绝」为已知限制，不冒充 ADR 0004 已覆盖；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单与 CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」、不标通过（附录三态判定 / §14 第 5 条）
