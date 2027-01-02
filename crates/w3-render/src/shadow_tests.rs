//! 贴地接触阴影的表现层回归（只验证顶点派生，不触碰权威状态）。

use std::collections::BTreeMap;

use crate::model_geometry::{BakedModel, BakedTriangle};
use crate::resident::SceneRead;
use crate::scene::{Instance, SceneVertex, StaticMarker, StaticShape, TerrainTextureLayers};
use crate::terrain::TerrainMesh;
use w3_content::TerrainHeightfield;

fn terrain() -> TerrainMesh {
    let hf: TerrainHeightfield = serde_yml::from_str(
        r#"{
        "tilepointWidth": 4, "tilepointHeight": 4,
        "mapWidth": 3, "mapHeight": 3,
        "heights": [0,0,0,0, 0,2,2,0, 0,2,2,0, 0,0,0,0],
        "groundTextures": [0,0,0,0, 0,1,1,0, 0,1,1,0, 0,0,0,0],
        "cliffTextures": [0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0],
        "layerHeights": [0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0],
        "waterHeights": [0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0]
    }"#,
    )
    .unwrap();
    TerrainMesh::from_heightfield(&hf).unwrap()
}

fn read<'a>(
    markers: &'a [StaticMarker],
    models: &'a BTreeMap<String, BakedModel>,
    instances: &'a Vec<&'a Instance>,
) -> SceneRead<'a> {
    SceneRead {
        terrain_tiles: None,
        terrain_texture_layers: Option::<&TerrainTextureLayers>::None,
        static_markers: markers,
        static_model_vertices: &[],
        blight_vertices: &[],
        billboard_node_groups: &[],
        billboard_defect: Default::default(),
        entity_models: models,
        instances_len: instances.len(),
        drawable: instances.clone(),
    }
}

fn shadow_call(
    markers: &[StaticMarker],
    models: &BTreeMap<String, BakedModel>,
    instances: &[&Instance],
) -> Vec<SceneVertex> {
    let mesh = terrain();
    let owned = instances.to_vec();
    let mut vertices = Vec::new();
    crate::shadow::append_contact_shadows(&mut vertices, &read(markers, models, &owned), &mesh);
    vertices
}

#[test]
fn empty_scene_has_no_contact_shadow_vertices() {
    let vertices = shadow_call(&[], &BTreeMap::new(), &[]);
    assert!(
        vertices.is_empty(),
        "no markers and no models must not emit shadow vertices"
    );
}

#[test]
fn tree_marker_emits_soft_above_terrain_shadow() {
    let marker = StaticMarker {
        x: 2.0,
        y: 2.0,
        size: 3.5,
        color: [0.0, 0.5, 0.0, 1.0],
        shape: StaticShape::Tree,
    };
    let vertices = shadow_call(&[marker], &BTreeMap::new(), &[]);
    // 8 边形径向扇 = 8 三角形 = 24 顶点。
    assert_eq!(
        vertices.len(),
        24,
        "tree shadow must be a soft 8-segment ellipse"
    );
    let mesh = terrain();
    for vertex in &vertices {
        assert_eq!(vertex.tex_mode, crate::scene::TEX_MODE_COLOR);
        assert!(vertex.color[3] >= 0.0 && vertex.color[3] <= 0.35);
        assert!(vertex.position[2] > mesh.height_at_world(vertex.position[0], vertex.position[1]));
    }
    assert!(
        vertices.iter().any(|v| v.color[3] > 0.20),
        "core alpha must be visible"
    );
    assert!(
        vertices.iter().any(|v| v.color[3] == 0.0),
        "outer edge must fade to zero"
    );
}

#[test]
fn dynamic_unit_shadow_follows_model_footprint_deterministically() {
    let model = BakedModel {
        triangles: vec![BakedTriangle {
            position: [[5.0, 0.0, 0.0], [-5.0, 0.0, 0.0], [0.0, 5.0, 4.0]],
            normal: [[0.0, 0.0, 1.0]; 3],
            color: [[1.0; 4]; 3],
            uv: [[0.0; 2]; 3],
            tex_layer: -1.0,
            tex_mode: crate::scene::TEX_MODE_COLOR,
            team_color_underlay: false,
        }],
    };
    let mut models = BTreeMap::new();
    models.insert("footman".to_owned(), model);
    let instance = Instance {
        id: 7,
        x: 1.0,
        y: 1.0,
        prev_x: 1.0,
        prev_y: 1.0,
        target_x: 1.0,
        target_y: 1.0,
        facing: 0.0,
        team: 0,
        hp: 100,
        alive: true,
        model_key: Some("footman".to_owned()),
        sequence: 0,
    };
    let a = shadow_call(&[], &models, &[&instance]);
    let b = shadow_call(&[], &models, &[&instance]);
    assert_eq!(a, b, "shadow geometry must be deterministic");
    assert_eq!(a.len(), 72, "large footprint uses two soft rings");
    // 阴影中心按光照方向相对单位位置偏移，并保持柔和透明。
    assert!(a.iter().all(|v| v.color[3] >= 0.0 && v.color[3] <= 0.34));
    assert!(
        a.iter().any(|v| v.color[3] > 0.20),
        "dynamic shadow core alpha must remain visible"
    );
}
