# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 让三档难度与四族策略产生真实行为差异，而非中性形状表。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 难度差异分脚本守卫与只读引擎特权两层

借 `openwar3/docs/melee-ai.md:221-266`（Easy 全在 SCRIPT、Insane 全在 ENGINE、Normal 皆无）与 `openwar3/src/ai/aiPlayer.ts:334,352` 的 `difficulty` / `bypassFog` 分账。 业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：难度由冻结定义只读分派、各端 `run_ai` 读同一输入；不新增权威运行态字段、不新增随机流 / 第二决策源、不 bump 三版本号；倍率真值进 `defs_hash` / `content_hash` 同源核对。

- **备选**：① 单一难度滑块混一 → 否，与两处分离相悖；② 冻结倍率到编译期常量 → 否，ADR 0004；③ 用 `PlusProfile` 数值当经典真值 → 否，`plus/profile.ts:20-22`。

- **架构原则**：SRP / OCP、冻结输入边界、正确性优先。

### D2 `bypassFog` 只作权威迷雾分槽的只读知识门

倍率只在 deposit 入账乘一次且仍穿 `upkeepShare` / 税收；`bypassFog` 只回答「敌方扩张是否可见 / 是否有塔」两问。 业务规则 `R12.7` / `R12.2` / `R10.5` / `R4.1` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：迷雾是按玩家视角分槽的权威态，进哈希 / 快照 / `first_difference()` / 恢复；知识门不改写权威态，故逐帧哈希口径不变、跨平台确定性不受影响。

- **备选**：① `bypassFog` 改写迷雾网格 → 否，`R10.5`；② 双倍收益改变矿点枯竭时程 → 否，只在 deposit 结算；③ 另立第二套网格 → 否。

- **架构原则**：唯一状态所有者、只读派生不反写权威状态、DIP。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T4（主）/ T7 / T1（总纲矩阵映射④真实决策器、⑤HUD / 联机席位）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 三档差异分层 | `openwar3/docs/melee-ai.md:221-266`、`openwar3/src/ai/aiPlayer.ts:334,352,726`（`f66d2830`） | Easy 脚本守卫 / Insane 引擎特权 / Normal 皆无的分账 | 三档倍率 / 波次秒数 `[待核]` 按 ADR 0004 运行时注入；docs 自述不作本项目已验证事实 | MIT |
| K2 `[已核]` 经典四族策略主参考 | `openwar3/src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、`undead.ts:150-180`；`openwar3/src/ai/index.ts:6-9`（`AI_SCRIPT_RACES`）（`f66d2830`） | 四族建造行 / 英雄池 / 采集切分 / 进攻条件的经典策略层语义主参考 | `src/ai/plus/` 只作对照、不得当经典四族主参考；数值 `[待核]`；不复制 TypeScript | MIT |
| K3 `[已核]` Computer+ 与不作弊口径 | `openwar3/src/ai/plus/profile.ts:20-22`、`openwar3/docs/melee-ai.md:509-522`、`docs/computer-plus.md`；矩阵 `UPSTREAM.md:104` | 「难度差异集中成一张 profile 表」的工程手法对照 | 自述「None of these numbers are Warcraft III's」→ 原创数值 `[待核]`、不得当经典真值；不得声称 ADR 0002 跨平台确定性达成 | MIT |
| K4 `[已核]` 迷雾权威态边界 | `WC3-MELEE-RULES.md:59,231`；`openspec/specs/authoritative-fog-of-war/spec.md` | 只读知识门的边界口径 | `bypassFog` MUST NOT 反写权威态 / 不另立第二套网格；表现层只读消费 | 本项目权威层 |

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-difficulty-behavior`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-difficulty-behavior` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
