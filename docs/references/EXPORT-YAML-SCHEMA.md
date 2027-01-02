# 本机导出数据格式与 `local_data/` 目录约定

本文件是**格式规范**：描述自研导出器 `w3-export` 生成的 YAML 文件 schema 与目录结构。所有导出数据都是 MPQ 派生资产，留在本机 `local_data/`（git 排除），**不得提交、不得随发行物分发、不得转发第三方**（ADR 0001）。仓库内只提供工具、本规范与不含真值的结构模板。

## 目录结构

```
local_data/
  mpq/                      # 自备合法客户端的 war3 1.27a MPQ 原件
  tables/Units/*.yaml       # 8 张真实 SLK 玩法表 + unitUI.yaml 模型映射 + 8 张元数据表（7 张 *MetaData.yaml + 可选 Units/DestructableData.yaml 分类表）
  tables/Doodads/*.yaml     # Doodads.yaml 装饰物模型映射
  tables/Misc/*.yaml        # 8 张内容层结构表
  tables/TerrainArt/*.yaml  # tileset 表
  maps/<slug>/*.yaml        # terrain-heightfield / units / doodads / object-changes（含 w3u 时）
  textures/*.png            # BLP→PNG
  models/*.gltf|*.bin       # MDX→glTF（glTF 交换格式本身是 JSON 标准）
  audio/*.wav|*.mp3         # 音效
```

`config.toml` 的 7 个键（`map_dir` / `tileset_table` / `minimap_image` / `tileset_dir` / `water_texture` / `models_dir` / `slk_dir`）指向上述目录；相对路径按进程 CWD 解析，建议从仓库根运行。`cargo run -p w3-app --example inject_export` 的 `<defs-dir>` 传 `local_data/tables`。

`--defs-dir` 一次导出 12 张玩法定义表、3 张表现层映射表（`Doodads/Doodads.yaml` / `Units/unitUI.yaml` / `TerrainArt/Terrain.yaml`）与 8 张 `Units/` 元数据 / 分类表（7 张 `*MetaData.yaml` + 新增 `Units/DestructableData.yaml`）；后两类与玩法表共用同一个自研 SYLK 解析器和 schema。元数据表把 `ureq`/`urqa`/`urqc`/`urq1..8` 等四字符字段 ID 映射成 `Requires*` 可读字段名（Warsmash `CUnitData.java:176-179` 同口径），由 `w3_content::metadata::MetaData` 作合并层输入；`w3-app::load_unit_metadata` 可选加载，不进 `load_export_definitions` 的 12 张必需表口径、不进内容哈希。新增的 `Units/DestructableData.yaml` 是**可选表**：列名实测 `DestructableID` / `category` / `tilesets` / `targType` / `armor` / `HP` / `goldRep` / `lumberRep` 等 57 列，由 `DestructableID` 主键与 `targType` 分类词（如 `tree`）/`HP`/`lumberRep` 四列给 `w3-content` 派生 `DestructableRow`，供 `w3-app` 注入 `w3-core` 的 `lumber_resources` 冻结类别集合，并把 EI 地图 doodads 落成中立不可移动的权威静态摆放；缺表时中性回落、类别集合为空、既有 `content_hash` 逐字节不变，不进 `load_export_definitions` 的 12 张必需表口径、不进 `w3-content` 的 `content_hash()`（注入态身份由 `w3-core` 定义哈希的 `0xA3` 采木真值尾段承载，非空才追加、随 `core_defs.content_hash()` 组合进对局身份），数值真值不冻结进编译期常量、产物不入库（ADR 0001 / ADR 0004）。供 `w3_content::ModelCatalog` 把 FourCC 映射到 glTF 逻辑路径；运行时只依赖自研导出产物，不读取只读参考项目的 JSON 表或 `asset-converted/` 目录。

## SlkTable YAML schema

每张 SLK 表一个 YAML 文件，顶层字段与 `w3_content::SlkTable` 一致：

```yaml
# 来源：war3.mpq -> Units/UnitBalance.slk
# 生成：w3-export；本文件为 MPQ 派生数据，不得提交 / 不得随发行物分发
source: "Units/UnitBalance.slk"
columns: 61
rows: 836
headers: ["unitBalanceID", "HP"]
recordCount: 836
records:
  - unitBalanceID: "hpea"
    HP: "250"       # 基础生命值（可加注释）
```

`recordCount` 必须等于 `records` 长度（0 豁免），由 `SlkTable::validate()` 校验。

`object-changes.yaml` 由 `war3map.w3u` 原生二进制解析产出（Warsmash `War3ObjectDataChangeset` 同口径），登记文件版本、原始/自定义表条目与四字符字段 ID、值类型，不贴原版字符串真值；官方 Melee 地图无 `war3map.w3u` 时不产出该文件。

`tools/scripts/gen_ability_audit.py` 从 `Units/AbilityData.yaml` / `Units/UnitAbilities.yaml`
汇总技能清单结构分布，产出 `AbilityAudit.yaml` 到本机 `local_data/`（git 排除、不入库），
供 p13 逐项 SLK 人工核对；只含计数 / 分档、不进 12 张必需表契约，不含具体技能名 / rawcode / 数值。

## 标量约定（重要）

- `records` 内**所有单元格一律写成带引号的字符串**：避免 YAML 隐式类型把 `yes` / `no` / `1e3` / `0x` 推成布尔或科学计数法，导致 `de_i64` / `de_fixed_raw` 解析出的权威数值漂移。内容层 `de_*` 的 String 分支与 Number 分支共用 `decimal_to_i64`，结果一致。
- 顶层元数据（`columns` / `rows` / `recordCount` / `headers`）保持原生类型，因为它们是 typed serde 字段。
- `terrain-heightfield.yaml` / `units.yaml` / `doodads.yaml` 是 typed serde 结构，数值字段保持原生类型，不加引号。
- 编码 UTF-8 无 BOM、LF、文件末尾换行、无行尾空格（`tools/scripts/check_encoding.py`）。源码注释中文、错误文本英文（CODEBUDDY.md §3）。
- glTF 模型交换格式本身是 JSON 标准，不在此 YAML 化范围内；`serde_json` 仅作为内存 `Value` 类型与 glTF 读取器保留。


## MPQ 解包输入约定（B1）

`w3-export` 只读 MPQ v1 归档字节，输入由 `--mpq` 指向本机单个归档（后续批次扩展为目录）。

- 只接受 magic `MPQ\x1A`、格式版本 0（MPQ v1）；hash 表大小 MUST 为 2 的幂。
- 归档内路径大小写不敏感、`/` 与 `\` 等价（名字哈希归一化）。
- hash / block 表按 `MPQ_KEY_HASH_TABLE` / `MPQ_KEY_BLOCK_TABLE` 解密；文件密钥由归档内文件名 basename 派生，`MPQ_FILE_FIX_KEY` 时按位置与大小修正。
- 扇区大小 `512 * 2^blockSize`；单块（`MPQ_FILE_SINGLE_UNIT`）与多扇区偏移表两种布局都要支持。加密多扇区文件用「扇区偏移表 `key-1`、第 `i` 扇区 `key+i`」的分段密钥解密。
- 当前支持未压缩、zlib（DEFLATE）、PKWARE DCL implode（多压缩字节 `0x08`）、Blizzard 自适应 Huffman（`0x01`）、IMA ADPCM mono/stereo（`0x40` / `0x80`）与音频组合掩码 `0x41` / `0x81`（先 Huffman 再 ADPCM），以及加密文件。PKWARE 解码器按公开格式规格自研：LSB-first 位流、固定码长/长度/距离表、binary 模式（`cmpType=0`）、输出长度由扇区 `target` 决定；经典 1.27a 四个 MPQ 的 `0x08` 扇区实测全为 binary 模式。ASCII 模式（`cmpType=1`）、含 PKWARE 的组合掩码、BZIP2 `0x10` / SPARSE `0x20` 与其它未定义组合掩码仍 MUST 显式报不支持、不静默降级（参考缺口①，见 `design.md`）。
- **B1 遗留缺陷修复（B4 实测发现）**：未设置 `FILE_COMPRESS` / `FILE_IMPLODE` 的文件没有扇区偏移表，文件字节直接就是内容（真实 1.27a 的 BLP / MDX / MP3 多为这种存储）；旧实现误按扇区表解析会报 `offsets are not monotonic`。B4 已修复并补改坏验红单测。
- 老式整文件 implode（`MPQ_FILE_IMPLODE` block 标志）与 patch 文件是独立于「多压缩字节 `0x08`」的存储布局，真实 1.27a 四个 MPQ 中这些标志全为 0，本批次显式报 `UnsupportedFileFlags`、不臆造解码。
- `--verify-pkware` 为本机自检：遍历归档内所有符合条件的多压缩扇区，对 `0x08` 扇区解码并核对输出长度，打印成功/失败数与内容聚合哈希，用于与独立参考实现逐字节比对；产物不入库、不含真值。
- 错误文本英文、不含本机绝对路径；导出器不运行游戏、不调用 Windows API / DLL，Linux 上只要能读到 MPQ 文件即可运行。

## B2：SLK/txt 表解析与 12 张必需表导出

`w3-export --mpq <base> [--mpq <patch> ...] --defs-dir <dir>` 一次产出完整 12 张必需表，目录结构与 `w3-app::load_export_definitions` 的 `<defs-dir>` 契约一致。

### 多 MPQ 优先级

- 命令行顺序中**后者优先级更高**（patch 覆盖 base）；只有「文件不存在」才回退到低优先级归档，其它解码错误立即失败、不静默降级。
- 经典 1.27a 优先级序列按只读参考项目 `tools/mpq-extract/src/detect.js:5-10`：`War3.mpq` → `War3x.mpq` → `War3xLocal.mpq` → `War3Patch.mpq`。
- 实测依据：8 张必需 SLK 中 `Units\AbilityBuffData.slk` 只存在于补丁归档，其余 7 张在补丁归档中也有覆盖版，故必须支持多归档合并，不能只读单个 MPQ。
- 排除规则（对齐 `tools/slk-export/src/cli.js`）：`File*.slk`、`NotUsed_*`、`Custom_V*`、`Melee_V0`；大小写不敏感，`/` 与 `\` 等价。

### SYLK（`.slk`）子集

- 记录类型 `ID` / `B` / `C` / `E`；`C;X;Y;K` 的 X 省略时列号递增、Y 省略时沿用当前行号（sticky）。
- 按 `;` 切分字段，**引号内的 `;` 不切分**；`K"..."` 去掉外层引号、双写引号 `""` 反转义为 `"`。
- 首行为列名；空列名补 `col_<n>`，重名列追加 `_<n>`；全空数据行跳过。
- **不做数值 / 布尔类型推断**：所有单元格统一保留为字符串，写出时一律加双引号。这样内容层 `de_i64` / `de_fixed_raw` 的 String 分支与 Number 分支共用 `decimal_to_i64`，解析结果确定且不漂移。
- 畸形输入（缺 `ID`、无 `C` 记录、坐标非数字 / 为 0 / 越界、引号未闭合）显式报错，不静默产出空表。

### txt 表（本项目自定义 schema）

`UI/*.txt` 等是「`[Section]` 段头 + `//` / `#` 注释 + `Key=Value`」纯文本，不是 SYLK。B2 自带解析能力、统一输出 `SlkTable` 三列 `section` / `key` / `value`（均为带引号字符串），`headers: ["section", "key", "value"]`。该 schema 是本项目自定义（参考缺口②同款处置：不臆造格式、在此登记），不进 12 张必需表，供后续批次消费；无法按 `=` 切分的非空行、空键显式报错。

### 12 张必需表

生产必需表契约由 `crates/w3-export/src/export/mod.rs` 的 `REQUIRED_UNITS`（8 张 Units SLK）与 `REQUIRED_MISC`（4 张 Misc 自定义结构表）定义，共 **12 张**；下表按测试夹具 `REQUIRED` 的 16 条全量口径列出 `Units` 8 张 + `Misc` 8 张，其中后 4 张 Misc 表属夹具额外口径、不进生产 `REQUIRED_MISC` 契约（C29 critic R7：4-MPQ 产物覆盖 12 张生产必需表、16 张夹具口径未全部产出，标题 12 与生产代码一致）。

| 目录 | 8 张（夹具 / 全量口径） | 来源 |
|---|---|---|
| `Units/*.yaml` | `UnitData` / `UnitBalance` / `UnitWeapons` / `UnitAbilities` / `AbilityData` / `ItemData` / `UpgradeData` / `AbilityBuffData` | 真实 SLK 表经 SYLK 解析 |
| `Misc/*.yaml` | `MechanismValues` / `UnitRoles` / `ShopShelves` / `CampScripts` / `DropTables` / `NeutralCategories` / `UnitCombatTypes` / `DefIdAliases` | 内容层自定义结构表，War3 客户端不导出 |

- `ShopShelves.yaml` 从 `Units/ItemData.slk` 逐条派生（`itemID` / `goldcost` / `class` / `stockMax` / `uses` / `usable` / `sellable`），效果三列保持中性；`MechanismValues.yaml` 缺省为单行空对象，提供 `Units/MiscGame.txt` 时投射 `damage_matrix` 一列——按 `DamageBonus*` 七行固定序派生 7×8 百分比整数矩阵、手工拼成 JSON 字符串写进单个单元格，缺字段 / 列数不符 / 倍率文本非法显式报错、不给 `MiscGame.txt` 时回落中性空表（`crates/w3-export/src/export/misc.rs:394-402`；`crates/w3-export/src/export/misc_tests.rs:306-316`）；其余 6 张为空结构表。`Misc/*.yaml` 仍是内容层自定义结构表、非客户端导出（`docs/references/EXPORT-YAML-SCHEMA.md:102`），未投射时 `source` 明写「无对应导出源」、投射时改记 `Units/MiscGame.txt DamageBonus*` 派生来源，不编造任何数值 / 原版字段名 / rawcode（ADR 0001 / 0004）。
- 本轮不新增 AI 难度 / deposit / insane / wave 帧相关列：本机合法导出表无对应列，AI 难度倍率与波次帧数值真值仍 `[待核]`（属参考缺口；消项由人用本机合法导出表 / 原版客户端核对，按 ADR 0004 运行时注入、不冻结编译期常量），列名清单结构与章节编号不变。
- 本轮补登 `UnitRoles.yaml` 新增 6 列 `isAltar` / `isProducer` / `trains` / `builds` / `isBuilding` / `isTownHall`（沿用 `damage_matrix` 补登写法；列名是内容层自定义键、非导出真值字段名）：`trains` / `builds` 由自研导出器从本机合法导出的 `Units/*UnitFunc.txt` 的 `Trains=` / `Builds=` 真值键派生（逗号分隔 `unitID` 原值串），`isBuilding` / `isTownHall` 取 `Units/UnitBalance.slk` 的 `isbldg` / `type` 分类列，`isAltar` / `isProducer` 由建筑分类与 `Units/UnitAbilities.slk` 的 `heroAbilList` 及 `Trains=` 清单组合判定；`Builds=` 建造菜单与 `Trains=` 训练表 MUST NOT 混用，缺列一律走显式默认（0 / false / 空串）、缺 `*UnitFunc.txt` 时新列显式中性、解析错误显式上报不静默降级（`crates/w3-export/src/export/misc.rs:140,335,387,546-549`；`crates/w3-content/src/definitions.rs:818-881`）。`source` 串为 `ROLES_DERIVED_SOURCE`（`crates/w3-export/src/export/misc.rs:140`），明写 `UnitBalance.slk` / `UnitAbilities.slk` / `*UnitFunc.txt` 的 `Trains=` / `Builds=` 派生来源与 `remaining flags neutral` 中性回落，与 `UnitRoleRow` rustdoc（`crates/w3-content/src/definitions.rs:818-829`）同源、不编造任何数值 / 原版字段名 / rawcode（ADR 0001 / 0004）；`REQUIRED_MISC` 仍 4 张、不新增表，`Misc/*.yaml` 目录结构与章节编号不变（供 `w3-app` 冻结 `altar_defs` / `production_options` / `build_options` 时按运行时真值注入，不冻结编译期常量）。
- 本轮明确**不新增** AI 难度 / 每趟采木量 / 金矿储量 / T2–T3 tier 门槛 / 起始人口列：本机合法导出表已核无对应列，属 ADR 0004 合法 `[待核]` 参考缺口（消项由人用本机合法导出表 / 原版客户端核对后按 ADR 0004 运行时注入），不臆造导出列、不冻结编译期常量，列名清单结构与章节编号不变。
- 语义与 `tools/scripts/gen_misc_tables.py` 一致，但由 Rust 导出器自带，CLI 一次产出完整 12 张、不依赖外部 Python 运行时。
- `recordCount` 恒等于 `records` 长度，由 `SlkTable::validate()` 校验。

### 标量约定实测口径（重要）

`serde_yml 0.0.13` 实测：裸 `yes` / `no` 仍解析为 **String**，但裸 `true` → Bool、`1e3` → Number(1000.0)、`0x10` → Number(16)。规格里「`yes`→布尔」是泛指风险，本项目实测不成立；**一律加引号的约定仍必要**，因为 `true` / `1e3` / `0x` 等确实会被推成非字符串，导致 `de_i64` 的 Bool 分支报错或 Number 分支解析出不同整数。反例①因此改用 `true` 作缺陷态，并在 `decision-memo.md` 如实登记该措辞差异——不改四件套文字、不触发规格解锁。

### 闭环自检

```bash
# 导出（路径按本机实际 MPQ 位置调整，产物写 git 排除的 local_data/）
cargo run -p w3-export -- --mpq <war3.mpq> --mpq <War3Patch.mpq> --defs-dir local_data/tables
# 内容层读取单表
cargo run -p w3-content --example load_export -- <map-dir> local_data/tables/Units/UnitBalance.yaml
# app 层加载完整 12 张表并冻结定义
cargo run -p w3-app --example inject_export -- <map-dir> local_data/tables
```

产物是 MPQ 派生数据，只写 `local_data/`（git 排除），`git status --short` 不得出现任何资产被跟踪。

## B3：地图解析与产物

`w3-export --map <file.w3x> --map-dir <dir>` 从一张地图导出 5 个 YAML 到 `<dir>`（git 排除的 `local_data/maps/<slug>/`）；归档内含 `war3map.w3u` 时额外产出第 6 个 `object-changes.yaml`。

### 内嵌 MPQ

- 经典 `.w3x` / `.w3m` 地图文件开头是 `HM3W` 头 + 512 字节前置数据，MPQ 归档从 **512 字节对齐**偏移开始；归档头内所有位置字段相对 MPQ 起点。`open_embedded` 按 512 对齐扫描 `MPQ\x1A` magic，取该偏移后的子切片复用标准 v1 解析路径。
- 地图内按已知文件名读 `war3map.w3e` / `war3map.w3i` / `war3mapUnits.doo` / `war3map.doo`（大小写不敏感由 MPQ hash 保证），不依赖 `(listfile)` 完整性。

### 版本口径与已知限制

- 本批按 `tasks.md` 4.1 的 **TFT `w3i v25` / `w3e v11` / `doo v8`** 口径；真实 1.27a `FrozenThrone/*.w3x` 实测 `w3i v25`、`w3e v11`、`doo v8 / subversion 11`，与规格一致。
- **ROC 时代 `.w3m`（`w3i v18` / `doo v7` / `subversion 9`）不在本批范围**：v7 单位记录布局与 v8 不同、只读参考项目也未覆盖，导出器显式报 `UnsupportedVersion`，绝不静默产出错位数据。登记为已知限制，需后续单独拍板。
- `war3map.w3i` 的 `name` 等字符串可能是 `TRIGSTR_xxx` 引用（指向本机 wts）；本批原样保留、不解析 wts。
- `war3map.doo` 末尾 specialDoodads 块不由内容读取层消费，忽略剩余字节、不臆造布局。

### 产物 schema

| 文件 | 来源 | schema |
|---|---|---|
| `terrain-heightfield.yaml` | `war3map.w3e` | typed `TerrainHeightfield`：`tilepointWidth = mapWidth + 1`、`index = iy * width + ix`、每顶点 7 字节、高度公式 `(groundRaw - 0x2000 + (layer-2)*0x0200)/4`、平行数组长度恒为顶点数 |
| `units.yaml` | `war3mapUnits.doo` | typed `UnitsFile`：`typeId` / `variation` / `position` / `angle` / `owner` / `flags` / `creationNumber` |
| `doodads.yaml` | `war3map.doo` | typed `DoodadsFile`：`id` / `variation` / `position` / `angle` / `flags` / `life` / `creationNumber` |
| `map-info.yaml` | `war3map.w3i` 最小子集 | **本项目自定义 schema**：`formatVersion` / `name` / `author` / `description` / `playableWidth` / `playableHeight` / `mainGroundType`；不进 `w3-content` 读取契约 |
| `custom-units.yaml` | 结构模板 | **本项目自定义 schema（参考缺口②）**，见下 |

数值字段保持原生类型、不加引号（`f64` 输出保证含小数点，避免被推成整数标量）；字符串字段一律加双引号。`heights` 等为 flow 数组，长度恒等于 `tilepointWidth × tilepointHeight`。doo 记录中的可变长字段（掉落物品集 / 背包 / 技能 / 随机单位分支）必须完整跳过才能定位下一条，未知上游字段由内容层 serde 忽略。

### `w3u` 自定义 schema（参考缺口②）

只读参考项目 `tools/map-parse` 全仓无 `w3u` 解析，WC3 原生 `war3map.w3u` 二进制格式**不在本批实现范围**。本项目只定义一个**不含真值的结构模板**：

```yaml
# Custom schema for war3map.w3u (reference gap 2)
# Structural template only: no WC3 native w3u binary is parsed.
formatVersion: 1
source: "war3map.w3u"
units: []          # 自定义单位 rawcode 清单，导出时恒为空
```

`units` 允许字符串列表（合成读写往返测试覆盖），导出时恒为空、不臆造行字段。schema 由 `parse_custom_units` / `render_custom_units` 往返锁定，**不冒充解析了原生二进制**。

### 闭环自检

```bash
cargo run -p w3-export -- --map <file.w3x> --map-dir local_data/maps/<slug>
cargo run -p w3-content --example load_export -- local_data/maps/<slug>
cargo run -p w3-app --example inject_export -- local_data/maps/<slug> local_data/tables
```

产物是 MPQ 派生数据，只写 `local_data/`（git 排除），`git status --short` 不得出现任何资产被跟踪。

## B4：派生资产（BLP→PNG / MDX→glTF / 音效）

```bash
# 可重复 --mpq 指定优先级（同 B2：后者优先、仅 FileNotFound 回退）
# 可重复 --include <子串> 限定导出范围；省略则遍历 (listfile) 全量导出
cargo run -p w3-export -- --mpq <war3.mpq> --mpq <War3Patch.mpq> \
  --assets-dir local_data --include "Textures/Footman"
```

| 输入（归档内逻辑路径） | 输出（相对 `--assets-dir`） | 转换 |
|---|---|---|
| `*.blp` | `textures/*.png` | BLP1 → RGBA8 PNG（filter 0、zlib、CRC32） |
| `*.mdx` | `models/*.gltf` + `models/*.bin` | MDX chunk → glTF 2.0 JSON + 外链小端 `.bin` |
| `*.wav` / `*.mp3` | `audio/*`（同名） | MPQ 扇区解码后的字节原样落盘 |

- **BLP1**：头 156 字节含 magic / content（0 = JPEG，1 = Direct 调色板）/ alphaBits / 宽高 / 16 组 mip 偏移与长度。经典 1.27a 四个 MPQ 实测 BLP 全为 JPEG 型（4 分量 1×1 采样 baseline SOF0，共享 JPEG 头在 0x9C 之后，每个 mip 的熵数据接在头后构成完整 JPEG 流）；Direct 型（256 项 BGRA 调色板 + 索引 + alpha 位流）同样实现。解码器按公开格式规格自研：规范 Huffman 表、定点 IDCT、4 通道顺序 `comp[2]/comp[1]/comp[0]/comp[3]`（与上游 PNG 产物同构，不套 CMYK→RGB 变换）。显式拒绝渐进式 SOF2 / 非 4 分量 / 非 1×1 采样，不静默产出错位像素。
- **MDX→glTF**：按 `MDLX` + 连续 `[tag][u32 size][payload]` chunk 解析 `VERS` / `MODL` / `SEQS` / `TEXS` / `MTLS` / `GEOS`（`VRTX` / `NRMS` / `UVAS` / `PTYP` / `PCNT` / `PVTX` / `GNDX` / `MTGC` / `MATS`）/ `BONE` / `ATCH` / `PIVT`，未知 chunk 按 size 跳过。坐标 `wc3ToGltfVec3(x,y,z) = [x, z, -y]`，顶点不乘 0.01，根节点 `scale=0.01`；材质带 `extras.wc3FilterMode`，贴图 URI 相对回指 `local_data/textures/`，每个 Sequence 一条 glTF Animation。产物兼容 `w3_content::gltf` 的中立子集。`TEXS` 记录 path 为空时按 `replaceableId` 取默认贴图（`11` / `31`–`37` 覆盖 Cliff 与各 tileset 树族，格式常量见只读参考项目 `tools/asset-convert/src/mdx-materials.js:9-23` 的 `REPLACEABLE_DEFAULTS`，自研 Rust 实现、不复制代码）；`1` / `2`（TeamColor / TeamGlow）由运行时按 owner 重染，导出层不生成占位贴图。树贴图 URI 由 `w3_content::gltf::resolve_seasonal_texture` 按 `mainTilesetName` 重定向到对应季节版本。`GEOS` 记录内 `UVAS` 是「UV 层数」标记（无 payload），紧随的 `UVBS` 子块才是第一套 UV 数据；`MATS` 与 `UVAS` 之间可能有对齐填充与非子块的原始顶点数据，须按已知 `UVAS`/`UVBS` 组合定位，否则 UV 退化成全 0、树冠被 alpha test 全部丢弃。`MATS` 项超出导出材质数时归到默认材质，避免该 geoset 无 material / 贴图而渲染成白色片。
- **音效**：WAV 经 MPQ 扇区解码后即为 PCM WAV。真实 1.27a 音频扇区绝大多数为 `0x41`（Huffman + ADPCM mono，`DataType` 实测以 7 为主）；首扇区常为 zlib 压缩的 RIFF / WAVE 头。MP3 音乐本身已压缩，归档内多为未压缩或 zlib，直接落盘。Huffman（FGK 自适应、9 张公开初始权重表）与 ADPCM（公开步长表）均按公开格式规格自研、零新增依赖。
- 产物是 MPQ 派生数据，只写 git 排除的 `local_data/`，`git status --short` 不得出现任何资产被跟踪（ADR 0001）。
- **单个资产失败不中断全量导出**：逐资产转换结果汇总为 `exported` / `failed` 两组，CLI 打印每条 `failed <逻辑路径>: <英文原因>` 与 `asset export summary: exported=N failed=M`，存在失败项时显式非零退出，MUST NOT 静默跳过或冒充全部成功。
- **已知限制（如实登记，不冒充已支持）**：BZIP2 `0x10` / SPARSE `0x20` 及含 PKWARE 的组合掩码仍显式失败；`.mdl` 文本模型不在本批转换范围；渐进式 / 非 4 分量 / 子采样 JPEG BLP 显式拒绝；单扇区输出短于 `target` 时按公开格式规格补零。地图内嵌 MPQ 不含 `war3mapMap.blp`，故自研导出器不产小地图底图，`minimap_image` 未配置时 HUD 用纯色底；真窗口 / Ubuntu 实机验收归人工，不标通过。

## 跨设备使用

导出器是跨平台纯 Rust，只读 MPQ 文件字节、不运行 war3 游戏、无 Windows 专用 API：Windows 导出后可把 `local_data/`（可不含 `mpq/`）复制到 Ubuntu 等机器，改 `config.toml` 路径即可使用；也可把 MPQ 复制到目标机后重新导出。YAML 是 UTF-8/LF 纯文本，平台无关，这正是本项目用 YAML 取代 JSON 的动机之一（可加注释、便于人工核对）。

仓库内只提供工具、本规范与 `crates/w3-export/templates/` 下**不含真值**的结构模板；真值数据一律由使用者在本机自备合法客户端生成，属本机私有数据，不进 git、不随发行物分发。
