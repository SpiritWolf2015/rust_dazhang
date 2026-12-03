# 本机导出数据格式与 `local_data/` 目录约定

本文件是**格式规范**：描述自研导出器 `w3-export` 生成的 YAML 文件 schema 与目录结构。所有导出数据都是 MPQ 派生资产，留在本机 `local_data/`（git 排除），**不得提交、不得随发行物分发、不得转发第三方**（ADR 0001）。仓库内只提供工具、本规范与不含真值的结构模板。

## 目录结构

```
local_data/
  mpq/                      # 自备合法客户端的 war3 1.27a MPQ 原件
  tables/Units/*.yaml       # 8 张真实 SLK 表
  tables/Misc/*.yaml        # 8 张内容层结构表
  tables/TerrainArt/*.yaml  # tileset 表
  maps/<slug>/*.yaml        # terrain-heightfield / units / doodads
  textures/*.png            # BLP→PNG
  models/*.gltf|*.bin       # MDX→glTF
  sounds/                   # 音效
```

`config.toml` 的 7 个键（`map_dir` / `tileset_table` / `minimap_image` / `tileset_dir` / `water_texture` / `models_dir` / `slk_dir`）指向上述目录；相对路径按进程 CWD 解析，建议从仓库根运行。`cargo run -p w3-app --example inject_export` 的 `<defs-dir>` 传 `local_data/tables`。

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

## 标量约定（重要）

- `records` 内**所有单元格一律写成带引号的字符串**：避免 YAML 隐式类型把 `yes` / `no` / `1e3` / `0x` 推成布尔或科学计数法，导致 `de_i64` / `de_fixed_raw` 解析出的权威数值漂移。内容层 `de_*` 的 String 分支与 Number 分支共用 `decimal_to_i64`，结果一致。
- 顶层元数据（`columns` / `rows` / `recordCount` / `headers`）保持原生类型，因为它们是 typed serde 字段。
- `terrain-heightfield.yaml` / `units.yaml` / `doodads.yaml` 是 typed serde 结构，数值字段保持原生类型，不加引号。
- 编码 UTF-8 无 BOM、LF、文件末尾换行、无行尾空格（`tools/check_encoding.py`）。源码注释中文、错误文本英文（CODEBUDDY.md §3）。
- glTF 模型交换格式本身是 JSON 标准，不在此 YAML 化范围内；`serde_json` 仅作为内存 `Value` 类型与 glTF 读取器保留。


## MPQ 解包输入约定（B1）

`w3-export` 只读 MPQ v1 归档字节，输入由 `--mpq` 指向本机单个归档（后续批次扩展为目录）。

- 只接受 magic `MPQ\x1A`、格式版本 0（MPQ v1）；hash 表大小 MUST 为 2 的幂。
- 归档内路径大小写不敏感、`/` 与 `\` 等价（名字哈希归一化）。
- hash / block 表按 `MPQ_KEY_HASH_TABLE` / `MPQ_KEY_BLOCK_TABLE` 解密；文件密钥由归档内文件名 basename 派生，`MPQ_FILE_FIX_KEY` 时按位置与大小修正。
- 扇区大小 `512 * 2^blockSize`；单块（`MPQ_FILE_SINGLE_UNIT`）与多扇区偏移表两种布局都要支持。加密多扇区文件用「扇区偏移表 `key-1`、第 `i` 扇区 `key+i`」的分段密钥解密。
- 当前批次支持未压缩、zlib（DEFLATE）、PKWARE DCL implode（多压缩字节 `0x08`）与加密文件。PKWARE 解码器按公开格式规格自研：LSB-first 位流、固定码长/长度/距离表、binary 模式（`cmpType=0`）、输出长度由扇区 `target` 决定；经典 1.27a 四个 MPQ 的 `0x08` 扇区实测全为 binary 模式。ASCII 模式（`cmpType=1`）、含 PKWARE 的组合掩码、以及 Blizzard Huffman `0x01` / BZIP2 `0x10` / SPARSE `0x20` / ADPCM `0x40|0x80` 仍 MUST 显式报不支持、不静默降级（参考缺口①，见 `design.md`；Huffman 仅在音频组合掩码 `0x41` 出现、无独立真值向量，收敛留 B4 音效联调）。
- 老式整文件 implode（`MPQ_FILE_IMPLODE` block 标志）与 patch 文件是独立于「多压缩字节 `0x08`」的存储布局，真实 1.27a 四个 MPQ 中这些标志全为 0，本批次显式报 `UnsupportedFileFlags`、不臆造解码。
- `--verify-pkware` 为本机自检：遍历归档内所有符合条件的多压缩扇区，对 `0x08` 扇区解码并核对输出长度，打印成功/失败数与内容聚合哈希，用于与独立参考实现逐字节比对；产物不入库、不含真值。
- 错误文本英文、不含本机绝对路径；导出器不运行游戏、不调用 Windows API / DLL，Linux 上只要能读到 MPQ 文件即可运行。

## 跨设备使用

导出器是跨平台纯 Rust，只读 MPQ 文件字节、不运行 war3 游戏、无 Windows 专用 API：Windows 导出后可把 `local_data/`（可不含 `mpq/`）复制到 Ubuntu 等机器，改 `config.toml` 路径即可使用；也可把 MPQ 复制到目标机后重新导出。YAML 是 UTF-8/LF 纯文本，平台无关，这正是本项目用 YAML 取代 JSON 的动机之一（可加注释、便于人工核对）。

仓库内只提供工具、本规范与 `crates/w3-export/templates/` 下**不含真值**的结构模板；真值数据一律由使用者在本机自备合法客户端生成，属本机私有数据，不进 git、不随发行物分发。
