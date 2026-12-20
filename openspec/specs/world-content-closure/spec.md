# world-content-closure Specification

## Purpose

定义 1.0 里程碑 M5「世界内容」的闭环契约：把 R9 表中酒馆 / 雇佣兵营地 / 地精实验室 / 市场 / 泉水 / 巨龙栖地 / 船坞 / 传送门等中立建筑余项接到既有 `NeutralBuildingState` 与 `NeutralBuildingKind` 数据驱动查表，把 R7.3 / R7.4 / R8.2 本机已核真值经运行时玩家本机合法导出表与既有 `DefinitionTables` 分层查表承接，形成拾取 / 购买 / 清野 / 中立交互闭环与确定性掉落；坚持 ADR 0001 / 0004 零资产、ADR 0002 确定性硬门禁、R7.6 道具效果专门边界，且不重建 M1 已删除的 4 张自定义结构表、不引入归 M6 的 JASS VM / 触发器。

## Requirements

### Requirement: 中立建筑余项按数据驱动权威态交互结算

系统 SHALL 把 R9 表中酒馆 / 雇佣兵营地 / 地精实验室 / 市场 / 泉水 / 巨龙栖地 / 船坞 / 传送门 8 类中立建筑余项接到既有 `NeutralBuildingState`（`registered` / `spawned` / `restored` / `trades` / `transfers` / `interactions` / `facts`）与 `NeutralBuildingKind` 定义层查表，类别 SHALL 由数据表注入、MUST NOT 按建筑名字 / 市场 ID 特判；`activationRadius` / `interactionType` 与专门交互命令面 SHALL 复用既有 `neutralinteract` 口径，对点地面 / 无目标一律拒单（R9.1 / R9.3 / ADR 0002 / OCP / DIP / `WC3-MELEE-RULES.md:202-215,371`）。中立建筑 MUST 不可移动、无主、可被交互，MUST NOT 出现在 `Move` 命令的 Scenario 中或响应 `Move`（R1 / R1.4 / R9.1）；交互（购买 / 招募 / 使用服务）MUST 走既有命令面与资源结算、不新增旁路写入（R9.3 / R13.6）。招募 / 恢复 / 兑换 / 传送等结果及交互计数 SHALL 全部为权威状态，按稳定 `EntityId` 顺序同步进 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照、`first_difference()` 与 `restore_snapshot()` 四处（ADR 0002 §6-8 / `CODEBUDDY.md §5`）。[已核：R9 建筑与功能、R9.1 数据驱动锚；取舍：项目交互命令面]

#### Scenario: 8 类余项交互闭环与拒单（R9.1 / R9.3 / R1.4）

- **WHEN** 对注入的 8 类中立建筑分别提交合法交互命令、对点地面 / 无目标非法命令与 `Move` 命令，推进结算帧并与另一实例交错逐帧比对
- **THEN** 合法交互按类别查表分派到招募 / 恢复 / 兑换 / 传送结果且真改权威状态、金币 / 木材走既有资源结算；非法命令拒单、中立建筑不响应 `Move`；双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`（R9 / R12.4 / ADR 0002）

#### Scenario: 权威字段四处同步与零名字特判（ADR 0002 §6-8 / `CODEBUDDY.md §5`）

- **WHEN** 在帧 N 捕获含中立交互权威态的快照、恢复后从 N+1 继续，并刻意让某类字段漏接哈希 / 快照或把类别查表改成名字白名单
- **THEN** 恢复后逐帧哈希与原实例一致、交互 / 事实不重复累计；退化实现被内容身份断言与静态断言拦截、恢复后通过，且结算入口无散落 `if building_name == ...` 分支（R9.1 / ADR 0002 / SRP / OCP / DIP）

### Requirement: R7 / R8 已核真值经运行时导出承接且不重建已删结构表

系统 SHALL 把 R7.3 地精商店固定清单（本机核定 `NeutralUnitFunc.txt` `[ngme]` 的 `Sellitems` 11 项）与随时间逐步解锁、R7.4 `PawnItemRate=0.50` / `PawnItemRange=300`（`MiscGame.txt`）、R8.2 野怪真实等级（`UnitBalance.slk.level`）与地图 JASS `ChooseRandomItemEx(ITEM_TYPE_*, level)` 掉落等级梯度，经运行时玩家本机合法导出数据与既有 `DefinitionTables` 分层查表接到拾取 / 购买 / 售卖 / 清野 / 掉落结算链（R7.3 / R7.4 / R8.2 / ADR 0001 路径 A / ADR 0004 / `WC3-MELEE-RULES.md:181-182,191,536-537`）。上述真值 MUST NOT 冻结进 `FrozenDefinitions` 编译期常量、MUST NOT 入库、MUST NOT 写进状态哈希 / 快照头部的原版字段名 / 四字符 rawcode / 具体数值；缺源表时 MUST 中性回落、既有行为逐字节不变（ADR 0001 / 0004 / §14）。本 change MUST NOT 重建 M1 第六块按用户 2026-12-18 拍板删除的 `CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml` 四张自定义结构表（16→12 张必需表契约）或恢复其旧注入通路；真值注入与回归的完整 JASS VM + 触发器承接归 M6（ADR 0003 / `WC3-MELEE-RULES.md:502` / 里程碑 `:56`）。[已核：上述本机导出真值；待核：R8.2 绿 / 黄 / 红颜色阈值、R8.5 归巢半径、时间解锁具体时刻等本机数据未编码数值，保持合成中性不臆造]

#### Scenario: 真值注入与零资产静态断言（R7.3 / R7.4 / R8.2 / ADR 0001 / 0004）

- **WHEN** 在干净环境构造冻结定义并分别以合成回落与运行时注入的本机合法导出表构造世界内容脚本，核对 `git ls-files` 与 `defs_hash` / `content_hash`
- **THEN** 注入真值只改变运行时派生结果、不进仓库；仓库零 MPQ 派生表 / 四字符 rawcode / 原版字段名 / 具体倍率与清单数值，12 张必需表契约不变、无 4 张已删表的 Row / 解析 / builder 复活；缺源表时逐字节回落一致（R7 / R8 / §14 / ADR 0001 / 0004）

#### Scenario: 已核与待核分界不被冒充（R8.2 / R8.5 / §14 第 2 条）

- **WHEN** 核对 R8.2 等级分布 / 掉落梯度与绿 / 黄 / 红颜色阈值、R8.5 归巢半径、R7.3 时间解锁具体时刻在实现与文档中的状态标记
- **THEN** 本机已核项标注 `[已核]` 并带 `路径:行号` 锚、无编码数据的数值保持 `[待核]` 且不冻结原版真值 / 不冒充人工核对通过；R5.5 高地加成 / R3.5 / R11.3 / R12.5 等待拍板项未被静默纳入（R8.2 / §14 第 2 条 / ADR 0004）

### Requirement: 拾取 / 购买 / 清野 / 中立交互闭环与确定性掉落

系统 SHALL 使拾取地面物品、商店购买与售卖、清野击杀收益与掉落、中立建筑交互四条闭环在同一条确定性结算链上可执行：地面物品 / 物品实例独立充能、六格背包、黄金 / 木材资源、经验与掉落结果全部由 `w3-core` 唯一状态所有者结算，表现层只经 owned 只读投影消费、MUST NOT 反写权威状态（R7.2 / R7.3 / R7.5 / R8.3 / R8.6 / R9.3 / ADR 0002 §5）。掉落抽取、市场随机刷新与商店时间解锁 SHALL 复用既有 match-owned 整数 LCG + `seed` 随对局快照 + `rng_state` / `rng_draws` / `next_rng_seq` 事件驱动消费序列，按稳定 `EntityId` 顺序、与地图掉落等级梯度查表组合；死亡 / 刷新事件 MUST 幂等、同一死亡不重复掉落、同一刷新批次不重复消费、重放逐帧一致（R8.6 / R7.3 / R12.4 / ADR 0002 §4、§6-8）。MUST NOT 引入墙钟 / `f32` / `f64` / `HashMap` 迭代顺序 / 表现层独立随机源 / 第二套随机流（ADR 0002）。道具 abilList / 效果 MUST 继续走 `EffectDef` 组合与 `Settlement` 单一所有者、MUST NOT 直接执行任意 JASS 技能（R7.6 / N5）。

#### Scenario: 四条闭环双实例逐帧一致（R7.2 / R7.3 / R8.3 / R9.3 / ADR 0002）

- **WHEN** 构造含拾取 / 购买 / 售卖 / 清野 / 中立交互的同一命令帧流，两实例交错推进到可判定帧并逐帧比对
- **THEN** 背包实例身份 / 库存 / 资源 / 经验 / 掉落 / 中立交互结果按稳定 `EntityId` 序确定性产出，双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致、`first_difference()` 为 `None`，表现层只读投影不反向影响权威状态（R7 / R8 / R9 / R12.4 / ADR 0002 §5-8）

#### Scenario: 确定性掉落与形态① / ②反向验证（R8.6 / `CODEBUDDY.md §5`）

- **WHEN** 在帧 N 捕获含随机流状态的快照、销毁实例、恢复后跑到帧 M 并与同脚本基线比对，且刻意把抽取顺序改成不稳定顺序 / 让随机流漏接哈希 / 让死亡事件重复投递
- **THEN** `seed` / `rng_state` / 消费序列从快照恢复、掉落清单逐帧一致、死亡与刷新幂等；退化态对应回归必失败、恢复后必通过，并加测试内反例元断言防恒真（形态①）与 A-B 改坏验红对照输出（形态②，登记在 `decision-memo.md`）；`cargo test -p w3-core --test determinism -- --nocapture` 全绿（R8.6 / R12.4 / ADR 0002 §4、§8）

### Requirement: 新增权威状态与版本契约、规则边界不扩范围

若实施期确需新增权威状态字段，系统 MUST 同时进入 `compute_state_hash()` / `capture_snapshot()` / `restore_snapshot()` / `first_difference()` 四处同步，并按 ADR 0002 §6-8 bump `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（当前 24）、旧版本快照 / 回放 / 网络包按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝、不提供跨版本迁移、golden hash 按新实现连跑两次实跑重取（不沿用 v24 值）、全仓版本断言与包版本字节断言同步（ADR 0002 §7-8 / ADR 0005 §3 / M4 v24 先例）。MUST NOT 新增帧阶段 / 命令排序键 / `CommandKind` 变体、MUST NOT 扩展 `WorldView` / `EntityView`、MUST NOT 改 `w3net.proto` message / oneof / 字段 / tag（ADR 0002 §2-3 / ADR 0005 §3）。本 change 范围仅限 S4 / S5 / S6 世界内容，完整 JASS VM / 触发器与 AI 六类行为归 M6、联机 / 回放 / 操作层收口与 1.0 人工验收归 M7，MUST NOT 借本 capability 扩范围（里程碑 `:56-57` / ADR 0003）。CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」；真窗口 8.x 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过（`CODEBUDDY.md §10`）。[待核：真窗口人工验收与双平台逐字节比对属归人工 / VM 的制度性待核]

#### Scenario: 版本契约与旧版本明确拒绝（ADR 0002 §6-8 / ADR 0005 §3）

- **WHEN** 在实施期新增权威字段后核对三版本号 / 全仓断言，并以旧 v24 快照、回放与网络包尝试恢复 / 解码
- **THEN** 三版本号全套同步、旧版本在解码 payload 前明确拒绝、golden hash 按新实现两次实跑重取且 `diff` 无差异、复核记录写入 `docs/decisions/0002-determinism.md`；`openspec validate --all` 与 `python tools/scripts/verify_all.py` 只读门禁通过（ADR 0002 / M4 v24 先例）

#### Scenario: 范围边界与人工清单如实登记（ADR 0003 / `CODEBUDDY.md §10`）

- **WHEN** 收尾核对 `git diff -- crates/w3-net/` / `w3net.proto`、命令变体与 `decision-memo.md` 人工清单
- **THEN** 无 proto / 命令变体 / 帧阶段扩范围，JASS VM / 触发器与 AI 归 M6、M7 人工验收归 M7；真窗口 8.x / CI 双平台 / 双平台 golden hash 比对 / macOS / ARM64 一律标「待人工 / 待 VM」、不标通过，远端同步由人工执行（ADR 0003 / §10）
