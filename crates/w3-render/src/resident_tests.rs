//! 常驻实例 / 节点层的 CPU 回归与反向验证（组 3.1 / 3.2）。
//!
//! 三条 Scenario 判据：① 常驻槽位跨帧复用与稳定顺序；② dirty 门控的
//! 相机与节点重算；③ 节点层局部旋转与世界矩阵语义。判据直接复算相机
//! 射线、局部旋转夹角、容量 / 分配计数与重算次数，并带元断言防恒真。
//! 两类缺陷态（每帧重建顶点流 / 相机变化后不更新节点朝向）真经
//! `update → startFrame → render` 生产展开路径注入，不旁路模拟。

use super::*;
use crate::gpu::{Camera, ScreenProjection};
use crate::model::ModelLibrary;
use crate::scene::{
    BillboardDefectMode, BillboardNodeGroup, FrameInput, Scene, SceneVertex, apply_rotation,
    billboard_camera_ray, billboard_local_rotation, billboard_world_rotation,
};
use crate::terrain::{TerrainMesh, TerrainVertex};
use w3_core::{EntityView, Event, WorldView};

/// 顶点组标记（用于从生产顶点流中挑出节点组顶点）。
const GROUP_SURFACE: f32 = -7.0;
/// 相机两档：开局档与 yaw / zoom 变化档。
const CAMERA_A: (f32, f32) = (2.505, 0.0);
const CAMERA_B: (f32, f32) = (2.505, 0.7);

fn mesh() -> TerrainMesh {
    TerrainMesh {
        vertices: vec![TerrainVertex::default(); 4],
        indices: vec![0, 2, 1, 1, 2, 3],
        columns: 2,
        rows: 2,
        cell_size: 100.0,
        origin: [0.0; 2],
        cliff_layers: 1,
        water_level: 0.0,
    }
}

fn camera(aspect: f32, yaw: f32, zoom: f32) -> Camera {
    Camera::new(aspect).with_yaw(yaw).with_zoom(zoom)
}

fn entity(id: u64, owner: u8, x: i64) -> EntityView {
    EntityView {
        id,
        x,
        y: 0,
        facing: 0,
        speed: 3 * w3_core::SCALE,
        hp: 100,
        owner,
        alive: true,
        has_target: false,
    }
}

/// 4 族实体 + 静态树 / 装饰物顶点组 + 迷雾遮罩等价的只读视图夹具。
fn fixture(defect: ResidentDefectMode, billboard: BillboardDefectMode) -> Scene {
    let pivot = [100.0, 0.0, 100.0];
    let group = vec![
        SceneVertex::colored(pivot, [0.0, 0.0, 1.0], [0.2; 4], GROUP_SURFACE),
        SceneVertex::colored(
            [pivot[0], pivot[1] + 10.0, pivot[2]],
            [0.0, 0.0, 1.0],
            [0.2; 4],
            GROUP_SURFACE,
        ),
        SceneVertex::colored(
            [pivot[0] + 2.0, pivot[1] + 10.0, pivot[2]],
            [0.0, 0.0, 1.0],
            [0.2; 4],
            GROUP_SURFACE,
        ),
    ];
    let mut vertices = vec![SceneVertex::colored(
        [90.0, 0.0, 90.0],
        [0.0, 1.0, 0.0],
        [0.0; 4],
        -9.0,
    )];
    let groups = vec![BillboardNodeGroup {
        pivot,
        parent_yaw: 0.35,
        start: vertices.len(),
        len: group.len(),
    }];
    vertices.extend(group);
    let mut scene = Scene::default();
    scene.set_static_model_vertices(vertices);
    scene.set_billboard_node_groups(groups);
    let view = WorldView {
        tick: 1,
        rng: 0,
        entities: vec![
            entity(1, 0, 65536),
            entity(2, 1, -131072),
            entity(3, 2, 262144),
            entity(4, 3, -262144),
        ],
    };
    let events: Vec<Event> = Vec::new();
    scene.consume(
        FrameInput {
            view: &view,
            events: &events,
        },
        &ModelLibrary::default(),
    );
    scene
        .with_billboard_defect(billboard)
        .with_resident_defect(defect)
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn rotation_distance(
    a: crate::scene::BillboardRotation,
    b: crate::scene::BillboardRotation,
) -> f32 {
    let va = apply_rotation(a, [0.0, 1.0, 0.0]);
    let vb = apply_rotation(b, [0.0, 1.0, 0.0]);
    1.0 - dot3(va, vb).clamp(-1.0, 1.0)
}

/// 判据①：连续重绘下容量 / 分配计数恒定、稳定顺序、与既有展开逐位一致。
fn resident_slot_criterion(scene: &mut Scene, terrain: &TerrainMesh, frames: usize) -> bool {
    let mut cam = camera(CAMERA_A.0, CAMERA_A.1, 1.0);
    let mut capacities = Vec::new();
    let mut allocations = Vec::new();
    for _ in 0..frames {
        scene.update(&mut cam, terrain);
        scene.start_frame(terrain, Some(&cam));
        let stream = scene.render_vertices();
        if stream != scene.build_vertices_with_occlusion(terrain, Some(&cam)) {
            return false;
        }
        capacities.push(scene.resident().vertex_capacity());
        allocations.push(scene.resident().allocations());
        let slots = &scene.resident().batched_instances();
        // instanceDepthComparator：远→近、同深度按编号升序，稳定顺序。
        for pair in slots.windows(2) {
            let a = &scene.resident().slots()[pair[0]];
            let b = &scene.resident().slots()[pair[1]];
            if instance_depth_compare(a, b) == std::cmp::Ordering::Greater {
                return false;
            }
        }
    }
    // 元断言：判据要求真实常驻槽位，空场景必红。
    if scene.resident().instance_count() == 0 || scene.resident().batches().is_empty() {
        return false;
    }
    capacities.iter().all(|&c| c == capacities[0]) && allocations.windows(2).all(|w| w[0] == w[1])
}

/// 判据②：dirty 帧重算一次、静止帧复用缓存、相机变化后射线与节点朝向更新。
fn dirty_gate_criterion(scene: &mut Scene, terrain: &TerrainMesh) -> bool {
    let mut cam = camera(CAMERA_A.0, CAMERA_A.1, 1.0);
    let initial = cam.recalculations();
    scene.update(&mut cam, terrain);
    scene.start_frame(terrain, Some(&cam));
    if cam.recalculations() != initial + 1 || cam.dirty() {
        return false;
    }
    let ray_a = cam.billboarded_vectors()[6];
    let rotation_a = scene
        .resident()
        .nodes()
        .node(1)
        .map(|node| node.local_rotation);
    let root_a = scene
        .resident()
        .nodes()
        .node(0)
        .map(|node| node.recalculations);
    // 静止帧：dirty 门控 MUST 复用缓存、重算次数不增长。
    for _ in 0..3 {
        scene.update(&mut cam, terrain);
        scene.start_frame(terrain, Some(&cam));
    }
    if cam.recalculations() != initial + 1 {
        return false;
    }
    let root_b = scene
        .resident()
        .nodes()
        .node(0)
        .map(|node| node.recalculations);
    // 根节点非 billboard：静止帧不重算；billboard 节点每帧重算。
    if root_a != root_b || scene.resident().nodes().recalculations() < 5 {
        return false;
    }
    // 相机 setter 置 dirty → 下一帧再重算一次。
    cam = cam.with_yaw(CAMERA_B.1).with_zoom(1.5);
    scene.update(&mut cam, terrain);
    scene.start_frame(terrain, Some(&cam));
    if cam.recalculations() != initial + 2 {
        return false;
    }
    let ray_b = cam.billboarded_vectors()[6];
    let rotation_b = scene
        .resident()
        .nodes()
        .node(1)
        .map(|node| node.local_rotation);
    let (Some(rotation_a), Some(rotation_b)) = (rotation_a, rotation_b) else {
        return false;
    };
    // 直接复算相机射线与局部旋转夹角；二者 MUST 随相机变化。
    dot3(ray_a, ray_b) < 0.999 && rotation_distance(rotation_a, rotation_b) > 1.0e-3
}

/// 判据③：局部旋转落在节点、世界矩阵按父级复合、pivot / scale / 法线同步。
fn node_local_rotation_criterion(scene: &mut Scene, terrain: &TerrainMesh) -> bool {
    let mut cam = camera(CAMERA_B.0, CAMERA_B.1, 1.5);
    scene.update(&mut cam, terrain);
    scene.start_frame(terrain, Some(&cam));
    let Some(ray) = billboard_camera_ray(&cam, terrain) else {
        return false;
    };
    if dot3(ray, cam.billboarded_vectors()[6]) < 0.999 {
        return false;
    }
    let Some(world) = billboard_world_rotation(ray) else {
        return false;
    };
    let resident = scene.resident();
    let Some(node) = resident.nodes().node(1) else {
        return false;
    };
    let expected = billboard_local_rotation(world, node.parent_yaw);
    if rotation_distance(node.local_rotation, expected) > 1.0e-3 {
        return false;
    }
    let Some(root) = resident.nodes().node(0) else {
        return false;
    };
    if crate::node::mat_mul4(root.world_matrix, node.local_matrix) != node.world_matrix {
        return false;
    }
    // pivot 保持不动、scale 不拉伸、法线同步。
    if crate::node::transform_point(node.world_matrix, node.pivot)
        .iter()
        .zip(node.pivot)
        .any(|(a, b)| (a - b).abs() > 1.0e-3)
    {
        return false;
    }
    if node.world_scale.iter().any(|s| (s - 1.0).abs() > 1.0e-3) {
        return false;
    }
    let expected_normal = apply_rotation(expected, [0.0, 0.0, 1.0]);
    let tagged: Vec<_> = resident
        .render_vertices()
        .iter()
        .filter(|v| (v.surface - GROUP_SURFACE).abs() < 1.0e-3)
        .collect();
    if tagged.len() != 3 || dot3(tagged[1].normal, expected_normal) < 0.999 {
        return false;
    }
    // ScreenProjection / Camera::matrix 仍同源，框选与拾取无第二套口径。
    let projection = ScreenProjection::new(&cam, terrain, 1280.0, 720.0);
    projection.screen_to_world([640.0, 360.0]).is_some() && cam.matrices()[2] == cam.matrix(terrain)
}

/// Scenario①：常驻槽位跨帧复用与稳定顺序（正式态通过）。
#[test]
fn resident_slots_reuse_across_frames_with_stable_order() {
    let terrain = mesh();
    let mut scene = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(
        resident_slot_criterion(&mut scene, &terrain, 5),
        "reason=formal_state_must_reuse_slots capacity={} allocations={}",
        scene.resident().vertex_capacity(),
        scene.resident().allocations()
    );
    // 元断言：clear() 只置 count=0、add() 复用槽位，容量不随帧数增长。
    assert_eq!(scene.resident().frames(), 5);
    assert_eq!(
        scene.resident().capacity_high_water(),
        scene.resident().vertex_capacity()
    );
    let mut empty = Scene::default();
    assert!(
        !resident_slot_criterion(&mut empty, &terrain, 3),
        "reason=criterion_must_fail_without_resident_slots"
    );
}

/// Scenario②：dirty 门控的相机与节点重算（正式态通过）。
#[test]
fn dirty_gate_recomputes_camera_and_nodes_only_on_dirty_frames() {
    let terrain = mesh();
    let mut scene = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(
        dirty_gate_criterion(&mut scene, &terrain),
        "reason=formal_state_must_gate_recalculation"
    );
    // 元断言：两档相机射线与复算局部旋转确实不同，判据非恒真。
    let a = camera(CAMERA_A.0, CAMERA_A.1, 1.0);
    let b = camera(CAMERA_B.0, CAMERA_B.1, 1.5);
    let ray_a = crate::scene::billboard_camera_ray(&a, &terrain).unwrap();
    let ray_b = crate::scene::billboard_camera_ray(&b, &terrain).unwrap();
    assert!(dot3(ray_a, ray_b) < 0.999);
    let rotation_a = billboard_local_rotation(billboard_world_rotation(ray_a).unwrap(), 0.35);
    let rotation_b = billboard_local_rotation(billboard_world_rotation(ray_b).unwrap(), 0.35);
    assert!(rotation_distance(rotation_a, rotation_b) > 1.0e-3);
}

/// Scenario③：节点层局部旋转与世界矩阵语义（正式态通过）。
#[test]
fn node_layer_local_rotation_and_world_matrix_semantics() {
    let terrain = mesh();
    let mut scene = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(
        node_local_rotation_criterion(&mut scene, &terrain),
        "reason=formal_state_must_keep_local_rotation_and_world_matrix"
    );
    // 元断言：装配期固定射线缺陷态使法线 / 局部旋转判据必失败。
    let mut tilted = fixture(ResidentDefectMode::None, BillboardDefectMode::AssemblyTilt);
    assert!(
        !node_local_rotation_criterion(&mut tilted, &terrain),
        "reason=criterion_must_reject_frozen_assembly_rotation"
    );
}

/// 反向验证（形态① / ②）：两类缺陷态真经生产展开路径注入并必红。
#[test]
fn resident_defect_states_fail_through_production_expansion() {
    let terrain = mesh();
    // 缺陷态①：退回每帧重建顶点流 → 容量 / 分配计数判据必失败。
    let mut rebuilt = fixture(
        ResidentDefectMode::RebuildVertexStream,
        BillboardDefectMode::None,
    );
    assert!(
        !resident_slot_criterion(&mut rebuilt, &terrain, 5),
        "reason=rebuild_vertex_stream_defect_must_fail allocations={}",
        rebuilt.resident().allocations()
    );
    // 元断言：缺陷态确实每帧增长分配计数，判据失败不是恒真巧合。
    assert!(rebuilt.resident().allocations() >= 5);
    // 缺陷态②：相机变化后不更新节点朝向 / 矩阵 → dirty 门控判据必失败。
    let mut frozen = fixture(
        ResidentDefectMode::FreezeNodesOnCameraChange,
        BillboardDefectMode::None,
    );
    assert!(
        !dirty_gate_criterion(&mut frozen, &terrain),
        "reason=frozen_nodes_defect_must_fail"
    );
    // 第二个反例：相机变化后不更新的顶点流缺陷态同样令节点判据必红。
    let mut frozen_stream = fixture(
        ResidentDefectMode::None,
        BillboardDefectMode::FrozenOnCameraChange,
    );
    assert!(
        !node_local_rotation_criterion(&mut frozen_stream, &terrain),
        "reason=frozen_billboard_stream_must_fail"
    );
    // 修复态（正式态）全绿。
    let mut formal = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(resident_slot_criterion(&mut formal, &terrain, 5));
    let mut formal = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(dirty_gate_criterion(&mut formal, &terrain));
    let mut formal = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    assert!(node_local_rotation_criterion(&mut formal, &terrain));
}

/// `camera.planes` + `testSphere` 剔除不退化、常驻槽位可见性有判别力。
#[test]
fn camera_planes_and_test_sphere_culling_is_stable() {
    let terrain = mesh();
    let mut cam = camera(CAMERA_A.0, CAMERA_A.1, 1.0);
    cam.update(&terrain);
    assert_eq!(cam.planes().len(), 6);
    assert!(
        cam.planes()
            .iter()
            .all(|plane| plane[..3].iter().any(|v| v.abs() > 0.0))
    );
    let eye = cam.location();
    assert!(
        cam.test_sphere(eye, 1.0),
        "reason=eye_must_be_inside_frustum"
    );
    // 元断言：远在相机背后 / 视锥外的点必被剔除，判据非恒真。
    let far = [eye[0] + 100_000.0, eye[1] + 100_000.0, eye[2] + 100_000.0];
    assert!(
        !cam.test_sphere(far, 1.0),
        "reason=outside_point_must_be_culled"
    );
    let mut scene = fixture(ResidentDefectMode::None, BillboardDefectMode::None);
    scene.update(&mut cam, &terrain);
    let visible = visible_slots(scene.resident().slots());
    assert!(
        !visible.is_empty() && visible.len() <= scene.resident().instance_count(),
        "reason=resident_slots_must_register_frustum_culling"
    );
}
