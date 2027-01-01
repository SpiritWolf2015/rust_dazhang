# Tasks

## 1. 成文与规格门

- [x] 1.1 按总纲 `tasks.md` §2 第 2 项产出四件套 + `decision-memo.md`；验证：`openspec validate ai-build-placement-authority` 与 `openspec validate --all` valid、无 `Archive would refuse` INFO。
- [x] 1.2 实算并回填规格门指纹：`python tools/scripts/verify_all.py --fingerprint ai-build-placement-authority` 写入 `decision-memo.md`「## 规格门」；验证：宿主机 Python 结构门禁 + 指纹一致，完整 `verify_all.py` 由 VM 侧回传、收口按 3.2 核对，全部文件 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格。

## 2. 实现与回归

- - [x] 2.1 实现 `GameplayCommandKind::Build { worker, unit_def, cell_x, cell_y }`（kind code 43）、`message GameplayBuild`（`uint64 worker = 1` / `uint32 unit_def = 2` / `int32 cell_x = 3` / `int32 cell_y = 4` / `reserved 5 to 8`）与 `GameplayCommand.oneof` 只追加 `GameplayBuild build = 65;`（只追加 tag、既有 tag 4–13 / 33–64 与 `reserved 14 to 32` 保留、`GameplayTrain` 与 87 处 `Train` 构造点零改动），联动五处映射 / `payload.rs` 双向穷尽映射 / `PROTOCOL_VERSION` 30→31 与 `VersionMismatch`；验证：`cargo test -p w3-net` 与 payload 双向穷尽断言、旧版拒绝回归、全 workspace 编译不破。
- - [x] 2.2 实现建造占位 / 施工进度权威态与四处同步、完工前拒单；验证：`cargo test -p w3-core --lib` 与三版本号 / golden hash 重取证据。
- [x] 2.3 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 与工作区回归；验证：逐帧哈希 / 快照往返 / `first_difference()` 全绿，双平台 golden hash 逐字节比对由 VM 给结论。
- [x] 2.4 形态①反向验证（改坏验红）：测试内反例元断言或缺陷态 A-B 对照，证明旧形状表 / 缺陷态必失败、新实现必通过；无法构造缺陷态则在 `design.md` 登记理由与替代证据。

## 3. 收口与文档同步核对

- [x] 3.1 「规则文档同步核对」：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`，需同步则更新附录「规则 → 实现覆盖对照」对应行与 §15 变更记录，无需同步则写明依据；验证：`verify_all.py::rule_doc_sync_check()` 与本 change `decision-memo.md`「## 规则文档同步」结论一致，不把规则编号引用冒充已实现。
- [x] 3.2 「源码分析同步核对」：收尾回答是否需同步 `docs/analysis/**`，需同步则由 `analysis-doc-syncer` 按 `F:` owner 映射完成七段结构篇目 / 分组索引 / 逐锚说明表回写（就地更新、编号不重排），无需同步写明依据；任何新建 / 编辑 `docs/analysis/**/*.md` 的任务 MUST 声明 front matter（`status` / `owner` / `crates` / `updated`）、最近 `docs/analysis/00-索引.md` 登记位置与 `python tools/scripts/check_analysis_docs.py` 验证步骤。
- [x] 3.3 移植文档契约与同步：任何新建 / 编辑 `docs/porting/**/*.md` 的任务 MUST 声明文档类别、front matter（`status` / `owner` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 登记位置与 `python tools/scripts/check_porting_docs.py` 验证步骤；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 按上游 token `openwar3` 完成 details 条目 / 最近索引 / 对照表回写（就地更新、编号不重排），并把「## 移植文档同步」结论写进 `decision-memo.md`。
- [x] 3.4 互补口径与人工清单核对：`run_jass_ai` 仍优先、不新增第二决策源、不改 `R12.7` 已拍板 JASS 形态；真窗口 `8.x` / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 / macOS · ARM64 · 其它 rustc 一律「待人工 / 待 VM」，AI 不代签。
- [x] 3.5 全部达标后才归档本子 change 并由总纲 `tasks.md` §2 对应项勾选；验证：`openspec archive ai-build-placement-authority -y` 后主 `openspec/specs/ai-player-lockstep/spec.md` 已合并本 delta，本批（成文）不执行归档。

## Workflow follow-up

- 归档之外的人工 push、CI 双平台门禁、真窗口人工清单与双平台 golden hash 比对按 `CODEBUDDY.md §9 / §10` 由人工 / VM 完成。
