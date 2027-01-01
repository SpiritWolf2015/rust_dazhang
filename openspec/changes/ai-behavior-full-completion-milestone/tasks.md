# Tasks

## 1. 总纲成文与规格门

- [ ] 1.1 按用户 2027-01-01 批评与方向拍板把本 change 定位为伞 change：产出 `proposal.md` / `specs/ai-player-lockstep/spec.md` / `design.md` / `tasks.md` 四件套与 `decision-memo.md`，含 11 项子 change 序列、归档条件与进度跟踪口径；验证：`openspec validate ai-behavior-full-completion-milestone` 与 `openspec validate --all` 通过、无 `Archive would refuse` INFO。
- [ ] 1.2 实算并回填规格门指纹：`python tools/scripts/verify_all.py --fingerprint ai-behavior-full-completion-milestone` 的 64 位 sha256 写入 `decision-memo.md`「## 规格门」；验证：`python tools/scripts/check_encoding.py` 与**宿主机 Python 结构门禁 + 指纹一致**（`decision_memo_check` / `spec_gate_check` / `rule_doc_sync_check` / `analysis_doc_sync_check`）；完整 `python tools/scripts/verify_all.py` 由 VM 侧回传、收口按 3.2 核对，规格门指纹不失配，全部文件 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格。
- [ ] 1.3 按 `reference-researcher` 正式参考对照报告补引 `design.md`「## 参考项目对照」：T1–T7 全命中、K1–K17 固定提交单点锚（不用工作树行号）、「子 change 序列的参考矩阵映射」表、协议 tag 9 起硬约束与 host 权威侧命令注入红线；按 `CODEBUDDY.md §8` 同步回查四份并重算指纹回填；验证：逐锚 `git show f66d2830:<path> | nl -ba` 可打开、`openspec validate` 仍 valid、指纹与 memo 一致。
- [ ] 1.4 把三条参考缺口（四族建造真值口径 / 放置采木命令面与权威态形态 / 固定提交是否升级）如实登记进 `decision-memo.md`「待确认项」与 `design.md`「参考缺口登记」并回到用户拍板；验证：待确认项逐条写清「谁、用什么、怎么消」，未拍板项不冒充已确认、不臆造结论。

## 2. 11 项子 change 序列（按依赖顺序逐个新建 / 实施 / 归档，完成后勾选）

- [x] 2.1 `ai-truth-definitions`：接线 `w3-content` 已有导出列（`crates/w3-content/src/definitions.rs:212-239,466-490`）到内核 `UnitDef` / `UpgradeDef` 与 `w3-app::inject` builder 链，注入 `hero_defs` / `altar_defs` / `town_hall_defs` / `tier_requirements`、`CoreUpgradeDef` 造价前置，冻结进 `defs_hash` / `content_hash`；不是新增导出器。验证：`cargo test -p w3-content`、导出列同源回归与 `defs_hash` / `content_hash` 断言，数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表、不冻结编译期常量；给出三类文档同步结论。
- [x] 2.2 `ai-build-placement-authority`：建筑放置命令面（`Train` 扩坐标或新变体，`GameplayTrain` 只从 tag 9 起追加、联动哈希 / 校验 / 应用 / payload 双向映射 / `PROTOCOL_VERSION` 与 `VersionMismatch`）+ 建造占位 / 施工进度权威态 + 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）全套 + golden hash 重取 + 旧版拒绝 + 反向验证改坏验红；建筑未完工不得产兵。验证：重跑 `cargo test -p w3-core --test determinism` 与 `python tools/scripts/verify_all.py`、双平台离线 golden hash 比对由 VM 给结论；给出三类文档同步结论。
- [x] 2.3 `ai-harvest-lumber`：采木命令变体（或 `Gather` 扩 wood / 资源点）+ 树木 / 木材工人权威态 + lumber 真实入账（`R1.5` / `R3.3`）+ 四处同步、三版本号按实施时权威值递增一次与 golden hash 重取、旧版拒绝、反向验证改坏验红；金矿 / 树木 MUST NOT 响应 `Move`（`R1.4`）。验证：重跑 `cargo test -p w3-core --test determinism`、lumber 入账与工人负载回归、payload 双向映射穷尽断言与三版本号 / golden hash 重取证据；给出三类文档同步结论。
- [x] 2.4 `ai-build-array-consumer`：四族有序建造表 + `census` + `runBuildLoop`（运行预算、首个买不起的行 halt）+ `setProduce` 四分派 + `placeStructure`，替换 `ai_decision_pass.rs` 形状表决策器；浮点秒周期换算整数帧、稳定 `PlayerId` / `EntityId` 序。验证：CPU 回归 + 形态①反例元断言（旧形状表必失败、新实现必通过）、`cargo test -p w3-core --test determinism`；给出三类文档同步结论。
- [ ] 2.5 `ai-worker-assignment`：累积有序采集切片（金 / 木）+ 维修 crew 优先占名额 + 工人稳定调度，复用 `buildPass` 稳定顺序（`openwar3/src/ai/index.ts:248-266`）。验证：工人分配 / 维修占名额逐帧回归与双实例哈希一致、`cargo test -p w3-core --test determinism`；给出三类文档同步结论。
- [ ] 2.6 `ai-hero-and-training`：英雄池 / 祭坛 / 兵营 → 出英雄、技能点学习、步兵与远程兵、英雄复活（`R4.2` / `R6.3`），建筑未完工不得产兵，费用 / 人口 / 生产者能力 MUST 校验。验证：`Train` → 生产队列 → `complete_production` 闭环回归 + 形态①反向验证、`cargo test -p w3-core --test determinism`；给出三类文档同步结论。
- [ ] 2.7 `ai-research-and-tiers`：攻防升级真实 ID + 费用 / 前置 + 主基地 T2 / T3 升级 + tier 链（`R4.1`），替换 `tier_requirements` 恒 true。验证：tier 门槛 / 费用前置回归（含不可达情形显式失败）、`cargo test -p w3-core --test determinism`；给出三类文档同步结论。
- [ ] 2.8 `ai-captain-and-waves`：captain 四态机 + 六级 `pickTarget` ladder + 编组 / 进攻 / 撤退权威态 + 复用 `assign_move` / `chase_target` / `order_attack` 内部接缝，替换 `SpawnWave` 计数器；新增权威态四处同步、三版本号按实施时权威值递增一次与 golden hash 重取、旧版拒绝、反向验证改坏验红。验证：重跑 `cargo test -p w3-core --test determinism`、编组与波次逐帧哈希一致 + 双实例 `first_difference()` 回归与三版本号 / golden hash 重取证据；给出三类文档同步结论。
- [ ] 2.9 `ai-difficulty-behavior`：三档行为差异（Easy 建表短一截 / 升级只 1 级 / 塔与二英雄跳过 / 首波延迟，Insane 存款翻倍与 `bypassFog` 真正影响经济，`bypassFog` 只作基于 `R10.5` 权威迷雾分槽的只读知识门），四族策略按席位真实族码查表；倍率 `[待核]` 按 ADR 0004 运行时注入。验证：三档 CPU 回归 + `cargo test -p w3-core --test determinism`、迷雾权威态不被反写断言；给出三类文档同步结论。
- [ ] 2.10 `ai-ei-behavior-verification`：EI 地图实跑验收，留存「农民造出祭坛 / 兵营、建筑完工后出英雄和步兵、工人分去采木头、军队出动」完整行为链的日志证据，不得用形状表、源码级判据或 `model fallback` 计数冒充。验证：真窗口 / VM 实跑日志证据由人工 / VM 给结论、AI 不代签；`cargo test --workspace` 与 `python3 tools/scripts/verify_all.py` 全绿；给出三类文档同步结论。
- [ ] 2.11 `ai-behavior-milestone-closure`：汇总三类文档同步结论、主 specs 合并核对、11 项归档状态与人工清单，按归档条件收口本总 change。验证：总纲 `tasks.md` §1 / §2 / §3 全勾、`openspec validate --all` 与 `python3 tools/scripts/verify_all.py` 全绿、归档后主 `openspec/specs/` 已更新；本批（总纲成文）不执行归档。

## 3. 收口与归档前集成核对（全部子 change 完成后）

- [ ] 3.1 核对 11 个子 change 归档状态、主 specs 合并结果与总纲 tasks 全勾；验证：`openspec list` / `openspec list --specs` 与主 `openspec/specs/ai-player-lockstep/spec.md` 的 ADDED requirements 逐条比对，缺一项不得归档。
- [ ] 3.2 确定性门禁汇总重跑：`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py`；双平台 golden hash 逐字节比对由 VM 给结论、AI 不代签（`CODEBUDDY.md §5`）。
- [ ] 3.3 「反向验证（改坏验红）」汇总核对：涉及权威状态 / 帧序 / 命令排序 / 状态哈希 / 快照的新增回归 MUST 有测试内反例元断言或缺陷态 A-B 对照证据（证明缺陷态失败、修复态通过）；无法构造缺陷态的 MUST 在子 change `design.md` 登记理由与替代证据，由 `critic` 清单第 11 项③复核。
- [ ] 3.4 「规则文档同步核对」：收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录、覆盖判定升级由人工拍板，无需同步则写明依据；验证：`verify_all.py::rule_doc_sync_check()` 与各子 change `decision-memo.md`「## 规则文档同步」结论齐全，不把规则编号引用冒充已实现。
- [ ] 3.5 「源码分析同步核对」：收尾回答是否需要同步 `docs/analysis/**`，需同步则由 `analysis-doc-syncer` 按 `F:` owner 映射完成分组索引 / 七段结构篇目 / 逐锚说明表回写（就地更新、编号不重排），并把「## 源码分析同步」结论写进 `decision-memo.md`，无需同步则写明依据；任何新建 / 编辑 `docs/analysis/**/*.md` 的任务 MUST 声明 front matter（`status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 登记位置与 `python tools/scripts/check_analysis_docs.py` 验证步骤；目录 / 篇目移动同 commit 同步 `docs/INDEX.md` 逐文件登记与「改名 / 重定向表」。
- [ ] 3.6 移植文档契约与同步：任何新建 / 编辑 `docs/porting/**/*.md` 的任务 MUST 声明文档类别、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 按上游 token `openwar3` 完成 details 条目 / 最近索引 / 对照表回写（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。
- [ ] 3.7 EI 实跑可观测行为链证据核对：逐项核对祭坛 / 兵营建成、建筑完工后出英雄与步兵、工人分去采木头、军队出动，确认未用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充；验证：第 10 项日志证据与 `specs/ai-player-lockstep/spec.md`「EI 实跑可观测行为链」Scenario 逐条对应。
- [ ] 3.8 人工清单如实标注：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」；`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记，AI 不代签、CPU 回归不冒充「规则已完整实现 / 已人工验收」。
- [ ] 3.9 「与 M6 / JASS 决策形态关系」对齐核对（互补口径）：确认 11 项序列只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`）、`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）在注入脚本时仍优先 `run_jass_ai`（`:1657-1698`）、不新增第二决策源、不改 `R12.7` 已拍板的 JASS 脚本解释形态；验证：主 `openspec/specs/ai-player-lockstep/spec.md:89` 与 `openspec/specs/ai-jass-decisions/spec.md` 首条 requirement 逐条比对、`docs/decisions/0003-scope.md:184-189` / `docs/roadmap/1.0-gameplay-milestones.md:27` §4 M6 行 / `WC3-MELEE-RULES.md` §15 · §0.2 N5 · 附录 R12.7 行本批未改，若用户明确拍板形态翻转则须同步上述文档并回到人工拍板、不静默改。
- [ ] 3.10 「决策源唯一与 R1.4 可移动性」可执行验证核对：对应 `spec.md` 的「决策源唯一、不可移动实体与总纲不冒充实现」Scenario；验证：主 `openspec/specs/ai-player-lockstep/spec.md:8-20,64-71` 的各端重算 / 帧流只承载真人命令 / 含建筑选中集合不生成 `Move` 判据、`crates/w3-core/tests/determinism.rs:829` 的 `ai_replay_does_not_double_execute` 回归，确认 AI 决策不注入联机 `CommandBatch` / 回放字节且不存在两套决策源，不可移动实体 MUST NOT 出现在 `Move` 命令集合。
- [ ] 3.11 全部达标后才归档本总 change：`openspec archive ai-behavior-full-completion-milestone -y` 并确认主 `openspec/specs/` 已更新；本批（总纲成文）不执行归档、不做 git 提交、不执行任何远端同步。

## Workflow follow-up

- 归档之外的流程（人工 push、CI 双平台 `python tools/scripts/verify_all.py`、真窗口人工清单、双平台 golden hash 逐字节比对）按 `CODEBUDDY.md §9 / §10` 由人工 / VM 完成，不纳入本总纲 tracked tasks。
