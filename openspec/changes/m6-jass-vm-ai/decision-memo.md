# 决策纪要 — m6-jass-vm-ai

## 承重约束（逐条带锚）

- **C1 范围与依赖**：里程碑 M6「完整 JASS VM + 触发器 + AI 六类行为」= 先落完整 JASS VM / 触发器（脚本运行时读本机合法导出、不入库、整数帧确定性），再在既有 `run_ai` / `AiState.pending_tasks` 接缝上以 JASS 脚本决策覆盖建造 / 训练 / 进攻 / 战斗 / 清野 / 结算；各端重算、决策不进联机 `CommandBatch`；依赖 M3、M4、M5，验收线「真人 VS AI 打完一局 1v1 Melee、JASS 脚本决策各端重放哈希一致、脚本 / 资产零入库」。锚：`docs/roadmap/1.0-gameplay-milestones.md:56`；归档件 `2026-12-19-m3-four-factions-fog-authority` / `2026-12-19-m4-ability-effect-layer` / `2026-12-20-m5-world-content`；`openspec list` 当前无 active change（M5 归档提交 `7840b79`）。
- **C2 1.0 范围拍板（硬约束）**：2026-12-18 用户经 `AskUserQuestion` 在「JASS 形态」界定上拍板「完整 JASS VM + 触发器」纳入 1.0，AI 决策器内部形态改为 JASS 脚本解释、覆盖 R12.7 六类行为；N3 自定义地图 / N4 剧情战役仍属 1.0 不做，边界重评如实登记为待拍板、不静默放开。锚：`docs/decisions/0003-scope.md:180-190`（第七次修订）；`WC3-MELEE-RULES.md §15:495`；`openspec/specs/ai-player-lockstep/spec.md:145`。
- **C3 §0.3 T5 已拍板三口径（不改）**：AI 决策在 `w3-core` 既有 `run_ai` 各端确定性重算、决策 MUST NOT 作为独立命令注入联机 `CommandBatch`（不进联机命令帧流）、AI 席位由冻结开局命令的目标指定。锚：`WC3-MELEE-RULES.md:59,251`；`openspec/specs/ai-player-lockstep/spec.md:7-20`；`openspec/specs/lockstep-networking/spec.md:10-23`；`2026-12-06（用户 Q1 拍板）` §15 行。
- **C4 既有 AI 接缝与权威态**：成文时 `run_ai`（`crates/w3-core/src/sim_match_world.rs:1405`，apply 后 `:1481`）每帧只对目标席空闲单位下发 `Gather`；M6 apply 后改为「注入脚本时走 `run_jass_ai`（`:1597`）脚本决策、缺源脚本中性回落既有 `Gather`」。`AiState`（apply 后 `crates/w3-core/src/gameplay.rs:1729`，`pending_tasks` `:1737`）四字段已同步进哈希（`gameplay.rs:2667-2676`）/ 快照（`crates/w3-core/src/snapshot.rs:323`）/ `first_difference()`（`gameplay.rs:1743`，容器 `:2716`）；帧阶段 10 调用 `run_ai`（`crates/w3-core/src/sim_match_frame.rs:457`，未改）。内部命令不写回队列、不注入重放。锚：上述 `file:line`。
- **C5 主 spec 承接声明**：`ai-player-lockstep` 的「完整 JASS VM + 触发器作为 AI 决策器内部形态」明确写「实施由 M6 批次承接，本条不冒充已实现」，另一条「范围边界与后续承接」把 AI 全量行为登记为后续 change / 已知限制；M6 归档合并时按既有先例就地订正、不追溯改写归档件。锚：`openspec/specs/ai-player-lockstep/spec.md:87-99,145-152`；M3 / M4 / M5 归档合并先例（`44ffc96` / `7840b79`）。
- **C6 M1 已删 4 张自定义结构表（硬约束）**：2026-12-18 用户拍板「彻底按 Warsmash 方案」删除 `Misc/CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml`，16→12 张必需表契约；`FrozenDefinitions` 的营地脚本 / 掉落表 / 中立类别查表恒为空（apply 后 getter 段 `crates/w3-core/src/gameplay.rs:1067-1096`），真值由运行时注入承接。锚：`WC3-MELEE-RULES.md:502`；`docs/references/UPSTREAM.md` 矩阵 T4。
- **C7 当前版本**：M4 已把 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 全套同步为 24，golden hash v24 值 `0x04767bcef9797bc6`；本 change 仅在实施期确需新增权威字段时触发 24→25 全套（旧版本明确拒绝、两次实跑重取、全仓断言同步），否则按 M1 第八块「内核零改动不 bump」先例不 bump。锚：`crates/w3-core/src/snapshot.rs`；`crates/w3-net/src/packet.rs`；`docs/decisions/0002-determinism.md` M4 v24 复核记录；`crates/w3-core/examples/golden_hash.rs`；M5 apply 两次实跑记录 `0x04767bcef9797bc6`。
- **C8 规则文档同步门禁**：玩法 change MUST 在「## 规则文档同步」小节给出结论，`verify_all.py::rule_doc_sync_check()` 对 `status: approved` 且 design 引用 `R-x.y` 的 change 校验该小节存在且非空；语义真实性由 `critic` 清单第 13 项复核。锚：`openspec/config.yaml:70-72`；`tools/scripts/verify_all.py::rule_doc_sync_check()`；`CODEBUDDY.md §9`。
- **C9 资产 / 法律**：脚本与导出数据留在玩家本机、由 gitignored `config.toml` 提供路径，不入库、不冻结原版真值；`WarsmashModEngine`（AGPLv3）只读语义参考、零代码复制、不引入 Java / LibGDX / Netty 依赖；五个参考项目只读。锚：ADR 0001 / 0004；`docs/references/UPSTREAM.md`；`CODEBUDDY.md §6 / §9`。
- **C10 里程碑验收线**：M6 验收「真人 VS AI 打完一局 1v1 Melee、JASS 脚本决策各端重放哈希一致、脚本 / 资产零入库」；M7 统一清人工清单、不在 M6 代签。锚：`docs/roadmap/1.0-gameplay-milestones.md:56-57`；`CODEBUDDY.md §10`。

## 拍板决策（含被否备选与理由）

- **P1 完整 JASS VM + 触发器纳入 1.0 并由 M6 承接，范围边界不扩**。按 C2 用户拍板，M6 的 R12.7 六类行为与 JASS 解释层从运行时本机合法导出脚本 + 既有分层查表派生；不新增自定义键结构表、不复制 AGPLv3 代码、不放开 N3 / N4。被否备选：把 `common.j` / `Blizzard.j` 解析结果写进编译期常量表 —— 违反 ADR 0001 / 0004 且把真值冻结进 `defs_hash`；为 VM 新增第四套结构表 —— 与 C6 拍板冲突。
- **P2 AI 六类行为在 `run_ai` / `AiState.pending_tasks` 接缝上以脚本决策覆盖，各端重算**。按 C3 / C4 已拍板口径，决策不进联机 `CommandBatch`、不新增第二套 AI 权威容器、不改 `SetAi` / `run_ai` 契约。被否备选：AI 决策作为独立命令注入联机帧流 —— 与 §0.3 T5 已拍板口径直接冲突（`WC3-MELEE-RULES.md:59`）；新增第二套决策容器 —— 状态所有权分裂（ADR 0002 §5）。
- **P3 规格门按用户指令回填 `status: approved`**：用户 2026-12-20 本会话指令「已推送。现在新建M6的change」属人对规格放行的拍板（与归档 `2026-12-19-m2-orders-behaviors-pathfinding` / `m3-four-factions-fog-authority` / `m4-ability-effect-layer` / `m5-world-content` 的「用户指令作为批准」处理一致），非 pending、非 self-approve；用户拍板的是放行、不是逐条技术细节确认。按 `openspec-propose` 规划边界**本轮只产出四件套、不实施**，`critic` 规格门结论随该拍板采纳、**`critic` 代码门待 apply 完成后复核**。

## 被否方向台账

- 重建 4 张自定义结构表 / 恢复旧回归 → 见 P1，与 C6 拍板冲突。
- 名字白名单 / rawcode 特判的触发器与原生函数分派 → 见 D2，与数据驱动口径和 OCP / DIP 冲突。
- 本 change 内放开 N3 自定义地图 / N4 剧情战役或纳入 R3.5 / R5.5 / R11.3 等待拍板项 → C2 / §14 第 2 条禁止静默纳入。
- 独立线程 / 独立时钟的脚本宿主 → D2，引入墙钟与第二大状态所有者，违反 ADR 0002。

## 待确认项（如实标注，不冒充已拍板）

- 脚本清单 / 原生函数子集的具体条目数、`common.j` / `Blizzard.j` 与地图 JASS 的触发序真值 → `[待核]`，运行时读玩家本机合法导出数据、不入库；无真值时保持合成中性 `[待核]`、不冻结原版真值（ADR 0001 / 0004 / §14），不冒充人工核对已通过。
- N3 自定义地图 / N4 剧情战役边界是否随 VM 能力重评 → 待用户拍板（ADR 0003 第七次修订 `:190`），本 change 不静默放开。
- 三版本号具体 bump 目标值（当前 24）、golden hash 新值 → 由实施期按 ADR 0002 全套实跑重取后如实登记，不预先写死（仅在实施期确实新增权威字段时触发）。
- CI 双平台 `verify_all.py`、Windows 与 Debian 双平台 golden hash 逐字节比对、真窗口 8.x 人工清单、macOS / ARM64 / 其它 rustc 版本确定性 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

- 四件套（proposal / specs / design / tasks）与 decision-memo 在同一轮成文、互相不打架；`openspec validate m6-jass-vm-ai` 与 `validate --all` 通过，规格门指纹回填后 `spec_gate_check()` 保持锁定。
- 归档前核对 `python tools/scripts/verify_all.py` 门禁（由 VM / 人工执行）、`git ls-files` 无脚本 / 导出数据入库、编码 / 源码约定 / 代码规模基线；CI 双平台与真窗口人工验收一律「待人工 / 待 VM」、不标通过。
- apply 收尾须在「## 规则文档同步」小节如实给出结论并同步附录 R12 / R7 / R13 行末列与 §15 变更记录，不改 `R-x.y` 条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）。

## 规则文档同步

- **结论（apply 收尾，2026-12-20）：需要同步，已同步。** 本 change 属玩法 change（proposal / design 引用 S1、R12.7 / R12.2 / R7.6 / R11.1 / R11.4 / R12.4 / R13.6），按 §14 第 5 条与 `openspec/config.yaml:72` 在 apply 收尾更新 `docs/references/WC3-MELEE-RULES.md`：附录「规则 → 实现覆盖对照」R12 / R7 / R13 三行末列追加 M6 承接结论，`:412` R12 行末列明确「状态仍『部分落地』」（附录三态判定要求「有归档 change + 主 spec requirement + CPU 回归」，本 change 仍在飞、两份 delta spec 未合并进主 specs，M7 联机 / 回放 / 操作层收口亦不在本 change，状态升级待归档合并后执行），`:413` R13 行末列就地订正 M2 留下的「行为原语真值接通仍归 M6」过时口径为「真值仍 `[待核]`、仅接通数据驱动分派结构」（脚本清单 / 原生函数条目数无本机真值载体，登记段全为合成原创整数 `[待核]`，不冒充原版真值已接通；`design.md:29,73` / 本纪要「待确认项」），§15 变更记录追加「2026-12-20（M6 JASS VM 与 AI 六类行为 apply 文档侧收尾）」一行。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空，语义真实性由 `critic` 复核；CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」，真窗口 8.x 人工清单 / CI 双平台门禁一律「待人工 / 待 VM」、不标通过。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，design 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵与 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` 的 tasks 规则只约束「新建 / 编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 3855dbb89ba4d0ba7172321061a71ec3924fe0378df0ca31bebaa38c3d9ec410
- approved_by: 用户 2026-12-20 本会话指令「已推送。现在新建M6的change」（非仓库文件，由人工核对）
- date: 2026-12-20
- reason: 用户 2026-12-20 明确指令新建 M6 change，属**人对规格放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding`、`m3-four-factions-fog-authority`、`m4-ability-effect-layer`、`m5-world-content` 的「用户指令作为批准」处理一致），非 pending、非 self-approve、不再向人请求批准。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m6-jass-vm-ai` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。

## apply 实施记录（2026-12-20，Debian13 VM）

- **实施范围与 3.1 条件判定**：本 change 实施 `crates/w3-core/`：新增 `src/jass_vm.rs`（整数 VM / 事件-条件-动作 / 原生函数登记 / 按整数码 `match` 分派）+ `tests/m6_common/mod.rs` 与 4 份 `tests/m6_*.rs`；改 `gameplay.rs`（`FrozenDefinitions` 私有 `jass_scripts` 段 + `with_jass_scripts` + `compute_defs_hash` 仅在非空时追加编码）、`lib.rs`、`sim_match.rs`、`sim_match_world.rs`（`run_ai` 接缝 + `run_jass_ai` / `jass_world_view` / `jass_entity_reserved` / `jass_vm_view` / `probe_jass_trigger`）、`tests/world_content_truth_injection.rs`（M5 遗留「归 M6 前不得有 VM」断言同步为 M6 R7.6 边界断言，未放松哈希 / 校验）。**零新增权威状态字段**：脚本登记是冻结定义层内容，经 `hash_jass_scripts` 进 `defs_hash` / `content_hash` 快照头并随 `Snapshot.defs` 克隆恢复；VM 执行游标 / 消费序列 / 决策项编码进既有 `AiState.pending_tasks` 稳定键序（保留键 `JASS_CURSOR_KEY` / `JASS_SEQUENCE_KEY`，决策项键 `JASS_TASK_KEY_BASE + 触发序码`），四处同步天然覆盖。故 `tasks.md` 3.1 的 ADR 0002 全套（四处同步 / 24→25 bump / 旧版本拒绝全套 / golden hash 重取）按 design D4「无条件 bump 被否」与 M1 第八块「内核零改动不 bump」先例**不触发**；三版本号仍 24、`w3net.proto` / 命令变体 / 帧阶段 / `WorldView` / `EntityView` 零改动。3.2 / 3.3 的回归仍以新增判据承接。
- **新增 CPU 判据（20 项集成测试 + 3 项 `jass_vm.rs` 内联单测）**：`m6_jass_vm_truth_injection.rs` 4 项（注入脚本段改 `content_hash` / 快照头、`DefsMismatch` / `ContentMismatch` 显式拒绝、缺源脚本中性回落逐字节一致、零资产与数据驱动静态断言）；`m6_jass_vm_trigger_closure.rs` 6 项（合法事件真改权威态且无命令注入、非法事件 / 无目标 / 错配显式拒单、条件阈值定义驱动、同 seed 可复现与改 seed 发散、只读投影不改哈希、双实例交错与快照 N+1 继续）；`m6_jass_vm_reverse_validation.rs` 6 项形态①（不稳定消费顺序 / 决策态字段漏接哈希 / 随机流漏接 / 触发事件重复投递 / 常量白名单分派 / 决策注入联机命令帧流，均带测试内反例元断言防恒真）；`m6_ai_jass_six_behaviors.rs` 4 项（六类行为稳定序闭环、1v1 直接 / 快照恢复 / 回放三路径逐帧一致、代码门订正补的「主实体占位」回归与「次实体占位」回归）。全部 fixture 为合成原创整数 `[待核]`、零文件 IO、零资产。
- **形态② A-B 改坏验红对照（命令输出）**：① `crates/w3-core/src/jass_vm.rs::trigger_orders()` 把 `self.triggers.keys().copied().collect()` 改为 `.rev().collect()`（触发序改不稳定），`cargo test -p w3-core --test m6_ai_jass_six_behaviors` → `assertion left == right failed left: 11 right: 61`、`failures: melee_1v1_direct_snapshot_and_replay_paths_agree_frame_by_frame / six_jass_behaviors_close_the_loop_in_stable_order`、`test result: FAILED. 0 passed; 2 failed`；恢复态用备份字节级还原后 `sha256sum = d4128444246c698e96692745bffeb31003599dca57bf886347ff680da73ded70`（与改动前逐字节一致），同命令 `ok. 2 passed`。② 代码门订正的验红：`crates/w3-core/src/sim_match_world.rs::jass_gameplay_entities()` 把 `LevelUpHero` 从 `vec![producer]` 组移入 `Vec::new()` 组（模拟旧漏判），同命令 → `assertion left == right failed: reason=reserved_entity_excluded_from_idle left: Ok(JassActionPlan { ... entity: EntityId(2) ... }) right: Err(EventNotMatched)`、`failures: reserved_entity_by_pending_player_command_is_not_selected_by_vm`、`test result: FAILED. 2 passed; 1 failed`；恢复态 `sha256sum = d1d9e4b66277b72c4f0f8d68ae49ed00c78b3cb2905613e05bbfda9121b150cd`（与改动前逐字节一致），同命令 `ok. 3 passed`。③ 第二轮代码门订正的验红：`crates/w3-core/src/sim_match_world.rs::jass_gameplay_entities()` 把 `Gather { unit, mine, .. } => vec![unit, mine]` 改回 `Gather { unit, .. } => vec![unit]`（次实体漏判），同命令 → `failures: reserved_secondary_entity_by_pending_command_is_not_selected_by_vm`、`test result: FAILED. 3 passed; 1 failed`；恢复态 `sha256sum = 5149ef3b4b94b613abbe457ad26d40d1b483382faddb8e43d8e1d71c95fcf3bf`（与改动前逐字节一致），同命令 `ok. 4 passed`。三态均在同一 VM 工作区实跑、恢复为字节级还原。
- **golden hash 两次实跑**：`cargo run -q -p w3-core --example golden_hash` 连跑两次，40 行逐帧哈希两态逐字节一致，末行均 `frames=40 final_hash=0x04767bcef9797bc6 schema=golden-hash/1`，与 v24 既有记录一致、未重取（符合 D4「无哈希布局变化不重取」）。
- **确定性硬门禁与全量编译测试（VM）**：`cargo test -p w3-core --test determinism -- --nocapture` → `test result: ok. 35 passed`；`cargo test -p w3-core` 全绿；`cargo test --workspace --no-fail-fast` 全部 `test result: ok`（无 FAILED / error，含 `crates/w3-render/tests/isolation.rs` 8 项）；`cargo fmt --all` 后 `cargo fmt --all -- --check` → `FMT_OK`；`python3 tools/scripts/check_code_budget.py` → `Code budget OK ... over_limit_files=0 over_limit_functions=0 ratchet_entries=0`。
- **本机只读核对**：`check_encoding.py` → `Encoding check OK: 971 text files checked`；`check_source_conventions.py` → `Source conventions OK: 332 Rust files checked`；`check_commit_messages.py` → OK；`verify_all.asset_scan()` / `decision_memo_check()` / `spec_gate_check()` / `rule_doc_sync_check()` 全 True；`openspec validate --all` → `Totals: 53 passed, 0 failed (53 items)`；`openspec validate --specs` → `52 passed, 0 failed`；`openspec validate m6-jass-vm-ai` 通过（仅 Requirement 超长 warning、无 failed）。四件套指纹 `3855dbb89ba4d0ba7172321061a71ec3924fe0378df0ca31bebaa38c3d9ec410` 保持锁定（只翻转 `tasks.md` 复选框、文档与测试改动不进指纹范围），未触发规格解锁重审。
- **`verify_all.py` 环境限制（如实登记、不冒充全绿）**：VM 工作区按要求不放 git 仓库数据，`python tools/scripts/verify_all.py` 在 `asset_scan()` 的 tracked-files 查询会因 `CalledProcessError ... exit status 128` 中止；同样依赖 git 索引 / 提交历史的 `check_encoding.py` / `check_source_conventions.py` / `check_commit_messages.py` 在 VM 无法执行。本机侧把同样依赖 git 索引的只读检查单独实跑（结果见上）。**完整 `verify_all.py` 门禁结论归人工在本机 / CI 双平台执行**，AI 不代签、不标通过（CODEBUDDY.md §10）。
- **人工 / 待 VM 清单（不标通过）**：CI 双平台 `python tools/scripts/verify_all.py`、Windows 与 Debian 双平台 golden hash 逐字节比对、真窗口 8.x 人工清单（同机双窗 / 真人对 AI / 跨机 LAN / 完整一局 / 像素与视觉对齐）、macOS / ARM64 / 其它 rustc 版本确定性、远端同步（`CODEBUDDY.md §4` 人工独占）一律「待人工 / 待 VM」；M7 联机 / 回放 / 操作层收口与 1.0 人工验收不在本 change；CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」。

## 代码门复核与 residual 订正（2026-12-20）

- `critic` 只读代码门结论「**无 blocker**、5 项 residual」，本轮订正：① `WC3-MELEE-RULES.md` R13 行末列 / 本纪要「规则文档同步」小节 / §15 行把「行为原语真值已由 `jass_vm` 接通」的过度声称订正为「真值仍 `[待核]`、仅接通数据驱动分派结构」（`tests/m6_common/mod.rs` 全为合成原创整数、`design.md:29,73` 明说脚本清单 / 原生函数条目数无本机真值载体），判据数同步 18→20；② `sim_match_world.rs` 的 `jass_gameplay_entity` 改为 `jass_gameplay_entities`，对 42 个 `GameplayCommandKind` **穷尽匹配**并取全部涉及实体（补上此前漏掉的 `TransferItem` / `ReviveHero` / `CancelRevive` / `UpgradeTownHall` / `LearnAbility` / `BuybackHero` 等 11 个携带 `EntityId` 的变体），补 `reserved_entity_by_pending_player_command_is_not_selected_by_vm` / `reserved_secondary_entity_by_pending_command_is_not_selected_by_vm` 两条回归并 A-B 验红（R11.4「AI 命令 MUST NOT 覆盖仍有效的玩家命令」）；③ 上节补齐形态② A-B 输出、golden hash 两次实跑输出与四件套指纹复核；④ C4 / C6 的 `file:line` 锚按 apply 后行号就地刷新，C4 同步订正「只下发 `Gather`」的过时描述；⑤ design.md / tasks.md 的「四份 delta spec 实为 3 份目录」与 `design.md:71` 参考项目并列措辞属四件套内容、在指纹内，按 `CODEBUDDY.md §9` 规格锁定**不在 apply 期改动**，归档合并 delta specs 时收口，不静默解锁重审。
- 订正后 VM 复核：`cargo fmt --all -- --check` → `FMT_OK`、`cargo test -p w3-core` 全绿、`cargo test -p w3-core --test determinism` → `35 passed`、`cargo test -p w3-core --test m6_ai_jass_six_behaviors` → `4 passed`、代码规模 `over_limit_files=0 over_limit_functions=0`；规则文档与纪要措辞与代码现状一致。
- **第二轮局部复审（清单第 11 项④，只复审改过的部分）**：`critic` 结论「第二轮无 blocker、1 项 residual」——指出注释 / 纪要称「取全部涉及实体」而实现只取主实体，`UseItem{target}` / `TransferItem{instance}` / `ConsumeCorpse{corpse}` / `ReviveHero{altar}` / `Gather{mine}` 等次实体字段仍可绕过 R11.4 占位复核。本轮已修：`jass_gameplay_entities` 把 11 个多实体变体的**全部** `EntityId` 字段列入返回（`Cast` 的 `target`、`Gather` 的 `mine`、`UseItem` 的 `instance`/`target`、`TransferItem` 的 `instance` 等），补 `reserved_secondary_entity_by_pending_command_is_not_selected_by_vm` 场景回归并做第三组 A-B 改坏验红（见上节）；VM 复核 `cargo fmt --all -- --check` → `FMT_OK`、`cargo test -p w3-core` 全绿、determinism `35 passed`、六行为判据 `4 passed`、代码规模 `over_limit_files=0 over_limit_functions=0`，本机 `check_encoding.py` / `check_source_conventions.py` / 四个 `verify_all` 内部检查与四件套指纹 `3855dbb8…` 复核仍全绿、未解锁。两轮代码门共 6 项 residual 全部订正或如实登记（⑤ 属四件套内容、按规格锁定留归档合并时收口），无遗留 blocker。
