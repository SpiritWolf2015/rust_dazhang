# Proposal — ability-target-flags-canonical

## Why

C13（`2026-12-26-ability-area-wave-targeting`）代码门 residual 明确登记两项后续范围（`openspec/changes/archive/2026-12-26-ability-area-wave-targeting/decision-memo.md`「## 验证记录」代码门结论条）：**R1 跨类别位碰撞** —— `crates/w3-core/src/ability_targeting.rs:55-108,117-167` 的 FNV 词面位表 29 个词面仅 22 个不同位、5 组跨类别碰撞（bit55 `air`/`self`、bit63 `allies`/`stru`、bit44 `mech`/`nonhero`/`notself`、bit13 `friend`/`neut`、bit0 `nonancient`/`player`），注入含 `self` / `allies` 的 `targs_mask` 真值后 `admits` 的 Air / Structure 正判与 ALLOW-list 会误触发；**R2 词面覆盖不全** —— `vuln` / `invu` / `aliv` / `debr` / `terr` 及大写词面未入表、`crates/w3-content/src/definitions.rs:1675-1692` 的 `targs_mask()` 折叠不做 lowercase / alias，部分规则真值注入后静默不生效。本会话只读统计本机合法导出 `AbilityData.json`（803 records、`targs1..4` 列）得 27 个不同词面，远小于 64，可改用稳定位索引无碰撞、可反查；数值 / 词面真值不入库、运行时读本机导出（ADR 0001 / 0004）。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C8–C13「后续批次走独立 OpenSpec change + 规格门」模式（被否：按 1.0 砍流程口径直接落盘）。业务规则仍以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 1.0 范围 `S1` / `S3` / `S4` 为需求源，N1–N6 不做范围不得纳入。相关 ADR：0001（2026-12-26 复核记录）/ 0002 / 0003 / 0004 / 0005；路线图阶段为 P0–P6 全部实施归档之后的独立技能批次（承接 P4 能力效果层与 P6 AI 行为之后的定义层 / 目标允许语义缺口），P0–P5 阶段契约不变。

## What Changes

- **规范词表与别名归一（D1）**：`crates/w3-content/src/definitions.rs` 的 `targs_mask()` 从「FNV-1a 词哈希折叠 `1 << (hash % 64)`」改为「lowercase + `TARGS_ALIASES` 别名归一 + 去重后按 `TARGS_CANON_WORDS` 规范词稳定位索引（`1 << index`）折叠」；新增编译期 `TARGS_CANON_WORDS`（按字母序稳定位，覆盖本机 27 词与上游别名目标词 `enemies` / `alli` / `invulnerable` / `vulnerable` / `play` / `playerunits` / `nots` / `orga` / `mech` / `stru` / `grou` / `neut` / `nonh` / `aliv` / `debr` / `terr` / `nonsapper` / `sapper` / `terrain` 等，≤64 词）与 `TARGS_ALIASES`；`targs_mask()` 零 FNV、零运行时明文词表保留。`compute_defs_hash`（`crates/w3-core/src/gameplay.rs:553-571`）的 `write_u64(level.targs_mask)` 布局不变但取值变化 → `defs_hash` / `content_hash` / golden hash 按新实现如实重取（C2 先例），三版本号仍 24、零新增权威运行态字段；`parse_ability_behaviors` 的 `BEHAVIOR_BIT_POINT_TARGET`（`row.range != 0 || row.targs_mask != 0`）、`w3-app/src/inject.rs:232` 注入链、`w3-app/tests/ability_catalog_injection.rs:224` 的 `assert_ne!(..., 0)` 口径不变。
- **KIND / ALLEGIANCE 判据补齐与碰撞消除（D2）**：`crates/w3-core/src/ability_targeting.rs` 的 `TARGS_WORD_BITS` 改为与 content **同一规范词表同序**的稳定位（不再 FNV），`targs_word_bit()` 改查表返回稳定位；`admits` 按上游 `targsKindError` 补齐成对词（`hero,nonhero` / `ancient,nonancient` / `nonsapper,sapper` 不限制）、排除词（`nonancient` / `nonsapper`）、`organic` 与 `mechanical` 互斥、`structure` 单独正判、`air|ground|structure` ALLOW-list；`allows` 按 `targetAllowedAfterKind` / `allegianceAdmits` 补齐 `friend=friend|player|allies`、无 allegiance 词放行、caster 特判（`self` 或 `friend` / `player` 才命中 caster）、`notself` 排除 caster、`player` 单独仅己方、敌对需 `enemy`、`neutral` 与 `neutralPassive` 最近判据 [取舍]。位表无跨类别碰撞 → `self` 位不再触发 `Air`、`allies` 位不再触发 `Structure`；`mask == 0` 恒放行、中性夹具逐字节回落 C13 链、两消费点（链入口 / beneficiaries）同源单一 helper 不变、R1.4 不可移动性过滤不动。
- **跨类别反例元断言与词面全集回归（D3）**：`crates/w3-core/tests/ability_area_wave_targeting.rs`（或新增专项文件）补跨类别反例（每个碰撞组逐一给「注入 A 类位不触发 B 类判据」的元断言）、规范词表与 content 逐词稳定位一致、别名归一（大小写 / 长别名 / 短别名）、词面全集覆盖（`vuln` / `invu` / `aliv` / `debr` / `terr` / `ward` / `tree` / `dead` 等）、`defs_hash` 随 `targs_mask` 规范值变化而变（ADR 0004 内容身份）、golden hash 两次实跑一致、双实例逐帧哈希 / 快照一致，形态①「测试内反例元断言 + 刻意改坏被测代码 A-B 验红」。
- **验证与文档**：确定性代码改动 MUST 重跑 `cargo test -p w3-core --test determinism`；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；收尾按 `WC3-MELEE-RULES.md §14` 第 5 条同步 §15 / 附录 R6 行末列、ADR 0002 复核记录、里程碑 §8 与 `docs/porting/**`（token `openwar3`）。

## Capabilities

### New Capabilities

无。

### Modified Capabilities

- `ability-system`（ADDED requirement「目标格式语义词规范词表与无碰撞目标允许判据」及其 Scenario）：定义层 `targs_mask` 折叠口径、内核 KIND / ALLEGIANCE 判据、内容身份与专项回归的系统行为变化。
- 本 change 不涉及 AI 决策（不新增 / 不改 AI 施法决策源与优先级），故不加 `ai-player-lockstep`；其余 capability 无 requirement 变化。

## Impact

- 代码：`crates/w3-content/src/definitions.rs`（`targs_mask()` 与编译期 `TARGS_CANON_WORDS` / `TARGS_ALIASES`）、`crates/w3-core/src/ability_targeting.rs`（词表 / `targs_word_bit()` / `admits` / `allows`）、`crates/w3-core/tests/ability_area_wave_targeting.rs` 或新增专项文件；不改 `compute_defs_hash` 布局、`w3-app/src/inject.rs` 注入链与 proto / 快照形状、不新增权威运行态字段。
- 确定性（ADR 0002）：零新增权威运行态字段 → 三版本号仍 24、不 bump；`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()` / 恢复四处同步不变；稳定词表 / 别名表属编译期静态表、按 C9 先例不进 `compute_defs_hash`（已知限制）。`compute_defs_hash` 布局不变但 `targs_mask` 取值变化，`defs_hash` / `content_hash` / golden hash **如实重取**（不沿用 C13 的 `0xaf2ac97d2437a5dc`、不声称逐字节不变）；ADR 0005 canonical 线格式不变；ADR 0004 数值真值不冻结进编译期默认常量。
- 资产与法律（ADR 0001 2026-12-26 复核记录）：按 `openwar3`（MIT，与 GPLv3 单向兼容）业务逻辑源码用 Rust 重写等价逻辑、不复制 TS 源文件、不引入依赖 / 子模块、`NOTICE.md` 登记；词面是格式语义词、不是暴雪资产 / 数值真值表；零资产入库、数值 / 词面真值运行时读本机合法导出表；`WarsmashModEngine`（AGPLv3）只读语义参考不复制代码。守 `check_code_budget.py`（单文件 2000 行 / 单函数 200 行，非空非注释行）、rustfmt 默认风格、源码中文注释 / 日志英文、UTF-8 无 BOM + LF。
- 文档：`docs/references/WC3-MELEE-RULES.md` §15 与附录 R6 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；`docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md`、四份索引与 `docs/porting/reports/00-索引.md` 第 20 条；四件套与决策纪要。
- 测试：专项 CPU 回归 + 形态①双证据 + `determinism` 重跑 + C13 链中性夹具逐字节回落；真窗口人工验收 / CI 双平台归人工或 VM、不代签。实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级；不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」。
- 参考项目：`openwar3`（MIT，固定提交 `f66d2830`，`docs/references/UPSTREAM.md:15`，矩阵 T7）实现结构 [已核]、语义权威性不作主参考（`UPSTREAM.md:106`）；`WarsmashModEngine`（AGPLv3，矩阵 T4）只读语义参考；格式语义主参考仍 T3 `godot_warcraft3`、业务规则唯一权威 `WC3-MELEE-RULES.md`。
