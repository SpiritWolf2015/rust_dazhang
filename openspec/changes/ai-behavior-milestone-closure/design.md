# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 收口三类文档同步、主 specs 合并与人工清单，满足总纲归档条件。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 三类文档同步由专责 syncer 收口

`docs/references/WC3-MELEE-RULES.md` §15 / 附录覆盖对照按 §14 第 5 条同步；`docs/porting/**` 由 `port-doc-syncer` 按 token `openwar3` 回写；`docs/analysis/**` 由 `analysis-doc-syncer` 按 `F:` owner 映射回写，含 `docs/INDEX.md` 逐文件登记。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：收口只写推导层文档与规则文档，不触碰 `crates/` 权威状态 / 哈希 / 快照 / 帧阶段；ADR 0002 契约不变。

- **备选**：① 靠口头同步 → 否，源码量级远大于知识库必然漂移；② 跨 token 堆放考古结论 → 否，`docs/porting/00-索引.md`；③ 把推导层结论写成权威事实 → 否。

- **架构原则**：文档与代码同步硬条款、能自查先自查、诚实边界。

### D2 归档条件与人工边界

全部子 change 归档、验收线达标、人工清单由人工 / VM 给结论后才归档总 change；覆盖判定升级属人工拍板。 业务规则 `R12.7` / `R12.2` / `R4.1` / `R4.2` / `R1.5` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：归档只合并 delta specs 到主 specs，不改权威状态 / 哈希 / 快照；不得据 EI 实跑一局声称 ADR 0002 全平台达成。

- **备选**：① 提前归档 → 否，与「做完总 change 归档为止」不符；② AI 代签 → 否，`CODEBUDDY.md §10`；③ 用 CPU 回归冒充人工验收 → 否。

- **架构原则**：不拿沉默当授权、显式失败不静默降级。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T5（主）/ T7 / T6（总纲矩阵映射⑤HUD / 联机席位 / 夹具回放）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` T5 场景 / HUD 只读消费与收口表现核对 | `godot_warcraft3`（固定提交 `18b7a70`）`docs/design/game/HUD.md`、`apps/game/`；矩阵 `UPSTREAM.md:102` | 收口期表现层只读消费的对照口径 | 原创三族数值不是经典复刻；表现层 MUST NOT 反写权威状态；`double` 路线不采用 | MIT |
| K2 `[已核]` T7 工程实践与取证方法 | `openwar3/docs/README.md`、`docs/REFERENCES.md:3-5`、`docs/melee-ai.md:509-522`；矩阵 `UPSTREAM.md:104` | 子系统文档化取证方法与 AI / HUD 交互工程实践对照 | README / docs 自述 `[待核]`；`docs/multiplayer.md` host 权威口径只作对照、不作本项目架构 | MIT |
| K3 `[已核]` T6 版本拒绝 / 回放一致性 | `vera20k`（固定提交 `305ea3a75`）`src/net/`、`services/relay-protocol/`；矩阵 `UPSTREAM.md:103` | 帧编排 / 序列号与校验设计对照 | 本项目 ADR 0005 自有契约为准，不照搬线格式；只有真的复制代码时 Section 7 才进入 | GPLv3 + Section 7 |
| K4 `[已核]` 参考优先级与许可证边界 | `UPSTREAM.md:122-128`、`NOTICE.md`；`openwar3/src/ai/plus/profile.ts:20-22` | 冲突时以 `openwar3` 为主参考的裁决口径 | `W3AndroidEngine`（AGPLv3）只读语义、优先级更低；MIT 允许 Rust 重写等价逻辑；Computer+ 数值 `[待核]` | MIT / AGPLv3 |

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-behavior-milestone-closure`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-behavior-milestone-closure` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
