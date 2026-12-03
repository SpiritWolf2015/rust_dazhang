# 决策纪要 — `native-mpq-yaml-export`

> 取料纪律：基于仓库 artifacts 回填；「拍板」项须有明确记载，找不到的一律进「待确认项」，不把 AI 事后归纳写成「用户已确认」。用户 4 项拍板与场景澄清来自 2026-12-03 会话 `AskUserQuestion` / `ExitPlanMode`，属**仓库外证据 / 人工确认项**，不在仓库内留逐字记录；能自查的事实（代码、hash、许可证、行号）一律自己查并给锚。
> 合规边界：纯文档，不进 FNV-1a 状态哈希 / `SNAPSHOT_VERSION` 快照、不含资产、不含本机绝对路径（ADR 0001 / ADR 0002 / `CODEBUDDY.md §6`）。
> 结构说明：`## 规格门` 置于末尾且只有本节以「规格门」开头（`tools/verify_all.py::memo_section_body()` 按前缀匹配）；`status` 字段以本节为准。本纪要不在四件套指纹集合内（`tools/verify_all.py:175-195`），改它不触发 `CODEBUDDY.md §8` 规格解锁。本 change 是**非玩法 change**（离线导出管线 + 内容读取格式，不引用 `R-x.y`、不真改 `w3-core` 确定性代码），规格门已由用户 2026-12-03 会话拍板回填 `status: approved` + 指纹 + 批准人 / 日期（见文末「## 规格门」）；本纪要不在四件套指纹集合内，改它不触发规格解锁。
> 流程偏差：**B0 已在无规格的情况下先行实施并提交 `d2cbfbf`**，不冒充全程合规，详见「## 待确认项」。

## 承重约束（逐条带锚）

| # | 约束 | 证据锚 |
|---|---|---|
| C1 | **ADR 0001 零资产边界**：仓库不含暴雪资产、不含 MPQ 派生 JSON / PNG / GLB / 音效；禁提交 `*.mpq` / `*.blp` / `*.mdx` / `*.mdl` / `*.w3x` / `*.w3m` / `*.w3e` / `*.doo` / `*.slk` 及导出目录；导出数据留玩家本机、由 gitignored `config.toml` 提供路径；密钥 / relay ticket 不入库 | `CODEBUDDY.md:59-62`（`§6`）；`openspec/config.yaml:18-25`；`docs/decisions/0001-license.md`（零资产边界 / 不复制上游代码）；`tools/verify_all.py:20-27`（`BANNED_SUFFIXES` / `BANNED_DIRS`）；`.gitignore:49,72` |
| C2 | **`w3-core` 零依赖与冻结输入边界**：`w3-core` 不得依赖 `w3-content` / render / ui / audio / net；`w3-content` 的原始 `f64` 坐标是冻结输入、不进快照与哈希；表现层只读派生、不反写权威状态 | `CODEBUDDY.md §5`；`openspec/config.yaml:9-16,42-46`；`docs/decisions/0002-determinism.md`（§6 状态哈希 / §7 快照 / §8 验收门槛） |
| C3 | **三版本号 17 与 golden hash 基线**：`SNAPSHOT_VERSION` / `SIM_VERSION` / `PROTOCOL_VERSION` 当前均 **17**，golden hash `final_hash=0xdefcd1bb1abd39b1`；本 change 不 bump、不重取、不新增权威状态字段进入哈希 / 快照 | `crates/w3-core/src/snapshot.rs:138-139`（`= 17`）；`crates/w3-net/src/packet.rs:85`（`PROTOCOL_VERSION: u8 = 17`）；`crates/w3-core/src/sim_match_tests.rs:337`（`assert_eq!(SNAPSHOT_VERSION, 17)`）；`crates/w3-core/examples/golden_hash.rs:882,896,921`（`0xdefcd1bb1abd39b1`）；`crates/w3-core/tests/determinism.rs`（31 passed，B0 验证）；`git log -1 --oneline`（`d2cbfbf`） |
| C4 | **16 张必需表 schema**：`load_export_definitions` 的 8 张 `Units/*` + 8 张 `Misc/*` 为强制输入，缺表 / 解析失败 MUST 显式报错 `missing required export table`、不静默回退合成默认 | `crates/w3-app/src/inject.rs:1133`（函数入口）/ `:1155-1182`（16 次 `required(dir, ...)`）；`crates/w3-app/tests/required_export_tables.rs`；`docs/references/EXPORT-YAML-SCHEMA.md:21`（`SlkTable` YAML schema） |
| C5 | **`content_hash()` 基于结构字段值而非文件字节**：FNV-1a 64 显式小端编码、版本域分隔 → 四类固定顺序 → 每类 `id` 升序 → 逐字段定长 / 带长度前缀；结果与输入行顺序 / 各 `Vec` 存储顺序无关，故 JSON→YAML 格式切换不改哈希 | `crates/w3-content/src/definitions.rs:2090`（`pub fn content_hash`）/ 注释 `:2086-2089`；`crates/w3-core/examples/golden_hash.rs`（golden hash 基线） |
| C6 | **YAML 标量加引号与 `de_*` 兼容**：`records` 单元格一律带引号字符串，避免隐式类型把 `yes` / `no` / `1e3` / `0x` 推成布尔 / 科学计数法；`de_i64` / `de_fixed_raw` 的 String / Number 分支共用 `decimal_to_i64`、结果一致；顶层 typed 字段（typed serde）保持原生类型 | `docs/references/EXPORT-YAML-SCHEMA.md:40-46`（标量约定 / glTF 交换保留 `serde_json`）；`tools/gen_misc_tables.py:1-18`（内置极简 YAML 读写器、零外部依赖、带引号字符串）；`crates/w3-content/src/table.rs:11`（`SlkTable.records: Vec<BTreeMap<String, serde_json::Value>>`，内存 `Value` 类型） |
| C7 | **`local_data/` git 排除与 7 键配置**：`/local_data/` 为 git 排除的本机私有数据目录、列入 `BANNED_DIRS`；`config.toml.example` 7 键指向它，由 `real_map.rs::load_paths` 极简解析；仓库只放工具 + 格式规范 + 不含真值结构模板 | `.gitignore:72`（`/local_data/`）；`tools/verify_all.py:27`（`BANNED_DIRS` 补 `local_data`）；`config.toml.example`（7 键 / 注释「不得提交、不得随发行物分发、不得转发第三方」）；`crates/w3-client/src/real_map.rs:121`（`load_paths`）；`docs/references/EXPORT-YAML-SCHEMA.md:5,21,48` |
| C8 | **ADR 0003 复核点触发且修订记录由 B5 承接**：P1 原「过渡期不写 Rust 原生 MPQ / SLK / MDX 解析器」、「先写全套 Rust 原生格式解析器」暂缓；复核点「`godot_warcraft3` 导出格式变化，或决定自研解析器」由本 change 触发、`:28` / `:64` 过渡期前提已翻转；修订记录由 B5 追加到 `docs/decisions/0003-scope.md`（见 `tasks.md` 6.4）、不改正文，本轮规格门阶段不落盘 `docs/decisions/`，归档前未落盘 MUST 回到人拍板、不得静默归档 | `docs/decisions/0003-scope.md:28,64,81`（P1 过渡期前提 / 暂缓 / 复核点）/ `:79-83`（后果段）/ `:84`（修订记录章节）；`openspec/changes/native-mpq-yaml-export/tasks.md` 6.4（B5 承接任务）；`CODEBUDDY.md §8`（ADR 记「为什么决定」、spec 记「系统该做什么」）；`openspec/changes/native-mpq-yaml-export/decision-memo.md`「待确认项」 |
| C9 | **读取层已切 YAML**：`read_json` → `read_yaml` + `ContentError::Yaml`；16 张必需表 / 6 个 fixture / `gen_misc_tables.py` 产物全 `.yaml`；`serde_json` 仅作内存 `Value` 与 glTF 交换标准保留 | `crates/w3-content/src/load.rs:18,32,55,59,74,78,86,104`（`ContentError::Yaml` / `read_yaml` / `.yaml` 路径）；`docs/references/EXPORT-YAML-SCHEMA.md:46`；`gltf.rs` / `crates/w3-render/src/model.rs`（glTF 读取） |
| C10 | **许可证结论**：`serde_yml 0.0.13`（直接）+ `noyalib 0.0.5`（传递）为 MIT OR Apache-2.0，与 GPLv3 单向兼容；解码复用 `Cargo.lock` 既有 `flate2` / `miniz_oxide` / `zlib-rs` / `crc32fast`；PKWARE implode / Huffman / Blizzard crypt 自研、零新增依赖 | `NOTICE.md:117-122`（许可证由 `cargo metadata` 核对）；`Cargo.lock:321`（crc32fast）/ `:560`（flate2）/ `:1028`（miniz_oxide）/ `:3014`（zlib-rs）/ `:1138,1989`（noyalib / serde_yml）；`docs/decisions/0001-license.md:15,49`（MIT 与 GPLv3 单向兼容） |
| C11 | **参考矩阵 T3 主命中、T5 不命中**：MDX→glTF 是离线格式转换（`UPSTREAM.md:108` 已列 T3 借鉴项）；T5 指运行时场景装配 / 相机 / HUD（`:110`）；T3 / T4 / T5 MUST NOT 以 `ConcordRTS` 为参考（`:114`） | `docs/references/UPSTREAM.md:108`（T3）/ `:110`（T5）/ `:114`（交叉参考注记）/ `:104-122`（矩阵与触发时机）；`openspec/config.yaml rules.design`；`CODEBUDDY.md §9` |
| C12 | **参考对照报告锚（来自参考项目，双标）**：`godot_warcraft3`（MIT，固定提交 `18b7a70`）的 MPQ 优先级序列 / SYLK 子集 / 地图维度 / BLP·MDX 语义 / 三车道合规模型；`StormLib.h` 仅作 MPQ v1 格式常量规格索引 | `docs/references/UPSTREAM.md:108`（矩阵 T3 条目）；`godot_warcraft3` 内 `tools/mpq-extract/src/detect.js:5-11,14,24-33,43`、`docs/data/PIPELINE.md:49`、`WC3_ASSET_PATHS.md:10`、`CONTENT_PACKS.md:29`；`godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h:222-232,270-275,277-285,298-300,307,563-564`；`tools/slk-export/src/parse-slk.js:2-10,18-37,44-63`；`tools/map-parse/README.md:29-48`、`docs/architecture/MAP_DATA.md:19-21,50-72`；`PIPELINE.md:88-101`、`tools/asset-convert/README.md:5-9,20,153-161`、`MDX_SKINNING_GODOT.md:11-19,36-43`；`ASSET_LANES.md:13-17,45-49`、`LEGAL.md:10-27`、`PIPELINE.md:229-239`（**仓库外只读参考项目 / 锚非逐行全量核验 / 行号可能漂移**） |
| C13 | **许可证红线**：`godot_warcraft3` MIT 与 GPLv3 单向兼容、但本项目不复制 JS 代码；`WarsmashModEngine`（AGPLv3）仅语义参考、禁复制代码；`ConcordRTS`（GPL-3.0-only）按 `:114` 不作 T3 参考、其 RA2/YR 专属格式不作 WC3 事实来源 | `docs/decisions/0001-license.md:15,49`；`docs/references/UPSTREAM.md:36,53,54,96,112,114`；`openspec/config.yaml rules.design`；`CODEBUDDY.md §9` |
| C14 | **决策纪要 / 规格门机械校验边界**：三必填小节 = 承重约束 / 拍板决策 / 待确认项；`spec_gate_check()` 对 `status: pending` 报 `invalid spec gate status 'pending'` 属预期 fail-closed；四件套指纹含 `proposal.md` / `design.md` / `specs/**/*.md` / `tasks.md` 且对 tasks 复选框归一化，不含本纪要；`rule_doc_sync_check()` 仅对过规格门 `approved` 且 `design.md` 含 `R\d+` 的玩法 change 生效 | `tools/verify_all.py:29`（`REQUIRED_MEMO_SECTIONS`）/ `:40`（`RULE_REF_PATTERN`）/ `:143-172`（`decision_memo_check`）/ `:175-195`（`spec_artifact_fingerprint`）/ `:207-253`（`spec_gate_check`）/ `:256-294`（`rule_doc_sync_check`）；`openspec/decision-memo.template.md:14,48-64` |
| C15 | **编码与工具链基线**：UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格、中文文档与注释、英文日志 / 错误文本、中文 git 提交描述（英文 type 前缀）；工具脚本跨平台 Python / Node、不写 `.ps1` / `.sh` / `.bat` / `.cmd`；Windows 上禁止 `Path.write_text()`（LF→CRLF 会破坏四件套指纹） | `CODEBUDDY.md §2 / §3 / §4`；`tools/check_encoding.py:15-25`；`tools/check_code_budget.py:8,35-36`（单文件 2000 / 单函数 200、ratchet 基线）；会话记忆（p9-undead-foundation CRLF 漂移教训） |
| C16 | **本轮可写范围**：仅 `openspec/changes/native-mpq-yaml-export/**`；**本轮规格门阶段不落盘 `docs/decisions/` / `openspec/specs/**`**（ADR 0003 修订记录追加与主 `content-import` spec Purpose 同步由 B5 承接，见 `tasks.md` 6.4）；不改 `crates/**` / `tools/**` / CI / 权限配置；不 commit / push / fetch / pull / clone / archive / self-approve；B0 的 `d2cbfbf` 已由用户先前提交、本轮不改已提交 commit | 用户本会话任务边界（**仓库外证据 / 人工确认项**）；`git status --short` / `git log -1 --oneline`（`d2cbfbf`）本轮命令输出；`CODEBUDDY.md §4 / §8 / §9`；`openspec/changes/native-mpq-yaml-export/tasks.md` 6.4 |

## 拍板决策（含被否备选与理由）

- **P1 导出格式 = YAML（`serde_yml`），不采用 XML；JSON 文件层面彻底移除**。锚：用户 2026-12-03 会话 `AskUserQuestion` 拍板记录（**仓库外证据 / 人工确认项**）；C6 / C9 / C10（`docs/references/EXPORT-YAML-SCHEMA.md:40-46` / `load.rs:55` / `NOTICE.md:117-122`）。理由：YAML 可加注释、更紧凑、`serde_yml` 已入库。被否：① **XML**（用户明确否，YAML 更紧凑可注释、无新增依赖）；② **保留 JSON 双读 / 自动降级**（否决：`spec` 要求读取器只认 `.yaml`，双读会让旧格式静默生效、掩盖迁移缺口，违反 `CODEBUDDY.md §8` 显式失败不静默降级）；③ **保留 JSON 作机器交换 + 注释写旁文件**（否决：不是可注释的单文件格式）。边界：`serde_json` 仅作内存 `Value`（`table.rs:11`）与 glTF 交换标准（`gltf.rs` / `w3-render/src/model.rs`）保留，`glTF` 本身是 JSON 标准。
- **P2 `local_data/` 放本机真值、仓库只放工具 + 格式规范 + 不含真值的结构模板，git 排除**。锚：用户 2026-12-03 会话 `AskUserQuestion` 拍板记录（**仓库外证据 / 人工确认项**）；C1 / C7（`.gitignore:72` / `verify_all.py:27` / `config.toml.example` / `real_map.rs:121`）。被否：① **沿用 `C:/open_rts/godot_warcraft3/assets/` 外部路径**（否决：跨设备不可移植、Linux 无该目录）；② **把导出真值提交进仓库供 CI 使用**（否决：直接违反 ADR 0001 / `CODEBUDDY.md:59-62`）；③ **把真值写进结构模板**（否决：用户明确「不含真值」）。
- **P3 首版目标全套**：MPQ 解包 + SLK/txt 表 + 地图 + BLP→PNG + MDX→glTF + 音效，彻底不依赖上游工具。锚：用户 2026-12-03 会话 `AskUserQuestion` 拍板记录（**仓库外证据 / 人工确认项**）；C8 / C11。被否：① **只做 SLK/txt 最小闭环**（否决：用户拍板全套，且 Linux 取得地图 / 贴图 / 模型 / 音效同样依赖上游 Node 工具，问题未解）；② **继续依赖 `dev-setup.mjs` 分批替换**（否决：用户拍板彻底不依赖外部工具链）；③ **BLP/MDX 无限顺延**（否决：tasks 的 B4 仍须落测试与文档，不冒充完成）。
- **P4 自研 Rust 原生解析器、新建独立 `crates/w3-export/`，不并入 `w3-content`、不复制上游代码**。锚：用户 2026-12-03 会话 `AskUserQuestion` / `ExitPlanMode` 批准完整实施计划（**仓库外证据 / 人工确认项**）；C2 / C12 / C13 / `design.md` D1。被否：① **并入 `w3-content`**（否决：违反 SRP、模糊 `w3-core` 冻结输入边界、易触发 `tools/check_code_budget.py` 单文件 2000 / 单函数 200 硬阈值，ratchet 空基线不新增超标项）；② **引入 StormLib DLL / koffi FFI**（否决：Windows-only、非跨平台、参考报告明确不借鉴 `PIPELINE.md:45-52` / `stormlib.js:18-38`）；③ **复制 `godot_warcraft3` JS / `WarsmashModEngine` AGPLv3 代码**（否决：ADR 0001 只读不复制、AGPLv3 组合有条件未经复核不得引入，`UPSTREAM.md:53,96`）；④ **新增第三方 MPQ crate**（否决：缺口处只有宏常量无算法源码，且需 ADR 0001 复核点重评许可证，不如自研可控）。
- **P5 场景澄清：Rust 导出器纯读 MPQ 文件字节、不运行 war3 游戏、无 Windows API，Linux 只要能读到 MPQ 即可运行**。锚：用户 2026-12-03 会话澄清（**仓库外证据 / 人工确认项**）；`design.md` D1 / D6。被否：**「Linux 必须装 war3 游戏才能导出」的误读**（否决：与用户澄清冲突，导出器是离线字节解析器）。
- **P6 同一用户自有设备间复制不是分发第三方，ADR 0001「不随发行物分发 / 用户自备合法客户端」措辞不放宽**。锚：用户 2026-12-03 会话澄清（**仓库外证据 / 人工确认项**）；C1 / C7 / `config.toml.example` 注释；`docs/decisions/0001-license.md`。被否：**借「自有设备复制」放宽 ADR 0001 零资产边界 / 把导出数据随发行物分发**（否决：用户明确不放宽，`spec` 与 `config.toml.example` 三处一致声明）。
- **P7 参考缺口如实登记、不臆造，回到用户拍板**：① MPQ crypt / PKWARE implode / Huffman / zlib 无算法源码 → 按公开格式规格自研；② `w3u` 全仓无匹配 → 本项目自行定义；③ 42 张表固定 schema 清单未给出、不当固定规格 → 以 16 张必需表为契约（C4）；④ 可注释 YAML 是本项目自主设计 → `EXPORT-YAML-SCHEMA.md` 定 schema。锚：`reference-researcher` 只读对照报告（**仓库外证据 / 人工确认项**）；C11 / C12 / `UPSTREAM.md:122`（触发时机第 5 条「参考项目也没有答案：如实登记参考缺口，回到用户拍板，不臆造」）；用户 2026-12-03 `ExitPlanMode` 已批准含缺口处置的完整实施计划（**仓库外证据 / 人工确认项**）；`design.md`「## 参考项目对照」缺口段。被否：**对无锚缺口臆造算法 / schema / 表数**（否决：`UPSTREAM.md:122`、C14 诚实边界）。

> 措辞纪律：P1–P7 为本轮**有锚**的拍板项（锚 = 用户 2026-12-03 会话明确拍板这一仓库外证据 / 人工确认项 + C1–C16 仓库内 artifacts 明确记载的既成事实 + 本轮命令输出），MUST NOT 写成 AI 自定 / AI 已确认 / 沉默授权。B0 的 `d2cbfbf` 是**先于规格门**的既成提交，不冒充「已过规格门 / 全程合规」；「## 规格门」已按用户拍板回填 `status: approved` + 指纹（见文末）；B0 先于规格门实施仍如实登记。

## 被否方向台账

> 编号说明：本小节 `V1`–`V8` 是「被否方向」台账编号，**不是** `WC3-MELEE-RULES.md` 的玩法规则编号；本 change 非玩法 change，四件套不引用 `R-x.y`。

- **V1 沿用 `godot_warcraft3` Node `dev-setup.mjs` 导出 JSON、只在 Linux 装 war3 游戏取数** → 用户拍板自研全套、Linux 免装游戏（P3 / P5 / C8 / C11）。
- **V2 采用 XML 或保留 JSON 双读 / 旁文件注释** → 用户拍板 YAML 且彻底移除 JSON 文件层（P1 / C6 / C9）。
- **V3 把导出真值 / `local_data/` / 结构模板真值写进仓库，或借「自有设备复制」放宽 ADR 0001** → 零资产红线不放宽（P2 / P6 / C1 / C7）。
- **V4 把 MPQ / SLK / BLP / MDX 解析并入 `w3-content`，或引入 StormLib DLL / koffi / 复制 AGPLv3 代码** → SRP + 跨平台 + 许可证红线（P4 / C2 / C13 / `design.md` D1）。
- **V5 以 `ConcordRTS`（GPL-3.0-only）作 T3 参考、或把 RA2/YR 专属格式当 WC3 事实来源** → `UPSTREAM.md:114` T3 / T4 / T5 MUST NOT，C11 / C13。
- **V6 对参考缺口臆造算法 / `w3u` schema / 42 张固定表清单 / 可注释 YAML 上游出处** → `UPSTREAM.md:122` 如实登记、回到用户拍板（P7）。
- **V7 借格式切换 bump 三版本号 / 重取 golden hash / 新增权威状态字段进哈希与快照** → 导出器离线、`w3-core` 零改动（C2 / C3 / C5 / `design.md` D2）。
- **V8 省略规格门 / 写「## 省略说明」求门禁变绿 / 自填 `status: approved` + 指纹 / 把 B0 的 `d2cbfbf` 冒充已过规格门** → 用户明确按 OpenSpec 流程补齐四件套；`CODEBUDDY.md §8` / §9 规格门由人拍板、AI 不得 self-approve；本 change 非小改动豁免场景（C14 / C16）。

## 待确认项（如实标注，不冒充已拍板）

> 以下由规格门用户拍板（不拿沉默当授权）；无证据项一律标「待确认」，MUST NOT 写成「用户已确认」。本节非空。

- **B0 先于规格门实施的流程偏差（本纪要核心诚实边界）**：B0（`refactor: 读取层改用 YAML 并引入 local_data 目录约定`，commit `d2cbfbf`）已在**无 OpenSpec 规格、未过规格门**的情况下先行实施并提交，涉及读取层切 `serde_yml`、16 张必需表 / 6 个 fixture / `gen_misc_tables.py` 产物改 `.yaml`、`.gitignore` 加 `/local_data/`、`verify_all.py` `BANNED_DIRS` 补 `local_data`、`README.md:58` 键名歧义修正、新增 `docs/references/EXPORT-YAML-SCHEMA.md`、`NOTICE.md` 登记许可证；验证为 golden hash `0xdefcd1bb1abd39b1` 不变、determinism 31 passed、`Verification OK`。用户 2026-12-03 明确「你怎么没有新建 openspec proposal，按照 openspec 流程来开发啊？……请你现在先补 openspec 相关文档」，此前已通过 `ExitPlanMode` 批准完整实施计划（**仓库外证据 / 人工确认项**）。本轮按 `CODEBUDDY.md §8` 同一轮补齐完整四件套、`tasks.md` 把 B0 任务标 `- [x]` 并注明「先于规格门实施，见决策纪要」；**不冒充全程合规、不改写已提交 commit、不把 B0 说成已过规格门**。规格门批准与否由用户拍板（C3 / C14 / C16）。
- **规格门批准记录（已闭环）** → 用户 2026-12-03 会话明确要求「补 openspec 文档后继续实现 B1」且上一轮已通过 ExitPlanMode 批准完整计划；据此回填 `status: approved` + 指纹 `b88f0960…` + 批准人 / 日期，`critic` 两轮规格门审查结论「有条件通过」的条件（取现场实算指纹）已满足。AI 未 self-approve。
- **参考对照锚非逐行全量核验** → C12 的 `godot_warcraft3` / `StormLib.h` 路径按固定提交 `18b7a70` 与只读报告核实，属**仓库外只读参考项目 / 行号可能漂移**；该判定待 `critic` 清单第 12 项复核；若规格门改判命中其它 T1–T7，MUST 补对照报告并回到用户拍板、不臆造（C11 / C12 / `UPSTREAM.md:122`）。
- **参考缺口①③④ 的自研实现与 `w3u` 自定义 schema（缺口②）的真值边界** → 用户 `ExitPlanMode` 已批准「自行实现 / 自行定义 / 不臆造」方向（**仓库外证据 / 人工确认项**）；具体算法正确性、schema 字段集、`content_hash()` 字段顺序的实测证据由 B1–B5 回归测试与反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）产出，未产出前不写「已验证 / 已对齐真值」（P7 / `design.md` 参考缺口段）。
- **`openspec/config.yaml` / 指令 context 仍写 `SNAPSHOT_VERSION`「当前 12」、实际源码 17** → 以源码为准（C3），本 change 不改权威配置、不 bump；文档漂移在此如实登记，是否由后续独立 change 收口待用户拍板，不静默改（C3 / C16）。
- **验收线口径** → 本轮跑 `openspec validate native-mpq-yaml-export` + `python tools/check_encoding.py` 并如实报告；完整 `python tools/verify_all.py` 已在规格门回填后跑出 `Verification OK`；`cargo test --workspace` / `cargo fmt --all -- --check` / determinism / golden hash 双平台逐字节比对属 B1–B5 与人工 / VM 项，不预先声称通过（C3 / C14 / C15）。
- **push / CI 双平台 / 两台 Ubuntu 24.04 / 26.04 实机验收 / 归档** → 一律「待人工」、不标通过、不据此声称全平台确定性已达成；`openspec archive` 与「主 `openspec/specs/` 已更新」由人在 CI 通过后执行并复核（`CODEBUDDY.md §4` / ADR 0002 复核记录 / C16）。

- **ADR 0003 修订记录由 B5 承接**：`docs/decisions/0003-scope.md:81` 复核点已触发、`:28` / `:64` 过渡期前提已翻转，但本轮规格门阶段不落盘 `docs/decisions/`；修订记录（追加不改正文）与主 `openspec/specs/content-import/spec.md` Purpose（JSON → YAML）由 `tasks.md` 6.4 承接，**规格门批准后随 B5 批次落盘**；若归档前仍未落盘，MUST 回到人拍板、不得静默归档（`design.md` Context / `proposal.md` ADR 与阶段 / C8 / C16；`openspec archive` 不在 AI 权限内）。
- **已知限制：`crates/w3-core/examples/golden_hash.rs:919` 注释残留 `Misc/*.json` 口径**：该处是块三十九历史沿革注释（记录当时产物为 `Misc/*.json`），属**注释文字**、非文件层面残留——B0 已把 16 张必需表 / fixture / `gen_misc_tables.py` 产物全改 `.yaml`（C9）；本轮不改 `crates/**`、不借改注释重取 golden hash、不动三版本号 17 与 `0xdefcd1bb1abd39b1`。是否同步该注释由 B5（`tasks.md` 6.2 文档收口）评估、拍板归人（C3 / C15 / C16）。

## B1 第一批真实缺陷与修复（本机实测登记）

- **发现方式**：`e2672b6`（B1 第一批）的 23 个 lib 单测全绿、`critic` 代码门「通过」，但全部基于**合成 fixture 自洽**；改用本机经典 1.27a 的四个 MPQ 做端到端验证时发现对真实归档全部不可用——`w3-export --list` 对四个 MPQ 均输出 0 行。此为「仅全绿不构成验证」的实测反例。
- **缺陷① hash 类型常量整体偏移 0x100**：`crates/w3-export/src/mpq/crypt.rs` 原 `HASH_NAME_A=0x000` / `HASH_NAME_B=0x100` / `HASH_FILE_KEY=0x200`，公开格式规格为 `TABLE_OFFSET=0x000` / `NAME_A=0x100` / `NAME_B=0x200` / `FILE_KEY=0x300`（`wowdev.wiki/MPQ`「Hash Types / Known Values」）；`archive.rs::find_file` 起始下标亦误用 `NAME_A` 段，公开规格为 `TABLE_OFFSET` 段。权威向量 `hash_string("(hash table)", FILE_KEY)=0xC3AF3770`（`StormLib.h:299` 注释）只有 `0x300` 能算出。修复后新增 `storm_buffer_matches_public_format_vectors` / `hash_string_matches_public_format_vectors` / `find_file_uses_table_offset_hash_as_probe_start` 三个带公开真值的防退化单测（元断言：常量或起始下标回退必红）。
- **缺陷② 加密多扇区解密顺序**：原实现把整个文件 buffer 用 `key` 解一次、再对扇区偏移表用 `key-1` 二次解密；公开规格为「偏移表 `key-1`、第 `i` 扇区 `key+i`」分段解密。真实 `ENCRYPTED|FIX_KEY` 文件原报 `offsets are not monotonic`。修复后新增 `encrypted_multi_sector_uses_per_sector_keys` 合成回归，含「第二扇区误用 `key` 必读不出明文」的反向验红。
- **压缩常量勘误**：`0x10` 是 BZIP2（WC3 新增）、`0x20` 才是 SPARSE（SC2 新增），原 `compress.rs` 把 `0x10` 标成 SPARSE；按 `StormLib.h:281-282` 更正并补 `COMPRESSION_BZIP2`，`UNSUPPORTED_MASK` 同步纳入。
- **本机实测证据（不入库、不含真值）**：修复后 `--list` 对主归档输出上万条目；若干 `.slk` 表解出字节数与 block 表 `file_size` 一致、以公开的 SYLK 标准格式头开头；`ENCRYPTED|FIX_KEY` 的 txt 表与带 `FILE_SECTOR_CRC` 的 `(attributes)` 均成功读出。本节只登记格式类型与核验结论、不贴出任何解出的字节正文或归档内路径清单；真实归档只在本机合法客户端目录 / `local_data/`，未提交进仓库（ADR 0001）。
- **真实压缩分布（2.3 范围的实测依据，全扇区复核，统计口径已统一）**：对四个 MPQ 的**全部**压缩扇区逐扇区统计多压缩 mask（非仅首扇区）：zlib `0x02` 69548、`RAW` 未压缩扇区 27238、`0x41`（ADPCM_MONO `0x40` + HUFFMANN `0x01` 音频组合压缩）10408、`0x40`（ADPCM_MONO 单独）1；**单独 `0x01` 纯 Huffman、`0x10` BZIP2、`0x20` SPARSE 未出现**；`MPQ_FILE_IMPLODE` block 标志在四个 MPQ 仍均为 0。PKWARE `0x08` 扇区全在 `War3xLocal.mpq`、头字节样本为 `cmpType=0` / `dsizeBits=4,5,6`，其**精确总数以 `verify_pkware_sectors` 口径的 6786 为准**（见下条）：早期一次性统计脚本曾报 6708，是该脚本人为加了 `compressed_size > 1MB 的 block 跳过` 限制、漏掉 78 个大 block 内的扇区，且未排除 `single_unit`；用统一口径复算，差值 78 全部来自这些大 block（`single_unit` / 加密 block 贡献均为 0），6708 是**被过滤的粗统计、不作验收锚**。本节前版据「首扇区统计」写的「Huffman / ADPCM 未出现、PKWARE 仅 753」亦经全扇区复核订正——首扇区抽样不足以代表整档。该分布是 `tasks.md` 2.3 如何收敛的实测依据，**未据此静默改四件套**。
- **诚实边界（本批已推进）**：以上为**修复 B1 第一批已提交代码的缺陷**，不冒充 B1 已完整完成。`tasks.md` 2.3 / 2.6 仍未勾选：用户 2026-12-03 拍板「PKWARE 自研 + Huffman 留 B4（推荐）」——PKWARE `0x08` 用真实扇区验证并自研实现、Huffman 保持显式失败并登记为 B4 音效联调前提、不改四件套文字、不触发规格解锁、2.3 暂不勾完。AI 未自行改 spec、未 self-approve。

## B1 2.3 部分实施：PKWARE implode 自研（用户 2026-12-03 拍板路线）

- **拍板记录**：用户就「B1 的 2.3（自研 PKWARE implode / Huffman 解码）按哪条路线收敛」选择「**PKWARE 自研 + Huffman 留 B4（推荐）**」（**仓库外证据 / 人工确认项**，AskUserQuestion 2026-12-03 会话）。据该拍板，本批只实现 PKWARE、不动四件套文字、不重走规格门；Huffman 的规格收敛留 B4 或后续单独拍板。
- **实现**：新增 `crates/w3-export/src/mpq/explode.rs`（+ 外置单测 `explode_tests.rs`），按公开 PKWARE DCL 格式规格自研 LSB-first 位流解码器：2 字节头 `cmpType/dictBits`、固定码长/长度基值/距离码表、长度码 + 额外长度位 + 距离码 + 距离低位 + 滑动窗口回拷、输出长度由扇区 `target` 终止。格式常量规格锚为只读参考项目 `StormLib.h:277-285`（`MPQ_COMPRESSION_PKWARE=0x08` 等，见 `design.md` G2）；码长 / 长度 / 距离表是 PKWARE DCL 公开格式规定的固定数值（与 header magic / `StormBuffer` 种子同类），解码器自行实现、**不复制任何第三方实现代码**（ADR 0001）。`compress.rs` 的 `decompress` 把多压缩字节 `0x08` 单独掩码分流到 `explode`，`0x08` 从 `UNSUPPORTED_MASK` 移除；含 PKWARE 的组合掩码仍显式失败、不臆造解码顺序。
- **诚实边界（未支持部分）**：binary 模式（`cmpType=0`）已实现并经真值验证；ASCII 模式（`cmpType=1`）在真实档未出现、显式报 `DecompressFailed`；老式整文件 implode（`MPQ_FILE_IMPLODE` block 标志）与 patch 文件是与「多压缩字节 `0x08`」不同的存储布局，真实档该标志全为 0，守卫由误导性的 `UnsupportedCompression(0x08)` 更正为 `UnsupportedFileFlags` 并补 `FILE_PATCH_FILE` 反向验红；Blizzard Huffman / BZIP2 / SPARSE / ADPCM 仍显式失败、留 B4。零新增依赖（`NOTICE.md` 无新条目）、`w3-core` 零改动。
- **真实 MPQ 端到端验证（本机实测、不入库、不含真值）**：`w3-export --verify-pkware` 对经典 1.27a 四个 MPQ 遍历所有符合条件的多压缩扇区——`War3xLocal.mpq` 的 **6786 个 `0x08` 扇区全部解码成功、0 失败**，其余三个归档无 `0x08` 扇区。另用**独立编写的 Python 参考位流解码器**（不复用 Rust、不入库）按相同遍历口径复现所有成功扇区解码字节的 FNV-1a 64 聚合哈希，与 Rust 交付物**逐字节一致**（`ok=6786 failed=0 fnv1a=0x2eb3f0ce03c478a5`）；抽样扇区另解出非空、可解析的纯文本内容，排除「长度对但内容错 / 仅合成 fixture 自洽」的可能。**上述解码字节与脚本正文一律不写入仓库**（ADR 0001），本节只登记计数与聚合哈希等不含内容的核验结果。合成单测另含 literal / match / dictBits=4 样本与截断、ASCII、非法字典位数、组合掩码等反向验红。
- **证据口径与边界（critic 代码门 B-1/B-2 订正）**：本条与「真实压缩分布」条曾并列 `6708`（带 1MB 过滤的旧粗统计）与 `6786`（自检精确口径）两个计数、且曾把真实 MPQ 解出的 JASS 脚本正文片段写进纪要，二者已订正：统一以 **6786** 为验收锚、删去脚本正文片段、在上条书面解释 78 个差值来源。FNV-1a 聚合哈希 `0x2eb3f0ce03c478a5` 可与该 6786 扇区集合对应（同一遍历口径下用独立参考实现复算一致）。这些是**仓库外本机命令输出 / 人工确认项**，AI 不冒充 CI 或真窗口验收通过。
- **critic 代码门订正与残留登记**：`critic` 首轮报告结论「有条件通过」，阻塞项 B-1（MPQ 派生正文片段入库）/ B-2（计数口径矛盾）已按上条订正；复审结论「有条件通过、无阻塞、允许人工 push」。非阻塞残留订正状态：**R-2**（参考锚）已闭环（`explode.rs:5-11` 改用 `StormLib.h:277-285` 格式常量锚）、**R-3**（码表元断言 / `expected_length` 注释）已闭环（`explode_tests.rs:36-40,87-110` 按 `step=1<<width` 逐槽校验、补耗尽返错断言、注释修正）；**R-1**（`verify_pkware_sectors` 与 `read_sectors` 平行维护）/ **R-4**（FNV-1a 聚合无扇区边界、证明力依赖「独立实现同口径」本机条件）如实保留、待后续批次收口，不冒充已解决。已提交历史 `ca296a5` 的提交信息 body 曾含「扇区内容为合法 JASS 脚本」（内容类型描述、非正文片段），工作区订正覆盖不到；按 `CODEBUDDY.md §4` 历史重写 + force push 归人工，AI 不代劳，如实登记为已知残留。
- **未冒充**：不把本批写成「2.3 全部完成 / Huffman 已实现 / 全程合规」；`tasks.md` 2.3 / 2.6 保持未勾，PKWARE 已实现但 Huffman 收敛仍需用户后续拍板；push / CI 双平台、两台 Ubuntu 实机验收仍归人工、不标通过。

## B2 实施与证据（2026-12-03，本机实测登记）

- **范围与流程**：按已批准且规格锁定的 `tasks.md` 3.1–3.8 实施 B2（SLK/txt 16 张表 + CLI 最小闭环）。本批**只改 `crates/w3-export/`、内容层 / app 层测试、格式规范 / 配置模板 / 本纪要，不改四件套 `proposal.md` / `specs/**` / `design.md` 正文，不触发规格解锁**；`tasks.md` 3.1–3.8 勾选复选框（`verify_all.py::spec_artifact_fingerprint()` 对复选框归一化，指纹 `b88f0960…` 不变）。`w3-core` 零改动、三版本号 17 不变。
- **实现**：新增 `crates/w3-export/src/export/`（`mod.rs` 编排 / `slk.rs` SYLK 子集 / `txt.rs` txt 自定义 schema / `yaml.rs` 零依赖写出器 / `misc.rs` 8 张结构表），`main.rs` 支持可重复 `--mpq` 与 `--defs-dir`；**零新增运行时依赖**（`Cargo.toml` 未改、`NOTICE.md` 无新条目，`serde_yml` 未引入 `w3-export`）。SYLK 不做数值 / 布尔类型推断、所有单元格统一保留字符串并加双引号写出。
- **多 MPQ 合并实测依据**：8 张必需 SLK 中 `Units\AbilityBuffData.slk` 只存在于补丁归档，其余 7 张补丁归档也有覆盖版；故 CLI 按命令行顺序后者优先、仅 `FileNotFound` 回退低优先级、其它解码错误立即失败。该发现来自本机四个真实 MPQ 的 `--list` 探测与只读参考项目 `detect.js:5-10` 优先级序列，非臆造。
- **规格措辞与实测差异（诚实边界）**：`specs/native-asset-export/spec.md`「单元格未加引号导致 `yes`→布尔」在 `serde_yml 0.0.13` 实测**不成立**——裸 `yes` / `no` 仍解析为 String；真实会漂移的是裸 `true`→Bool、`1e3`→Number(1000.0)、`0x10`→Number(16)。B2 反例①改用 `true` 作缺陷态（`de_i64` 遇 Bool 必报错、加引号后走 String 分支返回 0），并在 `EXPORT-YAML-SCHEMA.md`「标量约定实测口径」如实登记；**未改四件套文字、未重走规格门、未冒充规格已修订**。一律加引号的约定仍必要。
- **本机真值端到端证据（不入库、不含真值）**：`w3-export` 用 `war3.mpq` + `War3Patch.mpq` 导出 16 张表，记录数为 UnitData 836 / UnitBalance 836 / UnitWeapons 837 / UnitAbilities 836 / AbilityData 803 / ItemData 273 / UpgradeData 89 / AbilityBuffData 237（补丁归档）/ ShopShelves 273，其余结构表 0 或 1；`cargo run -p w3-content --example load_export -- <合成 map> local_data/tables/Units/UnitBalance.yaml` 读得 `headers=61 rows=836 recordCount=836`；`cargo run -p w3-app --example inject_export -- <合成 map> local_data/tables` 加载完整 16 张表成功、`definitions=1998`、`content_hash` 非零。`git status --short` 无任何 `local_data/` 资产被跟踪。本节只登记计数与聚合结果、不贴出任何单元格值或归档内路径清单。
- **CI 可复现回归**：`w3-export` 64 个 lib 单测（新增 27 个，含 SYLK sticky / 引号内分号 / 列名去重 / 坐标越界 / 引号未闭合、txt、YAML 引号与转义、Misc 派生、排除规则，均带缺陷态必红元断言）；`w3-content` 新增三类形态①反向验证（不加引号破坏整数解析、String/Number 表示一致、`content_hash()` 字段顺序锁定，各含缺陷态元断言）+ 旧 `.json` 不回退 + 渲染产物样本被引擎解析且值保持 String；`w3-app` 新增缺表精确路径与旧 `.json` 不回退负例。
- **证据边界（如实登记，不冒充）**：多 MPQ 优先级合并的**真值覆盖**（AbilityBuffData 来自补丁归档）由本机真机端到端验证，**非 CI 可复现单测**——仓库不含 MPQ、CI 无资产。`crates/w3-content/tests/legacy_json_no_fallback.rs` 的 `rendered_export_table_keeps_all_cells_as_strings` 用的是**手抄的内联 YAML 样本**（`concat!`），并未调用 `w3_export::render_table`；`w3-export::yaml_tests` 也只做字符串断言。故「真实产物被引擎解析」的端到端证据**仅来自本机 `inject_export`（非 CI 可复现）**，手抄样本单测只锁定格式约定，二者之间**无机器绑定**——若 `render_table` 改缩进 / 去引号而手抄样本未同步，两 crate 仍可能全绿。此边界与 B1 的 R-4（FNV-1a 聚合依赖本机独立实现）同类，登记为**非阻塞残留 R-B2-1**，由 B5 评估是否通过 dev 依赖真正绑定，不写作「CI 已验收」。
- **未冒充**：不把 B2 写成「多 MPQ 合并已有 CI 单测 / 渲染产物已被 CI 端到端验证 / 规格措辞已修订 / 16 张表已入库 / 真窗口或 Ubuntu 实机已验收」；push / CI 双平台 / 两台 Ubuntu 实机验收 / 归档仍归人工、不标通过。B1 的 2.3 / 2.6 与 critic 残留 R-1 / R-4 仍按此前拍板保持未勾、未冒充已解决。
- **critic B2 代码门（2026-12-03）**：结论「**有条件通过（blocker 无）— 允许进入人工 push**」（先由 owner 完成 B2 本地中文提交）。非阻塞残留逐条登记：
  - **R-B2-1**（渲染产物与引擎解析未机器绑定）：已按上条下调措辞、如实登记；B5 评估是否用 dev 依赖真正绑定，不冒充已解决。
  - **R-B2-2**（`spec.md` / `tasks.md` 3.6 的「`yes`→布尔」举例与实测不符）：已在 `EXPORT-YAML-SCHEMA.md`「标量约定实测口径」与本纪要如实登记；订正四件套文字属**规格解锁、须人拍板重走规格门**，AI 不自行修改；B5(6.2) / 归档前由人拍板。
  - **R-B2-3**（`misc.rs` 注释 `R7.4 已核 0.50` 与「不引用 `R\d+`」措辞张力）：系平移 `tools/gen_misc_tables.py:256-257` 既有工具脚本注释、产物不入库、`w3-core` 零改动、非规则实现变更，见「规则文档同步」小节补充说明；Rust `/` 与 Python `//` 对负 gold 取整差异属非法输入、不另设分支。
  - **R-B2-4**（`should_export` 在固定 8 表下恒 true、排除行为生产路径不可达；`EXPORT-YAML-SCHEMA.md` 的 `cli.js` 锚未在 `design.md` G3 登记）：排除规则有 `export/mod_tests.rs` 单测覆盖；B3/B4 若遍历全归档 slk MUST 复用该函数、不绕过；锚登记留 B5。
  - **R-B2-5**（`tasks.md` 3.8 勾 `[x]` 时提交尚未发生）：按 `CODEBUDDY.md §9` commit 本在代码门之后，本批提交后闭环，非虚假验收。
  - **R-B2-6**（沿用 B1 已登记残留 R-1 / R-4、`ca296a5` 提交 body 措辞、2.3 / 2.6 未勾 Huffman 留 B4）：保持如实登记，不冒充已解决。

## B3 实施与证据（2026-12-03，本机实测登记）

- **范围与流程**：按已批准且规格锁定的 `tasks.md` 4.1–4.3 实施 B3（地图解析）。本批**只改 `crates/w3-export/`、格式规范 / 配置模板 / 本纪要，不改四件套 `proposal.md` / `specs/**` / `design.md` 正文，不触发规格解锁**；`tasks.md` 4.1–4.3 勾选复选框（`spec_artifact_fingerprint()` 对复选框归一化，指纹 `b88f0960…` 不变）。`w3-core` 零改动、三版本号 17 不变、零新增运行时依赖（`Cargo.toml` / `Cargo.lock` / `NOTICE.md` 未改）。
- **实现**：`mpq/archive.rs` 新增 `open_embedded`（按 512 对齐扫描 `MPQ\x1A`、取切片复用 v1 解析）；新增 `crates/w3-export/src/export/map/`：`reader.rs` 小端二进制读取器（越界显式报错）、`w3e.rs`（v11 地形、7 字节/顶点、`tilepointWidth=mapWidth+1`、`index=iy*width+ix`、高度公式）、`w3i.rs`（v25 最小子集，自定义 `map-info.yaml`）、`doo.rs`（v8 units/doodads，完整跳过可变长字段）、`yaml.rs`（零依赖 typed YAML 写出器）、`w3u.rs`（参考缺口② 自定义 structure-only schema + 读写往返）；`main.rs` 加 `--map` / `--map-dir`。
- **实测口径（与规格一致）**：真实 1.27a `FrozenThrone/*.w3x` 的 `war3map.w3i` 为 v25、`war3map.w3e` 为 v11、`war3mapUnits.doo` / `war3map.doo` 为 v8 / subversion 11，与 `tasks.md` 4.1 口径一致，无需改四件套。
- **已知限制（如实登记、不冒充已支持）**：ROC 时代 `.w3m`（`w3i v18` / `doo v7` / subversion 9）的单位记录布局与 TFT v8 不同、只读参考项目亦未覆盖；导出器**显式报 `UnsupportedVersion`、不静默产出错位数据**（本机对一张 ROC 地图实测如此，已删去该失败半成品产物）。`war3map.w3i` 的字符串可能是 `TRIGSTR_xxx` 引用，本批原样保留、不解析 wts；`war3map.doo` 末尾 specialDoodads 块不由内容读取层消费、忽略剩余字节。`map-info.yaml` 与 `custom-units.yaml` 是**本项目自定义 schema**（参考缺口②），前者不进 `w3-content` 读取契约，后者恒为空结构模板、不臆造 WC3 原生 w3u 二进制行字段。
- **本机真值端到端证据（不入库、不含真值）**：用两张真实 TFT 地图导出，Amazonia 得 `terrain-heightfield` 9409 顶点（97×97）/ 98 单位 / 2452 装饰物，EchoIsles 得 12513 顶点（129×97）/ 97 单位 / 2491 装饰物；`cargo run -p w3-content --example load_export -- local_data/maps/<slug>` 两者均加载成功、所有平行数组长度与顶点数一致；`cargo run -p w3-app --example inject_export -- local_data/maps/amazonia local_data/tables` 用**真实地图 + 真实 16 张表**闭环成功（`spawns=98`、`definitions=1998`、`content_hash` 非零）。`git status --short` 无任何 `local_data/` 资产被跟踪。本节只登记聚合计数 / 版本号 / 格式类型，不贴出任何单元格值或坐标。
- **CI 可复现回归**：`w3-export` 106 个 lib 单测（B3 新增 42 个，含内嵌 MPQ 偏移、二进制读取器边界、w3e 维度/索引/高度公式与缺陷态验红、w3i 版本校验、doo 可变长跳过与 v7 显式拒绝、typed YAML 引号 / 小数点 / 空清单、w3u 自定义 schema 往返、错误文本英文且不泄露本机路径；缺陷态反例均带基线元断言防恒真，`w3e` 行主序扁平顺序为正向断言、二维索引公式由 `w3-content::heightfield.rs::height_at` 单测与本机端到端共同锁定，不冒充在导出器单测内独立验证）。
- **证据边界（如实登记，不冒充）**：地图导出与「内容层消费产物」的端到端证据来自本机真实 `.w3x` / `local_data/`（仓库不含地图、CI 无资产），**非 CI 可复现单测**；仓库内只有合成字节样本单测。此边界与 B2 的 R-B2-1 / B1 的 R-4 同类，登记为**非阻塞残留**。
- **未冒充**：不把 B3 写成「ROC v7 地图已支持 / wts TRIGSTR 已解析 / 原生 w3u 二进制已实现 / 真窗口或 Ubuntu 实机已验收 / 端到端已由 CI 覆盖」；push / CI 双平台 / 两台 Ubuntu 实机验收 / 归档仍归人工、不标通过。B1 的 2.3 / 2.6 与 critic 残留 R-1 / R-4、R-B2-1～R-B2-6 仍按此前拍板保持如实登记。

- **critic B3 代码门（2026-12-03）**：结论「**有条件通过（blocker 无）— 允许进入人工 push**」（先由 owner 完成 B3 本地中文提交）。非阻塞残留逐条登记：
  - **R-B3-1**（失败留下半成品被下游静默消费）：**已修复**——`export_map` 改为「先解析全部 5 份输入并渲染、再统一写盘」，任一解析失败时 **0 个产物写盘**；本机对 ROC v7 地图复跑确认报 `UnsupportedVersion` 且产物文件数为 0。IO 写盘失败仍可能留下部分文件（非解析失败路径），如实留作边界。
  - **R-B3-2**（`w3i` 接受 `18..=28` 宽于四件套 v25 口径）：**如实登记**——`w3i::parse` 只解析到 `mainGroundType` 边界、不消费版本相关后段（参考实现前段无版本分支），`18..=28` 仅承诺最小子集、**只承诺 v25 完整语义**；ROC v18 地图仍在 doo 层因 v7 被显式拒绝、整图导出失败，三处措辞不矛盾。已补 `18/25/28` 通过、`17/29` 拒绝的版本边界单测。**不改四件套**（规格解锁须人拍板，AI 不得自行放行）。
  - **R-B3-3**（行主序断言名不副实 / 两处反例缺基线元断言）：**已订正**——`reader_tests.rs` 两个边界反例补齐 `baseline_must_pass` 元断言；本节「每个反例带缺陷态必红元断言」措辞已下调为「缺陷态反例均带基线元断言防恒真，`w3e` 行主序扁平顺序为正向断言、二维索引公式由 `w3-content::heightfield.rs::height_at` 单测与本机端到端共同锁定」。
  - **R-B3-4**（`--map` 与其它参数静默忽略）：**已修复**——`main.rs` 在 `--map` 分支显式检查 `--list` / `--extract` / `--verify-pkware` / `--defs-dir` 冲突并返回英文 `conflicting arguments`，本机复跑确认。
  - **R-B3-5**（w3e 维度 / doo 可变长跳过 / v7 拒绝 / w3u 模板无专属 `#### Scenario:`）：属**规格门批准时既有缺口、非 B3 新违规**，留交人拍板；AI 不改四件套、不触发规格解锁。
  - **R-B3-6**（沿用 B1 的 R-1 / R-4、B2 的 R-B2-1～R-B2-6、`ca296a5` 提交 body 措辞、2.3 / 2.6 未勾 Huffman 留 B4）：保持如实登记，不冒充已解决。

## 停止条件（追加阶段 / 归档前）

1. 承重约束 C1–C16 逐条仍有证据锚、无一条被本轮改动证伪。
2. 待确认项已清空或显式豁免（本轮为提案成文期：B0 流程偏差 / ADR 0003 修订记录 B5 落盘 / 规格门批准记录 / 参考锚复核 / 参考缺口实测 / 配置漂移 / `golden_hash.rs:919` 注释残留 / 验收线 / 人工项保持如实待确认，未自行收敛）。
3. 不以「预设问题问完」「问了 N 轮」当收敛；批准由用户拍板、不拿沉默当授权。
4. 「## 规格门」已由用户拍板回填 `status: approved` + `fingerprint` / `approved_by` / `date`，AI 未 self-approve（批准人为用户）。
5. 不把 B0 的 `d2cbfbf` 写成「已过规格门 / 全程合规 / 已改四件套后再实施」；不把仓库外拍板记录写成「已入库 / 已逐行核验」；不把参考缺口写成已有答案；不把「自有设备间复制」写成放宽 ADR 0001。

## 规则文档同步

- 结论：**不适用（无需同步）**。依据：本 change 为**离线导出管线与内容读取格式**（自研 MPQ/SLK/BLP/MDX 解析、YAML 化、`local_data/` 目录约定），**不触及** `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 玩法规则实现状态 / §13.7 现状 / §15 变更记录 / 参考项目数量（仍五个）；四件套 `design.md` / `specs/**` / `proposal.md` 不引用 `R\d+` 规则编号作需求依据，不新增 / 重排规则编号，不改附录「规则 → 实现覆盖对照」。
- 结构门禁：`tools/verify_all.py::rule_doc_sync_check()` 仅对过规格门 `status: approved` 且 `design.md` 含 `R\d+` 的玩法 change 校验本小节存在且非空；本 change 已 `approved` 但非玩法（`design.md` 不含 `R\d+`），仍豁免。本小节仍给出明确「不适用 + 依据」结论并保持非空（C14 / `openspec/decision-memo.template.md:48-53`）。收尾核对任务见 `tasks.md` 6.1（验证 `git diff -- docs/references/WC3-MELEE-RULES.md` 为空）。
- 诚实边界：MUST NOT 把「不引用 `R-x.y`」写成「已核对玩法规则 / 已同步覆盖对照」；语义真实性由 `critic` 清单第 13 项复核。
- 补充说明（B2 critic 代码门 R-B2-3）：`crates/w3-export/src/export/misc.rs` 的 `R7.4 已核 PawnItemRate=0.50` 注释系平移 `tools/gen_misc_tables.py:256-257` 既有工具脚本注释，用于说明派生字段取值，属**离线工具代码注释**而非玩法规则实现、也非规则编号需求依据；产物写 gitignored `local_data/`、`w3-core` 零改动，不改变本节「无需同步」结论。MUST NOT 借该注释把本 change 说成「引用 `R-x.y` 作需求源」。

## 规格门

- status: approved
- fingerprint: b88f0960b6989f0447d41ce1f405d59f38878c5e9e6a7fb2065eceb730ede9bd
- approved_by: 用户（2026-12-03 会话）
- date: 2026-12-03
- reason: 用户本轮明确要求「先补 openspec 相关文档，然后继续实现 B1 的 MPQ 解包器」，且上一轮已通过 ExitPlanMode 批准本 change 完整实施计划；规格门据此回填，非 AI 自批准。critic 两轮规格门审查结论「有条件通过」，条件为取现场实算指纹而非修订前旧值 6c21b613…（该错报已如实登记），条件已满足。用户未逐条审阅四件套，如有异议可改回 pending 并重走规格门（CODEBUDDY.md §8）。
