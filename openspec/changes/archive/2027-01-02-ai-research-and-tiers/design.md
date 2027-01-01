# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 让攻防升级与主基地 T2 / T3 升级按真实 ID / 费用 / 前置落地。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 升级与 tier 链数据驱动分派

借 `openwar3/src/ai/aiPlayer.ts:695 setBuildUnit` / `:954` 附近 tier 升级行与 `openwar3/src/ai/index.ts:248-266 buildPass` 的顺序，配合第 1 项 `tier_requirements` / `CoreUpgradeDef` 真值。 业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：决策按整数帧与稳定序各端重算一致、不新增权威字段 / 随机流、不 bump 三版本号；跨平台逐帧哈希由双实例回归验证。

- **备选**：① 用名字 / rawcode 白名单挑升级 → 否，OCP / DIP；② 按 `rank` 取模选 `DefId` → 否，形状表残留；③ 冻结升级费用 → 否，ADR 0004。

- **架构原则**：OCP / DIP、正确性 / 确定性优先、显式失败不静默降级。

### D2 缺前置显式拒单且不落部分写入

`validate_gameplay_command` 与 `apply_gameplay` 同源校验，非法 / 无目标 / 错配 MUST 拒单。 业务规则 `R12.7` / `R4.1` / `R3.2` / `R3.3` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：拒单路径不改变权威态与逐帧哈希，既有中性回落逐字节不变；不引入旁路写权威状态。

- **备选**：① 缺前置静默跳过但扣费 → 否；② 部分写入后回滚 → 否，回滚不可复现。

- **架构原则**：唯一状态所有者、显式失败不静默降级。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T4（主）/ T1 / T3（总纲矩阵映射④真实决策器、①定义层真值）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 四族升级行与 tier 门槛 | `openwar3/src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、`undead.ts:150-180`（`f66d2830`） | `setBuildUpgr` 行的顺序与 tier 分层语义 | 不复制 TypeScript 代码；升级 ID / 费用 `[待核]` 按 ADR 0004 读本机导出表 | MIT |
| K2 `[已核]` 建造行 / tier 升级接缝 | `openwar3/src/ai/aiPlayer.ts:695 setBuildUnit`、`:954-957`（tier 是 hall 的 UPGRADE）、`:860 runBuildLoop`（`f66d2830`） | `upgradeExisting` / `placeStructure` 与预算循环的顺序 | 不借 `Map` 组织与浮点秒周期；不改 `step()` 帧阶段 | MIT |
| K3 `[已核]` 定义层 tier 分层解锁 | `godot_warcraft3`（固定提交 `18b7a70`）`docs/roadmap/NEXT.md`；矩阵 `UPSTREAM.md:100`；`crates/w3-core/src/gameplay.rs:435-439,606-625` | 定义层 tier 分层解锁机制对照 | 只锚机制与数据分层、不锚任何升级费用；资产不入库 | MIT |
| K4 `[已核]` 内核确定性主参考 | `vera20k`（固定提交 `305ea3a75`）`src/net/`；矩阵 `UPSTREAM.md:98` | 帧编排 / 全状态哈希对照 | RA2 专属部分不借鉴；ADR 0002 为准 | GPLv3 + Section 7 |

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-research-and-tiers`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-research-and-tiers` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
