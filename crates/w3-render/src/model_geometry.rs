//! 真实 glTF 模型网格的表现层烘焙与展开（真实模型视觉阶段）。
//!
//! 上游 [`w3_content::ModelMesh`] 是模型网格；生产装配传入原生 Z-up 坐标、
//! UV 与 RGBA8 贴图。本模块把它烘焙成**表现层三角形**：逐顶点按 UV
//! 采样真实贴图像素写入顶点色、按三角形重心 alpha 剔除树叶镂空，再按摆放
//! 位姿展开成 [`SceneVertex`]。全部是纯 CPU `f32` 派生数据，MUST NOT 进入
//! 权威状态、状态哈希或快照（ADR 0002）。
//!
//! 采用「CPU 烘焙进顶点色」而非 GPU 逐像素纹理采样，是为保持既有单管线 /
//! 单 draw call / `SceneVertex` 布局零改动（前几轮反复黑屏的经验），同时
//! 让真实模型几何与真实贴图颜色上屏；逐像素过滤与骨骼蒙皮留后续阶段。

use std::collections::BTreeMap;

use w3_content::{GeosetFilter, ModelMesh, RgbaImage, SubMesh};

use crate::model::team_color;
use crate::scene::{
    SceneVertex, TEX_MODE_ADDITIVE, TEX_MODE_ALPHA_TEST, TEX_MODE_COLOR, TEX_MODE_TEAM_COLOR,
    TEX_MODE_TEXTURE,
};

/// glTF → 玩法世界坐标缩放：与 `real_map` 的 `WORLD_SCALE = 2/128` 一致。
/// glTF `POSITION` 是 WC3 模型单位（1 tile = 128），玩法世界 1 tile = 2。
pub const MODEL_WORLD_SCALE: f32 = 2.0 / 128.0;

/// 真实模型的**表现层显示放大系数**。
///
/// WC3 模型按 `MODEL_WORLD_SCALE` 换算后是真实比例（农民约 2 世界单位、主城
/// 约 18），但既有玩法世界把整张 EI 地图压到 256 单位跨度、默认 `zoom=1` 相机
/// 俯瞰全图时，2 单位的农民只有几个像素，肉眼无法辨认。
///
/// 为让真实 WC3 模型在 RTS 局部视角下清晰可辨，静态摆放与动态单位装配统一
/// 乘此系数（纯表现层，不进权威状态 / 哈希 / 快照）。旧值 2.0 对应垂直
/// FOV 50° 的试验口径；FOV 收窄到 35° 并联动眼距后，水平视野约缩到改造前
/// 0.62 倍，若模型尺度不联动缩小就会过度放大。1.2 由本机离屏 A-B
/// （内容区口径 `probe_fov35_only` 对照 `probe_fov35_linked_c_content`）选定：
/// 与视野收缩同量级，模型屏幕占比不增大、树冠仍可见。`[待核]` 表现层参数，
/// 由人拍板，不进权威状态 / 状态哈希 / 快照（ADR 0002）。
pub const MODEL_DISPLAY_SCALE: f32 = 1.2;

/// 静态岩石类摆放（`ModelClass::Rock`）的**额外**缩小系数。
///
/// 岩石 glTF 实体 geoset 在旧显示尺度下世界跨度约 `5–7` 单位（离线量测
/// `Lords_Rock` 变体），离开局相机较近时会占画面较大灰白块，压过主城 +
/// 农民簇。只对岩石类乘此系数（总放大 = [`MODEL_DISPLAY_SCALE`] × 0.5），
/// 不改 [`MODEL_DISPLAY_SCALE`] 的联动校准：树冠可见性与
/// [`ENTITY_DISPLAY_SCALE`] 的动态单位尺度一律沿用原值。纯表现层尺寸参数，
/// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。装配层按语义类别
/// 选用，见 `w3_client::model_assembly::display_scale_for_class`。
pub const ROCK_DISPLAY_SCALE: f32 = 0.5;

/// 动态单位（农民 / 士兵 / 主城 / 兵营等可操作实体）的**额外**放大系数。
///
/// 静态摆放（树 / 岩石）用 [`MODEL_DISPLAY_SCALE`]。总放大 =
/// `MODEL_DISPLAY_SCALE × ENTITY_DISPLAY_SCALE`（FOV35 联动态为 1.2）。
/// 旧值 2.0 是为 `zoom=1` 俯瞰全图时「农民只有几个像素」选的；开局已是
/// 局部视角，过大的总放大让主城贴脸糊屏。取 1.0 后主城 / 农民屏幕占比与
/// 经典对战截图一屏可见十余单位 / 数座建筑的比例同量级；随
/// [`MODEL_DISPLAY_SCALE`] 联动缩放，无需另立第二套尺度口径。纯表现层
/// `[待核]` 参数，由本机离屏量测选定，MUST NOT 进权威状态 / 状态哈希 /
/// 快照（ADR 0002）。
pub const ENTITY_DISPLAY_SCALE: f32 = 1.0;

/// 无贴图 / 采样失败时的中性顶点色（不透明灰白，不做纯色块假象）。
fn neutral_color(base: [f32; 4]) -> [f32; 4] {
    [base[0] * 0.78, base[1] * 0.78, base[2] * 0.78, base[3]]
}

/// 按 UV 采样一张 RGBA8 贴图，返回线性化前的 `[0,1]` RGBA。
/// UV 走 glTF 约定（左上原点、V 向下、可 repeat），越界安全、确定性。
fn sample_uv(image: &RgbaImage, u: f32, v: f32) -> [f32; 4] {
    if image.width == 0 || image.height == 0 || image.pixels.len() < 4 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    let fu = u.rem_euclid(1.0);
    let fv = v.rem_euclid(1.0);
    let px = ((fu * image.width as f32) as u32).min(image.width - 1);
    let py = ((fv * image.height as f32) as u32).min(image.height - 1);
    let index = (py * image.width + px) as usize * 4;
    let Some(pixel) = image.pixels.get(index..index + 4) else {
        return [1.0, 1.0, 1.0, 1.0];
    };
    [
        pixel[0] as f32 / 255.0,
        pixel[1] as f32 / 255.0,
        pixel[2] as f32 / 255.0,
        pixel[3] as f32 / 255.0,
    ]
}

/// 烘焙后的三角形：三个顶点各带局部位置、法线与颜色（顶点色或白色调制色），
/// 以及 GPU 纹理采样所需的 UV、数组纹理层与采样模式。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakedTriangle {
    pub position: [[f32; 3]; 3],
    pub normal: [[f32; 3]; 3],
    /// `tex_mode=COLOR` 时为最终顶点色；纹理模式时为调制色（通常白色）。
    pub color: [[f32; 4]; 3],
    /// 每顶点贴图 UV。
    pub uv: [[f32; 2]; 3],
    /// `texture_2d_array` 层索引；负值 = 不使用纹理。
    pub tex_layer: f32,
    /// [`TEX_MODE_COLOR`] / [`TEX_MODE_TEXTURE`] / [`TEX_MODE_ALPHA_TEST`]。
    pub tex_mode: f32,
    /// 展开实例时按队伍注入底色。
    pub team_color_underlay: bool,
}

impl BakedTriangle {
    /// 纯顶点色三角形（CPU 烘焙路径 / 测试 / 无贴图资产）。
    pub fn colored(position: [[f32; 3]; 3], normal: [[f32; 3]; 3], color: [[f32; 4]; 3]) -> Self {
        Self {
            position,
            normal,
            color,
            uv: [[0.0, 0.0]; 3],
            tex_layer: -1.0,
            tex_mode: TEX_MODE_COLOR,
            team_color_underlay: false,
        }
    }
}

/// 真实模型的表现层三角形集合（局部 WC3 模型坐标，Z-up）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BakedModel {
    pub triangles: Vec<BakedTriangle>,
}

impl BakedModel {
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }
}

/// 把一个子网格烘焙成三角形。
///
/// 静态烘焙只保留不透明和遮罩；动态烘焙可另外保留加法网格。
/// 其他混合层和地面贴片仍被过滤，不能当作不透明表面。
///
/// `tex_layer`：该子网格贴图在 `texture_2d_array` 中的层索引（装配层算好），
/// `< 0` 时走 **CPU 顶点色路径**（无贴图资产 / 层缺失时的确定性回退）。
/// `>= 0` 时走 **GPU 纹理路径**：顶点携带 UV + 层 + 采样模式，颜色仅作调制，
/// 由片元着色器逐像素采样贴图并对 `Mask` 做 alpha test —— 这是让树冠 /
/// 建筑贴图清晰、且不再退化成细杆 / 色块的关键。
fn bake_submesh(sub: &SubMesh, tex_layer: f32, dynamic: bool, out: &mut Vec<BakedTriangle>) {
    let additive = dynamic && sub.filter_mode == GeosetFilter::Additive;
    if !additive && !sub.filter_mode.is_entity() {
        return;
    }
    // GPU 纹理模式需贴图存在；否则回退 CPU 顶点色。
    let textured = tex_layer >= 0.0 && sub.texture.is_some();
    let tex_mode = if additive {
        TEX_MODE_ADDITIVE
    } else if !textured {
        TEX_MODE_COLOR
    } else if sub.team_color_underlay {
        TEX_MODE_TEAM_COLOR
    } else if sub.alpha_cutoff > 0.0 || sub.filter_mode == GeosetFilter::Mask {
        TEX_MODE_ALPHA_TEST
    } else {
        TEX_MODE_TEXTURE
    };

    for tri in sub.indices.chunks_exact(3) {
        let idx = [tri[0] as usize, tri[1] as usize, tri[2] as usize];

        let mut position = [[0.0f32; 3]; 3];
        let mut normal = [[0.0f32; 3]; 3];
        let mut uv = [[0.0f32; 2]; 3];
        let mut color = [[1.0f32; 4]; 3];
        for (k, &vi) in idx.iter().enumerate() {
            position[k] = sub.positions.get(vi).copied().unwrap_or([0.0; 3]);
            normal[k] = sub.normals.get(vi).copied().unwrap_or([0.0, 1.0, 0.0]);
            uv[k] = sub.uvs.get(vi).copied().unwrap_or([0.0, 0.0]);
        }

        if textured {
            // 调制色 = 材质 baseColor（通常白）；真实颜色来自 GPU 采样。
            for c in color.iter_mut() {
                *c = sub.base_color;
            }
        } else {
            // CPU 顶点色路径：按各自 UV 采样贴图色 × baseColor；无贴图用中性色。
            for k in 0..3 {
                let sampled = match sub.texture.as_ref() {
                    Some(image) => sample_uv(image, uv[k][0], uv[k][1]),
                    None => [1.0, 1.0, 1.0, 1.0],
                };
                let base = if additive || sub.texture.is_some() {
                    sampled
                } else {
                    neutral_color(sub.base_color)
                };
                color[k] = [
                    base[0] * sub.base_color[0],
                    base[1] * sub.base_color[1],
                    base[2] * sub.base_color[2],
                    base[3] * sub.base_color[3],
                ];
            }
            // alpha 镂空（仅 CPU 路径需要；GPU 路径交给片元 alpha test）。
            // 仅当三个顶点全部透明才整片丢弃，避免误删树冠 billboard。
            if !additive && sub.alpha_cutoff > 0.0 {
                if let Some(image) = sub.texture.as_ref() {
                    let all_transparent = idx.iter().all(|&vi| {
                        let tuv = sub.uvs.get(vi).copied().unwrap_or([0.0, 0.0]);
                        sample_uv(image, tuv[0], tuv[1])[3] < sub.alpha_cutoff
                    });
                    if all_transparent {
                        continue;
                    }
                }
            }
        }

        out.push(BakedTriangle {
            position,
            normal,
            color,
            uv,
            tex_layer: if textured { tex_layer } else { -1.0 },
            tex_mode,
            team_color_underlay: !additive && sub.team_color_underlay,
        });
    }
}

/// CPU 顶点色路径（纯函数、确定性）——供无贴图资产 / 单测 / 回退用，逐子网格
/// 传 `-1.0` 层，语义与旧实现一致。
pub fn bake_model(mesh: &ModelMesh) -> BakedModel {
    bake_model_with_layers(mesh, &vec![-1.0; mesh.submeshes.len()])
}

/// GPU 纹理路径：`layers[i]` = 第 `i` 个子网格贴图的数组纹理层（`< 0` 回退
/// 顶点色）。层索引由装配层用 [`w3_content::TextureArrayBuilder`] 计算并传入，
/// 使 `w3-render` 不依赖 URI 归一化细节（DIP）。纯函数、确定性。
pub fn bake_model_with_layers(mesh: &ModelMesh, layers: &[f32]) -> BakedModel {
    bake_layers(mesh, layers, false)
}

/// 动态模型沿用实体几何，并保留可通过同一实例与拾取路径展开的加法网格。
pub fn bake_dynamic_model_with_layers(mesh: &ModelMesh, layers: &[f32]) -> BakedModel {
    bake_layers(mesh, layers, true)
}

fn bake_layers(mesh: &ModelMesh, layers: &[f32], dynamic: bool) -> BakedModel {
    let mut triangles = Vec::new();
    for (i, sub) in mesh.submeshes.iter().enumerate() {
        let layer = layers.get(i).copied().unwrap_or(-1.0);
        bake_submesh(sub, layer, dynamic, &mut triangles);
    }
    BakedModel { triangles }
}

/// 便捷构造：按 `(uri, layer)` 映射给每个子网格分配层，返回烘焙模型。
/// `uri` 归一化由调用方保证与 `TextureArrayBuilder` 一致。
pub fn bake_model_textured(mesh: &ModelMesh, uri_layer: &BTreeMap<String, f32>) -> BakedModel {
    let layers: Vec<f32> = mesh
        .submeshes
        .iter()
        .map(|sub| {
            sub.texture_uri
                .as_deref()
                .and_then(|uri| {
                    let key = uri.replace('\\', "/").to_ascii_lowercase();
                    uri_layer.get(&key).copied()
                })
                .unwrap_or(-1.0)
        })
        .collect();
    bake_model_with_layers(mesh, &layers)
}

/// 摆放位姿：世界原点（已含地形高度）、绕 +Z 朝向、额外缩放。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelTransform {
    /// 世界坐标 `[x, y, terrain_height]`。
    pub origin: [f32; 3],
    /// 绕 +Z 轴朝向（弧度）。
    pub yaw: f32,
    /// 尺寸系数（1.0 = 按导出比例）。
    pub scale: f32,
}

impl Default for ModelTransform {
    fn default() -> Self {
        Self {
            origin: [0.0, 0.0, 0.0],
            yaw: 0.0,
            scale: 1.0,
        }
    }
}

impl ModelTransform {
    /// 由唯一朝向来源构造位姿：静态摆放与动态实体 MUST 共用此接缝。
    ///
    /// 角度直接来自经典朝向，不换符号、不加偏角。
    pub fn from_facing(origin: [f32; 3], scale: f32, facing: crate::orientation::Facing) -> Self {
        Self {
            origin,
            yaw: facing.radians(),
            scale,
        }
    }
}

/// 已归一为原生 Z-up 的模型坐标转到世界坐标，只作缩放、绕 +Z 及平移。
pub fn gltf_to_world(local: [f32; 3], transform: &ModelTransform) -> [f32; 3] {
    let s = MODEL_WORLD_SCALE * transform.scale;
    let (sin, cos) = transform.yaw.sin_cos();
    let [x, y, z] = rotate_z(local, sin, cos);
    [
        transform.origin[0] + s * x,
        transform.origin[1] + s * y,
        transform.origin[2] + s * z,
    ]
}

fn rotate_z([x, y, z]: [f32; 3], sin: f32, cos: f32) -> [f32; 3] {
    [x * cos - y * sin, x * sin + y * cos, z]
}

/// 把烘焙模型按位姿展开成 [`SceneVertex`]（`surface = -1` 单位标记）。
/// 法线同步随 yaw 旋转，保证光照方向正确；纹理三角形按 UV / 层 / 模式输出
/// `textured` 顶点，让片元着色器逐像素采样贴图（树冠 alpha test）。
pub fn expand_model(model: &BakedModel, transform: &ModelTransform) -> Vec<SceneVertex> {
    expand_model_with_team(model, transform, 0)
}

/// 展开动态模型，只有标记为队伍色底层的材质使用实例归属。
pub(crate) fn expand_model_with_team(
    model: &BakedModel,
    transform: &ModelTransform,
    owner: u8,
) -> Vec<SceneVertex> {
    let (sin, cos) = transform.yaw.sin_cos();
    let mut vertices = Vec::with_capacity(model.triangles.len() * 3);
    for tri in &model.triangles {
        for k in 0..3 {
            let n = tri.normal[k];
            let position = gltf_to_world(tri.position[k], transform);
            let normal = rotate_z(n, sin, cos);
            let color = if tri.team_color_underlay {
                team_color(owner)
            } else {
                tri.color[k]
            };
            let vertex = if tri.tex_mode == TEX_MODE_COLOR {
                SceneVertex::colored(position, normal, color, -1.0)
            } else {
                SceneVertex::textured(
                    position,
                    normal,
                    color,
                    tri.uv[k],
                    tri.tex_layer,
                    tri.tex_mode,
                    -1.0,
                )
            };
            vertices.push(vertex);
        }
    }
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_content::{GeosetFilter, SubMesh};

    fn solid_image(w: u32, h: u32, rgba: [u8; 4]) -> RgbaImage {
        RgbaImage {
            width: w,
            height: h,
            pixels: rgba.repeat((w * h) as usize),
        }
    }

    fn simple_submesh() -> SubMesh {
        SubMesh {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 1.0, 0.0]; 3],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
            indices: vec![0, 1, 2],
            base_color: [1.0, 1.0, 1.0, 1.0],
            team_color_underlay: false,
            alpha_cutoff: 0.0,
            double_sided: false,
            filter_mode: GeosetFilter::Opaque,
            texture: None,
            texture_uri: None,
        }
    }

    #[test]
    fn additive_geometry_is_retained_only_in_the_dynamic_material_path() {
        let mut glow = simple_submesh();
        glow.filter_mode = GeosetFilter::Additive;
        glow.texture = Some(solid_image(1, 1, [20, 100, 200, 64]));
        glow.alpha_cutoff = 0.9;
        let mut other = glow.clone();
        other.filter_mode = GeosetFilter::Blend;
        let mut untextured = glow.clone();
        untextured.texture = None;
        untextured.base_color = [0.3, 0.4, 0.7, 0.25];
        let mesh = ModelMesh {
            submeshes: vec![glow, other, untextured],
            node_scale: [1.0; 3],
        };
        assert!(bake_model_with_layers(&mesh, &[6.0, 5.0, -1.0]).is_empty());
        let dynamic = bake_dynamic_model_with_layers(&mesh, &[6.0, 5.0, -1.0]);
        let vertices = expand_model(&dynamic, &ModelTransform::default());
        assert_eq!(vertices.len(), 6);
        assert!(vertices.iter().all(|v| v.tex_mode == TEX_MODE_ADDITIVE));
        assert_eq!(vertices[1].position, [MODEL_WORLD_SCALE, 0.0, 0.0]);
        assert_eq!(vertices[1].uv, [1.0, 0.0]);
        assert_eq!(vertices[1].tex_layer, 6.0);
        assert_eq!(vertices[4].tex_layer, -1.0);
        assert_eq!(vertices[4].color, [0.3, 0.4, 0.7, 0.25]);
    }

    #[test]
    fn team_color_underlay_uses_instance_owner_without_tinting_other_materials() {
        let mut team_part = simple_submesh();
        team_part.team_color_underlay = true;
        team_part.texture = Some(RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![180, 90, 30, 0],
        });
        let mesh = ModelMesh {
            submeshes: vec![team_part, simple_submesh()],
            node_scale: [1.0; 3],
        };
        let baked = bake_model_with_layers(&mesh, &[0.0, -1.0]);
        let red = expand_model_with_team(&baked, &ModelTransform::default(), 0);
        let blue = expand_model_with_team(&baked, &ModelTransform::default(), 1);
        assert_eq!(red[0].tex_mode, TEX_MODE_TEAM_COLOR);
        assert_eq!(red[0].color, team_color(0));
        assert_eq!(blue[0].color, team_color(1));
        assert_eq!(red[3].color, blue[3].color);
    }

    #[test]
    fn bake_produces_one_triangle_with_neutral_color_without_texture() {
        let mesh = ModelMesh {
            submeshes: vec![simple_submesh()],
            node_scale: [1.0; 3],
        };
        let baked = bake_model(&mesh);
        assert_eq!(baked.triangle_count(), 1);
        // 无贴图走中性色而非纯白/纯色块。
        assert!(baked.triangles[0].color[0][0] < 1.0);
        assert!(baked.triangles[0].color[0][0] > 0.0);
    }

    #[test]
    fn bake_samples_real_texture_pixels() {
        let mut sub = simple_submesh();
        sub.texture = Some(solid_image(2, 2, [200, 100, 50, 255]));
        let baked = bake_model(&ModelMesh {
            submeshes: vec![sub],
            node_scale: [1.0; 3],
        });
        let c = baked.triangles[0].color[0];
        assert!((c[0] - 200.0 / 255.0).abs() < 1e-6);
        assert!((c[1] - 100.0 / 255.0).abs() < 1e-6);
        assert!((c[2] - 50.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn bake_drops_fully_transparent_masked_triangles() {
        let mut sub = simple_submesh();
        sub.alpha_cutoff = 0.75;
        sub.texture = Some(solid_image(2, 2, [0, 255, 0, 0])); // 全透明
        let baked = bake_model(&ModelMesh {
            submeshes: vec![sub],
            node_scale: [1.0; 3],
        });
        assert!(baked.is_empty(), "全透明三角形应被 alpha 剔除");
    }

    /// 构造「左列不透明 / 右列全透明」的 2×2 树冠贴图（`u<0.5` 不透明）。
    fn canopy_texture() -> RgbaImage {
        let mut pixels = Vec::new();
        for _ in 0..2 {
            pixels.extend_from_slice(&[30, 140, 40, 255]); // 树冠：不透明
            pixels.extend_from_slice(&[0, 0, 0, 0]); // 间隙：全透明
        }
        RgbaImage {
            width: 2,
            height: 2,
            pixels,
        }
    }

    #[test]
    fn bake_keeps_tree_canopy_when_centroid_is_transparent_but_a_vertex_is_opaque() {
        // 关键回归：树冠 billboard 面片**重心落透明区、但至少一个顶点落不透明
        // 树冠区**。早期「按重心单点 alpha 剔除」会据此删掉整片（只剩树干细杆），
        // 新的「三顶点全透明才删」保守剔除必须保留它。UV 构造刻意让两种逻辑
        // 结果相反，才能真正捕获回归（critic B1）。
        let mut sub = simple_submesh();
        sub.filter_mode = GeosetFilter::Mask;
        sub.alpha_cutoff = 0.75;
        let texture = canopy_texture();
        sub.texture = Some(texture.clone());
        // 两顶点在右列(u=0.9 透明)、一顶点在左列(u=0.1 不透明)：
        // 重心 cu=(0.9+0.9+0.1)/3=0.633 → 落透明列；但存在不透明顶点。
        sub.uvs = vec![[0.9, 0.25], [0.9, 0.75], [0.1, 0.5]];

        // 元断言：证明构造在旧「重心剔除」逻辑下会被删、在新逻辑下应保留。
        let cu = (sub.uvs[0][0] + sub.uvs[1][0] + sub.uvs[2][0]) / 3.0;
        let cv = (sub.uvs[0][1] + sub.uvs[1][1] + sub.uvs[2][1]) / 3.0;
        assert!(
            sample_uv(&texture, cu, cv)[3] < sub.alpha_cutoff,
            "重心必须落透明区（否则旧逻辑也保留，测试失去判别力）"
        );
        assert!(
            sub.uvs
                .iter()
                .any(|uv| sample_uv(&texture, uv[0], uv[1])[3] >= sub.alpha_cutoff),
            "至少一个顶点必须落不透明树冠区"
        );

        let baked = bake_model(&ModelMesh {
            submeshes: vec![sub],
            node_scale: [1.0; 3],
        });
        assert_eq!(baked.triangle_count(), 1, "含树冠的面片不得被误删");
    }

    #[test]
    fn bake_still_drops_triangle_with_all_vertices_transparent() {
        // 反向保护：保守剔除不能退化成「永不删」。三顶点 UV 全落透明列 → 删。
        let mut sub = simple_submesh();
        sub.filter_mode = GeosetFilter::Mask;
        sub.alpha_cutoff = 0.75;
        sub.texture = Some(canopy_texture());
        sub.uvs = vec![[0.9, 0.25], [0.9, 0.75], [0.9, 0.5]]; // 全透明列
        let baked = bake_model(&ModelMesh {
            submeshes: vec![sub],
            node_scale: [1.0; 3],
        });
        assert!(baked.is_empty(), "全透明三角形仍应被剔除");
    }

    #[test]
    fn gltf_to_world_keeps_vertex_axes_and_scales() {
        let t = ModelTransform::default();
        // 单一恒等链：glTF 顶点不转换，局部 [128, 256, -128] → 世界 [2, 4, -2]（×2/128）。
        let w = gltf_to_world([128.0, 256.0, -128.0], &t);
        assert!((w[0] - 2.0).abs() < 1e-5);
        assert!((w[1] - 4.0).abs() < 1e-5);
        assert!((w[2] - -2.0).abs() < 1e-5);
        // 元断言防退化：符号不得翻转；退回旧轴还原会让 z 变正并在此失败。
        let opposite = gltf_to_world([128.0, 256.0, 128.0], &t);
        assert!(w[2] < 0.0 && opposite[2] > 0.0, "顶点轴 MUST NOT 被翻转");
        // yaw 只绕竖直轴旋转水平分量，高度分量不变。
        let rotated = ModelTransform {
            yaw: std::f32::consts::FRAC_PI_2,
            ..ModelTransform::default()
        };
        let r = gltf_to_world([128.0, 256.0, 0.0], &rotated);
        assert!((r[0] + 4.0).abs() < 1e-5);
        assert!((r[1] - 2.0).abs() < 1e-5);
        assert!(r[2].abs() < 1e-5);
    }

    #[test]
    fn expand_is_deterministic_and_marks_surface() {
        let mesh = ModelMesh {
            submeshes: vec![simple_submesh()],
            node_scale: [1.0; 3],
        };
        let baked = bake_model(&mesh);
        let t = ModelTransform {
            origin: [10.0, 2.0, -5.0],
            yaw: 0.3,
            scale: 1.2,
        };
        let a = expand_model(&baked, &t);
        let b = expand_model(&baked, &t);
        assert_eq!(a, b, "模型展开必须可复现");
        assert_eq!(a.len(), 3);
        assert!(a.iter().all(|v| v.surface < 0.0));
        assert!(a.iter().all(|v| v.position.iter().all(|c| c.is_finite())));
        // 顶点被平移到 origin 附近。
        assert!(a[0].position[0] > 9.0);
    }

    #[test]
    fn sample_uv_is_repeatable_and_oob_safe() {
        let image = solid_image(2, 2, [10, 20, 30, 255]);
        for (u, v) in [(-3.0, 7.0), (0.5, 0.5), (1e6, -1e6)] {
            let c = sample_uv(&image, u, v);
            assert!(c.iter().all(|x| x.is_finite() && (0.0..=1.0).contains(x)));
        }
    }

    #[test]
    fn effect_geosets_are_filtered_out() {
        // 一个实体 geoset + 所有特效 geoset 类型，后者应全部被烘焙层跳过。
        let entity = simple_submesh();
        let effects: Vec<SubMesh> = [
            GeosetFilter::Blend,
            GeosetFilter::Additive,
            GeosetFilter::AddAlpha,
            GeosetFilter::Modulate,
            GeosetFilter::Modulate2x,
        ]
        .iter()
        .map(|&filter_mode| {
            let mut sub = simple_submesh();
            sub.filter_mode = filter_mode;
            // 特效层贴白色不透明纹理（正是白色纸片 / 黑块的成因）。
            sub.texture = Some(solid_image(2, 2, [255, 255, 255, 255]));
            sub
        })
        .collect();
        let mut submeshes = vec![entity];
        submeshes.extend(effects);
        let baked = bake_model(&ModelMesh {
            submeshes,
            node_scale: [1.0; 3],
        });
        assert_eq!(
            baked.triangle_count(),
            1,
            "只应保留 1 个实体 geoset 的三角形，特效层全部剔除"
        );
    }

    #[test]
    fn mask_entity_geoset_is_kept() {
        // MASK（树叶 / 旗帜）是实体几何，不能被误当特效剔除。
        let mut sub = simple_submesh();
        sub.filter_mode = GeosetFilter::Mask;
        sub.alpha_cutoff = 0.75;
        sub.texture = Some(solid_image(2, 2, [20, 120, 30, 255])); // 全不透明
        let baked = bake_model(&ModelMesh {
            submeshes: vec![sub],
            node_scale: [1.0; 3],
        });
        assert_eq!(baked.triangle_count(), 1, "MASK 实体应保留");
    }
}
