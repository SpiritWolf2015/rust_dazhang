---
status: 在写
owner: client-owner
crates: crates/w3-client/ crates/w3-content/
updated: 2027-01-02
---

# 05 HUD 皮肤与本机资源管理

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；合规边界见 ADR 0001，配置口径见 [`docs/development/02-本机客户端与配置.md`](../../development/02-本机客户端与配置.md)。

## 1. 背景

`hud.rs` / `real_map.rs` 与 `w3-content` 的贴图 / 模型读取器共同承接「本机合法导出资源 → 表现层只读装配」；`tileset_profile.rs` 另把地图高度场与 `Terrain.yaml` 派生成 6 层地表贴图配置。本篇回答「皮肤槽位、纹理数组、模型目录与多 tileset 地表混合如何组织、缺资源如何显式失败」（`crates/w3-client/src/tileset_profile.rs:1`）。

## 2. 结论

`[已核]` `hud.rs` 的 `HudSkinTextures` / `HudAssets` / `HudAssetError` 与 `get` / `set` / `len` / `is_empty` 是 egui 纹理装配面；`real_map.rs` 的 `RealMapPaths` / `HUD_SKIN_SLOTS` / `HudSkinImages` / `HudSkinImages::get` / `set` 给 31 个皮肤槽位提供图像资源（`crates/w3-client/src/hud.rs:57`；`crates/w3-client/src/hud.rs:142`；`crates/w3-client/src/hud.rs:149`；`crates/w3-client/src/real_map.rs:59`；`crates/w3-client/src/real_map.rs:94`；`crates/w3-client/src/real_map.rs:197`；`crates/w3-client/src/real_map.rs:230`）。

`[已核]` `w3-content/src/texture_array.rs` 的 `TEXTURE_LAYER_SIZE = 256` / `MAX_TEXTURE_LAYERS = 512` / `TextureArray` / `push_image` / `is_valid` 把地表贴图做成固定图层数组；`model_index.rs` 的 `ModelClass` / `ModelIndexError` / `ENTITY_MODEL_FILES` / `ModelCatalog::load` 把 FourCC 映射到 glTF 逻辑路径（`crates/w3-content/src/texture_array.rs:18`；`crates/w3-content/src/texture_array.rs:24`；`crates/w3-content/src/texture_array.rs:60`；`crates/w3-content/src/model_index.rs:25`；`crates/w3-content/src/model_index.rs:58`；`crates/w3-content/src/model_index.rs:182`）。

`[取舍]` 缺资源时以英文结构化日志显式降级（程序化皮肤 / `default_fonts` + ASCII / 纯色底图），不静默回落合成默认布局；资产与派生数据一律不入库（ADR 0001 路径 A / ADR 0004）（`crates/w3-client/src/hud.rs:149`；`crates/w3-content/src/texture_array.rs:44`）。

`[已核]` `tileset_profile.rs` 的 `GROUND_LAYER_COUNT = 6` / `TilesetKind` / `TilesetProfile` 从 `TerrainHeightfield`（`main_tileset_name` / `ground_tilesets`）与可选 `Terrain.yaml` 派生目录名、6 层 PNG 文件名与草 / 泥土 / 雪 / 岩石主题分类；`derive_tileset_profile` 在有表时按 `tileID → (dir, file)` 精确映射、缺表按中性文件名模板补齐 6 层并记英文 `key=value` 降级日志，`load_profile_tileset` 逐层解码并校验尺寸一致，缺图 / 解码失败 / 尺寸不一致一律显式返回错误，不静默回落纯色；`resolve_tileset_dir` 优先地图派生目录、其次显式配置目录；`real_map.rs::assemble_real_map` 把派生结果装入 `map.terrain_tiles`，路径名只是运行时索引、不含暴雪资产字节（ADR 0001 / R10.1 / R13.6）（`crates/w3-client/src/tileset_profile.rs:14`；`crates/w3-client/src/tileset_profile.rs:33`；`crates/w3-client/src/tileset_profile.rs:94`；`crates/w3-client/src/tileset_profile.rs:243`；`crates/w3-client/src/tileset_profile.rs:280`；`crates/w3-client/src/real_map.rs:683`；`crates/w3-client/src/real_map.rs:697`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `w3-client/hud` | egui 纹理与 HUD 资源 | `crates/w3-client/src/hud.rs:142` |
| `w3-client/real_map` | 本机路径、皮肤槽位与图像 | `crates/w3-client/src/real_map.rs:59` |
| `w3-content/texture_array` | 地表贴图图层数组 | `crates/w3-content/src/texture_array.rs:24` |
| `w3-content/model_index` | 模型目录与 FourCC 映射 | `crates/w3-content/src/model_index.rs:169` |
| `w3-content/gltf` | glTF 读取与子网格筛选 | `crates/w3-content/src/gltf.rs:294` |
| `w3-client/tileset_profile` | 6 层 tileset 派生、目录解析与加载校验 | `crates/w3-client/src/tileset_profile.rs:33`；`crates/w3-client/src/tileset_profile.rs:94`；`crates/w3-client/src/tileset_profile.rs:243` |

`[已核]` `GltfError` / `ModelIndexError` / `HudAssetError` 各自实现 `Display` / `Error`，把缺文件 / 解码失败显式分类；`GeosetFilter::from_wc3` 把本机数值映射成枚举（`crates/w3-content/src/gltf.rs:41`；`crates/w3-content/src/gltf.rs:262`；`crates/w3-content/src/model_index.rs:37`；`crates/w3-client/src/hud.rs:149`）。

## 4. 调用链

`[已核]` 链路为「`RealMapPaths` 本机路径 → `HudSkinImages` / `ModelCatalog::load` / `TextureArray::push_image` 读取 → `HudSkinTextures` egui 纹理 → `hud.rs` 只读呈现」；`SubMesh` 与 `GeosetFilter` 在 glTF 读取时筛选模型子网格（`crates/w3-client/src/real_map.rs:59`；`crates/w3-client/src/hud.rs:77`；`crates/w3-content/src/model_index.rs:182`；`crates/w3-content/src/gltf.rs:294`）。

来源锚：`crates/w3-client/src/hud.rs:57`、`crates/w3-content/src/texture_array.rs:60`

```mermaid
flowchart LR
    PATHS[RealMapPaths 本机路径] --> IMAGES[HudSkinImages 皮肤图像]
    PATHS --> CATALOG[ModelCatalog::load 模型目录]
    PATHS --> TEX[TextureArray::push_image 地表图层]
    IMAGES --> TEXTURES[HudSkinTextures egui 纹理]
    CATALOG --> SUBMESH[SubMesh GeosetFilter 子网格]
    TEX --> HUD[hud.rs 只读呈现]
    TEXTURES --> HUD
    SUBMESH --> HUD
```

上图节点对应 `crates/w3-client/src/hud.rs:57` 的纹理结构、`crates/w3-content/src/texture_array.rs:60` 的图层装配与 `crates/w3-content/src/model_index.rs:182` 的目录加载，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `PATHS` / `IMAGES` | 本机路径与皮肤槽位 | `crates/w3-client/src/real_map.rs:94` |
| `CATALOG` / `SUBMESH` | 模型目录与子网格筛选 | `crates/w3-content/src/gltf.rs:262` |
| `TEX` / `TEXTURES` | 图层数组与 egui 纹理 | `crates/w3-content/src/texture_array.rs:24` |
| `HUD` | HUD 资源集合 | `crates/w3-client/src/hud.rs:142` |

多 tileset 地表混合按地图切换 6 层贴图目录，整个过程为表现层只读装配（`crates/w3-client/src/tileset_profile.rs:1`）。

来源锚：`crates/w3-client/src/tileset_profile.rs:94`、`crates/w3-client/src/real_map.rs:683`

```mermaid
flowchart TD
    HF[TerrainHeightfield main_tileset_name ground_tilesets] --> PROFILE[derive_tileset_profile]
    TERRAIN[可选 Terrain.yaml tileID dir file] --> PROFILE
    PROFILE --> LAYERS[TilesetProfile layers 6 层与 TilesetKind]
    LAYERS --> DIR[resolve_tileset_dir 派生优先配置回落]
    DIR --> LOAD[load_profile_tileset 逐层解码与尺寸校验]
    LOAD --> TERRAIN_TILES[RealMap.terrain_tiles 表现层只读]
```

上图节点对应 `crates/w3-client/src/tileset_profile.rs:94` 的 profile 派生与 `crates/w3-client/src/real_map.rs:697` 的装配落点，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `PROFILE` / `LAYERS` | 按 `tileID` 精确映射或中性模板补齐 6 层 | `crates/w3-client/src/tileset_profile.rs:94`；`crates/w3-client/src/tileset_profile.rs:159` |
| `DIR` / `LOAD` | 目录优先级与缺图 / 尺寸不一致显式报错 | `crates/w3-client/src/tileset_profile.rs:280`；`crates/w3-client/src/tileset_profile.rs:243` |
| `TERRAIN_TILES` | 地图资源装配 | `crates/w3-client/src/real_map.rs:683`；`crates/w3-client/src/real_map.rs:697` |

## 5. 算法语义

`[已核]` `TEXTURE_LAYER_SIZE` / `MAX_TEXTURE_LAYERS` 把 GPU 纹理数组钉成固定规格，`is_empty` / `layer_bytes` / `is_valid` 是只读校验；`HUD_SKIN_SLOTS` 31 个槽位与 `HudSkinImages::get` / `set` 按槽名索引（`crates/w3-content/src/texture_array.rs:18`；`crates/w3-content/src/texture_array.rs:32`；`crates/w3-content/src/texture_array.rs:37`；`crates/w3-client/src/real_map.rs:94`；`crates/w3-client/src/real_map.rs:250`）。

`[取舍]` `ModelCatalog::load(converted_root, slk_root)` 同时需要模型目录与 SLK 表根，`ENTITY_MODEL_FILES` 给出实体模型文件清单；运行时只依赖自研导出产物，不读取参考项目的 JSON 表（`crates/w3-content/src/model_index.rs:58`；`crates/w3-content/src/model_index.rs:182`）。

`[已核]` `TilesetProfile::kind` 只依据目录名与图层名字符串的小写包含关系归入 `Snow` / `Grass` / `Dirt` / `Rock` / `Other`；`is_mixed` 取各层文件名下划线后语义词去 `.png` 后的 `BTreeSet`，至少两种不同前缀才判混合；`terrain_index` 要求 `tileID` 与 `file` 两列同时存在且 `dir` 非空，`file` 无 `.png` 后缀时补齐；缺表时 `default_layers` 按目录名选 `Lordw` / `Ashen` / `Barn` / `Lords` 前缀与固定词干模板、`fallback_layer` 按 `tileID` 尾两字符稳定匹配（`crates/w3-client/src/tileset_profile.rs:46`；`crates/w3-client/src/tileset_profile.rs:75`；`crates/w3-client/src/tileset_profile.rs:159`；`crates/w3-client/src/tileset_profile.rs:198`；`crates/w3-client/src/tileset_profile.rs:227`）。

## 6. 局限与已知缺口

`[待核]` 本机字体载体与字体许可证拍板回人拍板；`egui/default_fonts` 缺字体时以 ASCII 回落，CJK 字形由本机合法导出字体运行时提供（`crates/w3-client/src/hud.rs:142`）。

`[待核]` 真窗口像素对齐人工验收归人工 / VM、AI 不代签；导出数据不入库、不随发行物分发（`crates/w3-content/src/texture_array.rs:44`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| egui 纹理结构 | `crates/w3-client/src/hud.rs:57` |
| HUD 资源与错误 | `crates/w3-client/src/hud.rs:142` |
| 本机路径与槽位 | `crates/w3-client/src/real_map.rs:59` |
| 皮肤图像 | `crates/w3-client/src/real_map.rs:197` |
| 贴图图层数组 | `crates/w3-content/src/texture_array.rs:24` |
| 模型目录 | `crates/w3-content/src/model_index.rs:169` |
| `GROUND_LAYER_COUNT` / `TilesetKind` / `TilesetProfile` | `crates/w3-client/src/tileset_profile.rs:14`；`crates/w3-client/src/tileset_profile.rs:18`；`crates/w3-client/src/tileset_profile.rs:33` |
| `derive_tileset_profile` / `terrain_index` | `crates/w3-client/src/tileset_profile.rs:94`；`crates/w3-client/src/tileset_profile.rs:159` |
| `default_layers` / `fallback_layer` | `crates/w3-client/src/tileset_profile.rs:198`；`crates/w3-client/src/tileset_profile.rs:227` |
| `load_profile_tileset` / `resolve_tileset_dir` | `crates/w3-client/src/tileset_profile.rs:243`；`crates/w3-client/src/tileset_profile.rs:280` |
| `RealMap` 地表装配 | `crates/w3-client/src/real_map.rs:683`；`crates/w3-client/src/real_map.rs:697` |
