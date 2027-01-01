## ADDED Requirements

### Requirement: EI 地图房间路径实跑一局 VM 验收与人工清单

系统 SHALL 在 Debian13 VM 以 EI（Echo Isles）地图走 `lan_launch` / `war3_lan` 房间路径实跑一局「房主裁判位 + 2 个令人发狂电脑 + 双随机种族」，并如实登记 VM 验收记录与日志证据（命令 / 退出码 / 输出要点）；实跑 MUST 沿用既有 EI 地图身份与既有导出读取、MUST NOT 改地图解析 / 导出 schema（T3 不命中）、MUST NOT 把 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产写进仓库（ADR 0001）。真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性 MUST 一律「待人工 / 待 VM」、AI 不代签（`CODEBUDDY.md §10`）；CPU / VM 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」，`WC3-MELEE-RULES.md` 附录覆盖判定升级属人工拍板、未升级如实登记。实跑 MUST NOT 新增权威运行态字段、MUST NOT 改 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`godot_warcraft3/docs/design/game/ROADMAP.md:10,12,74-93`、`UPSTREAM.md:63-84` 作只读对照。

#### Scenario: EI 房间路径实跑一局与日志证据

- **WHEN** 在 Debian13 VM 以 EI 地图启动裁判位 + 双 AI 房间并跑完一局（双 AI 对战、房主只观战）
- **THEN** VM 验收记录 MUST 登记命令 / 退出码 / 输出要点与逐帧哈希一致的日志证据，房间路径 MUST 沿用既有 EI 地图身份 / 既有导出读取；导出 JSON / PNG 等 MPQ 派生数据 MUST 留在玩家本机、不入库（`R12.7` / ADR 0001）

#### Scenario: 人工清单如实标注与不冒充验收

- **WHEN** 收尾核对真窗口 `8.x` 清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、`WC3-MELEE-RULES.md` 附录覆盖判定
- **THEN** 未由人工 / VM 给结论的一律 MUST 保持「待人工 / 待 VM」、不标通过；CPU / VM 判据 MUST NOT 冒充「规则已完整实现 / 已人工验收」，附录覆盖判定升级属人工拍板、未升级如实登记，AI 不代签（`CODEBUDDY.md §3 / §10`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「把 VM 日志当成人工验收已通过」「真窗口清单被 AI 代签」「导出数据入库」「实跑期间 AI 决策注入 `CommandBatch`」缺陷态
- **THEN** 对应门禁 / 回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），资产扫描与 `verify_all.py` 的 Python 部分通过
