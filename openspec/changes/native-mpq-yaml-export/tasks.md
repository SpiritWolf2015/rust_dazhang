# Tasks

> 分批 B0–B5，每批自带测试与文档、不把测试集中到最后一组。每条 `- [ ] X.Y` 含验证方式。每批完成判据含 `CARGO_BUILD_JOBS=1 python tools/verify_all.py` 与本地中文提交（描述中文、英文 type 前缀）。push / CI 双平台 / 两台 Ubuntu 实机验收归人工，不标通过（`CODEBUDDY.md §4`）。B0 相关任务已标 `- [x]` 并注明流程偏差，详见 `decision-memo.md`。

## 1. B0 读取层 YAML 化（已完成，先于规格门实施）

- [x] 1.1 读取层切 `serde_yml`：`crates/w3-content/src/load.rs:55` `read_json` → `read_yaml` + `ContentError::Yaml`（**先于规格门实施，见决策纪要**）。验证：`cargo test -p w3-content` 通过、`grep -n read_yaml crates/w3-content/src/load.rs` 命中。
- [x] 1.2 16 张必需表 / 6 个 fixture / `tools/gen_misc_tables.py` 产物改 `.yaml`；`config.toml.example` 7 键指向 `local_data/`（**先于规格门实施，见决策纪要**）。验证：`crates/w3-app/tests/required_export_tables.rs` 通过、`grep -rn "\.json" config.toml.example` 无磁盘表残留。
- [x] 1.3 `.gitignore` 加 `/local_data/`（`:72`）、`tools/verify_all.py:27` `BANNED_DIRS` 补 `local_data`、`README.md:58` 键名歧义修正（**先于规格门实施，见决策纪要**）。验证：`python tools/verify_all.py` 资产扫描通过、`git ls-files | grep local_data` 为空。
- [x] 1.4 新增 `docs/references/EXPORT-YAML-SCHEMA.md`（含标量加引号约定与不含真值结构模板）、`NOTICE.md:117-122` 登记 `serde_yml 0.0.13` / `noyalib 0.0.5`（MIT OR Apache-2.0）（**先于规格门实施，见决策纪要**）。验证：`cargo metadata` 的 `license` 字段核对一致、`python tools/check_encoding.py` 通过。
- [x] 1.5 B0 确定性基线复核（**先于规格门实施，见决策纪要**）。验证：`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `final_hash=0xdefcd1bb1abd39b1`、`SNAPSHOT_VERSION`/`SIM_VERSION`/`PROTOCOL_VERSION` 均 17、`git diff -- crates/w3-core/` 为空。
- [x] 1.6 B0 批次门禁与本地中文提交（commit `d2cbfbf`，**先于规格门实施，见决策纪要**）。验证：`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`git log -1 --oneline` 描述为中文。

## 2. B1 新建 `w3-export` + MPQ 解包

- [x] 2.1 新建 `crates/w3-export/`（离线 CLI + crate 骨架），挂进虚拟 workspace 与 `Cargo.lock`；`w3-core` 不反向依赖。验证：`cargo build -p w3-export` 通过、`cargo tree -p w3-export` 无 `w3-core` 反向边、`python tools/check_code_budget.py` 无新增超标项（单文件 2000 / 单函数 200、ratchet 空基线）。
- [x] 2.2 实现 MPQ v1 解包纯字节路径：header / hash table / block table / 扇区 `512*2^wSectorSize`，`MPQ_FILE_SINGLE_UNIT` / `MPQ_FILE_IMPLODE` / `MPQ_COMPRESSION_*` 标志按 `godot_warcraft3/tools/mpq-extract/vendor/stormlib/include/StormLib.h:222-232,270-275,277-285,298-300,307,563-564` 规格索引，不复制头文件 / C 实现。验证：`cargo test -p w3-export --lib` 的 header / 表定位单测通过、`grep -rn "koffi\|stormlib.js" crates/w3-export/` 为空。
- [ ] 2.3 自研 Blizzard crypt / PKWARE implode / Huffman 解码，zlib / CRC 复用 `Cargo.lock` 既有 `flate2` / `miniz_oxide` / `zlib-rs` / `crc32fast`、零新增依赖（参考缺口①）。验证：`cargo test -p w3-export --lib` 覆盖各压缩标志的构造字节样本、`cargo tree -p w3-export` 无新增第三方解码 crate、`NOTICE.md` 无新条目。
- [x] 2.4 跨平台无游戏依赖：CLI 只读 MPQ 文件字节、不运行 war3 游戏、不调用 Windows API / DLL。验证：`cargo test -p w3-export` 中注入路径样本通过、`grep -rn "winapi\|windows-sys\|Command::new" crates/w3-export/` 无游戏进程启动、错误文本英文且不泄露本机绝对路径。
- [x] 2.5 B1 测试与文档自带：补 `crates/w3-export/` 中文模块级注释、`docs/references/EXPORT-YAML-SCHEMA.md` 增 MPQ 解包输入约定，写完后 `cargo fmt --all`、提交前 `cargo fmt --all -- --check`。验证：两条 fmt 命令通过、`python tools/check_source_conventions.py` 通过。
- [ ] 2.6 B1 完成判据与本地中文提交。验证：`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed 且 golden hash `0xdefcd1bb1abd39b1` 不变（导出器离线、不进权威状态，回归确认零影响）、`git log -1 --oneline` 描述为中文。

## 3. B2 SLK/txt 16 张表 + CLI + 最小闭环

- [x] 3.1 实现 SYLK 子集解析（`ID/B/C/E`、`C;X;Y;K` sticky 列、引号内 `;` 不切分）、txt 表解析，输出 `source/headers/recordCount/records` YAML；排除 `File*.slk` / `NotUsed_*` / `Custom_V*` / `Melee_V0`。验证：`cargo test -p w3-export --lib` 的 sticky 列 / 引号反例单测通过、`grep -rn "index.json\|csv" crates/w3-export/` 无已弃用路径。
- [x] 3.2 导出 16 张必需表到 `local_data/tables/`（8 张 `Units/*` + 8 张 `Misc/*`），`records` 单元格全带引号字符串、顶层 typed 字段原生类型；结构模板不含真值。验证：`cargo test -p w3-export` 产出表经 `serde_yml` 解析、`crates/w3-app/tests/required_export_tables.rs` 与 `cargo test -p w3-content` 通过、`git status --short` 无资产被跟踪。
- [x] 3.3 CLI 最小闭环与路径对齐：`--defs-dir` 与 `slk_dir` 目前只在路径值上对齐为 `local_data/tables`，**代码层统一在本批收口**（`design.md` Migration Plan）。验证：`w3-export --defs-dir local_data/tables` 与 `load_export_definitions` 读到同一 16 张表、`cargo run -p w3-content --example load_export -- <map-dir> <table.yaml>` 打印统计。
- [x] 3.4 缺表显式失败回归：删掉 `Units/UnitData.yaml` 后 `load_export_definitions` 返回 `missing required export table: Units/UnitData.yaml`，不静默回退合成默认。验证：`cargo test -p w3-app --test required_export_tables` 增加该负例并通过、不打印导出真值。
- [x] 3.5 旧 `.json` 文件存在时不回退的负例单测（对应 `content-import` delta「仅提供旧 JSON 不回退」Scenario）：目录只放旧 `terrain-heightfield.json` / `Units/UnitData.json` 而无对应 `.yaml` 时，读取器 MUST NOT 静默回退读 JSON、仍按缺表 / 解析失败显式报错。验证：`cargo test -p w3-content` 与 `cargo test -p w3-app --test required_export_tables` 增加该负例并通过、断言错误信息含缺表相对路径且无「已加载」日志、`git status --short` 无 `.json` 产物入库。
- [x] 3.6 新增回归测试反向验证（改坏验红，`CODEBUDDY.md §5` 形态①）：测试内构造「单元格未加引号致 `yes`→布尔」「`de_*` String/Number 分支不一致」「`content_hash()` 字段顺序被调换」三类反例并加元断言防退化，证明缺陷态失败、修复态通过。验证：`cargo test -p w3-content` 缺陷态输出留档（反例元断言必红）、修复态全绿；仅「全绿」不冒充验证。
- [x] 3.7 B2 确定性门禁与文档自带：`docs/references/EXPORT-YAML-SCHEMA.md` 补 16 张表 schema 与标量约定复核、`config.toml.example` 注释同步；写完后 `cargo fmt --all`、提交前 `cargo fmt --all -- --check`。验证：两条 fmt 通过、`python tools/check_encoding.py` 通过。
- [x] 3.8 B2 完成判据与本地中文提交。验证：`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `final_hash=0xdefcd1bb1abd39b1`、三版本号断言仍 17、`git log -1 --oneline` 描述为中文。

## 4. B3 地图解析

- [ ] 4.1 实现 w3i v25 / w3e v11 / doo v8 解析，按 `tilepointWidth=mapWidth+1`、`index=iy*width+ix`（`docs/architecture/MAP_DATA.md:19-21,50-72`），产出 `terrain-heightfield.yaml` / `units.yaml` / `doodads.yaml` 到 `local_data/maps/`。验证：`cargo test -p w3-export --lib` 的维度 / 索引单测通过、`cargo test -p w3-content` 的 heightfield 尺寸校验通过。
- [ ] 4.2 `w3u` 等参考缺口② 由本项目自行定义 schema，结构模板不含真值、不臆造格式。验证：`docs/references/EXPORT-YAML-SCHEMA.md` 登记该自定义 schema、`cargo test -p w3-export` 覆盖其读写往返、`git ls-files` 无真值文件。
- [ ] 4.3 B3 测试与文档自带 + 完成判据与本地中文提交。验证：`cargo test -p w3-export --lib` 全绿、`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed 且 golden hash 不变、`cargo fmt --all -- --check` 通过、`git log -1 --oneline` 描述为中文。

## 5. B4 BLP→PNG / MDX→glTF / 音效

- [ ] 5.1 实现 BLP→PNG，产出到 `local_data/textures/`；借用 `PIPELINE.md:88-101` / `asset-convert/README.md:5-9,20,153-161` 的 BLP 语义，不借鉴 Godot `.scn` / PE2 / GDScript。验证：`cargo test -p w3-export --lib` 的 BLP 像素样本解码单测通过、`git status --short` 无 PNG 被跟踪。
- [ ] 5.2 实现 MDX→glTF（骨骼 / 蒙皮 / 挂点语义见 `MDX_SKINNING_GODOT.md:11-19,36-43`），产出 `local_data/models/`；glTF 交换按 JSON 标准保留 `serde_json`（`gltf.rs` / `w3-render/src/model.rs`），不进磁盘表读取层。验证：`cargo test -p w3-export --lib` 的 glTF 结构单测通过、`grep -rn "serde_json" crates/w3-content/src/load.rs` 为空。
- [ ] 5.3 实现音效导出到 `local_data/audio/`，错误文本英文、UI / 日志不含中文路径。验证：`cargo test -p w3-export --lib` 覆盖音效字节样本、`python tools/check_source_conventions.py` 通过。
- [ ] 5.4 B4 测试与文档自带 + 完成判据与本地中文提交。验证：`docs/references/EXPORT-YAML-SCHEMA.md` 补派生资产目录约定、`cargo test -p w3-export` 全绿、`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed 且 golden hash 不变、`cargo fmt --all -- --check` 通过、`git log -1 --oneline` 描述为中文。

## 6. B5 文档收口与规格门回填

- [ ] 6.1 规则文档同步核对：结论「**无需同步**」——本 change 为离线导出管线与内容读取格式，不触及 `docs/references/WC3-MELEE-RULES.md` 的 `R-x.y` 玩法规则实现状态 / §13.7 / §15 / 参考项目数量（仍五个）；四件套 `design.md` 不引用 `R\d+`。验证：`git diff -- docs/references/WC3-MELEE-RULES.md` 为空、`decision-memo.md`「## 规则文档同步」小节写明该依据且非空、`python tools/verify_all.py` 的 `rule_doc_sync_check()` 结构门禁通过。
- [ ] 6.2 文档收口：`NOTICE.md` 复核 `serde_yml 0.0.13` / `noyalib 0.0.5` 与 `Cargo.lock` 一致、`docs/references/EXPORT-YAML-SCHEMA.md` 复核不含真值、`config.toml.example` 7 键复核指向 `local_data/`。验证：`cargo metadata` 许可证字段一致、`python tools/check_encoding.py` 与 `python tools/check_source_conventions.py` 通过。
- [ ] 6.3 规格门回填前置：由人跑 `critic` 规格门报告与 `python tools/verify_all.py --fingerprint native-mpq-yaml-export`，用户拍板后回填 `decision-memo.md`「## 规格门」的 `status: approved` / `fingerprint` / `approved_by` / `date`（本轮保持 `status: pending`，AI 不 self-approve）。验证：验收者回填后 `python tools/verify_all.py` 的 `spec_gate_check()` 指纹一致通过；本轮不预填、不冒充已批准。
- [ ] 6.4 ADR 0003 修订记录追加 + 主 spec Purpose 同步：在 `docs/decisions/0003-scope.md` 文末「修订记录」（`:84`）**追加**本 change 的修订段落——写明触发 `:81` 复核点「`godot_warcraft3` 导出格式变化，或决定自研解析器」、翻转 `:28`（P1 过渡期不写 Rust 原生 MPQ / SLK / MDX 解析器）与 `:64`（先写全套 Rust 原生格式解析器暂缓）前提、按惯例**只追加修订记录、不改正文**（不动 `:28` / `:64` 原文与文件头「状态」行）；并同步主 `openspec/specs/content-import/spec.md` 的 Purpose：`从本机导出的 JSON 加载` → `从本机导出的 YAML 加载`、`units.json` / `doodads.json` → `units.yaml` / `doodads.yaml`，消除归档后 ADR 正文 / 主 spec 与四件套打架。验证：`grep -n native-mpq-yaml-export docs/decisions/0003-scope.md` 命中修订记录段落、`git diff -- docs/decisions/0003-scope.md` 仅追加不改正文、`openspec validate native-mpq-yaml-export --strict` 通过、主 spec Purpose 不再是 JSON（Purpose 正文无 `JSON` / `.json` 加载措辞）、`python tools/check_encoding.py` 通过；本轮规格门阶段不落盘 `docs/decisions/`，规格门批准后随 B5 批次落盘。
- [ ] 6.5 B5 完成判据与本地中文提交、主 specs 变化复核（归档时 `content-import` 与新增 `native-asset-export` 合并进 `openspec/specs/`）。验证：`openspec validate native-mpq-yaml-export` 通过、`CARGO_BUILD_JOBS=1 python tools/verify_all.py` 输出 `Verification OK`、`cargo test -p w3-core --test determinism -- --nocapture` 31 passed、`cargo run -p w3-core --example golden_hash` 输出 `final_hash=0xdefcd1bb1abd39b1`、`git log -1 --oneline` 描述为中文；`openspec archive native-mpq-yaml-export -y` 由人在 CI 通过后执行并复核主 specs 已更新。

## Workflow follow-up

- push / CI 双平台（Ubuntu / Windows 跑同一 `python tools/verify_all.py`）、两台 Ubuntu 24.04 / 26.04 实机验收（Linux 免装 war3 游戏、可读 MPQ 即可导出）归人工，不标通过（`CODEBUDDY.md §4` / ADR 0002 复核记录）。
- 归档 `openspec archive native-mpq-yaml-export -y` 须在规格门 `status: approved` + 代码门 + 人工 push / CI 之后执行，由人确认主 `openspec/specs/` 已更新。
- 任何四件套 artifact 改动按 `CODEBUDDY.md §8` 同步回查其余三份并一起更新、重走规格门（重新出 `critic` 报告、由人拍板）；B0 已提交代码与本轮成文不自洽时，以本纪要「待确认项」如实登记、不静默改已提交 commit。
- 归档前 MUST 复核 `docs/decisions/0003-scope.md` 已追加本 change 的修订记录、主 `openspec/specs/content-import/spec.md` Purpose 已由 JSON 同步为 YAML（见 `tasks.md` 6.4）；若归档前仍未落盘，MUST 回到人拍板、不得静默归档（`decision-memo.md`「待确认项」）。
