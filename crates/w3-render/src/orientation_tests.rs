//! 原生 Z-up 静动态实例朝向及改坏验红。

use super::*;
use crate::{BakedModel, BakedTriangle, ModelTransform, expand_model};

#[test]
fn static_and_dynamic_instances_follow_positive_z_at_three_angles() {
    let terrain = crate::TerrainMesh::from_heightfield(&serde_yml::from_str(
        r#"{"tilepointWidth":2,"tilepointHeight":2,"mapWidth":1,"mapHeight":1,"heights":[2,2,2,2]}"#,
    ).unwrap()).unwrap();
    let model = BakedModel {
        triangles: vec![BakedTriangle::colored(
            [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [1.0, 3.0, 4.0]],
            [[0.0, 1.0, 0.0]; 3],
            [[1.0; 4]; 3],
        )],
    };
    let mut library = crate::ModelLibrary::default();
    library.insert("probe", crate::Model::default());
    library.bind_entity(1, "probe");
    let mut scene = crate::Scene::default();
    scene.set_entity_models(std::collections::BTreeMap::from([(
        "probe".into(),
        model.clone(),
    )]));
    let mut entity = w3_core::EntityView {
        id: 1,
        x: 0,
        y: 0,
        facing: 0,
        speed: w3_core::SCALE,
        hp: 100,
        owner: 0,
        alive: true,
        has_target: false,
    };
    let origin = [0.0, 0.0, terrain.height_at_world(0.0, 0.0)];
    let scale = crate::MODEL_DISPLAY_SCALE * crate::ENTITY_DISPLAY_SCALE;
    let close =
        |a: [f32; 3], b: [f32; 3]| a.into_iter().zip(b).all(|(x, y)| (x - y).abs() < 1.0e-5);
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    for (eighths, right, forward) in [
        (0, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        (2, [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
        (1, [diagonal, diagonal, 0.0], [-diagonal, diagonal, 0.0]),
    ] {
        entity.facing = eighths * i64::from(ANGLE_SCALE) / 8;
        let angle = eighths as f64 * std::f64::consts::FRAC_PI_4;
        let view = w3_core::WorldView {
            tick: eighths as u64,
            rng: 0,
            entities: vec![entity.clone()],
        };
        scene.consume(
            crate::FrameInput {
                view: &view,
                events: &[],
            },
            &library,
        );
        let static_model = expand_model(
            &model,
            &ModelTransform::from_facing(origin, scale, Facing::from_export_radians(angle)),
        );
        let expected = |vertices: &[crate::SceneVertex]| {
            let size = crate::MODEL_WORLD_SCALE * scale;
            vertices.len() == 3
                && close(vertices[0].position, origin)
                && close(
                    vertices[1].position,
                    [2.0 * size * right[0], 2.0 * size * right[1], origin[2]],
                )
                && close(
                    vertices[2].position,
                    [
                        size * (right[0] + 3.0 * forward[0]),
                        size * (right[1] + 3.0 * forward[1]),
                        origin[2] + 4.0 * size,
                    ],
                )
                && close(vertices[2].normal, forward)
        };
        assert!(
            expected(&static_model),
            "reason=static_world_basis angle={angle}"
        );
        for camera in [
            crate::Camera::new(2.0),
            crate::Camera::new(1.3).with_yaw(0.7),
        ] {
            let dynamic: Vec<_> = scene
                .build_vertices_with_occlusion(&terrain, Some(&camera))
                .into_iter()
                .filter(|v| v.surface < 0.0)
                .collect();
            assert!(
                expected(&dynamic),
                "reason=dynamic_world_basis angle={angle}"
            );
            assert_eq!(dynamic, static_model);
        }
        if eighths == 1 {
            for wrong in [-angle, angle + 0.1] {
                let bad = expand_model(
                    &model,
                    &ModelTransform::from_facing(origin, scale, Facing::from_export_radians(wrong)),
                );
                assert!(
                    !expected(&bad),
                    "reason=sign_or_angle_compensation_must_fail"
                );
            }
        }
    }
}
