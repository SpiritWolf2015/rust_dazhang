## ADDED Requirements

### Requirement: 裁判双 AI 逐帧确定性与随机种族四族回归验收

系统 SHALL 以同源两端构造「房主裁判位 + 双 AI + 随机种族」对局，逐帧验证 `compute_state_hash()` / `capture_snapshot()` / `AiState::first_difference()` / golden hash 一致，并覆盖随机种族派生的四族形态回归；回归 MUST 证明 AI 决策落在 `w3-core` 既有 `run_ai` 各端重算接缝内、联机 `CommandBatch` / 回放字节不含 AI 决策或脚本字节、无第二套 AI 决策源 / 随机流、裁判客户端只经既有帧流只读消费。新增 / 修改的权威状态、帧序、命令排序、哈希编码或快照回归 MUST 按 `CODEBUDDY.md §5` 证明缺陷态失败、修复态通过（形态①反例元断言或 A-B 改坏验红），经过同一生产接缝、不另建测试模拟代替验红；权威状态字段 MUST 仍在 FNV-1a 状态哈希、由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）、恢复与 `first_difference()` 四处同步内。本 change MUST NOT 新增权威运行态字段、MUST NOT 再 bump 三版本号。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5` / `R9.3`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`vera20k/src/net/live_commands/sequenced.rs:515-533`、`openwar3/docs/melee-ai.md:514-526` 作只读对照。

#### Scenario: 双 AI 逐帧哈希 / 快照 / 首差异一致

- **WHEN** 同源两端以同一冻结开局批（两条 `SetAi`）与已解析种族推进若干逻辑帧，中途在帧 N 捕获 v30 快照、恢复后继续到帧 M
- **THEN** 逐帧 `compute_state_hash()` 与 `capture_snapshot()` MUST 逐字节相等、`first_difference()` 为 `None`、golden hash 与重取基线一致；快照恢复从 N+1 继续无重复决策、无重复执行（`R12.4` / `R12.7`）

#### Scenario: 随机种族四族回归与内容身份

- **WHEN** 以不同冻结 seed / 席位号派生出的四族形态分别构造同源对局并计算 `defs_hash` / `content_hash`
- **THEN** 四族形态 MUST 各自两端同源、按席位稳定序可复现、注入值只改变内容身份、未注入态中性回落逐字节不变；`bypassFog` 只作基于权威迷雾分槽的只读知识门、不反写（`R10.5` / `R9.3` / ADR 0004）

#### Scenario: 形态①反例元断言（改坏验红）

- **WHEN** 刻意构造「多目标漏进哈希 / 快照 / 恢复 / 诊断之一」「AI 决策注入 `CommandBatch` / 回放字节」「第二套 AI 决策源或随机流」「派生未进 `defs_hash`」「观战端反写权威状态」缺陷态
- **THEN** 对应生产路径回归 MUST 在缺陷态验红、修复态通过（`CODEBUDDY.md §5` 形态① / `R12.4`），证据可重现；`cargo test -p w3-core --test determinism -- --nocapture` 全绿且 30 Hz / Q47.16 / 稳定排序 / FNV-1a 不变
