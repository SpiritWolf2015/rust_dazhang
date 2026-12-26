# Spec Delta

## ADDED Requirements

### Requirement: 目标格式语义词规范词表与无碰撞目标允许判据

系统 SHALL 用「lowercase + 别名归一 + 去重后按规范词稳定位索引折叠」取代 FNV-1a 词哈希生成 `targs_mask`，并 SHALL 令 `w3-content` 与 `w3-core` 共用同一规范词表同序的稳定位，使 KIND / ALLEGIANCE 目标允许判据无跨类别碰撞、词面全集可归一；系统 MUST 补齐成对词 / 排除词 / ALLOW-list / allegiance 判据并给出跨类别反例元断言。相关 ADR：0001 / 0002 / 0003 / 0004 / 0005；业务规则以 `WC3-MELEE-RULES.md` 的 `R6` / `R7.6` / `R5.3` / `R1.2` / `R12.2` / `R12.4` 与 `S1` / `S3` / `S4` 为需求源。零新增权威运行态字段 → 状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 24）字段集合不变、四处同步与三版本号 24 不变（ADR 0002）；数值真值 MUST 运行时读取、不冻结进编译期默认常量（ADR 0004）。

#### Scenario: 规范词表与别名归一（R6 / R5.3 / R7.6 / ADR 0004）

- **WHEN** `crates/w3-content/src/definitions.rs` 的 `targs_mask()` 处理本机合法导出 `targs1..4` 列词面（本机 27 个不同词面，含 `vuln` / `invu` / `aliv` / `debr` / `terr` / 大写词面与长 / 短别名）
- **THEN** `targs_mask()` SHALL 先 lowercase、经编译期 `TARGS_ALIASES` 归一到 `TARGS_CANON_WORDS` 规范词、去重后按该词表字母序稳定位索引折叠 `1 << index`（≤64 词、无碰撞、可反查），MUST NOT 再用 FNV-1a 词哈希折叠、MUST NOT 保留运行时明文词表；`parse_ability_behaviors` 的 `BEHAVIOR_BIT_POINT_TARGET`（`row.range != 0 || row.targs_mask != 0`）、`w3-app/src/inject.rs:232` 注入链与 `w3-app/tests/ability_catalog_injection.rs:224` 的 `assert_ne!(..., 0)` 口径不变；稳定词表 / 别名表属编译期静态表、按 C9 先例不进 `compute_defs_hash`（已知限制）；验证见 `tasks.md` 2.1 / 2.2 / 4.1。

#### Scenario: 判据补齐与跨类别碰撞消除（R1.2 / R5.3 / R7.6 / ADR 0002）

- **WHEN** `crates/w3-core/src/ability_targeting.rs` 的 `targs_word_bit()` 派生位、`admits` / `allows` 在两消费点（链入口 / beneficiaries）按 `targs_mask` 选取候选目标，掩码含 `self` / `allies` / `friend` / `nonancient` / `mech` 等真值
- **THEN** `TARGS_WORD_BITS` SHALL 与 content **同一规范词表同序**、`targs_word_bit()` SHALL 查表返回稳定位、MUST NOT 再按 FNV 折叠；`admits` SHALL 补齐成对词（`hero,nonhero` / `ancient,nonancient` / `nonsapper,sapper` 不限制）、排除词（`nonancient` / `nonsapper`）、`organic` 与 `mechanical` 互斥、`structure` 单独正判、`air|ground|structure` ALLOW-list；`allows` SHALL 补齐 `friend=friend|player|allies`、无 allegiance 词放行、caster 特判（`self` 或 `friend` / `player` 才命中 caster）、`notself` 排除 caster、`player` 单独仅己方、敌对需 `enemy`、`neutral` 与 `neutralPassive` 最近判据 [取舍]；`self` 位 MUST NOT 触发 `Air`、`allies` 位 MUST NOT 触发 `Structure`，5 组跨类别碰撞 MUST 全部消除；`mask == 0` 恒放行、中性夹具逐字节回落 C13 链、两消费点同源单一 helper 不变；建筑 / 树木 / 金矿 / 资源点等不可移动实体 MUST NOT 因本判据获得 `Move` 命令资格，框选含建筑时 MUST 只为可移动单位生成 `Move`（R1.4 特别校验）；验证见 `tasks.md` 3.1 / 3.2 / 4.2。

#### Scenario: 跨类别反例元断言与词面全集回归（R6 / R12.2 / R12.4 / §5 形态①）

- **WHEN** 专项回归逐一注入 5 组历史碰撞位（bit55 `air`/`self`、bit63 `allies`/`stru`、bit44 `mech`/`nonhero`/`notself`、bit13 `friend`/`neut`、bit0 `nonancient`/`player`）并核规范词表与别名归一、词面全集覆盖、`defs_hash` 内容身份
- **THEN** 每组 MUST 有「注入 A 类位不触发 B 类判据」的测试内反例元断言（让旧 FNV 实现必失败、新实现必通过）；规范词表 SHALL 与 `w3-content` 逐词稳定位一致，别名归一 SHALL 覆盖大小写 / 长别名 / 短别名，词面全集 SHALL 覆盖 `vuln` / `invu` / `aliv` / `debr` / `terr` / `ward` / `tree` / `dead` 等；`defs_hash` SHALL 随 `targs_mask` 规范值变化而变（ADR 0004 内容身份），双实例逐帧 `compute_state_hash()` 与 `capture_snapshot()`（由 `SNAPSHOT_VERSION` 定义，当前 24）一致、`first_difference()` 为 `None`；形态① MUST 同时含「测试内反例元断言」与「刻意改坏被测代码 A-B 验红」双证据（`CODEBUDDY.md §5`）；验证见 `tasks.md` 4.1 / 4.2 / 5.2。

#### Scenario: 内容身份与确定性契约（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** `compute_defs_hash`（`crates/w3-core/src/gameplay.rs:553-571`）编码等级定义，并以同源冻结定义与命令帧流构造两台对局推进目标允许 / 区域施法帧
- **THEN** `write_u64(level.targs_mask)` 布局 MUST 不变，但注入值由规范词表稳定位派生变化 → `defs_hash` / `content_hash` / golden hash SHALL 按新实现两次实跑**如实重取**，MUST NOT 沿用 C13 的 `0xaf2ac97d2437a5dc`、MUST NOT 声称逐字节不变（C2 先例）；三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 24、不 bump，`compute_state_hash` / 快照 / `first_difference()` / 恢复四处同步不变，ADR 0005 canonical 线格式与快照形状不变；稳定词表 / 别名表属编译期静态表、按 C9 先例不进 `compute_defs_hash` 并登记为已知限制；涉及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`（`tests/determinism.rs` 全绿）；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 中性夹具与不冒充人工验收（§14 第 5 条）

- **WHEN** 缺表 / 无 MetaData 槽位 / 合成 fixture 推进，并核对规范词表覆盖与真窗口清单
- **THEN** 效果链与运行态 MUST 逐字节回落 C13 链；如实登记「稳定词表 / 别名表按 C9 先例不进 `compute_defs_hash`」「`neutral` / `neutralPassive` 最近判据」「`world.ts:23116` 上游自建 Set 绕过别名属其自身不一致、本项目禁第二套口径」为已知限制 / [取舍]，不冒充 213 个 code 已与上游逐项语义对齐或「规则已完整实现 / 已人工验收」；实现状态仍按附录三态判定为「部分落地」、不升级；真窗口 8.x 人工清单 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、不标通过；编译 / 测试 / 格式化 / 全量门禁一律 Debian13 VM，本机只做文件编辑与 `tar` 同步；验证见 `tasks.md` 6.1 / 6.3。
