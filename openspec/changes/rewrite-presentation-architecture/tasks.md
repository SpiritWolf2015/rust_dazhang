# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）；`status: pending` 时 `python tools/scripts/verify_all.py` 的 `spec_gate_check()` 报红是预期 fail-closed 信号，不绕过、不回填指纹、不 self-approve。按「组 1 常驻相机 / 场景 / 节点层 → 组 2 参考缺口与文档契约核对 → 组 3 回归 / 反向验证 / 离屏 A-B → 组 4 移植文档同步与门禁 / 代码门 / 本地中文提交 → 组 5 真窗口人工验收（待人工 / 不标通过）」顺序推进。`w3-core` 零改动、零新增权威状态、`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump、零资产入库；本 change 只由 `client-owner` 一个 owner 实施实现，四件套一致性与纪要通过 `spec-steward` 维护，移植文档同步由 `port-doc-syncer` 独立完成（`CODEBUDDY.md §9`）。push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. 常驻实例与节点层组织（D1 / D2）

- [x] 1.1 在 `crates/w3-render/src/gpu/mod.rs:206-215` 扩展 `Camera` 常驻状态（4 组矩阵、`location/rotation/inverseRotation`、`directionX/Y/Z`、`vectors[7]` / `billboardedVectorsBase[7]` / `billboardedVectors[7]`、`planes[6]`、`dirty`），所有 setter 置 dirty；`update()` 仅 dirty 时按 Warsmash 9 步重算并清 dirty，六档常量（`:53-88`）与 `VertexBufferLayout`（`:869`）在 `design.md`「## Open Questions」拍板前不擅自改写。验证：`cargo test -p w3-render --lib` 全绿，CPU 回归断言 dirty 帧重算次数与相机变化前后射线夹角、静止帧复用缓存。
- [x] 1.2 在 `crates/w3-render/src/scene.rs:425,446,1469` 把 `Scene` 常驻 BTreeMap/Vec 与 `billboard_node_groups` 组织为常驻 `instances/batchedInstances/currentXxx` 游标 / `batches` / `instanceDepthComparator` 与槽位复用：`clear()` 只置 `count=0`、`add()` 按 count 复用槽位，`build_vertices_with_occlusion` 每帧返回新 `Vec<SceneVertex>` 不再是唯一展开方式；`update()` 顺序与 `camera.update()` → 游标归零 → 内层更新 → 倒序收缩 → 深度排序一致，`camera.planes` + `testSphere` 剔除不退化。验证：`cargo test -p w3-render` 全绿，容量 / 分配计数与稳定顺序断言守住，无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源。
- [x] 1.3 建立常驻节点层：pivot / local* / world* / inverseWorld* / localMatrix / worldMatrix / parent / children / dirty，`wasReallyDirty = forced || wasDirty || parent.wasDirty || anyBillboarding || overrideWorldRotation` 使 billboard 节点每帧 `recalculateTransformation`、其余仅在 dirty 时重算；`worldMatrix = parent.worldMatrix · localMatrix` 且保留 pivot / scale、法线同步，局部旋转由相机逆旋转射线与父级逆旋转复合求出。验证：`cargo test -p w3-client` / `cargo test -p w3-render` 节点世界矩阵与局部旋转回归全绿，`cargo fmt --all` 后 `cargo fmt --all -- --check` 通过。
- [x] 1.4 在 `crates/w3-client/src/app.rs:1099-1131` 的 `render_one` 与 `crates/w3-client/src/model_assembly.rs:62-63` 的 `static_vertices` 接线为 `update → startFrame → render` 相位，每帧 `applyAtRate*` 逼近参数与 `moveToAndFace` 沿用既有表现层入口；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径。验证：`cargo test -p w3-client` 框选 / 拾取回归全绿，`git diff -- crates/w3-core/` 为空。

## 2. 参考缺口与移植文档契约核对（D3 / `rules.tasks`）

- [x] 2.1 把参考缺口（glTF 无 billboard 标志 / pivot 元数据、godot `billboard_axis_lock_pending` 未实现、Warsmash 三分支 `atan2` 轴约定无第二互证、矩阵 T4 第四列缺 `viewer5/`、固定提交 194 提交口径、Warsmash 自身未完成处、`SceneVertex` / `scene.wgsl` / 顶点布局是否零改动）逐条与 `design.md`「## 参考项目对照」缺口登记、`decision-memo.md`「## 待确认项」核对一致，回到用户拍板、不臆造标志位来源、不把 `[待核]` 数值冻结进权威定义。验证：缺口清单逐条有锚、实现无臆造标志位映射，`openspec status --change rewrite-presentation-architecture --json` 显示四件套齐全。
- [x] 2.2 按 `openspec/config.yaml` 的 `rules.tasks` 复核移植文档契约：文档类别（考古 details 篇目 / 横向对照 / 报告归档）、front matter 四字段（`status` / `owner: port-doc-syncer` / `token: warsmash` / `updated`）、最近 `docs/porting/warsmash/00-索引.md` 与 `docs/porting/00-索引.md` 的登记位置、本轮成文期 `python tools/scripts/check_porting_docs.py` 结论（`Porting docs OK`、`skeleton_ready=true files=8 violations=0 selftest=ok`、退出码 0，仅证明当前骨架合规、不冒充回写已完成），与 `decision-memo.md`「## 移植文档同步」及 `design.md`「## 参考项目对照」一致；复用豁免口径（`pending` / `waived` / `legacy-exempt` / 省略说明 / 非玩法 change 不误伤），但本 change 走规格门、不属豁免。验证：契约四要素逐条可核对、`check_porting_docs.py` 退出码 0、结论与纪要一致。

## 3. 回归、反向验证与离屏 A-B（D4 / `CODEBUDDY.md §5`）

- [x] 3.1 新增 CPU 回归覆盖「常驻槽位跨帧复用与稳定顺序」「dirty 门控的相机与节点重算」「节点层局部旋转与世界矩阵语义」三条 `#### Scenario:`，判据直接复算相机射线与局部旋转夹角、容量 / 分配计数与重算次数，并加元断言防判据退化为恒真。验证：`cargo test -p w3-render` / `cargo test -p w3-client` 相关回归全绿，`openspec validate rewrite-presentation-architecture --strict` 下各 `#### Scenario:` 有 WHEN / THEN。
- [x] 3.2 **反向验证（改坏验红，`CODEBUDDY.md §5` 形态① / ②）**：在测试内把常驻组织退化为**每帧重建顶点流**，或令**相机变化后不更新节点朝向 / 矩阵**，两类缺陷态真经生产展开路径注入，证明「常驻槽位跨帧复用」「dirty 门控的相机与节点重算」判据必失败、正式态必通过，并以元断言证明判据非恒真；缺陷态 / 修复态命令输出留档。验证：两类缺陷态断言必红、修复态全绿的输出留 gitignored 本机 `target/`；无法构造缺陷态时在 `design.md` 登记理由与替代证据。
- [x] 3.3 **零改动确定性回归基线**：`cargo test -p w3-core --test determinism -- --nocapture` 全绿，且 `git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 不 bump、golden hash 不变、零版本号 bump；确认相机位姿 / 常驻矩阵 / 节点层 / 批次槽位不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`。验证：命令输出全绿且 `w3-core` 零 diff。
- [x] 3.4 **离屏 A-B 对照**：用 `render_probe` 产出相机 yaw / pitch 两档与「每帧重建顶点流 / 常驻实例 + 节点层」的离屏对照，复核相机变化后树冠朝向随视角更新、pivot / scale 与法线不失真、完整内容区构图；**全部图留 gitignored 本机 `target/`、不入库**，不以离屏截图冒充真窗口验收。验证：离屏命令输出与目视复核留档，`git status --short` 无 PNG / MPQ 派生资产被跟踪。

## 4. 移植文档同步、门禁、规格门 / 代码门与本地中文提交（D5 / `rules.tasks`）

- [x] 4.1 **移植文档同步（tasks 全部勾选后、归档前 MUST 由 `port-doc-syncer` 完成）**：按上游 token `warsmash` → `docs/porting/warsmash/`，以九段结构、`[已核] / [待核] / [取舍] / 【待确认】` 状态标记与 `路径:行号` 锚新建 / 编辑 `docs/porting/warsmash/details/02-常驻实例与节点层.md`（取下一个空号、只增不覆盖、不重编号），front matter 四字段 `status` / `owner: port-doc-syncer` / `token: warsmash` / `updated`；回写 details 条目到最近 `docs/porting/warsmash/00-索引.md`「篇目」表与最近索引条目、`docs/porting/comparison/00-索引.md` 对照表（跨上游对照若有）、`docs/porting/reports/00-索引.md` 报告归档登记、`docs/porting/00-索引.md` 目录清单与 `docs/INDEX.md` 分层索引；`vera20k` 本主题无命中、不虚构条目，不跨 token 堆放。验证：复跑 `python tools/scripts/check_porting_docs.py` 退出码 0（LAYOUT / FRONTMATTER / INDEX / DEAD_LINK / ANCHOR / SNIPPET / NO_ASSET 全过），并把「## 移植文档同步」结论回填 `decision-memo.md`；不把推导层结论写成权威事实、与权威层冲突时回到人拍板。
- [x] 4.2 全量门禁：`cargo fmt --all` / `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/check_code_budget.py`、`openspec validate rewrite-presentation-architecture --strict`、`python tools/scripts/verify_all.py --fingerprint rewrite-presentation-architecture`（**如实记录指纹、本阶段不回填门禁**）、全量 `python tools/scripts/verify_all.py`（`spec_gate_check()` 因 `status: pending` 报红属预期、如实标注、不绕过）。验证：除预期 pending 信号外命令输出全绿；既有 `>500` 字 requirement 类 WARNING 如实标注、不冒充无告警。
- [x] 4.3 **规则文档同步核对**（收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节复核结论——本 change 为**非玩法表现层 change**，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 附录「规则 → 实现覆盖对照」与参考项目数量，**无需同步**；MUST NOT 把「design 引用规则编号」冒充「规则已实现」，真窗口 5.x 人工清单仍「待人工 / 不标通过」。验证：`git diff -- docs/references/WC3-MELEE-RULES.md` 为空且与结论一致、小节非空且结论真实。
- [x] 4.4 四件套一致性回查（`CODEBUDDY.md §8`）：proposal 的 Scope ↔ `specs/3d-rendering/spec.md` 的 `#### Scenario:` ↔ design 的 alternatives /「## 参考项目对照」↔ 本 tasks 步骤互不打架；`decision-memo.md` 三必填小节非空、每条承重约束带锚、「## 移植文档同步」已填、「## 规格门」置末尾且 `status: pending`。验证：`critic` 规格门报告（清单第 7 / 10 / 12 项）后由**用户明确拍板**，再由 `spec-steward` 回填 `status: approved` + `fingerprint` / `approved_by` / `date`，本阶段不 self-approve、不回填。
- [ ] 4.5 `critic` 代码门（全清单：确定性契约、状态所有权、架构原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项）与本地中文提交：`git status --short` 确认无 `local_data/` / MPQ 派生资产被跟踪、`git log -1 --oneline` 描述为中文（Conventional Commits 英文 type 前缀保留）。验证：`critic` 报告 `blocker = 0`、四件套指纹实算与批准记录一致，`python tools/scripts/verify_all.py` `Verification OK`、工作区干净。

## 5. 真窗口人工验收（待人工 / 不标通过）

- [ ] 5.1 真窗口人工清单（**待人工 / 不标通过**）：常驻实例 + 节点层重写后树 / 装饰物朝向随相机平移 / 缩放 / 旋转的观感、与 Warsmash 开局截图 / War3 实机的一致性、pivot / scale 与法线、俯角 56° / FOV 35° / 水平方位 -90°、框选与拾取、`WindowEvent::Resized` 后内容区 aspect、30 Hz 冻结帧、高刷下逻辑帧恒定。验证：由人工逐项观察并给出结论，本阶段一律不标通过。
- [ ] 5.2 清单项保持 `- [ ]` 与「未执行 / 待人工」，如实标注、不静默跳过、不改判为通过、不用 CPU 回归或离屏 A-B 截图覆盖真窗口观感（`CODEBUDDY.md §9`）；CI MUST NOT 声称已验证 GPU 或真实画面。验证：清单状态与人工反馈一致。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/scripts/verify_all.py`）、真窗口人工验收 / 归档归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive rewrite-presentation-architecture -y` 须在规格门 `status: approved` + 代码门 + 移植文档同步（4.1）+ 人工 push / CI 之后执行，由人确认主 `openspec/specs/3d-rendering/spec.md` 已按本 delta 的 `## ADDED Requirements` 增补三条 requirement，既有 requirement 正文与 Scenario 不变、无新增近重复 capability。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 已知限制承接由后续独立 change 处理：`SceneVertex` / `scene.wgsl` / 顶点布局是否零改动（回到人拍板）、glTF 无 billboard 标志 / pivot 元数据（须由用户拍板是否另起资产管线 change）、godot `billboard_axis_lock_pending`、Warsmash 三分支角公式无第二互证、`UPSTREAM.md` 矩阵 T4 第四列 `viewer5/` 路径缺口（由 `docs-owner` 收口）、固定提交 194 提交口径与 `W/` 锚行号未复核、`SNAPSHOT_VERSION` 存量口径差、真窗口人工验收未执行，逐条不冒充已解决。
