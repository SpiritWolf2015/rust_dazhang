# Tasks

> C14 独立 change。用户 2026-12-26「已推送。继续完整实现技能模块功能，可以分多个 change 或 git 提交，具体你看情况拆分，中间不要再停下来问我了」放行连续多批次，延续 C1→C13 的独立 OpenSpec change 批次模式；承接 C13 代码门 residual「R1 跨类别位碰撞」与「R2 词面覆盖不全」。业务规则引用 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4`，1.0 范围 S1–S6 不变。编译 / 测试 / 格式化 / 全量门禁一律在 Debian13 VM 执行，本机只做文件编辑与 `tar` 同步；真窗口人工验收 / CI 双平台归人工或 VM、不代签。

## 1. 参考对照与规格

- [x] 1.1 用 `git show f66d2830:<path>` 复核 `openwar3` 固定提交锚（`src/data/abilities.ts:60-67,131,110,106,108,1715`、`src/data/objectData.ts:990`、`src/sim/targeting.ts:47-98`、`src/sim/world.ts:18808-18853,23104-23133,23116`），把本会话 `reference-researcher` 对照报告（两层标记、不借鉴清单、参考缺口、WarsmashModEngine `targetsAllowed` 语义边界）逐条落 `design.md`「## 参考项目对照」，并复用 C13 已核锚与本机合法导出 27 词面只读统计。验证：`openspec validate ability-target-flags-canonical --strict` 通过。
- [x] 1.2 规格门：`critic` 按清单第 7 / 10 项审四件套一致性并出报告，由用户本会话放行后把 `status: approved` + 实算四件套指纹写入 `decision-memo.md`；复核 D1–D3 方案取舍「待确认项」不冒充已拍板。验证：`python -c "import sys; sys.path.insert(0,'tools/scripts'); import verify_all as v; print(v.spec_gate_check())"` 输出 True。

## 2. 规范词表与别名归一（D1）

- [x] 2.1 在 `crates/w3-content/src/definitions.rs` 新增编译期 `TARGS_CANON_WORDS`（按字母序稳定位、覆盖本机 27 词与上游别名目标词 `enemies` / `alli` / `invulnerable` / `vulnerable` / `play` / `playerunits` / `nots` / `orga` / `mech` / `stru` / `grou` / `neut` / `nonh` / `aliv` / `debr` / `terr` / `nonsapper` / `sapper` / `terrain` 等，≤64 词）与 `TARGS_ALIASES`（lowercase + 长短别名归一）；`targs_mask()` 改为 lowercase → 别名归一 → 去重 → `1 << index` 折叠，零 FNV、零运行时明文词表保留；不改 `compute_defs_hash` 的 `write_u64(level.targs_mask)` 布局。验证：`cargo check --workspace`、`check_code_budget.py` 不超阈值、C13 链既有 `w3-content` / 注入链回归不退化。
- [x] 2.2 复核 `parse_ability_behaviors` 的 `BEHAVIOR_BIT_POINT_TARGET`（`row.range != 0 || row.targs_mask != 0`）、`w3-app/src/inject.rs:232` 注入链与 `w3-app/tests/ability_catalog_injection.rs:224` 的 `assert_ne!(..., 0)` 口径不变；稳定词表 / 别名表按 C9 先例不进 `compute_defs_hash` 并登记已知限制；数值 / 词面真值运行时读本机合法导出表、不冻结进编译期默认常量（ADR 0004）。验证：`cargo check --workspace`、目录注入测试与行为位专项回归全绿。
- [x] 2.3 专项回归（先在 `crates/w3-content` 或 `w3-core` 专项文件落）：大小写 / 长别名 / 短别名归一、去重、≤64 词可反查、稳定位与词表字母序一致、缺表 / 合成 fixture 中性回落。验证：新增 ≥3 项通过、含形态①测试内反例元断言（旧 FNV 折叠必失败、新实现必通过）。

## 3. KIND / ALLEGIANCE 判据补齐与碰撞消除（D2）

- [x] 3.1 把 `crates/w3-core/src/ability_targeting.rs` 的 `TARGS_WORD_BITS` 改为与 content **同一规范词表同序**的稳定位、`targs_word_bit()` 改查表返回稳定位（不再 FNV）；`admits` 补成对词（`hero,nonhero` / `ancient,nonancient` / `nonsapper,sapper` 不限制）、排除词（`nonancient` / `nonsapper`）、`organic` 与 `mechanical` 互斥、`structure` 单独正判、`air|ground|structure` ALLOW-list；`allows` 补 `friend=friend|player|allies`、无 allegiance 词放行、caster 特判、`notself` 排除 caster、`player` 单独仅己方、敌对需 `enemy`、`neutral` 与 `neutralPassive` 最近判据 [取舍]。验证：`cargo check --workspace`、`check_code_budget.py` 通过、词表与 content 逐词稳定位一致、5 组跨类别碰撞全部消除。
- [x] 3.2 保持 `mask == 0` 恒放行、中性夹具逐字节回落 C13 链、两消费点（链入口 / beneficiaries）同源单一 helper 不变、R1.4 不可移动性过滤不动；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本判据获得 `Move` 资格，框选含建筑时 MUST 只为可移动单位生成 `Move`。验证：`cargo check --workspace`、C13 既有目标池 / 效果链专项回归不退化、R1 相关回归全绿。

## 4. 跨类别反例元断言与词面全集回归（D3）

- [x] 4.1 在 `crates/w3-core/tests/ability_area_wave_targeting.rs`（或新增专项文件）补每个碰撞组逐一「注入 A 类位不触发 B 类判据」的元断言（`bit55 air/self`、`bit63 allies/stru`、`bit44 mech/nonhero/notself`、`bit13 friend/neut`、`bit0 nonancient/player`），并补规范词表与 content 逐词稳定位一致、别名归一、词面全集覆盖（`vuln` / `invu` / `aliv` / `debr` / `terr` / `ward` / `tree` / `dead` 等）、`defs_hash` 随 `targs_mask` 规范值变化而变（ADR 0004 内容身份）。验证：新增 ≥4 项通过、含形态①测试内反例元断言 + 元断言防退化。
- [x] 4.2 专项回归补 golden hash 两次实跑一致、双实例逐帧 `compute_state_hash()` / `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`、两消费点判据一致、建筑不可移动反例、中性夹具逐字节回落 C13 链；三版本号仍 24、四处同步不变、ADR 0005 canonical 线格式不变。验证：C13 专项回归不退化、`cargo test -p w3-core --test determinism` 纳入 5.1 重跑。

## 5. VM 全量验收与反向验证

- [x] 5.1 Debian13 VM：`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`（涉及确定性代码 MUST 重跑）、`cargo fmt --all` 后 `cargo fmt --all -- --check`、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_code_budget.py` / `check_porting_docs.py`、`openspec validate --specs`；复核三版本号仍 24、四处同步不变、`defs_hash` / `content_hash` / golden hash 两次实跑**如实重取**（不沿用 C13 的 `0xaf2ac97d2437a5dc`、不声称逐字节不变），中性夹具逐字节回落 C13 链。验证：VM 全绿、输出留档 `decision-memo.md`「## 验证记录（apply 收尾占位）」。
- [x] 5.2 **形态①「改坏验红」A-B 双证据**：在 VM 刻意改坏被测代码（把 `targs_word_bit` 改回 FNV 折叠、把 `admits` 改成恒真、把别名归一改成不 lowercase），跑 2.3 / 4.1 / 4.2 专项回归得到 `FAILED`，恢复后全绿；与「测试内反例元断言」共同构成 `CODEBUDDY.md §5` 双证据，命令输出回填 `decision-memo.md`。验证：`decision-memo.md` 登记 A-B 输出与 §5 形态①结论、由 `critic` 清单第 11 项③复核。

## 6. 文档与规格同步

- [x] 6.1 **规则文档同步核对**：按 `WC3-MELEE-RULES.md §14` 第 5 条在 `decision-memo.md` 的「## 规则文档同步」小节给出结论，就地更新 §15 变更记录与附录「规则 → 实现覆盖对照」R6 行末列，同步 `docs/decisions/0002-determinism.md` 复核记录与 `docs/roadmap/1.0-gameplay-milestones.md` §8；实现状态仍按三态判定为「部分落地」、不升级，不改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量。验证：`openspec validate --specs`、`check_encoding.py` 通过。
- [x] 6.2 **移植文档同步**（文档类别：details / comparison / 索引 / reports；front matter `status` / `owner` / `token=openwar3` / `updated: 2026-12-26`；登记位置 `docs/porting/00-索引.md` 最近条目与 `docs/porting/reports/00-索引.md` 第 20 条，顺延 C13 第 19 条）：tasks 全勾之后、归档之前由 `port-doc-syncer` 按 token 就地刷新 `docs/porting/openwar3/details/01-技能语义注册表与分派.md`、`docs/porting/comparison/06-技能系统本项目与openwar3对照.md` 的锚与「规范词表 / 别名归一 / 无碰撞目标允许判据 / 内容身份重取」结论，四份索引 `updated` 与 reports 索引同步（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。验证：`python tools/scripts/check_porting_docs.py` `violations=0`。
- [x] 6.3 归档前核对资产与法律边界：`git ls-files` 无暴雪资产 / MPQ 派生数值真值表 / 导出数据目录入库、`NOTICE.md` 登记来源与许可证；`critic` 代码门（全清单）复核参考对照、规则文档同步、考古锚边界与 §5 反向验证双证据；真窗口人工验收 / CI 双平台归人工或 VM、不标通过。验证：资产扫描与代码门报告通过（CI 双平台与真窗口人工验收归人工或 VM、不代签）。

## Workflow follow-up

- 归档时把 `ability-system` 的 ADDED delta 合并进主 spec，并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成（提交信息描述中文），`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行。
