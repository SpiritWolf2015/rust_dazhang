# Spec Delta

## ADDED Requirements

### Requirement: 三乘子形状单一 Q47.16 结算点承接

系统 SHALL 在既有单一结算点按 `openwar3/src/sim/world.ts:23850 → :23854 → :23856 → :23857` 顺序承接 `pctOfMax` / `halfRing` / `spellTypeMult` 三个乘子形状，MUST 复用既有 Q47.16 整数原语与同源查表口径。业务规则 `R6` / `R12.2` / `R5.3` / `S3`，ADR 0002 / 0004；结论 R1 / R2 / R3 与 K1 / K2 / K3 / K4 / K7 / K10，见 `design.md`「## 参考项目对照」。

#### Scenario: 三乘子顺序、门控与 Q47.16 整数边界（R6 / R12.2 / 结论 R1 / R2 / K1 / K2 / K7 / K10）

- **WHEN** 在 `crates/w3-core/src/ability_wave_field.rs:90-133` 的 `settled_wave_amount()` / `settled_wave_damage()` 结算命中集 → 均摊 → 逐单位乘子 → 落伤害链
- **THEN** 系统 SHALL 按 `pctOfMax`（按目标 `max_hp` 比例）→ `halfRing`（内环全额 / 外环 `factor`）→ `spellTypeMult`（护甲类倍率 Q47.16 raw 槽位、非护甲数值）顺序施加，复用 `q47_mul`（`ability_aura_deep_effects.rs:541-545`）/ `wave_q47_mul`（`ability_wave_budget_reentry.rs:328-331`）以 `i128` 中间量、乘后 `>>16`、饱和到 `i64`；MUST NOT 引入 `f64` / `libm` / `Math.hypot` / `Math.sqrt` / 独立随机源 / 第二结算点；`spellapi_effects()` 双门控与槽位配对语义不变；验证见 `tasks.md` 1.1 / 5.1。

#### Scenario: halfRing 两环整数平方判据与 falling wave field 侧（R6 / R5.3 / 结论 R1 / R3 / K3 / K4 / K9）

- **WHEN** 判定目标落在内环还是外环（上游 `Math.hypot(t.x-w.x,t.y-w.y)-t.radius > fullRadius` 的等价形状）
- **THEN** 系统 SHALL 用 `within_wave_sweep`（`ability_wave_budget_reentry.rs:354-363`）同口径整数平方 `d2<=r2`（`i128` 防溢出）表达「到体边缘距离」，内环全额、外环乘 `factor`，且该判定 MUST 只落在 falling wave field（每波独立均摊）侧、MUST NOT 落在 travelling wave front（顺序预算扣减）侧；MUST NOT 把 `halfRing` 退化为单环或混入 `f64` 开方比例；01 篇 §5.18.4 既有已核锚按结论 K9 复用、不臆造新锚；验证见 `tasks.md` 1.2 / 5.1。

#### Scenario: 缺表 / 未登记 code / 中性夹具逐字节回落 C30 链（R12.2 / ADR 0004 / 结论 R3 / K12 / K15 / K16）

- **WHEN** 本机合法导出表缺列、逐 code 规则组未登记该 `code_id`、或合成 fixture 为中性值（`d()` NaN-safe 与 `dataCell` 两种「无值」区分，结论 K12）
- **THEN** 系统 SHALL 无条件逐字节回落 **C30 链**（`effect.amount.max(0)` 与既有均摊 / 建筑减伤口径），MUST NOT 把上游编译期默认字面量（结论 K13 / K14）冻结进本项目常量（ADR 0004，结论 K16）、MUST NOT 用 B 类倍率真值（无 SLK 导出列可核，结论 K15 / R3）造真值、MUST NOT 让未登记 code 也承接；`[待核]` 真值写明「谁、用什么、怎么消」；验证见 `tasks.md` 2.2 / 5.1。

### Requirement: 逐 code 规则组与同源查表口径

系统 SHALL 按 `code_id` 稳定序提供编译期静态规则组，MUST 保证升序 / 唯一 / 全在 213 真 code 白名单内，且只复用既有分派缝与已承接形状。业务规则 `R6` / `R12.2` / `S3`，ADR 0001 / 0004；结论 R1 / R3 / R4 与 K8 / K9 / K11 / K17 / K18 / K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 静态表稳定序、白名单与运行时真值注入（R6 / R12.2 / 结论 R1 / K17 / K18 / K19）

- **WHEN** 构造逐 code 规则组（沿用 C9 / C21 / C22 编译期静态表体例）并核 `SPELL_HANDLERS` / `DIRECTIONAL_WAVES` / `useSpecific` 三组 / `WAVE_FIELDS` 分派缝（结论 K17）
- **THEN** 系统 SHALL 令静态表按 `code_id` 升序、唯一、全部落在 213 真 code 白名单内；槽位真值 / 倍率 / 半径 / 预算 MUST 由本机合法导出表运行时注入、不冻结进编译期默认常量（ADR 0004）；静态表按 C9 先例 MUST NOT 进 `compute_defs_hash`；244 条 ≠ 213 code 不冒充逐项对齐、C24 后 213 真 code 全部有明确承接与剩 0 个固有盲区结论不变；验证见 `tasks.md` 2.1 / 5.2。

#### Scenario: 已承接形状不重复登记为新覆盖、不造第二套查表口径（R12.2 / R5.3 / 结论 R1 / R2 / K5 / K6 / K8 / K9 / K11 / K19）

- **WHEN** 收口 `buildingReduction`（`WaveField.building_reduction_raw` = DataD / `data_fixed[3]`，结论 K11）、`maxDamagePerWave`（DataF）、`each` 均摊、`WaveFront` 预算重入、光环回复侧 `pctOfMax`（`ability_aura_deep_effects.rs:539-562`）、`healWave` / `spendWave` 两套预算（结论 K5 / K6）
- **THEN** 系统 SHALL 复用 `WaveField` / `wave_field()` / `AuraDeepLedger` / `q47_mul` / `wave_q47_mul` 同源口径（结论 K8），MUST NOT 把 `each` / `buildingReduction` / 光环回复侧 `pctOfMax` / `WaveFront` 预算重入 / `healWave` 重复登记为「新覆盖」、MUST NOT 造第二套查表口径；同名两机制 `pctOfMax`（光环再生按 maxHp/maxMana、波次伤害按受害者 maxHp，结论 K7）按结论 K8 / K9 只借共用定点乘原语、不重复登记；严格落在结论 K19 的可承接增量边界；验证见 `tasks.md` 2.3 / 4.2。

### Requirement: 权威字段四处同步与三版本号条件口径

系统 SHALL 按「能自查先自查」收敛权威运行态字段口径：新增权威状态 MUST 同时进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照及四处同步；零新增时 MUST 保持三版本号 29 不变。业务规则 `R12.2` / `R12.4` / `S4`，ADR 0002 / 0005；结论 R4 / R5 / R6 与 K18 / K20 / K21 / K22，见 `design.md`「## 参考项目对照」。

#### Scenario: 零新增权威字段收敛口径、29 不 bump（R12.2 / R12.4 / 结论 R4 / R5 / K20 / K22）

- **WHEN** 自查收敛为纯函数派生 + 编译期静态表、零新增权威运行态字段
- **THEN** 系统 SHALL 保持 `SNAPSHOT_VERSION` / `SIM_VERSION`（`snapshot.rs:288-289`）/`PROTOCOL_VERSION`（`packet.rs:141`）仍 **29** 不 bump，四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）与 `compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式、`HEADER_LEN == 25` 与数值真值 25 全部零改动；golden hash 不重取 / 沿用 29 基线、不冒充逐字节不变也不冒充已换值；按 C23 先例「拍板选项 24→25 属自查前预估、按能自查先自查收敛，口径推进非翻案」如实登记并列入 `decision-memo.md` 待确认项；只借抽取计数作回放状态校验的动机旁证、不引数值路线（结论 K21 / K22）；验证见 `tasks.md` 3.1 / 6.1。

#### Scenario: 若新增权威字段则四处同步、29→30 全套与版本明确拒绝（R12.4 / ADR 0002 / ADR 0005 / 结论 R5 / R6 / K18 / K20 / K21）

- **WHEN** 实施期自查证明确需新增权威运行态字段（整数 / 布尔 / `BTreeMap` 稳定键序）
- **THEN** 系统 SHALL 同时把该字段写入 `compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()` 四处同步，三版本号 29→**30** 全套 bump、旧 v29 及更早按 `UnsupportedVersion` / `SimVersionMismatch` / `VersionMismatch` 明确拒绝且不提供迁移、版本拒绝先于 payload 解码（结论 R5 / K18），ADR 0005 canonical 线格式随动显式登记（字段编号只追加、`repeated` + 显式顺序、禁 unknown fields 透传、禁非规范 varint；`w3net.proto` 无新增 tag / 变体则一字不动），golden hash 按新实现两次实跑复核、跨 crate 版本断言同口径适配；MUST 按 `CODEBUDDY.md §8` 同步回查四件套并**重走规格门 + 人拍板**，不静默放行；验证见 `tasks.md` 3.2 / 3.3 / 5.3。

#### Scenario: 码表 / 计数 / 函数体零改动与单流哈希边界（R12.2 / R12.4 / 结论 R4 / R6 / K18 / K21）

- **WHEN** 两种条件口径任一成立并核 `compute_state_hash` 首个 mix 与 `rngState` 不进 hash/dump 的对照口径（结论 K21）
- **THEN** 系统 SHALL 保持 `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()` 码 0–20、`ABILITY_BEHAVIOR_BITS` 稳定位序、`SPELLAPI_PRIMITIVE_RULES` 244 条 / 188 code、`SpellApiAction` 37 变体、`DEEP_PREDICATE_RULES` 6 条、稳定 `EntityId` 序与 FNV-1a 显式字节编码、三函数体与签名（`spellapi_effects()` / `spellapi_rules_by_code()` / `conditional_effects()`）零改动；MUST NOT 借 `WaveImpact` 对象展开 / TS 就地回写作为本项目新增权威态形态（结论 K20）；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希；验证见 `tasks.md` 3.3 / 4.1。

### Requirement: 固定帧阶段唯一执行器与诚实边界

系统 SHALL 保持既有 `step()` 阶段顺序与单一执行器、单流拓扑不变，MUST 如实登记剩余已知限制与三态判定。业务规则 `R6` / `R12.2` / `R5.3` / `R1.2.2` / `R1.4` / `S3` / `S4`，ADR 0001 / 0002；结论 R4 / R7 与 K5 / K6 / K19 / K20 / K21，见 `design.md`「## 参考项目对照」。

#### Scenario: 帧阶段 / 单流拓扑 / 几何整数边界 / R1.4 特别校验（R1.2.2 / R1.4 / 结论 R4 / K20 / K21）

- **WHEN** 三乘子形状与逐 code 规则组接入固定帧阶段执行器
- **THEN** 系统 SHALL 保持 `step()` 既有阶段顺序、`Settlement` / `notify_creep_death` 单一死亡登记口径、`sim_match_frame.rs:487-495` 单流拓扑（8g 唯一主 LCG 后继、阶段 11 恰好一次消费、MUST NOT 新增 per-skill 独立流）零改动；MUST NOT 新增帧阶段 / 独立随机源 / 第二执行器 / 不可序列化闭包 / `f64` / `Math.hypot` / `Math.sqrt` / `libm` / `tick(dt)`；几何一律 Q47.16 整数（`i128` 中间量、乘后 `>>16`、整数平方 `d2<=r2`）、30 Hz 整数帧；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 出现在 `Move` 命令的 Scenario 中、框选含建筑时只为可移动单位生成 `Move`（`R1.4` 特别校验，`R1.2.2` 可移动性由定义层数据决定、不用名字/段位白名单）；验证见 `tasks.md` 4.1 / 5.4。

#### Scenario: 已知限制与三态不升级（R6 / R12.2 / 结论 R7 / K5 / K6 / K19）

- **WHEN** 收尾登记本批相对 C30 的增量与「已知限制收口」性质
- **THEN** 系统 SHALL 如实登记增量仅为三乘子形状 + 逐 code 规则组；C24 后 213 真 code 全部有明确承接与剩 0 个固有盲区结论不变、244 条 ≠ 213 code 不冒充逐项对齐、三态「部分落地」不升级；剩余已知限制（`healWave` 治疗波、`ACbc` 归并、B 类真值、`dot` / `stun` / `hitArt` / `healField` / `magicImmune` / `provoke` / 表现派生 / 编译期静态表不进 `compute_defs_hash`）MUST 如实登记、不冒充已消除；`healWave` 与 `spendWave` 两套预算机制分离、不重复登记为「新覆盖」（结论 K5 / K6）；`[待核]` 只留数值真值与真窗口人工验收 / CI 双平台两类并写清「谁、用什么、怎么消」；验证见 `tasks.md` 4.2 / 6.4。

### Requirement: 专项回归与形态①双证据

系统 SHALL 以 ≥8 项专项回归与 `CODEBUDDY.md §5` 形态①双证据证明三乘子形状在缺陷态失败、修复后通过，MUST 重跑 `cargo test -p w3-core --test determinism`。业务规则 `R6` / `R12.2` / `S3`，ADR 0002 / 0004；结论 R7 / R4 与 K19 / K22，见 `design.md`「## 参考项目对照」。

#### Scenario: 专项 ≥8 项与形态①第一证据（元断言防退化）（R6 / R12.2 / 结论 R4 / R7 / K19）

- **WHEN** 新增专项回归集合（Q47.16 整数乘与 `i128` 防溢出、两环整数平方判据、三乘子顺序与门控、静态表升序/唯一/全在 213 白名单、缺表/未登记 code/中性夹具逐字节回落 C30 链、双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致与 `first_difference()` 为 `None`、golden hash 两次实跑（若 bump）、三版本号与旧版本明确拒绝（若 bump）、`R1.4` 不动）
- **THEN** 系统 SHALL 在测试内构造反例并加元断言防退化，让「三乘子顺序错乱 / `halfRing` 退化为单环 / `pctOfMax` 误用 mana 池 / `spellTypeMult` 混入护甲数值 / `f64` 混入 / 槽位真值冻结 / 新权威字段漏进四处同步 / 三版本号只 bump 部分 / 第二执行器 / `EffectKind` 码新增 / 未登记 code 也承接」缺陷态必失败、新实现必通过；既有回归按 C27 / C28 先例只改期望、保留元断言与稳定序语义、不放宽校验口径；MUST NOT 以「全绿」冒充反向验证；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 形态①第二证据与 determinism 重跑（R12.2 / CODEBUDDY.md §5 / 结论 R7 / K22）

- **WHEN** 在 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`）刻意改坏被测代码做 A-B 验红并恢复
- **THEN** 系统 SHALL 保留缺陷态 / 修复态命令输出与源码 md5（恢复后与备份一致），并重跑 **`cargo test -p w3-core --test determinism`**（涉及确定性代码硬门禁）；双实例逐帧 `compute_state_hash()` / `capture_snapshot()` 一致与 `first_difference()` 为 `None` 的专项结果回填 `decision-memo.md`「## 验证记录」；VM 单平台结构门禁通过 MUST NOT 冒充 CI 双平台 `verify_all.py` 或双平台 golden hash 逐字节比对通过、不得写成「已验证跨平台」；验证见 `tasks.md` 5.3 / 5.4 / 6.1。

### Requirement: 规则与移植文档同步诚实边界

系统 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论并收尾同步，MUST 按 `openspec/config.yaml` 的 `rules.tasks` 登记移植文档契约、MUST NOT 预填执行结论与验证数字。业务规则 `R6` / `R12.2` / `R12.4` / §14 第 5 条 / `S1` / `S3` / `S4`，ADR 0001 / 0002 / 0004；结论 R7 与 K19，见 `design.md`「## 参考项目对照」。

#### Scenario: 规则文档同步结论与 C20–C30 零改动（R6 / R12.2 / §14 第 5 条 / 结论 R7）

- **WHEN** 玩法 change 收尾回答是否需要同步 `docs/references/WC3-MELEE-RULES.md`
- **THEN** 系统 SHALL 给「需同步」结论（成文期给结论、不预填执行数字），按 §14 第 5 条与 `CODEBUDDY.md §9` 更新 §15 变更记录（依据 §14 第 2 条注明日期 2026-12-31 与依据：用户拍板「承接 C26 剩余结算形状」）与附录「规则 → 实现覆盖对照」R6 技能独立行 / R12 行末列、`docs/decisions/0002-determinism.md` 复核记录、`docs/roadmap/1.0-gameplay-milestones.md` §8；结论写进 `decision-memo.md`「## 规则文档同步」，由 `verify_all.py::rule_doc_sync_check()` 把结构、`critic` 清单第 13 项复核语义；MUST NOT 改 `R-x.y` 条文 / S1–S6 与 N1–N6 范围 / 参考项目数量 / 状态标记口径；**C20–C30 十一个 active change 与归档件 MUST 零改动、主 `openspec/specs/ability-system/spec.md` 成文期零改动**（归档时才合并 ADDED delta）；验证见 `tasks.md` 6.2 / 6.5。

#### Scenario: 移植文档同步契约与 mermaid 规则（R12.2 / R12.4 / ADR 0001 / 结论 K19）

- **WHEN** 收尾按上游 token `openwar3` 登记并同步 `docs/porting/**`
- **THEN** 系统 SHALL 声明移植文档契约：文档类别（推导层对照 / details 篇）、front matter（`status` / `owner` / `token` / `updated`，四份索引 `updated: 2026-12-31`）、最近 `docs/porting/00-索引.md` 登记位置（C30 段之后追加 **C31 段**、`docs/porting/reports/00-索引.md` 第 **37** 条顺延 C30 第 36 条）、`python tools/scripts/check_porting_docs.py` 验证步骤；按 `CODEBUDDY.md §9` mermaid 规则（图按符号名定位、`路径:行号` 只作复核锚、图围栏 ≤80 行、逐锚说明表、不贴上游代码片段）由 `critic` 与 `check_porting_docs.py` 复核；tasks 全勾之后、归档之前 MUST 由 `port-doc-syncer` 完成同步并把「## 移植文档同步」结论写进 `decision-memo.md`；`docs/porting/**` 是 L3 推导层、非权威，不覆盖 `CODEBUDDY.md` / `WC3-MELEE-RULES.md` / ADR / `openspec/specs`；真窗口人工验收 / CI 双平台 / 双平台 golden hash 一律「待人工 / 待 VM」、不标通过；验证见 `tasks.md` 6.3 / 6.5。

### Requirement: 参考对照编号一致性

系统 SHALL 令四件套的参考对照结论编号全局一致、逐条可打开、主题一一对应，MUST NOT 把结论编号错位或把参考项目结论冒充本项目已验证事实。业务规则 `R6` / `R12.2` / `R12.4`，ADR 0001 / 0002 / 0004；结论 R1–R7 与 K1–K22，见 `design.md`「## 参考项目对照」。

#### Scenario: R1–R7 与 K1–K22 逐条落点与许可证边界（R6 / R12.2 / 结论 R1–R7 / K1–K22）

- **WHEN** 复核 `proposal.md` / 本 delta / `design.md` / `tasks.md` 的参考对照编号与主题对应关系
- **THEN** 系统 SHALL 保持 R1「外环倍率与五类形状分界」、R2「同名 `pctOfMax` 共用定点乘原语」、R3「B 类倍率真值缺口」、R4「既有确定性契约承接边界」、R5「T1/T6 四处同步 + bump + 版本拒绝动机」、R6「T2/T3/T4 交叉、T5 不命中」、R7「三问判定 / 参考缺口 / 许可证 / 两类 `[待核]`」逐条一致；K1「`WaveImpact` 22 字段」、K2「`landWave` 结算顺序」、K3「`halfRing` 消费点形状」、K4「falling wave field 侧」、K5「两套预算分离」、K6「治疗侧 `healWave` 独立」、K7「同名两机制」、K8「不重复登记 / 复用同源原语」、K9「复用既有已核锚」、K10「护甲类倍率非护甲数值」、K11「`buildingReduction` 逐锚」、K12「两种无值区分」、K13「四保底编译期字面量」、K14「常量核对脚本范围」、K15「B 类参考缺口」、K16「字面量不进本项目常量」、K17「分派缝与逐 code 组」、K18「既有承接逐锚自查」、K19「可承接增量边界」、K20「不借对象展开 / 就地回写」、K21「`stateHash` 首个 mix 与 `rngState` 边界」、K22「抽取计数只作动机旁证」逐条一致；项目 / 路径:行 / 借鉴 / 不借鉴含许可证理由 / 两层标记 / 锚见 `design.md` 同编号条目（矩阵 `UPSTREAM.md:98-106,110-111,114`，固定提交 `f66d2830` 见 `:15`）；`WarsmashModEngine`（AGPLv3）禁止复制代码、`openwar3`（MIT）不作 WC3 玩法 / 数值 / 规则事实源（业务规则唯一权威 `WC3-MELEE-RULES.md`）；参考缺口按 `UPSTREAM.md:114` 回人拍板、不臆造；验证见 `tasks.md` 6.5 与 `decision-memo.md`「## 待确认项」。
