# Spec Delta

## MODIFIED Requirements

### Requirement: 商店购买事务与定义层货架

商店购买 SHALL 为单一事务：交互半径 / 使用者 / 货架可用性 / 黄金 / 库存 / 背包空位校验 → 精确扣费 → 建实例 → 入六格背包 → 库存递减（R7.3 / R9.1 / R9.3）；任一校验失败或后续步骤失败 MUST 事务性回滚退款、恢复库存、不生成半实例（R9.3）。货架清单 / 类别 / 价格 / 库存上限 / 刷新间隔 / 解锁时间 SHALL 为 `FrozenDefinitions` 冻结定义层常量 `[待核]`、经 `compute_defs_hash` 进 `defs_hash` / `content_hash` 快照头部；商店库存 / 刷新计数是**权威状态**进哈希 / 快照 / `first_difference()`（ADR 0002）。M5 承接的 R7.3 地精商店固定清单 11 项、随游戏时间逐步解锁与 R7.4 `PawnItemRate=0.50` / `PawnItemRange=300` 均为本机合法导出表运行时注入的**真值通道**，MUST NOT 冻结进权威定义、MUST NOT 入库、MUST NOT 重建 M1 已删除的 `NeutralCategories` / `DefIdAliases` 等自定义结构表（R7.3 / R7.4 / ADR 0001 路径 A / ADR 0004 / §14 / `WC3-MELEE-RULES.md:181-182,502`）。商店建模（R9.1 中立建筑实体 vs 定义层货架）与交互距离走既有 `activationRadius` 数据驱动口径、不用市场 ID 特判（R9.1 / `WC3-MELEE-RULES.md:371`）。

#### Scenario: 扣费入包库存递减事务与失败退款（R7.3 / R9.3 / ADR 0002）

- **WHEN** 英雄在交互半径内购买货架道具，分别在黄金充足 / 不足、背包有空位 / 满包、库存有余 / 售罄三种条件下提交购买命令
- **THEN** 成功路径精确扣 `PlayerEconomy.gold`、建独立实例入包、库存递减且四者同进 `compute_state_hash()` / `capture_snapshot()`；失败路径精确退款 / 恢复库存 / 不生成半实例（复用 `submit_*` / `refund_*` 事务先例，`sim_match.rs:1376,1411,1594,1634`），双实例逐帧哈希一致（R12.4 / R9.3 / ADR 0002 §6-8）

#### Scenario: 货架定义层数据与零资产（R7.3 / R9.1 / ADR 0001 / §14）

- **WHEN** 在不含 `config.toml` 与导出目录的干净环境构造商店冻结定义，改动任一货架价格 / 库存条目，对比 `content_hash()`
- **THEN** 构造成功、零文件 IO、货架全部为合成原创编译期整数 `[待核]`（不含 `ngme` / `nmrk` / 半价 / `goldCost` / `stockMax` 等参考项目值，规则 `:382` / `:373`），`content_hash()` 经 `compute_defs_hash` 改变并进快照头部；交互判据由定义层类别数据驱动、MUST NOT 用建筑名白名单（R9.1 / R1.2 / §14）

#### Scenario: 黄金结算不新增旁路写入（R9.3 / R13.6 / R1.4）

- **WHEN** 校验购买 / 拾取 / 售卖的黄金结算路径与命令生成集合
- **THEN** 黄金变动只经既有命令面与共享结算服务、MUST NOT 新增旁路写入或由表现层反写 `PlayerEconomy.gold`（R9.3 / ADR 0002 §5）；商店（中立建筑）/ 地面物品不可移动、MUST NOT 生成 `Move`（R1.4 / R9.1），新增命令变体 MUST NOT 借 R13.6 `:314` 的只读视图约束放松旁路门禁

#### Scenario: R7.3 / R7.4 真值闭环与零资产（R7.3 / R7.4 / ADR 0001 / 0004 / §14）

- **WHEN** 以运行时注入的本机合法导出表构造商店货架 / 回购价定义，并在干净环境（不含 `config.toml` 与导出目录）构造合成回落对照
- **THEN** 购买 / 售卖 / 交互距离判定按注入真值确定性产出、双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()` 一致；真值只经运行时注入、`git ls-files` 无 MPQ 派生表 / 四字符 rawcode / 原版字段名，缺源表时合成回落与原行为逐字节一致；`openspec validate --all` 通过（R7.3 / R7.4 / R12.4 / ADR 0002 / §14）

### Requirement: 确定性随机码消费与市场刷新

市场刷新随机码 SHALL 复用 P8.5c match-owned 整数 LCG + `seed` 随对局快照、`rng_state` / `rng_draws` / `next_rng_seq` 事件驱动流 + 显式消费序列契约（R8.6 / ADR 0002 §4），按稳定 `EntityId` 顺序确定性消费；消费序列 / 随机流状态 MUST 同步进 FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照与 `first_difference()`（ADR 0002 §6-8）。MUST NOT 用本地表现层随机源、墙钟、`f64`、Godot `RandomNumberGenerator` / `randomize()` / `HashMap` 迭代顺序。刷新事件 MUST 幂等、同一刷新批次不重复消费（R7.3 / R8.6）。M5 承接的 R7.3 地精商店时间解锁与 R9 市场随机刷新 SHALL 复用同一条消费序列、与 R8.6 掉落抽取按稳定 `EntityId` 序互不串扰，不新增独立专用刷新流 / 第二套随机源（R7.3 / R8.6 / R9 / §14 第 2 条）。「独立专用刷新流 vs 复用掉落流」的历史 Q6 待拍板项按本条收口为复用既有序列。

#### Scenario: 种子随快照且重放逐帧一致（R8.6 / R12.4 / ADR 0002）

- **WHEN** 在帧 N 捕获含随机流状态的快照、销毁实例、恢复后继续跑到帧 M，并与未中断直接跑到帧 M 的实例同脚本比对
- **THEN** `seed` / `rng_state` / 消费序列从快照恢复、每帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`，市场刷新清单逐帧一致（R8.6 / R12.4）；「随机流漏接哈希或快照」的退化实现被反例断言拦截（ADR 0002 §4 / §7 / Q6）

#### Scenario: 事件驱动消费按稳定顺序且两端一致（R8.6 / R12.2 / ADR 0002）

- **WHEN** 同一帧多个商店批次触发刷新，一端逐帧推进、另一端一次推进 8 帧，并对同一刷新批次重复投递通知
- **THEN** 随机码按稳定 `EntityId` 顺序消费、两端逐帧哈希与快照字节逐条一致、重放不双重消费、幂等不重复刷新（R8.6 / R12.2 / ADR 0002 §3-4），随机流单一所有权不被表现层可变对象消费（结论 8）

#### Scenario: 时间解锁与刷新共用稳定消费序列（R7.3 / R8.6 / R9 / ADR 0002 §4）

- **WHEN** 同一命令帧流下同时推进商店时间解锁、市场随机刷新与野怪掉落抽取，并与另一实例交错逐帧比对
- **THEN** 三类事件按稳定 `EntityId` 序共用既有消费序列、无独立随机源、刷新 / 死亡事件幂等，双实例逐帧哈希与快照一致、`first_difference()` 为 `None`；把消费顺序改成不稳定顺序的退化实现令该断言失败、恢复后通过（R8.6 / R12.4 / `CODEBUDDY.md §5` 形态① / 形态②）
