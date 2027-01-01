## 决策

### D1 静态表 + 精确查表 + 同模块外置测试

沿用技能十子 change 已验证的形态：编译期静态表、精确查表函数、`#[cfg(test)] #[path = "..._tests.rs"] mod tests;` 同模块外置（保持私有项访问、不搬到 crate 根 `tests/`）。业务规则 `R12.7`，核实状态 `[取舍]`（本项目编码基线）。

- **ADR 0002 影响**：纯函数静态表不进权威状态、不进哈希 / 快照；`run_ai` 既有中性回落逐字节不变。
- **备选**：① 把难度做成 `AiState` 新字段 → 否，本批只落语义层，难度承接由子 change 2 规格门拍板；② 散落 `if difficulty == ...` → 否，无法查表 / 稳定序 / 反例验证。
- **架构原则**：SRP（语义表单一职责）、OCP（新增难度不改判据）、显式失败不静默降级。

### D2 难度差异按「脚本守卫 / 引擎特权」分账

`docs/melee-ai.md:221-266` 明确 Easy 全在脚本（40 处 `!= MELEE_NEWBIE`）、Insane 全在引擎（两项特权）、Normal 是两者皆无；故静态表用 `script_guard` / `engine_privilege` 两个布尔语义列，而不是一个连续倍率滑块。业务规则 `R12.7`，核实状态 `[已核]`（固定提交锚）。

- **ADR 0002 影响**：`bypassFog` 一类知识门不改写迷雾权威态；采集倍率只在入账形状登记，实际结算由子 change 4 / 7 承接。
- **备选**：① 用 Computer+ `PlusProfile` 数值当三档真值 → 否，Computer+ 是原创增强 AI、其数值自述非 WC3 数值；② 把倍率冻结进编译期玩法常量 → 否，ADR 0004。
- **架构原则**：正确性 / 确定性优先、冻结输入边界。

### D3 数值真值 `[待核]` 不冻结

倍率分子、newbie 首波延迟帧 / 波间隔帧、扩张耐心次数、升级上限在本表以**合成中性形状**登记，供查表与回归使用；真值由子 change 2 起的运行时注入路径按 ADR 0004 读本机合法导出表，本表数值不冒充核定真值。核实状态 `[待核]`（`openwar3/src/ai/ids.ts:387-402`、`docs/melee-ai.md:246-263` 自述为社区经验值）。

## 架构设计原则对照

- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，本批不新增权威字段。
- 只读参考不复制代码：`openwar3`（MIT）只借语义分层、用 Rust 重写等价逻辑。
- 显式失败不静默降级：未知难度码返回 `None`，不回落默认档。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 T4（`openwar3` 玩法 / 技能语义主参考兼 AI 施法）与 T7（AI 与 HUD 交互工程实践）。按「参考优先级」以 `openwar3` 为主参考，`W3AndroidEngine`（AGPLv3）只作补充；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值运行时读本机导出表（ADR 0004），`openwar3` docs 自述结论一律 `[待核]`。锚均为固定提交 `f66d2830`。

| 结论 | 参考 / 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 三档码与倍率形状 | `openwar3/src/ai/ids.ts:383-385,387-402` | 三档枚举名与数值形状、倍率只在入账乘一次 | 倍率 `2` 是社区经验值 `[待核]`，不冻结进编译期玩法常量 |
| K2 `[已核]` 难度分层 | `openwar3/docs/melee-ai.md:221-266` | 脚本守卫 / 引擎特权 / 中间基准档三分 | 不照搬 TypeScript 类结构 |
| K3 `[已核]` 脚本守卫锚 | `openwar3/src/ai/aiPlayer.ts:723-727`、`openwar3/src/ai/index.ts:37-40,366-369` | newbie 升级上限、波延迟 / 波间隔、扩张耐心阈值形状 | 阈值 `[待核]`，浮点秒换算整数帧 |
| K4 `[已核]` 引擎特权锚 | `openwar3/src/ai/aiPlayer.ts:331-352,376-425`、`openwar3/src/game/rts.ts:1465-1480`、`openwar3/src/sim/world.ts:29876-29879` | `bypassFog` 知识门、DEPOSIT 端 factor 且仍穿 `upkeepShare` / `afterTax` | 迷雾仍是表现层只读派生 / R10.5 权威口径，特权不改写矿点枯竭与携带量 |
| K5 `[取舍]` 决策源落点 | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已拍板口径 | 各端 `run_ai` 重算、决策不进联机 `CommandBatch` | 不借 `openwar3` authority-side 命令下发（`docs/melee-ai.md:509-526`） |

## 验证方式

VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归须含形态①反例元断言。
