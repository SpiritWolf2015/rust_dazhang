//! glTF 2.0 写出（离线资产导出 B4）。
//!
//! 把 [`MdxModel`] 转成可被 `w3-content::gltf::parse_gltf` 读取的 glTF 2.0
//! 子集：外链 `.bin`（纯小端）+ 自包含的 `.gltf` JSON。产物是 MPQ 派生数据，
//! 写 `local_data/models/`，绝不入库（ADR 0001）。
//!
//! ## 零依赖 JSON
//!
//! `w3-export` 不引入 `serde_json`，这里用一个极简 JSON 值树 + 手写转义写出；
//! 数字分 `Int` 与已校验有限值的 `Num` 字面量，字符串正确转义控制字符与引号。
//!
//! ## 坐标系与单位
//!
//! POSITION / NORMAL 和 PIVT 保持原生 MDX 的右手 Z-up 坐标和单位。
//! 只有标准 glTF 展示根绕 X 轴旋转 -90° 并缩放 0.01；游戏装配不烘焙该根。
//!
//! ## 贴图相对路径
//!
//! `.gltf` 位于 `local_data/models/<name 的目录>/`，贴图在
//! `local_data/textures/`，相对 URI 的 `..` 数量 = 1 + `name` 的目录段数。
//! MDX 内部 TEXS 路径大小写不保证与 `(listfile)` 落盘一致，故 URI 必须由
//! 编排层传入的「小写键 → 真值大小写落盘路径」索引解析后生成（见 D1）。

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use crate::export::ExportError;
use crate::export::mdx::MdxModel;

/// glTF `componentType` / `mode` / `target` 常量。
const FLOAT: i64 = 5126;
const UNSIGNED_INT: i64 = 5125;
const MODE_TRIANGLES: i64 = 4;
const ARRAY_BUFFER: i64 = 34962;
const ELEMENT_ARRAY_BUFFER: i64 = 34963;

/// 构造资产格式错误；`reason` 英文、不含本机绝对路径。
fn bad(logical: &str, reason: impl Into<String>) -> ExportError {
    ExportError::BadAsset {
        logical: logical.to_string(),
        reason: reason.into(),
    }
}

/// 贴图落盘相对路径索引：小写归一逻辑路径 → `(listfile)` 真值大小写落盘
/// 相对路径。键与值都是相对 `textures/` 的 `/` 分隔形态且含 `.png` 后缀；
/// 由编排层在模型转换前构造完毕，只读传入渲染层（design.md D1）。
pub type TexturePathIndex = BTreeMap<String, String>;

/// 一份 glTF 文档：JSON 文本字节与外链 `.bin` 字节。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GltfDoc {
    /// UTF-8、LF、末尾换行的 `.gltf` JSON 字节。
    pub json: Vec<u8>,
    /// 纯小端的 `.bin` 字节。
    pub bin: Vec<u8>,
    /// 无源贴图的英文结构化 warn 登记（工具输出，不进产物 JSON）。
    pub warnings: Vec<String>,
}

/// 贴图路径解析的三类结果（design.md D2）。
enum TextureResolution<'a> {
    /// 索引命中：`(listfile)` 真值大小写落盘相对路径。
    Resolved(&'a str),
    /// 无源贴图：索引未命中（`(listfile)` 无对应 `.blp` / `.tga` 可导出），
    /// 携带英文结构化 warn 文本，保留原 URI、不冒充已解析。
    SourceLess(String),
}

/// 极简 JSON 值树；`Obj` 的键都是静态字面量。
enum J {
    Int(i64),
    /// 已校验为有限值的数字字面量（f32 Display 的最短表示）。
    Num(String),
    Str(String),
    Bool(bool),
    Arr(Vec<J>),
    Obj(Vec<(&'static str, J)>),
}

/// 把 f32 转成 JSON 数字字面量；非有限值显式报错（JSON 不允许 NaN/Inf）。
fn num_f32(logical: &str, v: f32) -> Result<J, ExportError> {
    if !v.is_finite() {
        return Err(bad(logical, "non-finite float in glTF output"));
    }
    Ok(J::Num(format!("{v}")))
}

/// 三维向量 JSON 数组。
fn vec3(logical: &str, v: [f32; 3]) -> Result<J, ExportError> {
    Ok(J::Arr(vec![
        num_f32(logical, v[0])?,
        num_f32(logical, v[1])?,
        num_f32(logical, v[2])?,
    ]))
}

/// 白色调制与源透明度 `baseColorFactor`。
fn base_color_factor(logical: &str, alpha: f32) -> Result<J, ExportError> {
    Ok(J::Arr(vec![
        num_f32(logical, 1.0)?,
        num_f32(logical, 1.0)?,
        num_f32(logical, 1.0)?,
        num_f32(logical, alpha)?,
    ]))
}

/// 字符串转义：引号 / 反斜杠 / 控制字符；其余 UTF-8 字符原样输出。
fn escape_into(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
}

/// 把 JSON 值树序列化进 `out`；数字已在构造时校验，故此处不失败。
fn render(v: &J, out: &mut String) {
    match v {
        J::Int(i) => out.push_str(&i.to_string()),
        J::Num(s) => out.push_str(s),
        J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        J::Str(s) => {
            out.push('"');
            escape_into(out, s);
            out.push('"');
        }
        J::Arr(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                render(item, out);
            }
            out.push(']');
        }
        J::Obj(fields) => {
            out.push('{');
            for (i, (key, value)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('"');
                escape_into(out, *key);
                out.push_str("\":");
                render(value, out);
            }
            out.push('}');
        }
    }
}

/// 从归档逻辑路径拆出 `.bin` 的 stem 与回到 `local_data/` 的相对前缀。
/// `..` 数量 = 1（models 目录）+ `name` 的目录段数。
fn split_logical(name: &str) -> (String, String) {
    let parts: Vec<&str> = name.split('/').collect();
    let filename = parts.last().copied().unwrap_or("");
    let dir_segments = parts.len().saturating_sub(1);
    let stem = filename
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(filename);
    let stem = if stem.is_empty() { "model" } else { stem };
    let up = "../".repeat(1 + dir_segments);
    (stem.to_string(), up)
}

/// 贴图相对 URI：`<up>textures/<path>`；`path` 由调用点按三类口径决定，
/// 索引命中时是真值大小写落盘路径，无源贴图有限例外时是原 MDX 路径。
fn image_uri(up: &str, path: &str) -> String {
    format!("{up}textures/{path}")
}

/// 真值大小写落盘相对路径的合法性：非空、`.png` 后缀、`/` 分隔、非绝对
/// 路径、无 `.` / `..` 越界段。索引命中却非法属实现缺陷，MUST 显式失败。
fn valid_resolved_path(value: &str) -> bool {
    !value.is_empty()
        && value.ends_with(".png")
        && !value.contains('\\')
        && !value.starts_with('/')
        && value
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// 无源贴图路径的预期形态：小写归一、`.png` 后缀、无越界 `..` 段。
/// 形态不符属未预期的解析缺陷，不允许借有限例外静默放过。
fn valid_source_less_key(key: &str) -> bool {
    !key.is_empty()
        && key.ends_with(".png")
        && !key.contains('\\')
        && key.split('/').all(|seg| seg != "." && seg != "..")
}

/// 无源贴图的英文结构化 warn 文本：逐项登记小写归一路径与模型逻辑名，
/// 标明 `uri=original` / `resolved=false` / 无源原因，不写本机绝对路径、
/// 不泄露导出目录或 `config.toml` 路径。
fn source_less_warn(key: &str, logical: &str) -> String {
    format!(
        "warn event=texture_source_less path={key} model={logical} reason=no_exportable_blp_or_tga uri=original resolved=false"
    )
}

/// 输出英文结构化 warn 到显式 stderr（沿用 CLI 工具输出约定）。
fn emit_warn(warn: &str) {
    let mut stderr = std::io::stderr().lock();
    writeln!(stderr, "{warn}").expect("reason=stderr_write_failed");
}

/// 按三类口径解析 MDX 内部贴图路径（design.md D2）：
/// ① 索引命中且真值路径合法 → `Resolved`；② 索引未命中且形态符合无源贴图
/// → `SourceLess` + 英文 warn；③ 索引命中但真值路径非法、或形态异常等实现
/// 缺陷 → 英文错误文本显式失败，不回退未解析路径、不静默降级。
fn resolve_texture_path<'a>(
    texture_path: &str,
    index: &'a TexturePathIndex,
    logical: &str,
) -> Result<TextureResolution<'a>, ExportError> {
    let key = texture_path.replace('\\', "/").to_ascii_lowercase();
    match index.get(&key) {
        Some(resolved) if valid_resolved_path(resolved) => {
            Ok(TextureResolution::Resolved(resolved))
        }
        Some(_) => Err(bad(
            logical,
            format!("invalid texture index entry for key={key}"),
        )),
        None if valid_source_less_key(&key) => Ok(TextureResolution::SourceLess(source_less_warn(
            &key, logical,
        ))),
        None => Err(bad(
            logical,
            format!("unexpected texture path shape: {key}"),
        )),
    }
}

/// 几何缓冲构建器：`.bin` 字节 + bufferViews + accessors + 每个 primitive 的
/// POSITION / NORMAL / TEXCOORD_0 / indices accessor 索引。
struct Geom {
    bin: Vec<u8>,
    views: Vec<J>,
    accessors: Vec<J>,
    prim_accessors: Vec<(usize, usize, usize, usize)>,
}

impl Geom {
    /// 追加一段 4 字节对齐的数据，并登记一个紧密排列的 bufferView + accessor。
    fn add(
        &mut self,
        data: Vec<u8>,
        component_type: i64,
        count: usize,
        kind: &'static str,
        target: i64,
        bounds: Option<([f32; 3], [f32; 3])>,
        logical: &str,
    ) -> Result<usize, ExportError> {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        let byte_offset = self.bin.len();
        let byte_length = data.len();
        self.bin.extend_from_slice(&data);
        let view_index = self.views.len();
        self.views.push(J::Obj(vec![
            ("buffer", J::Int(0)),
            ("byteOffset", J::Int(byte_offset as i64)),
            ("byteLength", J::Int(byte_length as i64)),
            ("target", J::Int(target)),
        ]));
        let accessor_index = self.accessors.len();
        let mut fields = vec![
            ("bufferView", J::Int(view_index as i64)),
            ("byteOffset", J::Int(0)),
            ("componentType", J::Int(component_type)),
            ("count", J::Int(count as i64)),
            ("type", J::Str(kind.to_string())),
        ];
        if let Some((min, max)) = bounds {
            fields.push(("min", vec3(logical, min)?));
            fields.push(("max", vec3(logical, max)?));
        }
        self.accessors.push(J::Obj(fields));
        Ok(accessor_index)
    }

    /// POSITION：原生坐标与 min/max；不乘 0.01。
    fn push_positions(
        &mut self,
        positions: &[[f32; 3]],
        logical: &str,
    ) -> Result<usize, ExportError> {
        let mut data = Vec::with_capacity(positions.len() * 12);
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for &[x, y, z] in positions {
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return Err(bad(logical, "non-finite vertex position"));
            }
            let p = [x, y, z];
            for k in 0..3 {
                data.extend_from_slice(&p[k].to_le_bytes());
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        if positions.is_empty() {
            min = [0.0; 3];
            max = [0.0; 3];
        }
        self.add(
            data,
            FLOAT,
            positions.len(),
            "VEC3",
            ARRAY_BUFFER,
            Some((min, max)),
            logical,
        )
    }

    /// NORMAL：保留原生法线方向。
    fn push_normals(&mut self, normals: &[[f32; 3]], logical: &str) -> Result<usize, ExportError> {
        let mut data = Vec::with_capacity(normals.len() * 12);
        for &[x, y, z] in normals {
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return Err(bad(logical, "non-finite vertex normal"));
            }
            for v in [x, y, z] {
                data.extend_from_slice(&v.to_le_bytes());
            }
        }
        self.add(
            data,
            FLOAT,
            normals.len(),
            "VEC3",
            ARRAY_BUFFER,
            None,
            logical,
        )
    }

    /// TEXCOORD_0：VEC2/FLOAT，保持原值不翻转。
    fn push_uvs(&mut self, uvs: &[[f32; 2]], logical: &str) -> Result<usize, ExportError> {
        let mut data = Vec::with_capacity(uvs.len() * 8);
        for &[u, v] in uvs {
            if !u.is_finite() || !v.is_finite() {
                return Err(bad(logical, "non-finite UV"));
            }
            data.extend_from_slice(&u.to_le_bytes());
            data.extend_from_slice(&v.to_le_bytes());
        }
        self.add(data, FLOAT, uvs.len(), "VEC2", ARRAY_BUFFER, None, logical)
    }

    /// indices：SCALAR/UNSIGNED_INT（u32 LE）。
    fn push_indices(&mut self, indices: &[u32]) -> Result<usize, ExportError> {
        let mut data = Vec::with_capacity(indices.len() * 4);
        for &i in indices {
            data.extend_from_slice(&i.to_le_bytes());
        }
        self.add(
            data,
            UNSIGNED_INT,
            indices.len(),
            "SCALAR",
            ELEMENT_ARRAY_BUFFER,
            None,
            "",
        )
    }
}

/// 构建全部几何：校验 parallel 数组等长与索引越界后写 `.bin`。
fn build_geometry(model: &MdxModel, logical: &str) -> Result<Geom, ExportError> {
    let mut geom = Geom {
        bin: Vec::new(),
        views: Vec::new(),
        accessors: Vec::new(),
        prim_accessors: Vec::new(),
    };
    for (g, geo) in model.geosets.iter().enumerate() {
        let n = geo.positions.len();
        if geo.normals.len() != n || geo.uvs.len() != n {
            return Err(bad(
                logical,
                format!("geoset {g}: parallel array length mismatch"),
            ));
        }
        if geo.indices.iter().any(|&i| i as usize >= n) {
            return Err(bad(
                logical,
                format!("geoset {g}: index out of vertex range"),
            ));
        }
        let pos = geom.push_positions(&geo.positions, logical)?;
        let nrm = geom.push_normals(&geo.normals, logical)?;
        let uv = geom.push_uvs(&geo.uvs, logical)?;
        let idx = geom.push_indices(&geo.indices)?;
        geom.prim_accessors.push((pos, nrm, uv, idx));
    }
    Ok(geom)
}

/// 构建 images / textures / materials；`filterMode==1` → MASK，
/// `shadingFlags & 16` → doubleSided，`extras.wc3FilterMode` 写入混合模式。
fn build_materials(
    model: &MdxModel,
    up: &str,
    logical: &str,
    index: &TexturePathIndex,
) -> Result<(Vec<J>, Vec<J>, Vec<J>, Vec<String>), ExportError> {
    let mut images = Vec::new();
    let mut textures = Vec::new();
    let mut materials = Vec::new();
    let mut warnings = Vec::new();
    for (i, mat) in model.materials.iter().enumerate() {
        let mut pbr_fields = vec![("baseColorFactor", base_color_factor(logical, mat.alpha)?)];
        if !mat.texture_path.is_empty() {
            // 三类口径：命中用真值大小写；无源贴图保留原 URI 并登记 warn；
            // 实现缺陷由 `?` 显式失败，不写出容错 URI、不静默降级。
            let uri = match resolve_texture_path(&mat.texture_path, index, logical)? {
                TextureResolution::Resolved(resolved) => image_uri(up, resolved),
                TextureResolution::SourceLess(warn) => {
                    emit_warn(&warn);
                    warnings.push(warn);
                    image_uri(up, &mat.texture_path)
                }
            };
            let source = images.len();
            images.push(J::Obj(vec![("uri", J::Str(uri))]));
            let tex_index = textures.len();
            textures.push(J::Obj(vec![("source", J::Int(source as i64))]));
            pbr_fields.push((
                "baseColorTexture",
                J::Obj(vec![("index", J::Int(tex_index as i64))]),
            ));
        }
        let mut extras = vec![("wc3FilterMode", J::Int(mat.filter_mode as i64))];
        if mat.team_color_underlay {
            extras.push(("wc3TeamColorUnderlay", J::Bool(true)));
        }
        let mut fields = vec![
            ("name", J::Str(format!("material_{i}"))),
            ("pbrMetallicRoughness", J::Obj(pbr_fields)),
            ("extras", J::Obj(extras)),
        ];
        if mat.filter_mode == 1 {
            fields.push(("alphaMode", J::Str("MASK".to_string())));
            fields.push(("alphaCutoff", num_f32(logical, 0.5)?));
        }
        if mat.shading_flags & 16 != 0 {
            fields.push(("doubleSided", J::Bool(true)));
        }
        materials.push(J::Obj(fields));
    }
    Ok((images, textures, materials, warnings))
}

/// 每个 geoset 一个 mesh / 一个 TRIANGLES primitive。
fn build_meshes(model: &MdxModel, geom: &Geom, materials_len: usize) -> Vec<J> {
    let mut meshes = Vec::new();
    for (g, &(pos, nrm, uv, idx)) in geom.prim_accessors.iter().enumerate() {
        let mut fields = vec![
            (
                "attributes",
                J::Obj(vec![
                    ("POSITION", J::Int(pos as i64)),
                    ("NORMAL", J::Int(nrm as i64)),
                    ("TEXCOORD_0", J::Int(uv as i64)),
                ]),
            ),
            ("indices", J::Int(idx as i64)),
            ("mode", J::Int(MODE_TRIANGLES)),
        ];
        let mi = model.geosets[g].material_index as usize;
        // MDX 的 `MATS` 项可能超出导出材质数：真实 LordaeronTree0.mdx 的
        // geoset[0] 引用 1，但 MTLS 只有 1 个材质。只读参考项目
        // asset-convert 同样把这类 geoset 归到默认材质 0；不 clamp 会让该
        // geoset 没有 material / 贴图，渲染成白色树冠片。
        if materials_len > 0 {
            fields.push(("material", J::Int(mi.min(materials_len - 1) as i64)));
        }
        let mut mesh = vec![("name", J::Str(format!("geoset_{g}")))];
        if model.hidden_in_stand.get(g) == Some(&true) {
            mesh.push(("extras", J::Obj(vec![("wc3HiddenInStand", J::Bool(true))])));
        }
        mesh.push(("primitives", J::Arr(vec![J::Obj(fields)])));
        meshes.push(J::Obj(mesh));
    }
    meshes
}

/// 由 MDX ObjectId 关联枢轴；不存在时不写 translation，真实零向量则保留。
fn pivot_node(
    model: &MdxModel,
    name: &str,
    object_id: i32,
    used_ids: &mut BTreeSet<usize>,
    logical: &str,
) -> Result<J, ExportError> {
    let index = usize::try_from(object_id)
        .map_err(|_| bad(logical, format!("invalid node object id: {object_id}")))?;
    if !used_ids.insert(index) {
        return Err(bad(
            logical,
            format!("duplicate node object id: {object_id}"),
        ));
    }
    let mut fields = vec![
        ("name", J::Str(name.to_string())),
        (
            "extras",
            J::Obj(vec![("w3ObjectId", J::Int(object_id.into()))]),
        ),
    ];
    if let Some(&pivot) = model.pivots.get(index) {
        fields.push(("translation", vec3(logical, pivot)?));
    }
    Ok(J::Obj(fields))
}

/// 展示根下的网格、骨骼和挂点保持原生局部坐标。
fn build_nodes(
    model: &MdxModel,
    stem: &str,
    mesh_count: usize,
    logical: &str,
) -> Result<Vec<J>, ExportError> {
    let mut children: Vec<J> = Vec::new();
    let mut nodes: Vec<J> = Vec::new();
    // 每个 mesh 一个子节点。
    for g in 0..mesh_count {
        children.push(J::Int(nodes.len() as i64 + 1));
        nodes.push(J::Obj(vec![
            ("name", J::Str(format!("geoset_node_{g}"))),
            ("mesh", J::Int(g as i64)),
        ]));
    }
    let mut used_ids = BTreeSet::new();
    let pivot_nodes = model
        .bones
        .iter()
        .map(|node| (node.name.as_str(), node.object_id))
        .chain(
            model
                .attachments
                .iter()
                .map(|node| (node.name.as_str(), node.object_id)),
        );
    for (name, object_id) in pivot_nodes {
        children.push(J::Int(nodes.len() as i64 + 1));
        nodes.push(pivot_node(model, name, object_id, &mut used_ids, logical)?);
    }
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let root = vec![
        ("name", J::Str(stem.to_string())),
        ("scale", vec3(logical, [0.01, 0.01, 0.01])?),
        (
            "rotation",
            J::Arr(vec![
                num_f32(logical, -half)?,
                J::Int(0),
                J::Int(0),
                num_f32(logical, half)?,
            ]),
        ),
        ("children", J::Arr(children)),
    ];
    let mut all = vec![J::Obj(root)];
    all.extend(nodes);
    Ok(all)
}

/// 把 MDX 模型渲染成一份 glTF 2.0 文档。`name` 是归档内逻辑路径（可含
/// 反斜杠，统一按 `/` 处理），用于 `.bin` 文件名与贴图相对 URI 的 `..` 数；
/// `index` 是编排层构造的贴图真值大小写落盘路径索引，只读传入（design.md D1）。
pub fn render_gltf(
    model: &MdxModel,
    name: &str,
    index: &TexturePathIndex,
) -> Result<GltfDoc, ExportError> {
    let logical = name.replace('\\', "/");
    let (stem, up) = split_logical(&logical);
    let geom = build_geometry(model, &logical)?;
    let (images, textures, materials, warnings) = build_materials(model, &up, &logical, index)?;
    let meshes = build_meshes(model, &geom, materials.len());
    let nodes = build_nodes(model, &stem, meshes.len(), &logical)?;
    let bin_len = geom.bin.len();
    let doc = J::Obj(vec![
        (
            "asset",
            J::Obj(vec![
                ("version", J::Str("2.0".to_string())),
                ("generator", J::Str("w3-export".to_string())),
                (
                    "extras",
                    J::Obj(vec![("w3ModelBasis", J::Str("mdx-z-up-v1".to_string()))]),
                ),
            ]),
        ),
        (
            "buffers",
            J::Arr(vec![J::Obj(vec![
                ("uri", J::Str(format!("{stem}.bin"))),
                ("byteLength", J::Int(bin_len as i64)),
            ])]),
        ),
        ("bufferViews", J::Arr(geom.views)),
        ("accessors", J::Arr(geom.accessors)),
        ("images", J::Arr(images)),
        ("textures", J::Arr(textures)),
        ("materials", J::Arr(materials)),
        ("meshes", J::Arr(meshes)),
        ("nodes", J::Arr(nodes)),
        (
            "scenes",
            J::Arr(vec![J::Obj(vec![("nodes", J::Arr(vec![J::Int(0)]))])]),
        ),
        ("scene", J::Int(0)),
    ]);
    let mut json = String::new();
    render(&doc, &mut json);
    json.push('\n');
    Ok(GltfDoc {
        json: json.into_bytes(),
        bin: geom.bin,
        warnings,
    })
}

#[cfg(test)]
#[path = "gltf_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "gltf_texture_case_tests.rs"]
mod texture_case_tests;
