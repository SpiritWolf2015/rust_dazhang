# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）；`status: pending` 时 `python tools/scripts/verify_all.py` 的 `spec_gate_check()` 报红是预期 fail-closed 信号，不绕过、不回填指纹、不 self-approve。按「组 1 装配期后仰退场与分组 → 组 2 逐帧接缝实现 → 组 3 回归 / 反向验证 / 离屏 A-B → 组 4 门禁 + 代码门 + 本地中文提交 → 组 5 真窗口人工验收（待人工 / 不标通过）」顺序推进。`w3-core` 零改动、零新增权威状态、`SNAPSHOT_VERSION` 仍 12、golden hash 不变、零版本号 bump、零资产入库；本 change 只由 `client-owner` 一个 owner 实施，四件套一致性与纪要通过 `spec-steward` 维护。push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. 装配期后仰退场与「pivot + 局部偏移」分组（D1 / D3）

- [ ] 1.1 让 `crates/w3-client/src/model_assembly.rs:229,252-255,303-306` 的 `TREE_BILLBOARD_TILT_DEGREES` 装配期整树后仰与 `face_opening_camera` 调用退场，改为按 `ModelClass::Tree`（`:73,118`）既有分类保留「pivot + 局部偏移」顶点组元数据（表现层只读派生、非权威状态）；`camera.rs::opening_camera_azimuth()` 仅作口径核对、不改相机常量，俯角 56° / FOV 35° / 眼距约 26.7 / 水平方位 -90° / 内容区 aspect 2.505 一律不变。验证：`cargo test -p w3-client --lib` 全绿，`grep` 复核装配期后仰不再作用于 `static_vertices.extend` 前的顶点、`fix-classic-viewport-aspect` 四件套 diff 为空。
- [ ] 1.2 把参考缺口（glTF 无 billboard 标志 / pivot 元数据、godot `billboard_axis_lock_pending` 未实现、Warsmash 三分支 `atan2` 角公式无第二互证、矩阵 T4 第四列缺 `viewer5/` 路径）逐条与 `design.md`「## 参考项目对照」缺口登记和 `decision-memo.md`「待确认项」核对一致，回到用户拍板、不臆造标志位来源；不在实现里写死 `[待核]` 经典事实。验证：缺口清单逐条有锚、实现无臆造标志位映射，`openspec status --change fix-tree-billboard-node-rotation --json` 显示四件套齐全。

## 2. 逐帧节点 billboard 的既有接缝实现（D1 / D2）

- [ ] 2.1 在 `crates/w3-render/src/scene.rs:1245-1249` 的 `build_vertices_with_occlusion(terrain, Option<&Camera>)` 每帧只读派生接缝内，由相机位姿导出逆旋转射线（Warsmash `billboardedVectors[6]` 语义）并与节点父级逆旋转复合求局部旋转，围绕 pivot 展开局部偏移顶点组、法线同步旋转，遮挡剔除仍用同一 `Option<&Camera>`；稳定顺序、无墙钟 / `HashMap` 迭代顺序 / 表现层独立随机源。验证：`cargo test -p w3-render --lib` 全绿，相机变化前后顶点组位置与法线可复算、稳定顺序断言不退化。
- [ ] 2.2 确认 `SceneVertex`（`scene.rs:160-172`，15 分量 / 60 字节 `bytemuck::Pod`）、`scene.wgsl` 的 `Globals` / `vs_main` / `VertexInput`、`gpu/mod.rs:869-870` 的 `VertexBufferLayout` 与 `static_model_vertices`（`:261-263`, `:1208-1209`）均零改动；`ScreenProjection` / `Camera::matrix` 仍同源、框选与拾取不出现第二套投影口径。验证：`git diff -- crates/w3-render/src/shaders/scene.wgsl crates/w3-render/src/gpu/mod.rs` 为空，框选 / 拾取回归全绿。

## 3. 回归、反向验证与离屏 A-B（D4 / `CODEBUDDY.md §5`）

- [ ] 3.1 同步重标 `crates/w3-client/src/model_assembly.rs:601,626` 一带既有装配期后仰断言，新增 CPU 回归覆盖「相机变化后逐帧重算朝向」「相机射线 / 逆旋转语义」「既有顶点布局零改动」，并加元断言防判据退化为恒真；判据直接复算相机射线与局部旋转夹角。验证：`cargo test -p w3-client` / `cargo test -p w3-render` 相关回归全绿，`openspec validate fix-tree-billboard-node-rotation --strict` 下各 `#### Scenario:` 有 WHEN / THEN。
- [ ] 3.2 **反向验证（改坏验红，`CODEBUDDY.md §5` 形态①/②）**：在测试内把逐帧展开退化为**装配期整树后仰**，或令**相机变化后 billboard 不更新**，两类缺陷态真经生产展开路径注入，证明「相机变化后逐帧重算朝向」判据必失败、正式态必通过，并以元断言证明判据非恒真；缺陷态 / 修复态命令输出留档。验证：两类缺陷态断言必红、修复态全绿的输出留 gitignored 本机 `target/`；无法构造缺陷态时在 `design.md` 登记理由与替代证据。
- [ ] 3.3 **零改动确定性回归基线**：`cargo test -p w3-core --test determinism -- --nocapture` 全绿，且 `git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 仍 12、golden hash 不变、零版本号 bump；确认相机位姿 / 局部旋转 / 顶点组不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`。验证：命令输出全绿且 `w3-core` 零 diff。
- [ ] 3.4 **离屏 A-B 对照**：用 `render_probe` 产出相机 yaw / pitch 两档与装配期后仰 / 逐帧 billboard 的离屏对照，复核相机变化后树冠朝向随视角更新、法线与 pivot / scale 不失真、完整内容区构图；**全部图留 gitignored 本机 `target/`、不入库**，不以离屏截图冒充真窗口验收。验证：离屏命令输出与目视复核留档，`git status --short` 无 PNG / MPQ 派生资产被跟踪。

## 4. 门禁、规格门 / 代码门与本地中文提交（D5）

- [ ] 4.1 全量门禁：`cargo fmt --all` / `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/check_code_budget.py`、`openspec validate fix-tree-billboard-node-rotation --strict`、`python tools/scripts/verify_all.py --fingerprint fix-tree-billboard-node-rotation`（**如实记录指纹、本阶段不回填门禁**）、全量 `python tools/scripts/verify_all.py`（`spec_gate_check()` 因 `status: pending` 报红属预期、如实标注、不绕过）。验证：除预期 pending 信号外命令输出全绿；`>500` 字 requirement 类 WARNING 如实标注、不冒充无告警。
- [ ] 4.2 **规则文档同步核对**（收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节复核结论——本 change 为**非玩法表现层 change**，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量，**无需同步**；MUST NOT 把「design 引用规则编号」冒充「规则已实现」，真窗口 5.x 人工清单仍「待人工 / 不标通过」。验证：`git diff -- docs/references/WC3-MELEE-RULES.md` 为空且与结论一致、小节非空且结论真实。
- [ ] 4.3 四件套一致性回查（`CODEBUDDY.md §8`）：proposal 的 Scope ↔ `specs/3d-rendering/spec.md` 的 `#### Scenario:` ↔ design 的 alternatives /「## 参考项目对照」↔ 本 tasks 步骤互不打架；`decision-memo.md` 三必填小节非空、每条承重约束带锚、「## 规格门」置末尾且 `status: pending`。验证：`critic` 规格门报告（清单第 7 / 10 / 12 项）后由**用户明确拍板**，再由 `spec-steward` 回填 `status: approved` + `fingerprint` / `approved_by` / `date`，本阶段不 self-approve、不回填。
- [ ] 4.4 `critic` 代码门（全清单：确定性契约、状态所有权、架构原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项）与本地中文提交：`git status --short` 确认无 `local_data/` / MPQ 派生资产被跟踪、`git log -1 --oneline` 描述为中文（Conventional Commits 英文 type 前缀保留）。验证：`critic` 报告 `blocker = 0`、四件套指纹实算与批准记录一致，`python tools/scripts/verify_all.py` `Verification OK`、工作区干净。

## 5. 真窗口人工验收（待人工 / 不标通过）

- [ ] 5.1 真窗口人工清单（**待人工 / 不标通过**）：逐帧 billboard 后树 / 装饰物朝向随相机平移 / 缩放 / 旋转的观感、与 Warsmash 开局截图 / War3 实机的一致性、pivot / scale 与法线、俯角 56° / FOV 35° / 水平方位 -90°、框选与拾取、`WindowEvent::Resized` 后内容区 aspect、30 Hz 冻结帧；对照用户 2026-12-13 两张截图。验证：由人工逐项观察并给出结论，本阶段一律不标通过。
- [ ] 5.2 清单项保持 `- [ ]` 与「未执行 / 待人工」，如实标注、不静默跳过、不改判为通过、不用 CPU 回归或离屏 A-B 截图覆盖真窗口观感（`CODEBUDDY.md §9`）；CI MUST NOT 声称已验证 GPU 或真实画面。验证：清单状态与人工反馈一致。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/scripts/verify_all.py`）、真窗口人工验收 / 归档归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive fix-tree-billboard-node-rotation -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 `openspec/specs/3d-rendering/spec.md` 已按本 delta 的 `## ADDED Requirements` 增补三条 requirement，既有 `Render from read-only simulation view` 等 requirement 正文与 Scenario 不变、无新增近重复 capability。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 已知限制承接由后续独立 change 处理：glTF 无 billboard 标志 / pivot 元数据（须由用户拍板是否另起资产管线 change）、godot `billboard_axis_lock_pending`、Warsmash 三分支角公式无第二互证、`UPSTREAM.md` 矩阵 T4 第四列 `viewer5/` 路径缺口（由 `docs-owner` 收口）、真窗口人工验收未执行，逐条不冒充已解决。
