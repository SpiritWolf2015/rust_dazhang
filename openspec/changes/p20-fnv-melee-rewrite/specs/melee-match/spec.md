# Spec Delta

## Purpose

本 delta 以 `## ADDED Requirements` 追加一条独立 Requirement，归档后与主 `openspec/specs/melee-match/spec.md` 既有「一局 Melee 对战可装配并打完」条**并列**、不修改既有条（预期形状，见 `design.md` Migration Plan 第 3 条）。

## ADDED Requirements

### Requirement: FNV 空间装配的一局 Melee 对战可装配并打完

系统 SHALL 允许以本机导出 SLK 表冻结的 FNV 定义装配一局 1v1 Melee：真实摆放派生开局 `Spawn`、`create_with_definitions` 注入、`combine_content_hash` 组合内容身份。可玩对局单路径 FNV：`melee` 合并 `melee_real`、走 `create_real_match`，无第二条 Melee 可玩入口；C11 A 组夹具与 B 组清零后的离屏诊断 example 非 Melee 对局入口、逐条登记。权威逻辑只经 `w3-core` 既有命令面，导出数据运行时本机读取、MUST NOT 入库（§0.1 S1 / R12.7 / R11.1 / R12.4、ADR 0001 / ADR 0002 §8）。

#### Scenario: FNV 对局装配并推进

- **WHEN** 用本机导出地图目录与 16 张 SLK 表装配 FNV 空间对局并推进 30 个整数逻辑帧
- **THEN** 真实摆放的 `Spawn` 命令全部提交、`FrozenDefinitions` 键全部由 `definition_id()` 生成、`content_hash` 等于静态地图身份与冻结定义内容哈希的组合；逐帧 `compute_state_hash()` 稳定、双实例 `first_difference()` 为 `None`（ADR 0002 §6 / R12.4）

#### Scenario: 缺表显式失败不回退

- **WHEN** FNV 装配时 16 张必需导出表缺任一、或地图高度场 / 摆放数量非法
- **THEN** 装配返回含相对路径的明确错误、MUST NOT 静默回退合成默认假装数据齐全（`CODEBUDDY.md §8` 显式失败不静默降级 / ADR 0001）

#### Scenario: Melee 对局入口单路径

- **WHEN** 启动 `melee` example（带 `<map-dir> <defs-dir>` 参数），并核对 `crates/w3-client/examples/` 下其余能开窗 / 出图的 example
- **THEN** 对局经 `create_real_match` 装配、`melee.rs` 与 `render_probe.rs` 无 `melee::synthetic_definitions()` / `melee::synthetic_world()` 消费、`melee_real.rs` 已删除；`playable.rs`（纯内存窗口冒烟、无 1v1 Melee 闭环）与 `render_probe.rs`（离屏 PNG 诊断、不开窗）按 C11 登记为「非 Melee 对局入口」，MUST NOT 把「能开窗」等同于「第二条 Melee 可玩入口」（D2 / C1a / C11）

#### Scenario: 内核基线与回归夹具不退化

- **WHEN** 本 change 改动 `w3-client` 可玩链路后跑 `cargo test --workspace` 与 `w3-core` 确定性验收
- **THEN** `w3-core` 零改动、`cargo test -p w3-core --test determinism` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `0xdefcd1bb1abd39b1` 不变，C11 A 组 `crates/w3-client/tests/**` 与 `src/**` 内联测试夹具回归全绿（`CODEBUDDY.md §5` / `ADR 0002 §8` / R12.4）
