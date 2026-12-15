//! 朝向单源 / Z-up→Y-up 符号候选与「改坏验红」的零资产 CPU 回归。
//!
//! 全部缺陷态都经**生产展开路径**注入：`presentation_yaw` →
//! `ModelTransform` → `expand_model` → `gltf_to_world`，不旁路模拟、不在
//! 测试里另写一套旋转公式。元断言证明判据可真可假、非恒真。
//! 两支 yaw 符号候选仍 `[待核]`、须本项目两套来源实测裁决，本测试只枚举
//! 各自的局部 +X 世界指向，不选定任一支、不冻结进常量 / 规格。

use super::*;
use crate::model_geometry::{BakedModel, BakedTriangle, ModelTransform, expand_model};
use w3_core::ANGLE_SCALE;

/// 角度比较容差（`f32` 展开）。
const EPS: f32 = 1.0e-5;
/// 270° 算例：导出 `angle` 与只读视图离散角必须给出同一规整朝向。
const STATIC_ANGLE_RADIANS: f64 = 3.0 * std::f64::consts::PI / 2.0;
const DISCRETE_270: i64 = (ANGLE_SCALE as i64) * 3 / 4;

fn close(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < EPS)
        && a.iter().all(|v| v.is_finite())
        && b.iter().all(|v| v.is_finite())
}

/// 由正式态 / 缺陷态的 yaw 经真实 `expand_model` 展开，取局部 +X 的世界指向。
fn local_x_world(facing: Facing, mode: FacingDefectMode) -> [f32; 3] {
    expand_model_with_yaw(mode, facing)
}

/// 候选 yaw 符号同样经真实展开路径，供本项目两套来源实测 A-B 对照。
fn candidate_local_x_world(facing: Facing, candidate: YawSignCandidate) -> [f32; 3] {
    let transform = ModelTransform {
        origin: [0.0; 3],
        yaw: candidate.yaw(facing),
        scale: 1.0,
    };
    expanded_x_direction(&transform)
}

fn expand_model_with_yaw(mode: FacingDefectMode, facing: Facing) -> [f32; 3] {
    let transform = ModelTransform {
        origin: [0.0; 3],
        yaw: presentation_yaw(facing, mode),
        scale: 1.0,
    };
    let from_facing = ModelTransform::from_facing([0.0; 3], 1.0, facing);
    if mode == FacingDefectMode::None {
        assert_eq!(
            transform.yaw, from_facing.yaw,
            "reason=production_seam_must_match_from_facing"
        );
    }
    expanded_x_direction(&transform)
}

/// 生产展开：单个纯色三角形，第 0 顶点是局部原点、第 1 顶点是局部 +X。
fn expanded_x_direction(transform: &ModelTransform) -> [f32; 3] {
    let triangle = BakedTriangle::colored(
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        [[0.0, 1.0, 0.0]; 3],
        [[1.0, 1.0, 1.0, 1.0]; 3],
    );
    let model = BakedModel {
        triangles: vec![triangle],
    };
    let vertices = expand_model(&model, transform);
    assert_eq!(vertices.len(), 3, "reason=real_expansion_path_must_expand");
    let origin = vertices[0].position;
    let plus_x = vertices[1].position;
    let raw = [
        plus_x[0] - origin[0],
        plus_x[1] - origin[1],
        plus_x[2] - origin[2],
    ];
    let length = raw[0].hypot(raw[1]).hypot(raw[2]);
    assert!(length > EPS, "reason=expanded_x_must_not_degenerate");
    [raw[0] / length, raw[1] / length, raw[2] / length]
}

/// 同源判据：两支朝向的局部 +X 世界指向一致，且等于正式态的规整指向；
/// det 只能是 ±1，反射是坐标约定、不是可调补偿量。
fn single_source_criterion(static_mode: FacingDefectMode, dynamic_mode: FacingDefectMode) -> bool {
    let static_facing = Facing::from_export_radians(STATIC_ANGLE_RADIANS);
    let dynamic_facing = Facing::from_discrete(DISCRETE_270);
    let static_dir = local_x_world(static_facing, static_mode);
    let dynamic_dir = local_x_world(dynamic_facing, dynamic_mode);
    let canonical = local_x_world(static_facing, FacingDefectMode::None);
    close(static_dir, dynamic_dir)
        && close(static_dir, canonical)
        && YAW_SIGN_CANDIDATES
            .iter()
            .all(|candidate| candidate.determinant().abs() == 1)
}

/// 静态摆放与动态实体出自同一朝向来源、同一手性约定。
#[test]
fn static_and_dynamic_facing_share_one_source() {
    let static_facing = Facing::from_export_radians(STATIC_ANGLE_RADIANS);
    let dynamic_facing = Facing::from_discrete(DISCRETE_270);
    assert!(
        static_facing.radians().abs() > 0.1,
        "reason=nonzero_facing_keeps_sign_criterion_discriminating"
    );
    assert!(
        (static_facing.radians() - dynamic_facing.radians()).abs() < EPS,
        "reason=both_sources_must_normalize_to_same_facing"
    );
    // 动态链既有入口也委托同一接缝。
    assert!(
        (crate::scene::facing_to_radians(DISCRETE_270)
            - presentation_yaw(dynamic_facing, FacingDefectMode::None))
        .abs()
            < EPS,
        "reason=dynamic_entry_must_use_single_seam"
    );
    // 两支的局部 +X 世界指向一致；正式态不另取符号。
    assert!(single_source_criterion(
        FacingDefectMode::None,
        FacingDefectMode::None
    ));
    let canonical = local_x_world(static_facing, FacingDefectMode::None);
    assert!(close(
        canonical,
        local_x_world(dynamic_facing, FacingDefectMode::None)
    ));
}

/// yaw 符号两支候选 `[待核]`：只枚举可核验锚与 270° 算例，不选定任一支。
#[test]
fn yaw_sign_candidates_remain_undecided_and_enumerable() {
    assert_eq!(YAW_SIGN_CANDIDATES.len(), 2);
    let signs: Vec<f32> = YAW_SIGN_CANDIDATES
        .iter()
        .map(|candidate| candidate.yaw_sign())
        .collect();
    let determinants: Vec<i32> = YAW_SIGN_CANDIDATES
        .iter()
        .map(|candidate| candidate.determinant())
        .collect();
    assert_eq!(signs, vec![1.0, -1.0]);
    assert_eq!(determinants, vec![1, -1]);
    let facing = Facing::from_export_radians(STATIC_ANGLE_RADIANS);
    let preserving = candidate_local_x_world(facing, YawSignCandidate::OrientationPreserving);
    let reflected = candidate_local_x_world(facing, YawSignCandidate::Reflected);
    // 元断言：两支指向确有差别，否则「选定任一支」的判据会退化成恒真。
    assert!(
        !close(preserving, reflected),
        "reason=candidates_must_have_distinguishable_directions"
    );
    // 正式态沿用既有恒等展开、不调用候选符号；裁决前不冻结任一支。
    assert_eq!(
        presentation_yaw(facing, FacingDefectMode::None),
        facing.radians(),
        "reason=formal_state_must_not_select_a_candidate"
    );
}

/// 改坏验红：两链取相反 yaw 符号 / 把反射当可调补偿量注入，同源判据必失败。
#[test]
fn defect_states_fail_single_source_criterion() {
    assert!(
        single_source_criterion(FacingDefectMode::None, FacingDefectMode::None),
        "reason=formal_state_must_pass"
    );
    // 缺陷态①：动态链取与静态链相反的符号（真经生产展开路径注入）。
    assert!(
        !single_source_criterion(FacingDefectMode::None, FacingDefectMode::OppositeYawSign),
        "reason=opposite_yaw_sign_must_fail"
    );
    // 缺陷态②：把 det=-1 的反射当作连续补偿量塞进 yaw（两支都注入）。
    assert!(
        !single_source_criterion(
            FacingDefectMode::ReflectionAsCompensation,
            FacingDefectMode::ReflectionAsCompensation
        ),
        "reason=reflection_must_not_be_a_tunable_compensation"
    );
    // 元断言防恒真：正式态与两类缺陷态的局部 +X 指向确实不同。
    let facing = Facing::from_export_radians(STATIC_ANGLE_RADIANS);
    let formal = local_x_world(facing, FacingDefectMode::None);
    for mode in [
        FacingDefectMode::OppositeYawSign,
        FacingDefectMode::ReflectionAsCompensation,
    ] {
        assert!(
            !close(formal, local_x_world(facing, mode)),
            "reason=defect_state_must_be_discriminating mode={mode:?}"
        );
    }
}
