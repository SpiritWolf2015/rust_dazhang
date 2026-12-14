//! 常驻节点层：pivot / local* / world* / inverseWorld* / 父子与 dirty 门控。
//!
//! 借鉴 Warsmash `viewer5/GenericNode.java` / `SkeletalNode.java` /
//! `MdxComplexInstance.java` 的**设计语义**（`wasReallyDirty` 强制逐帧重算、
//! `worldMatrix = parent.worldMatrix · localMatrix`、保留 pivot / scale），
//! 以 Rust 组合 / 所有权落地，不复制 AGPLv3 代码、不引入 Java / LibGDX。
//!
//! 节点局部旋转由相机逆旋转射线与父级逆旋转复合求出，**落在节点局部
//! 旋转**，不落到整棵树变换或投影矩阵；法线与位置同步变换。全部字段是
//! 表现层只读派生的 `f32` / `u64` 数据，MUST NOT 进入 `RtsMatch`、
//! FNV-1a 状态哈希、`SNAPSHOT_VERSION` 快照或 `first_difference()`。

use crate::gpu::Camera;
use crate::scene::{
    BillboardNodeGroup, BillboardRotation, apply_rotation, billboard_local_rotation,
    billboard_world_rotation,
};

/// 4×4 列主序矩阵：`matrix[i]` 是第 `i` 列。
pub type NodeMatrix = [[f32; 4]; 4];

/// 单位 4×4 矩阵。
pub const IDENTITY_MATRIX: NodeMatrix = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// 3×3 单位旋转（列向量语义）。
const IDENTITY_ROTATION: BillboardRotation = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// 矩阵乘（列主序）：结果第 `i` 列是 `a` 作用于 `b` 的第 `i` 列。
pub fn mat_mul4(a: NodeMatrix, b: NodeMatrix) -> NodeMatrix {
    std::array::from_fn(|column| {
        std::array::from_fn(|row| (0..4).map(|k| a[k][row] * b[column][k]).sum::<f32>())
    })
}

/// 矩阵作用于点（`w=1`），取前三个分量。
pub fn transform_point(matrix: NodeMatrix, point: [f32; 3]) -> [f32; 3] {
    [
        matrix[0][0] * point[0] + matrix[1][0] * point[1] + matrix[2][0] * point[2] + matrix[3][0],
        matrix[0][1] * point[0] + matrix[1][1] * point[1] + matrix[2][1] * point[2] + matrix[3][1],
        matrix[0][2] * point[0] + matrix[1][2] * point[1] + matrix[2][2] * point[2] + matrix[3][2],
    ]
}

/// 旋转矩阵乘（列向量语义）。
fn mat_mul3(a: BillboardRotation, b: BillboardRotation) -> BillboardRotation {
    [
        apply_rotation(a, b[0]),
        apply_rotation(a, b[1]),
        apply_rotation(a, b[2]),
    ]
}

/// 旋转矩阵转置（正交矩阵的逆）。
fn transpose3(r: BillboardRotation) -> BillboardRotation {
    std::array::from_fn(|i| [r[0][i], r[1][i], r[2][i]])
}

/// `fromRotationTranslationScaleOrigin`：保留 pivot / scale 的局部矩阵。
///
/// `M = T(location) · R · S · T(-pivot)`，前三列是 `R·S` 的缩放旋转列，
/// 第四列是平移减去旋转缩放后的 pivot。语义对应上游 `SkeletalNode` 的
/// pivot 处理，纯表现层 `f32` 派生。
pub fn from_rotation_translation_scale_origin(
    rotation: BillboardRotation,
    location: [f32; 3],
    scale: [f32; 3],
    pivot: [f32; 3],
) -> NodeMatrix {
    let mut matrix = IDENTITY_MATRIX;
    for column in 0..3 {
        for row in 0..3 {
            matrix[column][row] = rotation[column][row] * scale[column];
        }
    }
    let rotated_pivot = apply_rotation(
        std::array::from_fn(|column| {
            std::array::from_fn(|row| rotation[column][row] * scale[column])
        }),
        pivot,
    );
    matrix[3][0] = location[0] - rotated_pivot[0];
    matrix[3][1] = location[1] - rotated_pivot[1];
    matrix[3][2] = location[2] - rotated_pivot[2];
    matrix
}

/// 从世界矩阵提取三列长度作为 worldScale。
fn matrix_scale(matrix: NodeMatrix) -> [f32; 3] {
    std::array::from_fn(|column| {
        (matrix[column][0])
            .hypot(matrix[column][1])
            .hypot(matrix[column][2])
    })
}

/// 常驻节点：局部 / 世界位姿、父子关系与 dirty 门控。
#[derive(Clone, Debug)]
pub struct SceneNode {
    /// 节点旋转中心（世界单位）。
    pub pivot: [f32; 3],
    pub local_location: [f32; 3],
    pub local_rotation: BillboardRotation,
    pub local_scale: [f32; 3],
    pub world_location: [f32; 3],
    pub world_rotation: BillboardRotation,
    pub world_scale: [f32; 3],
    pub inverse_world_rotation: BillboardRotation,
    pub inverse_world_scale: [f32; 3],
    pub local_matrix: NodeMatrix,
    pub world_matrix: NodeMatrix,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub dirty: bool,
    /// 本帧是否确实重算（供父级 `wasDirty` 传播与判据读取）。
    pub was_dirty: bool,
    /// billboard 节点恒为 `true`，强制每帧 `recalculateTransformation`。
    pub any_billboarding: bool,
    pub override_world_rotation: bool,
    pub forced: bool,
    /// 本节点累计重算次数（表现层诊断计数）。
    pub recalculations: u64,
    /// 装配期烘焙进顶点的父级 yaw（弧度）。
    pub parent_yaw: f32,
    /// 顶点组在静态顶点流中的范围（槽位复用语义）。
    pub vertex_start: usize,
    pub vertex_len: usize,
}

impl Default for SceneNode {
    fn default() -> Self {
        Self {
            pivot: [0.0; 3],
            local_location: [0.0; 3],
            local_rotation: IDENTITY_ROTATION,
            local_scale: [1.0; 3],
            world_location: [0.0; 3],
            world_rotation: IDENTITY_ROTATION,
            world_scale: [1.0; 3],
            inverse_world_rotation: IDENTITY_ROTATION,
            inverse_world_scale: [1.0; 3],
            local_matrix: IDENTITY_MATRIX,
            world_matrix: IDENTITY_MATRIX,
            parent: None,
            children: Vec::new(),
            dirty: true,
            was_dirty: false,
            any_billboarding: false,
            override_world_rotation: false,
            forced: false,
            recalculations: 0,
            parent_yaw: 0.0,
            vertex_start: 0,
            vertex_len: 0,
        }
    }
}

impl SceneNode {
    /// `wasReallyDirty = forced || wasDirty || parent.wasDirty ||
    /// anyBillboarding || overrideWorldRotation`。
    pub fn was_really_dirty(&self, parent_was_dirty: bool) -> bool {
        self.forced
            || self.was_dirty
            || parent_was_dirty
            || self.any_billboarding
            || self.override_world_rotation
    }
}

/// 常驻节点层：槽位复用 + 稳定顺序 + dirty 门控重算。
#[derive(Clone, Debug, Default)]
pub struct NodeLayer {
    nodes: Vec<SceneNode>,
    count: usize,
    recalculations: u64,
    /// 最近一次登记的节点组签名（用于跨帧复用常驻槽位）。
    signature: Vec<BillboardNodeGroup>,
    /// 缺陷态注入用：相机变化后冻结首帧射线（生产实现恒为 `None`）。
    frozen_ray: Option<[f32; 3]>,
}

impl NodeLayer {
    /// 由装配期节点组构造常驻节点层；索引 0 是 identity 根节点，其余
    /// billboard 节点以根为父，保证 `worldMatrix = parent · localMatrix`
    /// 有真实父级复合链。
    pub fn from_groups(groups: &[BillboardNodeGroup]) -> Self {
        let mut layer = Self::default();
        layer.clear();
        for group in groups {
            layer.add(group);
        }
        layer
    }

    /// `clear()` 只置 `count`，槽位由 `add()` 按 count 复用。
    pub fn clear(&mut self) {
        self.count = 0;
        self.frozen_ray = None;
        // 根节点（identity、非 billboard）永不移除。
        if self.nodes.is_empty() {
            let mut root = SceneNode::default();
            root.dirty = true;
            root.was_dirty = true;
            self.nodes.push(root);
        } else {
            self.nodes[0].dirty = true;
            self.nodes[0].was_dirty = true;
            self.nodes[0].children.clear();
        }
        self.count = 1;
    }

    /// 与装配期节点组同步：签名不变时保留常驻槽位，仅变化时按 `clear()`
    /// + `add()` 复用重建（静止帧 MUST NOT 令非 billboard 根节点重算）。
    pub fn sync(&mut self, groups: &[BillboardNodeGroup]) {
        if self.count == groups.len() + 1 && self.signature.as_slice() == groups {
            return;
        }
        self.clear();
        for group in groups {
            self.add(group);
        }
        self.signature = groups.to_vec();
    }

    /// 按 `count` 复用槽位登记一个 billboard 节点组。
    pub fn add(&mut self, group: &BillboardNodeGroup) {
        let index = self.count;
        let parent = Some(0);
        if index < self.nodes.len() {
            let node = &mut self.nodes[index];
            node.pivot = group.pivot;
            node.parent_yaw = group.parent_yaw;
            node.vertex_start = group.start;
            node.vertex_len = group.len;
            node.local_location = group.pivot;
            node.any_billboarding = true;
            node.parent = parent;
            node.dirty = true;
            node.was_dirty = true;
        } else {
            let mut node = SceneNode::default();
            node.pivot = group.pivot;
            node.parent_yaw = group.parent_yaw;
            node.vertex_start = group.start;
            node.vertex_len = group.len;
            node.local_location = group.pivot;
            node.any_billboarding = true;
            node.parent = parent;
            node.was_dirty = true;
            self.nodes.push(node);
        }
        if !self.nodes[0].children.contains(&index) {
            self.nodes[0].children.push(index);
        }
        self.count += 1;
    }

    /// 有效节点数（含根节点）。
    pub fn count(&self) -> usize {
        self.count
    }

    /// 常驻槽位容量（含未使用的复用槽）。
    pub fn capacity(&self) -> usize {
        self.nodes.len()
    }

    /// 累计 `recalculateTransformation` 次数（表现层诊断）。
    pub fn recalculations(&self) -> u64 {
        self.recalculations
    }

    /// 只读节点访问。
    pub fn node(&self, index: usize) -> Option<&SceneNode> {
        self.nodes.get(index).filter(|_| index < self.count)
    }

    /// 按稳定顺序重算节点变换：`camera.update()` 之后调用。
    ///
    /// `freeze_nodes` 是缺陷态注入（相机变化后不更新节点朝向 / 矩阵），
    /// 仍走同一 `recalculateTransformation` 路径，只是把相机射线冻结在
    /// 首帧；生产实现 MUST 恒传 `false`。父级在前、子级在后，父级
    /// `wasDirty` 参与子节点 `wasReallyDirty`。
    pub fn recalculate(&mut self, camera: &Camera, freeze_nodes: bool) {
        let ray = camera.billboarded_vectors()[6];
        let effective_ray = if freeze_nodes {
            *self.frozen_ray.get_or_insert(ray)
        } else {
            self.frozen_ray = None;
            ray
        };
        let Some(world) = billboard_world_rotation(effective_ray) else {
            log::warn!(
                target: "w3_render",
                "node layer skipped: reason=degenerate_camera_ray scope=presentation_only"
            );
            return;
        };
        // 倒序收缩：只保留 count 内节点，多余槽位留给下次 add() 复用。
        if self.nodes[0].children.len() > self.count.saturating_sub(1) {
            self.nodes[0]
                .children
                .truncate(self.count.saturating_sub(1));
        }
        // 本帧实际重算标记（按稳定顺序记录，供子节点 parent.wasDirty 读取）。
        let mut really_dirty_flags = vec![false; self.count];
        for index in 0..self.count {
            let parent_was_dirty = self.nodes[index]
                .parent
                .and_then(|parent| really_dirty_flags.get(parent).copied())
                .unwrap_or(false);
            let really_dirty = self.nodes[index].was_really_dirty(parent_was_dirty);
            really_dirty_flags[index] = really_dirty;
            // 脏标记处理后清除；billboard 节点由 anyBillboarding 强制逐帧重算。
            self.nodes[index].was_dirty = false;
            if !really_dirty {
                continue;
            }
            self.recalculate_transformation(index, world);
            self.nodes[index].dirty = false;
            self.nodes[index].recalculations += 1;
            self.recalculations += 1;
        }
    }

    /// 单节点 `recalculateTransformation`：局部旋转 → 局部矩阵 → 世界矩阵。
    fn recalculate_transformation(&mut self, index: usize, world: BillboardRotation) {
        let node = &self.nodes[index];
        // 局部旋转由相机逆旋转射线与父级逆旋转复合求出，落在节点局部旋转。
        let parent_inverse = node
            .parent
            .and_then(|parent| self.nodes.get(parent))
            .map_or(IDENTITY_ROTATION, |parent| parent.inverse_world_rotation);
        let local_from_parent = mat_mul3(world, parent_inverse);
        let local_rotation = if node.any_billboarding {
            billboard_local_rotation(local_from_parent, node.parent_yaw)
        } else {
            node.local_rotation
        };
        let local_matrix = from_rotation_translation_scale_origin(
            local_rotation,
            node.local_location,
            node.local_scale,
            node.pivot,
        );
        let world_matrix = node
            .parent
            .and_then(|parent| self.nodes.get(parent))
            .map_or(local_matrix, |parent| {
                mat_mul4(parent.world_matrix, local_matrix)
            });
        let world_rotation = mat_mul3(
            node.parent
                .and_then(|parent| self.nodes.get(parent))
                .map_or(IDENTITY_ROTATION, |parent| parent.world_rotation),
            local_rotation,
        );
        let world_scale = matrix_scale(world_matrix);
        let inverse_world_rotation = transpose3(world_rotation);
        let inverse_world_scale = std::array::from_fn(|axis| {
            if world_scale[axis].abs() > 1.0e-9 {
                1.0 / world_scale[axis]
            } else {
                1.0
            }
        });
        let world_location = [world_matrix[3][0], world_matrix[3][1], world_matrix[3][2]];
        let node = &mut self.nodes[index];
        node.local_rotation = local_rotation;
        node.local_matrix = local_matrix;
        node.world_matrix = world_matrix;
        node.world_rotation = world_rotation;
        node.world_scale = world_scale;
        node.inverse_world_rotation = inverse_world_rotation;
        node.inverse_world_scale = inverse_world_scale;
        node.world_location = world_location;
    }

    /// 法线同步：用节点世界旋转变换法线，与 `expand_billboard_node_groups`
    /// 的局部旋转语义一致（根节点为 identity）。
    pub fn rotate_normal(&self, index: usize, normal: [f32; 3]) -> [f32; 3] {
        self.node(index)
            .map_or(normal, |node| apply_rotation(node.world_rotation, normal))
    }

    /// 围绕 pivot 把局部偏移点变换到世界（位置同步，保留 scale）。
    pub fn transform_group_point(&self, index: usize, point: [f32; 3]) -> [f32; 3] {
        self.node(index)
            .map_or(point, |node| transform_point(node.world_matrix, point))
    }
}
