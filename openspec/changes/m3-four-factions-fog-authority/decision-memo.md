# 决策纪要 — `m3-four-factions-fog-authority`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进状态哈希 / 快照、不含资产。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | M3 定义与依赖：四族完整化 + 迷雾权威化，依赖 M1、M2；验收为每族 2 开局 + 2 主力组合（U3 判据）与迷雾权威态各端逐帧哈希 / 快照一致 | `docs/roadmap/1.0-gameplay-milestones.md` §8 M3 行；归档 `2026-12-19-m1-fnv-ability-catalog`、 `2026-12-19-m2-orders-behaviors-pathfinding` |
| C2 | 用户 2026-12-18 拍板「对齐上游权威化迷雾」，R10.5 由表现层只读派生改为 `w3-core` 按玩家视角分槽的权威状态 | `docs/references/WC3-MELEE-RULES.md` §15 2026-12-18 拍板行、R10.5 / §0.3 T3；`openspec/specs/fog-of-war/spec.md:197` 口径变更登记段；`docs/decisions/0002-determinism.md` 复核记录 |
| C3 | `fog-of-war` 主 spec 既有「表现层只读派生 / MUST NOT 进权威状态 / 版本保持 7 / 内核零 diff」口径待 M3 批次 `## MODIFIED Requirements` 合并收口，历史正文不追溯改写 | `openspec/specs/fog-of-war/spec.md:4,10,97-133,135-161,197` |
| C4 | M2 已确立「新增权威状态 → 四处同步 → 三版本号 bump → 旧版本拒绝 → golden hash 重取」的先例与四处同步范式 | 归档 `2026-12-19-m2-orders-behaviors-pathfinding/decision-memo.md` 验证记录；`crates/w3-core/src/sim_match_state.rs:309,423,542,747`（v23 四处同步当前锚）；`docs/decisions/0002-determinism.md` M2 v22 / M3 v23 复核记录 |
| C5 | 四族真值走运行时本机合法导出、不入库、不冻结原版真值；M1 已确立按 `DefId` FNV 派生注入 `FrozenDefinitions` | `docs/references/WC3-MELEE-RULES.md` §0.1 技能系统口径（方案 B）、§14；`docs/references/UPSTREAM.md` 矩阵 T3 / T4；ADR 0001 / ADR 0004 |
| C6 | 新增权威状态字段 MUST 走 ADR 0002 全套（四处同步 + 三版本号 bump + golden hash 重取 + `determinism` 全绿 + 反向验证） | `CODEBUDDY.md §5`；`docs/decisions/0002-determinism.md` §5-8；里程碑 §5 全程约束 |
| C7 | 规格门由人拍板，`status: pending` 期间 `verify_all.py` 报 `invalid spec gate status` 是正确信号、不是缺陷；批准记录回填后规格锁定 | `tools/scripts/verify_all.py:207-252`；`openspec/decision-memo.template.md:14`；归档 `2026-11-15-spec-gate-fingerprint-cli/decision-memo.md:52-53` |

## 拍板决策（含被否备选与理由）

- **P1 迷雾 / 视野网格移入 `w3-core` 按玩家视角分槽的权威状态**。锚：用户 2026-12-18 经 `AskUserQuestion` 明确拍板「对齐上游权威化迷雾」（`WC3-MELEE-RULES.md` §15 拍板行 / §0.3 T3 / `openspec/specs/fog-of-war/spec.md:197`）。被否：保留 P8.5e 表现层只读派生 —— 与该拍板直接冲突；各客户端各算一套网格 —— 违反唯一状态所有者硬红线、两端哈希分歧。
- **P2 四族完整化走运行时导出定义承接 + U3 判据，不做能力 / 效果层全量或 JASS AI**。锚：里程碑 M3 行依赖 M1,M2、验收 U3 判据；M4 / M6 行分别承接能力效果层与 JASS VM。被否：编译期冻结真值表入库 —— 违反 ADR 0001；只做两族 —— S3 要求四族功能做完。
- **P3 成文后由用户指令进入 apply**。锚：用户 2026-12-19「新建M3的change」成文，同日后续指令「实施 m3-four-factions-fog-authority」进入 apply。此前 `status: pending` 的口径在成文时成立，已被该实施指令取代；规格门批准按用户指令回填（见「## 规格门」），不自填 `approved_by` / `fingerprint` 冒充人拍板、不拿沉默当授权（与归档 `2026-12-19-m2-orders-behaviors-pathfinding` 成文期 P4 同口径）。

## 被否方向台账

- **R1 本 change 接通能力 / 效果层全量或完整 JASS VM / 触发器** → 分别归 M4 / M6（`docs/roadmap/1.0-gameplay-milestones.md` §8 M4 / M6 行）；若里程碑范围调整 MUST 整体重估。
- **R2 实施期新增 `CommandKind` 命令变体或扩展 `WorldView` / `EntityView`** → 会改变线格式与四件套范围，MUST 回规格门重审；不静默扩范围。

## 待确认项（如实标注，不冒充已拍板）

- 规格门批准与四件套指纹回填 → 已由用户 2026-12-19「实施 m3-four-factions-fog-authority」指令拍板并回填（见「## 规格门」），`fingerprint` 取 `python tools/scripts/verify_all.py --fingerprint m3-four-factions-fog-authority` 实跑值。
- 三版本号具体 bump 目标值、golden hash 新值 → 实施期按 ADR 0002 全套实跑重取并如实登记：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 22→23；v23 golden hash `final_hash=0xa5d7b3a7732ded86`（41 行 / 1371 字节、整份文本 sha256 `5ce40ff977d9e5aa6db89f910bd569c72a15bc79793133a13d687c87d2210c05`），`cargo run -q -p w3-core --example golden_hash` 连跑两次 `diff` 无差异、不沿用 v22 值 `0x63c15734f9ba9643`；记录见 `crates/w3-core/examples/golden_hash.rs` 与 `docs/decisions/0002-determinism.md` v23 复核记录。
- CI 双平台 `verify_all.py` 与真窗口人工验收结论 → 按 `CODEBUDDY.md §10` 归人工或 VM，AI 不代签、不标通过；`git push` 由人工执行。本轮 Debian13 VM 侧 `python tools/scripts/verify_all.py`、`cargo test --workspace --no-fail-fast`、`cargo fmt --all -- --check` 结果见「## 验证记录」，Windows 侧 CI 双平台与真窗口人工清单仍待人工。

## 停止条件（追加阶段 / 归档前）

1. 承重约束逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（三项均为制度性 / 实施期取值，已显式登记、不阻塞成文）。
3. 不以「预设问题问完」「问了 N 轮」当收敛。

## 规则文档同步

- 本 change 属玩法 change（design 引用 S3 / R2 / R4 / R10 / R10.5），apply 收尾**需要同步且已同步** `docs/references/WC3-MELEE-RULES.md`：附录「规则 → 实现覆盖对照」R2 / R4 / R10 三行末列实现状态已按本轮实装与 CPU 回归就地更新，R10 规则要点列按 2026-12-18 拍板的 R10.5 权威态口径就地更新；§15 变更记录追加 2026-12-19 M3 收尾行；`openspec validate --specs` 通过。
- 未改任何 `R-x.y` 规则条文正文 / 状态标记 / S1–S6 与 N1–N6 范围 / §13.7 现状 / 参考项目数量（仍五个）；`rule_doc_sync_check()` 在 `status: approved` 下校验本小节存在且非空，CPU 回归与 VM 门禁不冒充「规则已完整实现 / 已人工验收」：能力 / 效果层全量归 M4、完整 JASS VM / 触发器与 AI 六类行为归 M6，R12.3 / R12.5 重连 / 中途加入 / 变速 / 多视角观战契约仍 `[待核]`、回到人拍板。

## 移植文档同步

- 本次不编辑 `docs/porting/**`：change 是玩法规格成文，复用 `docs/porting/warsmash/details/03-玩法层组织与算法.md` 与 `docs/references/UPSTREAM.md` 矩阵的既有已核 / 既有标注锚作「## 参考项目对照」依据，未产出新的考古对照报告、无新上游 token 结论需要回写。
- 未同步依据：`openspec/config.yaml` .tasks 规则只约束「新建/编辑 `docs/porting/**/*.md` 的任务」，本 change tasks 无此类任务；不跨 token 堆放、不把推导层结论写成权威事实。

## 规格门

- status: approved
- fingerprint: 7ee0c505ab344d2a12a600fba0f86996fcdd9a8ec6663c4324afa245646f8739
- approved_by: 用户 2026-12-19 本会话指令「实施 m3-four-factions-fog-authority」（非仓库文件，由人工核对）
- date: 2026-12-19
- reason: 用户 2026-12-19 明确指令实施本 change，属**人对规格与实施放行的拍板**、等价于规格门批准（与归档 `2026-12-19-m2-orders-behaviors-pathfinding` 及 `2026-11-16-runtime-entity-movability` 的「用户指令作为批准」处理一致），非 pending、非 self-approve、不再向人请求批准；成文期 P3「只成文、不进入 apply」的口径已被该实施指令取代。用户拍板的是放行、不是逐条技术细节确认；`critic` 规格门结论随该拍板采纳，**`critic` 代码门待 apply 完成后复核**。指纹真值由 `python tools/scripts/verify_all.py --fingerprint m3-four-factions-fog-authority` 在四件套成文并 `openspec validate` 通过后取，`decision-memo.md` 不在指纹纳入范围内、回填不自指死锁。
- 规格解锁与重审（2026-12-19，CI 修复）：用户同日「已推送。GitHub Action 报错…请你排查修复」指令触发对 `specs/fog-of-war/spec.md` 的规格解锁。根因是 CI 固定 `@fission-ai/openspec@1.3.1`（本机为 2.3.0），1.3.1 把 4 个 MODIFIED requirement 前置的 `> 本条标题为 P8.5e 历史口径…` 块引注解析为 requirement 正文，正文无 `SHALL` / `MUST` → `openspec validate` 变红、`verify_all.py` 在双平台 `Verification FAILED`。修复只把历史沿革注记移到含 `SHALL` / `MUST` 的正文之后（**零契约语义变化**：标题、正文、全部 `#### Scenario:` 一字未改），按 `CODEBUDDY.md §8` 回查 proposal / design / tasks 三份：三份均未触及规格范围 / 方案 / 步骤，无需改动；指纹由 `5dcb26f6…` 重取为 `7ee0c505…` 并回填本节，规格重新锁定。按「用户指令作为批准」先例由人拍板放行本次规格解锁重审，不 self-approve、不冒充重跑了 `critic` 规格门；`critic` 代码门已在本轮 apply 完成并复核（见「## 验证记录（apply 收尾）」）。

## 验证记录（apply 收尾）

- **门禁分工**：`cargo build` / `cargo test` / `cargo fmt` 一律在 Debian13 VM 内执行；改动用纯 tar 同步回本机提交，远端同步 / CI 双平台 / 真窗口人工验收归人工、不标通过（`CODEBUDDY.md §10`）。VM 已按用户要求删除 `.git`，故 `verify_all.py` 中依赖 `git ls-files` / `git log` 的 encoding / source conventions / commit messages / asset scan 与其后的 porting docs / decision memo / spec gate / rule doc sync 在 VM 不可执行；这些**只读**检查在本机全绿（932 文本文件 / 321 Rust 文件 / 1 提交 / asset scan OK / porting docs 29 项自测 OK / decision memo OK / spec gate OK / rule doc sync OK / code budget OK），VM 侧 `cargo fmt --all -- --check`、`cargo test --workspace --no-fail-fast`、`cargo test -p w3-core --test determinism -- --nocapture`、`openspec validate` 全绿。CI 双平台 `verify_all.py` 与真窗口人工验收仍「待人工」、不标通过。
- **确定性验收**：`cargo test -p w3-core --test determinism -- --nocapture` 35 项全绿；`cargo test --workspace --no-fail-fast` 全量通过（无 FAILED target）；`cargo fmt --all` 格式化后 `--check` 通过。新增 `authoritative_fog_of_war`（5 项）/ `reverse_validation_fog_of_war`（4 项）/ `faction_roster_completion`（4 项）/ `reverse_validation_faction_roster`（3 项）CPU 回归，`determinism.rs` 追加 `fog_authority_dual_instance_and_old_v22_rejection`；`fog_of_war_hud.rs` 历史口径按 `## MODIFIED Requirements` 收口后 21 项全绿，`crates/w3-render/tests/isolation.rs` 8 项隔离回归全绿。
- **golden hash v23**：`cargo run -q -p w3-core --example golden_hash` 连跑两次、`diff` 无差异，`frames=40 final_hash=0xa5d7b3a7732ded86 schema=golden-hash/1`，41 行 / 1371 字节、sha256 `5ce40ff977d9e5aa6db89f910bd569c72a15bc79793133a13d687c87d2210c05`；按新实现重取、不沿用 v22 值 `0x63c15734f9ba9643`，记录见 `crates/w3-core/examples/golden_hash.rs` 与 ADR 0002 v23 复核记录。Windows / Debian 双平台逐字节比对与 macOS / ARM64 / 其它 rustc 仍「待人工 / 待 VM」、不声称全平台达成。
- **形态② A-B 对照（`CODEBUDDY.md §5`）**：VM 内两组独立改坏验红 + 逐字节恢复验绿，完整输出 `/tmp/m3-ab.log`（VM 侧留档），结论 `RESTORE_BYTE_EXACT_OK`：
  1. 让迷雾分槽字段漏进 FNV-1a 状态哈希（`FogOfWarState::hash` 直接 return）→ `authoritative_fog_of_war` 的 `fog_state_is_four_way_synced_and_diagnosable` / `owned_projection_cannot_write_back_authoritative_state` 与 `reverse_validation_fog_of_war` 的 `missing_hash_field_counterexample_is_detected` / `unstable_reveal_order_counterexample_is_detected` 共 4 项 `FAILED`（`reason=cells_not_hashed` / `reason=degenerate_hash_differs`）；恢复后两组 `test result: ok`（5 + 4 项全绿）。
  2. 让夜间隐身漏接稳定 `EntityId` 序（`cloak_ids` 只取第一个）→ `reverse_validation_faction_roster::night_cloak_missing_stable_order_counterexample_is_detected` `FAILED`（`reason=all_cloak_ids_settled`）；逐字节恢复后 `reverse_validation_faction_roster` 3 项与 `faction_roster_completion` 4 项全绿。
  另有形态①测试内反例元断言（漏接哈希字段、诊断名恒真、揭示顺序 / 工作量退化、旧版本冒充通过、分类查表不稳定顺序、U3 判据恒真）防恒真，见两份 `reverse_validation_*.rs`；`fog_of_war_hud.rs` 的 Q9 退化态（抹掉 `Snapshot.fog_of_war` / Map Revealed 退化 / 无已探索层）逐项验红。
- **规格门与指纹**：首轮 `python tools/scripts/verify_all.py --fingerprint m3-four-factions-fog-authority` → `5dcb26f6a08fdb9ba4e467d919feceb3f9e32b8ad5d8e9c6fce2ab4325594167`；CI 修复后规格解锁重审，新指纹 `7ee0c505ab344d2a12a600fba0f86996fcdd9a8ec6663c4324afa245646f8739` 与本节回填一致。`openspec validate m3-four-factions-fog-authority` 在本机 2.3.0 与 CI 同版 1.3.1 均 → `Change 'm3-four-factions-fog-authority' is valid`，`openspec validate --all` 在 1.3.1 → 49 passed / 0 failed；`tasks.md` 复选框勾选不改变归一化后的四件套指纹。
- **CI 双平台失败与处置（如实登记、未标通过）**：人工 push `4941b7e` 后 GitHub Actions run `50499011782` 的 `verify (ubuntu-latest)` / `verify (windows-latest)` 均 `Verification FAILED`，`conventions` job 全绿。根因不是编译 / 测试 / 格式：CI 固定 `npm install -g @fission-ai/openspec@1.3.1`，该版本把 `specs/fog-of-war/spec.md` 中 4 个 MODIFIED requirement 首段的 `> 本条标题为 P8.5e 历史口径…` 块引注当作 requirement 正文，判 `must contain SHALL or MUST`；本机 openspec 2.3.0 把块引注当元数据、不报错，故本机门禁全绿而 CI 双平台同红。处置：仅把 4 处历史沿革注记移到含 `SHALL` / `MUST` 的正文之后（零契约语义变化、标题与场景一字未改），用 `npx @fission-ai/openspec@1.3.1 validate` 复现并确认 change / `--all` 均 rc=0；用 CI 同版 rustc/rustfmt 1.100.1 在 Debian13 VM 复跑 `cargo +stable fmt --all -- --check`（rc=0）与 `cargo +stable test --workspace --no-fail-fast`（rc=0），排除格式漂移与测试回归。指纹重取并回填后本机 `spec_gate_check` / `rule_doc_sync_check` / `decision_memo_check` / `check_encoding.py` 复核全绿；CI 重跑仍归人工，未标通过。
- **critic 代码门**：只读 `critic` 全清单审查结论「有条件通过」，唯一 blocker 为本纪要缺「## 验证记录（apply 收尾）」导致 A-B / 门禁证据锚悬空，已由本小节补齐；确定性四处同步、唯一状态所有者、三版本号与全仓硬断言、旧版本拒绝、编码 / 日志语言、零资产入库、规则文档同步与无扩范围等逐项核查通过。residual（不阻塞提交）：`restore_snapshot()` 未校验手工构造的 `fog_of_war` 槽形状（生产快照均由 `capture_snapshot()` 生成，R12.3 / R12.5 重连契约仍 `[待核]` 回到人拍板）、少量历史测试 reason 串仍带旧版本字样、表现层 `day_phase` / `sight_radius_raw` 等辅助函数与权威 `DayNightClock` 并存（只供测试 / 元数据消费、不参与揭示结算）、`openspec/config.yaml` 存量「SNAPSHOT_VERSION（当前 12）」漂移不据本 change 订正。
- **人工清单（未执行 / 不标通过）**：CI 双平台 `verify_all.py`（ubuntu-latest / windows-latest）、Windows 与 Debian 双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性验证、真窗口 8.x 人工清单（能选族 / 框选 / 右键只移动可移动单位 / 打完一局看 `VICTORY` / 同机双窗 / 跨机 LAN / 回放加载 / 像素与视觉对齐）一律「待人工 / 待 VM」；远端同步由人工执行。
- **CI / 本机 openspec 版本统一（2026-12-19，用户后续拍板）**：用户明确要求「CI 里的 openspec 改成和本机一样的 2.3.0」。据此把 `.github/workflows/ci.yml` 的 `npm install -g @fission-ai/openspec@1.3.1` 改为 `@2.3.0`，并同步 `README.md` / `CONTRIBUTING.md` 的前置依赖说明、`tools/scripts/dazhang.py::cmd_check` 的英文安装提示与主 spec `openspec/specs/linux-platform-backend/spec.md`「双平台统一门禁与资产扫描不变」的工具链口径（就地订正为 `openspec 2.3.0`、注明日期与依据）；归档件与 2026-11-10 的 VM 实测基线文字属历史沿革、不追溯改写。上一条登记的 1.3.1 解析器根因与注记顺序修复保留（两版 CLI 下均 valid，兼容更稳），四件套未再改动、指纹 `7ee0c505…` 保持锁定。本机 `openspec --version` = 2.3.0 与 CI 同版，`openspec validate m3-four-factions-fog-authority` / `validate --all` 本机全绿；CI 双平台重跑仍归人工、未标通过。
