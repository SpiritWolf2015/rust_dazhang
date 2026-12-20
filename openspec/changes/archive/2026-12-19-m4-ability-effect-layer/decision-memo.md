# 决策纪要 — `m4-ability-effect-layer`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M4 定义与依赖：能力 / 效果层全量（效果组合、技能点 / 等级 / 学习 / 升级、buff / 冷却 / 区域 / 召唤 / 链式 / 被动、R5 克制与空中 / 高地 / 溅射真值消费），依赖 M1、M3；验收为四族技能全量 CPU 回归 + 反向验证 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M4 行；归档 `2026-12-19-m1-fnv-ability-catalog`、`2026-12-19-m3-four-factions-fog-authority` |
| C2 | 四族技能清单真值走运行时本机合法导出表 FNV 空间派生、不入库、不冻结原版真值；M1 已确立按 `DefId` FNV 派生注入 `FrozenDefinitions` | `docs/references/WC3-MELEE-RULES.md` §0.1 方案 B 口径、§14；`openspec/specs/ability-system/spec.md:10`；归档 `2026-12-19-m1-fnv-ability-catalog/decision-memo.md`；ADR 0001 路径 A / ADR 0004 |
| C3 | 道具 abilList / 效果 MUST 走既有 `EffectDef` 组合，MUST NOT 直接执行任意 JASS 技能；完整 JASS VM / 触发器归 M6、不借本 change 提前引入 | `docs/references/WC3-MELEE-RULES.md:184`（R7.6 边界）；`openspec/specs/ability-system/spec.md:56`；里程碑 §8 M6 行；ADR 0003 |
| C4 | 现有能力层结构已落地：`EffectKind` 13 类原语、`BehaviorCatalog` 注册表、`AbilitySystemState` 权威运行态与四处同步、技能清单派生；M4 是承接与全量化，不是重做内核 | `crates/w3-core/src/gameplay.rs:301`、`crates/w3-core/src/ability_system.rs:497,769,1084`；`openspec/specs/ability-system/spec.md:24,33,65,79,133` |
| C5 | 新增权威状态字段 MUST 走 ADR 0002 全套（四处同步 + 三版本号 bump + 旧版本拒绝 + golden hash 重取 + `determinism` 全绿 + 反向验证） | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` §5-8；归档 `2026-12-19-m3-four-factions-fog-authority/decision-memo.md` v23 复核记录；里程碑 §5 全程约束 |
| C6 | R5.3 克制矩阵 7×8 固定行列序与真值投射已由 M1 打通；R5.5 高地加成 1.0 是否纳入仍属待拍板项，MUST NOT 静默纳入 | `docs/references/WC3-MELEE-RULES.md` §15 2026-12-18 M1 第一块 / 第二块行；`openspec/specs/full-melee-mechanisms/spec.md:41`；`crates/w3-core/src/melee_mechanisms.rs` |
| C7 | 规格门由人拍板；「用户指令作为批准」先例允许把明确实施 / 执行指令回填为 `status: approved` + 四件套指纹，不 self-approve、不拿沉默当授权 | `tools/scripts/verify_all.py:207-252`；`openspec/decision-memo.template.md:14`；归档 `2026-12-19-m2-orders-behaviors-pathfinding/decision-memo.md`「## 规格门」、归档 `2026-12-19-m3-four-factions-fog-authority/decision-memo.md`「## 规格门」 |

## 拍板决策（含被否备选与理由）

- **P1 效果组合走既有 `BehaviorCatalog` 注册表 + `EffectDef` 组合结算，不新造第二套行为运行时**。锚：C3 / C4、`openspec/specs/ability-system/spec.md:33`（OCP 注册表与四处同步）、里程碑 §8 M4 行「`abilitybuilder` + `abilities` 量级语义」。被否：另立一套效果 VM / 触发器 —— 与 R7.6 边界冲突且归 M6；把行为原语散落成 `if kind == ...` 分支 —— 违反 OCP 与既有注册表口径。
- **P2 四族技能全量走运行时导出定义承接 + 四族技能全量 CPU 判据，不做能力 / 效果层以外的世界内容或 AI 行为原语**。锚：C1 / C2、里程碑 §8 M4 / M5 / M6 行。被否：编译期冻结四族技能真值表入库 —— 违反 ADR 0001；只做既有两族 —— S3 要求四族功能做完。
- **P3 若实施期确需新增权威字段，按 ADR 0002 全套同步与三版本号 bump 处置，不预设 bump 目标值与 golden hash 新值**。锚：C5、M3 v23 全套先例（`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 22→23、旧 v22 明确拒绝、`final_hash=0xa5d7b3a7732ded86` 两次实跑重取）。被否：沿用当前 23 不 bump —— 新增权威字段会让旧快照 / 回放静默进入新权威流；预先写死 bump 值 / golden hash —— 无实跑证据。
- **P4 成文（planning）与 apply 分离**：用户 2026-12-19「新建change执行M4」指令放行本 change 的规格与实施方向，按 C7 先例回填规格门 `status: approved`；本次按 `openspec-propose` 规划边界只产出四件套与决策纪要，实施须由用户显式启动 apply 工作流。锚：用户同日指令；归档 M3 成文期 P3 与 M2 成文期 P4 的「成文后由用户指令进入 apply」先例。

## 被否方向台账

- **R1 本 change 接通完整 JASS VM / 触发器、AI 六类行为或世界内容余项** → 分别归 M5 / M6（里程碑 §8 M5 / M6 行）；若里程碑范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体、扩展 `WorldView` / `EntityView` 或改命令排序键** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。
- **R3 把 R5.5 高地加成 / 待拍板数值真值静默纳入** → 违反 §14 第 2 条「先标 `[待核]`、由用户拍板后修订」，不静默改规则。

## 待确认项（如实标注，不冒充已拍板）

- 三版本号具体 bump 目标值、golden hash 新值 → 实施期按 ADR 0002 全套实跑重取并如实登记：新增 `ability_effect` 顶层权威字段后 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 23→24；v24 golden hash `final_hash=0x04767bcef9797bc6`（41 行 / 1371 字节、整份文本 sha256 `5fbbc394af4f9c91d331b9334478ed81420803c48c03a37d76c855e1a9394c99`），`cargo run -q -p w3-core --example golden_hash` 连跑两次 `diff` 无差异、不沿用 v23 值 `0xa5d7b3a7732ded86`；记录见 `crates/w3-core/examples/golden_hash.rs` 与 `docs/decisions/0002-determinism.md` v24 复核记录。
- 效果组合 / 技能升级链 / R5 真值消费的具体字段名与 `[待核]` 数值口径 → 实施期按运行时本机合法导出表与既有分层查表承接，不冻结原版真值、不入库；无导出数据的夹具保持合成中性并如实标注。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为实施期取值 / 制度性事项，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（proposal / design 引用 S3 / R5 / R6 / R7.6 / R1 / R12.4 / R13.6），apply 收尾**需要同步且已同步** `docs/references/WC3-MELEE-RULES.md`：附录「规则 → 实现覆盖对照」R5 / R6 两行末列实现状态已按本轮实装与 CPU 回归就地更新，§15 变更记录追加 2026-12-19 M4 收尾行；`openspec validate --specs` 通过。
- 未改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / §13.7 现状 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 在 `status: approved` 下校验本小节存在且非空，CPU 回归与 VM 门禁不冒充「规则已完整实现 / 已人工验收」：数值仍合成中性 `[待核]`、运行时读本机合法导出数据、不入库，R5.5 高地加成 / R3.5 / R11.3 / R12.5 等待拍板项未静默纳入，完整 JASS VM / 触发器与 AI 六类行为归 M6、世界内容余项归 M5。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，design 的「## 参考项目对照」复用 `docs/references/UPSTREAM.md` 矩阵与 `WC3-MELEE-RULES.md` 附录「参考项目佐证锚」的既有已核锚，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: dc386ff38e4605093c0eed00f000d915ceb6df18edb2579793900d7946d1503a
- approved_by: 用户 2026-12-19 本会话指令「新建change执行M4」（非仓库文件，由人工核对）
- date: 2026-12-19
- reason: 用户 2026-12-19 明确指令执行 M4，属**人对规格与实施放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding`、`2026-12-19-m3-four-factions-fog-authority` 的「用户指令作为批准」处理一致），非 pending、非 self-approve。用户拍板的是放行、不是逐条技术细节确认；按 `openspec-propose` 规划边界本轮只产出四件套，`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m4-ability-effect-layer` 在四件套成文并 `openspec validate` 通过后取、`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。

## 验证记录（apply 收尾）

- **门禁分工**：`cargo build` / `cargo test` / `cargo fmt` 一律在 Debian13 VM 内执行（用户 2026-12-15 约束）；改动用纯 tar 同步回本机提交，远端同步 / CI 双平台 / 真窗口人工验收归人工、不标通过（`CODEBUDDY.md §10`）。VM 已删除 `.git`，故 `verify_all.py` 中依赖 `git ls-files` / `git log` 的 encoding / source conventions / commit messages / asset scan 与其后的 porting docs / decision memo / spec gate / rule doc sync 在 VM 不可执行；这些只读检查在本机全绿（942 文本文件 / 321 Rust 文件 / 1 提交 / asset scan OK / porting docs 29 项自测 OK / decision memo OK / spec gate OK / rule doc sync OK / code budget OK），VM 侧 `cargo fmt --all -- --check`、`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`openspec validate` 全绿（CI 同版 rustc/rustfmt 1.100.1 / openspec 2.3.0）。CI 双平台重跑仍归人工、未标通过。
- **确定性验收**：`cargo test -p w3-core --test determinism -- --nocapture` 35 项全绿；`cargo test --workspace --no-fail-fast` 全量通过；`cargo fmt --all` 格式化后 `--check` 通过。新增 `ability_effect_full_roster`（4 项）/ `reverse_validation_ability_effect`（5 项）CPU 回归；分层哈希链基线按 v24 新实现重取为 `0xa01a4f706c38086f`（不沿用 v23 值 `0xe4beaa4d282a04cf`）。
- **golden hash v24**：`cargo run -q -p w3-core --example golden_hash` 连跑两次、`diff` 无差异，`frames=40 final_hash=0x04767bcef9797bc6 schema=golden-hash/1`，41 行 / 1371 字节、sha256 `5fbbc394af4f9c91d331b9334478ed81420803c48c03a37d76c855e1a9394c99`；按新实现重取、不沿用 v23 值 `0xa5d7b3a7732ded86`，记录见 `crates/w3-core/examples/golden_hash.rs` 与 ADR 0002 v24 复核记录。Windows / Debian 双平台逐字节比对与 macOS / ARM64 / 其它 rustc 仍「待人工 / 待 VM」、不声称全平台达成。
- **形态② A-B 对照（`CODEBUDDY.md §5`）**：VM 内两组独立改坏验红 + 逐字节恢复验绿，完整输出 `/tmp/m4-ab.log` / `/tmp/m4-ab2.log`（VM 侧留档），结论 `RESTORE_BYTE_EXACT_OK`：
  1. 去掉 `settle_composition()` 的稳定效果码序排序 → `reverse_validation_ability_effect::unstable_composition_order_counterexample_is_detected` `FAILED`（`reason=stable_code_order`）；逐字节恢复后 `ability_effect_full_roster` 4 项 + `reverse_validation_ability_effect` 5 项全绿。
  2. 短路 `compute_state_hash()` 链尾的 `self.ability_effect.hash` → `gameplay_architecture_reverse_validation::reverse_validation_omitted_hash_field_formal_passes_the_same_assertion` `FAILED`（`reason=layered_hash_chain_baseline`，`left=16482798934585640143` / `right=11536620739733489775`）；逐字节恢复后 8 项全绿。
  另有形态①测试内反例元断言（漏接哈希字段、诊断名恒真、组合序列不稳定顺序、升级链漏接、旧版本冒充通过）防恒真，见 `crates/w3-core/tests/reverse_validation_ability_effect.rs`。
- **规格门与指纹**：`python tools/scripts/verify_all.py --fingerprint m4-ability-effect-layer` → `dc386ff38e4605093c0eed00f000d915ceb6df18edb2579793900d7946d1503a`，与本节回填一致；`openspec validate m4-ability-effect-layer` → `Change 'm4-ability-effect-layer' is valid`，`openspec validate --all` → 51 passed / 0 failed（归档合并前）；四件套未再改动、`tasks.md` 复选框勾选不改变归一化后的四件套指纹，规格保持锁定、未触发重走规格门。
- **critic 代码门**：本轮 apply 完成后由只读 `critic` 全清单复核，结论「有条件通过」——技术层（四处同步、哈希与诊断顺序、三版本号与全仓硬断言、旧版本拒绝、零资产、四件套指纹锁定）无阻塞提交的正确性 / 确定性 / 合规缺陷；内容层 2 项 blocker 已订正：B1 `crates/w3-core/src/snapshot.rs` 版本注释段 6 处 v23 / v24 历史沿革叙述就地恢复（含「旧 v23 及更早拒绝」「不沿用 v23 基线」「M3 由 v23 引入」）、B2 本条预写结论改写为据报告如实登记。residual（不阻塞提交）：存量 reason 串带旧版本字样与 `openspec/config.yaml`「SNAPSHOT_VERSION（当前 12）」漂移（不据本 change 订正）、`UpgradeChainRecord.hero` pub 字段 rustdoc 已补、A-B 完整命令输出仅在 VM `/tmp/m4-ab.log` / `/tmp/m4-ab2.log` 但失败项 / `reason=` / 左右值摘要已内嵌本纪要、部分 Scenario 的可执行判据复用既有测试。`critic` 按约束未执行 cargo / 门禁实跑，仅只读静态核查（`git diff --check` + 编码 / 换行 / 缩进 + 指纹实算 + 调用链 grep）；VM 门禁结论按本纪要登记如实转述、不代签。
- **人工清单（未执行 / 不标通过）**：CI 双平台 `verify_all.py`（ubuntu-latest / windows-latest）、Windows 与 Debian 双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性验证、真窗口 8.x 人工清单一律「待人工 / 待 VM」；远端同步由人工执行。
