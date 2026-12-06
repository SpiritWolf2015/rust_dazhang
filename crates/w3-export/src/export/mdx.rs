//! MDX 模型解析（离线资产导出 B4）。
//!
//! 本模块把 MPQ 归档内的 `.mdx` 字节解析成中立几何中间表示，供 [`super::gltf`]
//! 转成 glTF 2.0；产物是 MPQ 派生数据，一律写 `local_data/`，绝不入库（ADR 0001）。
//! 格式语义按公开 MDX/TFT v800~1000 规格自研实现，不复制第三方代码。
//!
//! ## 文件与 chunk 结构
//!
//! 文件头是 4 字节 magic `MDLX`，随后是连续的
//! `[tag:4][size:u32 LE][payload:size]` chunk；遍历到数据结束，未知 chunk 一律按
//! `size` 跳过，绝不臆造。GEOS / MTLS / BONE / ATCH 内部又是各自的子结构，按
//! 4 字节对齐扫描已知 chunk 标记定位，跳过版本相关的裸 `u32` 前缀，避免错位。
//!
//! ## 显式失败
//!
//! magic 错误、chunk size 越界、chunk 头 / payload 截断、定长记录长度不齐、
//! `PTYP` 非三角形、`PVTX` 索引越界、parallel 数组长度不齐、内部 chunk 尺寸
//! 非元素宽度整数倍，都返回 [`ExportError::BadAsset`]，绝不静默产出错位几何。
//! 解析出的 `f32` 是冻结输入数据，不进权威状态 / 哈希 / 快照（ADR 0002）。

use crate::export::ExportError;

/// 错误里的逻辑标识；`parse_mdx` 不接收归档路径，统一用 `"mdx"` 占位。
const LOGICAL: &str = "mdx";

/// 构造资产格式错误；`reason` 英文、不含本机绝对路径。
fn bad(reason: impl Into<String>) -> ExportError {
    ExportError::BadAsset {
        logical: LOGICAL.to_string(),
        reason: reason.into(),
    }
}

/// 一条动画序列（`SEQS` 记录）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdxSequence {
    /// 序列名称。
    pub name: String,
    /// 起始帧。
    pub start: i32,
    /// 结束帧。
    pub end: i32,
    /// 是否非循环（loopFlag==1）。
    pub non_looping: bool,
    /// 移动速度。
    pub move_speed: f32,
}

/// 一个 geoset 的几何（顶点 / 法线 / UV / 索引并行数组）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdxGeoset {
    /// 顶点位置（WC3 Z-up 原始值）。
    pub positions: Vec<[f32; 3]>,
    /// 顶点法线。
    pub normals: Vec<[f32; 3]>,
    /// 第一套纹理坐标（UVAS 优先）。
    pub uvs: Vec<[f32; 2]>,
    /// 三角形索引（由 `PVTX` 的 u16 提升）。
    pub indices: Vec<u32>,
    /// 材质索引（`MATS` 矩阵索引表之后的独立字段）。
    pub material_index: u32,
    /// 每顶点的矩阵组号（`GNDX`）。
    pub vertex_groups: Vec<u32>,
}

/// 一根骨骼节点（`BONE` Node 头）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdxBone {
    /// 节点名称。
    pub name: String,
    /// 对象 ID。
    pub object_id: i32,
    /// 父节点 ID。
    pub parent_id: i32,
    /// 标志位。
    pub flags: u32,
    /// 关联 geoset ID。
    pub geoset_id: i32,
    /// 关联 geoset 动画 ID。
    pub geoset_anim_id: i32,
}

/// 一个挂载点节点（`ATCH` Node 头）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdxAttachment {
    /// 节点名称。
    pub name: String,
    /// 对象 ID。
    pub object_id: i32,
    /// 父节点 ID。
    pub parent_id: i32,
    /// 挂载点 ID。
    pub attachment_id: i32,
}

/// 静态材质：首层决定混合模式，队伍色底层可叠加一张漫反射贴图。
#[derive(Clone, Debug, PartialEq)]
pub struct MdxMaterial {
    /// 混合模式（`extras.wc3FilterMode`）。
    pub filter_mode: u32,
    /// 着色标志（bit 16 表示双面）。
    pub shading_flags: u32,
    /// 贴图槽 ID（-1 表示无贴图）。
    pub texture_id: i32,
    /// 归一化后的贴图相对路径（`.png`、`/` 分隔）。
    pub texture_path: String,
    /// 首层是可替换队伍色，贴图透明处显示实体所属队伍的颜色。
    pub team_color_underlay: bool,
}

impl Default for MdxMaterial {
    fn default() -> Self {
        Self {
            filter_mode: 0,
            shading_flags: 0,
            texture_id: -1,
            texture_path: String::new(),
            team_color_underlay: false,
        }
    }
}

/// 一个 MDX 模型的完整中间表示。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MdxModel {
    /// `MODL` 模型名。
    pub name: String,
    /// 动画序列。
    pub sequences: Vec<MdxSequence>,
    /// 几何 geoset 列表。
    pub geosets: Vec<MdxGeoset>,
    /// 骨骼节点。
    pub bones: Vec<MdxBone>,
    /// 挂载点节点。
    pub attachments: Vec<MdxAttachment>,
    /// 贴图路径（按 `TEXS` 记录顺序）。
    pub textures: Vec<String>,
    /// 材质（按 `MTLS` 记录顺序）。
    pub materials: Vec<MdxMaterial>,
    /// 能由基础 `Stand` 首帧确定为隐藏的网格；原始几何仍保留。
    pub(crate) hidden_in_stand: Vec<bool>,
    /// 枢轴点（WC3 Z-up 原始值）。
    pub pivots: Vec<[f32; 3]>,
}

/// 只读字节游标；所有读取都做边界检查，越界 / 截断返回 `BadAsset`。
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ExportError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| bad("offset overflow"))?;
        let slice = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| bad("truncated input"))?;
        self.pos = end;
        Ok(slice)
    }

    fn u16(&mut self) -> Result<u16, ExportError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Result<u32, ExportError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Result<i32, ExportError> {
        Ok(self.u32()? as i32)
    }

    fn f32(&mut self) -> Result<f32, ExportError> {
        Ok(f32::from_bits(self.u32()?))
    }
}

/// 读 NUL 结尾的定长字符串：截到第一个 NUL，UTF-8 有损解码，去首尾空白。
fn cstring(raw: &[u8]) -> String {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..end]).trim().to_string()
}

/// 贴图路径归一化：反斜杠改 `/`，`.blp/.tga/.dds` 后缀改 `.png`。
fn normalize_texture_path(raw: &str) -> String {
    let mut path = raw.replace('\\', "/");
    let lower = path.to_ascii_lowercase();
    for ext in [".blp", ".tga", ".dds"] {
        if lower.ends_with(ext) {
            path.truncate(path.len() - ext.len());
            path.push_str(".png");
            break;
        }
    }
    path
}

/// 一个 `[tag:4][size:4][payload:size]` chunk。
struct Chunk<'a> {
    tag: [u8; 4],
    payload: &'a [u8],
}

/// 读下一个 chunk；到数据末尾返回 `Ok(None)`，size 越界 / 头截断返回错误。
fn next_chunk<'a>(r: &mut Reader<'a>) -> Result<Option<Chunk<'a>>, ExportError> {
    if r.remaining() == 0 {
        return Ok(None);
    }
    if r.remaining() < 8 {
        return Err(bad("truncated chunk header"));
    }
    let t = r.take(4)?;
    let tag = [t[0], t[1], t[2], t[3]];
    let size = r.u32()? as usize;
    if size > r.remaining() {
        return Err(bad(format!("chunk size {size} exceeds remaining bytes")));
    }
    let payload = r.take(size)?;
    Ok(Some(Chunk { tag, payload }))
}

/// 解析 MDX 字节为中立模型；任何结构不合法都返回 `BadAsset`。
pub fn parse_mdx(data: &[u8]) -> Result<MdxModel, ExportError> {
    let mut r = Reader::new(data);
    if r.take(4)? != &b"MDLX"[..] {
        return Err(bad("bad MDLX magic"));
    }
    let mut model = MdxModel::default();
    let mut geoset_anims = Vec::new();
    let mut material_layers = Vec::new();
    let mut team_color_slots = Vec::new();
    while let Some(chunk) = next_chunk(&mut r)? {
        match &chunk.tag[..] {
            b"VERS" => parse_vers(chunk.payload)?,
            b"MODL" => parse_modl(chunk.payload, &mut model)?,
            b"SEQS" => parse_seqs(chunk.payload, &mut model)?,
            b"TEXS" => parse_texs(chunk.payload, &mut model, &mut team_color_slots)?,
            b"MTLS" => parse_mtls(chunk.payload, &mut material_layers)?,
            b"GEOS" => parse_geos(chunk.payload, &mut model)?,
            b"GEOA" => geoset_anims.push(chunk.payload),
            b"BONE" => parse_bone(chunk.payload, &mut model)?,
            b"ATCH" => parse_atch(chunk.payload, &mut model)?,
            b"PIVT" => parse_pivt(chunk.payload, &mut model)?,
            _ => {} // HELP / GLBS 等未知 chunk 按 size 跳过，绝不臆造
        }
    }
    // 贴图路径在全部 chunk 读完后回填，避免受 chunk 顺序影响。
    model.materials = material_layers
        .into_iter()
        .map(|layers| resolve_material(layers, &model.textures, &team_color_slots))
        .collect();
    if let Some(stand) = model
        .sequences
        .iter()
        .find(|seq| seq.name.eq_ignore_ascii_case("Stand"))
    {
        model.hidden_in_stand = vec![false; model.geosets.len()];
        for payload in geoset_anims {
            mark_hidden_geosets(payload, stand, &mut model.hidden_in_stand)?;
        }
    }
    Ok(model)
}

/// 解析 GEOA 固定头与透明度轨道。静态呈现只采基础 Stand，不播放动画。
fn mark_hidden_geosets(
    payload: &[u8],
    stand: &MdxSequence,
    hidden: &mut [bool],
) -> Result<(), ExportError> {
    let mut chunk = Reader::new(payload);
    while chunk.remaining() != 0 {
        let size = (chunk.u32()? as usize)
            .checked_sub(4)
            .ok_or_else(|| bad("invalid GEOA record size"))?;
        let mut record = Reader::new(chunk.take(size)?);
        let alpha = record.f32()?;
        record.take(16)?; // flags 与 RGB
        let id = record.u32()? as usize;
        let mut stand_alpha = Some(alpha);
        while record.remaining() != 0 {
            let width = match record.take(4)? {
                b"KGAO" => 4,
                b"KGAC" => 12,
                _ => break,
            };
            let count = record.u32()? as usize;
            let interpolation = record.u32()?;
            let global_sequence = record.i32()?;
            let stride = 4 + width * if interpolation > 1 { 3 } else { 1 };
            let len = count
                .checked_mul(stride)
                .ok_or_else(|| bad("GEOA track size overflow"))?;
            let keys = record.take(len)?;
            if width == 4 {
                stand_alpha =
                    stand_track_alpha(keys, stride, stand, interpolation, global_sequence)?;
            }
        }
        if let Some(value) = hidden.get_mut(id) {
            *value = stand_alpha.is_some_and(|alpha| alpha <= 0.0);
        }
    }
    Ok(())
}

fn stand_track_alpha(
    keys: &[u8],
    stride: usize,
    stand: &MdxSequence,
    interpolation: u32,
    global_sequence: i32,
) -> Result<Option<f32>, ExportError> {
    if global_sequence != -1 {
        return Ok(None);
    }
    let mut first = None;
    let mut constant = true;
    for key in keys.chunks_exact(stride) {
        let mut key = Reader::new(key);
        let frame = key.i32()?;
        let value = key.f32()?;
        if (stand.start..=stand.end).contains(&frame) {
            if let Some((_, initial)) = first {
                constant &= value == initial;
            } else {
                first = Some((frame, value));
            }
        }
    }
    // 没有区间内关键帧时 KGAO 的默认透明度为 1；不能串用建造、升级等序列的关键帧。
    // 首帧无法确定的插值不隐藏网格，静态管线不模拟全局序列或跨帧插值。
    Ok(match first {
        None => Some(1.0),
        Some((frame, value)) if frame == stand.start || interpolation == 0 || constant => {
            Some(value)
        }
        _ => None,
    })
}

/// `VERS`：版本只读取、不强制（不同版本 layout 由子解析器自适应）。
fn parse_vers(payload: &[u8]) -> Result<(), ExportError> {
    if payload.len() < 4 {
        return Err(bad("truncated VERS chunk"));
    }
    let _version = u32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
    Ok(())
}

/// `MODL`：起始 80 字节 NUL 结尾模型名，其余按 chunk size 跳过。
fn parse_modl(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    let mut r = Reader::new(payload);
    model.name = cstring(r.take(80)?);
    Ok(())
}

/// `SEQS`：每条记录 132 字节，只读 name / start / end / moveSpeed / loopFlag。
fn parse_seqs(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    const REC: usize = 132;
    if payload.len() % REC != 0 {
        return Err(bad("SEQS size is not a multiple of 132"));
    }
    for rec in payload.chunks_exact(REC) {
        let mut r = Reader::new(rec);
        let name = cstring(r.take(80)?);
        let start = r.i32()?;
        let end = r.i32()?;
        let move_speed = r.f32()?;
        let loop_flag = r.u32()?;
        // rarity / syncPoint / extent 按记录步长跳过，不臆造语义。
        model.sequences.push(MdxSequence {
            name,
            start,
            end,
            non_looping: loop_flag == 1,
            move_speed,
        });
    }
    Ok(())
}

/// 可替换贴图的默认逻辑路径（WC3 公开格式常量）。
///
/// 证据：只读参考项目 `tools/asset-convert/src/mdx-materials.js:9-23` 的
/// `REPLACEABLE_DEFAULTS`；只取格式语义事实，自研 Rust 实现、不复制代码。
/// `1`（TeamColor）保留语义供渲染器按 owner 配色，不生成占位贴图；
/// `2`（TeamGlow）与未知 id 不生成默认贴图。
fn replaceable_texture(id: u32) -> Option<&'static str> {
    match id {
        11 => Some("ReplaceableTextures/Cliff/Cliff0.blp"),
        31 => Some("ReplaceableTextures/LordaeronTree/LordaeronSnowTree.blp"),
        32 => Some("ReplaceableTextures/AshenvaleTree/Ice_Tree.blp"),
        33 => Some("ReplaceableTextures/BarrensTree/BarrensTree.blp"),
        34 => Some("ReplaceableTextures/NorthrendTree/NorthTree.blp"),
        35 => Some("ReplaceableTextures/Mushroom/MushroomTree.blp"),
        36 => Some("ReplaceableTextures/RuinsTree/RuinsTree.blp"),
        37 => Some("ReplaceableTextures/UndergroundTree/UnderTree.blp"),
        _ => None,
    }
}

/// `TEXS`：真实 1.27a 是 268 字节/条（`replaceableId[4] + path[260] + flags[4]`），
/// 另有 272 字节口径（`textureId/flags/replaceableId[12] + path[260]`）。两种步长
/// 都接受，path 从两个候选起点各取一次、取较长者，避免硬编码偏移 / 260 越界。
/// path 为空时按 `replaceableId` 取默认贴图，再统一归一化后缀与分隔符。
fn parse_texs(
    payload: &[u8],
    model: &mut MdxModel,
    team_color_slots: &mut Vec<bool>,
) -> Result<(), ExportError> {
    let rec = if payload.len() % 268 == 0 {
        268
    } else if payload.len() % 272 == 0 {
        272
    } else {
        return Err(bad("TEXS size is not a multiple of 268 or 272"));
    };
    for chunk in payload.chunks_exact(rec) {
        // 268 布局 path 在 offset 4；272 布局 path 在 offset 12。
        let from4 = cstring(&chunk[4.min(chunk.len())..]);
        let from12 = cstring(&chunk[12.min(chunk.len())..]);
        let path = if from4.len() >= from12.len() {
            from4
        } else {
            from12
        };
        let mut id = u32::from_le_bytes(chunk[0..4].try_into().map_err(|_| bad("TEXS id"))?);
        if id == 0 && rec == 272 {
            id = u32::from_le_bytes(chunk[8..12].try_into().map_err(|_| bad("TEXS alt id"))?);
        }
        let resolved = if path.is_empty() {
            replaceable_texture(id)
                .map(normalize_texture_path)
                .unwrap_or_default()
        } else {
            normalize_texture_path(&path)
        };
        model.textures.push(resolved);
        team_color_slots.push(path.is_empty() && id == 1);
    }
    Ok(())
}

/// `MTLS`：真实 1.27a 的每个材质记录以 `inclusiveSize`（本记录总字节数）
/// 开头，其后是 priorityPlane / flags 与 `LAYS` 段。按 inclusiveSize 分段
/// 遍历，绝不按固定步长硬切（实测 Footman.mdx 的材质长度依次为 48 / 76 /
/// 120 字节）。部分版本在最前面多一个 numMaterials 裸 u32，故两种起点都试。
fn mtls_records(payload: &[u8]) -> Option<Vec<&[u8]>> {
    fn walk(data: &[u8]) -> Option<Vec<&[u8]>> {
        let mut pos = 0usize;
        let mut records = Vec::new();
        while pos < data.len() {
            if pos + 4 > data.len() {
                return None;
            }
            let size = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
                as usize;
            if size < 12 || pos + size > data.len() {
                return None;
            }
            records.push(&data[pos..pos + size]);
            pos += size;
        }
        Some(records)
    }
    walk(payload).or_else(|| payload.get(4..).and_then(walk))
}

fn parse_mtls(payload: &[u8], materials: &mut Vec<Vec<MdxMaterial>>) -> Result<(), ExportError> {
    let records =
        mtls_records(payload).ok_or_else(|| bad("MTLS: inclusiveSize layout is inconsistent"))?;
    for record in records {
        materials.push(parse_layers(record)?);
    }
    Ok(())
}

/// 按 inclusiveSize 消费每个 LAYS 记录，跳过该层动画轨道等不参与静态呈现的字段。
fn parse_layers(record: &[u8]) -> Result<Vec<MdxMaterial>, ExportError> {
    let mut lays = None;
    let mut probe = 0usize;
    while probe + 4 <= record.len() {
        if &record[probe..probe + 4] == &b"LAYS"[..] {
            lays = Some(probe);
            break;
        }
        probe += 4;
    }
    let Some(offset) = lays else {
        return Ok(Vec::new());
    };
    let mut r = Reader::new(&record[offset + 4..]);
    let num_layers = r.u32()?;
    let mut layers = Vec::new();
    for _ in 0..num_layers {
        let bytes = (r.u32()? as usize)
            .checked_sub(4)
            .ok_or_else(|| bad("invalid material layer size"))?;
        let mut layer = Reader::new(r.take(bytes)?);
        layers.push(MdxMaterial {
            filter_mode: layer.u32()?,
            shading_flags: layer.u32()?,
            texture_id: layer.i32()?,
            ..MdxMaterial::default()
        });
    }
    Ok(layers)
}

fn resolve_material(
    layers: Vec<MdxMaterial>,
    textures: &[String],
    team_color_slots: &[bool],
) -> MdxMaterial {
    let mut layers = layers.into_iter();
    let mut material = layers.next().unwrap_or_default();
    let base_id = material.texture_id as usize;
    material.team_color_underlay =
        material.filter_mode <= 1 && team_color_slots.get(base_id) == Some(&true);
    if material.team_color_underlay {
        // 只合成经典队伍色底层及其 Alpha 混合漫反射层，不把发光等特效当实体材质。
        if let Some(overlay) = layers.find(|layer| {
            layer.filter_mode == 2
                && textures
                    .get(layer.texture_id as usize)
                    .is_some_and(|path| !path.is_empty())
        }) {
            material.texture_id = overlay.texture_id;
        }
    }
    material.texture_path = textures
        .get(material.texture_id as usize)
        .cloned()
        .unwrap_or_default();
    material
}

/// GEOS 内部 chunk 类型。
#[derive(Clone, Copy)]
enum GeosetTag {
    Vrtx,
    Nrms,
    Uvas,
    Uvbs,
    Ptyp,
    Pcnt,
    Pvtx,
    Gndx,
    Mtgc,
    Mats,
}

fn classify_geoset_tag(tag: &[u8]) -> Option<GeosetTag> {
    Some(match tag {
        b"VRTX" => GeosetTag::Vrtx,
        b"NRMS" => GeosetTag::Nrms,
        b"UVAS" => GeosetTag::Uvas,
        b"UVBS" => GeosetTag::Uvbs,
        b"PTYP" => GeosetTag::Ptyp,
        b"PCNT" => GeosetTag::Pcnt,
        b"PVTX" => GeosetTag::Pvtx,
        b"GNDX" => GeosetTag::Gndx,
        b"MTGC" => GeosetTag::Mtgc,
        b"MATS" => GeosetTag::Mats,
        _ => return None,
    })
}

/// 单个 geoset 的构建状态。
#[derive(Default)]
struct GeosetBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    uv_priority: u8, // 0=无, 1=UVBS, 2=UVAS（UVAS 优先）
    indices: Vec<u32>,
    ptyp: Option<u32>,
    pcnt: Option<u32>,
    vertex_groups: Vec<u32>,
    material_index: u32,
}

/// GEOS 子块里 `[tag][count]` 的 `count` 是**元素个数**，每个元素宽度固定。
fn geoset_element_width(kind: GeosetTag) -> usize {
    match kind {
        GeosetTag::Vrtx | GeosetTag::Nrms => 12,
        GeosetTag::Uvas | GeosetTag::Uvbs => 8,
        GeosetTag::Pvtx => 2,
        GeosetTag::Gndx => 1,
        GeosetTag::Ptyp | GeosetTag::Pcnt | GeosetTag::Mtgc | GeosetTag::Mats => 4,
    }
}

/// 真实 1.27a 的 `UVAS` 是「UV 层数」标记：`[tag][u32 层数]`（通常为 1），
/// **无 payload**；紧随的 `UVBS` 子块才是第一套 UV 数据（`[tag][顶点数][顶点数 × f32×2]`）。
/// 把 `UVAS` 当成 UV 数据读会吞掉整个 `UVBS`，使 UV 退化成全 0，树冠被
/// alpha test 全部 discard（白色纸片 / 空树）。合成 fixture 里 `UVAS` 也可能
/// 直接带 UV 数据，故按「后续 tag 是否为 UVBS」判定，不硬编码版本。
fn uvas_is_layer_count(record: &[u8], cursor: usize) -> bool {
    record.get(cursor + 8..cursor + 12) == Some(&b"UVBS"[..])
}

/// `GEOS`：真实 1.27a 的负载是若干 geoset 记录，每条以 `inclusiveSize`（本
/// geoset 总字节数）开头；记录内部是连续子块 `[tag(4)][count(u32)][count ×
/// 元素宽度 字节]`。注意 `count` 是元素个数而不是字节数（实测 Footman.mdx
/// 首个 geoset `VRTX` 的 count=447 表示 447 个 f32×3 顶点、共 5364 字节）；
/// 按字节数切会把顶点数组拦腰截断。真实经典格式在 MATS 矩阵索引表后
/// 还有未加 tag 的材质编号、选择字段、包围范围与序列范围，再接 UVAS。
fn parse_geos(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    let mut pos = 0usize;
    while pos + 4 <= payload.len() {
        let inclusive = u32::from_le_bytes([
            payload[pos],
            payload[pos + 1],
            payload[pos + 2],
            payload[pos + 3],
        ]) as usize;
        if inclusive < 8 || pos + inclusive > payload.len() {
            return Err(bad("GEOS: inclusiveSize out of bounds"));
        }
        let record = &payload[pos..pos + inclusive];
        let mut builder = GeosetBuilder::default();
        let mut cursor = 4usize; // 跳过本 geoset 的 inclusiveSize
        while cursor + 8 <= record.len() {
            let tag = &record[cursor..cursor + 4];
            let count = u32::from_le_bytes([
                record[cursor + 4],
                record[cursor + 5],
                record[cursor + 6],
                record[cursor + 7],
            ]) as usize;
            let Some(kind) = classify_geoset_tag(tag) else {
                break;
            };
            let width = if matches!(kind, GeosetTag::Uvas) && uvas_is_layer_count(record, cursor) {
                0
            } else {
                geoset_element_width(kind)
            };
            let bytes = count
                .checked_mul(width)
                .ok_or_else(|| bad("GEOS: sub-chunk size overflow"))?;
            let end = cursor
                .checked_add(8 + bytes)
                .ok_or_else(|| bad("GEOS: sub-chunk offset overflow"))?;
            if end > record.len() {
                return Err(bad("GEOS: sub-chunk exceeds geoset record"));
            }
            apply_geoset_chunk(kind, &record[cursor + 8..end], &mut builder)?;
            cursor = end;
            if matches!(kind, GeosetTag::Mats)
                && let Some((material, uv_offset)) = geoset_classic_tail(&record[end..])
            {
                builder.material_index = material;
                cursor += uv_offset;
            }
        }
        model.geosets.push(finalize_geoset(builder)?);
        pos += inclusive;
    }
    Ok(())
}

/// MATS 后的固定字段共 44 字节，每个序列范围 28 字节。用边界处的
/// UVAS 识别真实尾部，保留不带尾部的最小三角形夹具。
fn geoset_classic_tail(tail: &[u8]) -> Option<(u32, usize)> {
    let ranges = u32::from_le_bytes(tail.get(40..44)?.try_into().ok()?) as usize;
    let uv_offset = 44usize.checked_add(ranges.checked_mul(28)?)?;
    let uv_tag = tail.get(uv_offset..)?.get(..4)?;
    if uv_tag != b"UVAS" {
        return None;
    }
    let material = u32::from_le_bytes(tail[..4].try_into().ok()?);
    Some((material, uv_offset))
}

/// 把一个 GEOS 子 chunk 累积进当前 geoset；尺寸非元素宽度整数倍显式报错。
fn apply_geoset_chunk(
    kind: GeosetTag,
    data: &[u8],
    b: &mut GeosetBuilder,
) -> Result<(), ExportError> {
    match kind {
        GeosetTag::Vrtx => {
            if data.len() % 12 != 0 {
                return Err(bad("VRTX size is not a multiple of 12"));
            }
            let mut r = Reader::new(data);
            b.positions.clear();
            for _ in 0..data.len() / 12 {
                b.positions.push([r.f32()?, r.f32()?, r.f32()?]);
            }
        }
        GeosetTag::Nrms => {
            if data.len() % 12 != 0 {
                return Err(bad("NRMS size is not a multiple of 12"));
            }
            let mut r = Reader::new(data);
            b.normals.clear();
            for _ in 0..data.len() / 12 {
                b.normals.push([r.f32()?, r.f32()?, r.f32()?]);
            }
        }
        GeosetTag::Uvas | GeosetTag::Uvbs => {
            // `UVAS` 层数标记无 payload；真正的 UV 由随后的 `UVBS` 提供。
            if matches!(kind, GeosetTag::Uvas) && data.is_empty() {
                return Ok(());
            }
            if data.len() % 8 != 0 {
                return Err(bad("UVAS/UVBS size is not a multiple of 8"));
            }
            let priority = if matches!(kind, GeosetTag::Uvas) {
                2
            } else {
                1
            };
            let mut r = Reader::new(data);
            let mut uvs = Vec::with_capacity(data.len() / 8);
            for _ in 0..data.len() / 8 {
                uvs.push([r.f32()?, r.f32()?]);
            }
            if priority >= b.uv_priority {
                b.uv_priority = priority;
                b.uvs = uvs;
            }
        }
        GeosetTag::Ptyp => {
            if data.len() < 4 {
                return Err(bad("truncated PTYP chunk"));
            }
            b.ptyp = Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]));
        }
        GeosetTag::Pcnt => {
            if data.len() < 4 {
                return Err(bad("truncated PCNT chunk"));
            }
            b.pcnt = Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]));
        }
        GeosetTag::Pvtx => {
            if data.len() % 2 != 0 {
                return Err(bad("PVTX size is not a multiple of 2"));
            }
            let mut r = Reader::new(data);
            b.indices.clear();
            for _ in 0..data.len() / 2 {
                b.indices.push(r.u16()? as u32);
            }
        }
        GeosetTag::Gndx => {
            b.vertex_groups = data.iter().map(|&v| v as u32).collect();
        }
        GeosetTag::Mtgc => {
            // 矩阵组数仅作结构占位，索引列表由 MATS 提供，这里不臆造。
        }
        GeosetTag::Mats => {
            if data.len() % 4 != 0 {
                return Err(bad("MATS size is not a multiple of 4"));
            }
        }
    }
    Ok(())
}

/// 收尾一个 geoset：校验 PTYP / 索引 / parallel 数组，缺项补缺省值。
/// MDX 的 PTYP 沿用 OpenGL 图元常量，`4 = GL_TRIANGLES`（真实 1.27a 实测
/// 全为 4）；`0` 视为缺省三角形。其它图元显式拒绝，不静默产出错位几何。
fn finalize_geoset(b: GeosetBuilder) -> Result<MdxGeoset, ExportError> {
    if let Some(ptyp) = b.ptyp {
        if ptyp != 0 && ptyp != 4 {
            return Err(bad(format!("unsupported PTYP primitive type {ptyp}")));
        }
    }
    let vertex_count = b.positions.len();
    if !b.normals.is_empty() && b.normals.len() != vertex_count {
        return Err(bad("NRMS/VRTX length mismatch"));
    }
    if !b.uvs.is_empty() && b.uvs.len() != vertex_count {
        return Err(bad("UVAS/VRTX length mismatch"));
    }
    if !b.vertex_groups.is_empty() && b.vertex_groups.len() != vertex_count {
        return Err(bad("GNDX/VRTX length mismatch"));
    }
    if let Some(pcnt) = b.pcnt {
        if b.indices.len() != pcnt as usize {
            return Err(bad("PVTX count does not match PCNT"));
        }
    }
    if b.indices.iter().any(|&i| i as usize >= vertex_count) {
        return Err(bad("PVTX index out of vertex range"));
    }
    // 缺法线 / UV / 组号时按缺省值补齐到顶点数，保持并行数组等长（非错位几何）。
    let normals = if b.normals.is_empty() {
        vec![[0.0, 1.0, 0.0]; vertex_count]
    } else {
        b.normals
    };
    let uvs = if b.uvs.is_empty() {
        vec![[0.0, 0.0]; vertex_count]
    } else {
        b.uvs
    };
    let vertex_groups = if b.vertex_groups.is_empty() {
        vec![0u32; vertex_count]
    } else {
        b.vertex_groups
    };
    Ok(MdxGeoset {
        positions: b.positions,
        normals,
        uvs,
        indices: b.indices,
        material_index: b.material_index,
        vertex_groups,
    })
}

/// 按每个节点开头的 `inclusiveSize` 走节点序列；验证失败返回 `None`。
fn node_heads_by_size<'a>(
    payload: &'a [u8],
    head_len: usize,
    min_size: usize,
) -> Option<Vec<&'a [u8]>> {
    let mut pos = 0usize;
    let mut heads = Vec::new();
    while pos + 4 <= payload.len() {
        let size = u32::from_le_bytes([
            payload[pos],
            payload[pos + 1],
            payload[pos + 2],
            payload[pos + 3],
        ]) as usize;
        if size < min_size || pos + size > payload.len() {
            return None;
        }
        if pos + 4 + head_len > payload.len() {
            return None;
        }
        heads.push(&payload[pos + 4..pos + 4 + head_len]);
        pos += size;
    }
    if pos == payload.len() {
        Some(heads)
    } else {
        None
    }
}

/// 节点头提取：`head_lens` 是若干候选头长度（兼容 100/104、96/100 字节版本）。
/// 对每个候选先按 `inclusiveSize` 走，再试跳过可选前置 `numNodes`，最后仅当
/// 整段是若干等长记录时按固定步长回退；任何一步都不越界、不臆造。
fn node_heads<'a>(payload: &'a [u8], head_lens: &[usize]) -> Vec<&'a [u8]> {
    for &head_len in head_lens {
        let min_size = 4usize.saturating_add(head_len);
        if let Some(heads) = node_heads_by_size(payload, head_len, min_size) {
            return heads;
        }
        if payload.len() >= 4 {
            if let Some(heads) = node_heads_by_size(&payload[4..], head_len, min_size) {
                return heads;
            }
        }
        if !payload.is_empty() && payload.len() % head_len == 0 {
            return payload.chunks_exact(head_len).collect();
        }
    }
    Vec::new()
}

/// `BONE`：Node 头 = name[80] + 5 个 i32/u32（100 字节），104 字节版本
/// 末尾多出的 4 字节按保留区忽略。
fn parse_bone(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    for head in node_heads(payload, &[100, 104]) {
        let mut r = Reader::new(head);
        let name = cstring(r.take(80)?);
        model.bones.push(MdxBone {
            name,
            object_id: r.i32()?,
            parent_id: r.i32()?,
            flags: r.u32()?,
            geoset_id: r.i32()?,
            geoset_anim_id: r.i32()?,
        });
    }
    Ok(())
}

/// `ATCH`：Node 头 = name[80] + objectId/parentId/flags/attachmentId（96 字节），
/// 100 字节版本末尾多出的 4 字节按保留区忽略。
fn parse_atch(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    for head in node_heads(payload, &[96, 100]) {
        let mut r = Reader::new(head);
        let name = cstring(r.take(80)?);
        let object_id = r.i32()?;
        let parent_id = r.i32()?;
        let _flags = r.u32()?;
        let attachment_id = r.i32()?;
        model.attachments.push(MdxAttachment {
            name,
            object_id,
            parent_id,
            attachment_id,
        });
    }
    Ok(())
}

/// `PIVT`：f32×3 枢轴点数组。
fn parse_pivt(payload: &[u8], model: &mut MdxModel) -> Result<(), ExportError> {
    if payload.len() % 12 != 0 {
        return Err(bad("PIVT size is not a multiple of 12"));
    }
    let mut r = Reader::new(payload);
    for _ in 0..payload.len() / 12 {
        model.pivots.push([r.f32()?, r.f32()?, r.f32()?]);
    }
    Ok(())
}

#[cfg(test)]
#[path = "mdx_tests.rs"]
mod tests;
