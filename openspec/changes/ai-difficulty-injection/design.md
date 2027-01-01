## 决策

### D1 规格门拍板形态①（冻结定义只读分派）

总纲 D3 留「冻结定义只读分派」与「新增权威字段四处同步 + bump」二选一，本子 change 规格门按实际需要拍板取**形态①**：难度是开局落席时传入的冻结输入（`openwar3/src/ai/index.ts:138,145`、`openwar3/src/game/rts.ts:1401,1465` 同形状），各端以同一 `FrozenDefinitions` 构造 `RtsMatch`，`run_ai` 从 `defs` 只读消费，天然各端重算同源且 `defs_hash` / `content_hash` 已在快照头与 Ready 摘要核对；不新增权威运行态字段、不 bump `SNAPSHOT_VERSION`（沿用 M1「内核零改动不 bump」先例）。业务规则 `R12.7`，核实状态 `[取舍]`（本项目设计决定，参考项目无答案；总纲 K11 同标）。

- **ADR 0002 影响**：`compute_defs_hash` 只在非空时追加独立编码段，空段逐字节不变；`AiState` 四处同步不变、golden hash 不受影响。
- **备选**：① 新增 `AiState.difficulty` → 否，须 29→30 全套 + golden hash 重取，且难度本就是开局冻结输入、无需逐帧可变；② 复用 `pending_tasks` 键段 → 否，与 `JASS_TASK_KEY_BASE` / `AI_CAST_TASK_KEY_BASE` 挤占稳定键序、诊断名不清晰；③ 改 `MeleeConfig` 协议字段 → 否，ADR 0005 canonical 与三版本号代价，本批不需要。
- **架构原则**：唯一状态所有者、冻结输入边界、只读派生不反写权威状态、DIP（决策器只读注入）。

### D2 沿用 `with_jass_scripts` 注入先例

`FrozenDefinitions` 已有 `jass_scripts` / `ability_behaviors` / `ability_meta_slots` 三张定义层表的「非空才追加 `defs_hash` 字节、空段逐字节不变」模式；本批用同一模式，不引入第二套身份链。核实状态 `[已核]`（`crates/w3-core/src/gameplay.rs:470-495,645-675,971-980`）。

- **ADR 0002 影响**：追加段放 `compute_defs_hash` 末尾且只在非空时写入，既有所有段字节链不变。
- **备选**：把难度塞进既有 `jass_scripts` 段 → 否，语义不同、诊断不清。

### D3 只做注入接缝，决策内容由后续子 change 接入

`run_ai` 本批只读消费难度派生日程形状（改的是既有权威态 `AiState` 的日程字段，复用四处同步），不改中性回落命令；建造 / 经济 / 波次 / 施法 / 特权 / 四族策略由子 change 3–8 分别接入同一接缝，避免一次写完无法逐批验收。业务规则 `R12.7`，核实状态 `[取舍]`。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定排序、无第二套随机流。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源。
- 只读参考不复制代码：`openwar3`（MIT）只借「难度为开局冻结输入」的形状、用 Rust 重写等价逻辑。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 T4 / T7，按「参考优先级」以 `openwar3` 为主参考；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机导出表（ADR 0004），docs 自述结论 `[待核]`。锚均为固定提交 `f66d2830`。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 难度为开局落席冻结输入 | `openwar3/src/ai/index.ts:138,145`（`MeleeAi.add` → `new AiPlayer(...)`）、`openwar3/src/game/rts.ts:1401,1465,1480`、`openwar3/src/ai/aiPlayer.ts:331-352` | 难度由 seat 构造参数传入、非逐帧权威运行态 | 不照搬 TypeScript 类结构；本项目按冻结定义只读分派落地 |
| K2 `[已核]` 决策分 pass 与独立时钟 | `openwar3/src/ai/index.ts:25-56,167-173,206-242,248-266`、`openwar3/src/ai/casting.ts:45` | 决策周期形状、整数帧换算后由 `AiState` 日程承接 | 浮点秒 dt / 分数错峰不照搬；不改 `step()` 帧阶段 |
| K3 `[已核]` 各端重算口径 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 / `R12.7` | 决策不进联机 `CommandBatch` | 不借 `openwar3` authority-side 命令下发（`docs/melee-ai.md:509-526`） |

## 验证方式

VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言。
