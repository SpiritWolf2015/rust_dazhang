# Design

## Context

见 `proposal.md` 的 Why 与 What Changes。约束：ADR 0002（SimFixed Q47.16、30 Hz 整数帧、稳定命令排序、FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的完整快照，当前 30）、ADR 0005（只追加 tag、旧版拒绝）、ADR 0004、`docs/references/WC3-MELEE-RULES.md` 的 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1` 与 `S1`；§0.3 T5 三口径不变。**互补口径**（总纲规格门 `critic` B1 修订、lead 2027-01-01 拍板选①）：本 change 只替换 `run_decision_pass` 形状表回落（`crates/w3-core/src/ai_decision_pass.rs`），`run_ai_decision_chain`（`crates/w3-core/src/sim_match_world.rs:1553-1568`）注入 JASS 脚本时仍优先 `run_jass_ai`（`:1657-1698`），M6 的 `jass-vm-triggers` / `ai-jass-decisions` capability 仍是六类行为契约；MUST NOT 新增第二决策源、MUST NOT 改 `R12.7` 已拍板的 JASS 脚本解释形态（`docs/decisions/0003-scope.md:184-189`、`docs/roadmap/1.0-gameplay-milestones.md` §4 M6 行）。 本轮为成文，需求契约见 `specs/ai-player-lockstep/spec.md`。

## Goals / Non-Goals

**Goals:**

- 让建筑完工后能真实出英雄、步兵、远程兵并复活英雄。
- 守确定性硬门禁与「决策不进联机 `CommandBatch`」口径，给出形态①反向验证与可执行的验收判据。

**Non-Goals:**

- 不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文 / §15 / §0.2 N5 / 附录 R12.7 行 / `docs/roadmap` M6 行；不新增里程碑编号、不纳入 N1–N6。
- 不引入第二决策源、不改 `R12.7` 已拍板 JASS 形态；不复制参考项目代码、不入库任何资产或导出数据。

## Decisions

### D1 训练 / 复活复用既有生产与校验接缝

`Train` → `enqueue_production` → `UnitGameplayState.production` → `complete_production` 与 `ReviveHero` 已有骨架，本项只补真值、前置与决策落点。 业务规则 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：内部命令经 `validate_gameplay_command` 同一门，不旁路写权威状态、不新增权威字段、不 bump 三版本号；各端重算一致由双实例哈希验证。

- **备选**：① 直接生成实体跳过队列 → 否，重现坐标堆积；② 用 `melee::defs::*` 合成整数段常量 → 否，主 spec 明确禁止；③ 新建第二套生产状态 → 否，唯一状态所有者。

- **架构原则**：SRP / CARP、唯一状态所有者、显式失败不静默降级。

### D2 英雄池 / 技能点 / 复活按定义层数据驱动

借 `openwar3/src/ai/aiPlayer.ts:1324` 附近英雄 build row 与 `index.ts:248-266` 的 `spendSkillPoints` 顺序，配合第 1 项 `hero_defs` / `altar_defs` 真值。 业务规则 `R12.7` / `R4.1` / `R4.2` / `R6.3` / `R3.2` / `S1`，核实状态 `[已核]`（逐锚见「## 参考项目对照」）/ `[取舍]`（本项目设计决定）。

- **ADR 0002 影响与跨平台确定性**：数值真值不冻结编译期常量，进 `defs_hash` / `content_hash` 同源核对；不引入浮点秒 / 墙钟。

- **备选**：① 用名字 / rawcode 白名单挑英雄 → 否，OCP / DIP；② 冻结复活费用 → 否，ADR 0004 / `R6.3`。

- **架构原则**：DIP / OCP、冻结输入边界。

## 架构设计原则对照

- 正确性 / 确定性优先；唯一状态所有者；`w3-core` 零依赖与冻结输入边界；表现层只读不反写权威状态。
- SRP / OCP / DIP / CARP：按稳定语义边界接线、不用名字 / rawcode 白名单分派；只读参考不复制代码（`openwar3` MIT 用 Rust 重写等价逻辑、`W3AndroidEngine` AGPLv3 只读语义）；显式失败不静默降级。

## 参考项目对照

本 change 命中 `docs/references/UPSTREAM.md` 矩阵 **T4（主）/ T7 / T1（总纲矩阵映射④真实决策器）**（按总纲 `design.md`「子 change 序列的参考矩阵映射」表与 `reference-researcher` 正式参考对照报告）。按 `UPSTREAM.md:122-128`「参考优先级」，T4 玩法语义主参考取 `openwar3`（MIT，固定提交 `f66d2830`），`W3AndroidEngine`（AGPLv3）只作补充且优先级更低、只借鉴语义不复制代码；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威、数值真值仍按 ADR 0004 运行时读本机合法导出表，`openwar3` README / docs 自述与 Computer+ 原创数值（`openwar3/src/ai/plus/profile.ts:20-22`）一律 `[待核]`。**锚一律用固定提交行号**（`git show f66d2830:<path> | nl -ba` 实测），不用工作树 `9eea70c3` 行号；表内 `[已核]` 只表示固定提交锚可打开 + 上游自身机制 / 边界已读，不作本项目已验证事实或 WC3 规则 / 数值事实，不得据参考项目声称 ADR 0002 跨平台确定性达成。

| 结论 | 项目 / 路径 / 锚（固定提交） | 借鉴 | 不借鉴 / 边界 | 许可证 |
|---|---|---|---|---|
| K1 `[已核]` 四族英雄池与建造行 | `openwar3/src/ai/human.ts:137-207`、`orc.ts:165-211`、`elf.ts:183-217`、`undead.ts:150-180`（`f66d2830`） | 祭坛 / 兵营 / 英雄池的行顺序语义 | 不复制 TypeScript 代码；英雄 / 技能数值 `[待核]` 按 ADR 0004 读本机导出表 | MIT |
| K2 `[已核]` 英雄作为 build row 与技能点顺序 | `openwar3/src/ai/aiPlayer.ts:1095-1384`（`f66d2830`，单点锚 `:1110 setProduce`）、`openwar3/src/ai/index.ts:248-266`（`spendSkillPoints`） | 英雄计价 / 复活与技能点在 pass 中的顺序 | 浮点秒周期 MUST 换算整数帧；不改 `step()` 帧阶段 | MIT |
| K3 `[已核]` 世界侧建筑生产与复活状态 | `openwar3/src/sim/world.ts:1424 BuildingState`、`:7236 completeRevive`（`f66d2830`） | 建筑生产槽位 / 复活完成的字段形状对照 | 不照搬秒制计时与 `Map` 组织；不复制代码；`R6.3` 费用 / 时间读本机导出表 | MIT |
| K4 `[已核]` T7 不作弊口径 | `openwar3/docs/melee-ai.md:509-522`；`openwar3/src/ai/plus/profile.ts:20-22`；矩阵 `UPSTREAM.md:104` | 决策可用性门与文档化取证方法 | Computer+ 原创数值与 README / docs 自述 `[待核]`、不当经典真值；`docs/multiplayer.md` 只作 T7 工程实践 | MIT |

## Risks / Trade-offs

- [形状表 / 源码级判据被误当真实行为] → 验收线按可观测行为 + CPU 回归 + 形态①反向验证，不用形状表、`select_def` / `SpawnWave` 源码级判据或 `model fallback` 计数冒充。
- [权威态扩张引发 desync 或版本漂移] → 四处同步 + 三版本号按实施时权威值递增一次（首批 30→31）+ golden hash 重取 + 旧版拒绝 + 反向验红 + `tests/determinism.rs` 重跑；双平台离线比对由 VM 给结论。
- [参考项目许可证 / 事实来源边界被放宽] → 逐条登记 MIT / GPLv3 + Section 7 / AGPLv3 边界与「只读、不复制」，冲突按 `UPSTREAM.md` 参考优先级裁决并回到人拍板。

## 验证方式

- `openspec validate ai-hero-and-training`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py --fingerprint ai-hero-and-training` 与 `python tools/scripts/verify_all.py` 的 Python 部分（宿主机；cargo 两步待 VM）。
- Debian13 VM 侧：`cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、对应新增回归与形态①反向验证；双平台 golden hash 比对与真窗口 `8.x` 由人工 / VM 给结论。
