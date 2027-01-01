# 决策纪要 — referee-milestone-closure（总纲 §2.10）

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 用户 2027-01-01 本会话明确指令「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，方向为裁判位 + 2 个令人发狂电脑 + EI 地图 + 双 AI 随机种族；本批以该指令为明确方向拍板记载，不拿沉默当授权 | 伞总纲 `decision-memo.md` P1 / C1；`CODEBUDDY.md §8 / §9` |
| C2 | 三版本号 29→30 全套（`PROTOCOL_VERSION` / `SNAPSHOT_VERSION` / `SIM_VERSION`）、旧版本显式拒绝、golden hash 连跑两次实跑重取、反向验证改坏验红，统一由子 change 2 承接 | `CODEBUDDY.md §5`；伞总纲 `design.md` D2；`tasks.md` §2.2 |
| C3 | AI 决策落在 `w3-core` 既有 `run_ai` 各端重算接缝，MUST NOT 注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判只读 | `openspec/specs/ai-player-lockstep/spec.md:7-20`；`WC3-MELEE-RULES.md` §0.3 T5 / `R12.7` |
| C4 | 新增权威状态字段 MUST 四处同步（FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批 bump 30）/ 恢复 / `AiState::first_difference()` 独立诊断名） | `CODEBUDDY.md §5`；`crates/w3-core/src/gameplay.rs:1800-1832`；`crates/w3-core/src/snapshot.rs:147-153,288` |
| C5 | 参考优先级 `openwar3`（MIT，`f66d2830`）高于 `W3AndroidEngine`（AGPLv3，`99a61a06`）；业务规则唯一权威仍是 `WC3-MELEE-RULES.md`，数值真值按 ADR 0004 运行时读本机导出表 | `docs/references/UPSTREAM.md:98,103,122-128`；本 change `design.md`「## 参考项目对照」 |
| C6 | 全部子 change 归档 + 总纲 tasks 全勾 + EI 实跑证据 + 人工清单由人工 / VM 给结论后才归档伞 change | `CODEBUDDY.md §9 / §10`；伞总纲 `specs/ai-player-lockstep/spec.md` 归档条件 Scenario；`decision-memo.md` C6 |
| C7 | 三类文档同步结论逐批齐全、就地更新且编号不重排；`docs/porting/**` 与 `docs/analysis/**` 属推导层、非权威 | `CODEBUDDY.md §9`；`docs/porting/00-索引.md`；`docs/analysis/00-索引.md`；`docs/INDEX.md` |
| C8 | `WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记，CPU 回归不冒充已人工验收 | `docs/references/WC3-MELEE-RULES.md` §14 第 5 条 / §13.7；`CODEBUDDY.md §10` |

## 拍板决策

- **P1 汇总验收十个子 change 后才归档伞 change**（锚：伞总纲 `tasks.md` §2.10 / §3 / `proposal.md` 归档条件；`design.md` D5；用户 2027-01-01 本会话方向拍板记载）：逐项核对归档状态 / 主 specs 合并 / 总纲 tasks 全勾 / 双 AI CPU 回归 / `determinism` / 三个知识库门禁 / `verify_all.py`，MUST NOT 以本 change 自身一条回归或一句「已完成」冒充完成。**被否备选**：① 只写一条回归就 Complete → 否，用户此前已明确纠正过该定位；② 提前归档 → 否，与「直到做完为止」不符；③ AI 代签人工验收 → 否，`CODEBUDDY.md §10`。
- **P2 三类文档同步收口与人工边界**（锚：伞总纲 `tasks.md` §2.10 / §3 / `proposal.md` 归档条件；`design.md` D5；用户 2027-01-01 本会话方向拍板记载）：收口期 MUST 由对应 owner 完成 `WC3-MELEE-RULES.md` §15 / 附录覆盖对照、`docs/porting/**`、`docs/analysis/**`、`docs/INDEX.md` 逐文件登记（就地更新、编号不重排）；真窗口 / CI 双平台 / 双平台 golden hash / macOS / ARM64 / 其它 rustc 一律「待人工 / 待 VM」。**被否备选**：把参考对照结论写进权威层覆盖 ADR / 主 specs → 否，推导层非权威。

## 被否方向台账

- **只写一条回归就 Complete / 提前归档伞 change**：否，用户此前已明确纠正过该定位且与「直到做完为止」不符；若前提后续变化 MUST 整体重估，不沿用旧否决。
- **重排既有编号或改写历史归档件**：否，`docs/porting/00-索引.md` 就地更新、编号不重排；归档历史快照按 Q10 先例零改动；若前提后续变化 MUST 整体重估，不沿用旧否决。

## 待确认项

- **【待确认】参考缺口（不臆造、不冒充用户已确认）**：`WC3-MELEE-RULES.md:393` 明确 C 类架构项参考项目不能核实、`UPSTREAM.md:114` 要求登记并回人拍板；本批的裁判位 / 零真人 / 随机种族 roll / 权威态版本口径无现成 `R-x.y` 条文，按总纲 D1–D5 与本轮用户方向拍板承接，未决细节留后续子 change 与人工拍板。
- **【待确认】数值真值 `[待核]`**：三档倍率 / 波次帧 / 四族阈值按 ADR 0004 运行时注入，由 `content-owner` + 人工以本机合法导出表核对后给结论，AI 不代签。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律待人工 / VM；EI 实跑一局与 `WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- **已同步（收口期结论，本 change 例外、不适用「无需同步」豁免）**：由 `docs-owner` 按 `WC3-MELEE-RULES.md` §14 第 5 条与 `CODEBUDDY.md §9`「规则文档同步」正式规则落盘 —— `docs/references/WC3-MELEE-RULES.md` §15 追加「2027-01-01 裁判观战 / 双 AI 席位 / 随机种族 / 房间难度批次规则文档同步收口」行、附录「规则 → 实现覆盖对照」R10 / R12 行末列追加本批实现状态登记；`docs/roadmap/1.0-gameplay-milestones.md` §8 追加历期登记；`CODEBUDDY.md §5` 就地更新 `SNAPSHOT_VERSION` 29→30；`docs/INDEX.md` 逐文件登记。只追加实现状态、不改 `R-x.y` 条文正文 / `S1`–`S6` / `N1`–`N6` / §13.7 现状 / 参考项目数量（仍五个）；实现状态仍按附录三态判定「部分落地」、**不升级**，`R12.7` 覆盖判定升级属人工拍板、未升级如实登记，CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。结论由 `tools/scripts/verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核。

## 移植文档同步

- **已同步（收口期结论）**：由 `port-doc-syncer` 按上游 token（`openwar3` / `vera20k`）就地刷新 `docs/porting/**` —— 新增 `docs/porting/openwar3/details/03-开局席位难度与随机种族派生.md`、`docs/porting/vera20k/details/01-观战只读席与会话元数据已解析值.md`、`docs/porting/comparison/08-裁判观战双AI开局本项目落地对照.md`，并就地把 details 条目 / 最近 `00-索引.md` 登记 / 对照表刷新进 `docs/porting/00-索引.md` 及各分组 `00-索引.md`（九段结构、front matter、编号不重排、不跨 token 堆放、锚按固定提交）。`python tools/scripts/check_porting_docs.py` → `Porting docs OK`（skeleton_ready=true files=29 violations=0 selftest=ok）；按 `openspec/config.yaml` 的 `rules.tasks` 契约与 `critic` 复核结论真伪，不拿沉默当已同步、不把推导层结论写成权威事实。

## 源码分析同步

- **已同步（收口期结论）**：由 `analysis-doc-syncer` 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射就地回写受影响分组（`core/` / `net/` / `client/` / `crosscutting/`）七段结构篇目与分组 `00-索引.md` 登记 —— 新增 `docs/analysis/core/20-多目标AI权威态与稳定席位序编排.md`、`docs/analysis/net/03-裁判观战席位与双AI开局批.md`、`docs/analysis/client/08-随机种族与裁判只读启动.md`、`docs/analysis/crosscutting/05-裁判双AI里程碑跨crate契约.md`，并就地更新既有篇目与 `docs/INDEX.md` 逐文件登记 /「改名 / 重定向表」（编号不重排、锚行号由实测取得）。`python tools/scripts/check_analysis_docs.py` → `Analysis docs OK`（skeleton_ready=true files=49 violations=0 selftest=ok）；`verify_all.py::analysis_doc_sync_check()` 做结构门禁、结论真伪由 `critic` 复核。

## 规格门

- status: approved
- fingerprint: 1499b798abe17119084a5895c164179802d0fd24437dc552455a73eccc6a9705
- approved_by: 用户（2027-01-01 本会话明确指令「按上一轮的方式新建总 change 开始实现，不要停，直到做完为止」，以本轮指令为明确方向拍板记载；子 change 按总纲对应项成文）
- date: 2027-01-01
- reason: 用户本轮指令为明确方向拍板记载、不拿沉默当授权；`reference-researcher` 的 T1 / T4 / T5 / T6 / T7 参考对照报告结论（含 K4 更正「有机制锚、仅算法属参考缺口」与逐锚补锚）落进 `design.md`「## 参考项目对照」；子 change 实施与人工验收仍待后续批次，规格锁定由 `verify_all.py` 机械校验。

## 验证记录

- **Debian13 VM 实施批次实测（2027-01-01）**：`cargo fmt --all` 后 `cargo fmt --all -- --check` OK；`cargo test --workspace --no-fail-fast` EXIT=0（169 套件全绿）、`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`python3 tools/scripts/verify_all.py` → `Verification OK`（编码 / 代码预算 / 源码约定 / 提交信息 / cargo fmt / cargo test / openspec validate --all / 资产扫描 / 三个知识库门禁 / 决策纪要 / 规格门 / 规则文档同步 / 源码分析同步）；三版本号 29→30 全套、golden hash 重取 `0xe9778c94635978a1`、A-B 改坏验红与形态①反例元断言证据由 `sim-owner` 给出。**EI 地图实跑**：`lan_smoke.py --windows 0 --map-dir local_data/maps/echoisles --defs-dir local_data/tables --computer-difficulty insane --computer-race random` → `shape=referee_dual_ai`、`observer joined: token=0 seat=0`、`start_game: joined=0 expected=0`、`referee observer bound: seat=0 human_count=0 scope=read_only`、`ai difficulty injection: difficulty=Some(Insane)`、`races=[Undead, NightElf]`（随机种族冻结 seed 派生）、`melee frame zero sealed: human_count=0 digest=0xe90148facc479f5c`、`window created: 1920x1080`、`opening binding audit passed`，无 panic / `[error]`。
- **成文期**：`openspec instructions` 四个 artifact 已取模板与规则；`openspec validate referee-milestone-closure` → valid；`python tools/scripts/verify_all.py --fingerprint referee-milestone-closure` 实算指纹回填「## 规格门」；UTF-8 无 BOM / LF / 末尾换行由 `python tools/scripts/check_encoding.py` 校验。
- **如实登记**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签（`CODEBUDDY.md §10`）；CPU 回归不冒充「规则已完整实现 / 已人工验收」。
