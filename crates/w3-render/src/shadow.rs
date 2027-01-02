//! 贴地接触阴影（纯表现层只读派生）。
//!
//! 依据静态摆放标记与动态实体真实模型的水平足迹，在地形之上、模型之下
//! 追加柔和椭圆 / 多边形阴影；与 openwar3 实机的地面阴影密度、柔和度对齐。
//! 全部顶点仅写入表现层顶点流，MUST NOT 反写 `RtsMatch`、进入 FNV-1a
//! 状态哈希、`SNAPSHOT_VERSION` 快照或 `first_difference()`（ADR 0002）。

use std::collections::BTreeMap;

use crate::model_geometry::{BakedTriangle, ENTITY_DISPLAY_SCALE, MODEL_DISPLAY_SCALE};
use crate::resident::SceneRead;
use crate::scene::{SceneVertex, StaticShape, TEX_MODE_COLOR};
use crate::terrain::TerrainMesh;

/// 阴影颜色（近黑略带暖绿，融入草地 / 泥土不产生纯黑硬边）。
const SHADOW_RGB: [f32; 3] = [0.025, 0.032, 0.020];
/// 阴影离开地形的高度，规避与地形三角形深度冲突。
const SHADOW_LIFT: f32 = 0.09;
/// 与 `scene.wgsl` 中 `light_dir = (0.4, 0.3, 1.0)` 一致的投影偏移。
const SHADOW_OFFSET_X: f32 = -0.28;
const SHADOW_OFFSET_Y: f32 = -0.20;
/// 径向扇形的边数（8 边形足以形成柔和接触椭圆）。
const SHADOW_SEGMENTS: usize = 8;
/// 动态单位阴影中心 alpha 上限：柔和贴地不压暗地面，内环再按 0.72 衰减。
const DYNAMIC_SHADOW_CORE_ALPHA: f32 = 0.34;
/// 阴影顶点 UV 标记（COLOR 模式不采样 UV，供表现层回归识别接触阴影）。
pub const SHADOW_UV_SENTINEL: f32 = -1.0;

/// 追加本帧所有贴地接触阴影。
///
/// 静态阴影按标记的稳定序输出，动态阴影按 `drawable` 的 `EntityId` 稳定序
/// 输出；无静态标记且无真实模型足迹时不产生任何顶点（既有隔离测试口径不变）。
pub(crate) fn append_contact_shadows(
    out: &mut Vec<SceneVertex>,
    read: &SceneRead<'_>,
    terrain: &TerrainMesh,
) {
    for marker in read.static_markers {
        let (radius, core_alpha, soft_core) = match marker.shape {
            StaticShape::Tree => (marker.size * 0.38, 0.30, false),
            StaticShape::GoldMine => (marker.size * 0.75, 0.40, true),
            StaticShape::Building => (marker.size * 1.45, 0.44, true),
            StaticShape::Rock => (marker.size * 0.32, 0.28, false),
            StaticShape::StartLocation | StaticShape::Generic => (marker.size * 0.35, 0.24, false),
        };
        append_shadow(
            out, marker.x, marker.y, radius, core_alpha, soft_core, terrain,
        );
    }
    // 同一模型键只算一次水平足迹，避免逐实体遍历全部三角形。
    let mut radii: BTreeMap<&str, f32> = BTreeMap::new();
    for instance in read.drawable.iter().filter(|instance| instance.alive) {
        let Some(key) = instance.model_key.as_deref() else {
            continue;
        };
        let Some(model) = read.entity_models.get(key) else {
            continue;
        };
        let radius = *radii
            .entry(key)
            .or_insert_with(|| model_footprint_radius(&model.triangles));
        let soft_core = radius > 3.0;
        append_shadow(
            out,
            instance.x,
            instance.y,
            radius,
            DYNAMIC_SHADOW_CORE_ALPHA,
            soft_core,
            terrain,
        );
    }
}

/// 由真实模型三角形求水平足迹半径（表现层 `f32` 派生，不含权威状态）。
fn model_footprint_radius(triangles: &[BakedTriangle]) -> f32 {
    let mut max_sq = 0.0_f32;
    for triangle in triangles {
        for vertex in &triangle.position {
            let sq = vertex[0] * vertex[0] + vertex[1] * vertex[1];
            if sq > max_sq {
                max_sq = sq;
            }
        }
    }
    let scale = MODEL_DISPLAY_SCALE * ENTITY_DISPLAY_SCALE;
    (max_sq.sqrt() * scale).clamp(0.45, 18.0)
}

/// 追加一枚贴地阴影：中心不透明、外缘 alpha 归零，地形高度逐点采样贴合起伏。
fn append_shadow(
    out: &mut Vec<SceneVertex>,
    x: f32,
    y: f32,
    radius: f32,
    core_alpha: f32,
    soft_core: bool,
    terrain: &TerrainMesh,
) {
    if !radius.is_finite() || radius <= 0.0 {
        return;
    }
    let cx = x + SHADOW_OFFSET_X * radius;
    let cy = y + SHADOW_OFFSET_Y * radius;
    let rx = radius * 1.12;
    let ry = radius * 0.86;
    let normal = [0.0, 0.0, 1.0];
    let mut center = SceneVertex::colored(
        [cx, cy, terrain.height_at_world(cx, cy) + SHADOW_LIFT],
        normal,
        [SHADOW_RGB[0], SHADOW_RGB[1], SHADOW_RGB[2], core_alpha],
        0.0,
    );
    center.uv = [SHADOW_UV_SENTINEL; 2];
    let ring = |factor: f32, alpha: f32| -> Vec<SceneVertex> {
        (0..SHADOW_SEGMENTS)
            .map(|index| {
                let angle = std::f32::consts::TAU * index as f32 / SHADOW_SEGMENTS as f32;
                let px = cx + angle.cos() * rx * factor;
                let py = cy + angle.sin() * ry * factor;
                let mut vertex = SceneVertex::colored(
                    [px, py, terrain.height_at_world(px, py) + SHADOW_LIFT],
                    normal,
                    [SHADOW_RGB[0], SHADOW_RGB[1], SHADOW_RGB[2], alpha],
                    0.0,
                );
                vertex.uv = [SHADOW_UV_SENTINEL; 2];
                vertex
            })
            .collect()
    };
    if soft_core {
        let inner = ring(0.52, core_alpha * 0.72);
        let outer = ring(1.0, 0.0);
        for index in 0..SHADOW_SEGMENTS {
            let next = (index + 1) % SHADOW_SEGMENTS;
            push_triangle(out, center, inner[index], inner[next]);
            push_triangle(out, inner[index], outer[index], outer[next]);
            push_triangle(out, inner[index], outer[next], inner[next]);
        }
    } else {
        let outer = ring(1.0, 0.0);
        for index in 0..SHADOW_SEGMENTS {
            let next = (index + 1) % SHADOW_SEGMENTS;
            push_triangle(out, center, outer[index], outer[next]);
        }
    }
}

/// 追加一枚不透明色阴影三角形；`tex_mode = COLOR` 走顶点 alpha 混合。
fn push_triangle(out: &mut Vec<SceneVertex>, a: SceneVertex, b: SceneVertex, c: SceneVertex) {
    debug_assert_eq!(a.tex_mode, TEX_MODE_COLOR);
    out.extend_from_slice(&[a, b, c]);
}

#[cfg(test)]
#[path = "shadow_tests.rs"]
mod tests;
