# Tasks

## 1. FDF / 字体导出与 FDF 布局解析收口

- [x] 1.1 在既有 `w3-export` 离线导出分层上新增从本机合法 MPQ 导出 FDF / 界面明文与本机客户端导出字体的能力（可选本机导出目录、由 gitignored 配置提供路径），产物 MUST NOT 入库 / 随发行物分发，MUST NOT 并入内容读取层或让 `w3-core` 反向依赖导出组件；`Cargo.lock` 零新增 Java / LibGDX / Netty 依赖（S1–S6 / R13.7 / ADR 0001 路径 A / ADR 0004 / 设计 D1）。验证：`cargo test -p w3-export` 导出器自测与端到端落盘用例全绿、VM Linux 环境下含 FDF / 字体导出回归一次（仅能读 MPQ 字节、不依赖上游工具链）、`git ls-files` 零 FDF 明文 / UI PNG / 字体资产命中、`git diff -- crates/w3-core/` 为空。
- [x] 1.2 收口 FDF 布局解析与表现层只读派生：框架节点 / 锚点 / 继承 / 分辨率无关布局按稳定序产出只读矩形与皮肤槽位映射，MUST NOT 进权威状态 / FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 24）/ `first_difference()`，不引入 `f64` 权威坐标 / `HashMap` 迭代 / 墙钟（R13.6 / R13.7 / ADR 0002 / 设计 D2）。验证：双实例同一份 FDF 两次解析布局逐字段相同、逐帧 `compute_state_hash()` / `capture_snapshot()` 一致且 `first_difference()` 为 `None`、`cargo test -p w3-client` 布局用例全绿。
- [x] 1.3 补该组缺源 / 非法格式显式降级与零改动判据：FDF 缺失 / 解码失败 / 截断 / 锚点循环继承时以英文结构化 `key=value` 日志明确报告并降级到既有程序化皮肤，既有行为逐字节不变；配置新增可选键缺失时同样显式降级、不静默回落合成默认（ADR 0002 / `CODEBUDDY.md §3` / 设计 D5）。验证：`cargo test -p w3-content` / `cargo test -p w3-client` 降级用例全绿、逐帧哈希与快照字节不变、模拟推进与 30 Hz 整数帧不变。

## 2. 前置菜单经典皮肤收口

- [x] 2.1 在既有只读 `MenuState` → `MenuAction` 菜单层与 winit + egui-wgpu overlay 宿主上收口用本机导出 UI PNG 与 FDF 布局投影拼装的经典皮肤，替换 egui 默认控件外观；MUST NOT 新写窗口宿主 / 第二套呈现管线 / 命令来源标记，选族 / 颜色 / 队伍 / 血量百分比 / 地图选项字段不变，皮肤资源 MUST NOT 入库（S1 / R13.1 / R13.6 / ADR 0001 / 设计 D3）。验证：逐屏主菜单 → 局域网大厅 → 新建 / 加入 → 房间的动作序列与无皮肤基线逐字段相同、`cargo test -p w3-client` 菜单用例全绿、`git ls-files` 零 UI PNG / FDF 明文命中。
- [x] 2.2 补菜单皮肤缺失 / 非法资源逐槽降级与只读边界判据：单张解码失败仅该槽降级、其余槽继续加载，英文日志含槽位与 `scope=presentation_only` 一类原因；皮肤 MUST 为表现层只读派生、不进权威态 / 哈希 / 快照（R13.6 / ADR 0002 §5 / 设计 D5）。验证：`cargo test -p w3-client` 菜单降级用例全绿、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不因皮肤资源变化而改变、`cargo fmt --all -- --check` 通过。

## 3. CJK 字体与中文 i18n 收口

- [x] 3.1 运行时加载玩家本机合法客户端导出字体（由 gitignored 配置提供路径、MUST NOT 入库 / 冻结进编译期常量），把 `i18n` 文案由 ASCII 扩为中文；MUST NOT 进日志 / 权威状态 / 状态哈希 / 快照，字体许可证与 GPLv3 兼容性、ADR 0001 复核结论由人工核对并在 `NOTICE.md` 登记（`CODEBUDDY.md §10` 人工独占）（R13.1 / R13.6 / ADR 0001 / ADR 0004 / 设计 D4）。验证：中文上屏无 CJK 缺字方框的 CPU / 静态断言、`git ls-files` 零字体资产命中、`NOTICE.md` 登记与人工核对结论一致；缺字体中性回落到 `default_fonts` + ASCII 且日志明确报告。
- [x] 3.2 补文案语言不改命令面与 R1.4 分层可移动性过滤的零改动判据：ASCII / 中文 / 缺源中性回落三路径经同一输入翻译链产出逐字段相同的既有命令面命令、不带命令来源标记、不反写权威状态；金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`；UI 文案走 i18n、不进日志 / 哈希 / 快照（R1.4 / R13.1 / R13.6 / ADR 0002 / 设计 D4）。验证：`cargo test -p w3-client` 命令卡 / 输入过滤用例全绿、三路径逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节一致、`cargo fmt --all -- --check` 通过。

## 4. ADR 0002 验收与反向验证（改坏验红）

- [x] 4.1 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并核对六项 ADR 0002 契约（`SimFixed` Q47.16 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / 唯一状态所有者）、`W3N1` 25 字节头 + protobuf canonical 与三版本号当前 24、golden hash `0x04767bcef9797bc6`；仅实施期确需新增权威字段 / 改线格式时才同步四处（`compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()`）、bump 全套、旧版本明确拒绝、golden hash 两次实跑重取，否则按 M6 / M7 先例不 bump 并登记理由（ADR 0002 §6-8 / ADR 0005 §3 / 设计 D6）。验证：确定性硬门禁全绿、快照往返 / 旧版本拒绝回归通过、复核记录与实跑值一致并登记 `decision-memo.md`。
- [x] 4.2 补反向验证（改坏验红）形态①：刻意把 FDF 布局矩形 / 皮肤槽位 / 字体字节 / 中文 i18n 文案漏进权威状态或哈希 / 快照、把布局消费顺序改成不稳定、把缺源降级改成静默伪造布局、把 R1.4 可移动性过滤改成不过滤，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加测试内反例元断言防恒真（R1.4 / R13.6 / ADR 0002 / `CODEBUDDY.md §5` / 设计 D2 / D5）。验证：`cargo test -p w3-core` / `cargo test --workspace --no-fail-fast` 全绿、元断言证明判据非恒真。
- [x] 4.3 补反向验证形态② A-B 对照与零资产 / 只读边界：对不稳定布局序、字体 / 真值冻结进编译期常量、菜单动作由皮肤状态驱动、FDF 字段冻结进权威定义等缺陷态做 A-B 改坏验红，保留命令输出与逐字节恢复记录登记在 `decision-memo.md`；表现层 MUST 只读消费权威派生、MUST NOT 反写模拟状态，零 FDF 明文 / UI PNG / 字体 / 导出数据 / 录像样本入库（ADR 0001 / ADR 0002 / `CODEBUDDY.md §5`）。验证：A-B 输出与恢复记录登记完整、`cargo fmt --all -- --check` 与 `python tools/scripts/check_code_budget.py` 通过；无法构造缺陷态的项在 `design.md` 登记理由与替代证据。

## 5. 1.0 范围 / 规则文档 / 移植文档同步

- [x] 5.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 与 P3「正式扩 1.0 范围 + M8」应更新 §0 范围表述、§13.7 现状补记、§15 变更记录与附录「规则 → 实现覆盖对照」R13 行末列实现状态，在 `decision-memo.md` 的「## 规则文档同步」小节给出结论；按 §14 第 2 条注明日期（2026-12-20）与依据（用户拍板），不改 S1–S6 与 N1–N6 既有条文编号 / 状态标记 / 参考项目数量（仍五个），不静默纳入 C 类待拍板边界（§14 第 2 条 / §14 第 5 条 / 设计 D7）。验证：`decision-memo.md` 该小节结论非空且真实、`openspec validate --specs` 通过、`rule_doc_sync_check()` 结构门禁通过。
- [x] 5.2 范围与里程碑文档同步：按 P3 同步 `docs/decisions/0003-scope.md` 修订记录与 `docs/roadmap/1.0-gameplay-milestones.md` 的 M8 行 / §8 进度登记，并核对 `config.toml.example` 与 `NOTICE.md` 按变更如实同步（ADR 0001 / ADR 0003 / `CODEBUDDY.md §6` / 设计 D7）。验证：M8 行与 §8 登记存在且口径与四件套一致、`git diff -- .github/` 为空、`python tools/scripts/check_encoding.py` 通过。
- [x] 5.3 移植文档同步核对：本 change 命中 `UPSTREAM.md` 矩阵 T4 / T5 的 `WarsmashModEngine` FDF / UI 语义，apply 期由 `warsmash-archaeologist` 出带 `路径:行号` 锚的考古对照报告后，由 `port-doc-syncer` 按 token `warsmash` 在归档前完成 `docs/porting/warsmash/` 的 details 条目 / 最近 `docs/porting/00-索引.md` 登记 / 对照表就地回写并补登记到 `decision-memo.md`「## 移植文档同步」小节。**移植文档契约**：文档类别为 warsmash details 条目（token `warsmash`），front matter 必备 `status` / `owner` / `token` / `updated`，最近索引登记位置为 `docs/porting/00-索引.md` 的 details 条目 / 最近索引 / 对照表对应段，就地更新、编号不重排，验证步骤为 `python tools/scripts/check_porting_docs.py`（设计 D7 / `openspec/config.yaml` rules.tasks / `docs/porting/00-索引.md` 写作约定）。验证：该小节非空且与结论一致、`git diff -- docs/porting/` 与 token 映射一致、`check_porting_docs.py` 结论登记完整。

## 6. 归档前门禁与人工验收边界

- [x] 6.1 汇总历期 change 的「真窗口 8.x 待人工」清单为一份人工逐项给结论的清单，覆盖同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台七类；每项标「通过 / 未执行 / 待人工」三态之一并给复跑方式，未标通过一律如实登记（S1 / S2 / R12.4 / §14 第 5 条 / 里程碑 `:57,:71-73` / 设计 D7）。验证：`decision-memo.md` 人工清单七类逐项有结论与复跑方式、`openspec validate --all` 通过。
- [x] 6.2 核对「不以 CPU 回归 / 离屏截图 / 同机结果代签」与人工责任边界：CPU 回归全绿 / 离屏截图 / 同机双窗结果 MUST NOT 冒充真窗口验收通过或「规则已完整实现 / 已人工验收」；双平台 golden hash 逐字节比对 / CI 双平台 `verify_all.py` / macOS、ARM64、其它 rustc 版本确定性一律「待人工 / 待 VM」、不标通过，远端同步与字体许可证拍板人工独占（ADR 0002 / `CODEBUDDY.md §4 / §10` / 设计 D4 / D7）。验证：清单结论与 `WC3-MELEE-RULES.md` §15 变更记录 / 附录 R13（`:413`）行末列口径一致、`git diff -- .github/` / `-- tools/` 为空。
- [x] 6.3 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_commit_messages.py`、`git ls-files` 无 FDF 明文 / UI PNG / 字体 / 录像 / 导出数据 / 资产入库、编码 / 代码规模基线；七份 delta spec 合并进主 specs 时按 M3–M7 先例就地收口历史口径、不追溯改写归档件；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过，远端同步由人工执行（设计 D4 / D6 / D7 / `CODEBUDDY.md §4 / §9 / §10`）。验证：门禁输出与人工清单登记在 `decision-memo.md`、`openspec validate --all` 通过、规格门指纹回填后 `spec_gate_check()` 保持锁定。

## Workflow follow-up

- 归档时把七份 delta spec（新增 `fdf-ui-layout` / `classic-menu-skin` / `cjk-i18n`，MODIFIED `native-asset-export` / `content-import` / `rts-command-hud` / `playable-window-entry`）合并进主 specs（含 MODIFIED 收口），并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，远端同步 / CI 双平台门禁 / 真窗口人工验收 / 字体许可证拍板由人工执行；`critic` 代码门待 apply 完成后复核。
