# Spec Delta

## ADDED Requirements

### Requirement: 本机合法导出表产出与 schema 校验

系统 SHALL 用玩家本机合法 1.27a 的 4 个 MPQ 经自研 `w3-export --defs-dir` 导出完整必需表到 git 排除的 `local_data/`，MUST 校验 `SlkTable::validate()` 与 `recordCount` 恒等于 `records` 长度；产物 MUST NOT 入库。业务规则 `WC3-MELEE-RULES.md` `R12.2` / `R12.4` / `S4`，相关 ADR 0001 / 0002 / 0004；本批为内容 / 导出层核对能力、三态「部分落地」不升级。

#### Scenario: 4 MPQ 优先级合并导出与 validate（R12.2 / R12.4 / ADR 0001 / ADR 0004）

- **WHEN** 按 `docs/references/EXPORT-YAML-SCHEMA.md:72-82` 多 MPQ 优先级（`:79` 4 归档序列 `war3.mpq → War3x.mpq → War3xLocal.mpq → War3Patch.mpq`、patch 最后、后者覆盖前者、只「文件不存在」才回退、其它解码错误立即失败不静默降级）用 `/public/war3-1.27a` 的 4 个 MPQ 跑 `cargo run -p w3-export -- --mpq <war3.mpq> --mpq <War3x.mpq> --mpq <War3xLocal.mpq> --mpq <War3Patch.mpq> --defs-dir local_data/tables`（`config.toml.example:61` 是 2 归档最小化示例，本批按 `docs/references/EXPORT-YAML-SCHEMA.md:79` 用 4 归档序列；不依赖外部 Python）
- **THEN** 系统 SHALL 一次产出 `crates/w3-app/tests/required_export_tables.rs:16-33` 的 `REQUIRED` 所列 8 张 `Units/*.yaml`（含 `Units/AbilityData.yaml`）+ 8 张 `Misc/*.yaml`（`crates/w3-client/src/melee/real_match_tests.rs:13` 同口径），`SlkTable::validate()` MUST 通过、`recordCount` MUST 恒等于 `records` 长度（0 豁免）；`SlkTable` YAML schema 为 `source` / `headers` / `recordCount` / `records`、一律字符串不做数值 / 布尔推断（`EXPORT-YAML-SCHEMA.md:24-47,88`）；`docs/references/EXPORT-YAML-SCHEMA.md:95` 标题「12 张必需表」与 `:99-100` 表内 8+8=16 不自洽属文档口径待订正、以代码契约为准、归 `docs-owner` 处置、不替权威文档拍板计数；产物 MUST 只留 VM 本机 `local_data/`（`.gitignore:15,26,27,42,72` 已排除 `config.toml` / `*.mpq` / `*.slk` / `/local_data/`）、MUST NOT 入库（ADR 0001 / 0004）；验证见 `tasks.md` 1.1 / 1.2 / 5.1。

### Requirement: 可选自定义 schema txt 表与零真值核对报告

系统 SHALL 提供按主键匹配、不依赖行序的换表核对能力（区分新增 / 删除记录、新增 / 删除字段、已有字段值变化），MUST 令主键缺失 / 重复显式失败、比较不改输入；报告 SHALL 只含列名 / 枚举 / 计数 / 分档 / 核对方法与可复核证据锚，MUST NOT 含具体技能名 / rawcode / 数值真值。业务规则 `R6` / `R12.2`，相关 ADR 0001 / 0004。

#### Scenario: 按主键比较与报告零真值（R6 / R12.2 / ADR 0001 / ADR 0004）

- **WHEN** 核对脚本（跨平台 Python 放 `tools/scripts/*.py`，`os.name` 判平台差异、运行输出英文 / 注释中文、不写 `.ps1` / `.sh` / `.bat` / `.cmd`）对 `Units/AbilityData.yaml` 与 `Units/*MetaData.yaml` 做列名 / 枚举核对与换表比较
- **THEN** 系统 SHALL 按主键匹配、MUST NOT 依赖行序，MUST 区分新增 / 删除记录、新增 / 删除字段、已有字段值变化（借 `godot_warcraft3/tools/slk-export/README.md:7-16` 与 `tools/slk-export/src/compare-tables.mjs:5-45` 的「列名 + 主键 + 值变化分类」口径），主键缺失 / 重复 MUST 显式失败、比较 MUST NOT 改输入；列名字典只核 `cost1..` / `cool1..` / `dur1..` / `dataa1..datai1` / `targs1` / `hero` / `levels` / `reqLevel` / `levelSkip` / `Ucs1..4` 等列名与 `AbilityMetaData.slk` + `WorldEditStrings.txt` 的 `DataA..DataI` 解码结构 / `code` 分派键语义（`openwar3/docs/wc3-data-formats.md:85,117`、`tools/data-readme.md:171,175,179-184`），**不核具体数值真值结论**；报告 SHALL 沿用 `tools/scripts/gen_ability_audit.py` 与 `EXPORT-YAML-SCHEMA.md:44-47` 的 `AbilityAudit.yaml` 口径（只含计数 / 分档 / 关联单位数、写本机 `local_data/`、git 排除、不入库）、MUST NOT 含具体技能名 / 四字符 rawcode / 数值；`"-"` → NaN 与「缺列」→ 0 的区分、`d()` 兜底 ≠ 真值只作核对纪律格式对照（`openwar3/src/data/abilities.ts:2251-2278`、`src/sim/spells.ts:863-873`，均固定提交，[已核]）；验证见 `tasks.md` 2.1 / 2.2 / 2.3。

#### Scenario: 可选 txt 表不改 16 张必需表契约（R6 / R12.2 / ADR 0001 / ADR 0004）

- **WHEN** 为核对 `HeroAbilityLevelSkip` 等 txt 键而导出 `MiscGame.txt` / `WorldEditStrings.txt` 到本机
- **THEN** 系统 SHALL 复用 `crates/w3-export/src/export/txt.rs` 已有 txt 解析能力（`txt_tests.rs` 在）与 `EXPORT-YAML-SCHEMA.md:91-93` 自定义 schema（`[Section]` + `//` / `#` 注释 + `Key=Value`、统一输出 `SlkTable` 三列 `section` / `key` / `value`），MUST NOT 新增 16 张必需表契约（`:95-100` 明确 txt 不进必需表）；**本项目已有 `MiscGame.txt` 专用投射链但只覆盖 R5.3 七行伤害倍率**（`crates/w3-export/src/export/mod.rs:312-320` 可选输入、缺表回落中性空表；`misc.rs:127-137,174-205,394-401` 的 `DAMAGE_BONUS_KEYS` 七键 → `MechanismValues.yaml` 的 `damage_matrix`；`crates/w3-content/src/definitions.rs:1423-1428` 还原整数矩阵），它 MUST NOT 被写成「通用 txt 必需表消费路径」或「完全没有 `MiscGame.txt` 读取」；产物 MUST 只留本机、不入库；`UPSTREAM.md:114` 的「是否新增必需表 / 扩展该键消费路径」范围变化属设计待确认项、回到人拍板、不臆造；验证见 `tasks.md` 1.3 / 2.4。

### Requirement: A1 / A2 / B 三类拆分与不自行升级结论

系统 SHALL 把遗留 `[待核]` 数值真值分 A1 / A2 / B 三类登记并各给消法，MUST NOT 统一写成「本机导出表核对后运行时注入」，MUST NOT 自行把 `[待核]` 升级为 `[已核]` 或写死真值结论；A1 / A2 区分依据 MUST 标明 [取舍] 本项目导出 schema 约束、非上游事实。业务规则 `R6` / `R5.3` / `R12.4` / `S3`，相关 ADR 0001 / 0002 / 0004。

#### Scenario: A1 类 SLK 列与 ADR 0004 消法（R6 / R12.4 / ADR 0004）

- **WHEN** 核对 `reqLevel` / `levelSkip` 及四个 `d()` 保底对应的 `DataA..DataI` 槽位、`ACbc` 归并的 `Ucs1..4` 槽位
- **THEN** 系统 SHALL 登记为 A1 类（SLK 列、现有 16 张必需表已覆盖），消法写清「谁、用什么、怎么消」：由 `content-owner` + **人工**用本机合法 `Units/AbilityData.slk` / `AbilityMetaData.slk` / `WorldEditStrings.txt` 核对后运行时注入、不冻结进编译期常量（ADR 0004）；`reqLevel` / `levelSkip` 与 `openwar3/docs/wc3-data-formats.md:85` / `tools/data-readme.md:171` 列名互证、`dataa{L}..datai{L}` 空值语义按 `openwar3/src/data/abilities.ts:1688-1703,2247-2278` 只作格式对照，MUST NOT 据 `openwar3` 自述 / 实测结论冒充本项目已验证事实或 WC3 玩法 / 数值 / 规则事实（`UPSTREAM.md:104,106`）；结论 MUST 待人工拍板、不冒充已核；验证见 `tasks.md` 3.1。

#### Scenario: A2 类 txt 键范围前提与 B 类参考缺口（R6 / R5.3 / R12.4 / ADR 0004 / UPSTREAM.md:114）

- **WHEN** 核对 `HeroAbilityLevelSkip` 与 `POLARITY_DAMAGE_SHARE=0.5` / `CREEP_HERO_RESIST_LEVEL=6`
- **THEN** 系统 SHALL 把 `HeroAbilityLevelSkip` 登记为 A2 类（`Units\MiscGame.txt [Misc]` INI 键、非 SLK 列；`openwar3/src/data/gameplayConstants.ts:5-8,129-130`、`docs/wc3-data-formats.md:112-117`、`tools/verify-gameplay-constants.mjs:30-40` 的 `parseMiscIni` 确证非 SYLK）：该键既不在 16 张必需表契约、也不在现有 `DamageBonus*` 专用投射覆盖内，而**运行时注入槽位已存在**（`crates/w3-core/src/ability_deep_predicate_helpers.rs:607-614` 的 `slot_fallback` / `required_level` / `level_skip` 标「运行时注入，不冻结」、`:613` 点名该键、`:54-60` 模块头并列 [待核]）；缺的是「该键 → `level_skip` 槽位」的导出 / 消费路径，故 MUST 登记「是否新增 txt 必需表 / 扩展该键消费路径」为范围前提与设计待确认项（`【待确认】`）、按 `UPSTREAM.md:114` 回人拍板，MUST NOT 写成「由现有导出表核对后注入」「新建注入槽位」或「完全没有 `MiscGame.txt` 读取」；B 类（0.5 与 6）SHALL 登记为「无 SLK 导出列、[待核] + 参考缺口 + `【待确认】`」：`openwar3/src/sim/spells.ts:863-873`（`:865` 原文 "The tooltip's word, not a column"）、`:856-859`（patch 1.03 note）、`tools/verify-gameplay-constants.mjs:20,74,94,138,161,179` 的 `SOURCE` 固定 `gameplayConstants.ts`、`parseTsBlock` 只解析其 `export const` 块、从不核 `spells.ts`，故消法只能是原版客户端 tooltip / 字符串明文核对或保持合成中性值、按 `UPSTREAM.md:114` 回用户拍板，MUST NOT 写成「导出表核对后运行时注入」、不冒充已验证、不自作主张判定与 `WC3-MELEE-RULES.md` 的 `R-x.y` 口径；本批相对 C28 的真正增量是把既有消法里隐含的导出范围变化显式拍板（A2 扩展前提）与 B 类参考缺口登记，MUST NOT 写成「首次登记这些 [待核]」（C28 `decision-memo.md:47,61` 已有登记、列了 `MiscGame.txt` 但未写「需扩展导出契约 / 新增该键消费路径」）；验证见 `tasks.md` 3.2 / 3.3。

#### Scenario: 诚实边界与三态不升级（R6 / R12.4 / §8 / §3）

- **WHEN** 收口本批核对能力、证据与结论
- **THEN** 系统 SHALL 只登记「可复核的导出 / 核对能力与证据、结论待人工拍板」，按 `CODEBUDDY.md §8`「无证据项 MUST NOT 写成用户已确认、不拿沉默当授权」与 §3「`[待核]` 只留数值真值需本机导出数据 / 原版客户端核对、真窗口人工验收 / CI 双平台两类」；MUST NOT 把 `[待核]` 数值真值升级为 `[已核]`、写死结论、把真值写进编译期常量 / `FrozenDefinitions` 默认值 / 任何提交物；`[待核]` 只留 A1 / A2 / B 三类与真窗口人工验收 / CI 双平台；实现状态仍按 `WC3-MELEE-RULES.md` 附录三态判定「部分落地」、不升级、不冒充 213 个 code 逐项对齐或「规则已完整实现 / 已人工验收」；`R1.4` 特别校验编号（建筑 / 树木 / 金矿 / 资源点 MUST NOT 响应 `Move`）本批不涉及、口径不变；验证见 `tasks.md` 3.4 / 5.1。

### Requirement: `ACbc` 归并数据依据登记与结论待人工拍板

系统 SHALL 为 `ACbc` 归并登记来自本机合法导出表与只读参考项目的数据依据与证据锚，MUST NOT 静默归并、臆造或自行拍板登记独立 code。业务规则 `R6` / `S3`，相关 ADR 0001 / 0004；`healWave` 不在本批范围。

#### Scenario: ACbc 归并依据与结论待拍板（R6 / S3 / ADR 0001 / ADR 0004）

- **WHEN** 以 `AbilityMetaData.slk` + `WorldEditStrings.txt` 的 `code` 分派键 / `useSpecific` 槽位语义与本机合法 `Units/AbilityData.yaml` 核对 `ACbc`
- **THEN** 系统 SHALL 登记「`openwar3/tools/data-readme.md:175`（"The decoder ring"）、`:179-184`（"`code` is the dispatch key"；"`DataA..DataI` mean nothing on their own"；"Two abilities sharing a `useSpecific` value share an engine implementation and column meaning"）与 `openwar3/src/sim/spells.ts:897`（`ACbc` 仅注释列为 `ANbf` BREATH 族 creep 技能、注册表无独立键）只证槽位语义共享、不给数值真值」的数据依据与证据锚；`WarsmashModEngine`（AGPLv3）`MutableObjectData.java:411-428` 的 `urac`/`arac`/`frac`/`grac` 仅作 race 字段语义参考、禁止复制代码、不引 Java / LibGDX 依赖；`ACbc` 归并是否登记独立 code 属 C26 待确认项（C26 `decision-memo.md:43`「本机合法导出表核对 + 人拍板」）、结论 MUST 待人工拍板、不静默归并、不臆造；`healWave` MUST NOT 纳入本批；验证见 `tasks.md` 4.1。

### Requirement: 确定性契约零影响、零资产入库与文档同步诚实边界

系统 SHALL 保持确定性契约、内容身份与资产合规边界零改动，MUST 如实登记 golden hash 口径；规则 / 移植文档同步结论 SHALL 成文期给「需同步」、MUST NOT 预填执行结论与验证数字。业务规则 `R12.2` / `R12.4` / §14 第 5 条，相关 ADR 0001 / 0002 / 0004 / 0005。

#### Scenario: 三版本号 / 四处同步 / 内容身份零改动（R12.2 / R12.4 / ADR 0002 / ADR 0005）

- **WHEN** 本批导出 / 核对能力落地并与既有确定性契约并跑
- **THEN** 系统 SHALL 不新增 / 不改 `w3-core` 权威状态、不 bump 三版本号 `SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION`（仍 29）、不改四处同步（`compute_state_hash` / 由 `SNAPSHOT_VERSION` 定义的快照 / `restore_snapshot` / `first_difference()`）/ `compute_defs_hash` 布局与内容身份 / `SPELLAPI_PRIMITIVE_RULES` 244 条·188 code / `SpellApiAction` 37 变体 / `EffectKind` / `BehaviorKind` 码表与 `effect_kind_code()` 码 0–20 / `HEADER_LEN == 25` / ADR 0005 canonical 线格式；编译期静态表按 C9 先例不进 `compute_defs_hash`（已知限制）；`w3-content` 原始 `f64` 坐标仍是冻结输入、不进快照与哈希；`w3-core` MUST NOT 依赖 `w3-content` / 上层；golden hash 按 C14–C28 口径若实现不涉及权威态变化则如实登记「不重取 / 沿用 29 基线」、MUST NOT 冒充逐字节不变也不冒充已换值；本批不改 `crates/w3-core/` 确定性代码、无 `tests/determinism.rs` 重跑义务，实施期若触及确定性代码 MUST 重跑 `cargo test -p w3-core --test determinism`；**C20–C28 九个 active change 与归档件 MUST 零改动**（会解锁规格门重审、九指纹失配）；验证见 `tasks.md` 5.1 / 5.2。

#### Scenario: 零资产扫描与规则 / 移植文档同步诚实边界（R12.2 / §14 第 5 条 / ADR 0001）

- **WHEN** 收尾做零资产扫描、玩法规则文档同步核对与移植文档同步登记
- **THEN** 系统 SHALL 令 `git ls-files` 无 MPQ / SLK / 派生导出数据 / `local_data/`、`config.toml` gitignored（`.gitignore:15,26,27,42,72`，`verify_all.py::asset_scan()`），入库的只有自研工具代码 / schema 文档 / 跨平台 Python 核对脚本 / 只含列名·枚举·计数·分档·证据锚的报告（ADR 0001 2026-12-26 复核记录）；玩法 change 收尾 SHALL 按 `WC3-MELEE-RULES.md §14` 第 5 条给「## 规则文档同步」结论「需同步」并更新附录「规则 → 实现覆盖对照」与 §15 变更记录（成文期 MUST NOT 预填执行结论与验证数字、不冒充已执行），由 `verify_all.py::rule_doc_sync_check()` 把结构、由 `critic` 清单第 13 项复核语义；`docs/porting/**` 触及 token `openwar3`、归档前 MUST 由 `port-doc-syncer` 按 `config.yaml` 的 `rules.tasks` 移植文档契约（文档类别 / front matter `status` / `owner` / `token` / `updated` / `docs/porting/00-索引.md` 登记位置 / `check_porting_docs.py` 验证）同步并按 `CODEBUDDY.md §9` mermaid 规则补图（图按符号名定位、`路径:行号` 只作溯源锚、图围栏 ≤80 行、不贴上游代码片段）；真窗口人工验收 / CI 双平台归人工或 VM、不代签；VM 全量验收（`cargo test --workspace --no-fail-fast` / `cargo fmt --all -- --check` / 各 check 脚本 / `openspec validate --specs` / 本机只读结构校验）一律 Debian13 VM（`ssh vm-debian13-xfce-01`，`/srv/rust_dazhang`，cargo `/root/.cargo/bin/cargo`，`rust-toolchain.toml` 固定 1.101.0）；验证见 `tasks.md` 5.1 / 6.1 / 6.2 / 6.3。
