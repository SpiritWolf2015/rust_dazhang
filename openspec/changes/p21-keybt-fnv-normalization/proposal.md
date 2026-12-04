## Why

`p20-fnv-melee-rewrite` 代码门 `critic` 报告 residual **R1**：`crates/w3-client/src/app.rs:923`（`KeyT`）/ `:932`（`KeyB`）与 `:769-770`（HUD 兼容 `CommandAction::Train/Build`）仍直连 `InputAction::Train/Build`，在 `crates/w3-client/src/input.rs:824` / `:843` 产出 `unit_def: DEFAULT_UNIT_DEF=1` / `COMPAT_BUILD_UNIT_DEF=4` 的合成整数段 `Train`，**绕过** `CommandCatalog::from_definitions` 注入的 FNV 目录。真窗口按 B/T 时「键盘命令目标全命中对局定义」不成立，spec 契约在可玩入口被架空；p20 收尾已把该缺口如实登记为「归档 / 真窗口人工验收前须处置」的 residual，不在锁定的四件套内改行为。

`docs/references/WC3-MELEE-RULES.md` §13.7:324 早已把 `B`→`Build`、`T`→`Train` 登记为「开发夹具期自定义键位」与经典基线的差距，并写明「键位对齐与 R13.6 回归由后续独立 change 承接」；R13.2 明确 `B` 是「建造（打开建造子菜单，见 R13.3）」、R13.3 要求两级 chords、R13.6 要求「键盘与命令卡点击走同一输入翻译与命令生成处」。本 change 即该后续独立 change：把这两条物理键与 HUD 兼容动作归一到既有 `InputAction::Hotkey` 链（与 `app.rs:969-971` 的 `KeyM` 同构），消除合成段旁路。

用户 2026-12-04 会话明确指令「已推送。另起 change归一化 KeyB/KeyT」（**仓库外证据 / 人工拍板项**，见 `decision-memo.md`）。属 1.0 范围 S1（联机对战含真人 VS AI）/ S3（四族功能）的操作层细化，不做 N1–N6；规则依据 R13.1 / R13.2 / R13.3 / R13.6 / R1.4 / R10.5 / R12.4。

## What Changes

- **归一到同一输入翻译链**：`app.rs` 的 `KeyT`→`InputAction::Hotkey('t')`、`KeyB`→`InputAction::Hotkey('b')`；HUD 兼容回退 `hud::CommandAction::Train`→`Hotkey('t')`、`Build`→`Hotkey('b')`。此后按 B/T 经 `input.rs:866` `Hotkey` 分支 → `key_actions`（当前卡键表）→ `apply_card_command` → `CardCommand::TrainUnit { unit_def }`，目标来自当前对局 `CommandCatalog`（FNV 装配下为 `from_definitions`），MUST NOT 再硬编码合成段 `DefId`。
- **A 组夹具零退化**：`InputAction::Train` / `InputAction::Build` 枚举变体与 `input.rs:824` / `:843` 分支**保留不动**，供 `crates/w3-client/tests/interaction.rs`（4 处）/ `tests/melee_loop.rs:373` 直接调用；生产可玩链路不再产生这两个动作（A 组集成夹具白名单口径，非第二条可玩路径）。A 组断言只匹配 `GameplayCommandKind::Train { .. }` 形状、不锁具体 `unit_def`。
- **行为变化（规格门待拍板）**：Main 卡键表无 `b`/`t` 绑定时按 B/T 显式不生成命令（既有 `Hotkey` 契约「未绑定字母不生成命令」）；Worker 卡的 `b` 为 `OpenBuildMenu`、Producer 卡的 `t` 为 `OpenTrainMenu`，按 R13.3 两级 chords 进入子卡选具体目标。旧行为「按 B/T 直接产一个合成段 `Train`」被废除。
- **新增 CPU 回归 + 形态①反向验证**：FNV 目录注入下，B/T 归一路径产出的 `Train`（含建造放置态）目标 `DefId` 全部命中当前对局 `FrozenDefinitions`；缺陷态（回退直连 `InputAction::Build`）必失败并带元断言防退化；A 组夹具组合回归全绿。
- **零内核改动**：`w3-core` / `w3-net` / `w3-relay` / `w3-content` / `w3-render` 零改动；三版本号 17、golden hash `0xdefcd1bb1abd39b1` 不变；不新增权威状态 / 命令面 / proto tag；表现层输入映射不进状态哈希 / 快照（ADR 0002 §5 / R10.5 / R12.4）。

## Capabilities

### New Capabilities

（无。本 change 是既有键位链路的归一修正，不引入新系统行为。）

### Modified Capabilities

- `command-hotkeys`: 物理键 `B`/`T` 与 HUD 兼容 `Build`/`Train` 动作 MUST 归一到 `InputAction::Hotkey` 键表；FNV 单路径装配下该链路产出的训练 / 建造目标 MUST 落在当前对局 `FrozenDefinitions`；A 组夹具变体保留但生产链路 MUST NOT 产生。

## Impact

- 代码：`crates/w3-client/src/app.rs`（4 处映射）、新增 `crates/w3-client/src/keybt_fnv_tests.rs`（内联 A 组回归）；`input.rs` / `command_card.rs` / `hud.rs` 不改（既有 `Hotkey` 链与键表已足够）。
- 行为：真窗口 / HUD 兼容按钮按 B/T 不再直接产命令，改为按当前卡键表翻译（R13.3 两级 chords）；A 组 `apply_input(InputAction::Train/Build)` 夹具保持既有产出。
- 确定性 / 状态所有权：纯表现层输入映射，`w3-core` 零 diff、不新增权威状态、不进哈希 / 快照 / `first_difference()`（ADR 0002）；命令仍经既有 `submit_gameplay_command` 入队、按 `ExecuteFrame → PlayerId → Sequence → Arrival` 稳定排序（R13.6 / R12.4 / ADR 0005）。
- 资产 / 法律：不读取、不入库任何暴雪资产或 MPQ 派生数据（ADR 0001）；不新增依赖、`Cargo.lock` / `NOTICE.md` 不变；参考项目只读、不复制代码（ADR 0001）。
- 路线图阶段：P0–P6 已归档后的 1.0 收口 change；不改变 1.0 范围 S1–S6，不做 N1–N6。
- 关联 ADR：0001（零资产）、0002（确定性 / 只读表现层）、0004（冻结输入边界）、0005（lockstep 命令帧）。
