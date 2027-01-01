## ADDED Requirements

### Requirement: 施法决策分层与不作弊可用性门

系统 SHALL 复用并扩展 `w3-core` 既有 `run_ai_casting` / `sim_match_ai_casting.rs` 接缝，以 `openwar3` 固定提交 `f66d2830` 的 `src/ai/casting.ts:45,226,497-524,605-623`、`docs/melee-ai.md:268-334` 为只读对照提供施法决策分层：施法决策 MUST 有与建造 / 进攻 pass 分离的独立时钟并换算成 30 Hz 整数帧周期；每个 pass MUST 按稳定 `EntityId` 序构造友方池 `own` 与敌方池 `foes`、`seenFoes` 一类可见性过滤 MUST 只读消费 `R10.5` 按玩家视角分槽的**权威迷雾状态**、MUST NOT 反写 `RtsMatch` / 另立第二套网格 / 在此处引入 `bypassFog` 门；`CAST_RULES` 一类规则表 MUST 可精确查表、未知 code 显式失败不静默回落；决策顺序 MUST 稳定（`armAutocasts` → `tickDefend` → `tryCast`）且命令卡序稳定。可用性 MUST 由既有技能 / 命令校验门（`castUseError` 一类）回答魔力、冷却、升级前置、Targets Allowed、目标阵营与「是否有尸体」，AI MUST NOT 比玩家的点击更宽松，非法目标 / 冷却中 / 魔力不足 / 未达升级前置 MUST 被拒绝；施法命令 MUST 经既有 `validate_gameplay_command` + `apply_gameplay` 同一门、无旁路写权威状态（`R9.3`），`R1.1` 分类下不可移动实体 MUST NOT 出现在 `Move` 命令中。系统 MUST 沿用形态①「冻结定义只读分派」，`run_ai` 从 `defs` 只读消费难度；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` 或回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流、MUST NOT 改 `w3-net` 协议 / `MeleeConfig`；`[待核]` 周期 / 阈值 / 目标评分 MUST 按 ADR 0004 运行时读本机合法导出表注入、不冻结进编译期玩法常量；未注入态中性 `Gather` 回落 MUST 逐字节不变。若新增权威运行态字段，MUST 声明该字段进入 FNV-1a 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 29）、同时进入恢复与 `first_difference()`，并按 `CODEBUDDY.md §5` 完成 29→30、golden hash 重取与反向验证改坏验红；本 change 优先不新增权威字段、不 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4`、`R10.5` / `R9.3` / `R1.1`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T4 / T7 与「参考优先级」。

#### Scenario: 独立 pass 时钟与友敌池稳定序

- **WHEN** 以注入难度态构造两个同源 `RtsMatch` 并推进多个施法 pass，遍历 `own` / `foes` / 命令卡序与规则表查表结果
- **THEN** 施法 pass MUST 与建造 / 进攻 pass 分离且为 30 Hz 整数帧周期，友敌池与命令卡序 MUST 按稳定 `EntityId` 序逐字节一致、无重复，未知 code MUST 显式失败；两端逐帧状态哈希一致且可被 `first_difference()` 诊断（`R12.2` / `R12.4` / `R12.7`）

#### Scenario: 不作弊可用性门与迷雾权威分槽只读消费

- **WHEN** 构造魔力不足 / 冷却中 / 未达升级前置 / 非法目标 / 无尸体，以及隐身未被反隐揭示的目标
- **THEN** 可用性门 MUST 全部拒绝且 AI MUST NOT 比玩家点击更宽松；可见性过滤 MUST 只读消费 `R10.5` 权威迷雾分槽、不反写权威态 / 不另立第二套网格；迷雾权威态仍进 FNV-1a 哈希、`SNAPSHOT_VERSION` 快照、恢复与 `first_difference()`；未注入态 golden hash 与中性 `Gather` 回落逐字节不变

#### Scenario: 形态①反例元断言（决策源唯一与不入帧流）

- **WHEN** 故意构造「施法决策命令注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「绕过 `castUseError` 可用性门」「反写迷雾权威态或另立网格」「注入未进 `defs_hash`」「不可移动实体收到 `Move`」缺陷态
- **THEN** 对应回归 MUST 验红、修复态 MUST 通过，`CODEBUDDY.md §5` 形态①反向验证成立；联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致（`R12.2` / `R12.4` / `R12.7`）
