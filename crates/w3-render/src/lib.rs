//! w3-render：只读 3D 呈现层（P3）。
//!
//! 本 crate 是表现层，唯一允许持有的实体状态是 [`scene::Scene`] 里的
//! `EntityId → 实例` 映射；它只消费 `w3_core::WorldView` 的所有权拷贝与
//! 事实事件切片，绝不持有 `RtsMatch`，也绝不反写任何权威模拟状态
//! （见 ADR 0002 与 `3d-rendering` spec）。
//!
//! 分层：`w3-core` 不依赖本 crate；本 crate 依赖 `w3-core` / `w3-content`
//! 读取冻结输入。所有 `f32` / `f64` 只出现在表现层顶点、矩阵与插值中，
//! 不进入快照与状态哈希；模型加载失败、动画丢帧、位置插值都只影响呈现。
//!
//! 复用的上游规格见 `godot_warcraft3/docs/design/asset-convert/`：
//! MDX 骨骼、Sequence、GeosetAnim、FilterMode、PE2 挂点。导出资产留在
//! 玩家本机，绝不入库（见 ADR 0001）。

pub mod error;
pub mod gpu;
pub mod model;
pub mod model_geometry;
pub mod node;
pub mod orientation;
pub mod resident;
pub mod scene;
pub mod terrain;

pub use error::RenderError;
pub use gpu::{
    CAMERA_CLOSEST_PITCH_DEGREES, CAMERA_EYE_SPAN_RATIO, CAMERA_FAR_PLANE_EXTENT_RATIO,
    CAMERA_HORIZONTAL, CAMERA_NEAR_PLANE, CAMERA_OPENING_PITCH_DEGREES, CAMERA_OPENING_PRESET,
    CAMERA_PRESET_COUNT, CAMERA_VERTICAL_FOV_DEGREES, CLEAR_COLOR_SRGB, Camera, FrameProducer,
    GpuContext, RendererApp, SceneViewport, ScreenProjection, camera_opening_fov_degrees,
    camera_opening_pitch_degrees, camera_opening_visible_width, camera_pitch_degrees_from_factors,
    camera_preset_distance_scale, camera_preset_fov_radians, camera_preset_height_factor,
    camera_preset_pitch_degrees, camera_visible_width, render_headless_rgba,
    render_headless_rgba_with_textures,
};
pub use model::{
    Attachment, Bone, FilterMode, GeosetAnim, Material, Model, ModelDocument, ModelLibrary,
    ModelResolution, REASON_ASSET_MISSING, REASON_MODEL_KEY_MISSING, ResolvedMaterial, SeatModels,
    Sequence, TEAM_COLORS, TeamPalette, Track, team_color,
};
pub use model_geometry::{
    BakedModel, BakedTriangle, ENTITY_DISPLAY_SCALE, MODEL_DISPLAY_SCALE, MODEL_WORLD_SCALE,
    ModelTransform, bake_model, bake_model_textured, bake_model_with_layers, expand_model,
    gltf_to_world,
};
pub use node::{NodeLayer, NodeMatrix, SceneNode, mat_mul4, transform_point};
pub use orientation::{
    Facing, FacingDefectMode, YAW_SIGN_CANDIDATES, YawSignCandidate, presentation_yaw,
};
pub use resident::{
    InstanceSlot, RenderBatch, ResidentDefectMode, ResidentScene, instance_depth_compare,
    visible_slots,
};
pub use scene::{
    BillboardDefectMode, BillboardNodeGroup, BillboardRotation, DisplayHints, FrameInput, Instance,
    LORDAERON_SUMMER_TILES, RenderFogVisibility, Scene, SceneVertex, StaticMarker, StaticShape,
    TEX_MODE_ALPHA_TEST, TEX_MODE_COLOR, TEX_MODE_TEXTURE, TILE_REPEAT_WORLD, TerrainTextureLayers,
    UNIT_MARKER_SIZE, apply_rotation, billboard_assembly_ray, billboard_camera_ray,
    billboard_local_rotation, billboard_world_rotation, display_hints, facing_to_radians,
    world_to_f32,
};
pub use terrain::{TerrainMesh, TerrainVertex};
