# 帧 0 批范围、版本 19 与启动期限增量

## MODIFIED Requirements

### Requirement: Melee 开局只封存一次完整帧 0（R12.1 / R12.2 / R12.4 / R12.7）

Relay SHALL 分离登记和封帧；所有预期真人在有效 Welcome 后以 Ready 确认同一冻结开局摘要（定义、内容、种子、模式、席位表、规范帧 0 批）。帧 0 批 SHALL 只含开局实体与可玩预放，席位映射与既有中立归属保留；静态摆放 MUST NOT 由该批全量 `Spawn` 上行，改由各端从同一冻结定义 / 内容身份 / seed 本地确定性派生。编码后批 MUST 装入同一个 `W3N1` 包并满足 `MAX_OPENING_PAYLOAD=1175` 与实际 UDP 字节预算；超限明确失败、MUST NOT 追加分片或多包重组协议。仅授席 1 的原端点经输入入口提交完整匹配的帧 0，Relay 唯一封存、先写 `CommandLog` 再广播，成功提交游标不退化；超时或失配以英文显式失败，不用普通空补。版本 19 两端同步、旧版双向可诊断拒绝（R12.1 / R12.2 / R12.4 / R12.7 / ADR 0002 / ADR 0005）。

#### Scenario: 确认与开局乱序重传（R12.2 / R12.4）

- **WHEN** 席位 1 的收缩后开局批先于末位 Ready 到达，初次 Hello/Welcome/Ready 或帧 0 丢失后重传，或客户端先收到 Frame 后收到有效 Welcome
- **THEN** 同一 Ready 与批幂等；封存前无模拟帧，满足所有条件后日志中只有一次完整帧 0；接收端未绑定时不应用也不跳过，之后以连续序列只应用一次帧 0，派生身份与各端一致

#### Scenario: 缺失、冲突或不匹配开局不推进（R12.2 / R12.4 / R12.7）

- **WHEN** 未收齐 Ready、开局批缺失 / 超限 / 混入静态摆放 `Spawn`、来源未授席 1、摘要 / 角色 / 批不符、派生身份不一致或重传内容冲突
- **THEN** 无不合法开局写入，无帧 0 空补；合法候选不被冲突覆盖，确认冲突或启动期限到期以英文明确失败，不启动普通帧流

#### Scenario: 派生身份与单包预算不退化（R12.1 / R12.2 / R12.4 / R12.7）

- **WHEN** 用真实导出的摆放数据装配帧 0 批并编码，另以只改 `defs_hash` / `content_hash` / seed 之一构造反例
- **THEN** 帧 0 批只含开局实体与可玩预放、`payload <= MAX_OPENING_PAYLOAD=1175` 且不追加分片协议；两端从同一冻结身份派生出相同静态摆放，Ready 摘要一致，反例在帧 0 前可诊断失败、不进入模拟

### Requirement: Own frame envelope with protobuf payload

网络层 SHALL 保留 `W3N1` 固定 25 字节显式小端帧头、现有 `payload_len` / FNV-1a 覆盖语义与 canonical protobuf 编码约束；`PROTOCOL_VERSION` SHALL 为 19。旧版（18 及更早）与新版 MUST 双向可诊断地拒绝、不交付给权威命令流；`SNAPSHOT_VERSION` / `SIM_VERSION` 19 与 `REPLAY_VERSION` 3 由客户端和 Relay 同步发布，旧包 / 旧快照 / 旧录像显式拒绝、不迁移（R12.1 / R12.2 / R12.4 / ADR 0002 / ADR 0005）。

#### Scenario: 帧头字节布局不变

- **WHEN** 编码命令包或 Melee 启动控制包（R12.2）
- **THEN** 帧头各字段位置与字节序不变，仍为 25 字节，校验覆盖范围不变，载荷不包含状态 / 资产，且不出现帧 0 分片重组控制消息

#### Scenario: 版本不匹配

- **WHEN** 18 版客户端连 19 版 Relay，或 19 版客户端连 18 版 Relay；另以 18 版输入包、v18 快照或 v2 录像触达 19 版端点（R12.1 / R12.2 / R12.4）
- **THEN** 连接双方按各自角色可识别版本不符（版本诊断或既有 Reject），不解码不兼容的游戏负载、不误载旧快照或旧录像，不发生注册、帧 0 应用或静默超时降级

#### Scenario: 版本 19 联动与旧版拒绝（R12.1 / R12.4）

- **WHEN** 应用版本变更后核对 `PROTOCOL_VERSION`、`SNAPSHOT_VERSION`、`SIM_VERSION` 与 `REPLAY_VERSION`，并用旧版文件做恢复 / 回放反例（R12.4）
- **THEN** 前三者同为 19、回放为 3，旧版逐类以英文明确拒绝；不因版本号不一致把派生身份不同的状态静默当成同源

### Requirement: Network timing MUST NOT drive the fixed timestep

网络到达、重传、乱序、恢复、启动期限 MUST NOT 驱动客户端 30 Hz 累加器、改变每帧 `step()` 次数或命令排序。启动期限 `DEFAULT_STARTUP_DEADLINE_TICKS` SHALL 可经 CLI 配置、墙钟只给失败上界；客户端 MUST 在资产装配前先上行 Melee Hello，使装配耗时不占用启动期限。启动只等明确开局条件、到期以英文结构化原因失败，不按墙钟补帧、不空补。逐帧校验与差异诊断 SHALL 保留，`W3N1` 布局与 canonical 约束不变（R12.2 / R12.4 / R12.5 / ADR 0002 / ADR 0005）。

#### Scenario: 网络抖动

- **WHEN** 某帧的合法输入在截止前延迟到达或被重传补齐（R12.2 / R12.4）
- **THEN** 只在原定帧执行；客户端累加器帧预算不由包到达改变，逐帧模拟哈希一致

#### Scenario: 断线恢复不重放

- **WHEN** 短暂断线后重新接入（R12.4 / R12.5）
- **THEN** 仅应用未成功提交的连续帧，不随恢复包额外步进或重复历史事件，成功提交游标只按 `apply_frame` 成功推进

#### Scenario: 线格式不变

- **WHEN** 监察混合命令批和其启动控制包（R12.2）
- **THEN** 固定帧头、canonical 编码和校验覆盖语义不变，协议 / 快照 / 模拟 / 回放版本按各自常量与权威字段变更显式升级

#### Scenario: Hello 先于装配且期限可配置（R12.1 / R12.2 / R12.4）

- **WHEN** 客户端以可配置 `DEFAULT_STARTUP_DEADLINE_TICKS` 启动，资产装配耗时超过默认值，并在 Hello 前先完成完整装配作为缺陷态反例（R12.2 / R12.4）
- **THEN** 正式态 Hello 先于装配上行、Relay 在装配期间不累计启动期限至失败，期限到期仍以 `startup deadline reached` 英文结构化失败；缺陷态在启动期限到达时无法完成握手且验红，两种次序都不驱动模拟补帧或改变命令排序
