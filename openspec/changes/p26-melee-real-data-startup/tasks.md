# Tasks — 真数据 Melee 启动的静态摆放身份派生

> 仅为提案；待 `critic` 规格门与用户批准后才能实施（纪要「## 规格门」`status: pending`）。每条任务标注唯一所有者、按依赖顺序交接，不跨 owner 混改文件；玩法依据为 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y`，验收证据独立于参考项目。真窗口 / 跨机 / 整局 / 视觉 / 跨平台一律「未执行 / 待人工」。

## 1. 内核派生与版本 19（sim-owner，D1 / D2 / D3）

- [x] 1.1 在 `RtsMatch` 创建路径按 `defs_hash` / `content_hash` / seed 与冻结静态世界确定性派生静态摆放实体、存活归属和稳定 `EntityId` 生成顺序；保留 30 Hz、Q47.16、`ExecuteFrame → PlayerId → Sequence → Arrival` 排序与既有随机流，`w3-core` 零依赖不反向依赖上层。用同源双实例逐帧哈希相等、派生实体集合一致与「只改一个身份字段」反例在帧 0 前可诊断失败验证（R1.1 / R12.4 / R12.7 / ADR 0002 §6-8 / ADR 0004）。
- [x] 1.2 把新增权威派生状态四处同步：FNV-1a 状态哈希、`SNAPSHOT_VERSION`（19）定义的快照、`restore_snapshot` 与 `first_difference()`；`SNAPSHOT_VERSION` / `SIM_VERSION` 18→19，旧 v18 快照以英文明确拒绝。用只差派生状态的两状态对照、非零帧捕获 / 恢复、内容哈希不符反例与旧快照拒绝回归验证（R12.4 / R12.7 / ADR 0002 §6-8）。
- [x] 1.3 对漏写派生状态的哈希 / 快照 / 恢复 / 诊断之一、沿用 v18 版本号或旧 golden 做反向验证（改坏验红，`CODEBUDDY.md §5` 形态①元断言或形态② A-B 对照），保留缺陷态与修复态的生产入口结果；运行 `cargo test -p w3-core --test determinism -- --nocapture`，仅按 v19 新权威契约更新实际需变更的 golden 并留存比较证据（R12.4 / R12.7 / ADR 0002）。
- [x] 1.4 复核 `is_playable_ai_target` 的「Spawn 确立的存活归属实体」判据在派生路径下继续成立，各端 `run_ai` 重算口径不变；用「派生实体未确立存活归属却成 AI 目标」缺陷态验红、两台同源对局逐帧哈希一致验证，不把中立 / 无主实体交给 AI（R1.1 / R12.4 / R12.7）。

## 2. 装配、启动与协议（每条单一 owner，D3 / D4 / D5）

- [x] 2.1（net-owner）把 `PROTOCOL_VERSION` 18→19 并在 `w3net.proto` 只追加控制字段 / 消息，保留 `W3N1` 25 B 帧头、`payload_len` / FNV-1a 覆盖、canonical 约束（`reserved` / 无 `map` / 无 float / 无 unknown 回显）。用新旧客户端 / Relay 双向版本拒绝、旧包触达新版端点、普通同版 UDP / 内存回归与 canonical 往返验证，不把本地结果写作双平台编码通过（R12.1 / R12.2 / R12.4 / ADR 0005）。
- [x] 2.2（net-owner）收缩帧 0 批接纳范围到开局实体与可玩预放，保留席位映射、中立归属、Ready 摘要绑定项（defs / content / seed / 模式 / 席表 / 规范批）与 `check_single_packet_budget`；席 1 上行、Relay 唯一封存、先写 `CommandLog` 再广播、成功提交游标不退化。逐一在生产收发测试中模拟静态 `Spawn` 被塞回批、超限、批 / Ready 乱序重传、来源 / 角色 / 摘要 / 派生身份失配、Frame 早于 Welcome 与启动期限到期；超限与失配以英文明确失败、不追加分片协议、不空补（R12.1 / R12.2 / R12.4 / R12.7 / ADR 0005）。
- [x] 2.3（net-owner）把 `DEFAULT_STARTUP_DEADLINE_TICKS` 暴露为 `w3-relay` CLI 可配置参数（默认沿用 90、非法值英文失败、普通 Relay 解析不退化），`with_deadline` / `tick()` 仍只累计认证时钟、墙钟只给失败上界。用「Hello 先于装配 vs 装配先于 Hello」A-B 对照、可配置期限长短两档与到期 `startup deadline reached` 结构化原因验证；不驱动 30 Hz 累加器、不补帧或空补（R12.2 / R12.4 / R12.5 / ADR 0002 / D4）。
- [x] 2.4（client-owner）改 `lan_melee` 入口次序：资产装配前先 `send_melee_hello` 并等有效 Welcome 绑定本席，装配后由席位 1 提交帧 0；装配层只把同一冻结输入（`injection.world` / `definitions` / `SEED` / `content_hash`）交给创建接缝，不再为静态摆放产出 `Spawn` 或本地静默注入。用「本地静默注入静态摆放」缺陷态验红、两端派生集合与帧 0 应用后实体一致、帧 0 payload ≤ 1175 验证（R1.1 / R12.2 / R12.4 / R12.7 / ADR 0005 §4）。
- [x] 2.5（w3-app 对应所有者）升级 `REPLAY_VERSION` 2→3 并同步调用点，回放只记录实际成功应用的命令序列（含唯一帧 0）、定义 / 内容身份与 seed，旧 v2 显式拒绝、不迁移。通过双模式记录 → 保存 / 加载 → 逐帧重放和 v19 快照恢复比较全部状态哈希 / 首差异，确认无 AI 决策重复、无补造开局（R11.1 / R11.4 / R12.4 / R12.5 / R12.6 / R12.7）。
- [x] 2.6（client-owner）核对 R1.4 可移动性过滤与 P24 视口不退化：框选含农民 + 建筑时只为可移动农民生成 `Move`、落点按稳定 `EntityId` 顺序；金矿 / 树木 / 建筑 / 资源点 MUST NOT 出现在 `Move` 命令集合中且位置不变。以含建筑选中集合、经典 `M` 键、反序预放与中立实体同图共存回归验证（R1.1 / R1.4 / R10.5 / R13.6）。

## 3. 真数据人工验收与复跑清单（未执行 / 待人工，不标通过）

- [x] 3.1 在仓库外合法 Echo Isles 数据与可配置期限的实际启动命令下自测同机双窗口及真人对 AI：Hello 次序、帧 0 单包预算、静态摆放派生一致性、反序 / 同标签、本席镜头 / 资源 / 迷雾、己方键鼠命令的双方权威位置与敌 / 中立隔离。记录命令、观测帧 / 位置与结果，不带资产 / 录像 / 截图入库；不可用的资源或窗口环境写「未执行」及原因，不用 CPU 替代（§14 第 5 条 / R1.4 / R10.5 / R12.1 / R12.2 / R12.4 / R12.6 / R12.7 / R13.6 / ADR 0001）。
- [x] 3.2 如实登记人工清单逐项「未执行 / 待人工」：跨机 LAN（附两端 `w3-relay` 与 `lan_melee` 启动命令清单证据项）、完整一局、像素 / 视觉对齐、跨平台确定性；分别列验收状况与复跑方式，不以 CPU 合成 / 同机结果代签、不标通过、不声称全平台确定性已达成（P4 / Q3 / ADR 0002）。
- [x] 3.3 复跑清单：`cargo test -p w3-core --test determinism -- --nocapture`、`cargo test --workspace`、`cargo fmt --all -- --check`、`python tools/check_encoding.py`、`openspec validate p26-melee-real-data-startup --strict`、`python tools/verify_all.py --fingerprint p26-melee-real-data-startup`、`python tools/verify_all.py`。逐项保存缺陷态 / 修复态证据，无法构造缺陷态在 `design.md` 补登记理由与替代证据并由 `critic` 核验（R12.2 / R12.4 / R12.5 / ADR 0002 / `CODEBUDDY.md §5`）。

## 4. 整合门禁、规则文档同步与代码门

- [x] 4.1 规则文档同步核对：按 §14 第 5 条，以实际实现证据判断并更新 `docs/references/WC3-MELEE-RULES.md` 附录「规则 → 实现覆盖对照」对应行及 §15 变更记录；如实际判断不需同步，在纪要写理由。核实 §13.7 现状、R1.4 / R10.5 / R12.1、R12.2、R12.4、R12.5、R12.7 / R13.6 覆盖与失败边界；不改 R11 判据、不把规则编号引用冒充已实现、不冒充已人工验收（R11.1 / R12.7 / §14 第 5 条）。
- [x] 4.2 交 `critic` 代码门复核资产边界（ADR 0001）、确定性四处同步与反向验证（ADR 0002）、所有权与分层、参考项目对照（清单第 12 项）、规则编号与文档同步（清单第 13 项）、P24 视口与 R1.4 过滤不退化；记录独立测试范围和限制（R12.4 / R12.6 / §14）。
- [ ] 4.3 无 blocker 后按项目要求作本地中文描述提交（Conventional Commits 英文 type 前缀保留），提交前 `cargo fmt --all -- --check` 与 `python tools/check_encoding.py` 复跑；远端同步由人执行，不代劳（CODEBUDDY.md §3 / §4 / §9）。

## Workflow follow-up

- 规格门报告与批准由人拍板后，由 `spec-steward` 回填 `status: approved` + 实算指纹 + `approved_by` + `date` + `reason`（本轮不碰、AI 不 self-approve）。
- 人工 push、Windows / Linux 双平台 CI 门禁与 golden v19 双平台逐字节比对由人执行；`openspec archive p26-melee-real-data-startup -y` 后核对四个主 specs 确已更新。
- 归档及归档后才做的步骤不计入上述复选框进度。
