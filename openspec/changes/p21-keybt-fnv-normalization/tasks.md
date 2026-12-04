# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）。按「组 1 归一 + CPU 回归 → 组 2 门禁 + 代码门 + 本地中文提交」顺序推进；`w3-core` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。每批自带 `CODEBUDDY.md §5` 形态①反向验证、门禁与**本地中文提交**；push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. 归一化与 CPU 回归

- [x] 1.1 把 `crates/w3-client/src/app.rs:923`（`KeyT`）/ `:932`（`KeyB`）与 `:769`（`hud::CommandAction::Train`）/ `:770`（`hud::CommandAction::Build`）四个映射点改为 `InputAction::Hotkey('t')` / `Hotkey('b')`；`InputAction::Train/Build` 枚举变体与 `input.rs:824/843` 分支**一字不改**（p20 `decision-memo.md:22` C11 A 组夹具白名单）。如实登记：`app.rs:764` 优先取 `interaction.command_hotkey`、且 `hud.rs:1457-1458` 成对写入两字段，故 HUD 兼容回退两臂（`:769`/`:770`）当前生产不可达，归一 4 处为防御性覆盖、真窗口活的旁路仅物理键 `KeyT`/`KeyB`；不据「4 处」声称 4 条都在运行时产合成段 `Train`。验证：`grep -n "InputAction::Train\|InputAction::Build" crates/w3-client/src/app.rs` 无命中；`cargo check -p w3-client --lib` exit 0；新增正向单测断言 4 个映射点归一后确产 `Hotkey('t')`/`Hotkey('b')`（不冒充运行时触达两臂）。
- [x] 1.2 新增 `crates/w3-client/src/keybt_fnv_tests.rs`（A 组 `*_tests.rs` 内联零资产 fixture）：FNV-1a 32 生成 `FrozenDefinitions` 键、注入 `CommandCatalog::from_definitions`，断言 `Hotkey('b')` 打开建造子卡、`Hotkey('t')` 打开训练子卡、第二键产出的 `CardCommand::TrainUnit { unit_def }` 全部命中 `defs.units()`、`trained_def_ids()` 非空且为键子集、建造项进放置态、双实例一致（R13.1 / R13.3 / ADR 0002）；补 D3 专属断言：`Main` 卡键表无 `b`/`t` 绑定，`Hotkey('b')`/`Hotkey('t')` 返回空命令、不静默降级、不产任何 `Train`（R13.2 / R13.3 / spec `#### Scenario: 未绑定字母显式不生成命令`）。验证：`cargo test -p w3-client --lib keybt_fnv` 全绿。
- [x] 1.3 反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）：测试内构造缺陷态把映射回退为直连 `InputAction::Build`（产 `unit_def: 4` 合成段常量），经真实 `InputState::apply` 路径注入同一判据，证明缺陷态「目标命中当前对局定义」必失败、正式归一态必通过，并加元断言证明判据非恒真、缺陷态目标确为外来合成段键。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [x] 1.4 R1.4 分层过滤不退化回归：断言 `b`/`t` 归一链路产出的命令面不含 `Move`；框选含建筑 / 资源点时键盘 `M`/`A` 仍只为可移动单位生成 `Move`（R1.4 / R13.6）；既有 `command_card_fnv_tests.rs` 反向验证全绿。验证：`cargo test -p w3-client --lib fnv_` 全绿。

## 2. 门禁、规则文档同步与代码门

- [x] 2.1 A 组组合夹具零退化：`cargo test -p w3-client --test interaction --test melee_loop --test melee_loop_stages --test command_hotkeys --test p8_hud_presentation --test fog_of_war_hud` 全绿（A 组断言只匹配 `Train { .. }` 形状、不锁具体 `unit_def`）；`cargo test -p w3-client --lib` 全绿、零 warning。验证：`fixtures_exit=0`。
- [x] 2.2 确定性与全量门禁：`cargo fmt --all` / `cargo fmt --all -- --check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `0xdefcd1bb1abd39b1`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`、`python tools/verify_all.py --fingerprint p21-keybt-fnv-normalization`（与规格门记录一致）、全量 `python tools/verify_all.py` `Verification OK`。验证：命令输出全绿，>500 字 requirement 类 WARNING 如实标注、不冒充无告警。
- [x] 2.3 **规则文档同步核对**（玩法 change 收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节回答是否需同步 `docs/references/WC3-MELEE-RULES.md`——按 §14 第 5 条给出结论；规格门预置结论为「倾向无需同步」，以本步收尾复核为准；若判需同步，仅在 R13 覆盖行末列与 §15 追加实现状态、MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号；MUST NOT 把「design 引用 `R-x.y`」冒充「规则已实现」，真窗口 8.x 人工清单仍「未执行 / 待人工」、不标通过。验证：小节非空且结论真实、`git diff -- docs/references/WC3-MELEE-RULES.md` 与结论一致。
- [x] 2.4 `critic` 代码门（全清单）复核：确定性契约、状态所有权、架构设计原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项。验证：`critic` 报告 `blocker = 0`；勾选 1.x / 2.x、追加 `decision-memo.md` 实施证据后做本地中文提交（描述中文、英文 type 前缀）。
- [ ] 2.5 完成判据与本地中文提交：`openspec validate p21-keybt-fnv-normalization --strict` 通过、`git status --short`（确认无 `local_data/` / MPQ 派生资产被跟踪）、`python tools/verify_all.py` `Verification OK`、`git log -1 --oneline` 描述为中文。验证：全绿且工作区干净；`openspec archive p21-keybt-fnv-normalization -y` 由人在 CI 通过后执行并复核主 spec `command-hotkeys` 已并列追加本 change 的 3 条 ADDED Requirements（12 条既有 + p20 1 条 + 本 change 3 条 = 16 条）。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/verify_all.py`）、真窗口人工观察 / 打完一局验收归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive p21-keybt-fnv-normalization -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 `openspec/specs/command-hotkeys/spec.md` 已并列追加 3 条 ADDED Requirements（12 + p20 1 + 本 change 3 = 16 条）。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 真窗口人工清单未执行一律如实标注「未执行 / 待人工」，不以 CPU 回归或离屏截图冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
