# Proposal

## Why

伞 change `ai-computer-full-completion-milestone` 的 `tasks.md` §2.10 与 §3 指定本子 change 承接**汇总验收、三类文档同步收口与总 change 归档**。前七类子 change 各自接入建造 / 经济 / 波次 / 施法 / 特权 / 四族策略 / 确定性回归，但十个子 change 的归档状态、主 specs 合并结果、总纲 tasks 全勾、三档 AI CPU 回归、三类文档同步结论与人工清单尚未汇总收口，总 change 不能归档。业务规则 `R12.7`（AI 玩家全部功能属 1.0 必做、MUST 复用既有 `SetAi` / `run_ai` 命令面、MUST NOT 旁路写权威状态）、`R12.2`（只传玩家输入命令、逐帧 checksum 与 `first_difference()` 检 desync）、`R12.4`（回放逐帧重放且哈希一致），可加 `R10.5`（迷雾为按玩家视角分槽的权威状态、进哈希 / 快照 / `first_difference()` / 恢复）与 `R1.1`（实体分类），1.0 范围 `S1`（局域网联机对战含真人 VS AI 敌人玩家、AI 玩家全部功能必做）；阶段沿用 P0–P6 已归档地基之后的 1.0 玩法收口、由既有 M6 承接，不新增里程碑编号。影响声明：ADR 0001（`openwar3` MIT 只读、用 Rust 重写等价逻辑、不复制源文件 / 不引入依赖、零资产）、ADR 0002（整数帧 30 Hz、稳定 `EntityId` 序、FNV-1a 状态哈希、`SNAPSHOT_VERSION` 29 快照、`defs_hash` / `content_hash`）、ADR 0004（`[待核]` 数值运行时读本机合法导出表、不冻结进编译期玩法常量）、ADR 0005（联机 `CommandBatch` canonical 不变、AI 决策不进帧流 / 回放字节）。

## What Changes

- **本批只做成文**：产出四件套 + `decision-memo.md`，定义汇总验收判据、三类文档同步收口清单、总 change 归档条件与人工边界；MUST NOT 以本子 change 自身的一条回归或一句「已完成」冒充十个子 change 已实施 / 已归档 / 规则已完整实现 / 人工验收已通过。
- **汇总验收判据**（收口时逐项核对）：十个子 change 归档并合并主 specs（主 `openspec/specs/ai-difficulty/spec.md` 等）、总纲 `tasks.md` §1 / §2 / §3 全勾；三档 AI CPU 回归、`cargo test -p w3-core --test determinism`、`cargo fmt --all -- --check`、三个知识库门禁与 `python3 tools/scripts/verify_all.py` 全绿；决策源唯一与不入联机帧流、未注入态逐字节不变、形态①反例元断言结论齐全；`R12.2` / `R12.4` / `R12.7` 与 `R10.5` 覆盖判定有据。
- **三类文档同步收口**（收口时由对应 owner 落盘，非本批成文动作）：① `docs/references/WC3-MELEE-RULES.md` §15 变更记录与附录「规则 → 实现覆盖对照」（按该文 §14 第 5 条，只追加实现状态、不改 `R-x.y` 条文正文 / S1–S6 / 参考项目数量；附录 R12.7 覆盖判定升级属人工拍板、未升级如实登记）；② `docs/porting/openwar3/**` 由 `port-doc-syncer` 按上游 token 就地刷新 details 条目 / 最近 `00-索引.md` 登记 / 对照表（九段结构、front matter、编号不重排）；③ `docs/analysis/core/**` 由 `analysis-doc-syncer` 按 `F:` owner 映射回写七段结构篇目 / 分组 `00-索引.md` 登记，`docs/INDEX.md` 逐文件登记与「改名 / 重定向表」由主 agent / `docs-owner` 同步。
- **人工清单如实标注、AI 不代签**：真窗口 `8.x` 人工清单、CI 双平台 `verify_all.py`、双平台 golden hash 逐字节比对、macOS / ARM64 / 其它 rustc 版本确定性一律「待人工 / 待 VM」；`WC3-MELEE-RULES.md` 附录 R12.7 覆盖判定升级由人工拍板；全部达标后才归档伞 change（总纲 `proposal.md:23` 归档条件 / `decision-memo.md` 停止条件）。
- 收口只合并 delta specs 与文档结论，MUST NOT 改权威状态 / 帧序 / 命令排序 / 哈希编码 / 快照字段集合、MUST NOT 新增权威运行态字段、MUST NOT bump 三版本号；沿用子 change 2 规格门拍板的**形态①「冻结定义只读分派」**；MUST NOT 把 AI 决策作为独立命令注入联机 `CommandBatch` / 回放字节、MUST NOT 新增第二套 AI 决策源或随机流。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `ai-player-lockstep`: 新增「三档 AI 里程碑汇总验收与三类文档同步收口」requirement，汇总归档条件与人工边界，不改既有 requirement 语义（与主 spec 既有 13 条及同批子 change 的 requirement 不重复）。

## Impact

- 只写本 change 四件套 + `decision-memo.md` 成文；收口期由对应 owner 落 `docs/references/WC3-MELEE-RULES.md` §15 / 附录、`docs/porting/openwar3/**`、`docs/analysis/core/**` 与 `docs/INDEX.md` 逐文件登记，并在总纲 `tasks.md` §3 勾选；本批不写 Rust / CI / 权限配置、不写游戏资产 / 真实导出 JSON。
- 门禁：`openspec validate ai-milestone-closure`、`python tools/scripts/check_encoding.py`、`python tools/scripts/verify_all.py` 的 Python 部分；收口期在 Debian13 VM 复核 `cargo fmt --all -- --check`、`cargo test -p w3-core --test determinism -- --nocapture`、`python3 tools/scripts/verify_all.py` 与三个知识库门禁。
- 确定性：收口不触碰 ADR 0002 契约；未注入态 golden hash 不变；三类文档为推导层 / 需求源，不进状态哈希 / 快照（ADR 0001 / ADR 0002）。
