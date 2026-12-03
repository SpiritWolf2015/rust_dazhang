# Proposal

## Why

现状：WC3 真值由上游只读参考项目 `godot_warcraft3` 的 Node 工具 `tools/dev-setup.mjs`（mpq-extract / slk-export / map-parse / asset-convert）从玩家本机经典 1.27a MPQ 导出成 JSON，落在仓库外，运行时由 gitignored `config.toml` 指向（`CODEBUDDY.md:59-62,78,101` / ADR 0003 P1 现状 `docs/decisions/0003-scope.md:28`）。痛点有三：外部工具链依赖、JSON 不能加注释、Linux 机器没有 war3 游戏就难以取得数据。2026-12-03 用户拍板自研 MPQ/SLK/BLP/MDX 原生解析器与跨平台 YAML 导出管线，Linux 免装游戏即可用。本 change 补齐该决策的 OpenSpec 四件套（B0 已在无规格下先行实施并提交 `d2cbfbf`，流程偏差如实登记在 `decision-memo.md`）。

## What Changes

- **BREAKING（磁盘格式）**：彻底移除 JSON 文件层面——运行时读取器只认 `.yaml`；磁盘导出表、fixture、16 张必需表、`tools/gen_misc_tables.py` 产物全 YAML。边界保留：`serde_json` 仅作内存 `Value` 类型与 glTF 交换标准（`crates/w3-content/src/table.rs:11`、`gltf.rs`、`w3-render/src/model.rs`）。
- 新增自研、跨平台的离线导出 crate `w3-export`：纯读 MPQ 文件字节、不运行 war3 游戏、无 Windows API，Linux 只要能读到 MPQ 即可运行；首版目标全套 —— MPQ 解包 + SLK/txt 表 + 地图 + BLP→PNG + MDX→glTF + 音效，彻底不依赖上游 Node 工具。
- 新增 git 排除目录 `local_data/` 组织本机资源与导出数据；仓库只放工具、格式规范（`docs/references/EXPORT-YAML-SCHEMA.md`）与**不含真值的结构模板**；`config.toml.example` 7 键指向 `local_data/`。
- YAML 标量加引号约定：`records` 单元格一律带引号字符串，避免隐式类型把 `yes` / `1e3` 推成布尔或科学计数法导致 `de_*` 数值漂移；`content_hash()` 基于结构字段值而非文件字节，格式切换不改哈希（`crates/w3-content/src/definitions.rs:2090`）。
- 缺表显式失败：`load_export_definitions` 的 16 张必需表缺失 / 解析失败 MUST 返回 `missing required export table`，不静默回退合成默认（`crates/w3-app/src/inject.rs:1133-1182`）。
- 不改 `w3-core`、不新增权威状态字段；三版本号 17 不变、golden hash `0xdefcd1bb1abd39b1` 不变、无新增权威状态字段进入 FNV-1a 状态哈希或由 `SNAPSHOT_VERSION` 定义的快照。

**ADR 与阶段**：本 change 引用 ADR 0001（资产/法律零资产边界）、ADR 0002（确定性契约）、ADR 0003（范围与分期）。路线图阶段 P0–P5 均已实施并归档（`CODEBUDDY.md §1`）；本 change 属离线导出工具链与内容读取层，非玩法 change，**触发 ADR 0003 复核点**「`godot_warcraft3` 导出格式变化，或决定自研解析器」（`docs/decisions/0003-scope.md:81`），并翻转 `:28` / `:64`「过渡期不写 Rust 原生 MPQ / SLK / MDX 解析器」前提；修订记录**由 B5 追加到 `docs/decisions/0003-scope.md`（见 `tasks.md` 6.4）、不改正文**，并同步主 `openspec/specs/content-import/spec.md` 的 Purpose（JSON → YAML）；**本轮规格门阶段不落盘 `docs/decisions/`**。不触及 `WC3-MELEE-RULES.md` 的 `R-x.y`。

**资产/法律边界影响（ADR 0001）**：零资产红线**不放宽**。用户澄清为同一用户自有 Win11 → 自有 Ubuntu 24.04 / 26.04 设备间复制、不是分发给第三方，故 ADR 0001「不随发行物分发 / 用户自备合法客户端」措辞不改；导出真值、`local_data/`、`*.mpq` / `*.slk` / 派生 PNG / GLB / 音效一律不入库（`.gitignore:72`、`tools/verify_all.py:27` `BANNED_DIRS`）。

**确定性影响（ADR 0002）**：导出器是离线工具，不进权威状态 / 状态哈希 / 快照；`w3-core` 零改动。确定性风险集中在 `content_hash()` 的字段集与顺序、以及 YAML 标量解析出的冻结定义值，须由回归测试与反向验证（改坏验红）锁定。

## Capabilities

### New Capabilities

- `native-asset-export`: 自研离线资产导出能力 —— 纯字节读取本机 MPQ、跨平台（Linux 免装游戏）、全套格式（MPQ/SLK/txt/地图/BLP/MDX/音效）导出到 git 排除的 `local_data/`，产出可注释 YAML 与派生资产；durable 系统行为，覆盖导出器契约、资产边界、缺表显式失败与格式规范。

### Modified Capabilities

- `content-import`: 现有 3 条 requirement 的 JSON 措辞属 spec 级行为变化 —— B0 已把运行时读取层从 `terrain-heightfield.json` / `units.json` / `doodads.json` 切到 `.yaml`（`crates/w3-content/src/load.rs:55` 的 `read_json` → `read_yaml` + `ContentError::Yaml`），并把「导出 JSON 不入库」改为「导出 YAML / 派生资产不入库 + `local_data/` git 排除」。delta 只写变化部分、不整篇重排。

## Impact

- 代码：新增 `crates/w3-export/`（离线 CLI + 解析器，SRP 独立 crate）；`w3-content/src/load.rs` / `definitions.rs` / `table.rs`、`w3-app/src/inject.rs`、`w3-client/src/real_map.rs`、`tools/gen_misc_tables.py`。`crates/w3-core/` 零改动。
- 依赖：`serde_yml 0.0.13` + `noyalib 0.0.5`（MIT OR Apache-2.0，`NOTICE.md:117-122` / `Cargo.lock`）；解码复用 `Cargo.lock` 既有 `flate2` / `miniz_oxide` / `zlib-rs` / `crc32fast`，PKWARE implode / Huffman / Blizzard crypt 自研、零新增依赖。
- 配置与门禁：`config.toml.example` 7 键、`.gitignore`、`tools/verify_all.py` `BANNED_DIRS`、`tools/check_code_budget.py`（新 crate 受单文件 2000 / 单函数 200 硬阈值与空 ratchet 基线约束）。
- 文档：`docs/references/EXPORT-YAML-SCHEMA.md`（YAML 格式规范 + 不含真值结构模板）、`NOTICE.md` 许可证登记；B5 追加 `docs/decisions/0003-scope.md` 修订记录并同步主 `content-import` spec Purpose（见 `tasks.md` 6.4）；规则文档 `WC3-MELEE-RULES.md` 无需同步。
- CI / 人工：push、CI 双平台、两台 Ubuntu 实机验收归人工；`cargo test -p w3-core --test determinism`（31 passed）与 golden hash 基线不变。
- 参考矩阵：T3 主命中、T5 不命中（`docs/references/UPSTREAM.md:108,110,114`），对照报告逐条落 `design.md`「## 参考项目对照」。
