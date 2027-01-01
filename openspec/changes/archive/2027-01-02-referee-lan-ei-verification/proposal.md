# Proposal

## Why

总纲 `tasks.md` §2.9 与 `decision-memo.md` C7 要求 EI 地图房间路径实跑一局的日志证据，作为总 change 归档条件之一；本机 Echo Isles 导出数据（129×97 顶点 / 97 单位 / 2491 装饰物）已按 `UPSTREAM.md:63-84` 留在本机、不入库。业务规则 `R12.7` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0001 / 0002 / 0004 / 0005；`UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7（T3 只在真改地图解析 / 导出 schema 时条件命中，本 change 沿用既有身份故不命中）与「参考优先级」；固定提交 `18b7a70` / `f66d2830`。阶段由既有 M6 之后的联机房间收口承接（P0–P5 已归档）。

## What Changes

- 在 Debian13 VM 以 EI 地图走 `lan_launch` / `war3_lan` 房间路径实跑一局裁判位 + 双令人发狂 AI + 双随机种族，登记 VM 验收记录与日志证据（命令 / 退出码 / 输出要点）。
- 沿用既有 EI 地图身份与既有导出读取、不改地图解析 / 导出 schema；导出 JSON / PNG 等 MPQ 派生数据留在玩家本机、不入库（ADR 0001）。
- 人工清单如实标注：真窗口 `8.x`、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签；附录覆盖判定升级属人工拍板。
- 重跑 `cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 与资产扫描；不新增权威运行态字段、不改哈希 / 快照集合。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：新增「EI 地图房间路径实跑一局 VM 验收与人工清单」requirement；不改既有 requirement 语义。

## Impact

- 只改 `openspec/changes/referee-lan-ei-verification/` 四件套 / `decision-memo.md` 的验收记录与总纲进度登记；不改 Rust 源码、不改地图解析 / 导出 schema、不改主 specs 正文（归档时合并）。
- 文档：三类同步结论按口径登记在 `decision-memo.md`；本批只成文，不触及 `crates/**` / `docs/**`，不改主 specs 正文（由子 change 归档时合并）。
- 门禁：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 在 Debian13 VM 执行并回传结论。
- 确定性契约与资产合规：实跑是验收与证据登记，不触碰 ADR 0002 契约：不新增权威运行态字段、不进 FNV-1a 状态哈希 / 由 `SNAPSHOT_VERSION` 定义的快照（当前 29，本批由子 change 2 bump 30）；资产合规遵守 ADR 0001 零资产边界、导出数据留本机；遵守 ADR 0001 零资产边界，不含 MPQ 派生数据 / 真实导出 JSON / 任何游戏资产。
