# Design

## Context

见 `proposal.md` Why：方案 B 第一批（`9fb090c`）已落地 `w3-client::melee::create_real_match`（`crates/w3-client/src/melee/real_match.rs:39`），本机真实导出地图 + 16 张 SLK 表装配出 FNV 空间 `RtsMatch`（本机实测 `definitions=1998 spawns=97 content_hash=0x2b8bbd68b579c065`），但 `MeleeDriver`（`crates/w3-client/src/melee/driver.rs:35`）、`AiScript`（`crates/w3-client/src/melee/ai.rs:78`）、`CommandCard`（`crates/w3-client/src/melee/command_card.rs:156`）、`HudModel`（`crates/w3-client/src/hud.rs:821`）仍按合成整数段 `DefId`（`crates/w3-client/src/melee/defs.rs:154` `SOLDIER=1`）查表。

两套空间：`w3-app::definition_id()`（`crates/w3-app/src/inject.rs:84`）= FNV-1a 32 over 导出表 4 字符主键；合成段为编译期整数常量 1 / 101 / 8101 等。项目已预留 `with_item_def_aliases`（`crates/w3-core/src/gameplay.rs:779`）桥接，但只覆盖道具类别且本机 `Misc/DefIdAliases.yaml` 是 `rows: 0` 空占位——方案 B 已由用户 2026-12-03 拍板「整包替换 FNV」，不采用别名桥接（方案 A）与双轨只读派生（方案 C）；2026-12-04 规格门阶段用户进一步裁定「**彻底整包替换**」，否决成文期 D2「两路径并存、合成路径作为默认入口」。

约束：`w3-core` 零改动；`SNAPSHOT_VERSION` / `SIM_VERSION`（`crates/w3-core/src/snapshot.rs:138-139`）与 `PROTOCOL_VERSION`（`crates/w3-net/src/packet.rs:85`）保持 17；golden hash `0xdefcd1bb1abd39b1` 不变；零新增依赖；导出数据留 `local_data/`（git 排除）运行时读取（ADR 0001 / ADR 0002 / ADR 0004）。**可玩对局单路径 FNV**；`synthetic_definitions()` / `defs.rs` 合成整数段常量仅保留为 `decision-memo.md` C11 的 **A 组**回归/诊断夹具（既有 `tests/**` 98 行引用，删除或收窄 `mod.rs` re-export 会破坏 `CODEBUDDY.md §5` / `ADR 0002 §8` 验收基线），**B 组**（`src/**` 非 `#[cfg(test)]` 生产代码 + `examples/melee.rs` / `render_probe.rs` / `melee_real.rs`）MUST 清零；Melee 对局可玩链路 MUST NOT 引用合成整数段常量。

## Goals / Non-Goals

**Goals:**
- 按 `MeleeDriver → AiScript → 命令卡 → HUD` 四批把查表统一到「当前对局 `FrozenDefinitions`」；每批 CPU 回归 + 门禁 + 本地中文提交。
- FNV 空间对局具备确定性 AI 对手、命令卡 12 格、HUD 只读派生与胜负结算，可打完一局。
- B 组（Melee 对局可玩链路）单路径 FNV、`melee::defs::*` 合成整数段常量清零；A 组夹具逐条登记豁免、`w3-core` 内核基线不变。
- 可玩窗口入口单路径：`melee` 合并 `melee_real`、统一走 `create_real_match`，不再存在合成整数段 Melee 对局闭环入口。

**Non-Goals:**
- 不改 `w3-core` / `w3-net` / `w3-relay` / `w3-render` / `w3-content`；不新增权威状态 / 命令变体 / proto tag；不升三版本号。
- 不实现 `Misc/DefIdAliases.yaml` 别名桥接整包映射（方案 A 已被否）；不把导出真值 / 四字符 rawcode 写进仓库。
- **不删除 `synthetic_definitions()` / `defs.rs` 作为 A 组回归夹具、不收窄 `src/melee/mod.rs` 的 `pub mod defs` / `pub use`**（删除或收窄会破坏既有 `tests/**` 98 行 import 与 `CODEBUDDY.md §5` / `ADR 0002 §8` 基线）；不把 A 组夹具常量引用当作「可玩链路残留」。A 组四类白名单见 `decision-memo.md` C11。
- 不删除 `examples/playable.rs`（P6 窗口冒烟夹具）与 `examples/render_probe.rs`（离屏自证探针）以追求字面「examples 全量无合成字样」；二者非 Melee 对局入口，按 C11 分 A 组豁免 / B 组清零处置。
- 不做真窗口人工验收、不冒充「打完一局」已人工通过；不声称跨平台确定性已达成。
- 不重做联机 lockstep AI 接合（§0.3 T5 / R12.7 已由后续 AI / 联机 change 承接）；本 change 的 `AiScript` 只指本地开发夹具的外部确定性命令源。

## Decisions

### D1 空间选择用「装配层显式注入」而非全局常量或别名桥接（关联 ADR 0002）

每局装配时把 `FrozenDefinitions` 作为唯一查表源传给 `MeleeDriver` / `AiScript` / `CommandCard` / `HudModel` 派生，AI / 命令卡 / HUD 目标 `DefId` 一律从该定义集合按分类登记 + 稳定序取键，C11 B 组 MUST NOT 引用 `defs.rs` 的合成段常量、`MUST NOT` 回退「查不到定义就用默认合成常量」；A 组白名单不算可玩链路（见 C11）。对跨平台确定性影响：定义集合是 `BTreeMap`（`FrozenDefinitions::units()` 等）天然稳定序，取键结果与平台无关；命令按 `ExecuteFrame → PlayerId → Sequence → Arrival` 冻结入队不变（ADR 0002 §2 §6）。备选：① 全局切换 `DefId` 段常量（否决：两路径无法并存、改合成基线）；② `with_item_def_aliases` 别名桥接扩展到全类别（否决：用户已拍板方案 B、且本机别名表为空、需人工逐项核对）；③ 运行时按 rawcode 字符串查表（否决：把四字符 ID 带进表现层，ADR 0001 / ADR 0004 风险）。依据 `R13.1` `[已核]` / `R1.4` `[已核]+[取舍]` / `R12.7` `[取舍]`。

### D2 可玩对局单路径 FNV，A 组夹具保留 + B 组清零（关联 ADR 0002）

`melee` example 合并 `melee_real`、统一走 `create_real_match`（`map_dir` / `defs_dir` 运行时参数）；`melee_real` example 删除。`src/**` 与 `examples/**` 的 **Melee 对局链路**只存在一条 FNV 装配路径，`MUST NOT` 再提供「合成整数段可玩闭环」入口。消费者按 `decision-memo.md` C11 分两组：

- **A 组保留白名单**（非 Melee 对局入口、不构成第二条可玩路径）：`crates/w3-client/tests/**` 集成测试、`src/**` 的 `#[cfg(test)]` 内联测试 / `*_tests.rs`、`src/melee/mod.rs` 的 `pub mod defs` + `pub use ...synthetic_definitions/synthetic_world`（供集成测试导入，**不收窄可见性**）、`examples/playable.rs` 纯内存合成窗口冒烟夹具（无 1v1 Melee 闭环）。
- **B 组纳入清零**：`examples/melee.rs`、`examples/melee_real.rs`（删除）、`examples/render_probe.rs`（离屏诊断不再消费 `melee::synthetic_definitions()`）、`src/**` 非 `#[cfg(test)]` 生产代码（`super::defs::` / `crate::melee::defs::` / `SOLDIER` 等常量）。

CI 无本机导出资产时靠 A 组内联 fixture 跑回归、不依赖 `local_data/`，保留 A 组不构成第二条可玩路径。回归口径从「合成 + FNV 双路径」改为「单路径 FNV 装配 + 多注入定义集合」：A 组合成夹具与新增 FNV 内联 fixture（`crates/w3-client/src/melee/real_match_tests.rs` 的 6 个样本）共同验证「派生函数对任意注入定义集合成立」。`w3-core` 内核确定性基线（determinism 31 passed / golden hash `0xdefcd1bb1abd39b1`）与客户端定义空间无关、保持不变；「基线不变」依据为 `CODEBUDDY.md §5` / `ADR 0002 §8`（验收门槛），不再指「合成客户端闭环逐字节不变」。备选：① 整包删除 `synthetic_definitions()` / `defs.rs` 或收窄 `mod.rs` re-export（否决：破坏 A 组 98 行集成测试 import、违反 `CODEBUDDY.md §5`）；② 两路径并存 / `melee` 默认走合成闭环（否决：用户 2026-12-04 规格门裁定「彻底整包替换」）；③ 把 A 组 `playable.rs` / `render_probe.rs` 一并删除以追求「examples 全量无合成字样」（否决：二者非 Melee 对局入口，删除破坏 P6 冒烟与离屏自证夹具；改为 A 组登记豁免 + B 组清零）。依据 `R12.4` `[取舍]` / `S1`。

### D3 分批顺序按依赖链，每批独立可提交（关联 ADR 0002）

顺序 `MeleeDriver`（胜负检测 / 命令入队接缝）→ `AiScript`（训练 / 施法 / 研发目标）→ 命令卡（12 格派生 / 键位映射）→ HUD（选中面板 / 队列 / `entity_defs`）→ 可玩入口单路径合并（`melee` 走 `create_real_match`、删除 `melee_real`、`render_probe` 不再消费 `melee::synthetic_definitions()`）。先下游接缝、后上游派生，保证每批编译与回归可独立通过；每批自带单路径 FNV + A 组夹具 CPU 回归、形态①反向验证、门禁与本地提交（ADR 0002 §8 / `CODEBUDDY.md §5`）。备选：一次性整包重写（否决：改动面过大、回归失败难定位）；按文件字母序（否决：破坏依赖链）。依据 `R13.6` `[取舍]` 范围限定 / `R12.4`。

### D4 真实导出数据只经运行时路径读取、绝不入库（关联 ADR 0002）

`create_real_match` 的 `map_dir` / `defs_dir` 由命令行参数或 gitignored `config.toml` 提供；缺表 / 解析失败 MUST 显式报错、MUST NOT 静默回退合成默认（`CODEBUDDY.md §8`）。导出表冻结进 `FrozenDefinitions` 后参与 `content_hash` / `defs_hash` 快照头部——这是既有 `combine_content_hash` 契约（`crates/w3-app/src/inject.rs:100`），不新增权威运行态字段、不改快照形状、不升版本号（ADR 0002 §6-8）。备选：把 FNV 定义写进编译期常量（否决：违反 ADR 0001、且失去本机数据意义）。依据 `S1` / `R12.4` `[取舍]`。

### D5 可移动性过滤在 FNV 路径保持定义层数据驱动（关联 ADR 0002）

`Move` / `Attack` 过滤继续由 `UnitDef.speed_raw` 派生的表现层只读映射（frame-0 装配实体）与 `EntityView.speed`（运行时动态实体）分层判定，MUST NOT 回退类型白名单或 `defs.rs` 合成段常量；金矿 / 树木 / 主城 / 建筑 MUST NOT 出现在 `Move` 命令 Scenario（`WC3-MELEE-RULES.md` R1.4 / R13.6）。备选：按 `DefId` 数值段白名单（否决：FNV 段无规律、违反 R1.4 实现要求）。依据 `R1.4` `[已核]+[取舍]` / `R13.6` `[取舍]`。

## 参考项目对照

依据 `docs/references/UPSTREAM.md` 强制参考矩阵，本次命中 T1 / T4 / T5 / T7，核实 **T3 不命中**（`definition_id()` 仅 FNV 字符串哈希、消费已冻结 DefId；本 change 不修改解析层代码、仅消费第一批 `9fb090c` 已落地的 `create_real_match` 契约，无新增 SLK / 地图 / 资产解析）。只读对照结论如下（锚在仓库外只读参考项目内、行号可能漂移）：

| # | 主参考 | 借鉴 | 明确不借鉴（含许可证理由） | 锚 |
|---|---|---|---|---|
| T1 | `vera20k`（GPLv3） | 全状态哈希 / 帧编排不受表现层摆动；本 change 不动 `w3-core` 权威状态 / 版本号 / golden hash | RA2 专属实现（gamemd 地址 / INI / SHP·VXL / 2D 等距）；GPLv3 + Section 7 附加条款仅真复制代码时才进入（ADR 0001） | `src/util/state_hasher.rs`（`StateHasher` 定义处，与矩阵内 `src/net/` / `services/relay-protocol/` / `docs/` 同族）；`sim/state_hasher.rs:11-13`（digest 只依赖条目、与线程数无关） |
| T4 | `WarsmashModEngine`（AGPLv3） | 单位 / 科技分层、race 字段、JASS / FDF UI 格式语义；Melee 初始化动作表语义**不在其固定提交内**，由 T5 `godot_warcraft3` 的 Melee Bootstrap 承接 | **AGPLv3 仅借设计语义，不复制任何 Java / LibGDX 代码、不引入依赖**；引入代码须按 ADR 0001 复核点重评 | `MutableObjectData.java:411`（`urac // race`）、`resources/Scripts/melee.jui:2-18` |
| T5（核心） | `godot_warcraft3`（MIT） | 12 格命令卡只读派生 +「数值读 Def 不写死」正对应 DefId 改由冻结定义驱动；A→D→F→E 阶段节奏 / Melee Bootstrap 原生动作表 | 原创三族单位名 / 数值不是经典人族 / 兽族复刻，只借结构与批次判据；`double` 路线不采用（ADR 0002）；Godot / GDScript / C# 桥接实现不复制 | `docs/design/game/HUD.md:19,22`、`BUILD_SYSTEM.md:114`、`ROADMAP.md:76` |
| T7 | `ConcordRTS`（GPL-3.0-only） | 确定性内核与只读表现层分离、稳定 FNV 哈希、无窗口核心复用同一套模拟 / 命令 / 保存恢复契约 | **RA2/YR 专属格式 / 规则 / 数值 / 键位绝不作 WC3 事实来源**（WC3 业务规则仍以 `WC3-MELEE-RULES.md` 为唯一权威）；`README.md` 自述「验收完成 N 项 / 逐字节一致」不作本项目已验证事实、不声称跨平台确定性已达成；只读 / 不复制代码 / 不引入依赖 / 不作子模块 | `src/core/determinism/RuntimeAuthorityHashPrimitives.h:21-27`、`README.md:13` |

边界：`UPSTREAM.md:114` 明确 T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考（已守）；`rts_kernel_cs` 的 `double` 路线与「不承诺跨平台确定性」不采用（ADR 0002，本 change 未命中 T2）；五项目只读、不复制代码（ADR 0001）。

**参考缺口（如实登记、回人拍板、不臆造）**：FNV 主键 → 命令卡 12 格映射、AI 外部命令源目标选取、`content_hash` / 快照头部定义集合兼容策略，五个参考项目均无直接答案。本 change 的处置为 D1（按对局 `FrozenDefinitions` 分类登记 + 稳定序取键）与 D2（单路径 FNV 装配、A 组夹具保留 + B 组清零），已写入 specs 与 tasks，**待规格门用户拍板确认**（当前 `status: pending`，拍板前不动代码）。

## Risks / Trade-offs

- [Risk] FNV 定义集合达 1998 条、键为 32 位散列，命令卡 / AI 目标「按稳定序取键」可能取到与玩法语义不对应的条目 → Mitigation：取键 MUST 经 `FrozenDefinitions` 的分类登记（`UnitCategory` / 角色表）过滤，不按裸散列序盲取；D1 与 D5 的 CPU 回归含「目标命中对局定义且语义分类正确」断言，缺陷态改坏验红。
- [Risk] 分批改动 `MeleeDriver` / `AiScript` 会触及 A 组夹具的命令字节 → Mitigation：每批 MUST 断言 `w3-core` 内核基线（determinism 31 passed / golden hash `0xdefcd1bb1abd39b1`）与 A 组夹具回归逐字节不退化（`fnv-melee-assembly` spec「单路径 FNV + 多定义集合」Scenario）。
- [Risk] `defs.rs` 合成段常量仍被 `real_map` / `runtime_models` / `input` / `app` 等 `src/**` 表现层模块引用，且 `playable.rs` / `render_probe.rs` / `src/**` 的 `#[cfg(test)]` 内联测试也含合成字样 → Mitigation：按 C11 的 A/B 组分类处置——批次 D 的 4.2 MUST 把 B 组 `src/**` 非 `#[cfg(test)]` 生产代码残留**全部清零**并改由注入的 `FrozenDefinitions` 派生（`super::defs::` / `crate::melee::defs::` 两种形式都要覆盖），4.4 MUST 把 B 组 `examples/melee.rs` / `render_probe.rs` 清零、删除 `melee_real.rs`；`MUST NOT` 登记为已知限制放行；A 组四类夹具逐条登记豁免、不算残留（`decision-memo.md` C11）。
- [Risk] 彻底删除合成 Melee 可玩入口后，Melee 对局窗口（`melee` example）无本机导出资产时无法启动 → Mitigation：可玩 Melee 窗口本就以「运行时读玩家本机合法客户端 / 本机导出数据」为前提（ADR 0001 / 五个只读参考项目通行做法）；CPU 回归由 A 组内联 fixture 覆盖、不依赖 `local_data/`。`crates/w3-client/examples/playable.rs` 是纯内存合成的**窗口冒烟夹具**（非 Melee 对局入口、无 1v1 闭环），仍可无资产开窗，不属本条所指「Melee 对局窗口」；此前「无本机资产时窗口无法启动」的笼统表述已据此精确化。此前提与豁免已在 `decision-memo.md` C1 / C11 登记，交规格门人拍板。
- [Risk] 真窗口下 FNV 对局能否打完一局未经人工观察 → Mitigation：真窗口人工验收归人工、不标通过；CPU 回归只证明装配 / 确定性 / 命令闭环，不冒充呈现验收（`WC3-MELEE-RULES.md` §14 第 5 条 / p13 8.x）。
- [Risk] 参考缺口处 D1 取键策略由 AI 提出、无参考项目先例 → Mitigation：规格门由人拍板，拍板前不动代码。

## Migration Plan

1. 规格门批准后按 `MeleeDriver → AiScript → 命令卡 → HUD → 可玩入口单路径合并` 顺序 apply，每批：改代码 → 写 / 改 `*_tests.rs` 单路径 FNV + A 组夹具 CPU 回归 + 形态①反向验证 → `cargo fmt --all` / `--check` → `cargo test -p w3-client --lib` → `cargo test -p w3-core --test determinism`（31 passed）→ `cargo run -p w3-core --example golden_hash`（`0xdefcd1bb1abd39b1`）→ `python tools/verify_all.py` → 本地中文提交（英文 type 前缀）。
2. 回滚：每批独立 commit，`git revert` 单批即可回退；`w3-core` 内核基线与 A 组夹具始终保留、不因 FNV 装配改动而退化。
3. 归档：四批完成 + 代码门 critic 复核 + 人工 push / CI 双平台 + 真窗口人工清单执行后，由人执行 `openspec archive p20-fnv-melee-rewrite -y`，届时新增 `fnv-melee-assembly` 主 spec；四条 MODIFIED delta 以 `## ADDED Requirements` 追加，归档后与主 spec 既有同名 Requirement **并列**、不修改既有条（这是预期形状，不视为语义重叠）。
4. 非本 change 引入的文档滞后（`openspec/config.yaml:13` 与 `:59` / `CODEBUDDY.md §5` 仍写 `SNAPSHOT_VERSION`「当前 12」，代码与 ADR 0003 均为 17）交后续独立 change 订正，不改本 change 指纹。

## Open Questions

无**实现期** Open Question。D1 参考缺口取键策略（FNV 主键 → 命令卡 12 格 / AI 目标 / 定义集合兼容）与「四件套对 2026-12-04『彻底整包替换』裁定及 C11 A 组豁免白名单的落实」**待规格门由人拍板**（见 `decision-memo.md` 待确认项，当前 `status: pending`、拍板前不动代码）；口径本身已由用户裁定、不重开议题。此二项在实现期开始前关闭，不延后到 apply。
