# jass-vm-triggers Specification

## Purpose

定义 1.0 里程碑 M6「完整 JASS VM + 触发器」的确定性契约：本机合法导出脚本的运行时读取与内容身份、30 Hz 整数帧内的解释执行、触发器事件 / 条件 / 动作与原生函数子集、零资产与 ADR 0002 契约边界；脚本解释只作 AI 决策器内部形态与触发器语义承接，MUST NOT 开放 N3 自定义地图 / N4 剧情战役形态。

## Requirements

### Requirement: 脚本运行时读取与零资产内容身份

系统 SHALL 在运行时从玩家本机合法客户端导出的 JASS 脚本（`common.j` / `Blizzard.j` / 地图 JASS / melee AI 脚本）读取脚本内容，经既有 `w3-content` / `w3-app` 注入通路派生冻结的脚本身份与原生函数登记，MUST NOT 把脚本 / 四字符 rawcode / 原版字段名 / 具体数值 / MPQ 派生数据写进仓库、编译期常量或权威定义（ADR 0001 路径 A / ADR 0004 / §14）。脚本身份 SHALL 经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部，联机两端定义不一致由既有内容身份校验显式拒绝；缺源脚本时 MUST 中性回落、既有行为逐字节不变、不静默降级（R7.6 / R12.7 / ADR 0004）。本 change MUST NOT 重建 M1 已删除的 4 张自定义结构表、12 张必需表契约不变（`WC3-MELEE-RULES.md:502`）。[已核：运行时读本机合法导出为五参考项目通行做法；待核：脚本清单 / 原生函数子集的具体条目数，运行时读本机导出数据核对消除]

#### Scenario: 脚本只读注入与零资产静态断言（R7.6 / R12.7 / ADR 0001 / 0004）

- **WHEN** 在干净环境构造冻结定义并分别以合成回落与运行时注入的本机合法导出脚本构造对局，核对 `defs_hash` / `content_hash` 与 `git ls-files` 资产扫描
- **THEN** 注入脚本只改变运行时派生结果、不进仓库；仓库零脚本 / MPQ 派生表 / 四字符 rawcode / 原版字段名 / 具体数值，12 张必需表契约不变；缺源脚本时 `defs_hash` / 逐帧 `compute_state_hash()` 与中性回落逐字节一致，`openspec validate --all` 通过（R7 / R12 / §14 / ADR 0001 / 0004）

#### Scenario: 内容身份敏感性与旧定义显式拒绝（ADR 0004 / ADR 0002）

- **WHEN** 改动注入脚本的任一登记条目并对比 `content_hash()`，随后以身份不一致的冻结定义尝试恢复快照
- **THEN** `content_hash()` 经 `compute_defs_hash` 如实改变并进入快照头部，恢复按既有 `DefsMismatch` / `ContentMismatch` 显式拒绝；「漏接任一段登记」的退化实现被内容身份断言拦截（ADR 0002 / ADR 0004 / `CODEBUDDY.md §5` 形态①）

### Requirement: 整数帧确定性解释执行与唯一状态所有者

JASS 解释执行 SHALL 落在 30 Hz 整数帧、`SimFixed` Q47.16 整数数学与稳定 `EntityId` 顺序内，消费既有 match-owned 随机流与 `seed`（随快照），MUST NOT 引入墙钟 / `f32` / `f64` 权威态 / `HashMap` 迭代顺序 / 第二套随机流 / 表现层独立随机源 / 第二大状态所有者（ADR 0002 §1-5）。脚本产生的玩法动作 MUST 经既有 `GameplayCommandQueue → step → apply_gameplay` 命令面与 `Settlement` 单一所有者结算，MUST NOT 新增绕过 `step()` 的旁路写入（R9.3 / R13.6 / R12.2）。VM 执行游标 / 触发器登记 / 决策队列若成为权威状态，MUST 同时进入 `compute_state_hash()`、由 `SNAPSHOT_VERSION` 定义的快照、`restore_snapshot()` 与 `first_difference()` 四处（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。

#### Scenario: 同 seed 重放与快照恢复从 N+1 继续（R12.4 / ADR 0002 §2-4、§8）

- **WHEN** 同源两台对局以同一冻结开局、同一真人命令流与注入脚本交错推进到可判定帧，并在帧 N 捕获含 VM 执行状态的快照、销毁实例、恢复后继续跑到帧 M
- **THEN** 触发序 / 消费序列 / 执行游标从快照恢复、每帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`、无重复执行；「墙钟参与 / 抽取顺序不稳定 / 随机流漏接哈希或快照」的退化实现令对应回归验红、恢复后通过（R12.4 / R8.6 / `CODEBUDDY.md §5` 形态① / 形态②）

#### Scenario: 旁路写入与可移动性过滤不被绕过（R1.4 / R9.3 / R13.6 / ADR 0002 §5）

- **WHEN** 校验脚本产出的玩法动作集合、命令生成集合与只读投影消费路径
- **THEN** 每个动作只经既有命令面与共享结算服务、MUST NOT 由表现层反写 `PlayerEconomy.gold` / `HeroState.xp` / 背包、MUST NOT 生成绕过 `step()` 的旁路；金矿 / 树木 / 主基地等建筑与资源点 MUST NOT 出现在 `Move` 命令的 Scenario 中或响应 `Move`，表现层只经 owned 只读投影消费（R1 / R1.4 / R9.1 / ADR 0002 §5）

### Requirement: 触发器事件 / 条件 / 动作与原生函数子集

系统 SHALL 以数据驱动的触发器登记承接事件 / 条件 / 动作与原生函数子集，按稳定触发序与稳定 `EntityId` 顺序在既有帧阶段确定性分派；MUST NOT 按脚本名 / 四字符 rawcode / 名字白名单特判，MUST NOT 复制 AGPLv3 代码或引入 Java / LibGDX / Netty 依赖（ADR 0001 / ADR 0003 第七次修订 / OCP / DIP）。R7.6 专门边界不变：道具 abilList / 效果 MUST 继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 由 VM 直接执行任意 JASS 技能（R7.6 / N5）。JASS VM 能力 MUST NOT 解读为开放 N3 自定义地图 / N4 剧情战役形态，边界重评如实登记为待拍板（ADR 0003 第七次修订 `docs/decisions/0003-scope.md:190`）。

#### Scenario: 触发器闭环与拒单（R12.7 / R7.6 / ADR 0003 第七次修订）

- **WHEN** 对注入的触发器登记分别投递合法事件、非法 / 无目标命令与错配原生函数，推进结算帧并与另一实例交错逐帧比对
- **THEN** 合法事件按稳定序分派到动作且真改权威状态，非法 / 错配显式拒单、不改权威状态；道具效果仍走 `EffectDef` 组合、无 JASS 技能直调，双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致（R7.6 / R12.7 / ADR 0002）

#### Scenario: 零名字特判与范围边界静态断言（R1.2 / R9.1 / ADR 0001）

- **WHEN** 核对触发器分派入口源码、仓库资产扫描与 1.0 范围登记
- **THEN** 结算入口无散落 `if script_name == ...` 分支、无四字符 rawcode / 原版字段名 / 具体数值入库，`git ls-files` 零脚本 / 资产命中；N3 / N4 仍属 1.0 不做、边界重评登记为待拍板（S1–S6 / N1–N6 / §14 第 2 条 / ADR 0001）

### Requirement: 新增权威状态与版本契约、规则边界不扩范围

若实施期确需新增权威状态字段，系统 MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处同步，并按 ADR 0002 §6-8 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移、golden hash 按新实现连跑两次实跑重取（不沿用 v24 值）、全仓版本断言与包版本字节断言同步（ADR 0002 §7-8 / ADR 0005 §3 / M4 v24 先例）。MUST NOT 新增帧阶段 / 命令排序键 / `CommandKind` 变体、MUST NOT 扩展 `WorldView` / `EntityView`、MUST NOT 改 `w3net.proto` message / oneof / 字段 / tag（ADR 0002 §2-3 / ADR 0005 §3）。本 change 范围仅限 M6 里程碑，M7 联机 / 回放 / 操作层收口与 1.0 人工验收不在本 change 内（里程碑 `:57` / ADR 0003）。CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口 8.x 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过（`CODEBUDDY.md §10`）。[待核：真窗口人工验收与双平台逐字节比对属归人工 / VM 的制度性待核]

#### Scenario: 版本契约与旧版本明确拒绝（ADR 0002 §6-8 / ADR 0005 §3）

- **WHEN** 在实施期新增权威字段后核对三版本号 / 全仓断言，并以旧 v24 快照、回放与网络包尝试恢复 / 解码
- **THEN** 三版本号全套同步、旧版本在解码 payload 前明确拒绝、golden hash 按新实现两次实跑重取且 `diff` 无差异、复核记录写入 `docs/decisions/0002-determinism.md`；`openspec validate --all` 与 `python tools/scripts/verify_all.py` 只读门禁通过（ADR 0002 / M4 v24 先例）

#### Scenario: 范围边界与人工清单如实登记（ADR 0003 / `CODEBUDDY.md §10`）

- **WHEN** 收尾核对 `git diff -- crates/w3-net/` / `w3net.proto`、命令变体与 `decision-memo.md` 人工清单
- **THEN** 无 proto / 命令变体 / 帧阶段扩范围，M7 收口与 1.0 人工验收归 M7；真窗口 8.x / CI 双平台 / 双平台 golden hash 比对 / macOS / ARM64 一律标「待人工 / 待 VM」、不标通过，远端同步由人工执行（ADR 0003 / §10）
