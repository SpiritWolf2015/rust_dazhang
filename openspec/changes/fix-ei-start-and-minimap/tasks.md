# Tasks

> 归属登记：单一 owner = `client-owner`（`CODEBUDDY.md §9`，可写 `crates/w3-client/` / `crates/w3-render/`）；本轮 `spec-steward` 只写 `openspec/`、不实施代码。`w3-export` 栅格化路径在 §9 表无对应 owner、不臆造，待 `decision-memo.md` Q3 拍板后再定。参考缺口 Q1 / Q2 / Q4 未拍板前，对应方案不作既定实施前提（§8 不臆造）。真窗口 8.x 人工清单一律「待人工 / 不标通过」；本机 wgpu `acquire frame: Outdated` 为已知环境限制。

## 1. 拍板前置与口径核对

- [x] 1.1 由人拍板 `decision-memo.md` 待确认项 Q1（是否需 y 翻转 / 改判主城落点、`centerOffset` 符号）与 Q2（留边锚冲突取哪个），结论回填纪要；核对依据为参考对照报告缺口③④与 `ADR 0004:24-26`，未拍板前不得冻结 `[待核]` 数值。验证：`decision-memo.md` 待确认项有明确拍板记录或如实保持待确认，四件套无「用户已确认」的无证据表述。
- [x] 1.2 由人拍板 Q3（`w3-export` 栅格化路径的 owner 归属）与 Q4（EI 无 `war3mapMap.blp` / 水色「待查」/ 迷雾叠加无完整实现的处置边界）；核对 `UPSTREAM.md:108,110,114,122` 与 `ADR 0001:49`。验证：`decision-memo.md` 对应项按「推荐 + 依据 + 代价 + 备选」如实登记，未拍板不自行放行。
- [x] 1.3 只读复核 `WC3-MELEE-RULES.md` 的 S1 / S2 / S3（`:25-27`）、N1–N6（`:40-49`）与 R1.1 / R1.4 / R1.5 / R4.1 / R10.1 / R10.5 / R11.5 / R12.1 / R12.2 / R12.4 / R12.7 / R13.4 / R13.5 / R13.6 / R13.7 真实编号与核实状态，确认 proposal / specs / design / 本文件四处口径一致。验证：逐个编号可在规则文档打开，`openspec validate fix-ei-start-and-minimap` 通过。
- [x] 1.4 核对 `export-gltf-texture-case` 归档件与本 change 的缺陷边界（该 change 只修 glTF 贴图 URI 大小写），并核对三版本号 19 不 bump、golden hash 不重取、既有 `0xe0710a1e0964aeef` 与 `0x7a88bbf91c4e2e65` 漂移不收口。验证：`crates/w3-core/src/snapshot.rs:159-160`、`crates/w3-net/src/packet.rs:97` 与 `decision-memo.md` 承重约束一致。

## 2. 主城落点与相机取景单源化（D1）

- [x] 2.1 由 `client-owner` 把 `SeatPlan::from_map` → `camera_pan(seat)` 的主城落点与开局镜头焦点统一到导出地图两个 `sloc` 的单源派生，消除 `setup.rs:34-60` 硬编码偏移在联机路径的口径差；不改 `w3-core` 命令面 / 权威状态。验证：`git diff -- crates/w3-core/` 为空、装配入口签名不变。
- [x] 2.2 为该装配写 CPU 回归：断言两席主城落在 `sloc` 投影而非任一 `ngol`（S1 / R1.1 / R4.1 / R12.1），镜头焦点由同一落点派生（R13.5），主城（建筑）/ 金矿（资源点）不生成 `Move`（R1.1 / R1.4）。验证：`cargo test -p w3-client` 对应测试全绿。
- [x] 2.3 反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）：在缺陷态把落点改回 `LOCAL_START` / 分矿位置或把镜头焦点改回 `OPENING_PAN`，断言必失败、恢复正式态后通过，元断言防恒真；保留命令输出于本机。验证：缺陷态命令输出含失败项、正式态全绿。

## 3. 轴向口径 CPU 回归锁定（D2）

- [x] 3.1 写一条 CPU 回归断言四层同轴：权威坐标 ↔ 地形高度场 / 树 / 金矿 ↔ 相机 ↔ 小地图归一化轴，共用 WC3 X/Y 水平坐标系、`centerOffset` 由 `origin` 承担、`tileSize=128` / `WORLD_SCALE=1/64`、Y 翻转至多一次（ADR 0004:24-26，参考对照「出生点 3」「小地图 2/3」）。验证：回归为纯只读断言、不持有 / 不写 `RtsMatch`，`cargo test -p w3-client` 全绿。
- [x] 3.2 反向验证（改坏验红）：缺陷态给相机或小地图单独加一次 Y 翻转 / `centerOffset` 平移，断言验红、恢复正式态通过，元断言防恒真；CPU 判据取代人工拉远复核（用户已否定）。验证：A-B 对照命令输出留本机、正式态 `first_difference()` 为 `None`。
- [x] 3.3 同源装配与回放核对：相同冻结定义 / 内容哈希 / 种子两端派生落点一致、`defs_hash` / `content_hash` 相等、逐帧哈希一致、回放不含导出数据 / 资产（S2 / R12.4 / R12.6 / R12.7）。验证：既有 `lan-playable-window` 同源装配回归全绿、`git ls-files` 无导出数据入库。

## 4. 真实小地图底图与归一化轴（D3 / D4）

- [x] 4.1 按两级来源把小地图底图改为本机合法导出地形 / 地表数据栅格化的真实底图（256×256、Nearest、`(height-1-j)` Y 翻转、崖灰 / 地表 `minimap_color` / 水深浅 / 不可玩区暗化），经既有 `minimap_backdrop(image, grid)` 接缝进入 HUD；产物留本机、不入库（S3 / R10.1 / R13.7 / ADR 0001）。验证：`cargo test -p w3-client` 底图回归全绿、`python tools/verify_all.py` 资产扫描通过。
- [x] 4.2 保留 `procedural_minimap_backdrop` 仅作显式降级，日志为英文结构化 `reason=` / `fallback=procedural_backdrop`，不静默画黑块、不冒充真地图；点击小地图只平移表现层相机、不生成权威命令（R10.5 / R13.4 / R1.4）。验证：缺图降级路径回归断言日志与 `compute_state_hash()` / `capture_snapshot()` 字节不变。
- [x] 4.3 底图 / 单位点 / `ngol` / `sloc` 图标 / 视口框 / `draw_fog_overlay` 共用同一归一化轴，与 3.1 的对齐判据逐项一致；迷雾三态网格 / 已探索层 / 当前可见仍表现层只读派生（R10.1 / R10.5 / `fog-of-war/spec.md`）。验证：归一化轴回归全绿、只有 VISIBLE 格敌方单位点进 `MinimapModel.points`。
- [x] 4.4 反向验证（改坏验红）：缺陷态把小地图归一化轴单独翻 Y、把图标 / 视口框改用另一套缩放，或把迷雾网格塞进 `Snapshot`，断言验红、恢复正式态通过。验证：缺陷态命令输出含失败项、`git diff -- crates/w3-core/` 为空。

## 5. 零改动门禁与规则文档同步

- [x] 5.1 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 作零权威状态改动的回归基线；核对三版本号 19 / `REPLAY_VERSION` 3 未 bump、golden hash 未重取、proto / `W3N1` 零改动（ADR 0002 §6-8 / ADR 0005 §3）。验证：确定性验收全绿、`git diff -- crates/w3-core/ crates/w3-net/` 为空。
- [x] 5.2 规则文档同步核对（正式规则，`CODEBUDDY.md §9` / §14 第 5 条 / `openspec/config.yaml rules.tasks`）：收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量；需同步则由 `docs-owner` 更新附录「规则 → 实现覆盖对照」对应行与 §15，无需同步则在 `decision-memo.md`「## 规则文档同步」写明依据。验证：该小节非空且结论与真实实现证据一致，不把规则编号引用冒充已实现；`python tools/verify_all.py::rule_doc_sync_check()` 对 `status: pending` 豁免，不误伤。
- [x] 5.3 收尾跑 `cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test --workspace`、`python tools/check_encoding.py`、`openspec validate fix-ei-start-and-minimap`、`python tools/verify_all.py`；Windows 上脚本改文本一律字节级写（禁 `write_text`）。验证：全绿且 `python tools/verify_all.py --fingerprint fix-ei-start-and-minimap` 指纹与成文态一致；`spec_gate_check()` 对 `status: pending` 的 fail-closed 报红属预期（p13 C11 先例），如实标注不冒充门禁全绿。

## 6. 人工验收（待人工 / 不标通过）

- [ ] 6.1 真窗口人工验收清单（**待人工**）：复跑 `python tools/dazhang.py smoke -- --windows 1`，核对主城落在 EI 两个初始出生点而非分矿、开局镜头取景、小地图为清晰真实底图、迷雾叠加与图标 / 视口框轴向一致；产出截图留本机、不入库。验证：人工填写结论前一律「未执行 / 待人工」，不标通过，不以 CPU 合成证据代签。
- [ ] 6.2 已知环境限制如实登记（**待人工**）：本机 wgpu `acquire frame: Outdated`；同机双窗口 / 跨机 LAN / 完整一局 / 像素与视觉对齐 / golden hash 双平台逐字节比对 / CI 双平台 `verify_all.py` 一律「待人工 / 待 VM」，不标通过、不声称全平台确定性已达成（ADR 0002 复核记录）。验证：`decision-memo.md` 与 `design.md` Risks 口径一致。

## Workflow follow-up

- 规格门由人拍板、`status: pending` 期间 AI 不 self-approve、不回填指纹（§8 / p13 C11 先例）。
- 人工 push / CI 双平台门禁按 `CODEBUDDY.md §4` 由人工独占；`/opsx:archive` 在验收通过后执行。
