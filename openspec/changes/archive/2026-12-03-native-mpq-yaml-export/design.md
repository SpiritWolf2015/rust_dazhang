# Design

## Context

现状与动机见 `proposal.md` / `## Why`。约束要点：WC3 真值当前由上游只读参考项目 `godot_warcraft3` 的 Node 工具导出成 JSON、留在仓库外，运行时由 gitignored `config.toml` 指向（`CODEBUDDY.md:59-62,78,101`、ADR 0003 P1 现状 `docs/decisions/0003-scope.md:28`）。B0 已在无规格下先行实施并提交 `d2cbfbf`（读取层切 YAML、`local_data/` 目录约定、16 张表 / fixture / `gen_misc_tables.py` 产物全 YAML）；本 change 补齐四件套并承接 B1–B5 实施，流程偏差如实登记在 `decision-memo.md`。

本 change 触发 ADR 0003 复核点「`godot_warcraft3` 导出格式变化，或决定自研解析器」（`docs/decisions/0003-scope.md:81`），并翻转 `:28`（P1 过渡期不写 Rust 原生解析器）与 `:64`（先写全套 Rust 原生格式解析器暂缓）的前提；修订记录**由 B5 追加到 `docs/decisions/0003-scope.md`（见 `tasks.md` 6.4）、不改正文**，并同步主 `openspec/specs/content-import/spec.md` 的 Purpose（JSON → YAML）；**本轮规格门阶段不落盘 `docs/decisions/`**，归档前未落盘 MUST 回到人拍板、不得静默归档（见 `decision-memo.md`「待确认项」）。非玩法 change，不引用 `WC3-MELEE-RULES.md` 的 `R-x.y`。

> 实现细节归位：spec 只保留可观察行为（SHALL/MUST + WHEN/THEN）；组件名与分层、依赖与版本、解析分支、`BANNED_DIRS` / 代码规模门禁、`content_hash()` 字段集与顺序、文件路径 / 行号锚等实现细节统一落在 `design.md`（D1 / D2 / D3 / D5 / D7）与 `tasks.md`，可核验证据锚落在 `decision-memo.md`「承重约束」。

## Goals / Non-Goals

**Goals:**

- 自研、跨平台的离线导出 crate `w3-export`：纯读 MPQ 字节、Linux 免装 war3 游戏、首版全套（MPQ / SLK/txt / 地图 / BLP→PNG / MDX→glTF / 音效）。
- 全面 YAML 化磁盘格式（可注释、标量加引号），`local_data/` 组织本机资源，仓库只放工具 + 格式规范 + 不含真值结构模板。
- 保证确定性契约零影响：`w3-core` 零改动、三版本号 17 不变、golden hash 不变、`content_hash()` 基于结构字段值。
- 守住 ADR 0001 零资产边界、ADR 0002 分层依赖、只读参考项目不复制代码。

**Non-Goals:**

- 不改 `crates/w3-core/`、不新增权威状态字段、不 bump 三版本号、不重取 golden hash、不新增 `GameplayCommandKind` / 连锁 `w3-net` 等。
- 不做运行时场景装配 / 相机 / HUD（T5 不命中）；不做 JASS / 玩法语义（T4 不命中）；不引入 Godot / Java / LibGDX / C# 依赖。
- 不把导出真值 / MPQ 派生数据 / `local_data/` 写进仓库；不放宽 ADR 0001「不随发行物分发 / 用户自备合法客户端」措辞。
- 不实现自定义地图编辑器 / RPG 地图 / 战役（ADR 0003 范围外）。

## Decisions

> 每个决策列被否备选并关联 ADR 0002：导出器是**离线工具**，不进权威状态 / 状态哈希 / 快照；确定性风险集中在 `content_hash()` 的字段集与顺序，以及 YAML 标量解析出的冻结定义值（`crates/w3-content/src/definitions.rs:2090`），由回归测试与反向验证锁定，不由导出器运行时引入。

### D1 新建独立 crate `w3-export`，不并入 `w3-content`

**决定**：MPQ / SLK / BLP / MDX 解析与 CLI 全部放 `crates/w3-export/`，`w3-content` 只保留读取本机已导出 YAML 的职责。

**备选**：① 并入 `w3-content`（否决：违反 SRP，`w3-content` 是运行时内容读取层，塞入离线解包 / 压缩 / 图像转换会使其反向依赖导出工具链、模糊 `w3-core` 冻结输入边界，ADR 0002；且 `tools/check_code_budget.py` 单文件 2000 行 / 单函数 200 行硬阈值下会迅速触顶，ratchet 基线当前为空、不新增超标项）；② 放进 `tools/` 下 Python 脚本（否决：MPQ crypt / PKWARE implode / Huffman 需高性能字节处理，且项目硬约定工具脚本跨平台 Python/Node 不引第三方解析栈，无法复用 `Cargo.lock` 既有 `flate2` / `miniz_oxide` / `zlib-rs` / `crc32fast`）；③ 继续依赖上游 `dev-setup.mjs`（否决：用户拍板彻底不依赖外部工具链，见 P4）。

**ADR 0002 / 分层**：`w3-core` MUST NOT 反向依赖 `w3-export` / `w3-content`；`w3-content` 的 `f64` 坐标仍是冻结输入、不进快照与哈希。导出器产物是磁盘字节，只有经 `content_hash()` 结构字段编码才间接进确定性契约，字段集与顺序不变则哈希不变。

### D2 导出格式 = YAML（`serde_yml`），彻底移除 JSON 文件层

**决定**：磁盘导出表、fixture、16 张必需表、`gen_misc_tables.py` 产物全 `.yaml`；运行时读取器只认 `.yaml`（`load.rs:55` `read_yaml` + `ContentError::Yaml`）。`serde_json` 仅作内存 `Value`（`crates/w3-content/src/table.rs:11` 的 `SlkTable.records: Vec<BTreeMap<String, serde_json::Value>>`）与 glTF 交换标准保留（`gltf.rs` / `w3-render/src/model.rs`，glTF 本身是 JSON 标准）。

**备选**：① XML（用户明确否，2026-12-03 AskUserQuestion：YAML 更紧凑、可加注释、`serde_yml` 已入库）；② 保留 JSON 双读 / 自动降级（否决：用户拍板「彻底移除 JSON 文件层面」，双读会让旧格式静默生效、掩盖迁移缺口，违反 `CODEBUDDY.md §8` 显式失败不静默降级）；③ 保留 JSON 作机器交换、只把注释写进旁文件（否决：不是可注释的单文件格式，用户拍板要 YAML）。

**ADR 0002**：YAML 隐式类型是确定性风险（`yes`→bool、`1e3`→float、`0x`→int）。约定 `records` 所有单元格写成带引号字符串，顶层 typed 字段保持原生类型（`docs/references/EXPORT-YAML-SCHEMA.md:40-46`）；`de_i64` / `de_fixed_raw` 的 String / Number 分支共用 `decimal_to_i64`，保证格式切换不改冻结定义值、不改 `content_hash()`、不改 golden hash。

### D3 `local_data/` 组织本机真值 + git 排除 + 结构模板

**决定**：`/local_data/` 作为本机资源与导出数据的唯一组织目录，`.gitignore:72` 排除、`tools/verify_all.py:27` `BANNED_DIRS` 补 `local_data`；`config.toml.example` 7 键指向它（`crates/w3-client/src/real_map.rs:121`）；仓库只放 `docs/references/EXPORT-YAML-SCHEMA.md` 格式规范 + 不含真值的结构模板 + 工具。用户澄清是同一用户自有 Win11 → 自有 Ubuntu 24.04 / 26.04 设备间复制、不是分发第三方，**ADR 0001 措辞不放宽**。

**备选**：① 沿用 `C:/open_rts/godot_warcraft3/assets/` 外部路径（否决：跨设备路径不可移植、Linux 无该目录，用户拍板统一 `local_data/`）；② 把导出真值提交进仓库供 CI 使用（否决：直接违反 ADR 0001 / `CODEBUDDY.md:59-62` 禁 `*.mpq` `*.slk` 及派生数据入库）；③ 放宽 ADR 0001「不随发行物分发」（用户明确否：自有设备间复制不构成分发）。

**ADR 0002**：本机路径 / 导出目录名 MUST NOT 进权威状态 / 状态哈希 / 快照；`config.toml` 保持 gitignored，UI 文本与路径不进日志与哈希。

### D4 首版全套导出，而非最小子集

**决定**：MPQ 解包 + SLK/txt 表 + 地图 + BLP→PNG + MDX→glTF + 音效一次到位，彻底不依赖上游工具。用户 2026-12-03 AskUserQuestion 明确「首版目标全套」。

**备选**：① 只做 SLK/txt 表最小闭环（否决：用户拍板全套，且 Linux 机器取得地图 / 贴图 / 模型 / 音效同样依赖上游 Node 工具，问题未解）；② 分批但把 BLP/MDX 无限顺延（否决：与「彻底不依赖上游工具」冲突，tasks 里 B4 仍须落测试与文档）。

**ADR 0002**：新增格式越多、越要锁死 `content_hash()` 字段集；派生 PNG / glTF / 音效是表现层只读资产，不进权威状态 / 哈希 / 快照。

### D5 依赖与许可证：`serde_yml 0.0.13` + `noyalib 0.0.5`，解码复用既有依赖

**决定**：B0 已引入 `serde_yml 0.0.13`（直接依赖）与 `noyalib 0.0.5`（传递依赖），`NOTICE.md:117-122` / `Cargo.lock` 登记，许可证经 `cargo metadata` 的 `license` 字段核为 **MIT OR Apache-2.0**，与 GPLv3 兼容（ADR 0001 单向兼容结论 `docs/decisions/0001-license.md:49`）。MPQ 的 zlib / CRC 解码复用 `Cargo.lock` 既有 `flate2` / `miniz_oxide` / `zlib-rs` / `crc32fast`（均在 `Cargo.lock` 已锁、许可证已在 `NOTICE.md` 登记，无新增依赖）；**PKWARE implode / Huffman / Blizzard crypt 由本项目按公开格式规格自研、零新增依赖**。`godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h` 仅作 MPQ v1 格式常量规格索引（`MPQ_FILE_IMPLODE` / `MPQ_FILE_SINGLE_UNIT` / `MPQ_COMPRESSION_*` / `MPQ_KEY_HASH_TABLE` / `MPQ_KEY_BLOCK_TABLE` / 扇区 `512*2^wSectorSize`），MUST NOT 复制头文件 / C 实现。

**备选**：① 引入 StormLib DLL / koffi FFI（否决：Windows-only、非跨平台、与「无 Windows API」冲突，参考报告明确不借鉴 `PIPELINE.md:45-52` / `stormlib.js:18-38`）；② 新增第三方 MPQ crate（否决：需 ADR 0001 复核点重评许可证、且缺口处只有宏常量无算法源码，不如自研可控）；③ 把 `SlkTable.records` 的 `serde_json::Value` 一并换成 YAML 值类型（否决：它是内存中间表示、不是磁盘格式，改动会扩散到 `de_*` 与 `content_hash()`，超出用户拍板的「文件层面彻底移除 JSON」边界）。

**ADR 0002**：`serde_yml` 解析结果只经 typed serde 字段 / `de_*` 进入冻结定义；解码库版本固定（`Cargo.lock` 提交），跨平台输出逐字节一致由回归测试与 golden hash 锁定。

### D6 参考对照按矩阵 T3 主命中、T5 不命中

**决定**：MDX→glTF / BLP→PNG 是**离线格式转换**，命中 T3（`UPSTREAM.md:108` 已列 T3 借鉴项「42 张 SLK 表 schema、地图 JSON 维度、MDX 骨骼 / 蒙皮、BLP、粒子 PE2、挂点拼装、三车道分工」）；T5 指运行时场景装配 / 相机 / HUD（`UPSTREAM.md:110`），本 change 不命中。逐条结论见「## 参考项目对照」。

**备选**：① 判 T5 命中（否决：本 change 不写运行时呈现代码）；② 以 `ConcordRTS`（GPL-3.0-only）作 T3 参考（否决：`UPSTREAM.md:114` T3 / T4 / T5 MUST NOT 以其为参考，其 RA2/YR 专属格式不作 WC3 事实来源）；③ 从 `WarsmashModEngine`（AGPLv3）复制 JASS / 解析代码（否决：ADR 0001、仅借鉴语义、`UPSTREAM.md:53,96`）。

**ADR 0002**：参考项目只提供格式语义与结构，不提供运行时数值；`[待核]` / 缺口一律不冻结进权威定义。

### D7 编码、脚本与 CI 边界

**决定**：所有文件 UTF-8 无 BOM / LF / 末尾换行 / 无行尾空格（`python tools/check_encoding.py`）；源码注释中文、日志 / 错误信息英文（`CODEBUDDY.md §2/§3`）；`gen_misc_tables.py` 内置极简 YAML 读写器、零外部依赖、跨平台可复现（不写 `.ps1` / `.sh` / `.bat` / `.cmd`）；Rust 写完 `cargo fmt --all`、提交前 `-- --check`。每批完成判据含 `CARGO_BUILD_JOBS=1 python tools/verify_all.py` 与本地中文提交；push / CI 双平台 / 两台 Ubuntu 实机验收归人工、不标通过（`CODEBUDDY.md §4`）。

**备选**：① 用 `Path.write_text()` 改 tasks.md（否决：Windows 上会把 LF 转 CRLF、破坏四件套指纹触发规格解锁，见会话记忆 / 本纪要承重约束）；② 用 PowerShell 生成配置（否决：BOM / UTF-16，`CODEBUDDY.md §2`）。

**ADR 0002**：编码仅影响磁盘字节表示，不改变 typed 字段值；`content_hash()` 基于结构字段值、与编码 / 行尾无关。

## Risks / Trade-offs

- **[Risk] YAML 隐式类型漂移**（`yes` / `1e3` / `0x` 被推成 bool / float / int）→ Mitigation：`records` 单元格全带引号、`de_*` String/Number 分支共用 `decimal_to_i64`、回归测试 + 反向验证（改坏验红）锁定 `content_hash()`。
- **[Risk] MPQ crypt / PKWARE implode / Huffman 无参考算法源码**（参考缺口①）→ Mitigation：按公开格式规格自研、以 `StormLib.h` 宏常量作索引、不复制 C 实现；每批自带解析单测，缺口如实登记、不臆造。
- **[Risk] `w3u` / 42 张表固定 schema 清单无参考**（参考缺口②③）→ Mitigation：`w3u` 由本项目自行定义、结构模板不含真值；「42 张」不当固定规格，以 16 张必需表（`inject.rs:1133-1182`）为契约。
- **[Risk] 可注释 YAML 是自主设计、上游输出 JSON**（参考缺口④）→ Mitigation：`docs/references/EXPORT-YAML-SCHEMA.md` 定 schema、B0 已切 `serde_yml`，兼容性由 `cargo test -p w3-content` 验收。
- **[Risk] B0 先于规格门实施，四件套与已提交代码可能不自洽** → Mitigation：本轮按 `CODEBUDDY.md §8` 同一轮成文完整四件套、`openspec validate` 通过、`decision-memo.md`「待确认项」如实标注、`spec_gate_check()` 保持 `status: pending` 由人拍板。
- **[Risk] `config.yaml` / 指令 context 仍写 `SNAPSHOT_VERSION`「当前 12」，实际 17** → Mitigation：以源码为准（`crates/w3-core/src/snapshot.rs:138-139`），本 change 不改配置、不 bump，四件套统一声明 17 不变；文档漂移登记在 `decision-memo.md`，不静默改权威配置。
- **[Risk] 自有设备复制被误读为分发** → Mitigation：`decision-memo.md` / 规范 / `config.toml.example` 注释三处一致声明「同一用户自有设备间复制不是对第三方分发」，ADR 0001 措辞不放宽。
- **[Risk] 触发 ADR 0003 复核点却未落盘修订记录，归档后 ADR 正文 `:28` / `:64` 与主 `content-import` spec Purpose 长期打架** → Mitigation：由 B5 `tasks.md` 6.4 追加 `docs/decisions/0003-scope.md` 修订记录（触发 `:81`、翻转 `:28` / `:64`、只追加不改正文）并同步主 spec Purpose，验证 `openspec validate --strict` 通过且 Purpose 不再是 JSON；本轮规格门阶段不落盘 `docs/decisions/`，归档前未落盘 MUST 回到人拍板、不得静默归档（`decision-memo.md` 待确认项）。
- **[Risk] `crates/w3-core/examples/golden_hash.rs:919` 注释残留 `Misc/*.json`** → Mitigation：登记为已知限制（块三十九历史沿革注释、属注释文字非文件层面残留，B0 产物已全 `.yaml`），B5（tasks 6.2 文档收口）评估是否同步；MUST NOT 借改注释改 `w3-core` / 重取 golden hash / bump 三版本号。

## Migration Plan

B0 已落地（commit `d2cbfbf`）：读取层切 `serde_yml`、16 张必需表 / 6 个 fixture / `gen_misc_tables.py` 产物改 `.yaml`、`.gitignore` 加 `/local_data/`、`verify_all.py` `BANNED_DIRS` 补 `local_data`、`README.md:58` 键名歧义修正、新增 `docs/references/EXPORT-YAML-SCHEMA.md`、`NOTICE.md` 登记许可证。验证：golden hash `0xdefcd1bb1abd39b1` 不变、determinism 31 passed、`Verification OK`。

分批（详见 `tasks.md`，每批自带测试与文档、不集中到最后）：

1. **B1** 新建 `crates/w3-export/` + MPQ 解包（纯字节、跨平台、crypt/implode/Huffman/zlib）。
2. **B2** SLK/txt 16 张表 + CLI + 最小闭环（`--defs-dir` 与 `slk_dir` 目前**只在路径值上对齐**为 `local_data/tables`，代码层统一留 B2）。
3. **B3** 地图（w3i / w3e / doo 等维度与摆放）。
4. **B4** BLP→PNG / MDX→glTF / 音效。
5. **B5** 文档收口（`tasks.md` 6.4 追加 `docs/decisions/0003-scope.md` 修订记录并同步主 `content-import` spec Purpose；格式规范、NOTICE、规则文档同步核对结论、决策纪要归档）。

**回滚**：导出器是离线工具、产物只在 `local_data/`，回滚即停止使用 `w3-export` 并保留上游 JSON 导出路径；B0 的读取层 YAML 化如需回滚，按 `d2cbfbf` 反向补丁并同步 16 张表 / fixture 后缀，MUST 重跑 `cargo test -p w3-core --test determinism` 确认 golden hash 不变。任何四件套改动按 `CODEBUDDY.md §8` 同步回查其余三份并重走规格门。

## 参考项目对照

> 按 `openspec/config.yaml rules.design` 与 `CODEBUDDY.md §9`：`reference-researcher` 已在写本设计前产出只读「参考对照报告」，本小节逐条引用。矩阵 **T3 主命中、T5 不命中**（`docs/references/UPSTREAM.md:108` / `:110` / `:114`）。五个参考项目只读、不复制代码；`WarsmashModEngine`（AGPLv3）仅借鉴语义、`ConcordRTS`（GPL-3.0-only）按 `:114` MUST NOT 作 T3 参考。锚为固定提交内可核验路径，非逐行全量核验。

| # | 项目 / 路径 | 借鉴 | 不借鉴（含许可证理由） | 锚 |
|---|---|---|---|---|
| G1 | `godot_warcraft3`（MIT，固定提交 `18b7a70`）`tools/mpq-extract/src/detect.js` / `docs/data/PIPELINE.md` | 经典 1.27a 优先级序列、小写 `war3.mpq`、无 `Data/` 前缀、大小写不敏感、listfile 不完整需已知名探测 | **不借鉴** koffi / StormLib DLL 调用层（Windows-only、非跨平台、与「无 Windows API」冲突）；MIT 与 GPLv3 单向兼容（`docs/decisions/0001-license.md:49,15`），但本项目不复制 JS 代码 | `detect.js:5-11,14,24-33,43`；`PIPELINE.md:49`；`docs/data/WC3_ASSET_PATHS.md:10` / `CONTENT_PACKS.md:29`；`PIPELINE.md:45-52` / `stormlib.js:18-38` |
| G2 | `godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h`（MPQ v1 格式常量） | 仅作**规格索引**：`MPQ_FILE_IMPLODE` / `MPQ_FILE_SINGLE_UNIT` / `MPQ_COMPRESSION_{HUFFMANN,ZLIB,PKWARE}` / `MPQ_KEY_HASH_TABLE` / `MPQ_KEY_BLOCK_TABLE`、扇区 `512*2^wSectorSize` | **不复制**头文件 / C 实现；参考报告确认无算法源码，crypt / implode / Huffman 按公开格式规格自研 | `godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h:222-232,270-275,277-285,298-300,307,563-564` |
| G3 | `godot_warcraft3` `tools/slk-export/src/parse-slk.js` / `README.md` / `PIPELINE.md` | SYLK 子集：`ID/B/C/E`、`C;X;Y;K` sticky 列、引号内 `;` 不切分；输出 `source/headers/recordCount/records`；排除 `File*.slk` / `NotUsed_*` / `Custom_V*` / `Melee_V0` | **不借鉴** JS 解析器、已弃用 CSV、`index.json`；「42 张」不是固定规格；MIT 只读、不复制代码 | `parse-slk.js:2-10,18-37,44-63`；`README.md:31-36,49-64`；`PIPELINE.md:118-121,136-150` |
| G4 | `godot_warcraft3` `tools/map-parse/README.md` / `docs/architecture/MAP_DATA.md` | w3i v25 / w3e v11 / doo v8、`tilepointWidth=mapWidth+1`、`index=iy*width+ix` | **不借鉴** Godot `RefCounted` / `Wc3Heightfield` 运行时映射（T5 不命中） | `map-parse/README.md:29-48`；`MAP_DATA.md:19-21,50-72` |
| G5 | `godot_warcraft3` `PIPELINE.md` / `tools/asset-convert/README.md` / `docs/design/asset-convert/MDX_SKINNING_GODOT.md` | BLP / MDX 骨骼 / 蒙皮 / 挂点语义，以及离线格式转换分工 | **不借鉴** Godot `.scn` / PE2 / GDScript；glTF 交换按 JSON 标准保留 `serde_json` | `PIPELINE.md:88-101`；`asset-convert/README.md:5-9,20,153-161`；`MDX_SKINNING_GODOT.md:11-19,36-43` |
| G6 | `godot_warcraft3` `docs/architecture/ASSET_LANES.md` / `CONTENT_PACKS.md` / `docs/data/LEGAL.md` / `PIPELINE.md` | 三车道（视觉 / 数据 / 地图）分工与合规模型：导出数据留本机、不入库不分发 | 不放宽 ADR 0001；自有设备复制≠分发（用户 2026-12-03 澄清） | `ASSET_LANES.md:13-17,45-49`；`CONTENT_PACKS.md:34-40`；`LEGAL.md:10-27`；`PIPELINE.md:229-239` |
| G7 | `WarsmashModEngine`（AGPLv3）/ `ConcordRTS`（GPL-3.0-only） | 仅许可证与边界核对 | **不复制任何代码**：AGPLv3 仅语义参考、与 GPLv3 组合有条件未经 ADR 0001 复核不得引入；`ConcordRTS` 按 `UPSTREAM.md:114` T3 MUST NOT 以其为参考，其 RA2/YR 专属格式 / 规则 / 数值 MUST NOT 作 WC3 事实来源 | `UPSTREAM.md:53,96` / `:36,54,112,114`；`docs/decisions/0001-license.md:49,15` |

**参考缺口（如实登记，不臆造，回到用户拍板）**：

1. MPQ crypt / PKWARE implode / Huffman / zlib 实现细节：参考项目只有 `StormLib.h` 宏常量与预编译 DLL、**无算法源码** → 本项目按公开格式规格自行实现（用户 2026-12-03 ExitPlanMode 已批准完整实施计划）。
2. `w3u` 全仓无匹配，`tools/map-parse` 只覆盖 w3i/w3e/doo/wts/w3r/w3c/mmp/wpm → 本项目自行定义，结构模板不含真值。
3. 42 张表固定 schema 清单参考项目未给出 → 不当固定规格，以 16 张必需表为契约。
4. 可注释 YAML 是本项目自主设计（上游输出 JSON）→ `docs/references/EXPORT-YAML-SCHEMA.md` 定 schema。

> 缺口①③在 `decision-memo.md`「承重约束 / 待确认项」双标，锚指向本矩阵条目 G2/G3 与参考项目内路径；若规格门改判命中其它 T1–T7，MUST 补对照报告并回到用户拍板。

## Open Questions

无：4 项用户拍板（YAML / 彻底移除 JSON / `local_data/` / 首版全套）+ 自有设备复制澄清 + ExitPlanMode 批准的完整实施计划已定案；参考缺口均已有「自行实现 / 自行定义 / 不臆造」的处置，不需要改变 spec、方案或任务拆分的未决项。
