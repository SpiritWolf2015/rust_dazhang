# Proposal

## Why

方案 B「整包替换 FNV」第一批（`9fb090c`）已把本机真实导出地图与 16 张 SLK 表装配成 `RtsMatch`（1998 个 FNV 空间冻结定义、97 个真实摆放、`combine_content_hash` 内容身份），但 `melee` 可玩客户端的 AI 对手命令源（`MeleeDriver` / `AiScript`）、命令卡 12 格（`CommandCard` / `CommandCatalog`）与 HUD 只读派生仍按**合成整数段** `DefId`（`crates/w3-client/src/melee/defs.rs:154` `SOLDIER=1`、`:192` `HUMAN_PEASANT=101` 等）查表，与真实对局的 FNV 空间（`crates/w3-app/src/inject.rs:84` `definition_id()`）不同源，导致真实对局虽能装配开窗却打不完一局。依据 `docs/references/WC3-MELEE-RULES.md` §0.1 `S1`（局域网联机对战含真人 VS AI）、`R12.7`（AI 玩家全部功能属 1.0）、`R13.1`（命令卡 / 快捷键体系）、`R1.4`（框选 / 命令过滤）、`R10.5`（表现层只读派生），本 change 按 `MeleeDriver → AiScript → 命令卡 → HUD` 顺序分批把这些查表统一到 FNV 空间，使 1.0 验收线「能打完一局 1v1 Melee」在真实导出数据驱动的对局上成立。范围 N1–N6 不纳入。

2026-12-04 规格门阶段用户裁定「**彻底整包替换**」：可玩对局只保留单条 FNV 路径，不再存在「合成整数段可玩闭环」默认入口；`synthetic_definitions()` / `defs.rs` 合成整数段常量仅降级为 `decision-memo.md` C11 的 A 组回归/诊断夹具，Melee 对局可玩链路（B 组）MUST 清零。此裁定否决成文期 D2「两路径并存、合成路径作为默认入口」，四件套据此同步修订。

## What Changes

- **BREAKING（装配层）**：可玩对局单路径统一为 FNV 空间——`melee` example 合并 `melee_real`、统一走 `create_real_match`（本机导出地图 + 16 张 SLK 表），不再有「合成整数段可玩闭环」默认入口；对局 `DefId` 空间由装配层注入的 `FrozenDefinitions` 唯一选定，可玩链路 MUST NOT 混用 `melee::defs` 合成整数段常量。
- 分批把 `MeleeDriver`（AI 对手检测 / 胜负提交）、`AiScript`（训练 / 施法 / 研发目标 `DefId`）、`CommandCard` + `CommandCatalog`（12 格派生）、`HudModel`（选中面板 / 命令卡 / 生产队列 / `entity_defs`）以及 `input` / `app` / `runtime_models` / `real_map` 等表现层模块的查表改为由**当前对局冻结定义**（`FrozenDefinitions`）按分类登记 + 稳定序取键驱动；按 `decision-memo.md` C11 把 `crates/w3-client/src/**` 与 `crates/w3-client/examples/**` 的消费者分 **A 组**（回归/诊断夹具白名单，逐条登记豁免、保留）与 **B 组**（Melee 对局可玩链路，合成整数段常量 MUST 清零），B 组残留 MUST NOT 登记为已知限制放行，A 组白名单不算第二条可玩路径。
- 每批自带 CPU 回归（含 `CODEBUDDY.md §5` 形态①反向验证 / 改坏验红）、`cargo fmt --all -- --check`、`python tools/verify_all.py`、determinism 与 golden hash 复核、本地中文提交；`w3-core` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。
- `synthetic_definitions()` / `defs.rs` 合成整数段常量**仅保留为 C11 A 组回归/诊断夹具**（既有 `tests/**` 98 行引用，删除或收窄 `src/melee/mod.rs` 的 `pub mod defs` / `pub use` 会破坏 `CODEBUDDY.md §5` / `ADR 0002 §8` 验收基线）；**B 组 MUST 清零**：`src/**` 非 `#[cfg(test)]` 生产代码、`examples/melee.rs` / `render_probe.rs` / `melee_real.rs`。CI 无本机导出资产时靠 A 组内联 fixture 跑回归、不依赖 `local_data/`；`examples/playable.rs` 是纯内存窗口冒烟夹具（非 Melee 对局入口），按 A 组登记豁免。`w3-core` 内核确定性基线（determinism 31 passed / golden hash）与客户端定义空间无关、保持不变。
- 真窗口人工观察 / 打完一局验收归人工，不标通过（ADR 0001 / 0002）。

## Capabilities

### New Capabilities

- `fnv-melee-assembly`: 定义 FNV 空间可玩 Melee 对局的装配契约——对局 `DefId` 空间由装配层注入的 `FrozenDefinitions` 唯一选定、真实导出冻结定义与 AI / 命令卡 / HUD 查表同源、B 组可玩链路单路径 FNV 且不混用合成整数段常量、A 组夹具白名单逐条登记且回归多定义集合自洽、`content_hash` 与快照身份随定义集合变化且回放一致。

### Modified Capabilities

- `melee-match`: 现有「一局 Melee 对战可装配并打完」与「确定性 AI 对手」Requirement 只描述合成整数段闭环；本 change 以 **ADDED Requirements 追加**「FNV 空间装配的对局同样可打完」的可观察行为与 Scenario，归档后与主 spec 既有条并列、不修改既有条（见 `design.md` Migration Plan 第 3 条）。
- `rts-command-hud`: 现有「命令卡与选择面板 / 生产队列可见」Requirement 只覆盖合成定义派生；本 change 以 ADDED Requirements 追加「命令卡 / HUD 派生 MUST 使用与对局一致的 `FrozenDefinitions`」的可观察行为。
- `command-hotkeys`: 现有「命令卡 12 格由定义层数据派生并随选中类型切换」Requirement 以 ADDED Requirements 追加 FNV 空间派生口径与 R1.4 可移动性过滤在该路径下同样生效。
- `ai-player-lockstep`: 现有 AI 席位 / 命令源 Requirement 以 ADDED Requirements 追加「FNV 空间装配下 AI 外部命令目标 `DefId` 仍确定性且落在对局定义集合」。

## Impact

- 代码（**B 组清零**）：`crates/w3-client/src/melee/{driver,ai,command_card,setup,real_match}.rs`（派生注入与查表改写）、`crates/w3-client/src/{hud,input,app,runtime_models,real_map}.rs`（表现层只读派生与模型绑定改由注入定义驱动）、`crates/w3-client/examples/melee.rs`（合并 `melee_real`、走 `create_real_match`）、`crates/w3-client/examples/render_probe.rs`（离屏诊断不再消费 `melee::synthetic_definitions()`）；`crates/w3-client/examples/melee_real.rs` 删除。
- 代码（**A 组保留白名单**，见 `decision-memo.md` C11）：`crates/w3-client/tests/**`、`crates/w3-client/src/**` 的 `#[cfg(test)]` 内联测试 / `*_tests.rs`、`crates/w3-client/src/melee/mod.rs` 的 `pub mod defs` + `pub use ...synthetic_definitions/synthetic_world`（**不收窄可见性**）、`crates/w3-client/examples/playable.rs`（纯内存窗口冒烟夹具）。`crates/w3-client/src/melee/defs.rs` 保留为 A 组夹具数据源。`w3-core` / `w3-net` / `w3-relay` / `w3-render` / `w3-content` 零改动。
- 依赖：零新增 crate，零新增运行时依赖；本机导出数据仍留 `local_data/`（git 排除），运行时由路径参数 / `config.toml` 提供。
- 确定性：AI 外部命令仍按 `ExecuteFrame → PlayerId → Sequence → Arrival` 冻结入队；`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 保持 17；`cargo test -p w3-core --test determinism` 31 passed、golden hash `0xdefcd1bb1abd39b1` 与 A 组夹具回归为 `CODEBUDDY.md §5` / `ADR 0002 §8` 验收基线，不因客户端定义空间切换而改变（ADR 0005）。
- 合规：ADR 0001 零资产边界不放宽；只读参考项目不复制代码（T1 `vera20k` / T4 `WarsmashModEngine` AGPLv3 仅语义 / T5 `godot_warcraft3` / T7 `ConcordRTS` GPL-3.0-only 仅方法论，详见 `design.md`「## 参考项目对照」）；ADR 0003 1.0 范围 S1–S6 不变。
- 路线图阶段：P20（1.0 迭代，`melee-playable-loop` 后续承接「打完一局」验收线）；ADR 0001 / 0002 / 0003 / 0004 / 0005。
