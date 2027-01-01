---
status: 在写
owner: client-owner
crates: crates/w3-client/ crates/w3-content/
updated: 2027-01-01
---

# 05 HUD 皮肤与本机资源管理

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；合规边界见 ADR 0001，配置口径见 [`docs/development/02-本机客户端与配置.md`](../../development/02-本机客户端与配置.md)。

## 1. 背景

`hud.rs` / `real_map.rs` 与 `w3-content` 的贴图 / 模型读取器共同承接「本机合法导出资源 → 表现层只读装配」。本篇回答「皮肤槽位、纹理数组与模型目录如何组织、缺资源如何显式失败」。

## 2. 结论

`[已核]` `hud.rs` 的 `HudSkinTextures` / `HudAssets` / `HudAssetError` 与 `get` / `set` / `len` / `is_empty` 是 egui 纹理装配面；`real_map.rs` 的 `RealMapPaths` / `HUD_SKIN_SLOTS` / `HudSkinImages` / `HudSkinImages::get` / `set` 给 31 个皮肤槽位提供图像资源（`crates/w3-client/src/hud.rs:57`；`crates/w3-client/src/hud.rs:142`；`crates/w3-client/src/hud.rs:149`；`crates/w3-client/src/real_map.rs:59`；`crates/w3-client/src/real_map.rs:94`；`crates/w3-client/src/real_map.rs:197`；`crates/w3-client/src/real_map.rs:230`）。

`[已核]` `w3-content/src/texture_array.rs` 的 `TEXTURE_LAYER_SIZE = 256` / `MAX_TEXTURE_LAYERS = 512` / `TextureArray` / `push_image` / `is_valid` 把地表贴图做成固定图层数组；`model_index.rs` 的 `ModelClass` / `ModelIndexError` / `ENTITY_MODEL_FILES` / `ModelCatalog::load` 把 FourCC 映射到 glTF 逻辑路径（`crates/w3-content/src/texture_array.rs:18`；`crates/w3-content/src/texture_array.rs:24`；`crates/w3-content/src/texture_array.rs:60`；`crates/w3-content/src/model_index.rs:25`；`crates/w3-content/src/model_index.rs:58`；`crates/w3-content/src/model_index.rs:182`）。

`[取舍]` 缺资源时以英文结构化日志显式降级（程序化皮肤 / `default_fonts` + ASCII / 纯色底图），不静默回落合成默认布局；资产与派生数据一律不入库（ADR 0001 路径 A / ADR 0004）（`crates/w3-client/src/hud.rs:149`；`crates/w3-content/src/texture_array.rs:44`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `w3-client/hud` | egui 纹理与 HUD 资源 | `crates/w3-client/src/hud.rs:142` |
| `w3-client/real_map` | 本机路径、皮肤槽位与图像 | `crates/w3-client/src/real_map.rs:59` |
| `w3-content/texture_array` | 地表贴图图层数组 | `crates/w3-content/src/texture_array.rs:24` |
| `w3-content/model_index` | 模型目录与 FourCC 映射 | `crates/w3-content/src/model_index.rs:169` |
| `w3-content/gltf` | glTF 读取与子网格筛选 | `crates/w3-content/src/gltf.rs:294` |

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

## 5. 算法语义

`[已核]` `TEXTURE_LAYER_SIZE` / `MAX_TEXTURE_LAYERS` 把 GPU 纹理数组钉成固定规格，`is_empty` / `layer_bytes` / `is_valid` 是只读校验；`HUD_SKIN_SLOTS` 31 个槽位与 `HudSkinImages::get` / `set` 按槽名索引（`crates/w3-content/src/texture_array.rs:18`；`crates/w3-content/src/texture_array.rs:32`；`crates/w3-content/src/texture_array.rs:37`；`crates/w3-client/src/real_map.rs:94`；`crates/w3-client/src/real_map.rs:250`）。

`[取舍]` `ModelCatalog::load(converted_root, slk_root)` 同时需要模型目录与 SLK 表根，`ENTITY_MODEL_FILES` 给出实体模型文件清单；运行时只依赖自研导出产物，不读取参考项目的 JSON 表（`crates/w3-content/src/model_index.rs:58`；`crates/w3-content/src/model_index.rs:182`）。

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
