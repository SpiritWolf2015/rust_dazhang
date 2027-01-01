# 决策纪要 — ai-harvest-lumber

> 取料纪律：基于仓库 artifacts 与本轮用户明确指令回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产或本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | 序列第 3 项承接采木与木材权威态，总纲规格门已通过 | `openspec/changes/ai-behavior-full-completion-milestone/tasks.md` §2 |
| C2 | 现有 `push_gather` 只发 `Gather{mine:NONE}`、六张形状表只存中性形状 | `crates/w3-core/src/ai_decision_pass.rs:71-75,79-93,128,149-189` |
| C3 | 新增权威态四处同步、三版本号按实施时权威值递增、golden hash 重取、反向验红 | `CODEBUDDY.md:50-56`；`crates/w3-core/src/snapshot.rs:310-311`；`crates/w3-core/tests/determinism.rs` |
| C4 | 不可移动实体不得生成 `Move`、数值真值 ADR 0004 运行时读取 | `WC3-MELEE-RULES.md:107,137,380`；`openspec/specs/ai-player-lockstep/spec.md`；`docs/references/UPSTREAM.md:88` |

**实施期现状翻转与锚刷新（2027-01-02，`critic` 代码门 R1；只追加不改原文）**：C2 描述的是**成文期 HEAD 基线缺口**（`push_gather` 只发 `Gather { mine: EntityId::NONE }`、六张形状表只存中性形状），本 change 实施后该现状按目标翻转：`crates/w3-core/src/ai_decision_pass.rs:87` 的 `push_gather` 改为按稳定 `EntityId` 序把空闲工人派往 `lumber_trees` 资源点，`:98` 无资源点时显式不产出命令、不静默回落旧中性形状，`:105` 改发 `GameplayCommandKind::HarvestLumber { worker: unit, tree }`；`:75` 现为 `select_def`、`:128` 现为 `push_build` 循环里的 `continue;`，实施后决策视图锚为 `:310`（`decision_view`）、`:313-316`（按 `is_lumber_resource` 收集 `lumber_trees`）、`:328`（写入 `DecisionView`），故原 `:71-75,79-93,128,149-189` 均为成文期 HEAD 基线锚（`git show HEAD:<path>` 可打开），不再作实施后现状锚。C3 的 `crates/w3-core/src/snapshot.rs:310-311` 现为 v31 注释段，实施后常量在 `:340-341`（`SNAPSHOT_VERSION` / `SIM_VERSION` 32 / 32）、`:325-339` 为 v32 采木权威态四处同步与三版本号 31→32 注释；`CODEBUDDY.md:50-56` 与 `crates/w3-core/tests/determinism.rs` 锚仍成立。**停止条件 1 结论**：C2 的「现状」被本 change 有目的地翻转（正是本子 change 要消除的缺口），作为「为什么决定这样做」的成文期基线证据仍有效，不构成拍板决策 / 规格门被证伪；上列实施后锚为逐条可用的新证据锚。本注记只追加 `decision-memo.md` 正文，C2 / C3 原文与成文期锚不动、四件套一字未动、指纹 `f81011ca…` 未解锁、无需重走规格门。

## 拍板决策（含被否备选与理由）

- **P1 按序列第 3 项做采木命令变体 + 木材工人权威态**（锚：总纲 `proposal.md` 子 change 3、正式参考对照报告 T3 / T4 结论）：只追加 tag、旧版拒绝、四处同步、按当时权威值递增。被否：让树木响应 `Move`（`R1.4`）；沿用 `Gather{mine:NONE}` 加隐含语义（形状表残留）。
- **P2 lumber 真实入账且数值真值运行时读取**（锚：`WC3-MELEE-RULES.md:107,137`）：被否：冻结采集倍率到编译期常量（ADR 0004）。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【已核销】协议 bump 判定（2027-01-02 实施期方案对齐，lead 拍板）**：`Gather` 扩 wood / 资源点 vs 新变体二选一取「新增采木命令变体」——`GameplayCommandKind::HarvestLumber { worker, tree }`（kind code 44）、`message GameplayHarvestLumber` 与 `GameplayCommand.oneof` 只追加 tag 66、`PROTOCOL_VERSION` 32、三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 31→32 全套、旧版 `VersionMismatch` 明确拒绝、无兼容垫片（ADR 0005 §3）；不扩 `Gather` 的理由沿用子 change 2 的 `GameplayBuild` 先例（既有构造点多、跨 crate 编译破坏面大）。四件套文案本就允许「采木命令变体（或 `Gather` 扩 wood / 资源点）」与「系统 SHALL 为 AI 工人提供采木命令变体」，故**四件套一字未动、指纹 `f81011ca…` 未解锁、无需重走规格门**，本条只登记实施期形态决定，不冒充规格门重审；参考项目无本项目契约答案（正式报告「四、参考缺口」②），未臆造参考结论。
- **【待确认】数值真值 `[待核]`**：采集效率 / 携木量 / 往返帧数由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- **已同步（2027-01-02 实施收尾，按 §14 第 2 / 5 条）**：`docs-owner` 在 `docs/references/WC3-MELEE-RULES.md:569` §15 追加子 change 3 条目，并在附录「规则 → 实现覆盖对照」`:403` R1 主行（R1.5 采集 / R1.4 资源点不可移动）、`:405` R3 主行（R3.1 / R3.3 木材采集 / 采集效率）、`:415` R12 行末列就地补 2027-01-02 进展登记；R1 三态仍「已落地（CPU 回归）」、R3 / R12 仍「部分落地」，三态均未升级，规则条文与 `R-x.y` 编号未变、M6 已拍板 JASS 形态未改、`S1`–`S6` / `N1`–`N6` 范围 / §13.7 现状 / 参考项目数量五个不动；`docs/INDEX.md:72` 已追加 05 链接。锚：`docs/references/WC3-MELEE-RULES.md:403,405,415,569`、`docs/INDEX.md:72`；`verify_all.py::rule_doc_sync_check()` 结构门禁 True、`critic` 清单第 13 项内容层复核、`python tools/scripts/check_encoding.py` → `Encoding check OK: 1711 text files checked`、三知识库门禁 violations=0。诚实边界：CPU 回归 / 命令面接线 / 权威态四处同步只属实现覆盖进展登记，MUST NOT 冒充「规则已完整实现 / 已人工验收」；采集效率 / 携木量 / 往返帧数等数值真值仍 `[待核]`（`content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量、不入库），真窗口 `8.x` 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）。

## 移植文档同步

- **已同步（2027-01-01 落盘、2027-01-02 收口登记；按 `tasks.md` §3.3）**：`port-doc-syncer` 按上游 token `openwar3`（`docs/references/UPSTREAM.md:15`、固定提交 `f66d2830`）新增唯一篇目 `docs/porting/openwar3/details/05-采木往返与工人负载.md`（front matter `status: 在写` / `owner: port-doc-syncer` / `token: openwar3` / `updated: 2027-01-01`；九段结构 + 6 张 mermaid 图 + 6 张逐锚说明表；取 04 之后空号 05、01–04 零删改不重编号）；55 个唯一上游锚 / 8 个文件（`openwar3` 5 + K3 `godot_warcraft3` `18b7a70` 1 + K4 `rts_kernel_cs` `edb8790` 3）由 `git show <固定提交>:<path> | nl -ba` 实测 55/55 可打开（bad=0），36 个本项目锚逐锚可打开；K1 累积有序金 / 木切片与 harvest native、K2 `WorkerState` / `buildPending` 字段形状作参照，浮点采集速率 / 每趟收益数值 / `Map` 组织 / 秒制计时明确不借鉴。就地更新 **4 个 `docs/porting/**` 索引**（`openwar3/00-索引.md` 篇目表 05 行 + 最近索引登记、`docs/porting/00-索引.md` 目录清单两行 + 末段同步段、`comparison/00-索引.md` 本轮对照登记末条、`reports/00-索引.md` 第 43 条），合计 5 处登记位置——第 5 处 `docs/INDEX.md:72` L3（openwar3）逐文件登记由 `docs-owner-1` 追加 05 链接（`port-doc-syncer` 可写范围外）；`index_orphan` / `porting_index_orphan` 已消项。门禁 `python tools/scripts/check_porting_docs.py` → `skeleton_ready=true files=31 violations=0 selftest=ok`（`--selftest` `cases=29 failed=0`）、`python tools/scripts/check_encoding.py` → `Encoding check OK: 1711 text files checked`、`git diff --check -- docs/porting/` 干净。边界：`docs/porting/**` 属 `docs/INDEX.md` 的 L3 推导层、非权威，不复制 TypeScript / C# 代码，`openwar3`（MIT）优先级高于 `W3AndroidEngine`（AGPLv3，仅语义）；K3 / K4 在 token→目录映射表内无对应目录，只作横向对照登记、不新建无关篇目；`【待确认】` 三项与 `[待核]` 两类已在新篇目 §7 与各索引登记段显式列全、不写成确定结论；不把上游语义写成「`R-x.y` 已实现」、不拿沉默当授权。

## 源码分析同步

- **已同步（2027-01-02 实施收尾；按 `F:` owner 映射）**：`analysis-doc-syncer` 两轮共就地刷新 `docs/analysis/**` 14 篇，27 条越界锚 + 语义漂移锚全部归零（七段结构 / mermaid 围栏 / 可打开 `crates/<path>:行号` 锚 / 逐锚说明表就地回写、编号不重排）；无篇目增删 / 改名 / status 变化，分组索引与 `docs/INDEX.md` 逐文件登记无需变更。门禁 `python tools/scripts/check_analysis_docs.py` → `skeleton_ready=true files=49 violations=0 selftest=ok`（`--selftest` `cases=19 failed=0`）、`verify_all.py::analysis_doc_sync_check()` 结构门禁 True（结论真伪由 `critic` 复核）。边界：`docs/analysis/**` 属 `docs/INDEX.md` 的 L3' 推导层、非权威，与 `docs/porting/**` 的上游考古互不替代；锚刷新只恢复可打开性，不冒充新实现或人工验收。

## 规格门

- status: approved
- fingerprint: f81011ca2490d97d5b99fb5fbcca028bf84c0f38176b9e9e8cb8d74a92cf4fe0
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 3 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-harvest-lumber` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-harvest-lumber` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；单项 cargo 与完整 `verify_all.py` 结论由实施 / 收口批次在 VM 侧回传（见下条），本 agent 在宿主机未重跑 cargo / 完整门禁。
- **收口证据已核（2027-01-02，team-lead 转达的 VM 最终证据，本 agent 在宿主机未重跑 cargo / 完整门禁）**：宿主机 / VM 全量同步 127 个改动文件后，VM `python3 tools/scripts/verify_all.py` → `Verification OK`（无 `[fail]`）；`cargo test --workspace` EXIT=0、`cargo fmt --all -- --check` 绿、`cargo test -p w3-core --test determinism -- --nocapture` 35 passed、`cargo test -p w3-net` 171 passed、`cargo test -p w3-relay` 全绿、`w3-client` / `w3-app` / `w3-render` 三 crate 合计 903 passed / 0 failed；宿主机 `check_encoding.py` 1712 文件、`check_code_budget.py` 0 超标、`check_source_conventions.py` 454、`check_commit_messages.py` 全绿，三知识库门禁 violations=0。三版本号 32 / 32 / 32；分层哈希链基线按 v32 新实现两次实跑重取 `0x03fd004ea799a00a`（v31 `0xe1964f09f062840a` 不沿用），golden hash 由 `sim-owner` 按新实现重取并留档；A-B 改坏验红与形态①反例元断言证据由 `sim-owner` 交付报告补，本条不写具体断言名 / 数值。**环境波动如实登记**：中间一次 `-p w3-app --doc` 出现既有 VM / 虚拟 workspace doctest 问题 `E0463 can't find crate for w3_net`、`gpu_headless` 偶发 `SIGSEGV` / `VMware: No 3D enabled`，均复跑转绿；不隐藏红灯、不冒充 CI 双平台验收。人工清单仍「待人工 / 待 VM」：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 确定性，AI 不代签；数值真值 `[待核]` 按 ADR 0004 运行时读本机导出表。
- **B1 首轮代码门 blocker 与拍板（2027-01-02，`critic` 首轮代码门；只追加证据、不改四件套）**：`critic` 报 B1「`lumber_resources` 类别表无生产注入链、真窗口采木链路不可达」；lead 拍板取「补真实生产注入链」而非顺延登记为待确认项，四件套一字未动、指纹 `f81011ca…` 未解锁、不重走规格门。
- **B1 落地链（真实生产注入链，逐段按符号名 / 路径登记）**：`crates/w3-export` 的 `REQUIRED_METADATA` 7→8（只追加 `Units/DestructableData.slk` → `Units/DestructableData.yaml`）；`w3-content` 新增 `DestructableRow`（`DestructableID` / `targType` / `HP` / `lumberRep` 四列、可选中性、不进内容层 `content_hash()`）；`w3-app::inject` 的 `optional("Units/DestructableData.yaml")` → 分类词 `tree` → `with_lumber_resources`（`0xA3` 尾段进 `defs_hash` / `core_defs.content_hash()`）→ 树木 `CoreUnitDef`（`speed_raw=0`、`hp` 取导出 `HP`）→ `build_static_placements` 的 `map.doodads` 段（中立席位 `NEUTRAL_PASSIVE_OWNER`）；`w3-client::runtime_models` 的 `doodad_segment_start` 尾段显式跳绑（实体 ID 同序校验仍成立、非法尾段显式失败）。
- **B2 第二轮 blocker 与修复（2027-01-02，`critic` 第二轮代码门）**：`critic` 报 B2「`inject_real_melee` 的 `freeze_classes` 不变量被新注入量打破、真窗口联机对战起不来」；修复为 `lumber ⊆ units()`、`classified ∩ lumber = ∅`、两段恰好覆盖 `unit_ids` 的三重更严判据（四族开局 / 建筑 / 拔根 / 工人分类校验一字未动），并补真实形状合成 fixture 回归、形态①/②反向验证与 env 门控真导出冒烟。`critic` 三轮代码门（含 B1 生产注入链 / B2 真窗口分类不变量两轮 blocker 复审）判定 blocker 0、可提交归档；本条只登记证据，不冒充人工验收。
- **B1/B2 收口证据（team-lead 转达的 VM / 宿主机最终证据，本 agent 在宿主机未重跑 cargo / 完整门禁）**：VM `cargo run -q -p w3-client --example melee -- local_data/maps/echoisles local_data/tables`（`DISPLAY=:0`）→ `real match loaded: definitions=863 spawns=12 content_hash=0xc059c0dfade823b6`，无 `unclassified_frozen_units`；`cargo test -p w3-app --test real_melee_freeze_classes` 5 passed（A-B 缺陷态 3 passed / 2 failed → 修复态 5 passed / 0 failed）；VM `cargo test --workspace` / `cargo fmt --all -- --check` / `python3 tools/scripts/verify_all.py` 均 `Verification OK`；宿主机 encoding 1714 / budget 0 超标 / conventions 456 / commit messages 全绿；三知识库门禁 violations=0。
- **环境波动如实登记**：中间 `-p w3-app --doc` 的 `E0463 can't find crate for w3_net`、`gpu_headless` 偶发 `SIGSEGV` / `VMware: No 3D enabled` 均复跑转绿，属 VM / 虚拟 workspace 既有环境问题，不隐藏红灯、不冒充 CI 双平台验收。
- **人工清单仍「待人工 / 待 VM」**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 确定性一律待人工 / VM；数值真值 `[待核]` 按 ADR 0004 运行时注入，AI 不代签。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
- **归档与主 specs 合并（2027-01-02 归档批次，只登记事实）**：`openspec archive ai-harvest-lumber -y` → `Change 'ai-harvest-lumber' archived as '2027-01-02-ai-harvest-lumber'`、`Applying changes to openspec/specs/ai-player-lockstep/spec.md: + 1 added`、`Totals: + 1, ~ 0, - 0, → 0`；主 spec 新增 `### Requirement: 采木命令变体与木材工人权威态（ai-harvest-lumber / R1.5 / R3.3）` 及其 3 个 `#### Scenario:`，未遇 `ADDED failed for header ... already exists`、未删除任何 delta requirement、主 spec 其它内容未动；`openspec list` 中不再有 `ai-harvest-lumber`。上一条「主 specs 变化」只描述成文批次历史状态，归档后主 `openspec/specs/ai-player-lockstep/spec.md` 已按本条合并本 delta；四件套与指纹 `f81011ca…` 全程未变，规格门未重走。
