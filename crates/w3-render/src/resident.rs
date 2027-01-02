//! 常驻实例 / 批次 / 游标与节点层组织（方案 1 = D1）。
//!
//! 借鉴 Warsmash `viewer5/Scene.java` / `RenderBatch.java` /
//! `ModelViewer.java` 的**设计语义**（`instances` / `batchedInstances` /
//! `currentXxx` 游标 / `batches` / `instanceDepthComparator` /
//! `clear()` 只置 `count=0`、`add()` 按 count 复用槽位、
//! `update → startFrame → render` 相位），以 Rust 组合 / 所有权落地，
//! 不复制 AGPLv3 代码、不引入 Java / LibGDX / 新依赖。
//!
//! 更新顺序固定为 `camera.update()` → 游标归零 → 内层更新 → 倒序收缩 →
//! 深度排序；剔除用 `camera.planes` + `testSphere`，与渲染 / 拾取同源。
//! 全部状态是表现层只读派生，MUST NOT 反写 `RtsMatch`、进 FNV-1a
//! 状态哈希、`SNAPSHOT_VERSION` 快照或 `first_difference()`；无墙钟、
//! 无 `HashMap` 迭代顺序、无表现层独立随机源。

use std::collections::BTreeMap;

use w3_content::RgbaImage;

use crate::gpu::Camera;
use crate::model_geometry::BakedModel;
use crate::node::NodeLayer;
use crate::scene::{
    BillboardDefectMode, BillboardNodeGroup, Instance, SceneVertex, StaticMarker,
    TerrainTextureLayers, UNIT_MARKER_SIZE, append_static_marker,
    append_static_models_with_occlusion, append_terrain_atlas_quad, billboard_frame_rotation,
    build_terrain_vertex, expand_billboard_node_groups, instance_vertices,
};
use crate::terrain::TerrainMesh;

/// 常驻组织退化模式（仅供反向验证注入，生产实现恒为 [`Self::None`]）。
///
/// 两类缺陷态都真经 `update → startFrame → render` 生产展开路径，
/// 不旁路模拟：`RebuildVertexStream` 每帧重建整份顶点流，
/// `FreezeNodesOnCameraChange` 令相机变化后不更新节点朝向 / 矩阵。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResidentDefectMode {
    /// 正式态：常驻槽位跨帧复用、节点朝向随相机更新。
    #[default]
    None,
    /// 缺陷态①：退回每帧重建整份顶点流（容量 / 分配计数必退化）。
    RebuildVertexStream,
    /// 缺陷态②：相机变化后冻结节点朝向 / 矩阵。
    FreezeNodesOnCameraChange,
}

/// 常驻实例槽位（按稳定 `EntityId` 顺序复用）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InstanceSlot {
    /// 稳定编号（实体 `EntityId` 或静态组序号派生的稳定键）。
    pub id: u64,
    /// 深度排序键：到相机 `location` 的距离（表现层 `f32`）。
    pub depth: f32,
    /// 剔除用包围球心（世界单位）。
    pub center: [f32; 3],
    /// 剔除用包围球半径。
    pub radius: f32,
    /// 关联节点层节点下标（`None` 表示非 billboard 动态实例）。
    pub node: Option<usize>,
    /// 是否通过 `camera.planes` + `testSphere` 剔除。
    pub visible: bool,
}

/// `instanceDepthComparator`：远→近的稳定排序键（深度相同按编号升序）。
pub fn instance_depth_compare(a: &InstanceSlot, b: &InstanceSlot) -> std::cmp::Ordering {
    b.depth
        .partial_cmp(&a.depth)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.id.cmp(&b.id))
}

/// 常驻批次：`clear()` 只置 `count=0`，`add()` 按 count 复用槽位。
#[derive(Clone, Debug, Default)]
pub struct RenderBatch {
    /// 批次键（0 = 静态节点组，1 = 动态实例；纯表现层分类）。
    pub key: u32,
    /// 常驻槽位下标数组。
    instances: Vec<usize>,
    count: usize,
}

impl RenderBatch {
    /// 只置 `count=0`，复用既有槽位与容量。
    pub fn clear(&mut self) {
        self.count = 0;
    }

    /// 按 `count` 复用槽位；槽位不足时才扩容。
    pub fn add(&mut self, slot: usize) {
        if self.count < self.instances.len() {
            self.instances[self.count] = slot;
        } else {
            self.instances.push(slot);
        }
        self.count += 1;
    }

    /// 本批次有效槽位数。
    pub fn count(&self) -> usize {
        self.count
    }

    /// 常驻槽位容量。
    pub fn capacity(&self) -> usize {
        self.instances.len()
    }

    /// 有效槽位切片（稳定顺序）。
    pub fn slots(&self) -> &[usize] {
        &self.instances[..self.count]
    }
}

/// 一帧展开所需的只读字段视图（字段级借用，避免整体 `&self` / `&mut self` 冲突）。
pub struct SceneRead<'a> {
    pub terrain_tiles: Option<&'a [RgbaImage]>,
    pub terrain_texture_layers: Option<&'a TerrainTextureLayers>,
    pub static_markers: &'a [StaticMarker],
    pub static_model_vertices: &'a [SceneVertex],
    pub blight_vertices: &'a [SceneVertex],
    pub billboard_node_groups: &'a [BillboardNodeGroup],
    pub billboard_defect: BillboardDefectMode,
    pub entity_models: &'a BTreeMap<String, BakedModel>,
    pub instances_len: usize,
    pub drawable: Vec<&'a Instance>,
}

/// 把一帧场景写入调用方提供的顶点槽位（常驻展开路径的唯一实现）。
///
/// `build_vertices_with_occlusion` 与常驻 `startFrame` 都调用本函数，
/// 故逐顶点顺序 / 遮挡剔除 / billboard 展开仍是同一套口径；`out` 是否
/// 复用容量由调用方决定，本函数只做确定性展开。
pub(crate) fn write_scene_vertices(
    out: &mut Vec<SceneVertex>,
    expanded_static: &mut Vec<SceneVertex>,
    read: &SceneRead<'_>,
    terrain: &TerrainMesh,
    camera: Option<&Camera>,
) {
    let dynamic_model_estimate: usize = read
        .drawable
        .iter()
        .filter(|i| i.alive)
        .filter_map(|i| i.model_key.as_deref())
        .filter_map(|key| read.entity_models.get(key))
        .map(|m| m.triangles.len() * 3)
        .sum();
    out.reserve(
        terrain.indices.len()
            + read.static_model_vertices.len()
            + read.blight_vertices.len()
            + dynamic_model_estimate
            + (read.instances_len + read.static_markers.len()) * 12,
    );
    for quad in terrain.indices.chunks(6) {
        if let (Some(tiles), Some(layers)) = (read.terrain_tiles, read.terrain_texture_layers) {
            if append_terrain_atlas_quad(out, terrain, quad, tiles, layers) {
                continue;
            }
        }
        for &index in quad {
            out.push(build_terrain_vertex(
                &terrain.vertices[index as usize],
                read.terrain_tiles,
                read.terrain_texture_layers,
            ));
        }
    }
    // 腐地贴图层覆盖在地形之上、静态模型之下；按稳定格序由客户端只读派生。
    out.extend_from_slice(read.blight_vertices);
    // 贴地接触阴影紧随地形 / 腐地、先于静态模型与动态单位；纯表现层派生。
    crate::shadow::append_contact_shadows(out, read, terrain);
    // 逐帧节点 billboard：由当前相机逆旋转射线重算局部旋转并围绕 pivot
    // 展开，写入常驻 `expanded_static` 槽位（不每帧新建整份顶点流）。
    let static_models: &[SceneVertex] = if let Some(camera) = camera
        && !read.billboard_node_groups.is_empty()
    {
        if let Some(world) = billboard_frame_rotation(read.billboard_defect, camera, terrain) {
            expanded_static.clear();
            expanded_static.extend_from_slice(read.static_model_vertices);
            expand_billboard_node_groups(expanded_static, read.billboard_node_groups, world);
            expanded_static.as_slice()
        } else {
            log::warn!(
                target: "w3_render",
                "billboard frame skipped: reason=degenerate_camera_ray scope=presentation_only"
            );
            read.static_model_vertices
        }
    } else {
        read.static_model_vertices
    };
    // 静态摆放先于动态单位，保证 readback 顺序稳定；遮挡剔除仍用同一
    // `Option<&Camera>`，不出现第二套投影口径。
    if read.static_model_vertices.is_empty() {
        for marker in read.static_markers {
            append_static_marker(out, marker, terrain);
        }
    } else if let Some((eye, target)) = camera.map(|c| c.eye_and_target(terrain)) {
        append_static_models_with_occlusion(out, static_models, eye, target);
    } else {
        out.extend_from_slice(static_models);
    }
    for &instance in &read.drawable {
        if !instance.alive {
            continue;
        }
        out.extend(instance_vertices(instance, terrain, read.entity_models));
    }
}

/// 常驻实例 / 批次 / 游标 / 节点层：CPU 侧组织，不改 60B 顶点布局与着色器。
#[derive(Clone, Debug, Default)]
pub struct ResidentScene {
    instances: Vec<InstanceSlot>,
    instance_count: usize,
    current_instance: usize,
    batched_instances: Vec<usize>,
    current_batch: usize,
    batches: Vec<RenderBatch>,
    vertices: Vec<SceneVertex>,
    expanded_static: Vec<SceneVertex>,
    vertex_count: usize,
    allocations: u64,
    capacity_high_water: usize,
    nodes: NodeLayer,
    defect: ResidentDefectMode,
    frames: u64,
}

impl ResidentScene {
    /// 注入退化模式（仅供反向验证，生产态 MUST 保持默认）。
    pub fn with_defect(mut self, defect: ResidentDefectMode) -> Self {
        self.defect = defect;
        self
    }

    /// 当前退化模式（只读诊断）。
    pub fn defect(&self) -> ResidentDefectMode {
        self.defect
    }

    /// 有效实例槽位数。
    pub fn instance_count(&self) -> usize {
        self.instance_count
    }

    /// 常驻实例槽位容量（跨帧复用）。
    pub fn capacity(&self) -> usize {
        self.instances.len()
    }

    /// 顶点槽位容量（跨帧复用）。
    pub fn vertex_capacity(&self) -> usize {
        self.vertices.capacity()
    }

    /// 容量增长 / 重建次数（正式态静止帧 MUST NOT 增长）。
    pub fn allocations(&self) -> u64 {
        self.allocations
    }

    /// 历史最大顶点容量（稳定顺序与容量不退化判据）。
    pub fn capacity_high_water(&self) -> usize {
        self.capacity_high_water
    }

    /// 已完成的 `startFrame` 次数。
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// 当前有效顶点数。
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// 常驻批次（只读）。
    pub fn batches(&self) -> &[RenderBatch] {
        &self.batches[..self.current_batch]
    }

    /// 深度排序后的槽位下标（只读，稳定顺序）。
    pub fn batched_instances(&self) -> &[usize] {
        &self.batched_instances
    }

    /// 常驻槽位（只读，容量可能大于 `instance_count`）。
    pub fn slots(&self) -> &[InstanceSlot] {
        &self.instances
    }

    /// 常驻节点层（只读）。
    pub fn nodes(&self) -> &NodeLayer {
        &self.nodes
    }

    /// 按 `camera.update()` → 游标归零 → 内层更新 → 倒序收缩 → 深度排序
    /// 更新常驻组织；`camera.planes` + `testSphere` 剔除不退化。
    pub fn update(
        &mut self,
        camera: &mut Camera,
        terrain: &TerrainMesh,
        drawable: &[&Instance],
        groups: &[BillboardNodeGroup],
        static_vertices: &[SceneVertex],
    ) {
        // ① camera.update()：仅 dirty 时重算 9 步。
        camera.update(terrain);
        // ② 游标归零 / `clear()` 只置 count=0。
        self.current_instance = 0;
        self.current_batch = 0;
        self.instance_count = 0;
        for batch in &mut self.batches {
            batch.clear();
        }
        self.batched_instances.clear();
        self.nodes.sync(groups);
        self.nodes.recalculate(
            camera,
            self.defect == ResidentDefectMode::FreezeNodesOnCameraChange,
        );
        // ③ 内层更新：按只读视图稳定顺序回填常驻槽位。
        let eye = camera.location();
        for instance in drawable {
            let center = [
                instance.x,
                instance.y,
                terrain.height_at_world(instance.x, instance.y),
            ];
            let radius = UNIT_MARKER_SIZE;
            let depth = (center[0] - eye[0])
                .hypot(center[1] - eye[1])
                .hypot(center[2] - eye[2]);
            let visible = camera.test_sphere(center, radius) && instance.alive;
            let slot = InstanceSlot {
                id: instance.id,
                depth,
                center,
                radius,
                node: None,
                visible,
            };
            let index = self.push_slot(slot);
            self.push_batch(1, index);
        }
        // 静态节点组：pivot 作包围球心，顶点组的局部偏移上界作半径。
        for (order, group) in groups.iter().enumerate() {
            let start = group.start.min(static_vertices.len());
            let end = (group.start + group.len).min(static_vertices.len());
            let radius = static_vertices[start..end]
                .iter()
                .map(|vertex| {
                    (vertex.position[0] - group.pivot[0])
                        .hypot(vertex.position[1] - group.pivot[1])
                        .hypot(vertex.position[2] - group.pivot[2])
                })
                .fold(UNIT_MARKER_SIZE, f32::max);
            let depth = (group.pivot[0] - eye[0])
                .hypot(group.pivot[1] - eye[1])
                .hypot(group.pivot[2] - eye[2]);
            let slot = InstanceSlot {
                id: u64::MAX - order as u64,
                depth,
                center: group.pivot,
                radius,
                node: Some(order + 1),
                visible: camera.test_sphere(group.pivot, radius),
            };
            let index = self.push_slot(slot);
            self.push_batch(0, index);
        }
        // ④ 倒序收缩：只保留有效槽位 / 批次，多余槽位留给下帧 add() 复用。
        self.instance_count = self.current_instance;
        while self.current_batch > 0 && self.batches[self.current_batch - 1].count() == 0 {
            self.current_batch -= 1;
        }
        // ⑤ 深度排序：稳定排序（远→近，同深度按编号升序），无随机源。
        for batch in &self.batches[..self.current_batch] {
            for &index in batch.slots() {
                if index < self.instance_count {
                    self.batched_instances.push(index);
                }
            }
        }
        let slots = &self.instances;
        self.batched_instances
            .sort_by(|a, b| instance_depth_compare(&slots[*a], &slots[*b]));
    }

    /// 按 `current_instance` 游标复用实例槽位。
    fn push_slot(&mut self, slot: InstanceSlot) -> usize {
        let index = self.current_instance;
        if index < self.instances.len() {
            self.instances[index] = slot;
        } else {
            self.instances.push(slot);
        }
        self.current_instance += 1;
        index
    }

    /// 按 `current_batch` 游标复用常驻批次。
    fn push_batch(&mut self, key: u32, slot: usize) {
        let index = self.batches[..self.current_batch]
            .iter()
            .position(|batch| batch.key == key)
            .unwrap_or_else(|| {
                let index = self.current_batch;
                if index < self.batches.len() {
                    self.batches[index].key = key;
                } else {
                    let mut batch = RenderBatch::default();
                    batch.key = key;
                    self.batches.push(batch);
                }
                self.current_batch += 1;
                index
            });
        self.batches[index].add(slot);
    }

    /// `startFrame` 相位：把排序后的场景展开进常驻顶点槽位。
    ///
    /// 正式态 `vertices.clear()` 只置 count=0、复用容量；缺陷态
    /// `RebuildVertexStream` 每帧新建 Vec，令容量 / 分配计数退化。
    pub fn start_frame(
        &mut self,
        camera: Option<&Camera>,
        terrain: &TerrainMesh,
        read: &SceneRead<'_>,
    ) {
        let before = self.vertices.capacity();
        if self.defect == ResidentDefectMode::RebuildVertexStream {
            self.vertices = Vec::new();
            self.allocations += 1;
        } else {
            self.vertices.clear();
        }
        let expanded = self.defect != ResidentDefectMode::RebuildVertexStream;
        write_scene_vertices(
            &mut self.vertices,
            &mut self.expanded_static,
            read,
            terrain,
            camera,
        );
        if expanded && self.vertices.capacity() > before {
            self.allocations += 1;
        }
        self.vertex_count = self.vertices.len();
        self.capacity_high_water = self.capacity_high_water.max(self.vertices.capacity());
        self.frames += 1;
    }

    /// `render` 相位：交出常驻顶点槽位的只读切片，不新建顶点流。
    pub fn render_vertices(&self) -> &[SceneVertex] {
        &self.vertices[..self.vertex_count]
    }
}

/// 通过 `camera.planes` + `testSphere` 且未被剔除的槽位下标（稳定顺序）。
///
/// 供 CPU 判据核对「剔除不退化、随相机位姿变化」，不改动渲染顶点流。
pub fn visible_slots(slots: &[InstanceSlot]) -> Vec<usize> {
    slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| slot.visible)
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
#[path = "resident_tests.rs"]
mod tests;
