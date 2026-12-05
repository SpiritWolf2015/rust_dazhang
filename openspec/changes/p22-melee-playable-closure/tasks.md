# Tasks

> 规格门批准前不得开工（`CODEBUDDY.md §8` / `openspec/config.yaml`）。按「组 1 装配层布局派生 → 组 2 可玩入口接线 → 组 3 一局闭环回归 → 组 4 门禁 / 代码门 / 本地提交」顺序推进；`w3-core` / `w3-app` / `w3-net` / `w3-relay` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变。每批自带 `CODEBUDDY.md §5` 形态①反向验证、门禁与**本地中文提交**；push / CI 双平台 / 真窗口人工验收 / 归档归人工（`CODEBUDDY.md §4`）。

## 1. 装配层布局派生模块与 CPU 回归

- [ ] 1.1 新增 `crates/w3-client/src/melee/closure_layout.rs`（装配层纯函数）：输入 `ParsedMap`（`UnitPlacement.type_id` FourCC / `owner` / `position`）+ 提交 `Spawn` 后 `RtsMatch::read_view()` 的 `EntityView` + 当前 `FrozenDefinitions`，输出 `ClosureLayout { ai_hall, ai_peasants, ai_mine, local_hall, enemy_hall, entity_defs: BTreeMap<u64, DefId> }`（键为 `EntityView.id` 的 `u64`、与 `ClientApp::with_entity_defs` 签名一致）；按 FourCC 分类（**参考** `real_map.rs:190-206` `unit_marker` 的分类方法，其不区分主城 / 农民，细分由 `ClosureLayout` 新增）+ `owner_to_player` 席位（`LOCAL_PLAYER=1`/`AI_PLAYER=2`）派生，EntityId MUST 经 `read_view()` 按冻结坐标 + owner 精确关联、MUST NOT 预测排序 / 硬编码合成开局 ID（D2 / C7）。缺必需摆放（无 AI 主城 / 无 AI 农民 / 无金矿 / 双方主城不可区分）MUST 显式报错、不静默回退（ADR 0004）。验证：`cargo check -p w3-client --lib` exit 0。
- [ ] 1.2 新增 `crates/w3-client/src/melee/closure_layout_tests.rs`（A 组 `*_tests.rs` 内联零资产 fixture，FNV-1a 32 生成定义键 + 真实结构摆放）：断言 `AiLayout` 四类实体按 FourCC + owner + `read_view()` 精确派生、`entity_defs` 落在当前对局 FNV 键集合、双实例布局一致；缺摆放显式失败（元断言：完整摆放正式态通过、判据非恒真）。验证：`cargo test -p w3-client --lib closure_layout` 全绿。
- [ ] 1.3 形态①反向验证（`CODEBUDDY.md §5`）：测试内构造缺陷态把敌方主城 / AI 农民改用合成整数段常量 ID，经同一生产装配路径注入同一判据，证明「布局实体是对局真实摆放读回的 `EntityId`」在缺陷态必失败、正式态必通过，元断言证明缺陷态 ID 不在对局实体集合内、判据非恒真。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 1.4 本批门禁与本地中文提交：`cargo fmt --all` / `--check`、`cargo test -p w3-client --lib`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`（新增文件 / 函数在阈值内），本地中文提交（英文 type 前缀）。验证：命令输出全绿、提交描述中文。

## 2. 可玩入口接 `MeleeDriver` / `AiScript` / `entity_defs` / 动态模型绑定

- [ ] 2.1 把 `crates/w3-client/examples/melee.rs:91` 的 `FixedStepClient::from_match(real.sim)` 改为 `MeleeDriver::from_real_match(inner, enemy_hall, ai_commands)`：`enemy_hall` 由 1.1 `ClosureLayout` 派生、`ai_commands` 由 `AiScript::from_definitions(real.sim.definitions(), layout.into_ai_layout(), horizon_frames)` 产出（D1 / D3）；`FixedStepClient::from_match` / `ClientApp::new` / `MeleeDriver::new` 签名行为一字不改（A 组夹具零退化）。验证：`cargo check -p w3-client --example melee` exit 0。
- [ ] 2.2 把 `ClosureLayout.entity_defs` 经 `ClientApp::with_entity_defs`（`app.rs:325`）注入表现层，动态实体模型绑定按真实摆放 `type_id` 关联 `real_map.entity_models` 键、缺键沿用既有 `default` 程序化几何回退（D2 / R10.5）；MUST NOT 进权威状态 / 哈希 / 快照。验证：`cargo check -p w3-client --example melee` exit 0、`with_entity_defs` 调用点在装配层仅一处。
- [ ] 2.3 CPU 回归补「入口接线」断言：新增 / 扩展 `*_tests.rs` 证明 `MeleeDriver` 装配后 AI 命令目标全落在同一 `FrozenDefinitions` 键集合、帧冻结四元组固定、`SetAi{false}` 单一命令源；A 组 `playable.rs` 冒烟窗口与 `tests/**` 集成夹具保持既有产出逐字节不变。验证：`cargo test -p w3-client --lib closure_` 与 A 组组合夹具全绿。
- [ ] 2.4 本批门禁与本地中文提交：`cargo fmt --all` / `--check`、`cargo test -p w3-client --lib`、`cargo check -p w3-client --example melee`、编码 / 源码约定 / 代码规模，本地中文提交。验证：命令输出全绿、提交描述中文。

## 3. 一局闭环 CPU 回归与确定性验收

- [ ] 3.1 新增 / 扩展闭环回归（零资产合成 fixture）：推进「开局布置 → 采集 → 建造 / 训练 → AI 对手行动 → 摧毁敌方主城 → 胜负结算」，断言 `resolve_victory` 产生唯一胜者与结算帧、`victory.resolved == true`、只结算一次且按稳定顺序；双实例逐帧 `compute_state_hash()` 相等、`first_difference()` 为 `None`（R11.1 / R11.4 / R12.4）。验证：`cargo test -p w3-client --lib closure_` 全绿、零 warning。
- [ ] 3.2 形态①反向验证（`CODEBUDDY.md §5`）：构造缺陷态把入口回退为通用 `FixedStepClient::from_match`、不提交 AI 外部命令脚本，经同一装配与推进路径注入同一「一局可打完」判据，证明缺陷态无 AI 命令 / 无胜负结算必失败、正式接线态必通过，元断言防恒真；改坏验红 A-B 对照留档。验证：缺陷态断言必红、修复态全绿的命令输出留档。
- [ ] 3.3 确定性 / 内核零改动复核：`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `0xdefcd1bb1abd39b1`、`git diff -- crates/w3-core crates/w3-app crates/w3-net crates/w3-relay` 为空、三版本号 17 不变（ADR 0002 / R10.5 / R12.4）。验证：命令输出全绿、diff 为空。
- [ ] 3.4 本批门禁与本地中文提交：`cargo fmt --all` / `--check`、`cargo test -p w3-client --lib`、`cargo test --workspace`（`CARGO_BUILD_JOBS=1` 串行链接）、编码 / 源码约定 / 代码规模，本地中文提交。验证：命令输出全绿；`openspec validate --all` 的 `>500 字 requirement` 类 WARNING 属**存量主 spec**（`unit-orders` / `verification-cli` 等）、与本 change delta 无关（`validate p22 --strict` 干净无 warning），如实标注、不冒充无告警（`critic` 规格门 R5）。

## 4. 全量门禁、规则文档同步、代码门与收尾

- [ ] 4.1 A 组组合夹具零退化：`cargo test -p w3-client --test interaction --test melee_loop --test melee_loop_stages --test command_hotkeys --test p8_hud_presentation --test fog_of_war_hud --test gold_mine_assembly` 全绿；`cargo test -p w3-client --lib` 全绿、零 warning。验证：`fixtures_exit=0`。
- [ ] 4.2 确定性 / 全量门禁复核：`cargo fmt --all` / `--check`、`cargo test --workspace`、`cargo test -p w3-core --test determinism` 31 passed、`cargo run -p w3-core --example golden_hash` `0xdefcd1bb1abd39b1`、`python tools/check_encoding.py`、`python tools/check_source_conventions.py`、`python tools/check_code_budget.py`、`python tools/verify_all.py --fingerprint p22-melee-playable-closure`（与规格门记录一致）、全量 `python tools/verify_all.py` `Verification OK`。验证：命令输出全绿、指纹与规格门记录一致、不触发 §8 规格解锁。
- [ ] 4.3 **规则文档同步核对**（玩法 change 收尾必填）：在 `decision-memo.md`「## 规则文档同步」小节按 §14 第 5 条回答是否需同步 `docs/references/WC3-MELEE-RULES.md`——规格门预置「倾向无需同步」，以本步收尾复核为准；复核 MUST 明确判据「可玩入口 AI 接线是否构成 R11 / R12 的**实现态增量**、需按附录三态判定在对应覆盖行末列留痕」，不以「未改条文」一律判无需同步（`critic` 规格门 R6）；若判构成增量须按 §14 第 2 条回到人拍板、注明日期与依据；若判需同步，仅在相关 R 覆盖行末列与 §15 追加「可玩入口 AI 闭环实现状态」、MUST NOT 改任何 `R-x.y` 条文 / 状态标记 / 编号、MUST NOT 把「design 引用 `R-x.y`」冒充「规则已实现」；真窗口 8.x 人工清单仍「未执行 / 待人工」、不标通过；D3 口径差按 §14 第 2 条回到人拍板、不静默改规则。验证：小节非空且结论真实、`git diff -- docs/references/WC3-MELEE-RULES.md` 与结论一致。
- [ ] 4.4 `critic` 代码门（全清单）复核：确定性契约、状态所有权、架构设计原则、许可证与资产合规、编码基线、日志语言、git 权限边界、四件套一致性、参考对照第 12 项、规则符合性第 13 项、整体调用路径（AI 命令 / `entity_defs` 全部消费者）。验证：`critic` 报告 `blocker = 0`；勾选 1.x–4.x、追加 `decision-memo.md` 实施证据后做本地中文提交（描述中文、英文 type 前缀）。
- [ ] 4.5 完成判据与本地中文提交：`openspec validate p22-melee-playable-closure --strict` 通过、`git status --short`（确认无 `local_data/` / MPQ 派生资产被跟踪）、`python tools/verify_all.py` `Verification OK`、`git log -1 --oneline` 描述为中文。验证：全绿且工作区干净；`openspec archive p22-melee-playable-closure -y` 由人在 CI 通过后执行并复核主 spec `melee-playable-closure` 已新建、3 个 modified capability 各并列追加 1 条 Requirement。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/verify_all.py`）、真窗口人工观察 / 打完一局验收归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive p22-melee-playable-closure -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 spec 与 3 个 modified capability 已追加。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重算指纹并重走规格门（重新出 `critic` 报告、由人拍板）；不得由实现方自行放行。
- 真窗口人工清单未执行一律如实标注「未执行 / 待人工」，不以 CPU 回归或离屏截图冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）；不把本地开发夹具窗口闭环冒充 1.0 联机对战（S1）验收达成。
