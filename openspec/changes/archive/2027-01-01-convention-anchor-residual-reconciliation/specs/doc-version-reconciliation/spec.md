# Spec Delta

## ADDED Requirements

### Requirement: 权威约定与 config 的版本口径与三版本号权威值一致

**本批 A1/A2 所列三处**（`CODEBUDDY.md` §5 第一条、`openspec/config.yaml:13` context 与 `:75` `rules.specs`）表达当前 `SNAPSHOT_VERSION` 的权威约定与规格上下文 SHALL 与权威定义值 **29** 一致；`CODEBUDDY.md §5` 与 `openspec/config.yaml` 的「当前 12」残留 MUST 就地订正为 29，且订正 MUST NOT bump 三版本号或改四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）。锚 `CODEBUDDY.md:52`、`openspec/config.yaml:13,75`、`crates/w3-core/src/snapshot.rs:288-289`；引用 ADR 0002 / ADR 0005 与 `CODEBUDDY.md §5 / §8`。

#### Scenario: 版本口径消费者与权威定义逐字一致

- **WHEN** 逐处核对 `CODEBUDDY.md:52` / `openspec/config.yaml:13,75` 的「当前 12」与 `crates/w3-core/src/snapshot.rs:288-289` / `crates/w3-net/src/packet.rs:141` 的权威定义值
- **THEN** 表达当前版本号的消费者字面 SHALL 订正为 29、`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 仍 29/29/29 不 bump，`HEADER_LEN=25`、四处同步、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical 线格式零改动；`CODEBUDDY.md §5` 其余硬门禁条文与 `openspec/config.yaml` 其它 context / rules 条文原样不动；验证 `python3 tools/scripts/check_encoding.py` 与 `openspec validate --specs` 通过。

#### Scenario: 规格规则的版本括号订正不新增权威状态

- **WHEN** 核对 `openspec/config.yaml:75` 的「新增权威状态必须声明进入状态哈希与由 `SNAPSHOT_VERSION` 定义的快照（当前 12）」
- **THEN** 系统 SHALL 只把括号内版本口径就地订正为 29、规则语义逐字不变；本批零新增权威运行态字段，故该 requirement MUST NOT 触发「进入状态哈希与快照」的申报（ADR 0002 §5）；golden hash 沿用 29 基线、不重取、不冒充逐字节不变也不冒充已换值。

### Requirement: 导出 schema 计数自洽与 CLI usage 完整

`docs/references/EXPORT-YAML-SCHEMA.md` SHALL 明确区分 **12 张生产必需表**（`crates/w3-export/src/export/mod.rs` 的 `REQUIRED_UNITS` 8 + `REQUIRED_MISC` 4）与 **16 条测试夹具 `REQUIRED` 口径**；`crates/w3-export/src/main.rs:336` 的 usage 文案 MUST 列出 C29 新增的 `--txt-dir`，且 MUST NOT 改 `REQUIRED_*` 生产代码、`export_tables` 契约与 `parse_args` / 冲突检查 / 导出调用路径。引用 ADR 0001 / ADR 0004 与 `CODEBUDDY.md §3 / §6`。

#### Scenario: 12 生产必需表与 16 夹具口径自洽且不改生产代码

- **WHEN** 核对 `docs/references/EXPORT-YAML-SCHEMA.md:95` 标题「12 张必需表」与 `:99-100` 表内 `Units/*.yaml` 8 张 + `Misc/*.yaml` 8 张 = 16 的不自洽表述
- **THEN** 文档 SHALL 就地给出 12 生产必需表 / 16 夹具口径的自洽表述，与 C29 critic R7「4-MPQ 产物覆盖 12 张生产必需表、16 张夹具口径未全部产出」结论登记一致；MUST NOT 改 `REQUIRED_UNITS` / `REQUIRED_MISC` 生产代码与 `export_tables` 契约、MUST NOT 新增导出数据或任何游戏资产（ADR 0001）；验证 `git ls-files` 无禁用后缀 / 导出目录、`python3 tools/scripts/verify_all.py` 的 `asset_scan()` 保持 True。

#### Scenario: usage 纯字符串补 `--txt-dir` 且不改解析路径

- **WHEN** 核对 `crates/w3-export/src/main.rs:336` 的 `Err("usage: ...")` 未列 `--txt-dir`（C29 critic R2 已登记为已知限制、交后续独立 change）
- **THEN** 系统 SHALL 就地补 1 行 `--txt-dir` usage 文案（**纯字符串**、英文错误信息口径按 `CODEBUDDY.md §3`），`:138-140,168,187,190,208` 的 `parse_args` / 冲突检查 / 导出调用路径零改动；验证 `cargo test --workspace --no-fail-fast` 与 `cargo fmt --all -- --check` 通过、`git diff -- crates/w3-export/src/main.rs` 只含该字符串。

### Requirement: 参考矩阵 checkout 路径与推导层锚可核验

`docs/references/UPSTREAM.md:15` SHALL 把五个只读参考项目的本机 checkout 路径表述刷新为可核验的真实位置，MUST 保持固定提交列一字不动；`docs/porting/**` 的 L3 推导层锚 MUST 指向 `fingerprint:` 实际所在行并保持 `check_porting_docs.py` 锚可打开性。引用 ADR 0001 与 `CODEBUDDY.md §1 / §3 / §9`。

#### Scenario: 路径刷新、固定提交列不动与漂移复核入口

- **WHEN** 实测 `C:/open_rts` 与 `/e/open_rts` 均不存在、五个项目真实 checkout 全在 `D:/gzcData/learn/projects/rust/open_rts/<name>/`，且 `docs/porting/00-索引.md:278` 写「真实 checkout 在 E 盘」亦 stale
- **THEN** 路径列 SHALL 就地刷新为 D 盘表述；推导层只就地订正 C30 段 3 行的「E 盘」→「D 盘」表述（`docs/porting/00-索引.md:278` / `docs/porting/openwar3/00-索引.md:169` / `docs/porting/reports/00-索引.md:69`）与 `decision-memo.md:65`→`:66` 的 6 处同源锚（`docs/porting/**` 中 `decision-memo.md:65` 共 9 处，其中 6 处为 C30 段同源锚、另 3 处是 archive `2026-12-26-ability-full-code-semantics/decision-memo.md:65` 不该改）；其余 61 行属历期同步段、按 `UPSTREAM.md:38` Q10 先例不追溯改写、交独立 change，**固定提交列一字不动**；本地 HEAD 漂移（`vera20k` `642df74e03` / `WarsmashModEngine` `597cf918` / `openwar3` `9eea70c3` ≠ 表内固定提交）MUST 按 `UPSTREAM.md:38` 的定性登记口径，复核入口用 `git diff --stat` / `--numstat` / `--shortstat`、不写死具体行数为已核，归 `docs-owner` 就地刷新、不动权威矩阵其它条文；固定提交 `f66d2830` 口径不变、五个参考项目仍只读不复制代码。

#### Scenario: 推导层指纹锚就地订正且结构门禁不退化

- **WHEN** 核对 `docs/porting/**` 中 C30 段的 `openspec/changes/ability-runtime-mechanism-reconciliation/decision-memo.md:65`（`:65` 为 `- status: approved`）与实际 `fingerprint:` 在 `:66`
- **THEN** 推导层锚 SHALL 就地订正为 `:66`、不改四件套 / 归档件 / §5.8.7 已订正的 C30 结论、不新增对照篇目 / 不重编号 / 不新增 mermaid 图（本批无架构 / 算法变更）；验证 `python3 tools/scripts/check_porting_docs.py` 的 `violations=0` / `Porting docs OK` 与 `python3 tools/scripts/check_encoding.py` 通过、`git diff --check -- docs/porting/` 干净。

### Requirement: 源码 / 测试注释锚与 unused import 口径

`crates/**/*.rs` 中与 C30/C31 结论不一致的注释锚、回落链口径与帧阶段号 SHALL 就地订正，两条既有 `unused import` warning MUST 删除；订正 MUST NOT 改任何代码逻辑 / 测试逻辑 / 帧序 / 阶段 11 唯一随机流提交。引用 ADR 0002 与 `CODEBUDDY.md §3 / §5`。

#### Scenario: 注释锚与帧阶段号就地订正、代码逻辑零改动

- **WHEN** 核对 `crates/w3-core/src/ability_wave_field.rs:26` 的 `world.ts:23847`（固定提交实测 `:23846-23849` 为注释、`buildingReduction` 门控在 `:23850`）与同段「逐字节回落 C14 链」历史口径，以及 `crates/w3-core/tests/ability_wave_settlement_shapes_runtime.rs:7,252` 把 `advance_gameplay_timers()` 标为「阶段 7」
- **THEN** 系统 SHALL 把前者注释锚订正为 `:23850`、回落链口径订正为 **C30 链**，后者就地订正为「阶段 8」（`crates/w3-core/src/sim_match_frame.rs:455` 为「7. 冻结本帧玩法命令并执行」、`:461` 为「8. 推进玩法运行态」）；**不动**「阶段 11 唯一随机流提交」（`:503-505`）与 `sim_match_frame.rs` 单流拓扑；`git diff` 只含注释行、中文注释口径按 `CODEBUDDY.md §3`。

#### Scenario: 两处 unused import 删除且确定性回归全绿

- **WHEN** 核对 `crates/w3-core/tests/ability_target_flags_canonical.rs:16` 的 `TargetWord` 与 `crates/w3-core/src/gameplay_tests.rs:2` 的 `crate::creep::DropSet` 两条未使用导入（critic / spec-steward residual 已登记、非失败项）
- **THEN** 系统 SHALL 删除该两行导入、不改测试逻辑，验证 `cargo test --workspace --no-fail-fast` / `cargo test -p w3-core --test determinism -- --nocapture` / `cargo fmt --all -- --check` 全绿且无新增 warning；`CODEBUDDY.md §5` 的 30 Hz 整数帧、稳定 `EntityId` 序、FNV-1a 状态哈希与 golden hash 29 基线零改动。

### Requirement: B 组不解锁边界与零权威状态门禁

本批 SHALL 如实登记不收敛项并交后续独立 change，MUST NOT 改 C20–C31 十二个 active change 四件套 / 主 `openspec/specs/` / 归档件；规格锁定与十二指纹 MUST 保持 `status: approved` 且 `recorded == current`。引用 ADR 0002 与 `CODEBUDDY.md §8 / §9 / §10`。

#### Scenario: 21 处锚漂移与历史残留如实登记交独立 change

- **WHEN** 核对 `critic` 结论首项的 **21 处锚漂移**（C30/C31 四件套仍引 06 篇 `:686-718` / §7 `:1197`，实际 `#### 5.8.7` 在 `:694`、`## 7.` 在 `:1391`）与 `docs/roadmap/1.0-gameplay-milestones.md` §8 / `docs/decisions/0002-determinism.md` 复核记录最新停在 C28
- **THEN** 系统 SHALL 登记为需同源就地刷新的独立 change（改四件套会触发指纹失配与规格解锁、按 `CODEBUDDY.md §8` 需重走规格门 + 人拍板），MUST NOT 静默改四件套、不写成已收敛；里程碑 §8 与 ADR 0002 复核记录不追加；归档历史快照残留（`ConcordRTS` 等）、`R1.2.2` 非正式编号、`docs/porting/**` 中「9 条 residual」与 R9 已消解的计数精度、`critic` 同源 10 行口径、Warsmash 本地 HEAD 短哈希 stale（`UPSTREAM.md:38` 的 `74c12571`）按既有登记交独立 change / 回人拍板、不追溯改归档件、不改权威规则条文。

#### Scenario: 十二指纹不解锁、成文期 pending 如实报告

- **WHEN** 核对 `python3 tools/scripts/verify_all.py` 的 `spec_gate_check()` 与 `python3 tools/scripts/verify_all.py --fingerprint <change>` 输出
- **THEN** C20–C31 十二个 active change 的 `status=approved` 且 `recorded == current` 指纹 `match=True`、主 `openspec/specs/` 与 `openspec/changes/archive/` 零变化；本 change 成文期 `status: pending` SHALL 由 `spec_gate_check()` 如实报告 `invalid spec gate status`、不冒充已通过，指纹为 `python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation` 实算 64 位 sha256、回填 `decision-memo.md`「## 规格门」`fingerprint:` 与 C5 锚。

### Requirement: 门禁验收与诚实边界

本批所有订正 SHALL 通过 VM 侧全量门禁验收，MUST 保持零新增权威状态 / 零版本 bump / 零资产 / 零新增依赖；真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对 MUST 归人工或 VM、AI 不代签。引用 ADR 0001 / ADR 0002 / ADR 0004 / ADR 0005 与 `CODEBUDDY.md §2 / §3 / §5 / §9 / §10`。

#### Scenario: 全量门禁逐项如实登记且确定性契约零改动

- **WHEN** 收尾跑 `cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`cargo fmt --all -- --check`、`python3 tools/scripts/check_encoding.py`、`check_source_conventions.py`、`check_code_budget.py`、`check_porting_docs.py`、`check_commit_messages.py`、`openspec validate convention-anchor-residual-reconciliation --strict`、`openspec validate --specs`、`python3 tools/scripts/verify_all.py`、`python3 tools/scripts/verify_all.py --fingerprint convention-anchor-residual-reconciliation`
- **THEN** 逐项如实登记结果（C32 成文期 `pending` 使 `verify_all.py` 的 `spec_gate_check()` 如实报 `invalid spec gate status`，不算回归失败），三版本号 29/29/29、四处同步、`compute_defs_hash` 布局与内容身份、ADR 0005 canonical、`sim_match_frame.rs` 单流拓扑、码表与计数、`w3-core` 分层依赖、golden hash 29 基线全部零改动；工具脚本仍跨平台 Python / Node、不写 `.ps1` / `.sh` / `.bat` / `.cmd`。

#### Scenario: HEAD 口径差与人工验收不代签

- **WHEN** 核对 VM 副本 `.git` HEAD `e8d623d` 与宿主机 HEAD `52871f3`（已推送、干净）的口径差，以及真窗口人工验收 / CI 双平台 `verify_all.py` / 双平台 golden hash 逐字节比对状态
- **THEN** 系统 SHALL 如实登记证据锚以宿主机 HEAD 为准、不冒充 VM 已提交或两种执行位置都验证过；真窗口人工验收 / CI 双平台 / 双平台 golden hash 逐字节比对一律「待人工 / 待 VM」、AI 不代签，VM 单平台结构门禁通过不冒充 CI 双平台或跨平台确定性达成；验证 `python3 tools/scripts/check_encoding.py` 与 `git diff --check -- openspec/changes/convention-anchor-residual-reconciliation/` 干净。
