# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 把已有导出列接线成冻结定义层真值，让后续真实决策器有可读的造价 / 食物 / 前置 / 祭坛 / 主基地 / tier 数据。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 只接线已有导出列，不新增导出器

按正式报告实证，`w3-content` 导出列与 `FrozenDefinitions` 槽位均已存在并进 `content_hash()` / `compute_defs_hash`；本项只在 `w3-app::inject` 补 builder 链与内核字段，避免另起导出管线。 业务规则 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：冻结定义进 `defs_hash` / `content_hash`，各端同源；不新增权威运行态字段、不 bump 三版本号、不改帧阶段与命令排序；`f64` 坐标仍是冻结输入、不进哈希 / 快照。

- **备选**：① 新增一套导出器 → 否，重复管线且违反 SRP；② 把真值冻结成 Rust 编译期常量 → 否，ADR 0004 / `WC3-MELEE-RULES.md:380`；③ 让 `w3-core` 反向依赖 `w3-content` → 否，分层依赖硬红线。

- **架构原则**：DIP（真值只读注入）、SRP、冻结输入边界、显式失败不静默降级。

### D2 真值缺失时中性回落且逐字节不变

缺表 / 无真值列 MUST 显式降级，合成夹具既有行为不得改变，避免把 `[待核]` 数值伪装成真值。 业务规则 `R12.7` / `R4.1` / `R4.2` / `R3.2` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：回落路径不改变逐帧哈希与快照字节，golden hash 无需重取；跨平台一致性由定义层同源核对保证。

- **备选**：① 缺表时静默填零 → 否，显式失败不静默降级；② 缺表时随机取 defs 键 → 否，形状表残留会重现 `model fallback` 堆积。

- **架构原则**：显式失败不静默降级、唯一状态所有者、正确性优先。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T3（主）/ T4 / T1（总纲矩阵映射①定义层真值）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 导出列与内容层哈希口径 | `godot_warcraft3`（MIT，固定提交 `18b7a70`）`docs/data/PIPELINE.md`、`MAP_DATA.md`；`crates/w3-content/src/definitions.rs:212-239,466-490,2338-2345`；矩阵 `UPSTREAM.md:100` | SLK 导出列 schema 与 `content_hash()` 口径，核对列名 / 枚举 / 计数 | 资产与派生 JSON / PNG 一律不入库；Godot / GDScript 实现不复制；数值真值仍由本机合法导出表核对 | MIT |
| K2 `[已核]` 四族策略与真值来源边界 | `openwar3/src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、`undead.ts:150-180`（`f66d2830`）；`openwar3/docs/melee-ai.md:221-266` | 四族建造行 / 祭坛 / 兵营的顺序语义，作为真值列语义对照 | 不复制 TypeScript 代码、不照搬浮点秒周期；数值真值 `[待核]` 按 ADR 0004 读本机导出表，业务规则仍以 `WC3-MELEE-RULES.md` 为准 | MIT |
| K3 `[已核]` 定义层哈希 / 快照口径 | `vera20k`（固定提交 `305ea3a75`）`src/net/`、`services/relay-protocol/`；矩阵 `UPSTREAM.md:98`；`crates/w3-core/src/snapshot.rs:310-311` | 全状态哈希 / 帧编排 / crate 拆分纪律对照 | 不借鉴 RA2 专属部分；本项目以 ADR 0002 / ADR 0005 自有契约为准，不照搬线格式；只有真的复制代码时 Section 7 附加条款才进入 | GPLv3 + Section 7 |

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-truth-definitions`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-truth-definitions` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
