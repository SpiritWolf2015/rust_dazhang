# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）；`status: pending` 时 `python tools/scripts/verify_all.py` 的 `spec_gate_check()` 报红是预期 fail-closed 信号，不绕过、不回填指纹、不 self-approve。按「组 1 常量与联动尺度 → 组 2 回归 / 反向验证 / 离屏 A-B → 组 3 门禁 + 代码门 + 本地中文提交 → 组 4 真窗口人工验收（待人工 / 不标通过）」顺序推进。`w3-core` 零改动、零新增权威状态、`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump、零资产入库；本 change 只由 `client-owner` 一个 owner 实施，spec / 纪要与四件套一致性由 `spec-steward` 维护。push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. 常量与判据修订（D1 / D2）

- [x] 1.1 把 `crates/w3-render/src/gpu/mod.rs:61` 的 `CAMERA_VERTICAL_FOV_DEGREES` 与 `:444` 的区间断言由 `50.0..=70.0` 修订为允许 35°（如 `35.0..=70.0`），俯角 21°–56° 判据不动；常量仍为 `[待核]` 视觉 oracle、由人拍板，MUST NOT 把数据源 `FOV=70` 等 MPQ 派生数值写入仓库。验证：`cargo test -p w3-render --lib` 全绿，CPU 判据直接读取具名常量并复算夹角、复算值落在 21°–56° 与 35°–70°，缺常量或下界收窄回 50° 即失败。
- [x] 1.2 联动调 `crates/w3-render/src/gpu/mod.rs:66` 的 `CAMERA_EYE_SPAN_RATIO`、`crates/w3-render/src/model_geometry.rs:35` 的 `MODEL_DISPLAY_SCALE`、`crates/w3-render/src/scene.rs:425` 的 `TILE_REPEAT_WORLD`，使水平视野（`gpu/mod.rs:119-120` 的 `eye_span × tan(fovy/2) × aspect` 口径）与经典内容区同量级，不因单独改 FOV 而过度放大模型 / 纹理显粗；`ScreenProjection` 与 `Camera::matrix` 仍由同一组具名常量构造、不出现第二套投影口径。验证：`cargo test -p w3-render --lib scene_tests` 全绿，框选与拾取回归不退化；`grep` 复核尺度常量无散落字面量。

## 2. 回归、反向验证与离屏 A-B（D3）

- [x] 2.1 同步重标 `crates/w3-render/src/gpu/mod.rs:432-469` 一带的区间 / 元断言、`scene_tests.rs` 投影与平铺测试、`crates/w3-client/examples/render_probe.rs` 离屏基线，新增 CPU 回归覆盖「35° 允许下界 + 眼距 / 模型 / 纹理尺度联动口径」，并加元断言防判据退化为恒真。验证：`cargo test -p w3-render --lib` / `cargo test -p w3-client --test` 相关回归全绿。
- [x] 2.2 **反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）**：在测试内把 FOV 常量 / 区间下界退回 50° 或把联动尺度退回旧值（`MODEL_DISPLAY_SCALE=2` / `TILE_REPEAT_WORLD=8` 单独态），经真实判据路径注入，证明缺陷态「水平视野与经典内容区同量级、模型不过度放大、纹理不显粗」必失败、正式态必通过，并加元断言证明判据非恒真。验证：缺陷态断言必红、修复态全绿的命令输出留档；无法构造缺陷态时在 `design.md` 登记理由与替代证据。
- [x] 2.3 **零改动确定性回归基线**：`cargo test -p w3-core --test determinism -- --nocapture` 全绿，且 `git diff -- crates/w3-core/` 为空、`SNAPSHOT_VERSION` 不变、golden hash 不变、零版本号 bump；确认区间 / 尺度常量不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`。验证：命令输出全绿且 `w3-core` 零 diff。
- [x] 2.4 **离屏 A-B 对照**：用 `render_probe` 产出 FOV35 / 内容区 / 整窗等离屏对照（复刻本机 `target/probe_true_window.png` / `probe_fov50_window.png` / `probe_fov35_content.png` / `probe_warsmash_fov35.png` 的口径），复核水平视野与经典内容区同量级（约 1.79 倍差距收敛）、模型不过度放大、纹理不显粗、俯视树冠与完整内容区构图；**全部图留 gitignored 本机 `target/`、不入库**，不以离屏截图冒充真窗口验收。验证：离屏命令输出与目视复核留档，`git status --short` 无 PNG / MPQ 派生资产被跟踪。

## 3. 门禁、规则文档同步与代码门

- [x] 3.1 全量门禁：`cargo fmt --all` / `cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/scripts/check_encoding.py`、`python tools/scripts/check_source_conventions.py`、`python tools/scripts/check_code_budget.py`、`openspec validate fix-classic-viewport-aspect`、`python tools/scripts/verify_all.py --fingerprint fix-classic-viewport-aspect`（**如实记录指纹、本阶段不回填门禁**）、全量 `python tools/scripts/verify_all.py`（`spec_gate_check()` 因 `status: pending` 报红属预期、如实标注、不绕过）。验证：除预期 pending 信号外命令输出全绿；`>500` 字 requirement 类 WARNING 如实标注、不冒充无告警。
- [x] 3.2 **规则文档同步核对**（收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节复核结论——本 change 为**非玩法表现层 change**，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量，**无需同步**；MUST NOT 把「design 引用规则编号」冒充「规则已实现」，真窗口 4.x 人工清单仍「待人工 / 不标通过」。验证：`git diff -- docs/references/WC3-MELEE-RULES.md` 为空且与结论一致、小节非空且结论真实。
- [x] 3.3 `critic` 规格门 / 代码门复核（全清单：确定性契约、状态所有权、架构原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项）；按 `CODEBUDDY.md §9` 重走规格门，由**用户明确拍板**后由 `spec-steward` 回填 `status: approved` + `fingerprint` / `approved_by` / `date`，本阶段不 self-approve、不回填。验证：`critic` 报告 `blocker = 0`，四件套指纹实算与批准记录一致，`python tools/scripts/verify_all.py` `Verification OK`。
- [x] 3.4 完成判据与本地中文提交：`openspec validate fix-classic-viewport-aspect --strict` 通过（WARNING 如实登记）、`git status --short` 确认无 `local_data/` / MPQ 派生资产被跟踪、`git log -1 --oneline` 描述为中文（Conventional Commits 英文 type 前缀保留）。验证：全绿且工作区干净；勾选 1.x / 2.x / 3.x、在 `decision-memo.md` 追加实施证据后做本地提交。

## 4. 真窗口人工验收（待人工 / 不标通过）

- [ ] 4.1 真窗口人工清单（**待人工 / 不标通过**）：FOV 35° + 联动尺度后的经典观感、内容区视区与底部 HUD 构图、俯角 56° / 水平角 0、框选与拾取、`WindowEvent::Resized` 后内容区 aspect、模型与纹理尺度、30 Hz 冻结帧；对照用户 2026-12-12 真窗口截图与 War3 实机截图。验证：由人工逐项观察并给出结论，本阶段一律不标通过。
- [ ] 4.2 清单项保持 `- [ ]` 与「未执行 / 待人工」，如实标注、不静默跳过、不改判为通过、不用 CPU 回归或离屏 A-B 截图覆盖真窗口观感（`CODEBUDDY.md §9` / `WC3-MELEE-RULES.md §14` 第 5 条人工清单边界同理适用）；CI MUST NOT 声称已验证 GPU 或真实画面。验证：清单状态与人工反馈一致。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/scripts/verify_all.py`）、真窗口人工验收 / 归档归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive fix-classic-viewport-aspect -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 `openspec/specs/wc3-viewport-parity/spec.md` 的「经典六档相机参数化」已按本 delta 修订（FOV 区间 35°–70°、视野尺度不退化判据改为联动校准口径），其余三条 requirement 正文与 Scenario 不变、无新增近重复 capability。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 已知限制承接由后续独立 change 处理：Warsmash billboard 骨骼节点局部旋转语义（本项目装配期整棵树后仰，D4 / C6）、`UPSTREAM.md` 矩阵 T4 第四列 `viewer5/` 路径缺口（由 `docs-owner` 收口）、35° 与联动尺度的最终 `[待核]` 常量值、真窗口人工验收未执行，逐条不冒充已解决。
