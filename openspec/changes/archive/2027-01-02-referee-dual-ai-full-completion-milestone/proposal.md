# Proposal

## Why

用户 2027-01-01 明确拍板：按上一轮方式新建总 change 开始实现，不要停，直到做完为止；目标是 WC3 局域网房间形态「房主玩家选择裁判位，新加 2 个令人发狂的电脑进行对战，EI 地图，2 个 AI 电脑都选随机种族」，并在 VM 实跑一局。当前实测缺口：`MeleeConfig::new` 只允许 `human_count` 1|2、`roles` 只有 `[Human, Ai]` / `[Human, Human]`（`crates/w3-net/src/melee.rs:81-92`），relay `human_players=0` 显式拒绝 `invalid melee player count: value=0 expected=1|2`；`AiState.target: Option<PlayerId>` 是「零或一个 AI 目标」承重设计（`crates/w3-core/src/gameplay.rs:1820-1838`）；`ROOM_SLOTS=2` 且 `can_start()` 要求本席 `Open`（`crates/w3-client/src/menu/state.rs:15,820-824`）；`ObserverMode::Referees` 未接线、UI 显式标注「未接线」（`menu/ui.rs:340-353`、`melee/lan_launch.rs:299-303`）；`RoomSlot` 无难度字段（`menu/state.rs:127-134`）、菜单路径 `ai_difficulty: None`（`menu/state.rs:864`）；`Race` 只有四族、`race_code` 编 1–4（`menu/session.rs:351-368`）。业务规则 `R12.7` / `R12.5` / `R12.2` / `R12.4` / `R10.5`，1.0 范围 `S1`；ADR 0002 / 0004 / 0005；`docs/references/UPSTREAM.md` 矩阵 T1 / T4 / T5 / T6 / T7 与「参考优先级」。阶段由既有 M6 之后的联机房间收口承接，不新增里程碑编号。

## What Changes

- **本 change 只做总纲**：定义剩余功能分解、十个子 change 序列、每批验收判据、总 change 归档条件与进度跟踪口径；MUST NOT 以总 change 自身一条回归冒充功能已完整实现（沿用上一轮伞 change 方法）。
- **子 change 序列**（逐个新建 / 实施 / 归档）：
  1. `melee-zero-human-config`：`MeleeConfig::new(0)` → `[Ai, Ai]`、`ai_targets()` 有序多目标、`digest_input` / `parse_welcome_melee` / `ReadyClaim` / `validate` 同源校验。
  2. `ai-multi-target-authority`：`AiState` 多目标权威态、四处同步（哈希 / 快照 / 恢复 / `first_difference()`）、三版本号 29→30 全套、golden hash 重取与反向验证改坏验红。
  3. `computer-slot-difficulty`：房间槽位增三档难度、会话描述符扩码、菜单路径折进 `LaunchConfig.ai_difficulty`。
  4. `random-race-derivation`：`Race::Random`、`race_code=5`、按冻结 seed + 席位确定性派生实际种族（各端同源、不新增随机流）。
  5. `referee-observation`：裁判位接线（`ObserverMode::Referees`）、`can_start` 放宽、观战客户端不绑定本席 / 不提交输入、只读帧消费。
  6. `relay-zero-human-lobby`：`MeleeRelay` / `Lobby` 支持 0 真人、观战令牌与启动期限、帧 0 封存。
  7. `dual-ai-opening-batch`：双 AI 开局批两条 `SetAi`、`lan_launch` / `war3_lan` 房间路径接线。
  8. `referee-dual-ai-determinism`：裁判 + 双 AI 逐帧哈希 / 快照 / `first_difference()` / golden hash 与随机种族四族回归、形态①反例元断言。
  9. `referee-lan-ei-verification`：EI 地图房间路径实跑一局（VM 验收记录与日志证据）。
  10. `referee-milestone-closure`：三类文档同步收口与总 change 归档。
- **承重口径**：AI 决策 MUST 落在既有 `run_ai` 各端重算接缝内，MUST NOT 作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源 / 随机流；裁判客户端 MUST NOT 占权威席或反写权威状态；新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 四处同步并 bump 三版本号、golden hash 重取；数值真值 `[待核]` 按 ADR 0004 运行时读本机合法导出表，不冻结编译期常量；随机种族 MUST 由冻结输入确定性派生、各端同源。
- **归档条件**：全部 10 个子 change 归档并合并主 specs、总纲 tasks 全勾、三档 / 双 AI CPU 回归与 `determinism` 全绿、EI 地图实跑一局的日志证据、`WC3-MELEE-RULES.md` 附录覆盖判定按人工拍板升级、真窗口 `8.x` 人工清单与 CI 双平台 / 双平台 golden hash 比对由人工 / VM 给结论后，才归档本总 change；AI 不代签人工验收。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`：以总纲 requirements 记录「裁判观战 + 双 AI 席位子 change 序列与进度跟踪」「总 change 归档条件与验收」两条；不改既有 requirement 正文；子 change 2 `ai-multi-target-authority` MUST 以 `## MODIFIED Requirements` 就地更新主 spec `ai-player-lockstep` 的「AI 目标 SHALL 是零或一个非中立 PlayerId」与 v18 版本号措辞为多目标 / v30，其余具体实现型 requirements 由各子 change 的 delta 提供（规格门 critic B1）。

## Impact

- 本 change 只写 `openspec/changes/referee-dual-ai-full-completion-milestone/` 四件套 + `decision-memo.md` 与后续进度勾选；不写 Rust 源码、不改主 specs 正文（由子 change 归档时合并）。
- 文档：进度登记落在 `docs/roadmap/1.0-gameplay-milestones.md` §8 与 `decision-memo.md`「验证记录」；三类文档同步结论由子 change 各自承担，总 change 收口时汇总。
- 门禁：`python tools/scripts/verify_all.py` 的 Python 部分、三个知识库门禁、决策纪要 / 规格门 / 规则文档同步 / 源码分析同步；`cargo fmt` / `cargo test` 由各子 change 在 Debian13 VM 侧执行并回传结论。
- 确定性：总纲不触碰 ADR 0002 契约；各子 change 新增权威状态字段 MUST 按 `CODEBUDDY.md §5` 同时进入状态哈希与快照并 bump 三版本号。
