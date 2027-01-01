# 决策纪要 — ai-difficulty-behavior

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 9 项承接三档差异与四族策略，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | 现有难度 / INSANE 规则表只存中性形状 | `crates/w3-core/src/ai_difficulty_rules.rs`；`crates/w3-core/src/ai_insane_rules.rs` |
| C3 | 三档分账与经典四族主参考的固定提交锚 | `openwar3/docs/melee-ai.md:221-266`；`openwar3/src/ai/{human,orc,elf,undead}.ts`（`f66d2830`）；`UPSTREAM.md:101,122-128` |
| C4 | 迷雾是按玩家视角分槽的权威态、数值真值 ADR 0004 运行时注入 | `WC3-MELEE-RULES.md:59,231,380`；`docs/references/UPSTREAM.md:88` |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 9 项做三档差异与四族查表**（锚：总纲 `proposal.md` 子 change 9、`openwar3/docs/melee-ai.md:221-266`）：脚本守卫 + 只读引擎特权分层。被否：单一难度滑块；冻结倍率；用 `PlusProfile` 数值冒充经典真值。
- **P2 `bypassFog` 只作只读知识门**（锚：`WC3-MELEE-RULES.md:59,231`）：被否：`bypassFog` 改写迷雾网格或改变矿点枯竭时程。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】数值真值 `[待核]`**：三档倍率 / 首波延迟 / 波间隔 / 四族阈值由 `content-owner` + 人工用本机合法导出表核对后换算整数帧、按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **结论（实施 / 收口批次）：需要同步，已同步。** 本批是实施完成、触及玩法实现（非纯成文）；已由 `docs-owner` 在 `docs/references/WC3-MELEE-RULES.md` 追加 §15 变更记录，并在附录「规则 → 实现覆盖对照」R4 / R10 / R12 三行末列就地登记「部分落地」进展（依据：`CODEBUDDY.md §9` 玩法 change 收尾、`WC3-MELEE-RULES.md` §14 第 5 条）。
- 内容口径：三态不升级、不重排编号、未改既有行口径；`verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁通过，`critic` 清单第 13 项做内容层复核，不把规则编号引用冒充已实现、CPU 回归不冒充「规则已完整实现 / 已人工验收」。

## 移植文档同步

- **结论（实施 / 收口批次）：已触及、已同步。** 已由 `port-doc-syncer` 按上游 token `openwar3`（固定提交 `f66d2830`，MIT，`docs/references/UPSTREAM.md:15`，矩阵 T4 主参考 + T7）落盘 `docs/porting/openwar3/details/11-三档难度分层与只读知识门.md`（318 行，九段结构 + 6 张 mermaid + 逐锚说明表）。
- 就地更新：`docs/porting/openwar3/00-索引.md`（篇目表 `| 11 |` 行 + 最近索引登记段）、`docs/porting/00-索引.md`、`docs/porting/comparison/00-索引.md`、`docs/porting/reports/00-索引.md` 四份索引；`docs/INDEX.md:72` 由 `docs-owner` 补第 11 篇逐文件登记。就地更新、编号不重排、不跨 token 堆放，归档前由 `port-doc-syncer` 按 token 完成同步（对应 `tasks.md` 3.3）。
- 门禁结论：`python tools/scripts/check_porting_docs.py` → `files=37 violations=0 selftest=ok`、`Porting docs OK`；`python tools/scripts/check_encoding.py` 1741 文件全过；`index_orphan` / `porting_index_orphan` 均为 0，37 处唯一上游锚 / 13 个上游文件 `bad=0`。
- `docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`，不把推导层结论写成权威事实。

## 源码分析同步

- **结论（实施 / 收口批次）：已触及 `crates/**` 实现、已同步。** 已由 `analysis-doc-syncer` 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射同步 23 个 `docs/analysis/**` 文件：`core/18-AI形状表与决策编排.md` 主刷新三档 `DifficultyLayer` / `SCRIPT_GUARD_RULES` / `capability_allowed` / `filter_guarded_commands`、四族 `census_race_code`→`race_profile` 精确查表、`0xA4` 尾段 / DEPOSIT 一次入账、`bypassFog` 两问知识门、波次帧注入优先、33/33/33 与 golden hash 沿用；其余 13 篇纯锚平移 / `updated`，3 分组索引 + 总索引就地登记，无新增 / 改名 / 移出篇目。
- 门禁结论：`python tools/scripts/check_analysis_docs.py` → `files=49 violations=0 selftest=ok`、19 项 selftest 缺陷态反向验证全过；`verify_all.py::analysis_doc_sync_check()` 对本小节做「存在且非空」的结构门禁通过，结论真伪由 `critic` 复核，锚行号由实测取得、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 73c32ed9ff6c933bda8aaa3b46b50c7e69aa0f863c205901fca33429b125e221
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 9 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-difficulty-behavior` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-difficulty-behavior` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **实施 / 收口（VM `/srv/rust_dazhang`）**：`python3 tools/scripts/verify_all.py` → `Verification OK`；`cargo test -p w3-core --lib` 170 passed、`cargo test -p w3-core --test determinism` 35 passed、`cargo test -p w3-core --test ai_difficulty_behavior` 6 passed、`cargo fmt --all -- --check` 通过。
- **本机只读门禁**：宿主机 `check_encoding.py` / `check_source_conventions.py` / `check_porting_docs.py` / `check_analysis_docs.py` 全绿。
- **形态①反向验证（A-B 改坏验红）**：由 `sim-owner` 对「注入 0 档回落到语义表占位」实测 —— 临时删 `.filter` 后新测试 `FAILED reason=zero_injection_is_not_truth`、恢复后全绿，缺陷态未留存；按 `CODEBUDDY.md §5` 由 `critic` 清单第 11 项③ 复核。
- **如实登记（实施 / 收口批次）**：真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。

## 已知限制

- **已知限制 1（底稿锚偏差，已就地订正、四件套不改）**：`design.md:53` 的 K2 底稿把 `openwar3/src/ai/index.ts:6-9` 标为 `AI_SCRIPT_RACES`；固定提交实测 `:6-9` 是四族脚本的四个 `import`，`AI_SCRIPT_RACES` 实为 `:72-77`、`SCRIPTS` 为 `:60-65`。四件套已锁定不改（改 `design.md` 会解锁规格门），移植新篇与索引已用准确锚 `index.ts:6-9,60-65,67-77,131-158`，`crates/w3-core/src/ai_difficulty_behavior.rs:8` 模块注释已就地订正为 `:60-65,72-77`。
- **已知限制 2（陈旧版本号口径，登记为已知限制、四件套不改）**：`design.md:60` / `proposal.md:26` 残留「30→31」陈旧版本号口径；本子 change 实际沿用 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` = 33/33/33 与 golden hash `0x005cec7bd6a5ed81`、不 bump。四件套已锁定不改，登记为已知限制、不解锁规格门。
- **已知限制 3（导出表参考缺口，不臆造导出列）**：本机合法导出表已核无 AI 难度倍率 / 首波延迟 / 波间隔列（`Misc/MechanismValues.yaml` 唯一键 `damage_matrix`；`docs/references/EXPORT-YAML-SCHEMA.md:104-105` 已补登既有 `damage_matrix` 事实、不新增 AI 难度列），三档倍率 / 波次帧仍 `[待核]`、按 ADR 0004 运行时注入，属参考缺口、不冻结编译期常量、不臆造导出列（消项口径见「待确认项」）。
