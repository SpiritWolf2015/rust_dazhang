# 决策纪要 — m6-jass-vm-ai

## 承重约束（逐条带锚）

- **C1 范围与依赖**：里程碑 M6「完整 JASS VM + 触发器 + AI 六类行为」= 先落完整 JASS VM / 触发器（脚本运行时读本机合法导出、不入库、整数帧确定性），再在既有 `run_ai` / `AiState.pending_tasks` 接缝上以 JASS 脚本决策覆盖建造 / 训练 / 进攻 / 战斗 / 清野 / 结算；各端重算、决策不进联机 `CommandBatch`；依赖 M3、M4、M5，验收线「真人 VS AI 打完一局 1v1 Melee、JASS 脚本决策各端重放哈希一致、脚本 / 资产零入库」。锚：`docs/roadmap/1.0-gameplay-milestones.md:56`；归档件 `2026-12-19-m3-four-factions-fog-authority` / `2026-12-19-m4-ability-effect-layer` / `2026-12-20-m5-world-content`；`openspec list` 当前无 active change（M5 归档提交 `7840b79`）。
- **C2 1.0 范围拍板（硬约束）**：2026-12-18 用户经 `AskUserQuestion` 在「JASS 形态」界定上拍板「完整 JASS VM + 触发器」纳入 1.0，AI 决策器内部形态改为 JASS 脚本解释、覆盖 R12.7 六类行为；N3 自定义地图 / N4 剧情战役仍属 1.0 不做，边界重评如实登记为待拍板、不静默放开。锚：`docs/decisions/0003-scope.md:180-190`（第七次修订）；`WC3-MELEE-RULES.md §15:495`；`openspec/specs/ai-player-lockstep/spec.md:145`。
- **C3 §0.3 T5 已拍板三口径（不改）**：AI 决策在 `w3-core` 既有 `run_ai` 各端确定性重算、决策 MUST NOT 作为独立命令注入联机 `CommandBatch`（不进联机命令帧流）、AI 席位由冻结开局命令的目标指定。锚：`WC3-MELEE-RULES.md:59,251`；`openspec/specs/ai-player-lockstep/spec.md:7-20`；`openspec/specs/lockstep-networking/spec.md:10-23`；`2026-12-06（用户 Q1 拍板）` §15 行。
- **C4 既有 AI 接缝与权威态**：`run_ai`（`crates/w3-core/src/sim_match_world.rs:1405`）每帧只对目标席空闲单位下发 `Gather`；`AiState`（`crates/w3-core/src/gameplay.rs:1695`，`pending_tasks` `:1703`）四字段已同步进哈希 / 快照 / `first_difference()`（`gameplay.rs:2642`）；帧阶段 10 调用 `run_ai`（`crates/w3-core/src/sim_match_frame.rs:457`）。内部命令不写回队列、不注入重放。锚：上述 `file:line`。
- **C5 主 spec 承接声明**：`ai-player-lockstep` 的「完整 JASS VM + 触发器作为 AI 决策器内部形态」明确写「实施由 M6 批次承接，本条不冒充已实现」，另一条「范围边界与后续承接」把 AI 全量行为登记为后续 change / 已知限制；M6 归档合并时按既有先例就地订正、不追溯改写归档件。锚：`openspec/specs/ai-player-lockstep/spec.md:87-99,145-152`；M3 / M4 / M5 归档合并先例（`44ffc96` / `7840b79`）。
- **C6 M1 已删 4 张自定义结构表（硬约束）**：2026-12-18 用户拍板「彻底按 Warsmash 方案」删除 `Misc/CampScripts.yaml` / `DropTables.yaml` / `NeutralCategories.yaml` / `DefIdAliases.yaml`，16→12 张必需表契约；`FrozenDefinitions` 的营地脚本 / 掉落表 / 中立类别查表恒为空（`crates/w3-core/src/gameplay.rs:1037-1060`），真值由运行时注入承接。锚：`WC3-MELEE-RULES.md:502`；`docs/references/UPSTREAM.md` 矩阵 T4。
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

- 本 change 属玩法 change（proposal / design 引用 S1、R12.7 / R12.2 / R7.6 / R11.1 / R11.4 / R12.4 / R13.6），但当前仅成文、未实施，**尚未触及** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量；依据 `openspec/config.yaml:72`，`tasks.md` 已列「规则文档同步核对」任务，apply 收尾时需同步附录「规则 → 实现覆盖对照」R12（当前「部分落地」）/ R7 / R13 对应行末列实现状态与 §15 变更记录。
- 不改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 对 `status: approved` 的玩法 change 校验本小节存在且非空，语义真实性由 `critic` 复核；CPU 回归 / VM 门禁 MUST NOT 冒充「规则已完整实现 / 已人工验收」。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，design 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵与 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` 的 tasks 规则只约束「新建 / 编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 3855dbb89ba4d0ba7172321061a71ec3924fe0378df0ca31bebaa38c3d9ec410
- approved_by: 用户 2026-12-20 本会话指令「已推送。现在新建M6的change」（非仓库文件，由人工核对）
- date: 2026-12-20
- reason: 用户 2026-12-20 明确指令新建 M6 change，属**人对规格放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding`、`m3-four-factions-fog-authority`、`m4-ability-effect-layer`、`m5-world-content` 的「用户指令作为批准」处理一致），非 pending、非 self-approve、不再向人请求批准。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m6-jass-vm-ai` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。
