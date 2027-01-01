---
status: 在写
owner: sim-owner
crates: crates/w3-core/ crates/w3-net/ crates/w3-relay/ crates/w3-client/
updated: 2027-01-02
---

# 05 裁判双 AI 里程碑跨 crate 契约

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；确定性权威契约见 [ADR 0002](../../decisions/0002-determinism.md)，线格式见 [ADR 0005](../../decisions/0005-protobuf-payload.md)，业务规则以 `docs/references/WC3-MELEE-RULES.md` 为唯一权威。跨 crate 版本号细目见 [01-权威状态四处同步与版本号.md](01-权威状态四处同步与版本号.md)，分层总览见 [02-源码分层组织结构.md](02-源码分层组织结构.md)。

## 1. 背景

2027-01-01 拍板的「房主裁判位 + 2 个令人发狂电脑 + EI 地图 + 随机种族」跨 `w3-core` / `w3-net` / `w3-relay` / `w3-client` 四个 crate 落地。本篇回答「哪些结论必须由跨 crate 契约同时成立、单看一个模块为什么证不出来」，把三版本号 / golden hash / 四处同步 / 唯一随机流 / 裁判只读 / 迷雾权威态这几条接缝集中登记，供 `critic` 按 owner 映射逐组复核（`crates/w3-core/src/snapshot.rs:294`；`crates/w3-net/src/packet.rs:141`）。

## 2. 结论

`[已核]` 三版本号 29→30 是**同批成套**的（该批次当时为 30；当前权威值 32）：`SNAPSHOT_VERSION` 与 `SIM_VERSION` 在 `snapshot.rs` 取 30、`PROTOCOL_VERSION` 在 `w3-net/packet.rs` 取 30，v30 历期段同时登记「旧 v29 及更早快照 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移」与「golden hash 按 v30 实现连跑两次如实重取、不沿用 v29 基线」；只改内核不改协议、或反之，都不构成完成（`crates/w3-core/src/snapshot.rs:305`；`crates/w3-core/src/snapshot.rs:306`；`crates/w3-core/src/snapshot.rs:308`；`crates/w3-core/src/snapshot.rs:310`；`crates/w3-core/src/snapshot.rs:311`；`crates/w3-net/src/packet.rs:148`；`crates/w3-relay/tests/m7_closure_sequence.rs:249`；`crates/w3-relay/tests/m7_closure_sequence.rs:250`；`crates/w3-core/src/snapshot.rs:340`；`crates/w3-net/src/packet.rs:163`）。

`[已核]` golden hash 重取为 `final_hash=0xe9778c94635978a1`（41 行 / 1371 字节，sha256 `e1b3b9d401010d33f1a9ad286c5d41c968c3f7a5e50294d59344a33edbdc6b8c`），`GOLDEN_SCHEMA` 仍为 `golden-hash/1`；变化只来自 `WorldGameplayState::hash` 把 Option tag 换成显式长度 + `BTreeSet` 稳定席位码，example 本身不提交 `SetAi`、目标集合为空、命令 / 定义层 / 帧阶段 / 随机流不变（`crates/w3-core/examples/golden_hash.rs:1012`；`crates/w3-core/examples/golden_hash.rs:1017`；`crates/w3-core/examples/golden_hash.rs:1021`；`crates/w3-core/src/gameplay.rs:2572`）。

`[已核]` `AiState` 四处同步跨学科成立：`WorldGameplayState::hash` / `Snapshot.gameplay.ai` 整体 clone / `restore_snapshot` 整体恢复 / `AiState::first_difference()` 的 `ai_targets` 独立诊断名都在 `w3-core`；`w3-net` 的 `validate_opening_batch` 只负责「每个 AI 席恰好一条 `SetAi`」的帧 0 批合法性，`w3-relay` 只封存并广播同一批，`w3-client` 只装配并上行同一批，四层都不各自维护目标集合的副本（`crates/w3-core/src/gameplay.rs:1856`；`crates/w3-core/src/gameplay.rs:2572`；`crates/w3-core/src/gameplay.rs:1878`；`crates/w3-core/src/sim_match_state.rs:586`；`crates/w3-core/src/sim_match_state.rs:800`；`crates/w3-net/src/melee.rs:608`；`crates/w3-relay/src/melee.rs:737`；`crates/w3-client/src/melee/lan_launch.rs:463`）。

`[取舍]` **AI 决策仍不进联机 `CommandBatch`、不新增第二套随机流**：`SetAi` 两条命令是唯一的开局控制输入，各端 `run_ai` → `run_ai_targets` → `run_ai_decision_chain` 从权威态重算决策，内部命令经同源校验门直接 `apply_gameplay`、不写回队列、不注入重放；`jass_world_view` 只读 match-owned 主 LCG 当前值，随机种族解析也不消耗 `RtsMatch` 主 LCG。Relay 不跑模拟、观战者不提交运行期输入，故双 AI 不构成第二条帧流来源（`crates/w3-core/src/ai_multi_target_pass.rs:9`；`crates/w3-core/src/ai_multi_target_pass.rs:44`；`crates/w3-core/src/sim_match_world.rs:1572`；`crates/w3-core/src/sim_match_world.rs:1613`；`crates/w3-core/src/sim_match_world.rs:1625`；`crates/w3-client/src/melee/lan_launch.rs:495`；`crates/w3-relay/src/melee.rs:656`；`crates/w3-client/src/melee/random_race.rs:6`）。

`[取舍]` 裁判只读消费不反写权威状态，`R10.5` 迷雾权威态不被观战视角反写：观战席只是会话身份，客户端 `with_read_only_view` 让输入显式返回 `ReadOnly`、不按席 0 重建 `FogGrid`，`with_revealed_map` 只在表现层迷雾重算后强制全 VISIBLE；内核迷雾仍按玩家视角分槽进哈希 / 快照 / `first_difference()` / 恢复，四条接缝不因观战新增写入点（`crates/w3-client/src/app.rs:494`；`crates/w3-client/src/app.rs:510`；`crates/w3-client/src/app.rs:560`；`crates/w3-client/src/melee/lan_launch.rs:586`；`crates/w3-client/src/melee/lan_launch.rs:585`；`crates/w3-core/src/snapshot.rs:185`；`crates/w3-core/src/snapshot.rs:190`）。

`[已核]` 随机种族由**冻结 seed + 席位确定性派生**、各端同源：`resolve_random_races` 是装配前纯函数，解析结果经 canonical 开局批进入 `MeleeOpening::digest_input` 的 FNV-1a 同源摘要；`W3_COMPUTER_RACE` / `W3_COMPUTER_DIFFICULTY` 是跨端同源显式启动参数，不放 gitignored 本机配置，故两端 `defs_hash` / `content_hash` 不分叉（`crates/w3-client/src/melee/random_race.rs:27`；`crates/w3-client/src/melee/random_race.rs:43`；`crates/w3-client/src/melee/lan_launch.rs:318`；`crates/w3-client/src/melee/lan_launch.rs:474`；`crates/w3-net/src/melee.rs:224`；`crates/w3-client/examples/lan_melee.rs:10`）。

## 3. 模块与状态所有权

| crate | 本轮承重的跨 crate 契约 | 锚 |
|---|---|---|
| `w3-core` | `AiState.targets` 四处同步、三版本号之二、golden hash | `crates/w3-core/src/gameplay.rs:1856` |
| `w3-net` | `PROTOCOL_VERSION`、观战席、双 `SetAi` 开局批校验 | `crates/w3-net/src/melee.rs:530` |
| `w3-relay` | 零真人大厅、帧 0 唯一封存、观战运行期拒绝 | `crates/w3-relay/src/melee.rs:687` |
| `w3-client` | 随机族冻结解析、难度冻结注入、只读呈现 | `crates/w3-client/src/melee/random_race.rs:43` |
| 跨 crate 门禁 | `check_analysis_docs.py` / `verify_all.py` | `tools/scripts/verify_all.py:301` |

`[已核]` 唯一状态所有者仍是 `w3-core`：依赖方向单向向下，`w3-core` 零依赖、`w3-net` 只定义线格式版本与会话身份、`w3-relay` 不持有 `RtsMatch`、`w3-client` 只经 `NetSessionDriver` 收帧并只读呈现；三档难度与随机族都是装配期冻结输入，不在表现层 / 网络层立第二份权威态（`crates/w3-core/src/lib.rs:6`；`crates/w3-net/src/packet.rs:148`；`crates/w3-relay/src/melee.rs:3`；`crates/w3-client/src/melee/lan_launch.rs:514`；`crates/w3-client/src/melee/lan_launch.rs:431`）。

`[取舍]` 工具链分层登记口径：本轮 `tools/scripts/lan_smoke.py` 的 `--windows 0` 是**规定性冒烟夹具**（拉起 Relay 与观战窗口），属 `docs/development/` 操作手册层；`check_analysis_docs.py` 与 `verify_all.py::analysis_doc_sync_check()` 是知识库 / 决策纪要机械门禁，只校验结构与锚，不冒充语义验证。本篇按 [总索引](../00-索引.md) 的 `crosscutting/` 覆盖「跨 crate 契约 / 门禁脚本」登记这些接缝，不另立 `staging/` 篇目（`tools/scripts/lan_smoke.py:9`；`tools/scripts/lan_smoke.py:185`；`tools/scripts/verify_all.py:301`；`docs/analysis/00-索引.md:24`）。

## 4. 调用链

`[已核]` 全链为「启动参数 / 会话槽位 → 随机族冻结解析与难度冻结注入 → canonical 帧 0 批（双 `SetAi`）→ `validate_opening_batch` → `try_seal` 唯一封存 → 各端 `NetSessionDriver` 应用帧 0 → `set_ai` 建立双目标权威态 → `run_ai_targets` 稳定席位序逐目标重算决策 → 四处同步与 golden hash 校验 → 表现层只读消费（裁判不反写迷雾）」；观战运行期输入在中段被显式拒绝，不进入帧收集（`crates/w3-client/src/melee/lan_launch.rs:318`；`crates/w3-client/src/melee/lan_launch.rs:456`；`crates/w3-net/src/melee.rs:530`；`crates/w3-relay/src/melee.rs:687`；`crates/w3-core/src/sim_match_world.rs:260`；`crates/w3-core/src/ai_multi_target_pass.rs:22`；`crates/w3-relay/src/melee.rs:656`；`crates/w3-client/src/app.rs:560`）。

来源锚：`crates/w3-core/src/snapshot.rs:294`、`crates/w3-net/src/packet.rs:141`

```mermaid
flowchart TD
    ENV[冻结启动参数] --> RACE[resolve_random_races]
    ENV --> INJECT[inject_real_melee_with_difficulty]
    RACE --> BATCH[canonical 帧零批 双 SetAi]
    INJECT --> BATCH
    BATCH --> VALID[validate_opening_batch]
    VALID --> SEAL[try_seal 唯一封存]
    SEAL --> DRIVER[NetSessionDriver 各端同源]
    DRIVER --> SETAI[set_ai 建立 targets]
    SETAI --> RUNAI[run_ai_targets 稳定席位序]
    RUNAI --> FOUR[hash 快照 恢复 first_difference]
    FOUR --> VERSION[SNAPSHOT_VERSION SIM_VERSION PROTOCOL_VERSION 均 30]
    VERSION --> GOLDEN[golden hash v30 重取]
    DRIVER --> READONLY[with_read_only_view 裁判只读]
    READONLY --> FOG[R10.5 迷雾权威态不反写]
    DRIVER --> REJECT[观战运行期输入显式拒绝]
```

上图节点对应 `crates/w3-core/src/snapshot.rs:294` 的 v30 历期段、`crates/w3-net/src/packet.rs:141` 的协议版本修订记录与 `crates/w3-core/examples/golden_hash.rs:1021` 的重取值，逐锚说明见下表。

| 图节点 / 边 | 语义 | 锚 |
|---|---|---|
| `ENV` → `RACE` / `INJECT` | 冻结输入、跨端同源 | `crates/w3-client/src/melee/random_race.rs:43`；`crates/w3-client/src/melee/lan_launch.rs:439` |
| `BATCH` → `VALID` | 每 AI 席恰好一条 `SetAi` | `crates/w3-net/src/melee.rs:608` |
| `VALID` → `SEAL` | 确认同源 + 规范批匹配 | `crates/w3-relay/src/melee.rs:734` |
| `SEAL` → `DRIVER` | 帧 0 只封存一次、之后从帧 1 运行 | `crates/w3-relay/src/melee.rs:748` |
| `SETAI` → `RUNAI` | 双目标权威态与唯一编排点 | `crates/w3-core/src/sim_match_world.rs:265`；`crates/w3-core/src/ai_multi_target_pass.rs:44` |
| `FOUR` / `VERSION` | 四处同步与三版本号 | `crates/w3-core/src/gameplay.rs:2572`；`crates/w3-core/src/snapshot.rs:310` |
| `GOLDEN` | 不沿用 v29 基线 | `crates/w3-core/examples/golden_hash.rs:1023` |
| `READONLY` → `FOG` / `REJECT` | 只读边界与运行期拒绝 | `crates/w3-client/src/app.rs:560`；`crates/w3-relay/src/melee.rs:656` |

来源锚：`tools/scripts/verify_all.py:301`、`tools/scripts/lan_smoke.py:9`

```mermaid
flowchart TD
    CRATES[crates 实现变更] --> MEMO[decision_memo 源码分析同步小节]
    MEMO --> GATE[analysis_doc_sync_check 结构门禁]
    CRATES --> ANALYSIS[docs analysis 分组索引与篇目]
    ANALYSIS --> CHECK[check_analysis_docs 锚与围栏]
    CHECK --> VERIFY[verify_all 汇总]
    GATE --> VERIFY
    VERIFY --> SMOKE[lan_smoke windows 0 人工冒烟]
```

上图节点对应 `tools/scripts/verify_all.py:301` 的结构门禁与 `tools/scripts/lan_smoke.py:9` 的规定性冒烟命令，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `MEMO` / `GATE` | 结构存在性校验、结论真伪由 `critic` 复核 | `tools/scripts/verify_all.py:301` |
| `ANALYSIS` / `CHECK` | 分组索引、可打开锚与 mermaid 围栏 | `tools/scripts/check_analysis_docs.py:334` |
| `SMOKE` | 零真人裁判观战冒烟夹具 | `tools/scripts/lan_smoke.py:9` |

## 5. 算法语义

`[已核]` 「同一份冻结开局」由摘要串联：`MeleeOpening::digest_input` 把 `defs_hash` / `content_hash` / `seed` / 模式 / 真人数 / 有序席位与角色表 / canonical 批长度前缀字节按定宽小端串接，`ReadyClaim` 携带 FNV-1a digest；`try_seal` 要求规范批等于 Ready 摘要里的批、全部 Ready 的 `opening` 逐项一致，才写 `CommandLog` 并广播帧 0。随机族解析、难度注入、双 AI 目标派生的任何一端分叉都会在这条链上被显式拒绝（`crates/w3-net/src/melee.rs:224`；`crates/w3-net/src/melee.rs:236`；`crates/w3-net/src/melee.rs:280`；`crates/w3-relay/src/melee.rs:731`；`crates/w3-relay/src/melee.rs:734`；`crates/w3-relay/src/melee.rs:740`）。

`[取舍]` 稳定序是跨 crate 的共同语言：内核 `BTreeSet<PlayerId>` 席位序、`w3-net` 的 `seats` / `roles` 升序拉链、客户端 `[SEAT_ONE, SEAT_TWO]` 席位数组、canonical 帧 0 批的稳定排序键逐层对齐，均不依赖 `HashMap` 迭代顺序或到达时间；命令键仍是 `ExecuteFrame → PlayerId → Sequence → Arrival`，本轮不新增命令变体 / proto tag / `EffectKind` 码（`crates/w3-core/src/gameplay.rs:1856`；`crates/w3-core/src/ai_multi_target_pass.rs:23`；`crates/w3-net/src/melee.rs:100`；`crates/w3-net/src/melee.rs:124`；`crates/w3-client/src/melee/lan_launch.rs:320`；`crates/w3-net/src/melee.rs:44`）。

`[已核]` 反向验证也是跨层的：内核侧 `ai_multi_target_reverse_validation.rs` 与 `ai_three_tier_determinism.rs` 覆盖第二目标漏接哈希 / 快照 / 诊断与双目标 × 三档；网络侧 `m7_closure_sequence.rs` / `melee_session.rs` 把三版本号与帧 0 封存顺序钉成断言；客户端侧 `random_race_tests.rs` 用形态①反例覆盖「各端不同源 / 本地随机流 / 席位无关」，三侧合起来才构成 `CODEBUDDY.md §5` 要求的改坏验红证据形态（`crates/w3-core/tests/ai_multi_target_reverse_validation.rs:275`；`crates/w3-core/tests/ai_three_tier_determinism.rs:13`；`crates/w3-relay/tests/m7_closure_sequence.rs:249`；`crates/w3-relay/tests/melee_session.rs:141`；`crates/w3-client/src/melee/random_race_tests.rs:93`）。

## 6. 局限与已知缺口

`[待核]` 双平台 golden hash 逐字节比对、真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py` 与 `--windows 0` 冒烟归人工 / VM：`0xe9778c94635978a1` 是 Debian13 VM 一侧实跑值，由程序员在 Windows 侧按同一 example 命令取文本逐字节 `diff` 并保留输出后消项，AI 不代签；macOS / ARM64 / 其它 rustc 仍属待验证项（`crates/w3-core/examples/golden_hash.rs:1024`；`crates/w3-core/examples/golden_hash.rs:1025`；`tools/scripts/lan_smoke.py:9`）。

`[待核]` 三档难度 / 随机族分布 / EI 地图按族开局 `DefId` 等数值真值需本机合法导出数据或原版客户端核对：由 `asset-pipeline` 用导出表与客户端回放取真值，各实现 owner 按 ADR 0004 运行时注入后复跑相应回归消项；本篇只登记跨 crate 契约与稳定序、不冻结任何数值（`crates/w3-client/src/melee/random_race_tests.rs:34`；`crates/w3-core/src/ai_multi_target_pass_tests.rs:80`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| v30 历期段与四处同步登记 | `crates/w3-core/src/snapshot.rs:294` |
| 三版本号之二 | `crates/w3-core/src/snapshot.rs:310`；`crates/w3-core/src/snapshot.rs:311` |
| 三版本号之三 | `crates/w3-net/src/packet.rs:148` |
| 目标集合权威态 | `crates/w3-core/src/gameplay.rs:1856` |
| 目标段哈希编码 | `crates/w3-core/src/gameplay.rs:2572` |
| v30 golden hash 重取 | `crates/w3-core/examples/golden_hash.rs:1021` |
| 唯一编排点 | `crates/w3-core/src/ai_multi_target_pass.rs:22` |
| 开局批逐席校验 | `crates/w3-net/src/melee.rs:530` |
| 开局同源摘要 | `crates/w3-net/src/melee.rs:224` |
| 帧 0 唯一封存 | `crates/w3-relay/src/melee.rs:687` |
| 观战运行期拒绝 | `crates/w3-relay/src/melee.rs:656` |
| 随机族冻结解析 | `crates/w3-client/src/melee/random_race.rs:43` |
| 难度冻结注入 | `crates/w3-client/src/melee/lan_launch.rs:439` |
| 裁判只读呈现 | `crates/w3-client/src/app.rs:560` |
| 迷雾权威态历期段 | `crates/w3-core/src/snapshot.rs:185` |
| 源码分析同步结构门禁 | `tools/scripts/verify_all.py:301` |
| 知识库锚 / 围栏门禁 | `tools/scripts/check_analysis_docs.py:334` |
| 零真人冒烟夹具 | `tools/scripts/lan_smoke.py:9` |
