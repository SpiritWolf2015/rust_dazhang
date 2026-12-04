# Tasks

> 按 `MeleeDriver → AiScript → 命令卡 → HUD → 可玩入口单路径合并` 顺序推进，每批自带单路径 FNV 装配 + `decision-memo.md` C11 A 组夹具 CPU 回归、`CODEBUDDY.md §5` 形态①反向验证、门禁与**本地中文提交**；`w3-core` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。每批完成判据含 `cargo test -p w3-core --test determinism -- --nocapture` 31 passed 与 `python tools/verify_all.py` 输出 `Verification OK`（如需限并行，由 `verify_all.py` 内部或 CI 环境统一处理，不依赖特定 shell；命令保持 `python tools/verify_all.py` 单行入口，§2 / §4 跨平台）。push / CI 双平台 / 真窗口人工验收归档人工，不标通过（`CODEBUDDY.md §4`）。规格门批准前不得开工（§8 / §9）。

## 1. 批次 A：MeleeDriver 装配接缝

- [ ] 1.1 让 `MeleeDriver::new`（`crates/w3-client/src/melee/driver.rs:35`）接受「当前对局 `FrozenDefinitions`」只读句柄，胜负检测 / `Leave` 提交与 A 组夹具断言一致；FNV 路径下敌方主城判定按对局真实摆放的 `EntityId` 派生，MUST NOT 硬编码 12 个合成开局 ID；本批涉及的 `src/**` 生产可玩链路不再引用 `melee::defs::*` 合成段常量。验证：`cargo test -p w3-client --lib driver` 全绿、既有 `tests/melee_loop.rs` 夹具回归全绿。
- [ ] 1.2 新增 FNV 路径 `MeleeDriver` 回归：相同种子 / 同一份导出表 fixture 装配两台对局，推进若干帧后逐帧哈希相等、`first_difference()` 为 `None`、敌方主城消失产生唯一胜负结果（R11.1 / R12.4 / R12.7）。验证：`cargo test -p w3-client --lib fnv_driver` 全绿。
- [ ] 1.3 反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）：测试内构造「主城判定回退合成 ID」「命令提交依赖墙钟粒度」两类缺陷态并加元断言防退化，证明缺陷态失败、修复态通过。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 1.4 批次 A 门禁与本地中文提交。验证：`cargo fmt --all` / `--check`、`cargo test -p w3-client --lib`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `0xdefcd1bb1abd39b1`、`python tools/verify_all.py` `Verification OK`、`git log -1 --oneline` 描述为中文。

## 2. 批次 B：AiScript 训练 / 施法 / 研发目标

- [ ] 2.1 让 `AiScript::new`（`crates/w3-client/src/melee/ai.rs:78`）的目标 `DefId` 从「当前对局 `FrozenDefinitions`」按分类登记 + 稳定序取键，MUST NOT 引用 `defs.rs` 合成整数段常量（`ai.rs:43` 的 `use crate::melee::defs::{...,SOLDIER}` 属 B 组生产引用，须清零）；未命中定义的命令 MUST 显式拒绝入队而非静默丢弃（R12.7 / R13.1）。验证：`grep -rn "HUMAN_PEASANT\|SOLDIER" crates/w3-client/src/melee/ai.rs` 非 cfg(test) 生产代码无残留、`cargo test -p w3-client --lib ai` 全绿、既有 `tests/gold_mine_assembly.rs` 夹具回归全绿。
- [ ] 2.2 新增 FNV 路径 `AiScript` 回归：训练 / 施法 / 研发目标全部命中对局定义、命令序列按 `ExecuteFrame → PlayerId → Sequence` 稳定冻结、双实例哈希一致（R12.4 / ADR 0002 §2 §6）。验证：`cargo test -p w3-client --lib fnv_ai` 全绿。
- [ ] 2.3 反向验证（改坏验红）：构造「目标改回合成段常量」「按裸散列序盲取而非分类过滤」缺陷态并加元断言防退化。验证：缺陷态断言必红、修复态全绿。
- [ ] 2.4 批次 B 门禁与本地中文提交。验证：同 1.4 全套命令 + `git log -1 --oneline` 描述为中文。

## 3. 批次 C：命令卡 12 格派生与键位映射

- [ ] 3.1 让 `CommandCard` / `CommandCatalog`（`crates/w3-client/src/melee/command_card.rs:156`）12 格派生全部由当前对局 `FrozenDefinitions` 驱动，FNV 路径下格位目标命中对局定义、随选中类型切换；`command_card.rs:26` 的 `use super::defs::{` 属 B 组生产引用、须清零；A 组 `tests/command_hotkeys.rs` 12 格快照不退化（R13.1）。验证：`cargo test -p w3-client --lib command_card` 全绿、A 组夹具 12 格快照对照一致。
- [ ] 3.2 键位 → 命令路径复用同一输入翻译链，`B` 子菜单 / `M` / `A` 在 FNV 对局生成的目标 `DefId` 全部命中定义；键盘 `M` / `A` MUST 复用 R1.4 分层可移动性过滤，金矿 / 树木 / 主城 / 建筑 MUST NOT 生成 `Move`（R13.6 / R1.4）。验证：`cargo test -p w3-client --lib fnv_hotkeys` 全绿、含「框选含建筑只为可移动单位生成 Move」断言。
- [ ] 3.3 反向验证（改坏验红）：构造「命令卡派生残留合成段常量」「绕过 R1.4 过滤全量放行」缺陷态并加元断言防退化。验证：缺陷态断言必红、修复态全绿。
- [ ] 3.4 批次 C 门禁与本地中文提交。验证：同 1.4 全套命令 + `git log -1 --oneline` 描述为中文。

## 4. 批次 D：HUD 只读派生、B 组清零与可玩入口单路径合并

- [ ] 4.1 让 `HudModel::collect_impl`（`crates/w3-client/src/hud.rs`）的命令卡 / 主选择面板 / 生产队列 / `entity_defs` 关联由当前对局 `FrozenDefinitions` 派生；FNV 路径下选中面板与队列条目类型命中对局定义，A 组 `tests/**` HUD 夹具派生结果不退化（R13.1 / R10.5）。验证：`cargo test -p w3-client --lib hud` 全绿、注入定义集合与 A 组夹具 HUD 模型对照一致。
- [ ] 4.2 **按 `decision-memo.md` C11 的 A/B 组分类清零 `src/**` 生产可玩链路**：`real_map` / `runtime_models` / `input` / `app` / `command_card` / `setup` / `ai` 等非 `#[cfg(test)]` 生产代码残留的 `melee::defs::*` / `super::defs::*` / `crate::melee::defs::*` / `SOLDIER` 等合成整数段常量 MUST 全部清零，改由注入的 `FrozenDefinitions` 派生；MUST NOT 登记为已知限制放行、MUST NOT 静默改坏 A 组夹具（D2 / Risks）。A 组保留白名单（`tests/**`、`src/**` 的 `#[cfg(test)]` 内联测试 / `*_tests.rs`、`src/melee/mod.rs` 的 `pub mod defs` + `pub use`）逐条登记豁免、**不收窄可见性**。验证：`grep -rn -E "defs::|synthetic_definitions|synthetic_world|SOLDIER|HUMAN_PEASANT|TIER2_UNIT" crates/w3-client/src/ --include="*.rs"` 输出逐条核对，排除 `*_tests.rs` 与 `#[cfg(test)]` 内联测试块、`melee/mod.rs` re-export 后，**非 cfg(test) 生产代码命中数为零**；`super::defs::` 与 `crate::melee::defs::` 两种形式 MUST 覆盖。
- [ ] 4.3 反向验证（改坏验红）：构造「HUD 派生表残留合成段 DefId」缺陷态并加元断言防退化。验证：缺陷态断言必红、修复态全绿。
- [ ] 4.4 **可玩入口单路径合并 + B 组 examples 清零**：`melee` example 统一走 `create_real_match`（`-- <map-dir> <defs-dir>`）并合并 `melee_real` 的表现层装配；`crates/w3-client/examples/melee_real.rs` 删除；`crates/w3-client/examples/render_probe.rs` 改为不再消费 `melee::synthetic_definitions()` / `melee::synthetic_world()`（离屏 PNG 诊断改走 `create_real_match` 或删除动态单位探针）；`examples/playable.rs` 属 C11 A 组窗口冒烟夹具、保留并登记豁免（其自带局部 `fn synthetic_world()` / `fn synthetic_defs()` 非 `melee::` 定义，MUST NOT 写成「第二条可玩入口」）（D2 / C11）。验证：`cargo build -p w3-client --examples` 通过；`grep -rn -E "synthetic_definitions|synthetic_world" crates/w3-client/examples/melee.rs crates/w3-client/examples/render_probe.rs` 无命中；`git status --short` 显示 `melee_real.rs` 已删除；`playable.rs` 命中逐条登记为 A 组豁免；真窗口观察归人工、不标通过。
- [ ] 4.5 批次 D 门禁与本地中文提交。验证：同 1.4 全套命令 + `git log -1 --oneline` 描述为中文。

## 5. 收尾、规则文档同步与代码门

- [ ] 5.1 四批完成后全量门禁复核：`openspec validate p20-fnv-melee-rewrite --strict`、`cargo test --workspace`、`cargo fmt --all -- --check`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`、`git status --short`（确认无 `local_data/` / MPQ 派生资产被跟踪）、`python tools/verify_all.py --fingerprint p20-fnv-melee-rewrite`（指纹与规格门记录一致）、`python tools/verify_all.py` `Verification OK`。另显式复核 `crates/w3-client/src/melee/real_match_tests.rs` 的 6 个 fixture：`real_match_assembles_with_fnv_identity_and_spawns`、`content_identity_combines_world_and_definitions`（含「改坏定义表 → `content_hash` 必变」元断言）、`two_instances_with_same_inputs_are_deterministic`、`missing_required_table_fails_explicitly` / `corrupt_heightfield_fails_explicitly` / `count_mismatch_in_units_fails_explicitly`，确认断言真能失败。验证：命令输出全绿，>500 字 requirement 类 WARNING 如实标注、不冒充无告警。
- [ ] 5.2 **规则文档同步核对**（玩法 change 收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节回答「本次实现是否需同步 `WC3-MELEE-RULES.md`」——按 §14 第 5 条给出结论；规格门预置结论为「倾向无需同步」，以本步收尾复核为准；若判需同步，仅在 R1 / R12 / R13 覆盖行末列与 §15 追加 FNV 空间路径实现状态、MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号；MUST NOT 把「design 引用 `R-x.y`」冒充「规则已实现」，真窗口 8.x 人工清单仍「未执行 / 待人工」、不标通过（§14 / `critic.md` 第 13 项）。验证：小节非空且结论真实、`git diff -- docs/references/WC3-MELEE-RULES.md` 与结论一致。
- [ ] 5.3 `critic` 代码门（全清单）复核：确定性契约、状态所有权、架构设计原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项。验证：`critic` 报告 `blocker = 0`，本地中文提交收尾（描述中文、英文 type 前缀）。
- [ ] 5.4 完成判据与本地中文提交、主 specs 变化复核（归档时新增 `fnv-melee-assembly` 与四条 ADDED Requirements 合并进主 spec，与既有条并列）。验证：`openspec validate p20-fnv-melee-rewrite` 通过、上述全量门禁 `Verification OK`、determinism 31 passed、`final_hash=0xdefcd1bb1abd39b1`、`git log -1 --oneline` 描述为中文；`openspec archive p20-fnv-melee-rewrite -y` 由人在 CI 通过后执行并复核主 specs 已更新。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/verify_all.py`）、真窗口人工观察 / 打完一局验收归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive p20-fnv-melee-rewrite -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 `openspec/specs/` 已更新。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。规格门批准前修订四件套属成文期收敛，不视为已锁定后的解锁；`critic.md` 第 11 项④ 两轮上限已达，第二轮 B-1 补全由规格门人在拍板时核验。
- 真窗口人工清单未执行一律如实标注「未执行 / 待人工」，不以 CPU 回归或离屏截图冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- 非本 change 引入的 `openspec/config.yaml:13` 与 `:59` / `CODEBUDDY.md §5` `SNAPSHOT_VERSION`「当前 12」滞后于代码 17，交后续独立 change 订正，不改本 change 指纹。
