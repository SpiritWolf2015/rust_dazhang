# Design — ability-semantics-registry

## Context

见 `proposal.md` 的 Why / What Changes；本文件只写「怎么实现」与追溯登记。用户 2026-12-26 拍板放宽 ADR 0001 后，第一批已按「1.0 迭代砍流程」口径落盘（提交 `2d907c6` 权威层、`a37d3e0` 实现）；本 change 按用户随后「没有新建 change 按 OpenSpec 流程写代码」的指正补规格，并把后续批次纳入 `CODEBUDDY.md §8 / §9` 串联。现状锚：`crates/w3-core/src/ability_semantics.rs:42,212`、`crates/w3-core/src/gameplay.rs:2785`、`crates/w3-core/src/sim_match_combat.rs:829`、`crates/w3-app/src/inject.rs:209,249`。

## Goals / Non-Goals

- **Goals**：把已落地的技能语义注册表与多等级数值消费纳入主 spec `ability-system`；补齐 `openwar3` token 的 subagent 工作流与源码分析知识库；后续批次按 OpenSpec 流程实施。
- **Non-Goals**：不在本 change 新增 Rust 实现；不补齐 216 个 handler code / `AbilityMetaData` 字段语义 / 逐 code 条件逻辑（归后续独立 change）；不代替真窗口人工验收 / CI 双平台门禁。

## Decisions

- **D1 追溯补规格、不改写已落地代码**。锚：M1 `2026-12-19-m1-fnv-ability-catalog` 的「追溯补规格」先例（`tasks.md` 全勾、注明不表示待实施工作）。被否：回滚已提交实现再按 change 重做（无收益、破坏确定性基线）。
- **D2 语义注册表以 `code_id("XXXX")` 编译期 FNV 为键**，与 `w3-app::definition_id("code:<code>")` 同口径；表内四字符 code 是引擎自研逻辑分派键（Original code），按 ADR 0001 2026-12-26 复核记录可入库。被否：以裸字符串查表（运行时字符串比较、破坏 `defs_hash` 稳定键序）。
- **D3 `semantic_effects()` 外置到 `ability_semantics.rs`**，`resolve_effects()` 只一行调用，守 `check_code_budget.py` 单文件 2000 行阈值（外置前 `gameplay.rs` 2014 行、外置后合规）。
- **D4 后续批次按 OpenSpec 流程**：`reference-researcher` 对照 → `spec-steward` 四件套 + decision-memo → 规格门（人拍板）→ `openwar3-archaeologist` 考古对照 → owner apply → `port-doc-syncer` 同步 `docs/porting/**` → `critic` 代码门 → 本地 commit → 人工 push / CI → archive。

## 参考项目对照

- **openwar3**（MIT，矩阵 T7，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`）：`src/sim/spells.ts:1814` 的 `SPELL_HANDLERS`（216 个 code → handler）、`:38` 的 `SpellApi`、`src/data/abilities.ts:680` 的 `KNOWN_ABILITIES`（322 个 code）、`:1655` 的 `loadAbilityRegistry`、`:1850` 的 `AbilityMetaData.slk` 读取、`src/ai/casting.ts:542,663` 的 AI 施法规则。借鉴：**code 查表分派 + 数值与行为分离 + 组合式动作 + MetaData 字段语义**；按用户拍板以其实现逻辑为参照**用 Rust 重写等价功能**、不复制 TypeScript 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记来源与许可证。逐锚考古结论落 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`，本项目源码分析与十维并列对照落 `docs/porting/comparison/06-技能系统本项目与openwar3对照.md`。T7 边界：README / docs 的实测与自述结论不作本项目已验证事实（需真窗口 / 本机导出数据复核，归人工验收清单），不作 WC3 玩法 / JASS / 格式 / 数值 / 规则事实来源（业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威），不据其声称 ADR 0002 跨平台确定性已达成。
- **WarsmashModEngine**（AGPLv3，矩阵 T4，固定提交 `f9e0aeed`）：仅作 JASS / 玩法格式语义的只读参考，本 change 不复制其代码、不引入 Java / LibGDX 依赖（ADR 0001 复核点不放宽）。
- **JASS VM 定位**：openwar3 `src/sim/spells.ts` 不 import jass；其 `src/jass/` 执行 `war3map.j` / `blizzard.j` melee 初始化与自定义地图触发器。本项目 M6 `crates/w3-core/src/jass_vm.rs` 保持既有定位（R7.6 明确 VM MUST NOT 直接执行任意 JASS 技能），支持用户「不升级 JASS VM」拍板。

## Risks / Trade-offs

- [Risk] 追溯补规格被误读为「本 change 新写代码」 → Mitigation：`tasks.md` 明确「追溯补规格、下列任务均已完成勾选，仅作为规格与验收记录对照」，decision-memo 登记提交锚。
- [Risk] 语义表 157 / 216 个 handler code、数值槽位统一 DataA、等级取首级、逐 code 条件逻辑未接 → Mitigation：如实登记为后续独立 change 范围，不冒充逐项对齐或规则已完整实现。
- [Risk] `docs/porting/**` 新增 token 目录触发门禁 → Mitigation：同步 `CLASSES` / `ARCHAEOLOGY_PREFIXES` 与索引，`python tools/scripts/check_porting_docs.py` 复验 `violations=0`。

## Migration Plan

无运行时迁移：追溯补规格与文档同步，不改运行时代码 / 快照 / 回放 / 网络包格式。后续批次新增权威状态字段 MUST 按 ADR 0002 四处同步并 bump 三版本号。

## Open Questions

无。后续批次具体形状由各自规格门拍板。
