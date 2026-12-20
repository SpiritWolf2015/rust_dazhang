# Tasks

## 1. client-server 生命周期 / 席位 / 帧批 / 断线重连收口

- [x] 1.1 在既有 `w3-relay` 会话令牌式席位授权与 `join`/`start` 生命周期、`MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 帧编排、`FrameScheduler` / `pop_ready()` → `apply_frame` 接缝上收口「全端到齐再推进」轮次语义与席位→订单执行器映射；帧批 MUST 仍只含玩家输入命令 / 握手恢复控制 / 校验值、MUST NOT 传游戏状态 / 成为第二状态所有者，会话令牌 / 席位元数据 / 服务器节奏计数 MUST NOT 进权威状态 / 哈希 / 快照（S1 / R12.1 / R12.2 / R12.5 / R12.7 / ADR 0002 / ADR 0005 / 设计 D1）。验证：`cargo test -p w3-net` / `cargo test -p w3-relay` 生命周期与帧批内容用例全绿、`W3N1` 25 字节头字节布局对照、`git diff -- crates/w3-core/` 为空。
- [x] 1.2 收口断线重连追帧游标：以最后成功应用帧为补发依据，重复登记保持原席位、收包 / 排队 / 失败应用 MUST NOT 推进提交游标；`RejoinController` 降级 / 只读相位显式失败、不静默本地代跑，回放加载走 `apply_replay`、断线补帧走 `ClientSession` 两条路径互不注入帧流（R12.4 / R12.5 / ADR 0002 / ADR 0005 / 设计 D1 / D2）。验证：`crates/w3-client/tests/rejoin_fallback.rs` 相位与只读门用例、`cargo test -p w3-net` 补帧用例全绿，追上时逐帧哈希与正常路径同源。
- [x] 1.3 补该组 CPU 回归与零改动基线判据：授权→`start`→唯一帧 0→按帧广播→重连追帧→回放加载同序列逐帧 `compute_state_hash()` / `capture_snapshot()` 一致、`first_difference()` 为 `None`；AI 决策各端 `run_ai` 重算、不进联机 `CommandBatch`、AI 席位由冻结开局命令目标指定（§0.3 T5 三口径 / R12.7）。验证：新增判据与 `cargo test -p w3-core --test determinism -- --nocapture` 作零改动基线全绿、`cargo test --workspace --no-fail-fast` 全绿。

## 2. 回放保存加载 / 变速 / 多视角收口

- [x] 2.1 在 `w3-app::replay.rs` 既有头部身份 + 已应用帧流地基上收口保存 / 加载：严格校验 magic / `REPLAY_VERSION`（当前 3）/ 长度 / 帧数 / 帧号严格递增与 `defs_hash` / `content_hash` / seed 同源，拒绝非法格式或异源录像、零帧应用时目标 tick / 哈希 / 快照不变；录像 MUST NOT 含暴雪资产 / 导出数据 / 录像样本（S2 / R12.4 / R12.6 / ADR 0001 / ADR 0002 / 设计 D2）。验证：`crates/w3-app/tests/replay_roundtrip.rs` 往返与逐帧哈希一致、异源 / 截断 / 旧版拒绝用例全绿，`git ls-files` 零录像样本命中。
- [x] 2.2 收口 `w3-client::viewing` 整数分子 / 分母倍率变速与 `ViewSeat` 多视角 / `SpectatorRegistry` 观战席位：变速 MUST 只作用于回放观看、MUST NOT 接入联机 `FrameAccumulator` / `RtsMatch::step()` / 命令稳定排序，视角 / 席位 MUST 为表现层只读派生、观战席零权威命令提交（S2 / R12.3 / R12.5 / R10.5 / ADR 0002 / 设计 D2）。验证：`crates/w3-client/tests/viewing_session.rs` 倍率 / 多视角用例、各倍率与视角下逐帧哈希与快照一致、`git diff -- crates/w3-core/` 为空。
- [x] 2.3 补该组「参考缺口如实登记」核对：回放 / 快照上游无载体、保存加载 / 变速 / 多视角契约细节需人拍板、不臆造；不照搬 vera20k JSON diagnostic replay / openwar3 `.o3r` / host 权威 / WebRTC，ADR 0002 / ADR 0005 契约不得据参考项目放宽（设计 D2 / D6 / `UPSTREAM.md:106,114`）。验证：`design.md`「## 参考项目对照」与 `decision-memo.md` 待确认项对齐、`w3net.proto` / 命令变体 / 帧阶段零改动、`openspec validate m7-network-replay-input` 通过。

## 3. 命令卡 / 快捷键真值核对

- [x] 3.1 把 `command-hotkeys` / `rts-command-hud` 的命令卡 12 格 / 经典布局键位 / 两级 chords 具体绑定接到运行时读玩家本机合法导出 SLK 命令卡热键字段或原版客户端的核对通路；具体键位字母 / grid 布局 / `CustomKeys` 支持程度保持 `[待核]`、MUST NOT 冻结进编译期常量 / 权威定义 / 仓库，缺源数据中性回落且既有行为逐字节不变（R13.1 / R13.2 / R13.6 / §14 第 2 条 / ADR 0001 路径 A / ADR 0004 / 设计 D3）。验证：真值注入与中性回落双路径 CPU 回归、合成原创键位表不冒充原版真值、`git ls-files` 无导出表 / 原版字段名入库。
- [x] 3.2 补键盘与命令卡点击等价、R1.4 分层可移动性过滤与零改动判据：两者经同一输入翻译链产出逐字段相同的既有命令面命令、不带命令来源标记、不反写权威状态；金矿 / 树木 / 建筑 / 资源点 MUST NOT 响应 `Move`、框选含建筑时只为可移动单位生成 `Move`；UI 文案走 i18n、不进日志 / 哈希 / 快照（R1.4 / R13.1 / R13.2 / R13.6 / ADR 0002 / 设计 D3）。验证：`cargo test -p w3-client` 命令卡 / 输入过滤用例全绿、逐帧 `compute_state_hash()` 与 `capture_snapshot()` 字节不因输入来源或真值注入变化、`cargo fmt --all -- --check` 通过。

## 4. 统一清人工验收清单

- [x] 4.1 汇总历期 change 的「真窗口 8.x 待人工」清单为一份人工逐项给结论的清单，覆盖同机双窗、真人对 AI、跨机 LAN、完整一局、像素 / 视觉对齐、双平台 golden hash 比对、CI 双平台七类；每项标「通过 / 未执行 / 待人工」三态之一并给复跑方式，未标通过一律如实登记（S1 / S2 / R12.4 / §14 第 5 条 / 里程碑 `:57,:71-73` / 设计 D4）。验证：`decision-memo.md` 人工清单七类逐项有结论与复跑方式、`openspec validate --all` 通过。
- [x] 4.2 核对「不以 CPU 回归 / 离屏截图 / 同机结果代签」与人工责任边界：CPU 回归全绿 / 离屏 `render_headless_rgba` 截图 / 同机双窗结果 MUST NOT 冒充真窗口验收通过或「规则已完整实现 / 已人工验收」；双平台 golden hash 逐字节比对 / CI 双平台 `verify_all.py` / macOS、ARM64、其它 rustc 版本确定性一律「待人工 / 待 VM」、不标通过，`git push` 等远端同步人工独占（ADR 0002 / `CODEBUDDY.md §4 / §10` / 设计 D4）。验证：清单结论与 `WC3-MELEE-RULES.md` §15 变更记录 / 附录 R12（`:412`）、R13（`:413`）行末列口径一致、`git diff -- .github/` / `-- tools/` 为空。

## 5. ADR 0002 验收与反向验证（改坏验红）

- [x] 5.1 按 `CODEBUDDY.md §5` 重跑 `cargo test -p w3-core --test determinism -- --nocapture`，并核对六项 ADR 0002 契约（`SimFixed` Q47.16 / 30 Hz 整数帧 / `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序 / FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照 / 唯一状态所有者）、`W3N1` 25 字节头 + protobuf canonical 与三版本号当前 24、golden hash `0x04767bcef9797bc6`；仅实施期确需新增权威字段 / 改线格式时才同步四处（`compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()`）、bump 全套、旧版本明确拒绝、golden hash 两次实跑重取，否则按 M6 先例不 bump 并登记理由（ADR 0002 §6-8 / ADR 0005 §3 / 设计 D5）。验证：确定性硬门禁全绿、快照往返 / 旧版本拒绝回归通过、复核记录与实跑值一致并登记 `decision-memo.md`。
- [x] 5.2 补反向验证（改坏验红）形态①：刻意把观看倍率接入联机帧推进、让多视角 / 观战席位 / 命令卡真值漏进权威状态或哈希 / 快照、把追帧游标与回放加载互相注入帧流、把帧批改成携带游戏状态、把 R1.4 可移动性过滤改成不过滤，断言内容身份敏感性与 `first_difference()` 回归必失败、恢复后必通过，并加测试内反例元断言防恒真（R1.4 / R12.4 / R12.5 / R13.6 / ADR 0002 / `CODEBUDDY.md §5` / 设计 D1–D3）。验证：`cargo test -p w3-core` / `cargo test --workspace --no-fail-fast` 全绿、元断言证明判据非恒真。
- [x] 5.3 补反向验证形态② A-B 对照与零资产 / 只读边界：对不稳定席位序、观战席提交权威命令、变速作用于 lockstep、真值冻结进编译期常量等缺陷态做 A-B 改坏验红，保留命令输出与逐字节恢复记录登记在 `decision-memo.md`；表现层 MUST 只读消费权威派生、MUST NOT 反写模拟状态，零录像 / 导出数据 / 资产入库（ADR 0001 / ADR 0002 / `CODEBUDDY.md §5`）。验证：A-B 输出与恢复记录登记完整、`cargo fmt --all -- --check` 与 `python tools/scripts/check_code_budget.py` 通过；无法构造缺陷态的项在 `design.md` 登记理由与替代证据。

## 6. 规格与活文档同步、归档前门禁

- [x] 6.1 规则文档同步核对：收尾回答是否需同步 `docs/references/WC3-MELEE-RULES.md`；按本次玩法 change 应更新附录「规则 → 实现覆盖对照」R12（当前「部分落地」）/ R13（当前「已落地（CPU 回归，三命令变体为部分落地）」）行末列实现状态与 §15 变更记录，在 `decision-memo.md` 的「## 规则文档同步」小节给出结论；不改 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / §13.7 现状 / 参考项目数量（仍五个），不静默纳入 C 类待拍板边界（§14 第 2 条 / §14 第 5 条 / 设计 D6）。验证：`decision-memo.md` 该小节结论非空且真实、`openspec validate --specs` 通过、`rule_doc_sync_check()` 结构门禁通过。
- [x] 6.2 移植文档同步核对：本轮不编辑 `docs/porting/**`（无新上游 token 考古结论需回写），`decision-memo.md`「## 移植文档同步」小节写明未同步依据；若 apply 期确产生考古结论，由 `port-doc-syncer` 按 token 在归档前完成 details 条目 / 最近索引 / 对照表就地回写并补登记（设计 D6 / `openspec/config.yaml` rules.tasks）。验证：该小节非空、`git diff -- docs/porting/` 与结论一致、`python tools/scripts/check_porting_docs.py` 在触及情形下的结论登记。
- [x] 6.3 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`python tools/scripts/check_encoding.py` / `check_source_conventions.py` / `check_commit_messages.py`、`git ls-files` 无录像 / 导出数据 / 资产入库、编码 / 代码规模基线；七份 delta spec 合并进主 specs 时按 M3–M6 先例就地收口历史口径、不追溯改写归档件；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过，`git push` 由人工执行（设计 D4 / D6 / `CODEBUDDY.md §4 / §9 / §10`）。验证：门禁输出与人工清单登记在 `decision-memo.md`、`openspec validate --all` 通过、规格门指纹回填后 `spec_gate_check()` 保持锁定。

## Workflow follow-up

- 归档时把七份 delta spec（新增 `replay-viewing-closure` / `manual-acceptance-closure`，MODIFIED `lockstep-networking` / `lan-playable-window` / `command-hotkeys` / `melee-playable-closure` / `cross-platform-determinism`）合并进主 specs（含 MODIFIED 收口），并把 change 移入 `openspec/changes/archive/`。
- 本地提交由 AI 完成，`git push` / CI 双平台门禁 / 真窗口人工验收由人工执行；`critic` 代码门待 apply 完成后复核。
