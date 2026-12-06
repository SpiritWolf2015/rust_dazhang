# Spec Delta

## ADDED Requirements

### Requirement: 联机对局按真实导出 FNV 冻结定义两端同源装配

联机对局 SHALL 经 `w3_app::inject_map_with_definitions` / `load_export_definitions` 装配，把 `StaticWorld` / `FrozenDefinitions` 与 `injection.content_hash` 注入 `NetSessionDriver` 的冻结定义装配入口（`RtsMatch::create_with_definitions`）；两端 seed / world / defs / 开局命令夹具 MUST 同源，`defs_hash` / `content_hash` 进快照头部校验（R12.4 / R13.1 / ADR 0004 / ADR 0002 §6-8）。

#### Scenario: 同源装配与身份校验（R12.4 / ADR 0004）

- **WHEN** 两端以同一份导出地图与 16 张 SLK 表、相同 seed 装配联机对局
- **THEN** `sim.definitions().content_hash()` 与 `injection.content_hash` 两端相等、`capture_snapshot()` 的 `defs_hash` / `content_hash` 相等；训练 / 命令卡目标 `DefId` 落在当前对局 FNV 键集合内，MUST NOT 混用 `melee::defs::*` 合成整数段常量

#### Scenario: 内容身份不一致显式拒绝（ADR 0004）

- **WHEN** 一端使用不同导出表或不同 seed
- **THEN** 内容身份校验显式失败、不静默继续对局、不产生 desync 掩盖
