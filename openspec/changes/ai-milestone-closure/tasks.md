## 1. 成文

- [x] 1.1 按总纲 §2.10 / §3 与 `openspec instructions` 的 template / rules 成文四件套 + `decision-memo.md`，`design.md` 落「## 参考项目对照」T4 / T7 逐锚表、规格门指纹实算回填。
- [x] 1.2 逐条复用总纲 K1–K12 已核锚并核对固定提交 `f66d2830` 下 `openwar3/src/ai/{ids,human,orc,elf,undead,index,casting,script,scriptAi}.ts`、`openwar3/docs/{melee-ai,computer-plus,README,REFERENCES}.md` 行号真实可打开；`openspec validate ai-milestone-closure` 通过。

## 2. 实现

- [ ] 2.1 汇总验收：按 `openspec list` / `openspec list --specs` 核对十个子 change 归档状态与主 specs 合并结果（含主 `openspec/specs/ai-difficulty/spec.md`），核对总纲 `tasks.md` §1 / §2 / §3 全勾；未完成项保持未勾选并如实登记，不以本 change 一条回归冒充完成。
- [ ] 2.2 门禁复核：三档 AI CPU 回归、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、三个知识库门禁、`python3 tools/scripts/verify_all.py` 全绿；决策源唯一与不入联机帧流、未注入态逐字节不变、形态①反例元断言结论齐全；收口不触碰 ADR 0002 契约、不新增权威运行态字段、不 bump 三版本号。
- [ ] 2.3 规则文档同步核对（收口动作）：由 `docs-owner` 按 `docs/references/WC3-MELEE-RULES.md` §14 第 5 条在 §15 变更记录与附录「规则 → 实现覆盖对照」追加实现状态（不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量）；附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记；把「## 规则文档同步」结论写进 `decision-memo.md`。
- [ ] 2.4 移植文档同步收口：由 `port-doc-syncer` 按上游 token `openwar3` 就地刷新 `docs/porting/openwar3/**` 的 details 条目 / 最近 `00-索引.md` 登记 / 对照表；MUST 声明文档类别、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤；九段结构、编号不重排、带固定提交 `f66d2830` 的 `openwar3/<path>:<行号>` 锚；把「## 移植文档同步」结论写进 `decision-memo.md`。
- [ ] 2.5 源码分析同步核对（收口动作）：由 `analysis-doc-syncer` 按 `docs/analysis/00-索引.md` 的 `F:` owner 映射回写 `docs/analysis/core/**` 七段结构篇目 / 分组 `00-索引.md` 登记（front matter `status` / `owner` / `crates` / `updated`、mermaid 围栏、`crates/<path>:行号` 可打开锚、就地更新、编号不重排），`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」由主 agent / `docs-owner` 同 commit 同步，并跑 `python tools/scripts/check_analysis_docs.py`；把「## 源码分析同步」结论写进 `decision-memo.md`。
- [ ] 2.6 收口回归含形态①反例元断言：未归档判可归档 / 三类结论缺失判收口完成 / 人工清单被 AI 代签 / 决策进 `CommandBatch` / 第二套决策源或随机流 / 注入未进 `defs_hash` / 未注入态被改写必失败，保留验红 / 修复态命令输出（`CODEBUDDY.md §5` 反向验证改坏验红）。

## 3. 验证与收口

- [ ] 3.1 VM 跑 `cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`（确定性代码改动必选项）、`python3 tools/scripts/verify_all.py` → `Verification OK`；宿主机跑 `python tools/scripts/check_encoding.py`、`python tools/scripts/check_porting_docs.py`、`python tools/scripts/check_analysis_docs.py`、`python tools/scripts/check_development_docs.py`。
- [ ] 3.2 人工清单如实标注：真窗口 `8.x`、`verify_all.py` CI 双平台、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级属人工拍板、CPU 回归不冒充「规则已完整实现 / 已人工验收」，AI 不代签。
- [ ] 3.3 全部达标后本地提交（中文描述）、`openspec archive ai-milestone-closure -y`，再按总纲 `design.md` D4 / `proposal.md` 归档条件归档伞 change `ai-computer-full-completion-milestone`，确认主 specs 已合并、总纲 tasks 全勾、`docs/INDEX.md` 逐文件登记齐备。
