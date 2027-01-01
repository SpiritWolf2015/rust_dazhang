## Why

用户 2027-01-01 明确纠正本 change 的定位：它**不是**自己写一条回归就 Complete 的实施型 change，而是「剩下给新建子 change 来按照 `openwar3` 完整技能功能的**总 change**」——先定义剩余工作分解与子 change 序列，再不断按总纲新建子 change 完整实现技能的子功能模块，最终所有子 change 归档、总 change 全做完才归档；目标是按 `openwar3` 的源码设计用 Rust 写完 1.0 版本要求的完整技能模块功能。依据 2027-01-01 重排的 `docs/roadmap/1.0-gameplay-milestones.md` §4 M4「能力 / 效果层全量（按 `openwar3` 完整实现技能）」、`docs/references/UPSTREAM.md`「参考优先级」小节（`openwar3` 高于 `W3AndroidEngine`、T4 玩法 / 技能语义主参考）、1.0 范围 `S3` / `S4` 与 `WC3-MELEE-RULES.md` 的 `R6` / `R12.2` / `R12.4`，引用 ADR 0001（Original code / rawcode 分派键）、ADR 0002（确定性契约）、ADR 0004（冻结输入）。阶段定位：M4 里程碑**伞 change**，不新增里程碑编号，M0–M8 与 S1–S6 / N1–N6 稳定。

## What Changes

- **本 change 只做总纲**：把原先误写的「里程碑级独立回归链」实现型内容剥离（该回归文件 `crates/w3-core/tests/ability_full_completion.rs` 保留为后续回归子 change 的验收基线，不冒充总 change 成果）；改为定义「按 `openwar3` 完整实现技能」的剩余功能分解、子 change 序列、每批验收判据、总 change 归档条件与进度跟踪口径。
- **子 change 序列**（按 `openwar3` 子系统与 1.0 技能要求划分，逐个新建 / 实施 / 归档）：
  1. `ability-spell-handler-dispel`：驱散类逐 code 语义（`SPELL_HANDLERS` 的 `dispel` 8 个 code）。
  2. `ability-spell-handler-summons`：召唤 / 变形 / 转化类逐 code 语义。
  3. `ability-ai-casting-decisions`：`src/ai/casting.ts` 决策分层 / 友敌池 / 独立 pass 时钟 / 命令卡序。
  4. `ability-field-scheduling`：`src/sim/world.ts` 的持续场 / 波次整数帧调度（`tickSpellFields` / `landWave`）。
  5. `ability-target-admission`：`targsAdmit` / `allegianceAdmits` / `areaEffectAffects` 目标允许与阵营承认。
  6. `ability-aura-passives`：光环 / 被动 / buff 深层语义与每帧重算。
  7. `ability-item-shop-skills`：道具 / 商店 / 回城类技能效果。
  8. `ability-hero-leveling`：技能点 / 等级 / 学习 / 升级与四族英雄技能全量。
  9. `ability-four-race-regression`：四族技能全量 CPU 回归 + 反向验证（改坏验红）。
  10. `ability-milestone-closure`：汇总验收、三类文档同步收口与总 change 归档。
- **每批子 change** 自带四件套 + `decision-memo.md`、按 `openwar3` 固定提交 `f66d2830` 的逐锚对照、Rust 实现 + CPU 回归 + 形态①反向验证、规则 / 移植 / 源码分析三类文档同步结论；不改任何 `R-x.y` 条文正文、不新增里程碑编号、S1–S6 / N1–N6 不变。
- **归档条件**：全部 10 个子 change 归档并合并主 specs、总纲 tasks 全勾、四族技能全量 CPU 回归与 `determinism` 全绿、`WC3-MELEE-RULES.md` 附录 R6 覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给结论后，才归档本总 change；AI 不代签人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ability-system`：以总纲 requirements 记录「子 change 序列与进度跟踪」「总 change 归档条件与验收」两条；不改既有 requirement 语义，具体实现型 requirements 由各子 change 的 delta 提供。

## Impact

- 本 change 只写 `openspec/changes/ability-full-completion-milestone/` 四件套 + `decision-memo.md` 与后续进度勾选；不写 Rust 源码、不改主 specs 正文（由子 change 归档时合并）。
- 文档：进度登记落在 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `decision-memo.md`「验证记录」；三类文档同步结论由子 change 各自承担，总 change 收口时汇总。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；`cargo fmt` / `cargo test` 由各子 change 在 Debian13 VM 侧执行并回传结论。
- 确定性：总纲不触碰 ADR 0002 契约；各子 change 新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 同时进入状态哈希与快照并 bump 三版本号。
