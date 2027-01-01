# 决策纪要模板

> 用法：制作 change 时在 `openspec/changes/<name>/decision-memo.md` 复制下方骨架并填写，与 `proposal.md` 同步产出。规则见 `CODEBUDDY.md` §8 / §9 与 `openspec/config.yaml` 的 `rules.proposal`；首个实例见 `openspec/changes/melee-playable-loop/decision-memo.md`。
> 合规边界：纯文档，不进入 FNV-1a 状态哈希、不进入 `SNAPSHOT_VERSION` 快照、不含任何资产或本机绝对路径（ADR 0001 / ADR 0002 / CODEBUDDY.md §6）。

## 格式约定

1. **三分判据**：能从仓库 / 本机 / 只读参考项目查到的事实，自己查并给结论，不占用户注意力；查得到候选与依据的，先给「推荐 + 依据 + 代价 + 备选」再请用户拍板；只在用户脑子里的（偏好、验收线、拍板权）才问。
2. **证据锚**：每条记录 MUST 带可核验锚点 —— `file:line`、`git` commit、artifacts 中明确记载的用户拍板、或命令输出。**无锚点记作「待确认」，MUST NOT 写成「用户已确认」**。
3. **不拿沉默当授权**：用户未明确表态 = 未拍板；「采纳推荐」须有明确记录。
4. **只记三类**：拍板决策（含被否备选与理由）、承重约束（支撑多个决策的前提，逐条带锚）、待确认项。**不写实现细节、不复述 `design.md`、不做流水账**。
5. **停止条件**：承重约束逐条站稳（有锚）且待确认项清空或显式豁免；不以「问完预设问题 / 问了 N 轮」当收敛。
6. **可裁剪**：目标与方向已清楚的小改动可省略，但 MUST 在文件内写「## 省略说明」并给出理由；范围 / 方案澄清、事实核对、决定确认三件事不可省。写「## 省略说明」的 change 同时豁免规格门。
7. **规格门记录**：`## 规格门` 小节 MUST 写 `status:` 与相应字段。`approved` 须带 `fingerprint:`（`tools/scripts/verify_all.py` 计算的四件套 sha256）、`approved_by:`、`date:`；`waived`（小改动）或 `legacy-exempt`（规则生效前已开工）须带非空 `reason:`。指纹失配即视为规格已解锁，MUST 重走规格门。批准由人拍板，字段由 `spec-steward` 在人确认后回填；脚本只校验状态与指纹，不验证批准真伪。

## 骨架

```markdown
# 决策纪要 — `<change-name>`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | <支撑多个决策的前提> | `<file:line>` / `<commit>` / `<命令输出>` |

## 拍板决策（含被否备选与理由）

- **P1 <决定>**。锚 `<file:line>` 或用户明确拍板记录。被否：<备选及否决理由>。

## 被否方向台账

- **R1 <方向>** → <否决依据>；若前提后续变化 MUST 整体重估，不沿用旧否决。

## 待确认项（如实标注，不冒充已拍板）

- <未决事项> → 待谁拍板 / 待什么证据。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 玩法 change 必填：本次实现是否触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量。
- 需同步：写明已同步了什么（附录「规则 → 实现覆盖对照」对应行 / §15 变更记录）；无需同步：写明依据。
- 非玩法 change 或显式省略的 change 可写「不适用 + 依据」。
- `tools/scripts/verify_all.py::rule_doc_sync_check()` 对本小节做「存在且非空」的结构门禁（仅对过规格门的玩法 change 生效）；结论真实性由 `critic` 清单第 13 项复核。

## 移植文档同步

- <占位：先写明本次 change 是否触及 `docs/porting/**`；不触及直接跳到「未同步依据」一条>
- 触及必填：本次涉及的上游 token（`warsmash` → `W3AndroidEngine` / `vera20k` / `openwar3` 等）与 `docs/porting/<token>/` 目录，按 `openspec/config.yaml` context 的 token -> 目录映射落点，不跨 token 堆放；玩法 / 技能语义结论按 `UPSTREAM.md`「参考优先级」以 `openwar3` 为主参考。
- 触及必填：回写的 details 条目 / 最近 `00-索引.md` 登记 / 对照表路径（逐条给仓库内相对路径）；就地更新、编号不重排。
- 触及必填：`python tools/scripts/check_porting_docs.py` 的结论（命令 / 退出码 / 输出要点），以及归档前由 `port-doc-syncer` 按 token 完成同步的登记（tasks 全勾之后、归档之前）。
- 未触及 / 未同步：写明依据（非移植 change、无上游考古结论、纯文档或规则改动等），不拿沉默当已同步、不把推导层结论写成权威事实。
- 小改动 / 省略说明 / `waived` 的 change 可写「不适用 + 依据」，与现有豁免口径一致，不误伤既有成文。

## 源码分析同步

- <占位：先写明本次 change 是否触及 `crates/**`；不触及直接跳到「无需同步依据」一条>
- 触及必填：按 `docs/analysis/00-索引.md` 的 `F:` owner 映射给出命中分组（`core/` / `content/` / `net/` / `client/` / `crosscutting/`）与实现 owner，不跨分组堆放。
- 触及必填：回写的七段结构篇目 / 最近分组 `00-索引.md` 登记 / `docs/INDEX.md` 逐文件登记（逐条给仓库内相对路径）；就地更新、编号不重排、锚行号由实测取得。
- 触及必填：`python tools/scripts/check_analysis_docs.py` 的结论（命令 / 退出码 / 输出要点），以及归档前由 `analysis-doc-syncer` 完成同步的登记（tasks 全勾之后、归档之前）。
- 无需同步依据：写明依据（非实现型 change、纯文档 / 规则改动、`docs/analysis/` 层建立前的成文期等），不拿沉默当已同步、不把推导层结论写成权威事实。
- 小改动 / 省略说明 / `waived` 的 change 可写「不适用 + 依据」，与现有豁免口径一致，不误伤既有成文。

## 规格门

- status: approved
- fingerprint: <tools/scripts/verify_all.py 输出的 64 位 sha256>
- approved_by: <拍板人>
- date: <YYYY-MM-DD>
- reason: <waived / legacy-exempt 时必填；approved 时写批准依据或留空>
```

> 诚实边界：本模板提供的是**结构性改善，不是机械保证**。`tools/scripts/verify_all.py` 的 `decision_memo_check()` 校验「纪要存在 + 三个必填小节非空（或有非空理由的 `## 省略说明`）」，`spec_gate_check()` 校验「规格门状态 + 四件套指纹未失配」；两者都不能证明发生过对抗拷问，也不校验证据锚是否可核验或批准是否真由人拍板——后者靠 `critic` 报告与人工核对。`spec_gate_check()` 会把 `tasks.md` 的复选框翻转归一化，正常实施打勾不触发解锁。`rule_doc_sync_check()` 只校验「过规格门的玩法 change 含非空『规则文档同步』小节」这一结构，不校验结论是否真实、不校验覆盖对照是否真的更新——后者靠 `critic` 报告与人工核对；`pending` / `waived` / 省略说明 / 非玩法 change 豁免。`analysis_doc_sync_check()` 只校验「过规格门且成文期触及 `crates/` 的 change 含非空『源码分析同步』小节」这一结构，`docs/analysis/**` 的锚行号是否真实可打开由 `tools/scripts/check_analysis_docs.py` 机械复核，结论真伪仍靠 `critic` 与人工核对；`pending` / `waived` / `legacy-exempt` / 省略说明 / 非实现型 change 豁免。
