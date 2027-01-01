# 决策纪要 — ai-build-placement-authority

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 2 项承接命令面与协议、③权威态；总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2、`design.md`「子 change 序列的参考矩阵映射」；`CODEBUDDY.md §8 / §9` |
| C2 | 按 ADR 0005 §3 只追加 tag、旧版 `VersionMismatch` 明确拒绝、无兼容垫片；`GameplayTrain` 仅 3 字段 + `reserved 4 to 8` 且 MUST NOT 扩字段，命令面改为新增 `GameplayBuild` message 与 `GameplayCommand.oneof` tag 65（既有 tag 4–13 / 33–64 与 `reserved 14 to 32` 全不动），联动五处映射与 `PROTOCOL_VERSION` 30→31 | `crates/w3-net/src/proto/w3net.proto:300-346,355-360`；`crates/w3-core/src/gameplay.rs:2253,2573,2575`；`crates/w3-core/src/sim_match_world.rs:511`；`crates/w3-net/src/packet.rs:148`；`crates/w3-net/src/error.rs:18`；`docs/decisions/0005-protobuf-payload.md` §3；矩阵 `docs/references/UPSTREAM.md:103`（T6） |
| C3 | 新增权威态 MUST 四处同步、三版本号按实施时权威值递增一次（首批 30→31）、golden hash 重取、反向验红 | `CODEBUDDY.md:50-56`；`crates/w3-core/src/snapshot.rs:310-311`；`crates/w3-core/tests/determinism.rs` |
| C4 | 互补口径与 host 权威侧命令注入不借鉴 | `crates/w3-core/src/sim_match_world.rs:1553-1568,1657-1698`；`openwar3/src/ai/aiPlayer.ts:68,1382`（`f66d2830`）；`docs/references/WC3-MELEE-RULES.md:61,253` |
| C5 | **实施期方案对齐修订（2027-01-01 lead 拍板；2027-01-02 依据订正 + R5 重估）**：不扩 `Train` 的理由是 `GameplayCommandKind::Train` 构造点成文期 87 处、实施期复跑 89 处，横跨多 crate 与夹具，扩字段会让全 workspace 编译失败；成文期「`sim-owner` / `net-owner` 不可写夹具」前提本批已翻转（两 owner 均落地代码），但按 R5 自订口径整体重估后否决结论与方案均不变（见「## 被否方向台账」R5 重估留痕）；改为新变体后核心 requirement（带坐标的建筑放置命令面、只追加 tag、旧版明确拒绝、无兼容垫片、ADR 0005 §3 canonical）与 `R12.7` / §0.3 T5 互补口径（只替换 `run_decision_pass` 形状表回落、`run_jass_ai` 仍优先、不新增第二决策源、AI 决策不进联机帧流）全部不变 | `grep -rn "GameplayCommandKind::Train" crates/ \| wc -l` = 89（2027-01-02 复跑命令输出锚；成文期 87）；`crates/w3-net/src/proto/w3net.proto:300-346,355-360`（成文期 HEAD 基线锚）；`crates/w3-core/src/gameplay.rs:2573`（成文期最大 kind code 42）；`crates/w3-core/src/ai_decision_pass.rs`；`crates/w3-core/src/sim_match_world.rs:1553-1568,1657-1698`；`docs/references/WC3-MELEE-RULES.md:61,253`；lead 2027-01-01 任务消息（实施期方案对齐修订拍板）、`critic` 2027-01-02 代码门 residual |

## 拍板决策（含被否备选与理由）

- **P1 按序列第 2 项做建筑放置命令面 + 施工进度权威态**（锚：总纲 `proposal.md` 子 change 2、正式参考对照报告要点 4）：新增 `GameplayBuild` message 与 `GameplayCommand.oneof` tag 65（kind code 43、只追加 tag、`reserved 14 to 32` 保留）、旧版 `VersionMismatch` 明确拒绝、四处同步、30→31 首批递增。被否：扩 `GameplayTrain` 字段（成文期 87 / 实施期 89 处构造点跨 crate 与夹具、扩字段全 workspace 编译失败，见 P3 / C5 与 R5 重估留痕）；旧版兼容垫片（ADR 0005）；施工进度放表现层（ADR 0002）；host 权威侧命令注入（§0.3 T5）。
- **P2 建筑未完工不得产兵**（锚：`WC3-MELEE-RULES.md:145` `R4.1`；`openwar3/src/sim/world.ts:1424`）：被否：完工瞬间直接生成实体、不记录占位（会重现坐标堆积）。
- **P3 实施期方案对齐修订记录（2027-01-01，lead 拍板）**：命令面形态由「`GameplayTrain` tag 9 起追加字段」改为「新增 `GameplayCommandKind::Build { worker, unit_def, cell_x, cell_y }`（kind code 43）+ `message GameplayBuild` + `GameplayCommand.oneof` tag 65 + `payload.rs` 双向映射 + `PROTOCOL_VERSION` 30→31」；核心 requirement 不变（带坐标的建筑放置命令面、只追加 tag、旧版 `VersionMismatch` 明确拒绝、无兼容垫片、ADR 0005 §3 canonical），`R12.7` / §0.3 T5 互补口径不变（不新增第二决策源、不改 JASS 脚本解释形态、AI 决策仍不进联机帧流）。被否备选：扩 `Train` 字段（成文期 87 / 实施期 89 处构造点跨多 crate 与夹具，全 workspace 编译失败；成文期「两 owner 不可写」前提本批已翻转，2027-01-02 已按 R5 自订口径整体重估、否决结论不变）；复用旧 tag 语义（破坏旧版）；兼容垫片（ADR 0005 明确拒绝）。锚：C5 的 87 命令输出锚与 `crates/` 自查锚、lead 2027-01-01 实施期方案对齐修订拍板消息、`openspec/changes/ai-build-placement-authority/design.md` D1。总纲「协议 bump 判定」待确认项即由本决策核销（形态二选一由各子 change 规格门拍板），其余 10 个子 change 四件套不动。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。
- **R5 扩 `GameplayTrain` 字段（tag 9 起）承载坐标**：否，`GameplayCommandKind::Train` 构造点成文期 87 处、实施期复跑 89 处，跨多 crate 与夹具，扩字段会让全 workspace 编译失败；lead 2027-01-01 实施期方案对齐修订改取 `GameplayBuild` 新变体（见 P3 / C5）。成文期「`sim-owner` / `net-owner` 不可写夹具」前提本批已翻转，已按自订口径「前提变化 MUST 整体重估、不沿用旧否决」执行重估（留痕见下条），只订正依据数字与可写范围前提，不改方案。
- **R5 重估留痕（2027-01-02，`critic` 代码门 residual）**：① 事实复跑 `grep -rn "GameplayCommandKind::Train" crates/ | wc -l` = 89（成文期 87），构造点过多且跨 crate / 夹具的前提仍成立，直接扩 `Train` 字段仍会让全 workspace 编译失败；② 可写范围前提已翻转（`sim-owner` / `net-owner` 本批均落地代码），但 R5 否决依据的核心是构造点数量与编译破坏面、不是「不可写」，重估后否决「扩 `Train` 字段」与备选「复用旧 tag」「兼容垫片」的结论不变；③ 方案不变——`GameplayBuild` 变体（kind code 43 / `GameplayCommand.oneof` tag 65 / `reserved 14 to 32` 保留 / `PROTOCOL_VERSION` 30→31 / 旧版 `VersionMismatch` 明确拒绝），核心 requirement 与 `R12.7` / §0.3 T5 互补口径不变，四件套与规格门指纹 `c536c5df…` 未解锁；④ 本条只订正 `decision-memo.md` 依据与前提，方案对齐修订由 lead 拍板、`critic` 局部复审后补的结论不变。锚：2027-01-02 命令输出、`crates/w3-net/src/proto/w3net.proto`（实施后 `GameplayBuild build = 65;`）、`crates/w3-net/src/packet.rs:155`（`PROTOCOL_VERSION` 31）、`crates/w3-core/src/gameplay.rs:2220`（实施后 `Build` 变体）、`crates/w3-core/src/gameplay_command_hash.rs:315-321`（实施后 `write_u8(43)`）、`crates/w3-core/src/building_placement.rs`、本 memo C5 / P3。

## 待确认项（如实标注，不冒充已拍板）

- **【已核销】协议 bump 判定**：扩 `Train` 坐标 vs 新 `Build` 变体二选一已由 lead 2027-01-01 实施期方案对齐修订拍板取「新增 `GameplayBuild` 变体与 oneof tag 65」，记入 P3 / C5；参考项目无本项目契约答案（正式报告「四、参考缺口」②），未静默选定、未臆造参考结论。
- **【待确认】数值真值 `[待核]`**：放置点半径 / 施工帧数 / 造价前置由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **已同步（2027-01-02 实施收尾，按 §14 第 2 / 5 条）**：`docs-owner` 在附录「规则 → 实现覆盖对照」R4 行（`:406`）与 R12 行（`:415`）末列就地补 2027-01-02 实现覆盖进展登记（R4.1 施工权威态 / 建筑未完工不得产兵承接，R12 AI 决策面 / 联机命令面承接），§15 追加 2027-01-02 条目（`:568`，条目内明确「R4 / R12 两行末列均已就地登记」）；规则条文与 `R-x.y` 编号未变、三态判定仍「部分落地」不升级、`S1`–`S6` / `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量五个不动、M6 已拍板 JASS 形态未改。锚：`docs/references/WC3-MELEE-RULES.md:406,415,568`；`verify_all.py::rule_doc_sync_check()` 结构门禁 True、`critic` 清单第 13 项做内容层复核。诚实边界：只登记实现覆盖进展、CPU 回归 / 命令面接线 / 权威态四处同步 MUST NOT 冒充「规则已完整实现 / 已人工验收」，放置点半径 / 施工帧数 / 造价前置数值仍 `[待核]`（按 ADR 0004 由 `content-owner` + 人工用本机合法导出表核对后运行时注入、不冻结编译期常量），真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）。

## 移植文档同步

- **已同步（2027-01-01 落盘、2027-01-02 收口登记；按 `tasks.md` §3.3）**：`port-doc-syncer` 按上游 token `openwar3`（矩阵 `docs/references/UPSTREAM.md:15`、固定提交 `f66d2830`）新增唯一篇目 `docs/porting/openwar3/details/04-建筑放置与施工状态.md`（front matter `status: 在写` / `owner: port-doc-syncer` / `token: openwar3` / `updated: 2027-01-01`，九段结构 + 6 张 mermaid 图 + 6 张逐锚说明表，取 03 之后空号 04、01–03 零删改不重编号）；46 个唯一 `openwar3/<path>:<行号>` 锚由 `git show f66d2830:<path> | nl -ba` 实测 46/46 可打开（bad=0），K1 `placeStructure` 选工人 / 选址 / 一次一处、K2 `BuildingState` / `WorkerState` / `buildPending` 字段形状作参照，`:1382` 的 `c: "build"` host 权威侧命令注入与 `tick(dt)` 秒制明确不借鉴。就地更新 / 最近索引登记：`docs/porting/openwar3/00-索引.md`（篇目表 04 行 + 最近索引登记段）、`docs/porting/00-索引.md`（目录清单三行 + 收尾段）、`docs/porting/vera20k/00-索引.md`（K3 版本拒绝对照，复用既有已核锚）、`docs/porting/warsmash/00-索引.md`（K4 T4 补充边界，AGPLv3 只借语义、优先级低于 `openwar3`）、`docs/porting/comparison/00-索引.md`（本轮对照登记顺延、不新增对照篇目）、`docs/porting/reports/00-索引.md`（第 42 条顺延）；`docs/INDEX.md:72` L3（openwar3）逐文件登记由 `docs-owner` 同步，`index_orphan` / `porting_index_orphan` 已消项。门禁：`python tools/scripts/check_porting_docs.py` → `skeleton_ready=true files=30 violations=0 selftest=ok`（`--selftest` `cases=29 failed=0`）、`python tools/scripts/check_encoding.py` → `Encoding check OK: 1707 text files checked`、`git diff --check -- docs/porting/` 干净。边界：`docs/porting/**` 属 `docs/INDEX.md` 的 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；参考项目只读不复制代码（`W3AndroidEngine` AGPLv3 仅语义、优先级低于 `openwar3` MIT），不把推导层结论写成权威事实、不把 `R-x.y` 编号引用冒充已实现。

## 源码分析同步

- **已同步（2027-01-02 实施收尾；按 `F:` owner 映射与七段结构口径）**：本批实施触及 `crates/w3-core/` / `crates/w3-net/` / `crates/w3-relay/` 等，由 `analysis-doc-syncer` 就地重定位 7 篇共 27 条越界锚（`docs/analysis/core/12-状态哈希与快照结构.md`、`16-AI难度语义与冻结定义注入.md`、`17-AI难度日程与-run_ai-接缝.md`、`19-三档AI确定性契约与模块外置.md`、`20-多目标AI权威态与稳定席位序编排.md`、`docs/analysis/crosscutting/01-权威状态四处同步与版本号.md`、`05-裁判双AI里程碑跨crate契约.md`）：旧 `crates/w3-core/src/gameplay.rs:2799/2800/2801/2853/2863` → 实施后新符号行 2533-2536 / 2532 / 2593 等；front matter / mermaid 围栏 / 逐锚说明表同步回查、就地更新不重排编号，分组索引与 `docs/INDEX.md` 逐文件登记已回查。门禁：`python tools/scripts/check_analysis_docs.py` → `skeleton_ready=true files=49 violations=0 selftest=ok`（`--selftest` `cases=19 failed=0`）、`verify_all.py::analysis_doc_sync_check()` 结构门禁 True（结论真伪由 `critic` 复核）。边界：`docs/analysis/**` 属 `docs/INDEX.md` 的 L3' 推导层、非权威，与 `docs/porting/**` 的上游考古互不替代；锚重定位只恢复可打开性，不冒充新实现、不冒充「规则已完整实现 / 已人工验收」，人工清单仍按「待人工 / 待 VM」如实标注。

## 规格门

- status: approved
- fingerprint: c536c5df082f9963647eef8049a6667304e7ca7163c3fa956539adf0e9e2720a
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 2 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文；**本轮实施期方案对齐修订由 lead 2027-01-01 拍板**（命令面形态由扩 `GameplayTrain` 改为新增 `GameplayBuild` 变体 / oneof tag 65，核心 requirement 不变），按 §8 四份一起动、重算指纹回填。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。**修订记录（2027-01-01）**：实证 `GameplayCommandKind::Train` 在 `crates/` 有 87 处构造点、直接扩字段会让全 workspace 编译失败，lead 拍板方案对齐修订；四件套按 `CODEBUDDY.md §8` 同步回查并一起更新（proposal Impact / What Changes、specs 首条 requirement 与 Scenario、design D1 / D2 /「## 参考项目对照」、tasks §2.1），`decision-memo.md` 增 C5 / P3 / R5 与已核销项；本轮规格门修订由 lead 拍板，`critic` 只针对该修订的局部复审随后补（总纲两轮复审已用满），不拿沉默当授权。

## 验证记录

- **成文**：`openspec validate ai-build-placement-authority` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-build-placement-authority` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；单项 cargo 结果与完整 `verify_all.py` 结论由实施 / 收口批次在 VM 侧回传（见下条），本 agent 在宿主机未重跑 cargo / 完整门禁。
- **实施期方案对齐修订（2027-01-01）**：四件套按 `CODEBUDDY.md §8` 同步回查一起更新、指纹重算回填；`openspec validate ai-build-placement-authority --strict` 与 `openspec validate --all` 均 valid（为过 strict，把线格式细节从首条 requirement 移入「放置命令与协议联动」Scenario、requirement 481 字符），`python tools/scripts/check_encoding.py` OK，`verify_all.py` 的 `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` 四项全 True；五份文件 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格。本批只改 `openspec/changes/ai-build-placement-authority/`，不写 Rust / docs / 工具脚本、不提交、不归档、不执行远端同步；`critic` 局部复审随后补。
- **成文期锚漂移如实登记（2027-01-02）**：成文期 HEAD 基线 `crates/` 行号锚在实施后已漂移，实施后权威值以 `proto` / `packet.rs` / `payload.rs` 的 31 / tag 65 / kind code 43 为准，`design.md:57` 已登记「HEAD 基线」口径，不冒充这些行号锚仍可打开（本批不改四件套、不解锁规格门）。
- **实施 / 收口证据（2027-01-02，team-lead 转达的 Debian13 VM 输出，本 agent 在宿主机未重跑 cargo）**：`cargo fmt --all -- --check` EXIT=0；`cargo test --workspace` EXIT=0；`cargo test -p w3-core --test determinism -- --nocapture` 35 passed；`cargo test -p w3-core --lib` 145 passed；`--test build_placement_authority` 6 passed；`cargo test -p w3-net` 162 passed；`cargo test -p w3-relay` 全绿。三版本号 31 / 31 / 31，golden hash `0xcdff33aa71fa0e61` 两次实跑重取（Debian13 VM / rustc 1.101.0 / x86_64），分层哈希链基线 `0xe1964f09f062840a`；A-B 改坏验红：移除 `self.building_placements.hash(hasher);` 后 `reverse_validation_four_sync_and_old_version_are_red_on_defect` 与分层基线同时 FAILED、恢复后全绿；宿主机 / VM `crates/w3-core/` 196 文件 sha256 diff=0。以上只证明该 VM 环境（rustc 1.101.0 / x86_64）结果一致，**不声称 macOS / ARM64 / 其它 rustc / 全平台确定性达成**。
- **完整门禁（2027-01-02，lead 转达的 VM 输出，本 agent 在宿主机未重跑）**：Debian13 VM `python3 tools/scripts/verify_all.py` 得 `Verification OK`（无 `[fail]`）；其中一次中间复跑曾因 `-p w3-render --test gpu_headless` 的 `signal: 11, SIGSEGV`（VM `VMware: No 3D enabled` 环境波动）出现 `[fail] cargo test: exit 101`，随后**原命令复跑全绿**。按既有口径如实登记为 VM 环境波动，不隐藏该次红灯、不冒充 CI 双平台 `verify_all.py` 验收或真窗口 `8.x` 人工清单通过；CI 双平台 / 双平台 golden hash 比对 / macOS · ARM64 · 其它 rustc 仍「待人工 / 待 VM」、AI 不代签。
- **宿主机门禁（本 agent 实跑）**：`openspec validate ai-build-placement-authority --strict` 与 `openspec validate --all` valid、`python tools/scripts/check_encoding.py` OK、`verify_all.py` 的 `decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check` 四项全 True、`python tools/scripts/verify_all.py --fingerprint ai-build-placement-authority` 仍 `c536c5df082f9963647eef8049a6667304e7ca7163c3fa956539adf0e9e2720a`（规格门未解锁）；`check_analysis_docs.py` `files=49 violations=0 selftest=ok`、`check_porting_docs.py` `files=30 violations=0 selftest=ok`。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
