# Design — ability-semantics-anchor-reconciliation

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」。C8 已归档（`2026-12-26-ability-semantics-completion`），按 `CODEBUDDY.md §9` 不改归档快照，用本独立 change 收口代码门结论。现状：`crates/w3-core/src/ability_semantics.rs:42` 的 `ABILITY_SEMANTICS` 216 条（含 `kind` / `opts` / `rank` 伪键）、`:276` 的 `semantic_effects` 用 `def.levels.get(level_index)` 未钳位；`crates/w3-core/src/gameplay.rs:2811` 的 `resolve_effects` 换算等级索引后直接传入；`crates/w3-app/tests/ability_semantics_dispatch.rs` 断言 216 / 40。`openwar3` 工作树 HEAD 为 `2c779812`，`UPSTREAM.md:15` 固定提交为 `f66d2830`。

只读实测（`git show f66d2830:src/sim/spells.ts`）：`SpellApi` `:36`、`d()` `:870`、`waveSchedule` `:1054`、`SPELL_HANDLERS` `:1696`；块内 `^  XXXX:` 219 命中 / 216 唯一，其中 `kind` / `opts` / `rank` 为对象字段伪键，真 code 键 213；按 code 键切块的首次 `d(lvl,i)` 索引分布 `0×173 / 1×24 / 2×11 / 4×3 / 5×2`，40 个非 0。

## Goals / Non-Goals

- **Goals**：语义表与全部锚按固定提交可复核；修等级索引静默降级；订正失实陈述与 residual；守确定性契约（ADR 0002）、零资产口径（ADR 0001 2026-12-26 修订）、代码预算。
- **Non-Goals**：不改已归档 C8 四件套 / decision-memo 快照；不接逐 code 条件逻辑 / `AbilityMetaData.slk` 字段语义 / AI 施法决策（归后续 change）；不改 `CommandKind` / proto / 快照形状 / 状态哈希参与字段集合、不 bump 三版本号；不代替真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 数据源统一为固定提交 `f66d2830`**，用 `git show <commit>:<path>` 重抽取、重生成表与全部 `路径:行号` 锚；工作树 HEAD `2c779812` 的口径差按 `UPSTREAM.md:38` 登记为 `[待核]`（数值真值 / 提交口径差两类），不写死任一为已核。被否：把固定提交锚改成工作树 HEAD（会破坏矩阵 T7「固定提交逐锚可复核」契约）。
- **D2 只取真 code 键**：按 `^  ([A-Za-z0-9]{4}):` 抽取后显式排除 `kind` / `opts` / `rank` 等对象字段，得到 213 条；`value_slot` 取该 code 切块内首次 `d(lvl, i)` 索引。被否：继续用 216 条并在消费点过滤（把伪键写进权威表、断言固化错误）。
- **D3 钳位在 `semantic_effects()` 内**：`level_index.min(def.levels.len().saturating_sub(1))`，`def.levels` 为空时返回空序列；超范围回落末级而非零值，避免静默降级。被否：在 `resolve_effects` 钳（两处职责分散、测试无法直接对纯函数验红）。
- **D4 静态表不进 `compute_defs_hash`**：如实登记「两端静态表不同无法由内容身份校验显式拒绝」为已知限制，不冒充 ADR 0004 已覆盖；`golden hash` 不变正因静态表不进定义哈希。被否：把表塞进 `FrozenDefinitions` 以"让两端校验生效"（会改定义哈希布局、触发版本号 bump 与四处同步，超出收口范围）。
- **D5 四件套引用 `R-x.y` / S1–S6**：按 `openspec/config.yaml` 的 `rules.proposal` / `rules.tasks` 与 `CODEBUDDY.md §9` 第 13 项补引用；形态①用「刻意改坏被测代码再恢复」的 A-B 对照并保留输出，而非只换夹具。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/sim/spells.ts:36` 的 `SpellApi`、`:870` 的 `d(lvl, i)` 数值槽位助手、`:1054` 的 `waveSchedule`、`:1696` 的 `SPELL_HANDLERS`（213 个真 code 键），`src/data/abilities.ts:278` 的 `AbilityLevel`。借鉴：**code 查表分派、数值槽位索引、逐等级消费**；按用户 2026-12-26 拍板以 Rust 重写等价逻辑、不复制 TypeScript 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记来源与许可证。逐锚考古结论见 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目对照见 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。T7 边界：不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威），不据其声称 ADR 0002 跨平台确定性已达成；工作树 HEAD `2c779812` 与固定提交口径差按 `UPSTREAM.md:38` 如实登记。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：只读语义参考，不复制代码、不引入 Java / LibGDX 依赖（ADR 0001 复核点不放宽）。
- **JASS VM 定位**：`openwar3/src/sim/spells.ts` 不 import jass；本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 重生成表与锚订正被误读为「只改文档」 → Mitigation：表与钳位是代码改动，专项回归含形态① A-B 对照与逐键断言。
- [Risk] 固定提交与工作树内容差异导致结论口径不一致 → Mitigation：全部结论按固定提交，工作树口径差登记 `[待核]`（提交口径差），不写死任一为已核。
- [Risk] 静态表不进定义哈希被误读为确定性漏洞已修 → Mitigation：按 D4 登记已知限制，不冒充 ADR 0004 已覆盖。

## Migration Plan

无运行时迁移：不改快照 / 回放 / 网络包格式、不 bump 三版本号。回滚只需还原表与钳位，golden hash 不变。

## Open Questions

无。逐 code 条件逻辑 / `AbilityMetaData` 字段语义 / AI 施法决策由后续独立 change 规格门拍板。
