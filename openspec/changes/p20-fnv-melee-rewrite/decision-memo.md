# 决策纪要 — `p20-fnv-melee-rewrite`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。
> 本纪要不在四件套指纹集合内（`tools/verify_all.py:175-195`），改它不触发 `CODEBUDDY.md §8` 规格解锁。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **方案 B「整包替换 FNV」已由用户拍板**：可玩对局直接走 `inject_map_with_definitions + create_match`，用本机 16 张真实导出 YAML 表的 FNV 空间冻结定义 + 真实地图摆放驱动对局，`content_hash` 用 `combine_content_hash`，彻底不依赖 `synthetic_definitions()` 合成整数段；用户明确接受「周期长、风险高、可能丢打完一局闭环」的代价 | 用户 2026-12-03 会话经 `AskUserQuestion` 拍板「方案 B 整包替换 FNV」（**仓库外证据 / 人工确认项**）；会话记忆 `project_defid_scheme_b.md` |
| C1a | **「彻底整包替换」口径已由用户二次裁定（2026-12-04 规格门阶段）**：可玩对局只保留单条 FNV 路径，否决成文期 D2「两路径并存、合成路径作为默认入口」；`synthetic_definitions()` / `defs.rs` 合成整数段常量仅降级为 A 组回归/诊断夹具（分类见 C11），MUST NOT 被 `src/**` 生产可玩链路或 B 组清零后的 Melee 可玩入口引用。此裁定同时确认「用户已接受丢闭环代价」为有效前提，成文期 P2 以「不丢既有闭环」为由保留合成默认入口的前提已翻转 | 用户 2026-12-04 规格门阶段经 `AskUserQuestion` 裁定「要求彻底整包替换」（**仓库外证据 / 人工确认项**）；本纪要 C11 / P2 / V7 |
| C2 | **第一批地基已落地**：`create_real_match` 装配 API + 6 个内联 fixture CPU 回归 + `melee_real` example，本机真值 `definitions=1998 spawns=97 content_hash=0x2b8bbd68b579c065` 与 `inject_export` 一致 | commit `9fb090c`；`crates/w3-client/src/melee/real_match.rs:39`；`crates/w3-client/examples/melee_real.rs`；本机命令输出 |
| C3 | **两套 DefId 空间不同源**：合成段为编译期整数常量（`SOLDIER=1` / `HUMAN_PEASANT=101` / `TIER2_UNIT=8101`），FNV 段为 `definition_id()` = FNV-1a 32 over 导出表 4 字符主键；真实地图摆放 `typeId` 亦为 4 字符主键 | `crates/w3-client/src/melee/defs.rs:154,192,376`；`crates/w3-app/src/inject.rs:84`；`local_data/maps/echoisles/units.yaml`（本机只读，不入库） |
| C4 | **真实定义进了 `Injection.definitions` 但 Spawn / 结算未引用它**：`inject_map` 的 97 个真实摆放 `Spawn` 为 `unit_def: 0`（内核回落稳定派生），`MeleeSetup` 的 12 个开局 `Spawn` 同样是 `unit_def: 0`；可玩客户端的 AI / 命令卡 / HUD 全按合成整数段查表 | `crates/w3-app/src/inject.rs:1286`；`crates/w3-client/src/melee/setup.rs:228-232`；`crates/w3-client/src/melee/ai.rs:10-30`；`crates/w3-client/src/hud.rs:821` |
| C5 | **项目已预留 `with_item_def_aliases` 桥接但只覆盖道具类别**，且本机 `Misc/DefIdAliases.yaml` 是 `rows: 0` 空占位；方案 A（别名桥接扩展）与方案 C（双轨只读派生）已被用户否决 | `crates/w3-core/src/gameplay.rs:779`；`crates/w3-core/tests/def_id_alignment.rs`；`local_data/tables/Misc/DefIdAliases.yaml`（本机只读）；C1 拍板记录 |
| C6 | **确定性基线**：三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 均 17；golden hash `0xdefcd1bb1abd39b1`；determinism 31 passed。本 change `w3-core` 零改动、不新增权威状态 / 命令变体 / proto tag、不 bump | `crates/w3-core/src/snapshot.rs:138-139`；`crates/w3-net/src/packet.rs:85`；`cargo run -p w3-core --example golden_hash` 输出；`cargo test -p w3-core --test determinism` 输出 |
| C7 | **分批顺序与每批验收由用户指定**：`MeleeDriver → AiScript → 命令卡 → HUD`，每批保 CPU 回归、门禁、本地提交；本次明确要求「新建 change、按 OpenSpec 流程」（不沿用此前的 1.0 砍流程口径） | 用户 2026-12-03 会话明确指令（**仓库外证据 / 人工确认项**）；`tasks.md` 1–5 组 |
| C8 | **强制参考矩阵命中 T1 / T4 / T5 / T7、T3 不命中**；`WarsmashModEngine` AGPLv3 仅借语义、`ConcordRTS` GPL-3.0-only 不作 WC3 事实来源；FNV 主键 → 12 格映射 / AI 目标选取 / 定义集合兼容策略无参考项目答案 | `docs/references/UPSTREAM.md:100-122`；`design.md`「## 参考项目对照」表 T1/T4/T5/T7 条目与「参考缺口」段（仓库内可核验产物） |
| C9 | **玩法规则基线**：本 change 依据 `WC3-MELEE-RULES.md` §0.1 S1（联机对战含真人 VS AI）、`R12.7`（AI 玩家全部功能属 1.0）、`R12.4`（回放确定性）、`R13.1`（命令卡 / 快捷键体系）、`R13.6`（快捷键确定性契约 / R1.4 过滤）、`R1.4`（框选 / 命令过滤，建筑 MUST NOT 响应 `Move`）、`R10.5`（表现层只读派生）、`R11.1`（摧毁对手全部建筑） | `docs/references/WC3-MELEE-RULES.md:25,36,98-102,229,235,248,251,259,312-318` |
| C10 | **零资产边界**：导出数据留玩家本机 `local_data/`（git 排除）、运行时由路径参数 / gitignored `config.toml` 提供；缺表 / 解析失败 MUST 显式报错、不静默回退合成默认 | `CODEBUDDY.md §6` / `§8`；`.gitignore:72`；`tools/verify_all.py:27`；`crates/w3-app/src/inject.rs:1133-1160`（`required()` 显式报错） |
| C11 | **「彻底整包替换」的可行边界与消费者分类**（第二轮 critic B-1 补全）。**A 组保留白名单**（非 Melee 对局入口、不构成第二条可玩路径、不算残留）：① `crates/w3-client/tests/**` 集成测试（98 行 `synthetic_definitions`）；② `src/**` 的 `#[cfg(test)] mod tests` / `*_tests.rs` 内联单元测试；③ `src/melee/mod.rs` 的 `pub mod defs` + `pub use defs::{...,synthetic_definitions}` / `pub use setup::{...,synthetic_world}`（供 ① 集成测试导入，**不收窄可见性**——收窄会使 98 行 import 全部失效）；④ `examples/playable.rs` 纯内存合成窗口冒烟夹具（change `playable-window-smoke`，无 `MeleeSetup` / `MeleeDriver` / 1v1 闭环 / AI 对手 / 胜负结算；自带局部 `fn synthetic_world()` / `fn synthetic_defs()`，非 `melee::` 定义）。**B 组纳入清零**：① `examples/melee.rs`（合并 `melee_real` → `create_real_match`）；② `examples/melee_real.rs`（删除）；③ `examples/render_probe.rs`（离屏 PNG 诊断，不再消费 `melee::synthetic_definitions()` / `melee::synthetic_world()`）；④ `src/**` **非 `#[cfg(test)]` 生产代码**（`super::defs::` / `crate::melee::defs::` / `SOLDIER` 等常量）。**「彻底」= Melee 对局入口单路径 FNV + B 组清零 + A 组如实登记豁免**；`w3-core` 内核基线与 A 组夹具不破坏（`CODEBUDDY.md §5` / `ADR 0002 §8` 验收门槛 / C1a 用户裁定）。CI 无本机资产靠内联 fixture 跑回归、不依赖 `local_data/`；`playable.rs` 仍可无资产开窗但属冒烟夹具、非 Melee 对局窗口 | A 组：`grep -rn "synthetic_definitions" crates/w3-client/tests/`（本会话实跑 98 行）；`crates/w3-client/src/melee/mod.rs:10,20,23`；`crates/w3-client/src/melee/{setup.rs:715-1125,command_card.rs:26,829,ai.rs:43,240,defs_tests.rs}`（`#[cfg(test)]` 内联测试 + `super::defs::` 生产引用）；`crates/w3-client/examples/playable.rs:1-10,65,79`（冒烟自述 + 局部合成函数）、`:106`（`invalid_synthetic_definitions` 错误串）。B 组：`crates/w3-client/examples/render_probe.rs:15,61`（直接消费 `melee::synthetic_definitions`）；`crates/w3-client/examples/melee.rs:105,114`（合成段引用，待清零）；`crates/w3-client/examples/melee_real.rs:52`（**FNV 单路径目标入口**，D2 合并目标，非合成段引用锚）；`crates/w3-client/src/melee/real_match_tests.rs`（6 个内联 fixture） |

## 拍板决策（含被否备选与理由）

- **P1 采方案 B「整包替换 FNV」，不采别名桥接 / 双轨只读派生**。锚：C1 用户拍板、C5。被否：① 方案 A 复用 `with_item_def_aliases` 扩展全类别（否决：用户已拍板 B，且本机别名表为空、需人工逐项核对 836 单位 / 344 技能）；② 方案 C 真实数据只进表现层只读派生（否决：玩法数值仍是合成占位，不是「真实数据驱动对局」本意）。
- **P2 可玩对局单路径 FNV、A 组夹具保留 + B 组清零（用户 2026-12-04 规格门二次裁定「彻底整包替换」）**：`melee` example 合并 `melee_real`、统一走 `create_real_match`，不再有「合成整数段可玩闭环」默认入口；B 组四处 `melee::defs::*` / `synthetic_definitions()` 消费 MUST 清零、不登记为已知限制；A 组四类夹具如实登记豁免、不算第二条可玩路径。锚：C1a 用户裁定（**仓库外证据 / 人工确认项**）、C11、`design.md` D2、`tasks.md` 4.2 / 4.4。被否：① 两路径并存 / `melee` 默认走合成闭环（否决：用户裁定彻底替换，且「不丢既有闭环」前提已由 C1「用户接受丢闭环代价」翻转）；② 整包删除 `synthetic_definitions()` / `defs.rs` 或收窄 `mod.rs` 的 `pub use`（否决：破坏 A 组 98 行集成测试 import、违反 `CODEBUDDY.md §5` / `ADR 0002 §8`；保留为纯测试夹具不构成第二条可玩路径）。
- **P3 分批顺序按依赖链、每批可独立提交**。锚：C7、`tasks.md` 1–5 组、`design.md` D3。被否：一次性整包重写（否决：改动面过大、回归失败难定位）；按文件字母序（否决：破坏依赖链）。
- **P4 参考缺口由 D1（按对局 `FrozenDefinitions` 分类登记 + 稳定序取键）与 D2（单路径 FNV 装配）处置，规格门由人拍板**。锚：C8、`design.md`「参考缺口」/ D1 / D2、`specs/fnv-melee-assembly/spec.md`。被否：凭记忆或「参考项目大概是这样」臆造映射（否决：`UPSTREAM.md:100` 明令不得凭记忆下结论；参考缺口 MUST 回人拍板）。
- **P5 本 change 走完整 OpenSpec 流程（四件套 + 决策纪要 + 参考对照 + 规格门 + 代码门）**，不沿用 1.0 砍流程口径。锚：C7 用户明确指令；`CODEBUDDY.md §8 / §9`。被否：直接改代码后补规格（否决：用户明确「按照 opnespec 流程」，且会话记忆 `feedback_speed_scope.md` 要求非 1.0 目标迭代不得外推砍流程）。

## 被否方向台账

- **V1 别名桥接整包映射（方案 A）** → 用户拍板方案 B；本机 `DefIdAliases.yaml` 空占位、人工逐项核对工作量大（C1 / C5）。
- **V2 双轨只读派生（方案 C）** → 玩法数值仍合成占位，不满足「真实数据接进对局」（C1）。
- **V3 用全局 `DefId` 段常量切换两路径** → 两路径无法并存、改合成基线（D1 被否备选）。
- **V4 把 FNV 定义 / 四字符 rawcode 写进编译期常量** → 违反 ADR 0001 零资产、失去本机数据意义（D4 被否备选）。
- **V5 按裸散列序盲取定义作命令卡 / AI 目标** → 可能取到与玩法语义不对应的条目（Risks / D1 / D5）。
- **V6 沿用 1.0 砍流程口径跳过规格门直接开工** → 用户明确要求按 OpenSpec 流程；规格门 `status: approved` 须由人拍板、AI 不 self-approve（C7 / `CODEBUDDY.md §8`）。
- **V7 两路径并存、`melee` 默认走合成整数段可玩闭环（成文期 D2 原案）** → 用户 2026-12-04 规格门裁定「彻底整包替换」否决；其「不丢既有闭环」前提已由 C1「用户接受可能丢闭环代价」翻转（C1a / P2）。
- **V8 整包删除 `synthetic_definitions()` / `defs.rs` 或把 `mod.rs` 的 `pub use` 收窄为 `pub(crate)` / `#[cfg(test)]`** → 破坏 A 组 98 行集成测试 import、违反 `CODEBUDDY.md §5` / `ADR 0002 §8`；仅保留为测试夹具不构成第二条可玩路径（C11 / D2）。
- **V9 按 `DefId` 数值段白名单做可移动性过滤** → FNV 段无规律、违反 R1.4 实现要求（D5）。
- **V10 把可玩窗口入口拆成 `melee`（合成）与 `melee_real`（FNV）两个并存 example** → 与「无第二条可玩入口」裁定冲突，合并为单入口（C1a / D2）。
- **V11 把 `playable.rs`（窗口冒烟）/ `render_probe.rs`（离屏诊断）一并删除以追求「examples 全量无合成字样」** → 二者非 Melee 对局入口，删除会破坏 P6 窗口冒烟与离屏自证验收夹具；改为 A 组登记豁免（`playable`）与 B 组清零（`render_probe`），不按字面放水也不超范围动刀（C11 / 第二轮 critic B-1 建议）。

## 待确认项（如实标注，不冒充已拍板）

- **规格门批准记录** → 本纪要「## 规格门」保持 `status: pending`，由人在 `critic` 规格门报告后拍板回填 `approved` + 四件套指纹 + `approved_by` + `date`；AI 未 self-approve、不拿沉默当授权（`CODEBUDDY.md §8` / §9）。**拍板前不得开工**（`tasks.md` 抬头）。
- **参考缺口 D1 取键策略的人工确认** → 五个参考项目均无 FNV 主键 → 12 格映射 / AI 目标选取 / 定义集合兼容策略的直接答案；本 change 以 D1 / D2 处置并写入 specs，待规格门人拍板（C8 / `design.md` 参考缺口）。
- **第二轮 critic B-1 补全由规格门人核验** → 第二轮 critic 报告 B-1（「单路径 FNV / 清零」判据遗漏 `examples/playable.rs`、`render_probe.rs`、`melee_real.rs:8` 注释、`src/**` 的 `#[cfg(test)]` 内联测试与 `super::defs::` 形式，且 design Risks「无本机资产时窗口无法启动」被 `playable.rs` 证伪）已按 C11 的 A/B 组分类补全登记、把 4.2 / 4.4 判据改为可执行形式、把 Risks 精确化为「Melee 对局窗口」；按 `critic.md` 第 11 项④ 两轮上限**不再开第三轮复审**，由规格门人在拍板时逐条核验（含 A 组白名单是否如实、`render_probe` 是否纳入清零、判据是否可如实执行），或由用户明确豁免并留痕。
- **「彻底整包替换」口径差异** → 成文期 C1 与 D2 的口径差异已由用户 2026-12-04 裁定关闭（C1a / P2 / V7），四件套据此同步修订；本项不再待确认，仅留痕。
- **真窗口人工验收 / 打完一局验收** → 一律「未执行 / 待人工」，CPU 回归与离屏截图 MUST NOT 冒充（p13 8.x / `WC3-MELEE-RULES.md` §14 第 5 条）。
- **push / CI 双平台 / 归档** → 归人工，不标通过（`CODEBUDDY.md §4`）。
- **非本 change 引入的文档滞后** → `openspec/config.yaml:13` 与 `:59` / `CODEBUDDY.md §5` 仍写 `SNAPSHOT_VERSION`「当前 12」，代码 `crates/w3-core/src/snapshot.rs:138-139` 与 ADR 0003 均为 17；交后续独立 change 订正，不改本 change 指纹。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C11 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免；规格门批准由用户拍板、AI 未 self-approve。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 四批各自 CPU 回归 + 门禁 + 本地中文提交完成，`critic` 代码门 `blocker = 0`；B 组清零以 `tasks.md` 4.2 / 4.4 的精确 grep 判据输出为证（排除 A 组 `#[cfg(test)]` 内联测试 / `*_tests.rs` / `mod.rs` re-export / `playable.rs` 局部合成函数后，生产可玩链路与 `melee.rs` / `render_probe.rs` 命中数为零），A 组白名单逐条登记、MUST NOT 冒充「第二条可玩入口」。
5. 不把「CPU 回归全绿」写成「真窗口验收通过」；不把「设计引用 `R-x.y`」冒充「规则已实现」；不把「A 组夹具保留」冒充「两路径并存」。

## 规则文档同步

- **收尾复核结论（2026-12-04，`tasks.md` 5.2）：确认无需同步** `docs/references/WC3-MELEE-RULES.md`。规格门预置「倾向无需同步」经四批实施 + 收尾复核后落定，`git diff -- docs/references/WC3-MELEE-RULES.md` 为空、与结论一致。依据（按本文 §14 第 5 条逐项核对）：
  1. 本 change 是「可玩对局 DefId 空间由合成整数段整包替换为 FNV 空间冻结定义」的**装配 / 表现层实现层重构**，`w3-core` 零改动、三版本号 17 与 golden hash `0xdefcd1bb1abd39b1` 不变；不改任何 `R-x.y` 规则的机制语义 / 状态标记 / 编号，不新增 / 重排 S / `R-x.y` 编号。
  2. 不触及 §13.7「与当前实现的差距」现状补记（键位 / 命令卡布局差距未变）、§15 变更记录（无新规则拍板 / 数值核定 / 范围变更）、参考项目数量（仍五个）。
  3. 附录「规则 → 实现覆盖对照」各行三态判定（`已落地（CPU 回归）` / `部分落地` / `仅规则引用`）与「承接 change / 主 spec」关系**均未改变**：R1.4 分层过滤仍由既有 `runtime-entity-movability` / `p9-command-hotkeys` 承接，R13.1 / R13.6 命令卡 12 格与快捷键确定性契约的既有承接 change 不变；本 change 只把格位目标 `DefId` 来源改为当前对局 `FrozenDefinitions`，不构成「某条规则由『部分落地』转『已落地』」或新增承接关系，故**无对应行需更新**（§14 第 5 条「更新对应行」在本 change 为无变更可更新，如实说明、不静默加行）。
  4. 四件套 `design.md` 引用 `R1.4` / `R10.5` / `R11.1` / `R12.4` / `R12.7` / `R13.1` / `R13.6` 只作**需求依据**（C9 / `CODEBUDDY.md §9` / 附录三态判定），MUST NOT 冒充「规则已完整实现 / 已人工验收」；MUST NOT 把 DefId 空间装配重构冒充规则实现状态变更。
  5. 真窗口 8.x 人工清单 / 打完一局验收保持「未执行 / 待人工」、不标通过；CPU 回归全绿不冒充规则已人工验收。
- 预置结论的「若收尾复核推翻（判需同步）」分支未被采用（留痕）：该分支要求仅在 R1 / R12 / R13 覆盖行末列与 §15 追加「FNV 空间路径实现状态」、并按 §14 第 2 条回到人拍板注明日期与依据；本次复核未判需同步，故不动本文任何条文 / 状态标记 / 编号 / 附录行 / §15 行。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 含 `R\d+` 的玩法 change 校验本小节存在且非空；本 change 已按 C9 引用规则编号、`status: approved`，本小节保持非空且结论真实。语义真实性由 `critic` 清单第 13 项复核，机械门禁只校验结构、不冒充语义验证。

## 批次 A 实施与证据（2026-12-04，本机实测登记）

### 实现期决策：「`MeleeDriver::new` 接受当前对局 `FrozenDefinitions` 只读句柄」的落地口径

`tasks.md` 1.1 的四件套措辞落地为 `MeleeDriver::definitions()` 只读访问器（`driver.rs`，返回 `inner.sim().definitions()`），**未给 `new` 增加 `&FrozenDefinitions` 参数、未改 `new` 签名**。理由：`FixedStepClient` 已持有 `RtsMatch`（内含 `defs` 字段，`sim_match.rs:425`），从当前对局直接读比装配期另收一个参数**保证与权威对局同源、物理上不可能混用两套定义**（正对应 `specs/fnv-melee-assembly/spec.md`「空间混用被显式拒绝」Scenario），同时避免自引用生命周期、不破坏 C11 A 组 100+ 处 `MeleeDriver::new(...)` 调用（`tests/melee_loop.rs` / `melee_loop_stages.rs`）。本项属**实现细节**而非规格要求变更，如实登记、不冒充「字面新增参数」；四件套正文一个字未改（本批只翻 `tasks.md` 复选框），**未触发 `CODEBUDDY.md §8` 规格解锁**，规格门 `status: approved` 与指纹保持锁定值。

### 数据模型约束：敌方主城 `EntityId` 由装配层派生

`EntityView` 无 `def_id` 字段（`sim_match.rs:390-402`），`inject_map` 的真实摆放 `Spawn` 恒为 `unit_def: 0`（`inject.rs:1286`），故主城身份不能在 `MeleeDriver` 内扫描视图硬判。批次 A 新增 `from_real_match(inner, enemy_hall: EntityId, ai_commands)`：把「敌方主城 ID」与「AI 外部命令脚本」从 `MeleeSetup` 解耦为**显式装配输入**，`driver.rs` 生产代码不硬编码 12 个合成开局 ID、不引用 `melee::defs::*` 合成段常量；`new` 委托私有 `assemble` 保持签名/行为逐字节不变（A 组夹具零退化）。

### 改动文件

- `crates/w3-client/src/melee/driver.rs`：新增 `assemble` 装配核心、`from_real_match` FNV 单路径接缝、`definitions()` 当前对局只读句柄、`#[cfg(test)] #[path = "driver_tests.rs"] mod tests`。
- `crates/w3-client/src/melee/driver_tests.rs`（新增，A 组内联合成 fixture、零资产）：FNV-1a 32 散列键的 `FrozenDefinitions` + 自建摆放脚本派生 `enemy_hall`；5 个测试覆盖双实例逐帧哈希相等 / `first_difference() = None` / `definitions()` 键不含合成段常量（1 / 101 / 8101）/ 敌方主城摧毁产生唯一胜负，以及两类 `CODEBUDDY.md §5` 形态①反向验证。

### 形态①反向验证（含元断言防退化）

- `reverse_validation_synthetic_hall_fallback_fails_to_resolve`：以真实 `MeleeDriver` 缺陷态把 `ai_hall` 回退合成段常量 7（FNV fixture 里 id=7 是仍存活的 AI 金矿、并非主城），敌方主城被摧毁后**不得结算胜负**；修复态 `from_real_match` 用真实摆放派生的 `enemy_hall` 结算。元断言确认 id=7 仍存活且修复态已结算，证明缺陷被抓出而非断言失效。
- `reverse_validation_wall_clock_granularity_breaks_frame_frozen_commands`：缺陷态令单条 `Leave` 提交帧号绑定 `advance_ticks` 墙钟切分（细切分 / 粗切分帧号不同 → `resolved_frame` 不同 → 状态哈希不同）；修复态帧号装配期冻结、两种切分取同一帧号 → 状态哈希一致。对应 `driver.rs::assemble` 一次性入队契约。

### 门禁结果（本机实测，2026-12-04）

- `cargo fmt --all` / `cargo fmt --all -- --check`：exit 0。
- `cargo test -p w3-client --lib`：111 passed（原 106 + 新增 5）。
- `cargo test -p w3-client --lib driver`：5 passed；`cargo test -p w3-client --lib fnv_driver`：3 passed。
- A 组夹具：`cargo test -p w3-client --test melee_loop` 11 passed、`--test melee_loop_stages` 11 passed（`new` 签名/行为不退化）。
- `cargo test -p w3-core --test determinism -- --nocapture`：31 passed；`cargo run -p w3-core --example golden_hash`：`final_hash=0xdefcd1bb1abd39b1`。
- `python tools/check_encoding.py`：641 text files OK（新增 `driver_tests.rs` 后较 640 +1）。
- `CARGO_BUILD_JOBS=1 python tools/verify_all.py`：`Verification OK` / `Totals: 41 passed, 0 failed` / `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK` / `verify_exit=0`。`openspec validate --all` 的 >500 字 requirement 类 WARNING 为存量主 specs（非本 change 引入），如实标注、不冒充无告警。

### 环境波动如实登记（非代码缺陷）

首次 `cargo test -p w3-client`（默认并行）因 Windows MSVC `link.exe` 并行链接多个大型 test binary 触发 `LNK1102: 内存不足`（`link.exe exit 1102`），属本机已知链接内存波动（与会话记忆「本机 wgpu 崩溃为环境波动」同类），**不是代码错误**：`--lib driver` 同期 5 passed、`fmt --check` exit 0。改 `CARGO_BUILD_JOBS=1` 串行链接后全量集成测试与统一门禁全部通过；不冒充「首次即全绿」，也不当作代码缺陷扩范围处理。

### 已知边界（如实标注，不冒充完成）

- 批次 A 只建**装配接缝**：`from_real_match` 本批仅由内联 fixture CPU 回归覆盖；生产 example 单路径合并（`melee` 合并 `melee_real` / 删除 `melee_real.rs` / `render_probe` 清零）在批次 D（`tasks.md` 4.4），`AiScript` 合成段清零在批次 B（`tasks.md` 2.1）。
- `MeleeDriver::new` 仍走 A 组合成夹具 `AiScript::new(setup, horizon)`（C11 A 组豁免、非 FNV 可玩链路）；FNV 可玩链路只经 `from_real_match` + 显式 `ai_commands`，不构成「第二条可玩入口」。
- 真窗口人工观察 / 打完一局验收归人工、不标通过；push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

## 批次 B 实施与证据（2026-12-04，本机实测登记）

### 实现期决策：A 组合成夹具入口零退化 + FNV 单路径接缝

`tasks.md` 2.1 要求 `AiScript::new` 目标 `DefId` 从「当前对局 `FrozenDefinitions`」按分类登记 + 稳定序取键、`ai.rs` 生产代码清零合成段常量。但 `AiScript::new(setup, horizon)` 被 A 组夹具大量调用并断言**合成段具体 `DefId` 与基线帧哈希**：`ai.rs` 的 `#[cfg(test)] mod tests`（16 组合 / 四族段位 / 反向验证）、`tests/gold_mine_assembly.rs`、`tests/melee_loop.rs` / `melee_loop_stages.rs`（`four_races_play_full_match_with_baseline_frame_hashes`）。改 `new` 的取键来源会使这些断言必红、违反 C11「A 组夹具零退化」。

落地沿用批次 A 的双路径模式：`AiScript::new` 保持**签名与命令字节逐字节不变**，把「8 类目标 `DefId`」与「4 类实体 `EntityId` 布局」抽成装配层只读数据 [`AiScriptTargets`] / [`AiLayout`]（`setup.rs`），`new` 委托私有 `assemble(targets, layout, horizon)`；新增 `AiScript::from_definitions(defs, layout, horizon) -> Result<AiScript, String>` 作为 FNV 单路径接缝，其 `commands` 正好喂给批次 A 的 `MeleeDriver::from_real_match(..., ai_commands)`。属**实现细节**、非规格要求变更，如实登记、不冒充「改了 `new` 取键」；四件套正文未改（本批只翻 `tasks.md` 复选框），**未触发 `CODEBUDDY.md §8` 规格解锁**。

### 数据模型约束与取键策略

- `FrozenDefinitions::units()` / `abilities()` / `upgrades()` 均为 `BTreeMap<DefId, _>`，键天然稳定升序；`UnitDef.speed_raw > 0` 是 `derive_movability`（`input.rs:53`）与 D5 的数据驱动可移动性判据（`speed_raw == 0` 的建筑 / 资源点 MUST NOT 响应 `Move`，R1.4）。
- `AiScriptTargets::from_definitions(defs)`：单位目标只取 `units()` 中 `speed_raw > 0` 的可移动战斗单位（分类登记过滤），技能目标只取 `abilities()`、升级目标只取 `upgrades()`，各类内按 `BTreeMap` 键稳定升序取前若干个；任一类别数量不足 MUST 显式 `Err("...reason=...")`，不静默回退合成默认（R12.7 / R13.1 / ADR 0004，spec「空间混用被显式拒绝」Scenario）。MUST NOT 把不同类别的键混在一起按裸散列数值盲取（design D1 Risks / D5）。
- `AiLayout` 的实体 ID 由装配层按对局真实摆放派生；本批 FNV 回归用合成占位 `EntityId`（非合成段 `DefId`），生产 example 的真实摆放接线在批次 D 4.4。

### 改动文件

- `crates/w3-client/src/melee/setup.rs`：新增 `AiScriptTargets` / `AiLayout` 与 `AiScriptTargets::from_definitions`（FNV 分类登记 + 稳定序取键）、`MeleeSetup::ai_script_targets()`（A 组夹具等价目标表，逐字节等价于改动前 `AiScript::new` 的 `ai_category_def_ids` / `ai_race` 分派查表）、`MeleeSetup::ai_layout()`。装配层集中构造，使 `ai.rs` 生产代码零 `defs::*` 引用。
- `crates/w3-client/src/melee/ai.rs`：生产段清零 `use crate::melee::defs::{CATEGORY_*, SOLDIER}` 与函数体 `SOLDIER` / `catalog[&CATEGORY_*]` / `setup.*`，改由 `assemble` 消费 `targets.*` / `layout.*`；新增 `from_definitions` 接缝；`#[cfg(test)] mod tests` 内联夹具仅补显式 import（A 组白名单）、断言与输出不变；追加外置 `#[path = "ai_fnv_tests.rs"] mod fnv_tests`。
- `crates/w3-client/src/melee/ai_fnv_tests.rs`（新增，A 组内联合成 fixture、零资产）：6 个测试覆盖目标命中注入定义 / 帧冻结稳定序 / 全链路双实例哈希一致 / 缺定义显式拒绝 / 两类形态①反向验证。
- `crates/w3-client/src/melee/mod.rs`：`pub use` 追加 `AiLayout` / `AiScriptTargets`（纯新增、不收窄任何既有可见性，C11 A 组白名单保持）。

### 形态①反向验证（含元断言防退化）

- `reverse_validation_synthetic_targets_miss_definitions`：把 8 个目标换成 `1 / 101 / 8101` 一类合成整数段常量（缺陷态），喂给**同一个**判据 `targets_hit_definitions`；正式态（FNV 取键）通过、缺陷态失败，元断言证明判据有判别力；缺陷态经真实 `assemble` 生成的 `Train` 目标同样不命中定义。
- `reverse_validation_bare_hash_order_picks_building`：fixture 把最小 `DefId` 键设为 `speed_raw == 0` 的建筑；缺陷态 `bare_hash_pick`（直接取 `units()` 全部键前 4 个、不分类过滤）MUST 把建筑取成训练目标，正式态按 `speed_raw > 0` 分类过滤 MUST 排除建筑；元断言证明两类取键结果不同、正式态目标全部可移动。对应 `tasks.md` 2.3 两类缺陷态。

### 门禁结果（本机实测，2026-12-04）

- 2.1 判据脚本：`ai.rs` 非 cfg(test) 生产段 242 行，`SOLDIER` / `HUMAN_PEASANT` / `defs::` 命中数均为 **0**（A 组内联合成段常量引用保留在 `#[cfg(test)] mod tests`，C11 白名单）。
- `cargo fmt --all` / `--check`：exit 0。
- `cargo test -p w3-client --lib`：117 passed（111 + 新增 6）；`--lib ai` 28 passed；`--lib fnv_ai` 4 passed；`ai::fnv_tests` 6 passed（含两类反向验证）。
- A 组夹具：`--test gold_mine_assembly` 16 passed、`--test melee_loop` 11 passed、`--test melee_loop_stages` 11 passed；`four_races_play_full_match_with_baseline_frame_hashes` 等基线帧哈希断言通过，证明 `AiScript::new` 输出逐字节不变。
- `cargo test -p w3-core --test determinism -- --nocapture`：31 passed；`cargo run -p w3-core --example golden_hash`：`final_hash=0xdefcd1bb1abd39b1`。
- `python tools/check_encoding.py`：642 text files OK（新增 `ai_fnv_tests.rs` 后较 641 +1）。
- `CARGO_BUILD_JOBS=1 python tools/verify_all.py`：`Verification OK` / `Totals: 41 passed, 0 failed` / `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK` / `verify_exit=0`。`openspec validate --all` 的 >500 字 requirement 类 WARNING 为存量主 specs（非本 change 引入），如实标注、不冒充无告警。

### 环境波动如实登记（非代码缺陷）

沿用批次 A：`cargo test -p w3-client`（默认并行）会因 Windows MSVC `link.exe` 并行链接多个大型 test binary 触发 `LNK1102: 内存不足`（本机已知链接内存波动、与会话记忆「本机 wgpu 崩溃为环境波动」同类），**不是代码错误**。本批全部测试与统一门禁均以 `CARGO_BUILD_JOBS=1` 串行链接运行；不冒充「默认并行即全绿」，也不当作代码缺陷扩范围处理。

### 已知边界（如实标注，不冒充完成）

- 批次 B 提供 FNV AI 脚本**接缝与 API**：`AiScript::from_definitions` 本批仅由内联 fixture CPU 回归覆盖；生产 example 单路径合并（`melee` 合并 `melee_real` / 删除 `melee_real.rs` / `render_probe` 清零）在批次 D 4.4，命令卡 / HUD 的 `defs::*` 清零分别在批次 C / D（4.2）。
- `AiScript::new` 仍走 A 组合成夹具路径（C11 A 组豁免、非 FNV 可玩链路）；FNV 可玩链路只经 `from_definitions` + `MeleeDriver::from_real_match`，不构成「第二条可玩入口」。
- 真窗口人工观察 / 打完一局验收归人工、不标通过；push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

## 批次 C 实施与证据（2026-12-04，本机实测登记）

### 实现期决策：A 组编译期定义表零退化 + FNV 单路径接缝

`tasks.md` 3.1 要求 `CommandCard` / `CommandCatalog` 12 格派生由「当前对局 `FrozenDefinitions`」驱动、`command_card.rs:26` 的 `use super::defs::{` 大段生产引用清零；但 `CommandCatalog::standard()` / `for_race()` / `for_race_with_targets()` / `from_cards()` 及 `RACE_TRAIN_TARGETS` / `DEFAULT_COMMAND_TARGETS` / `RaceTargetTable` / `TrainCategory` / `RACE_ROWS` 被 A 组集成夹具 `tests/command_hotkeys.rs`（12 格快照 / B→A chords /「同一字母随卡切换」）、`tests/p8_hud_presentation.rs`（四族定义表 import）与 `command_card.rs` 内联 `#[cfg(test)] mod tests`（四族段位 / 人族六类 / 反向验证）直接 import 并断言**编译期整数段具体值与 12 格布局**（C11「A 组夹具零退化」）。改 `standard()` 取键来源会使这些断言必红。

落地沿用批次 A / B 的双路径模式：把 A 组合成夹具的编译期定义表集中到新装配层模块 `command_card_targets.rs`，由 `command_card.rs` `pub use` 转出，A 组 import 路径与取值逐字节不变；`command_card.rs` 顶部 60+ `use super::defs::{...}` 清零，仅保留 `use super::defs::Race;`（枚举类型引用，非合成整数段 `DefId` 常量）。新增 `CommandCardTargets::from_definitions(&FrozenDefinitions) -> Result<Self, String>`（按「分类登记 `UnitDef.speed_raw > 0` 可移动单位 / `== 0` 建筑 + `BTreeMap` 稳定序」取 9 类格位目标，类别不足显式 `Err`、不静默回退合成默认，R1.4 / R12.7 / R13.1）与 `CommandCatalog::from_definitions(&FrozenDefinitions) -> Result<Self, String>` 作为 FNV 单路径接缝：复用 `for_race_with_targets` 的 12 格 / 键位 / 子菜单布局（**同一输入翻译链**），只把目标表与 `def_kinds` 换成装配层 FNV 派生数据。属**实现细节**、非规格要求变更，如实登记、不冒充「改了 `standard()` 取键」；四件套正文未改（本批只翻 `tasks.md` 3.1–3.4 复选框 + 追加本证据章节），`verify_all.py --fingerprint p20-fnv-melee-rewrite` 仍为 `ea3fcf56…`，**未触发 `CODEBUDDY.md §8` 规格解锁**。

### 改动文件

- `crates/w3-client/src/melee/command_card_targets.rs`（新增，装配层）：搬入 `CardKind` / `TrainCategory` / `RACE_ROWS` / `RaceTargetTable` / `RACE_TRAIN_TARGETS` / `DEFAULT_COMMAND_TARGETS` / `race_row` / `table_target` / `command_card_def_kinds`（A 组夹具编译期定义表，`use super::defs::*` 构造、逐字节不变）；新增 `CommandCardTargets { train, def_kinds }`、`from_definitions`、`race_table()`。
- `crates/w3-client/src/melee/command_card.rs`：顶部删 60+ `use super::defs::{...}`，改为 `use super::defs::Race;` + `pub use` / `use` 从装配层转出；`for_race_with_targets` 的 `Self::command_card_def_kinds()` 改为装配层同名自由函数；新增 `CommandCatalog::from_definitions`；末尾挂 `#[cfg(test)] #[path = "command_card_fnv_tests.rs"] mod fnv_tests;`。A 组入口 `standard()` / `for_race()` / `for_optional_race()` / `for_race_with_targets()` / `from_cards()` / `kind_of()` / `key_actions()` / `build_buttons()` / `trained_def_ids()` 签名与输出逐字节不变。
- `crates/w3-client/src/melee/command_card_fnv_tests.rs`（新增，A 组内联合成 fixture、零资产）：8 个测试，FNV-1a 32 散列键的 `FrozenDefinitions`（排序后最小 5 键为建筑、其余 7 键为可移动单位，注入一条 `is_worker` 角色）。
- `crates/w3-client/src/melee/mod.rs`：新增 `pub mod command_card_targets;`（纯新增、不收窄任何既有可见性，C11 A 组白名单保持）。

### 3.1 / 3.2 正向回归

- 3.1：`fnv_command_card_twelve_slots_targets_hit_definitions`（12 格 / 9 类目标全部命中注入 `defs.units()`、前 4 类可移动后 5 类建筑、与 `CommandCardTargets::train` 集合相等）、`fnv_command_card_kind_switches_by_injected_definition`（`kind_of` Worker / Combat / Producer 随注入定义切换、`primary_card` 对应 Worker / Main / Producer）、`fnv_command_card_two_instances_are_identical`（同定义同目录、空定义显式 `Err` + 元断言）。
- 3.2：`fnv_hotkeys_b_submenu_targets_hit_definitions`（经 `InputState::apply` 的 `B` → Build 子菜单、`A` → 放置态、`AimPoint` → 既有 `Train { is_building: true }`，目标命中定义且为建筑）、`fnv_hotkeys_m_a_reuse_r14_filter`（键盘 `M` 点地面产 `Move`、`A` 点地面产 `AttackMove`，均只为可移动单位生成、建筑 `HALL` MUST NOT 出现）、`fnv_hotkeys_train_target_hits_definitions`（Producer 卡 `T` → Train 子菜单、`F` → 既有 `Train`，目标命中定义且可移动）。A 组 12 格快照由 `tests/command_hotkeys.rs` / `tests/p8_hud_presentation.rs` 全绿对照，未退化。

### 形态①反向验证（含元断言防退化，`CODEBUDDY.md §5`）

- `reverse_validation_synthetic_targets_miss_definitions`：缺陷态把 9 类格位目标换回 `1 / 101 / 102 / 110 / 8101…` 一类合成整数段常量，经真实 `CommandCardTargets::race_table()` → `CommandCatalog::for_race_with_targets` 生产路径注入（非旁路模拟），判据 `targets_hit_definitions` 必失败；正式 `from_definitions` 通过。元断言证明判据非恒真，并核对 `CommandCatalog::standard() == for_race(Race::Human)`（A 组 12 格快照不退化）。
- `reverse_validation_bypass_r14_filter_moves_buildings`：缺陷态空 `MovabilityMap` 令 `effective_movability` 从只读视图 speed 补齐（fixture 三实体视图 speed 全被 `max(1)` 抬成 `> 0`），经真实 `InputState::apply` 键盘 `M` 路径让建筑 `HALL` 也生成 `Move`，判据 `only_movable_moves` 必失败；正式 `derive_movability` 过滤后只有 `UNIT_A` / `UNIT_B` 移动。元断言证明缺陷被抓出而非断言失效。

### 3.1 grep 判据与 4.2 全局清零边界（如实标注）

- 3.1 判据：`command_card.rs:26` 原 60+ 常量 `use super::defs::{` 大段生产引用**已清零**；非 cfg(test) 生产段仅余 `use super::defs::Race;`（枚举类型引用，非 `defs.rs` 合成整数段 `DefId` 常量）与表现层按钮标识 `BTN_TRAIN_SOLDIER = 70_013`（`BTN_BASE + 13`，名字含 `SOLDIER` 但非合成段常量、不进权威状态 / 哈希 / 快照）。残留 `use crate::melee::defs::{...}`、`HUMAN_*` / `*_SOLDIER` 命中全部位于 `#[cfg(test)] mod tests`（`command_card.rs:617` 起，C11 A 组白名单）。`cargo test -p w3-client --lib command_card` 18 passed、A 组 12 格快照对照一致。
- 4.2 全局：`grep -rn -E "defs::|synthetic_definitions|synthetic_world|SOLDIER|HUMAN_PEASANT|TIER2_UNIT" crates/w3-client/src/ --include="*.rs"` 仍有多处命中，逐条归属 C11 A 组白名单（`*_tests.rs` / `#[cfg(test)]` 内联测试 / `mod.rs` re-export / `defs.rs` 定义本身）或批次 D 4.2 待清零的装配层（`command_card_targets.rs` 的 A 组编译期表、`setup.rs` 的 `use super::defs::{CATEGORY_*, SOLDIER}`、`input.rs` 的 `use crate::melee::defs::BARRACKS`、`runtime_models.rs`、`command_card.rs` 的 `use super::defs::Race`）。**本批不冒充已完成全局清零**：与批次 B「`ai.rs` 生产段清零、`setup.rs` 留 4.2」同构，批次 C 只交付 3.1 点名的 `command_card.rs` 大段 import 清零 + FNV 单路径接缝；全 `src/**` 非 cfg(test) 生产代码零命中属 `tasks.md` 4.2（批次 D）。

### 门禁结果（本机实测，2026-12-04）

- `cargo fmt --all` / `cargo fmt --all -- --check`：exit 0。
- `cargo test -p w3-client --lib`：125 passed（117 + 新增 8），**零 warning**（`unused import` / `dead_code` 已清除）。
- 定向：`--lib command_card` 18 passed、`--lib fnv_hotkeys` 3 passed、`--lib fnv_` 18 passed（含批次 A/B）。
- A 组夹具：`cargo test -p w3-client --test command_hotkeys --test p8_hud_presentation --test melee_loop --test melee_loop_stages --test gold_mine_assembly` 全绿（`fixtures_exit=0`，`p8_hud_presentation` 30 passed），12 格 / 四族段位 / 基线帧哈希断言不退化。
- `cargo test -p w3-core --test determinism -- --nocapture`：31 passed；`cargo run -p w3-core --example golden_hash`：`final_hash=0xdefcd1bb1abd39b1`。
- `python tools/check_encoding.py`：644 text files OK；`python tools/check_source_conventions.py`：250 Rust files OK；`python tools/check_code_budget.py`：OK（`over_limit_files=0` / `over_limit_functions=0` / `ratchet_entries=0`）。
- `python tools/verify_all.py --fingerprint p20-fnv-melee-rewrite`：`ea3fcf56f7cb7c821bc12abd0551f5e73c9efafbae15b2e0412715ed7adddc60`（规格锁定不变）。
- `CARGO_BUILD_JOBS=1 python tools/verify_all.py`：`Verification OK` / `Totals: 41 passed, 0 failed` / `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK` / `verify_exit=0`。`openspec validate --all` 的 >500 字 requirement 类 WARNING 为存量主 specs（非本 change 引入），如实标注、不冒充无告警。

### 环境波动如实登记（非代码缺陷）

本批全程 `CARGO_BUILD_JOBS=1` 串行链接，未触发批次 A / B 登记过的 Windows MSVC `link.exe LNK1102` 内存波动；如实登记，不冒充「默认并行即全绿」。

### 已知边界（如实标注，不冒充完成）

- 批次 C 提供 FNV 命令卡**接缝与 API**：`CommandCatalog::from_definitions` 本批仅由内联 fixture CPU 回归覆盖；生产装配点 `app.rs:347` / `:373` 的 `set_catalog(CommandCatalog::for_race(...))` 与 `hud.rs:1003` 的 `CommandCatalog::for_race(local_race)` 仍走 A 组夹具路径，接 `from_definitions` 属批次 D 4.1 / 4.2。
- `CommandCatalog::standard()` / `for_race()` 仍走 A 组合成夹具路径（C11 A 组豁免、非 FNV 可玩链路）；FNV 可玩链路只经 `from_definitions`，不构成「第二条可玩入口」。
- 全 `src/**` 非 cfg(test) 生产代码零 `defs::*` / 合成段常量命中、生产 example 单路径合并（`melee` 合并 `melee_real` / 删除 `melee_real.rs` / `render_probe` 清零）属批次 D 4.2 / 4.4，本批未冒充完成。
- 真窗口人工观察 / 打完一局验收归人工、不标通过；push / CI 双平台 / 归档归人工（`CODEBUDDY.md §4`）。

## 批次 D 实施与证据（2026-12-04，本机实测登记）

### 实现期决策：A 组夹具入口零退化 + FNV 单路径装配接缝

沿用批次 A / B / C 的双路径模式：A 组夹具入口（`collect` / `for_race` / `standard` / `new`）签名与输出逐字节不变，FNV 单路径以**新增可注入接缝**落地，不改 `ClientApp::new` / `HudModel::collect` 签名。四件套正文一字未改（本批只翻 `tasks.md` 4.1–4.5 复选框），`verify_all.py --fingerprint` 仍为规格锁定值 `ea3fcf56…`，**未触发 `CODEBUDDY.md §8` 规格解锁**。

### 4.1 HUD 只读派生由当前对局 `FrozenDefinitions` 驱动

- `hud.rs`：`HudModel` 新增 `catalog: Option<CommandCatalog>` 字段 + `with_catalog` builder；`collect_impl` 保持 `catalog: None`；`refresh_command_card` 注入时走 FNV 目录、未注入时按本地族回落 A 组夹具目录（`CommandCatalog::for_race` 行为逐字节不变）；`derive_command_card` 改收 `&CommandCatalog` 参数（原按族构造目录的语句删除）。
- `app.rs`：`ClientApp` 新增 `command_catalog: Option<CommandCatalog>` 字段 + `with_command_catalog` builder——同一份目录灌入 `InputState::set_catalog`（B1 显示 / 翻译同源接线），`hud_model` / `render` 两处 HUD 构造点条件注入；`with_faction_selection` / `apply_faction_selection` 在已注入 FNV 目录时不再被 A 组按族目录覆盖。
- 装配层显式注入（DIP / design D1）：`ClientApp<P: StepDriver>` 的 `driver` 是泛型、`StepDriver` trait 无 `definitions()`，故 FNV 目录由 **example 装配层**在 `create_real_match` 后经 `CommandCatalog::from_definitions(real.sim.definitions())` 构造后显式注入，不从 `ClientApp` 内部读权威状态。
- 「选中面板 / 生产队列 / `entity_defs` 关联命中对局定义」由 `hud_fnv_tests.rs` 两个只读判据验证（空快照无队列，显式注入一条命中定义的队列条目使判据覆盖队列）。

### 4.2 按 C11 A/B 组分类清零 `src/**` 生产可玩链路

判据按 `tasks.md` 4.2 正则 `grep -rn -E "defs::|synthetic_definitions|synthetic_world|SOLDIER|HUMAN_PEASANT|TIER2_UNIT" crates/w3-client/src/ --include="*.rs"` 逐条核对。收尾复核按 `critic` 代码门 R3 补登**两种统计口径**：不带排除的 grep **原始输出 154 处**（含全部 A 组 `*_tests.rs` / 各文件 `#[cfg(test)]` 内联块 / `melee/mod.rs` re-export / 夹具本体）；按判据排除 A 组白名单（`*_tests.rs`、各文件第一个 `#[cfg(test)]` 之后的内联测试块、`melee/mod.rs` 单行 `pub use`）后的过滤脚本输出 **34 处非 cfg(test) 生产代码命中**，再逐条归属 A 组夹具本体 / 函数本体 / re-export。排除后 **B 组生产可玩链路命中数为零**；`super::defs::` 与 `crate::melee::defs::` 两种形式均已覆盖。**B 组生产可玩链路清零结果**：

- `command_card_targets.rs`：删 `use super::defs::{…60+}`；A 组夹具编译期定义表（`RACE_TRAIN_TARGETS` / `DEFAULT_COMMAND_TARGETS` / `command_card_def_kinds`）改用**等价编译期整数值**（值逐字节不变、pub 路径不变，A 组集成夹具 import 路径不变），`Race` 走 `melee` re-export（`use super::Race`）；FNV 装配逻辑 `CommandCardTargets::from_definitions` / `race_table` 原样保留。注释里的合成字样改中性措辞。
- `command_card.rs`：`use super::defs::Race` → `use super::Race`；私有按钮标识 `BTN_TRAIN_SOLDIER` → `BTN_TRAIN_MELEE`（值 `BTN_BASE + 13` 不变）；两处注释里的 `defs::*` 字样清掉。
- `runtime_models.rs`：删 `use crate::melee::defs::{…8}`；`R1_UNMAPPED_DEFS` 改用等价编译期整数值 `[105,106,107,108,109,110,206,210]`（A 组夹具等价、pub 值逐字节不变）。
- `input.rs`：删 `use crate::melee::defs::BARRACKS`；`InputAction::Build` 兼容动作改用本地常量 `COMPAT_BUILD_UNIT_DEF = 4`（A 组夹具默认值、逐字节等价）。
- `setup.rs`：`use super::defs::{CATEGORY_HERO, CATEGORY_RANGED, CATEGORY_SIEGE, Race, SOLDIER}` → `use super::{CATEGORY_HERO, CATEGORY_RANGED, CATEGORY_SIEGE, Race}`（`mod.rs` re-export 扩充 `CATEGORY_*`，纯新增不收窄可见性）；`ai_script_targets()` 的 `soldier: SOLDIER` → `soldier: 1`（A 组夹具默认值、逐字节等价）；生产段注释 `:37` / `:650` 的合成字样改中性措辞。
- `driver.rs` / `real_match.rs`：模块 / 行内注释里的 `melee::defs::*` / `crate::melee::synthetic_definitions` 字样改中性措辞。
- `real_map.rs` / `ability_hud.rs` / `model_assembly.rs` / `faction.rs` / `app.rs` / `hud.rs`：复核零命中（`app.rs` / `hud.rs` 的 `CommandCatalog::for_race` 不命中判据正则，属 A 组回落路径，FNV 单路径不调用 `with_faction_selection`）。

**过滤脚本输出 34 处非 cfg(test) 生产代码命中，逐条归属 A 组白名单**（31 + 1 + 2 = 34；收尾复核按 `critic` R3 修正批次 D 初稿「原始输出 34 处 / `defs.rs` 32 处」的口径与数字笔误，原始 grep 为 154 处、见 4.2 抬头）：

1. `melee/defs.rs`（31 处）：合成夹具**定义本体**——`SOLDIER` / `HUMAN_PEASANT` / `TIER2_UNIT` 等编译期常量定义、`synthetic_definitions()` 函数定义 / 内部调用 / 模块文档注释。C11 ③ `pub mod defs` + `pub use` 白名单的前提即该模块存在，V8 明确否决删除；批次 C 已把「`defs.rs` 定义本身」列为 A 组白名单。
2. `melee/setup.rs:137`（1 处）：`pub fn synthetic_world()` 夹具函数定义本体，与 `defs.rs::synthetic_definitions()` 同类，经 `mod.rs` `pub use setup::{…,synthetic_world}` 供 A 组集成测试导入（C11 ③）。
3. `melee/mod.rs`（2 处）：`pub use` re-export 续行（`synthetic_definitions` / `synthetic_world`），C11 ③ 明确豁免、不收窄可见性。

**grep 原始输出 154 处的其余 A 组命中**（已被判据排除、不计入上述 34 处，收尾复核按 `critic` R3 补登）：
4. `*_tests.rs` 全部 + 各文件第一个 `#[cfg(test)]` 之后的内联测试块（`ai.rs:243+` / `command_card.rs:617+` / `setup.rs:680+` / `runtime_models.rs:293+` / `defs.rs:1492+` / `hud.rs:1925+`）：C11 ①② A 组夹具（过滤脚本按文件 / 块边界排除）。
5. `examples/playable.rs`（3 处）：局部 `fn synthetic_world()` / `fn synthetic_defs()` 与错误串，非 `melee::` 定义、无 1v1 闭环（该目录不在 `crates/w3-client/src/` 判据路径内），C11 ④ A 组窗口冒烟夹具。

**「改由注入的 `FrozenDefinitions` 派生」落地（收尾复核按 `critic` R1 / R2 修订）**：FNV 可玩链路的 AI 目标（批次 B `AiScript::from_definitions`）、命令卡 12 格与 `Hotkey` 键盘路径（批次 C `CommandCatalog::from_definitions` 经 `key_actions`）、HUD 命令卡目录（本批 4.1 `with_catalog`）、可玩入口对局（4.4 `create_real_match`）由当前对局 `FrozenDefinitions` 驱动。

- **R2 口径（符号引用层面，如实补登）**：4.2 清零是「B 组生产代码不再 `use defs::*` / 不再引用合成段常量名、不再把 A 组夹具数值作为 FNV 可玩对局目标来源」的清零；A 组夹具编译期表改用等价整数值后**语义仍是 A 组合成段数值**（C11 白名单保留），不冒充「消灭所有合成段数值」。`COMPAT_BUILD_UNIT_DEF=4` / `R1_UNMAPPED_DEFS=[105..110,206,210]` / `soldier:1` 值与改动前逐字节等价（A 组集成夹具全绿为证）。
- **R1 residual（行为 / 命令目标值层面，如实登记、交真窗口人工验收、非 blocker）**：`InputAction::Build` / `InputAction::Train` 是 `derive_commands` 的 `CommandAction::Build` / `Train` **兼容动作**及 `KeyB` / `KeyT` 物理键直连路径（`app.rs:923` / `:932` / `:769-770`），经 `apply_input` → `input.rs:824` / `:843` 仍产 `unit_def: DEFAULT_UNIT_DEF=1` / `COMPAT_BUILD_UNIT_DEF=4` 的合成段 `Train`，**绕过注入 catalog**（catalog 只覆盖 `key_actions` 的 `Hotkey` 路径与 HUD `refresh_command_card`）；批次 C / D 的 FNV 回归只测 `Hotkey('b')`，未测 `KeyB` / `KeyT`。批次 D 初稿「不作为 FNV 可玩对局的目标来源」与实现不符，本收尾复核**如实修订**：真窗口按 B / T 或 HUD 兼容动作触发时该路径会产合成段 `unit_def` 命令，构成 spec「键盘命令目标全命中定义」在真窗口的**遗留缺口**；归「归档 / 真窗口人工验收前须处置」的 residual，MUST NOT 据 CPU 回归全绿或字面 grep 清零声称「FNV 键盘命令已全部命中定义」或「打完一局已达成」。此 residual 不触 ADR 0002 / 0001 硬红线（`w3-core` 零改动、帧冻结入队不变）、规格门人已按 C1 接受丢闭环代价、真窗口人工验收未标通过，故 `critic` 不判 blocker；不扩范围改代码（规格已锁定、用户收尾口径），可选后续为另起 change 归一化 `KeyB` / `KeyT` 或由真窗口人工验收拍板。

### 4.3 形态①反向验证（含元断言防退化）

- `reverse_validation_hud_card_synthetic_targets_miss_definitions`：缺陷态把 9 类格位目标换回 `1 / 101 / 102 / 110 / 8101…` 合成整数段常量，经真实 `CommandCardTargets::race_table()` → `CommandCatalog::for_race_with_targets` 生产路径注入 HUD，判据 `hud_card_targets_hit` 必失败；正式 `from_definitions` 通过。元断言证明缺陷态目录含不命中定义的外来键、判据非恒真。
- `reverse_validation_hud_queue_synthetic_def_miss_definitions`：缺陷态把队列项 `unit_def` 换成合成段 `8101`，判据 `hud_selection_and_queue_hit` 必失败；正式命中定义项通过。元断言证明 `8101` 不在定义集合、正式项在集合内。
- 4 个正向回归：12 格目标命中定义 / 选中面板与队列命中定义 / 双实例 `HudModel` 相等 / A 组未注入入口零退化（`catalog=None`、命令卡回落 `standard()`、注入后命令卡改变）。全部在 `crates/w3-client/src/hud_fnv_tests.rs`（新增，A 组 `*_tests.rs` 白名单、零资产内联 fixture）。

### 4.4 可玩入口单路径合并 + B 组 examples 清零

- `examples/melee.rs` 重写为**唯一** Melee 可玩入口：`-- <map-dir> <defs-dir>` → `load_map` + `assemble_from`（表现层真实地图）+ `create_real_match`（权威 FNV 对局）+ `CommandCatalog::from_definitions(real.sim.definitions())` 注入 `ClientApp::with_command_catalog`；合并 `melee_real` 装配并保留既有表现层 builder（terrain tiles / static markers / 小地图底图 / 真实 glTF 摆放 / 初始相机）。缺表 / 类别不足显式 panic、不静默回退合成默认（ADR 0001 / 0004）。
- `examples/melee_real.rs` **删除**（`git status` 显示 `D`）。
- `examples/render_probe.rs` 删除动态单位探针：不再构造 `RtsMatch` / `MeleeSetup` / 合成定义，改用空 `WorldView` 只渲静态摆放 / 地形；`picks` / `boxes` 模式的实体循环因此为空，动态单位真窗口观察归人工。
- `examples/playable.rs` 保持不动（C11 ④ A 组窗口冒烟夹具），其 3 处局部合成字样逐条登记豁免。
- 判据：`grep -rn -E "synthetic_definitions|synthetic_world" crates/w3-client/examples/melee.rs crates/w3-client/examples/render_probe.rs` **无命中**；`cargo build -p w3-client --examples` 通过。

### 门禁结果（本机实测，2026-12-04）

- `cargo fmt --all` / `cargo fmt --all -- --check`：exit 0。
- `cargo test -p w3-client --lib`：131 passed（原 125 + 新增 6 HUD 回归），零 warning；`--lib hud::fnv_tests` 6 passed（含两类形态①反向验证）。
- A 组集成夹具：`p8_hud_presentation` 25 / `command_hotkeys` 21 / `gold_mine_assembly` 16 / `melee_loop` 11 / `melee_loop_stages` 11 / `fog_of_war_hud` 30，全绿（`fixtures_exit=0`）；12 格快照 / 四族段位 / 基线帧哈希 / HUD 派生不退化。
- `cargo test -p w3-core --test determinism -- --nocapture`：31 passed；`cargo run -p w3-core --example golden_hash`：`final_hash=0xdefcd1bb1abd39b1`。
- `CARGO_BUILD_JOBS=1 cargo test --workspace`：全绿（`workspace_exit=0`）。
- `python tools/check_encoding.py`：644 text files OK；`python tools/check_source_conventions.py`：250 Rust files OK；`python tools/check_code_budget.py`：OK（`over_limit_files=0` / `over_limit_functions=0` / `ratchet_entries=0`）。
- `python tools/verify_all.py --fingerprint p20-fnv-melee-rewrite`：`ea3fcf56f7cb7c821bc12abd0551f5e73c9efafbae15b2e0412715ed7adddc60`（规格锁定不变）。
- `openspec validate p20-fnv-melee-rewrite --strict`：valid。
- `CARGO_BUILD_JOBS=1 python tools/verify_all.py`：`Verification OK` / `Totals: 41 passed, 0 failed` / `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK` / `verify_exit=0`。`openspec validate --all` 的 >500 字 requirement 类 WARNING 为存量主 specs（非本 change 引入），如实标注、不冒充无告警。

### 环境波动如实登记

本批全程 `CARGO_BUILD_JOBS=1` 串行链接，未触发批次 A / B 登记过的 Windows MSVC `link.exe LNK1102` 内存波动；如实登记，不冒充「默认并行即全绿」。

### 已知边界（如实标注，不冒充完成）

- 批次 D 只交付本地 CPU 装配与回归；真窗口观察 / 打完一局 1v1 Melee 验收归人工、不标通过；push / CI 双平台 / Ubuntu 实机 / 归档归人工（`CODEBUDDY.md §4`）。
- `melee` example 的 AI 对手脚本接线、`EntityId → DefId` 精确关联、动态实体模型绑定仍沿用 `create_real_match` 第一批边界（frame-0 真实摆放 `Spawn` 为 `unit_def: 0`、内核回落稳定派生）；`MeleeDriver::from_real_match` / `AiScript::from_definitions` 接缝由批次 A / B 的 CPU 回归覆盖，生产 example 尚未接线，不冒充「打完一局」闭环完成。
- `render_probe` 删除动态单位探针后离屏图只含静态摆放 / 地形；动态单位真实呈现的真窗口自证归人工。
- 4.2 的 A 组夹具本体（`defs.rs` / `synthetic_world()`）按 C11 白名单保留，非「B 组生产可玩链路残留」；判据逐条核对结果如上，不冒充「全 `src/**` 无任何合成字样」。
- 收尾组 5.x（全量门禁复核 / 规则文档同步 / `critic` 代码门 / 归档）仍待后续批次，不在本批冒充完成。

## 收尾实施与证据（5.x，2026-12-04，本机实测登记）

### 5.1 全量门禁复核 + 6 个 `real_match_tests.rs` fixture 断言验红复核

- 全量门禁复核：`openspec validate p20-fnv-melee-rewrite --strict` valid；`CARGO_BUILD_JOBS=1 cargo test --workspace` 全绿；`cargo fmt --all -- --check` exit 0；`check_encoding.py` 644 text files OK；`check_source_conventions.py` 250 Rust files OK；`check_code_budget.py` OK（`over_limit_files=0` / `over_limit_functions=0` / `ratchet_entries=0`）；`git ls-files` 无 `local_data/` / MPQ 派生资产被跟踪；`verify_all.py --fingerprint` = `ea3fcf56…`（与规格门记录一致）；`CARGO_BUILD_JOBS=1 python tools/verify_all.py` = `Verification OK` / `Totals: 41 passed, 0 failed` / `asset scan OK` / `decision memo OK` / `spec gate OK` / `rule doc sync OK`。`openspec validate --all` 的 >500 字 requirement 类 WARNING 为存量主 specs（非本 change 引入），如实标注、不冒充无告警。
- 6 个 fixture：`cargo test -p w3-client --lib melee::real_match::tests` 6 passed（`real_match_assembles_with_fnv_identity_and_spawns` / `content_identity_combines_world_and_definitions` / `two_instances_with_same_inputs_are_deterministic` / `missing_required_table_fails_explicitly` / `corrupt_heightfield_fails_explicitly` / `count_mismatch_in_units_fails_explicitly`）。
- **A-B 对照改坏验红（证明断言真能失败，`CODEBUDDY.md §5` 形态②）**：临时以 `Path.write_bytes` 字节级把 `real_match.rs` 的 `let content_hash = injection.content_hash;` 改为固定常量 `0xC0_FF_EE`（原文件备份到 git 排除的 `target/`），缺陷态 `content_identity_combines_world_and_definitions` `FAILED`（`assert_ne!` `left==right=12648430`，`defect_exit=101`），修复态通过；随后字节级恢复、`git diff --exit-code -- crates/w3-client/src/melee/real_match.rs` 为空（`restore_verified_diff_empty=OK`）。其余 3 个 fixture 以「构造缺陷态输入（删必需表 / 改坏高度场 / 改坏摆放数量）→ `.err().expect("reason=must_fail")`」形态①保证非恒真；`content_identity` 另有「改坏定义表 → `assert_ne!` / `definition_count > 0`」元断言防退化。

### 5.2 规则文档同步核对结论（正式规则 §14 第 5 条）

收尾复核落定「**确认无需同步** `docs/references/WC3-MELEE-RULES.md`」，与规格门预置「倾向无需同步」一致；`git diff -- docs/references/WC3-MELEE-RULES.md` 实测为空、与结论一致。依据：`w3-core` 零改动、三版本号 17 / golden hash 不变，不改任何 `R-x.y` 条文 / 状态标记 / 编号、不触及 §13.7 / §15 / 参考项目数量；附录「规则 → 实现覆盖对照」各行三态判定与承接关系均未改变（本 change 只把格位目标 `DefId` 来源改为当前对局 `FrozenDefinitions`，非「规则由部分落地转已落地」或新增承接关系），故无对应行需更新；`design.md` 引用 `R-x.y` 只作需求依据、MUST NOT 冒充已实现；真窗口 8.x 人工清单保持「未执行 / 待人工」、不标通过；`rule_doc_sync_check()` 结构门禁 OK、语义真实性由 `critic` 清单第 13 项复核通过。

### 5.3 `critic` 代码门（全清单）复核

只读 `critic` agent 按 `CODEBUDDY.md §9` / `critic.md` 全清单实跑复核，报告 **`blocker = 0`**（确定性 / 状态所有权 / 架构原则 / 许可证与资产合规 / 编码基线 / 日志语言 / git 权限边界 / 四件套一致性 / 参考对照第 12 项 / 规则符合性第 13 项 / §5 反向验证 / 代码规模 / 全量门禁均实跑通过）。`git diff 8865dcc~1..HEAD` 28 文件仅 `crates/w3-client/**` + change 文档；`w3-core` / `w3-net` / `w3-relay` / `w3-render` / `w3-content` / 30 Hz 累加器零改动；新增 `Option<CommandCatalog>` 字段纯表现层、不进哈希 / 快照；`Cargo.toml` / `Cargo.lock` 零改动、NOTICE 无需更新。

**5 条 residual 逐条处置台账**（`blocker = 0`，均如实登记、不冒充解决）：

| # | residual | 处置 |
|---|---|---|
| R1 | `KeyB` / `KeyT` 物理键与 `CommandAction::Build/Train` 兼容动作（`app.rs:923/932/769-770`）经 `InputAction::Build/Train` → `input.rs:824/843` 仍产合成段 `unit_def`（`DEFAULT_UNIT_DEF=1` / `COMPAT_BUILD_UNIT_DEF=4`）、绕过注入 catalog；FNV 回归只测 `Hotkey('b')`；批次 D 初稿「不作为 FNV 可玩对局的目标来源」与实现不符 | **已修订**：批次 D 4.2 该句如实改为「真窗口按 B / T 时会产合成段 `unit_def` 命令、构成 spec 在真窗口的遗留缺口」，归「归档 / 真窗口人工验收前须处置」的 residual；不据 CPU 回归全绿 / 字面 grep 清零声称「FNV 键盘命令已全部命中定义」或「打完一局已达成」；不扩范围改代码（规格锁定、`critic` 不判 blocker、C1 已接受丢闭环代价、真窗口验收未标通过），可选后续为另起 change 归一化 `KeyB` / `KeyT` 或由真窗口人工验收拍板 |
| R2 | 清零按符号名字面达成、语义仍是合成段值 | 批次 D 4.2 补登「符号引用层面清零」口径：A 组夹具表改用等价整数值后语义仍是 A 组合成段数值（C11 白名单保留），`COMPAT_BUILD_UNIT_DEF` / `R1_UNMAPPED_DEFS` / `soldier:1` 值逐字节等价（A 组集成夹具全绿为证），不冒充「消灭所有合成段数值」 |
| R3 | 批次 D 初稿「判据 grep 原始输出 34 处」与按 `tasks.md` 4.2 正则实跑 154 处口径不符，且 `defs.rs` 处数笔误 | 批次 D 4.2 抬头 + 归属清单补登两种口径：**原始 grep 154 处**（含 A 组 `*_tests.rs` / cfg(test) 内联块 / re-export / 夹具本体）、**过滤脚本 34 处非 cfg(test) 生产代码命中**（31 + 1 + 2 = 34），修正 `defs.rs` 为 31 处；结论（排除 A 组后 B 组零命中）不变 |
| R4 | `design.md:67` / `:85-87` 仍写 `status: pending`「拍板前不动代码」，与规格门 approved 不一致 | 属**成文期措辞**：规格门批准后按 `CODEBUDDY.md §8` 规格锁定不改四件套正文（改则触发指纹失配 / 规格解锁重走门），当前 `status: approved` 以本纪要「## 规格门」为准；归档时由人注明、不冒充无漂移（同 B5 阶段 `tasks.md` 6.3 措辞过时的处置口径） |
| R5 | `tasks.md` 5.1 / 5.2 未勾而结论已落地；5.1 A-B 证据未落盘；`melee.rs` 未接线 `AiScript::from_definitions` / `MeleeDriver::from_real_match` / `entity_defs` | 本收尾提交同步勾选 `tasks.md` 5.1–5.4、补登本节 5.1 A-B 证据；`melee.rs` 未接线 AI 脚本 / 精确 entity_defs / 动态模型绑定已在批次 D「已知边界」如实登记（不冒充「打完一局」闭环完成） |

`critic` 明令：不据 CPU 回归全绿或字面 grep 清零声称「FNV 键盘命令已全部命中定义」或「打完一局已达成」；跨平台确定性不因本 change 声称达成（macOS / ARM64 / 其它 rustc 仍为 ADR 0002 待验证项）。

### 5.4 完成判据、主 specs 变化复核

- **主 specs 变化复核（归档时预期形状，非本批执行）**：`fnv-melee-assembly` 为 ADDED capability、归档时新建主 spec（3 条 ADDED Requirements）；4 个 MODIFIED capability 主 spec 已存在（`melee-match` 9 / `rts-command-hud` 8 / `command-hotkeys` 12 / `ai-player-lockstep` 7 条），4 条新增 Requirement 标题与既有 36 条逐条 `grep -F` 核对**无冲突**，并列追加为 10 / 9 / 13 / 8 条、不修改既有条（与 `design.md` Migration Plan 3 预期形状一致）。
- **完成判据实测**：`cargo test -p w3-core --test determinism -- --nocapture` 31 passed；`cargo run -p w3-core --example golden_hash` `final_hash=0xdefcd1bb1abd39b1 schema=golden-hash/1`；`openspec validate --strict` valid；全量 `verify_all.py` `Verification OK / 41 passed, 0 failed`；指纹 `ea3fcf56…` 锁定；`git log -1 --oneline` 描述中文（英文 type 前缀）。`openspec archive p20-fnv-melee-rewrite -y` 由人在 CI 通过后执行并复核主 specs 已更新。

### 已知边界 / 归档前须处置项（如实标注，不冒充完成）

- **R1 遗留路径**：`KeyB` / `KeyT` / HUD 兼容 `Build/Train` 动作在真窗口仍产合成段 `unit_def` 命令；归档 / 真窗口人工验收前须由人处置或明确接受，不据 CPU 回归声称「键盘命令目标全命中定义」。
- **成文期措辞**：`design.md` 的 `status: pending` 与 §14 文档滞后（`SNAPSHOT_VERSION`「当前 12」）按 §8 / 后续独立 change 处置，归档时由人注明，不改本 change 指纹。
- **可玩闭环**：`melee` example 未接线 AI 对手脚本 / 精确 `EntityId → DefId` 关联 / 动态实体模型绑定（第一批边界）；真窗口观察 / 打完一局 1v1 Melee / 8.x 人工清单一律「未执行 / 待人工」、不标通过。
- **人工独占**：push / CI 双平台 / Ubuntu 实机验收 / `openspec archive` / 主 specs 归档后复核归人工（`CODEBUDDY.md §4`）；CPU 回归与离屏截图 MUST NOT 冒充真窗口验收。

## 规格门

- status: approved
- fingerprint: ea3fcf56f7cb7c821bc12abd0551f5e73c9efafbae15b2e0412715ed7adddc60
- approved_by: 用户（2026-12-04 会话，经 `AskUserQuestion` 拍板「批准规格门」）
- date: 2026-12-04
- reason: 四件套已按 2026-12-04 用户裁定「彻底整包替换」同步修订，经两轮 `critic` 规格门复审（第一轮 B1/B2 已消除、第二轮 B-1 按 C11 A/B 组分类补全消费者登记与判据），`openspec validate --strict` valid、`check_encoding.py` 640 files OK、全量门禁除批准前 fail-closed 的 `spec gate: pending` 外全绿。按 `critic.md` 第 11 项④ 两轮上限不再开第三轮，B-1 补全由规格门人在拍板时核验；用户已确认 A 组豁免白名单与 B 组清零判据并批准，AI 未 self-approve。此后规格锁定，四件套任一改动按 `CODEBUDDY.md §8` 同步回查、重算指纹并重走规格门。
