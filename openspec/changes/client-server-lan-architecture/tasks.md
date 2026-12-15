# Tasks

## 1. 服务器角色与生命周期（`net-owner` 单一 owner）

- [x] 1.1 在 `crates/w3-relay/src/melee.rs` 的 `MeleeRelay` 上落会话令牌式席位授权：`sessionToken` 语义绑定授权席位、未授权 / 重复 `join` / 满员后新端以英文结构化原因显式失败；以 `cargo test -p w3-relay` 新增生命周期用例断言席位表不被额外端挤入、`start` 前无运行期帧批广播
- [x] 1.2 落 `join` / `start` 生命周期（`joinGame` 计数 → `startGame`）：计数达到配置的预期真人数才允许 `start`，`start` 前不广播帧批；以 `cargo test -p w3-relay` 断言 `start` 前后阶段迁移与既有 `MeleePhase` / 帧 0 门语义不退化
- [x] 1.3 落服务器侧按帧收集各端输入与广播冻结帧批、`currentTurnTick` 式节奏计数：复用既有 `stabilize`（`melee.rs:89-90`）、`current_frame`（`:113`）、帧窗口（`:411-425`）、`broadcast_frame`（`:533-550`）；以 `cargo test -p w3-relay` 断言广播帧批只含输入命令、不含游戏状态、服务器不成为第二状态所有者
- [x] 1.4 落有序 UDP / 缺口重传语义（沿用 `crates/w3-net/src/reliable.rs:1-3` 逻辑 tick 驱动重传，不读墙钟）；以 `cargo test -p w3-net` 断言丢包 / 乱序 / 等同重传幂等、缺口补发不改变帧序
- [x] 1.5 在 `crates/w3-net/src/frame.rs:185` 的 `FrameScheduler` 与 `crates/w3-net/src/session.rs:45` 的 `ClientSession` 承接 `GameTurnManager` / `QueuedMessage` 的「按帧 / turn 排队、本地追到才放行」语义；以 `cargo test -p w3-net` 断言 `pop_ready()` 只按连续整数帧放行、重放不重复执行，`crates/w3-client/src/net_driver.rs:57` 的 `NetSessionDriver` 继续 `pop_ready()` → `apply_frame`、`git diff -- crates/w3-client/` 为空
- [x] 1.6 复核全部改动落在 `W3N1` 25B 头 + protobuf payload（v19）与 `MeleeRelay` / `FrameAssembler` / `stabilize` / `broadcast_frame` 编排内：以 `cargo test -p w3-net` / `cargo test -p w3-relay` 与帧头字节布局逐字节对照验证不另立线格式、不引 Java / LibGDX / Netty、`Cargo.lock` 零改动

## 2. 参考缺口与文档契约核对

- [x] 2.1 按 `design.md`「## 参考项目对照」逐条复核 T4 主 / T1·T6 不变 / T3·T5 交叉 / T2·T7 排除的借鉴 / 不借鉴（含许可证理由）与可核验锚；以只读复核记录验证 Warsmash 锚一律 `[待核]`「本地 HEAD 实测、固定提交行号未复核」、多 HEAD 口径差（`1452b9f4` / 194、`53038a9f` / 197、`d5798320` / 198、`686554b6`）不写死任一为已核、参考结论有缺口时回到用户拍板不臆造
- [x] 2.2 复核 6 条参考缺口（Warsmash 是否完全不跑模拟、`sessionToken` 与 `net.warsmash.uberserver.*` 大厅边界、`turnActions` 与 `FrameScheduler` 一一映射、`[取舍]` 翻转订正、行号漂移与多 HEAD 口径差、上游无「专用 client-server 服务器生命周期组织」答案）如实登记于 `decision-memo.md`「## 待确认项」；以逐条对照报告验证「该形态由用户 2026-12-14 拍板、不作上游结论」
- [x] 2.3 复核复用声明：`docs/porting/warsmash/details/04-联机与帧同步组织.md`（368 行 / 7 张 mermaid）与 `docs/porting/comparison/01-联机实现对照.md`（354 行 / 6 张 mermaid）为已落盘逐锚结论、本轮标明复用不冒充新产出；以 `git diff -- docs/` 为空验证本轮 `spec-steward` 未写 `docs/`
- [x] 2.4 复核非玩法 change 豁免口径：`proposal.md` / `design.md` / `specs` / `tasks` 通篇不引 `WC3-MELEE-RULES.md` 的规则编号与 1.0 范围编号、不改规则文档、`decision-memo.md`「## 规则文档同步」写「不适用 + 依据」（`openspec/config.yaml:71` / `verify_all.py::rule_doc_sync_check()` 非玩法 change 豁免）；以 `python tools/scripts/verify_all.py --fingerprint client-server-lan-architecture` 与文本检索验证
- [x] 2.5 复核单一 owner 与可写范围：以 `git diff --stat` 验证仅 `openspec/` 有成文期文件、`crates/` / `docs/` / `tools/` / `.github/` / `CODEBUDDY.md` 零改动，且无 archive / commit / push 动作

## 3. 回归 / 反向验证（改坏验红）/ 确定性门禁

- [x] 3.1 为服务器角色与生命周期、按帧收集广播、客户端排队语义新增 CPU 回归（覆盖 `specs/lockstep-networking/spec.md` 的每条 `#### Scenario:`）；以 `cargo test -p w3-net` / `cargo test -p w3-relay` / `cargo test --workspace` 全绿与逐帧哈希一致、`first_difference()` 为 `None` 验证
- [x] 3.2 按 `CODEBUDDY.md §5` 做**反向验证（改坏验红）**：四类缺陷态 —— ①「服务器下发状态 / 跑权威模拟」、②「`FrameScheduler` 引入 delta / 墙钟」、③「命令排序被服务器到达顺序覆盖」、④「`W3N1` 头被改写」—— 真经生产路径注入（非夹具旁支），先保留缺陷态失败输出、修复后通过输出；以测试内反例元断言防恒真 + A-B 对照留档 `target/`（不入库），无法构造缺陷态的 MUST 在 `design.md` 登记理由与替代证据
- [x] 3.3 重跑 `cargo test -p w3-core --test determinism -- --nocapture` 作**零改动基线**，并核对 `git diff -- crates/w3-core/` 为空；以命令输出与 diff 空验证 ADR 0002 六项契约、`w3-core` 零依赖零上层依赖、稳定排序、FNV-1a 状态哈希零改动
- [x] 3.4 核对零新增权威状态字段（故无需扩展哈希 / 由 `SNAPSHOT_VERSION` 定义的快照 / `first_difference()`）、`PROTOCOL_VERSION` 不 bump、`SNAPSHOT_VERSION` / `SIM_VERSION` / `REPLAY_VERSION` 不联动变化；以常量文本比对与哈希字段集合断言验证，零改动结论若翻转 MUST 按 `CODEBUDDY.md §8` 同步回查四件套并重走规格门
- [x] 3.5 逐帧校验比对、旧 / 新版本双向可诊断拒绝、AI 各端 `run_ai` 重算与决策不进联机命令帧流不退化；以 `cargo test -p w3-net` / `cargo test -p w3-relay` 既有回归全绿与 `git diff -- crates/w3-core/` 为空验证
- [x] 3.6 golden hash 据实登记（预期不变但不得声称必然不变）、**不据本 change 声称跨平台确定性有新验证**（macOS / ARM64 / 其它 rustc 仍待验证）；以 `cargo test -p w3-core --test determinism -- --nocapture` 与 `examples/golden_hash` 实跑输出回填 `decision-memo.md`「## 待确认项」，不预设结论
- [x] 3.7 复跑 `cargo fmt --all -- --check` / `python tools/scripts/check_encoding.py` / `python tools/scripts/check_source_conventions.py` / `python tools/scripts/check_code_budget.py`；以各命令英文输出全绿、UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格验证
- [x] 3.8 如实记录 `python tools/scripts/verify_all.py --fingerprint client-server-lan-architecture` 指纹、并复跑全量 `python tools/scripts/verify_all.py`：因 `status: pending` 在 `spec_gate_check()` 报 `invalid spec gate status 'pending'` 属**预期 fail-closed**，如实标注不绕过、不改门禁、不回填批准

## 4. 移植文档同步（订正段）/ 规格门 / 代码门 / 本地中文提交

- [x] 4.1 按 `rules.tasks` 声明移植文档契约：本次待回写文档类别为 `docs/porting/comparison/` 横向对照的「订正」段，front matter 四字段（`status` / `owner: port-doc-syncer` / `token` / `updated`）、最近 `docs/porting/00-索引.md` 的登记位置、以及 `python tools/scripts/check_porting_docs.py` 验证步骤；以契约清单与 `docs/porting/00-索引.md:66`「只增不覆盖、不重编号」逐项核对
- [x] 4.2 tasks 全部勾选后、归档前由 `port-doc-syncer` 按上游 token `warsmash` / `comparison` 完成文档同步：只新增「订正」段登记 `docs/porting/comparison/01-联机实现对照.md:23,31` 的 `[取舍]` 方向翻转，**不改原结论与旧锚、不重编号**，并回写 details 条目 / 最近索引 / 对照表；以 `git diff` 只增不改、复跑 `python tools/scripts/check_porting_docs.py` 与 `python tools/scripts/check_encoding.py` 全绿验证，并把「## 移植文档同步」结论如实回填 `decision-memo.md`
- [x] 4.3 规格门：`critic` 按清单第 7 / 10 / 12 / 15 项出报告后**由人拍板**；拍板前 `status: pending` 不变、AI 不 self-approve、不回填 `fingerprint` / `approved_by` / `date`，四件套指纹由 `--fingerprint` 如实登记；以 `decision-memo.md`「## 规格门」小节与 `critics` 报告核对
- [x] 4.4 代码门：由 `critic` 按全清单审查（确定性、所有权、许可证、编码、资产入库、参考对照、四件套一致性、反向验证）；以代码门报告与 `cargo fmt --all -- --check` 复跑验证，residual 如实登记、不冒充已解决
- [x] 4.5 本地中文提交：Conventional Commits 英文 type 前缀 + 中文描述首行 ≤ 72 字符，一个改动一个 commit；以 `python tools/scripts/check_commit_messages.py` 与 `git show --stat` 验证（本轮成文期不执行提交）
- [ ] 4.6 人工 push 后由 CI 在 Windows / Linux 双平台跑同一 `python tools/scripts/verify_all.py` 入口；以 CI 结果核对，不冒充 CI 通过（远端同步属人工独占，`CODEBUDDY.md §4 / §10`）
- [x] 4.7 归档前按 `CODEBUDDY.md §8` 回查四件套一致性（proposal 的 Scope ↔ `specs` 的 `#### Scenario:` ↔ design 的 alternatives /「## 参考项目对照」↔ tasks 步骤互不打架），并如实登记 delta 合并去向（仅 `lockstep-networking` 的 `## ADDED Requirements`）、未勾任务原因与主 `openspec/specs/` 是否变化；以 `openspec validate client-server-lan-architecture --strict` 通过验证

## 5. 真窗口人工验收（待人工 / 不标通过）

- [ ] 5.1 真窗口一局 1v1 Melee 联机：验证 `sessionToken` 授权席位、`join` / `start` 生命周期、`start` 前无帧批广播；**待人工 / 不标通过**
- [ ] 5.2 真窗口按帧收集广播与丢包 / 乱序 / 缺口重传：验证帧批只含输入命令、逐帧哈希一致、无首差异；**待人工 / 不标通过**
- [ ] 5.3 真窗口客户端排队语义：验证 `pop_ready()` → `apply_frame` 的 30 Hz 接缝、无 delta / 墙钟补帧、断线恢复不重放；**待人工 / 不标通过**
- [ ] 5.4 真窗口 AI 席位与回放录像：验证 AI 各端 `run_ai` 重算、决策不进联机命令帧流、快照 / 回放不退化；**待人工 / 不标通过**
- [ ] 5.5 真窗口验收清单逐项由人工勾选后方可归档；CPU 回归 / 离屏对照 / 门禁全绿一律不冒充真窗口已通过，**待人工 / 不标通过**
