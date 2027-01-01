## ADDED Requirements

### Requirement: 随机种族会话码 5 与冻结 seed + 席位纯整数确定性派生

系统 SHALL 在装配层为 `Race` 增 `Random` 形态并给会话码 `race_code=5`，旧 1–4 四族码与非法码 MUST 显式拒绝 / 保持、不静默降级；两个 AI 席位选 Random 时，实际种族 MUST 由 `MeleeOpening.seed` 冻结 seed + 席位号经纯整数确定性派生，各端同源、MUST 进 `defs_hash` / `content_hash` 内容身份与 Welcome / Ready 摘要核对，MUST NOT 按墙钟 / 本机状态 / 各端本地 RNG 决定、MUST NOT 新增第二套随机流、MUST NOT 冻结数值真值进编译期默认常量（`[待核]` 按 ADR 0004 运行时读本机合法导出表）。已解析种族 MUST 只在开局身份侧一次派生、下游只接具体族；派生结果属冻结开局输入，MUST NOT 新增权威运行态字段或进入由 `SNAPSHOT_VERSION` 定义的快照（当前 29，经子 change 2 bump 30）之外的每帧运行态哈希。AI 决策 MUST 仍在 `w3-core` 既有 `run_ai` 接缝内、不注入联机 `CommandBatch` / 回放字节。业务规则 `R12.7` / `R12.2` / `R12.4` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`openwar3/src/net/lobbySetup.ts:509-559`、`vera20k/src/net/lan_messages/setup.rs:171-199` 作只读对照。

#### Scenario: 冻结 seed + 席位派生两端同源

- **WHEN** 以同一 `MeleeOpening.seed` 与两席位号分别在同源两端执行派生并计算 `defs_hash` / `content_hash`
- **THEN** 两席派生出的具体族 MUST 逐字节一致、按席位稳定序可复现、落在既有四族集合内；注入值 MUST 改变内容身份且与 Welcome / Ready 摘要核对一致（`R12.4` / `R9.3`）

#### Scenario: 会话码 5 与旧码显式拒绝

- **WHEN** 以 `race_code=5` 与非法码分别经会话描述符往返
- **THEN** `race_code=5` MUST 映射 `Race::Random` 并触发派生、旧 1–4 码逐字节不变、非法码 MUST 显式失败、不静默降级为默认族（`R12.2`）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「各端本地 RNG / 墙钟决定」「派生未进 `defs_hash`」「新增第二套随机流」「Random 值作为逐帧联机命令发送」「数值冻结进编译期常量」缺陷态
- **THEN** 对应回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4` / `R12.7`），联机 `CommandBatch` 与回放字节 MUST 与既有基线逐字节一致
