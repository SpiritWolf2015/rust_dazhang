## 决策

### D1 波次决策落在既有 `run_ai` 重算接缝、不新增决策源

承接子 change 2 规格门拍板的形态①「冻结定义只读分派」，把 captain 编组、`attackPass`、`pickTarget` 与英雄复活 row 接入 `run_ai` 从 `defs` 只读消费难度的同一接缝；编组 / 进攻 / 复活命令仍经 `validate_gameplay_command` + `apply_gameplay` 同一门。业务规则 `R12.7` / `R12.2` / `R9.3`，核实状态 `[取舍]`（本项目架构决定；`openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5 已裁决）。参考对照报告复用伞 change 总纲 `design.md`「## 参考项目对照」K1–K12（T4 / T7、固定提交 `f66d2830`）并逐锚复核，缺口回到人拍板、不臆造。

- **ADR 0002 影响**：整数帧 30 Hz、稳定 `EntityId` / `PlayerId` 序、FNV-1a 状态哈希与 `SNAPSHOT_VERSION` 29 快照口径不变；决策不进联机 `CommandBatch` / 回放字节、不新增第二套随机流；未注入态中性回落逐字节不变。跨平台确定性影响：各端以同一冻结定义重算同一阶梯与编组序，不引入墙钟 / 浮点 dt / 私有随机流，不新增待验证面。
- **备选**：① 权威侧算好波次命令注入 lockstep 帧流 → 否，与 §0.3 T5 及 `R12.2` 相悖；② 另立 captain 决策线程 → 否，第二套 AI 决策源；③ 改 `MeleeConfig` 携带波次计划 → 否，ADR 0005 canonical 与三版本号代价。
- **架构原则**：唯一状态所有者、显式失败不静默降级、DIP（决策器只读注入）、SRP（波次层单一职责）。

### D2 六级 `pickTarget` 阶梯与整数帧波次时钟

`openwar3/docs/melee-ai.md:189-205` 的 The captain 段给出 `SingleMeleeAttack` 六级 ladder（城镇受威胁 → `needs_exp` → 拒敌扩张（`IsTowered` / `expSeen`） → 攻城且白天或空军打主基地 → 等级窗口野怪 → 次要营地 → 兜底主基地）与 35% 撤退 / 70% 复原；`openwar3/src/ai/index.ts:272-404` 的 `attackPass` / `tickIdle` / `pickTarget` 给出 captain 单组状态机与该阶梯的实现顺序；`:37-40` 的 `NEWBIE_FIRST_WAVE_DELAY=240` / `NEWBIE_WAVE_GAP=60` 给出 newbie 首波与波间隔。核实状态 `[已核]`（固定提交 `f66d2830` 逐锚打开）；`ATTACK_PERIOD=1` 浮点秒与分数错峰一律换算 30 Hz 整数帧周期（`openwar3/src/ai/index.ts:25-56,167-173`）。业务规则 `R12.7` / `R1.1`。

- **ADR 0002 影响**：阶梯按稳定次序短路求值、遍历按稳定 `EntityId` / `PlayerId` 序；不改 `step()` 帧阶段、不新增旁路。跨平台确定性影响：稳定遍历序消除平台间容器迭代差，整数帧周期消除浮点 dt 累积差。
- **备选**：① 照搬浮点秒 dt 与分数错峰 → 否，ADR 0002；② 借 `GetMegaTarget` / `GetAllianceTarget`（上游明言未移植）→ 否，需敌方军力估计与 AI 间协商通道，属参考缺口不臆造；③ 用当前资源动态重排阶梯 → 否，帧内不稳定序。
- **架构原则**：正确性 / 确定性优先、LoD（只经既有门）、显式失败不静默降级。

### D3 英雄作为 build row 按复活价计价，随机流只读不推进

`openwar3/docs/melee-ai.md:64-98` 明确「A dead hero is a build row, and it is priced as a REVIVAL」：复活中队列必须计入 census、按 `originalCost × (ReviveBaseFactor + ReviveLevelFactor × (level−1))` 且封顶 `HeroMaxReviveCostGold` 计价，否则会重复请求或错预留资源；`openwar3/src/ai/aiPlayer.ts:2402-2419` 的 `pickMeleeHero` 给出三 / 四英雄池洗牌形状。本项目只接语义形状，复活系数 / 等级 / 阈值 `[待核]` 由 ADR 0004 运行时注入；英雄池洗牌 MUST 只读既有 match-owned 主 LCG 当前值、不推进（`openwar3` 的私有 Park–Miller 流明确不借）。核实状态 `[已核]`（形状）与 `[待核]`（数值真值：由 `content-owner` + 人工以本机合法导出表核对后运行时注入，AI 不代签）；随机流处置属 `[取舍]`。业务规则 `R12.7` / `R9.3` / `R3.2`。

- **ADR 0002 影响**：优先复用 `AiState` 既有日程与队列字段、不新增权威运行态字段、不进哈希 / 快照新段、不 bump 三版本号；若确需新增字段则按 `CODEBUDDY.md §5` 四处同步、29→30、golden hash 重取与改坏验红。跨平台确定性影响：不新增随机流即不新增哈希 / 快照字段，注入值经 `defs_hash` / `content_hash` 同源核对。
- **备选**：① 引入 `openwar3/src/ai/aiPlayer.ts:331-352` 的私有 Park–Miller 流 → 否，各端重算下新增随机流须进哈希 / 快照且不改既有主流语义；② 复活按基地价预留 → 否，低等级过度预留 / 高等级预留不足（上游已记为真实缺陷）；③ 把社区经验复活系数写死 → 否，ADR 0004。
- **架构原则**：唯一状态所有者、冻结输入边界、CARP（组合既有命令门与查表）。

### D4 反向验证与决策不进帧流为验收硬线

新增回归 MUST 含形态①反例元断言：决策进 `CommandBatch` / 第二套决策源或随机流 / 英雄池推进主 LCG / 复活按基地价 / newbie 越权回落 / 不可移动实体收到 `Move` 全部验红，修复态通过。核实状态 `[取舍]`（`CODEBUDDY.md §5` 反向验证硬门禁）。业务规则 `R12.2` / `R12.4` / `R12.7`。

- **ADR 0002 影响**：`cargo test -p w3-core --test determinism` 必须全绿，golden hash 未注入态不变。跨平台确定性影响：回归同时验证两端同源，macOS / ARM64 / 其它 rustc 版本仍属待人工 / 待 VM、不声称全平台达成。
- **备选**：① 只跑全绿回归不做反例 → 否，`CODEBUDDY.md §5` 明确「仅全绿不构成验证」；② 用 A-B 对照但丢弃命令输出 → 否，证据形态不合规。
- **架构原则**：显式失败不静默降级、正确性问题先于性能。

## 架构设计原则对照

- 正确性 / 确定性优先：整数帧、稳定序；`openwar3` 的浮点秒 / 分数错峰一律换算整数帧周期。
- 唯一状态所有者：`w3-core` 仍为权威状态唯一持有者，`run_ai` 仍为唯一 AI 决策源；波次状态不另立第二套账本。
- 分层依赖：`w3-core` 零依赖，不反向依赖 `w3-content` / `render` / `ui` / `audio` / `net`。
- 只读参考不复制代码：`openwar3`（MIT）只借实现逻辑、用 Rust 重写等价功能、不复制 TypeScript 源文件、不引入依赖 / 子模块；`W3AndroidEngine`（AGPLv3）只作补充、优先级更低。

## 参考项目对照

命中 `docs/references/UPSTREAM.md` 矩阵 **T4**（`openwar3` 为玩法 / 技能语义主参考）与 **T7**（AI 与 HUD 交互工程实践、`docs/melee-ai.md` / `src/ai/`）。按「参考优先级」以 `openwar3` 为主参考且**优先级高于** `W3AndroidEngine`（AGPLv3，仅借鉴语义、禁止复制代码）；业务规则仍以 `WC3-MELEE-RULES.md` 的 `R-x.y` 为唯一权威，数值真值仍运行时读本机合法导出表（ADR 0004），`openwar3` README / docs 自述结论一律 `[待核]`、不冒充本项目已验证事实。下列锚均为固定提交 `f66d2830` 下真实可打开的行；参考对照报告复用伞 change 总纲 K1–K12 的已核锚，缺口（如 `GetMegaTarget` / `GetAllianceTarget` 未移植）如实登记并回到人拍板。

| 结论 | 锚 | 借鉴 | 不借鉴 / 边界 |
|---|---|---|---|
| K1 `[已核]` 英雄死亡即 build row、按复活价计价 | `openwar3/docs/melee-ai.md:64-98` | 复活队列计入 census、按等级计价且封顶、避免重复请求与错误预留 | 复活系数 / 等级阈值 `[待核]` 按 ADR 0004 运行时注入，不冻结编译期常量；不改 `WC3-MELEE-RULES.md` 的 `R-x.y` 条文，`R9.3` 走既有命令面与资源结算 |
| K2 `[已核]` captain 六级 ladder 与撤退门槛 | `openwar3/docs/melee-ai.md:189-205` | `SingleMeleeAttack` 六级稳定次序、35% 撤退 / 70% 复原、`exp_seen` 耐心计数 | 上游明言未移植的 `GetMegaTarget` / `GetAllianceTarget` / `PurchaseZeppelin` 属参考缺口，不臆造；不复制文档 / 源文件（MIT 只读、ADR 0001） |
| K3 `[已核]` newbie 首波延迟与波间隔 | `openwar3/src/ai/index.ts:37-40` | 240 秒首波 / 60 秒波间隔的形状（easy 坐视四分钟才出第一波） | 秒数 `[待核]` 社区经验值，换算 30 Hz 整数帧并按 `difficulty_rule()` 查表注入，不照搬浮点秒 dt |
| K4 `[已核]` captain 状态机与 pickTarget 实现顺序 | `openwar3/src/ai/index.ts:272-404` | `attackPass` / `tickIdle` / `pickTarget` 的单组状态机与阶梯短路顺序 | `ATTACK_PERIOD=1` 浮点秒与分数错峰换算整数帧；不改 `step()` 帧阶段、不新增旁路；`R1.1` 不可移动实体不进 `Move` |
| K5 `[已核]` 英雄池洗牌形状 | `openwar3/src/ai/aiPlayer.ts:2402-2419` | `pickMeleeHero` 三 / 四英雄池、按 `last` 交换抽取的顺序形状 | 不引入 `openwar3/src/ai/aiPlayer.ts:331-352` 的私有 Park–Miller 随机流；本项目只读既有 match-owned 主 LCG 当前值、不推进 |
| K6 `[已核]` 决策分 pass 与独立时钟 | `openwar3/src/ai/index.ts:25-56,167-173,248-266`、`openwar3/src/ai/casting.ts:45` | 建造 / 进攻 / 施法三条独立时钟的稳定顺序 | 浮点秒周期换算整数帧；不新增第二套 AI 决策源 |
| K7 `[取舍]` 决策源与形态① | `openspec/specs/ai-player-lockstep/spec.md:7-20`、`WC3-MELEE-RULES.md` §0.3 T5、伞 change 总纲 `design.md` D3 / K7 / K11 | 各端 `run_ai` 重算、难度作冻结输入只读分派、决策不进联机 `CommandBatch` | 不借 `openwar3/docs/melee-ai.md:509-526` 的 authority-side 单端决策 + 命令下发；优先级裁决按 `UPSTREAM.md`「参考优先级」 |

## 验证方式

- `openspec validate ai-captain-waves`、`python tools/scripts/verify_all.py --fingerprint ai-captain-waves` 回填指纹、`python tools/scripts/check_encoding.py`。
- Debian13 VM：`cargo fmt --all`、`cargo fmt --all -- --check`、`cargo test -p w3-core --lib`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py`；新增回归含形态①反例元断言、未注入态 golden hash 不变。
- 真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」，AI 不代签。
