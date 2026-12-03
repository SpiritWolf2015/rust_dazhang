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

## 跨设备使用

导出器是跨平台纯 Rust，只读 MPQ 文件字节、不运行 war3 游戏、无 Windows 专用 API：Windows 导出后可把 `local_data/`（可不含 `mpq/`）复制到 Ubuntu 等机器，改 `config.toml` 路径即可使用；也可把 MPQ 复制到目标机后重新导出。YAML 是 UTF-8/LF 纯文本，平台无关，这正是本项目用 YAML 取代 JSON 的动机之一（可加注释、便于人工核对）。

仓库内只提供工具、本规范与 `crates/w3-export/templates/` 下**不含真值**的结构模板；真值数据一律由使用者在本机自备合法客户端生成，属本机私有数据，不进 git、不随发行物分发。
