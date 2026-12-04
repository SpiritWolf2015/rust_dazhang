# Design

## Context

`p20-fnv-melee-rewrite` 已把可玩对局装配为单条 FNV 路径：`CommandCatalog::from_definitions(&defs)` 经 `ClientApp::with_command_catalog` 注入 `InputState`（`set_catalog`）与 `HudModel`（`with_catalog`），12 格命令卡与 `Hotkey` 键表均由当前对局 `FrozenDefinitions` 派生。但 `crates/w3-client/src/app.rs` 仍留两条**旁路**：`WindowEvent::KeyboardInput` 的 `KeyT`（`:923`）/ `KeyB`（`:932`）与 `HudInteraction::command_action` 兼容回退 `CommandAction::Train`（`:769`）/ `Build`（`:770`）直连 `InputAction::Train/Build`，在 `input.rs:824` / `:843` 产 `unit_def: DEFAULT_UNIT_DEF=1` / `COMPAT_BUILD_UNIT_DEF=4` 的合成整数段 `Train`，不经 `key_actions`，与注入目录无关（p20 代码门 `critic` residual R1）。

既有 `KeyM`（`app.rs:969-971`）已示范正确形态：物理键 → `InputAction::Hotkey('m')` → `InputState::apply`（`input.rs:866`）→ `key_actions` → `apply_card_command`。`CommandCatalog::for_race_with_targets`（`command_card.rs:249`）已把 `Worker` 卡的 `'b'` 绑 `OpenBuildMenu`、`Producer` 卡的 `'t'` 绑 `OpenTrainMenu`、子卡第二键绑 `CardCommand::TrainUnit { unit_def }`（目标由定义表 / FNV 目录派生）。故本 change 无需新增键位或命令面，只需把 4 个映射点接到既有链。

约束：`InputAction::Train/Build` 被 `tests/interaction.rs`（4 处 `apply_input`）/ `tests/melee_loop.rs:373` 直接调用，且 A 组断言只匹配 `GameplayCommandKind::Train { .. }` 形状、不锁具体 `unit_def`——枚举变体与 `input.rs` 两分支 MUST 保留（p20 `decision-memo.md:22` C11 A 组夹具零退化）。`w3-core` 零 diff 是硬红线（ADR 0002）。

## Goals / Non-Goals

**Goals:**
- 消除 FNV 单路径可玩入口里「按 B/T 产合成段 `unit_def`」的旁路，使键盘命令目标全部命中当前对局 `FrozenDefinitions`（R13.1 / R13.3）。
- 物理键与 HUD 兼容动作与 12 格命令卡点击汇入**同一**输入翻译链（D1 / R13.2 / R13.6），对齐 R13.2 的 `B`=打开建造子菜单、R13.3 两级 chords。
- A 组集成夹具逐字节不退化；新增 FNV 回归 + 形态①反向验证；`w3-core` 零改动、三版本号 17 / golden hash 不变。

**Non-Goals:**
- 不重排或改动既有相机 / 夹具键位（`WASD` / `H=Stop` / `Q` / `C` / `G`），经典 `A`/`S`/`H` 冲突键的绑定仍属 `[待核 / 待用户拍板]`（`app.rs:960-968`），本 change 不触碰。
- 不新增 / 不修改权威状态、命令面、proto tag、参考项目代码或依赖；不改 `input.rs` 的 `Hotkey` / `apply_card_command` 既有实现。
- 不接线 `AiScript::from_definitions` / `MeleeDriver::from_real_match` / 精确 `EntityId → DefId` 关联 / 动态实体模型绑定（p20 第一批边界，另属后续 change）。
- 不宣称「打完一局 1v1 Melee」已达成；真窗口人工验收仍归人工。

## Decisions

### D1 物理键 / HUD 兼容动作归一为 `InputAction::Hotkey('b')` / `Hotkey('t')`（关联 ADR 0002 §5 / R13.2 / R13.3 / R13.6）

`app.rs` 四处映射：`KeyT`→`Hotkey('t')`、`KeyB`→`Hotkey('b')`、`hud::CommandAction::Train`→`Hotkey('t')`、`hud::CommandAction::Build`→`Hotkey('b')`。此后与 `KeyM`、命令卡点击同构，经 `key_actions` → `CardCommand` → `apply_card_command`；目标 `DefId` 来自 `CommandCatalog`（FNV 单路径为 `from_definitions`）。纯表现层输入映射，不新增权威状态、不进哈希 / 快照 / `first_difference()`（R10.5 / R12.4 / ADR 0002）；命令仍经既有 `submit_gameplay_command` 入队、稳定排序键不变（ADR 0005）。对跨平台确定性：无新增浮点 / 权威状态路径，不扩大也不缩小 ADR 0002 的已验证范围。

- **备选 1（被否）**：保留 `InputAction::Train/Build`，把 `input.rs:824/843` 的 `unit_def` 改由 `self.catalog` 查表派生。否决：仍是「物理键 → 直连动作」的**第二条**真值源，与 D1「汇入同一翻译链」相悖；`catalog` 未登记该类别时须静默回退合成默认，违反「显式失败不静默降级」硬红线（`openspec/config.yaml:45`，p20 `decision-memo.md:21` C10 同源）；且两条链路的 `is_building` / 放置态语义易分叉。
- **备选 2（被否）**：在 `InputState::apply` 的 `Train/Build` 分支内转发到 `apply_card_command(CardCommand::TrainUnit{..})`。否决：把「动作枚举」与「卡命令」耦合，A 组夹具的 `Train { .. }` 形状会变（A 组零退化风险），且未解决「物理键绕过 `key_actions`」的结构问题。
- **备选 3（被否）**：删除 `KeyB`/`KeyT` 物理绑定，只留命令卡点击。否决：丢失键盘入口、§13.7 明确要求「键位对齐由后续独立 change 承接」，且 R13.2 把 `B` 列为需求基线键。

### D2 `InputAction::Train/Build` 变体保留为 A 组夹具（关联 ADR 0002 §8 / p20 `decision-memo.md:22` C11）

枚举变体与 `input.rs:824/843` 分支一字不改，供 `tests/interaction.rs` / `tests/melee_loop.rs` 直接调用；生产可玩链路（4 个映射点）不再产生它们。p20 C11 A 组白名单（`openspec/changes/p20-fnv-melee-rewrite/decision-memo.md:22`）：非 Melee 对局入口、不构成第二条可玩路径、不算残留。`DEFAULT_UNIT_DEF` / `COMPAT_BUILD_UNIT_DEF` 作为 A 组夹具默认值保留，MUST NOT 被写入 FNV 单路径的命令目标。

- **备选（被否）**：删除两个枚举变体并改写 A 组测试。否决：破坏 A 组 5 处集成夹具、违反 `CODEBUDDY.md §5` / ADR 0002 §8 验收门槛（A 组回归不退化），且无收益——生产链路已不产生它们。

### D3 行为变化经规格门由人拍板（关联 R13.2 / R13.3 / §14 第 2 条）

归一后 `Main` 卡键表无 `b`/`t` 绑定，按 B/T 显式返回空命令（既有 `Hotkey` 契约「未绑定字母显式不生成命令、`input.rs:872`」）；`Worker` 卡 `b`→`OpenBuildMenu`、`Producer` 卡 `t`→`OpenTrainMenu`，子卡第二键才产 `TrainUnit`（R13.3 两级 chords）。旧「按 B/T 直接产一个合成段 `Train`」被废除。这是**用户可观察行为变化**，MUST 在规格门由人拍板确认，AI 不 self-approve、不拿沉默当授权。

- **备选（被否）**：保持旧行为（按 B/T 直接产 `Train`，仅把 `unit_def` 换成 FNV 键）。否决：与 R13.2「`B` 打开建造子菜单」/ R13.3「两级 chords 是需求」冲突，且§13.7:324 已把该行为登记为「开发夹具期自定义键位」差距待纠正。

### D4 回归与形态①反向验证（关联 `CODEBUDDY.md §5` / ADR 0002 §8）

新增 `crates/w3-client/src/keybt_fnv_tests.rs`（A 组 `*_tests.rs` 内联 fixture、零资产）：FNV-1a 32 生成 `FrozenDefinitions` 键，经 `CommandCatalog::from_definitions` 注入 `InputState`；断言 `Hotkey('b')`/`Hotkey('t')` 链路产出的 `TrainUnit` 目标命中 `defs.units()`、建造进放置态、R1.4 不产 `Move`、双实例一致。缺陷态把映射回退为直连 `InputAction::Build`（合成段 `unit_def: 4`）经真实 `apply` 路径注入，判据必失败；元断言证明判据非恒真。A 组 `tests/interaction.rs` / `tests/melee_loop.rs` / `tests/command_hotkeys.rs` / `tests/p8_hud_presentation.rs` 组合回归不退化。

- **备选（被否）**：只做集成测试、不做改坏验红。否决：`CODEBUDDY.md §5` 要求涉及帧序 / 命令 / 状态哈希相关回归 MUST 证明缺陷态失败；本 change 虽不改 `w3-core`，但命令目标属于确定性输入链，按同一纪律执行。

## Risks / Trade-offs

- [Risk] 归一后真窗口按 B/T 在 `Main` 卡不产命令，可能被误判「键失效」 → Mitigation：proposal / spec / D3 明确登记为 R13.2 / R13.3 经典两级 chords 的预期行为，规格门由人拍板；真窗口人工观察归人工、不标通过。
- [Risk] `command_action` 兼容回退仍可能被 HUD 绘制层以 `CommandAction::Build/Train` 形式产出 → Mitigation：`app.rs:767-779` 的兼容映射**一并**归一（不只改物理键），四个映射点全部覆盖；`derive_commands` 产出的 `CommandAction` 变体本身不动（A 组夹具保留）。
- [Risk] A 组夹具被误当成第二条可玩路径 → Mitigation：D2 明确 p20 C11 的 A/B 组分类（`openspec/changes/p20-fnv-melee-rewrite/decision-memo.md:22`）；判据以「生产可玩链路（4 个映射点）不再产生 `InputAction::Train/Build`」为证，不用字面 grep 冒充。
- [Risk] 归一化把 `b`/`t` 字母与既有卡键表耦合，未来改键位字母会影响本链路 → Mitigation：键位字母仍「由定义表 / 键表记录驱动、不写死」（R13.3），`Hotkey` 分支对未绑定字母显式空命令、不静默降级。
- [Risk] 跨平台确定性被误声称达成 → Mitigation：`w3-core` 零 diff、无新增权威状态 / 浮点路径；ADR 0002 待验证项（macOS / ARM64 / 其它 rustc）不因本 change 改变。

## 参考项目对照

按 `docs/references/UPSTREAM.md:100-122`「按任务类型的强制参考矩阵」，本 change **仅命中 T5**（场景装配 / HUD / 命令卡快捷键 / 输入链；`UPSTREAM.md:110`，主参考 `godot_warcraft3` MIT）。T1 不命中（不动 `w3-core` 权威状态 / 哈希 / 快照 / 帧序）；T4 弱相关不命中（键位真值独依本项目 R13.x，`UPSTREAM.md:109` 载 Melee 动作表不在 WME 固定提交内，本 change 不解析 JASS / FDF）；T2 / T3 / T6 不命中；T7 不命中（`UPSTREAM.md:114` 明令 T5 禁引 `ConcordRTS`）。较 p20 更窄：p20 因装配 / 单位分层命中 T1 / T4 / T5 / T7，本 change 均不触及。

| 项目（许可证） | 借鉴（带锚） | 明确不借鉴（含许可证理由） |
|---|---|---|
| `godot_warcraft3`（MIT） | 12 格按选中 / 定义派生、物理键经「热键表 + 当前卡」归一到既有命令面、两级建造子菜单结构（`docs/design/game/HUD.md:19,22,41,115-119`；`docs/architecture/FEATURE_MODULE_REFACTOR.md:213,224-233`）；「数值读 Def 不写死」的数据驱动判据（`docs/design/game/BUILD_SYSTEM.md:114`、`ROADMAP.md:74-90`） | 不借鉴 Godot / GDScript 实现与 `B`/`T` 具体绑定（键位以 R13.x 为唯一权威，§13.7:324 已登记夹具差距）；原创三族单位名 / 数值（`FACTION_UNIT_ROSTERS.md:1-9`）非经典复刻、不作 WC3 事实来源；`double` 路线不采用（ADR 0002）。MIT 与 GPLv3 兼容，零复制零依赖 |
| `WarsmashModEngine`（AGPLv3） | 不取证 | 仅借语义、不复制任何 Java / LibGDX 代码；引入代码须按 ADR 0001 复核点重评（`UPSTREAM.md:53`、`LICENSE:1`） |
| `ConcordRTS`（GPL-3.0-only） | 不取证 | T5 禁引（`UPSTREAM.md:114`）；RA2/YR 专属键位 / 规则 / 数值绝不作 WC3 事实来源；README 自述「逐字节一致」不作本项目已验证事实（`ConcordRTS/README.md:30`、`UPSTREAM.md:112`） |

**参考缺口**：五个参考项目对「FNV 空间下物理键归一到命令卡键表 / 消除合成段 DefId 旁路」均无直接答案（godot 仅给结构、无 FNV / 合成段历史，余者无 HUD 键表或属禁引）。承 p20 D1：取键策略由本 change 按既有 `from_definitions` 复用、不臆造新策略，回规格门由人拍板，不冒充参考项目结论。

零代码复制、零新增依赖、零资产入库（ADR 0001）；参考项目只读（UPSTREAM.md:118-121），锚由 `reference-researcher` 只读核实（2026-12-04 会话报告）。

## Migration Plan

1. 规格门批准后按 `tasks.md` 组 1 → 组 2 顺序 apply：4 处映射归一 → 新增 FNV 回归 + 形态①反向验证 → `cargo fmt --all` / `--check` → `cargo test -p w3-client --lib` + A 组组合夹具 → `cargo test -p w3-core --test determinism`（31 passed）→ `cargo run -p w3-core --example golden_hash`（`0xdefcd1bb1abd39b1`）→ 规则文档同步核对 → `python tools/verify_all.py` → 本地中文提交。
2. 回滚：单批独立 commit，`git revert` 即可；`InputAction` 变体 / `input.rs` 分支 / A 组夹具始终保留。
3. 归档：代码门 `critic` + 人工 push / CI 双平台后由人执行 `openspec archive p21-keybt-fnv-normalization -y`；本 change 的 3 条 ADDED Requirements 并入主 spec `command-hotkeys`：主 spec 现有 12 条，p20 delta 已并列追加 1 条（13 条），本 change 再并列追加 3 条（16 条）；均不修改既有条。

## Open Questions

无**实现期** Open Question。D3 的「B/T 行为变化（Main 卡不产命令、Worker/Producer 卡走两级 chords）」与参考缺口处置**待规格门由人拍板**（当前 `status: pending`，拍板前不动代码）；口径本身（用户「另起 change 归一化 KeyB/KeyT」）已明确、不重开议题。
