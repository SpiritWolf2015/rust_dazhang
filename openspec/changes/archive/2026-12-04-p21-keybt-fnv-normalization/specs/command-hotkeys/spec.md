# Spec Delta

## ADDED Requirements

### Requirement: 物理键 B/T 与 HUD 兼容动作归一到命令卡 Hotkey 键表

系统 SHALL 把 `KeyB` / `KeyT` 物理键与 HUD 兼容 `CommandAction::Build` / `Train` 动作一律归一为 `InputAction::Hotkey('b')` / `Hotkey('t')`，经当前卡「键 → action」表翻译；生产可玩链路 MUST NOT 再直接产生 `InputAction::Build` / `Train`。A 组夹具变体可保留但 MUST NOT 被可玩入口产生（R13.2 / R13.3 / R13.6 / R1.4）。

#### Scenario: 物理键与点击走同一翻译链（R13.2 / R13.6）

- **WHEN** FNV 单路径可玩入口下按下 `KeyB` / `KeyT`，或触发 HUD 兼容 `CommandAction::Build` / `Train`
- **THEN** 宿主产出的动作均为 `InputAction::Hotkey('b')` / `Hotkey('t')`，经 `InputState::apply` 的 `Hotkey` 分支查 `key_actions` → `apply_card_command` → `CardCommand`，与 12 格命令卡点击路径**完全相同**；`app.rs` 的四个映射点（物理键 `KeyT`/`KeyB` 与 HUD 兼容回退 `Train`/`Build`）断言不再命中 `InputAction::Train` / `Build`

#### Scenario: 未绑定字母显式不生成命令（R13.2 / R13.3）

- **WHEN** 当前卡键表无 `b` / `t` 绑定（如 `Main` 卡）时按下 `KeyB` / `KeyT`
- **THEN** `Hotkey` 分支返回空命令、不静默降级、不产任何 `Train`；`Worker` 卡的 `b` 为 `OpenBuildMenu`、`Producer` 卡的 `t` 为 `OpenTrainMenu`，子卡第二键才产 `CardCommand::TrainUnit`，符合两级 chords（R13.3）

#### Scenario: A 组夹具零退化（CODEBUDDY.md §5 / R13.6 / R13.2）

- **WHEN** `tests/interaction.rs` 与 `tests/melee_loop.rs` 直接调用 `apply_input(InputAction::Train)` / `InputAction::Build`
- **THEN** `InputAction` 枚举变体与 `input.rs` 两个分支保持既有产出、回归全绿；该入口仅作 A 组夹具，不构成第二条可玩路径

### Requirement: FNV 装配下 B/T 链路目标命中当前对局定义

系统 SHALL 保证归一后的 `b` / `t` 路径产出的训练 / 建造目标 `DefId` 全部落在当前对局注入的 `FrozenDefinitions` 键集合内，MUST NOT 使用合成整数段常量（R13.1 / R13.3 / R1.4 / ADR 0002）。

#### Scenario: 12 格目标命中注入定义（R13.1 / R13.3）

- **WHEN** `CommandCatalog::from_definitions(&defs)` 注入后经 `Hotkey('b')` 打开建造子卡、`Hotkey('t')` 打开训练子卡并选第二键
- **THEN** 每条 `CardCommand::TrainUnit { unit_def, .. }` 的 `unit_def` 均属于 `defs.units()`；`trained_def_ids()` 非空且为 `defs.units()` 键子集；建造项 `is_building: true` 进放置态、定点后才产 `GameplayCommandKind::Train`

#### Scenario: 反向验证（改坏验红，CODEBUDDY.md §5 形态① / R13.1 / R13.3）

- **WHEN** 测试内构造缺陷态把物理键映射回退为直连 `InputAction::Build`（产 `unit_def: 4` 合成段常量），经真实 `InputState::apply` 路径注入同一判据
- **THEN** 判据「目标命中当前对局定义」在缺陷态必失败、正式归一态必通过；元断言证明缺陷态目标确为外来合成段键、判据非恒真

#### Scenario: 内核零改动与确定性契约（R10.5 / R12.4 / ADR 0002）

- **WHEN** 归一链路产出命令并经既有 `submit_gameplay_command` 入队、推进若干帧
- **THEN** `w3-core` 零 diff；三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变；不新增权威状态 / 命令面 / proto tag，故**无**需进入状态哈希或 `SNAPSHOT_VERSION`（当前 17）定义的快照的新字段；纯表现层输入映射 MUST NOT 进哈希 / 快照 / `first_difference()`；命令排序键不变（R12.4 / ADR 0005）

### Requirement: B/T 归一不触碰 R1.4 分层可移动性过滤

系统 SHALL 保持 `b` / `t` 归一链路只产训练 / 建造 / 子菜单命令，MUST NOT 生成 `Move`；键盘 `M` / `A` 及框选含建筑时的 R1.4 分层过滤 MUST NOT 因本 change 退化（R1.4 / R13.6）。

#### Scenario: 建筑 / 资源点不响应 Move（R1.4 / R13.6）

- **WHEN** 选中集合含金矿 / 树木 / 主城 / 建筑并触发 `b` / `t` 归一链路或键盘 `M` / `A`
- **THEN** `b` / `t` 链路产出的命令面不含 `Move`；`M` / `A` 仍经 `derive_movability` / `effective_movability` / `filter_movable` 只为可移动单位生成 `Move`，建筑 MUST NOT 出现在 `Move` 目标中；既有 `command_card_fnv_tests.rs` 反向验证回归全绿
