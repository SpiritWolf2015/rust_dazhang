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

## 拍板决策（含被否备选与理由）

- **P1 按序列第 3 项做采木命令变体 + 木材工人权威态**（锚：总纲 `proposal.md` 子 change 3、正式参考对照报告 T3 / T4 结论）：只追加 tag、旧版拒绝、四处同步、按当时权威值递增。被否：让树木响应 `Move`（`R1.4`）；沿用 `Gather{mine:NONE}` 加隐含语义（形状表残留）。
- **P2 lumber 真实入账且数值真值运行时读取**（锚：`WC3-MELEE-RULES.md:107,137`）：被否：冻结采集倍率到编译期常量（ADR 0004）。

## 被否方向台账

- **R1 继续用形状表 / `SpawnWave` 计数器 / `model fallback` 计数冒充真实 AI 行为**：否，用户本次批评即针对该缺口；验收线按可观测 EI 行为链判定。
- **R2 改成 host 权威侧 AI 命令下发或改 `R12.7` 已拍板 JASS 脚本解释形态**：否，`WC3-MELEE-RULES.md:61` §0.3 T5 与 `:253` 已拍板口径；本 change 只替换 `run_decision_pass` 形状表回落（互补口径）。
- **R3 新增权威态却不四处同步 / 不按实施时权威值递增一次 bump 三版本号 / 不重取 golden hash**：否，`CODEBUDDY.md §5` 硬门禁与 ADR 0002 / ADR 0005。
- **R4 复制参考项目代码或把其自述结论当经典真值**：否，ADR 0001 / ADR 0004 与 `UPSTREAM.md:122-128` 参考优先级。

## 待确认项（如实标注，不冒充已拍板）

- **【待确认】协议 bump 判定**：`Gather` 扩 wood / 资源点 vs 新变体、lumber 目标类型，由本 change 规格门按 ADR 0005 拍板（正式报告参考缺口②），不静默选定。
- **【待确认】数值真值 `[待核]`**：采集效率 / 携木量 / 往返帧数由 `content-owner` + 人工用本机合法导出表核对后按 ADR 0004 运行时注入、不冻结编译期常量。
- **【待确认】人工验收与双平台门禁**：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 一律待人工 / VM；本 change 不代签。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；`tasks.md` §1 / §2 / §3 全勾、三类文档同步结论齐全。
3. 不以「预设问题问完 / 问了 N 轮」当收敛。

## 规则文档同步

- 本批只成文、不新增玩法实现：**无需同步** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」（依据：本 change 只写 `openspec/changes/ai-harvest-lumber/` 四件套与 `decision-memo.md`，互补口径下规则条文未变、M6 形态不改）；结论由 `verify_all.py::rule_doc_sync_check()` 做结构门禁、`critic` 清单第 13 项做内容层复核，实施 / 收口批次按 `CODEBUDDY.md §9` 各自给出结论。

## 移植文档同步

- 本批**未触及** `docs/porting/**`：成文只写本 change 目录内文件；按 `openspec/config.yaml` 的 `rules.tasks` 豁免口径「未触及 / 未同步写明依据」登记。参考对照结论由实施 / 收口批次经 `port-doc-syncer` 按 token `openwar3` 完成同步，不把推导层结论写成权威事实。

## 源码分析同步

- 本批**不触及 `crates/**` 实现、无需落盘** `docs/analysis/**`：成文只写本 change 目录内文件；`design.md` 虽引用 `crates/` 路径作锚，但不新增 / 编辑源码分析篇目、不产生新的 `crates/<path>:行号` 篇目锚，按豁免口径登记「无需同步 + 依据」；实施批次按 `F:` owner 映射同步，`verify_all.py::analysis_doc_sync_check()` 做结构门禁。

## 规格门

- status: approved
- fingerprint: f81011ca2490d97d5b99fb5fbcca028bf84c0f38176b9e9e8cb8d74a92cf4fe0
- approved_by: 用户 2027-01-01 明确方向拍板「按上一轮方式新建总 change 开始实现，不要停，直到做完为止」+ 总纲 `ai-behavior-full-completion-milestone` 规格门通过（`critic` 第二轮复审 0 blocker、B1 与 R1–R5 全核销 + lead 拍板①互补口径 + 用户方向指令）；本子 change 按总纲 `tasks.md` §2 第 3 项与 `design.md`「子 change 序列的参考矩阵映射」编排，四件套按 `CODEBUDDY.md §8` 同一轮成文。
- date: 2027-01-01
- reason: 方向拍板与总纲规格门批准在先、子 change 成文在后；人工清单如实标注、`verify_all.py` 门禁不可省，子 change 实施与人工验收仍待后续批次。

## 验证记录

- **成文**：`openspec validate ai-harvest-lumber` 与 `openspec validate --all` 通过、`python tools/scripts/check_encoding.py` 通过；`python tools/scripts/verify_all.py --fingerprint ai-harvest-lumber` 实算指纹回填「## 规格门」，宿主机 Python 结构门禁通过；完整 `verify_all.py` 的 cargo 两步待 VM、由实施 / 收口批次回传输出，不冒充已跑。
- **主 specs 变化**：本批只成文、未归档、未合并 delta，主 `openspec/specs/` 无变化。
- **如实登记**：真窗口 `8.x` / CI 双平台 / 双平台 golden hash / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签；CPU 回归 MUST NOT 冒充「规则已完整实现 / 已人工验收」。
