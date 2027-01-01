---
status: 在写
owner: content-owner
crates: crates/w3-content/ crates/w3-export/ crates/w3-render/
updated: 2027-01-01
---

# 04 glTF 与模型资产读取器

> 本文件是 L3' 推导层、非权威，只作本项目源码的只读分析；上游格式语义见 `docs/porting/warsmash/details/01-相机与场景组织.md`，合规边界见 ADR 0001。

## 1. 背景

MDX → glTF 是 B4 派生资产链的核心。本篇回答「自研导出器如何解析 MDX 并生成 glTF、内容层与渲染层如何消费」，补齐 `w3-export/export/mdx.rs` / `gltf.rs` 与 `w3-content/gltf.rs` / `w3-render/model.rs`。

## 2. 结论

`[已核]` `w3-export/src/export/mdx.rs` 定义 MDX 解析结构：`MdxSequence` / `MdxGeoset` / `MdxBone` / `MdxAttachment` / `MdxMaterial` / `MdxModel` 与 `parse_mdx(data)` 入口；`w3-export/src/export/gltf.rs` 的 `GltfDoc` / `Geom` / `render_gltf` 把解析结果写成 glTF 产物（`crates/w3-export/src/export/mdx.rs:36`；`crates/w3-export/src/export/mdx.rs:51`；`crates/w3-export/src/export/mdx.rs:68`；`crates/w3-export/src/export/mdx.rs:85`；`crates/w3-export/src/export/mdx.rs:128`；`crates/w3-export/src/export/mdx.rs:241`；`crates/w3-export/src/export/gltf.rs:52`；`crates/w3-export/src/export/gltf.rs:589`）。

`[已核]` `w3-content/src/gltf.rs` 是运行时读取器：`GltfError` / `GeosetFilter::from_wc3` / `is_entity` / `SubMesh`；`w3-render/src/model.rs` 的 `BoneDef` / `SequenceDef` / `GeosetAnimDef` / `AttachmentDef` / `FilterMode` 把模型定义映射成渲染结构（`crates/w3-content/src/gltf.rs:41`；`crates/w3-content/src/gltf.rs:262`；`crates/w3-content/src/gltf.rs:294`；`crates/w3-render/src/model.rs:37`；`crates/w3-render/src/model.rs:47`；`crates/w3-render/src/model.rs:59`；`crates/w3-render/src/model.rs:69`）。

`[取舍]` 派生资产只在本机由自研导出器生成、不入库；运行时 `ModelCatalog` 把 FourCC 映射到 glTF 逻辑路径，`SubMesh` 与 `GeosetFilter` 做子网格筛选，均属表现层只读装配（`crates/w3-content/src/model_index.rs:182`；`crates/w3-content/src/gltf.rs:275`）。

## 3. 模块与状态所有权

| 模块 | 职责 | 锚 |
|---|---|---|
| `w3-export/export/mdx` | MDX 二进制解析结构 | `crates/w3-export/src/export/mdx.rs:128` |
| `w3-export/export/gltf` | glTF 产物生成 | `crates/w3-export/src/export/gltf.rs:52` |
| `w3-content/gltf` | glTF 运行时读取与子网格 | `crates/w3-content/src/gltf.rs:294` |
| `w3-content/model_index` | FourCC → 模型路径 | `crates/w3-content/src/model_index.rs:169` |
| `w3-render/model` | 骨骼 / 序列 / 动画定义 | `crates/w3-render/src/model.rs:37` |
| `w3-render/resident` | 实例槽与批次 | `crates/w3-render/src/resident.rs:74` |

`[已核]` `MdxModel` 集中序列 / geoset / 骨骼 / 挂点 / 材质，`Geom` 与 `render_gltf` 把几何与材质写成 glTF 文档；`FilterMode::is_transparent` 与 `GeosetFilter::is_entity` 是渲染侧筛选判据（`crates/w3-export/src/export/mdx.rs:128`；`crates/w3-export/src/export/gltf.rs:256`；`crates/w3-render/src/model.rs:95`；`crates/w3-content/src/gltf.rs:275`）。

## 4. 调用链

`[已核]` 链路为「本机 MPQ 内 MDX 字节 → `parse_mdx` → `MdxModel` → `render_gltf` → glTF 产物 → `ModelCatalog::load` → glTF 运行时读取 / `SubMesh` → `w3-render` 模型定义 → `RenderBatch` 呈现」（`crates/w3-export/src/export/mdx.rs:241`；`crates/w3-export/src/export/gltf.rs:589`；`crates/w3-content/src/model_index.rs:182`；`crates/w3-render/src/model.rs:37`；`crates/w3-render/src/resident.rs:74`）。

来源锚：`crates/w3-content/src/gltf.rs:262`、`crates/w3-export/src/export/mdx.rs:241`

```mermaid
flowchart LR
    MDX[本机 MDX 字节] --> PARSE[parse_mdx MdxModel]
    PARSE --> GLTF[render_gltf GltfDoc]
    GLTF --> CATALOG[ModelCatalog::load FourCC 映射]
    CATALOG --> READ[gltf.rs SubMesh GeosetFilter]
    READ --> DEF[BoneDef SequenceDef GeosetAnimDef]
    DEF --> BATCH[RenderBatch 实例批次]
```

上图节点对应 `crates/w3-content/src/gltf.rs:262` 的子类筛选、`crates/w3-export/src/export/mdx.rs:241` 的解析入口与 `crates/w3-export/src/export/gltf.rs:589` 的产物生成，逐锚说明见下表。

| 图节点 | 语义 | 锚 |
|---|---|---|
| `PARSE` / `GLTF` | MDX 解析与 glTF 生成 | `crates/w3-export/src/export/mdx.rs:128` |
| `CATALOG` / `READ` | 模型目录与运行时读取 | `crates/w3-content/src/model_index.rs:169` |
| `DEF` / `BATCH` | 渲染模型定义与批次 | `crates/w3-render/src/resident.rs:65` |

## 5. 算法语义

`[已核]` `GeosetFilter::from_wc3(value)` 把本机 geoset 数值折成枚举，`is_entity` 判实体类，`FilterMode::is_transparent` 判透明材质；`AttachmentDef` / `BoneDef` / `SequenceDef` 是只读渲染定义（`crates/w3-content/src/gltf.rs:262`；`crates/w3-content/src/gltf.rs:275`；`crates/w3-render/src/model.rs:95`；`crates/w3-render/src/model.rs:69`）。

`[取舍]` `GltfError` / `ModelIndexError` 显式失败；`RenderBatch::add` / `instance_depth_compare` 按稳定序组织实例，不进权威状态 / 哈希 / 快照（`crates/w3-content/src/gltf.rs:41`；`crates/w3-content/src/model_index.rs:37`；`crates/w3-render/src/resident.rs:65`；`crates/w3-render/src/resident.rs:89`）。

## 6. 局限与已知缺口

`[待核]` MDX 骨骼 / 蒙皮、BLP 与粒子 PE2 的完整格式语义仍以上游考古结论为准；本篇只描述本项目解析结构，不冒充已全量对齐（`crates/w3-export/src/export/mdx.rs:241`）。

`[待核]` 真窗口像素对齐与模型装配人工验收归人工 / VM、AI 不代签；派生资产不入库（`crates/w3-content/src/gltf.rs:294`）。

## 7. 源码定位

| 主题 | 可核验锚 |
|---|---|
| MDX 序列 / geoset / 骨骼 | `crates/w3-export/src/export/mdx.rs:36` |
| MDX 模型容器 | `crates/w3-export/src/export/mdx.rs:128` |
| MDX 解析入口 | `crates/w3-export/src/export/mdx.rs:241` |
| glTF 文档与产物 | `crates/w3-export/src/export/gltf.rs:52` |
| glTF 运行时子网格 | `crates/w3-content/src/gltf.rs:294` |
| 渲染模型定义 | `crates/w3-render/src/model.rs:37` |
