//! WC3 模型来源与原生 Z-up 坐标的读取边界。

use std::collections::BTreeSet;

use serde::Deserialize;

use super::{GltfDoc, GltfError, ModelMesh, parse_mesh};

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct GltfNode {
    mesh: Option<usize>,
    name: Option<String>,
    pub(super) scale: Option<[f32; 3]>,
    rotation: Option<[f32; 4]>,
    translation: Option<[f32; 3]>,
    matrix: Option<[f32; 16]>,
    #[serde(default)]
    children: Vec<usize>,
    #[serde(default)]
    extras: serde_json::Value,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub(super) struct GltfScene {
    #[serde(default)]
    nodes: Vec<usize>,
}

/// 本机模型目录所声明的来源。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wc3ModelSource {
    /// 只接受项目导出器可识别的新旧格式。
    #[default]
    Project,
    /// 已核对的旧 Godot 绑定姿态静态子集，不读取动画或 sidecar。
    GodotStatic,
}

/// 文件中确实存储的枢轴；旧项目文件不保证能还原实际 ObjectId。
#[derive(Clone, Debug, PartialEq)]
pub struct Wc3ModelPivot {
    pub name: Option<String>,
    pub object_id: Option<u32>,
    pub position: [f32; 3],
}

/// 原生右手 Z-up 游戏网格及文件中可证的枢轴。
#[derive(Clone, Debug, PartialEq)]
pub struct Wc3Model {
    pub mesh: ModelMesh,
    pub pivots: Vec<Wc3ModelPivot>,
}

fn unsupported(message: &str) -> GltfError {
    GltfError::Unsupported {
        message: message.into(),
    }
}

fn active_roots(doc: &GltfDoc) -> Result<&[usize], GltfError> {
    doc.scenes
        .get(doc.scene.unwrap_or(0))
        .map(|scene| scene.nodes.as_slice())
        .filter(|nodes| !nodes.is_empty())
        .ok_or_else(|| unsupported("WC3 model has no valid active scene"))
}

fn display_root(doc: &GltfDoc, native: bool) -> Result<usize, GltfError> {
    let [index] = active_roots(doc)? else {
        return Err(unsupported("invalid MDX display root count"));
    };
    let node = doc
        .nodes
        .get(*index)
        .ok_or_else(|| unsupported("invalid MDX display root index"))?;
    let rotation_matches_basis = if native {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        node.rotation.is_some_and(|[x, y, z, w]| {
            (w.signum() * x + half).abs() <= 1.0e-6
                && y.abs() <= 1.0e-6
                && z.abs() <= 1.0e-6
                && (w.abs() - half).abs() <= 1.0e-6
        })
    } else {
        node.rotation.is_none()
    };
    if !rotation_matches_basis
        || node.scale != Some([0.01; 3])
        || node.mesh.is_some()
        || node.matrix.is_some()
        || node.translation.is_some()
    {
        return Err(unsupported(
            "WC3 display root transform does not match the declared model basis",
        ));
    }
    Ok(*index)
}

fn model_nodes(
    doc: &GltfDoc,
    roots: &[usize],
    skip_hidden: bool,
) -> Result<(BTreeSet<usize>, BTreeSet<usize>), GltfError> {
    let mut stack: Vec<_> = roots.iter().map(|&index| (index, false)).collect();
    let mut visited = BTreeSet::new();
    let mut meshes = BTreeSet::new();
    while let Some((index, ancestor_transformed)) = stack.pop() {
        let node = doc
            .nodes
            .get(index)
            .ok_or_else(|| unsupported("invalid WC3 scene node"))?;
        if !visited.insert(index) {
            return Err(unsupported("reused WC3 scene node"));
        }
        if skip_hidden && node.scale == Some([0.0; 3]) {
            continue;
        }
        let transformed = ancestor_transformed
            || node.scale.is_some_and(|scale| scale != [1.0; 3])
            || node.rotation.is_some_and(|rot| rot != [0.0, 0.0, 0.0, 1.0])
            || node.translation.is_some_and(|delta| delta != [0.0; 3])
            || node.matrix.is_some();
        if let Some(mesh) = node.mesh {
            if mesh >= doc.meshes.len() {
                return Err(unsupported("invalid WC3 scene mesh"));
            }
            if transformed {
                return Err(unsupported("transformed WC3 bind-pose mesh path"));
            }
            meshes.insert(mesh);
        }
        stack.extend(node.children.iter().map(|&child| (child, transformed)));
    }
    Ok((meshes, visited))
}

pub(super) fn parse(
    doc: &GltfDoc,
    buffers: &[Vec<u8>],
    source: Wc3ModelSource,
) -> Result<Wc3Model, GltfError> {
    let project = doc.asset.generator.as_deref() == Some("w3-export");
    let marker = doc.asset.extras.get("w3ModelBasis");
    let native = match (project, marker, source) {
        (true, Some(marker), Wc3ModelSource::Project) if marker.as_str() == Some("mdx-z-up-v1") => {
            true
        }
        (true, None, Wc3ModelSource::Project) | (false, None, Wc3ModelSource::GodotStatic) => false,
        _ => {
            return Err(unsupported(
                "unknown, undeclared or conflicting WC3 model basis",
            ));
        }
    };
    let root = &doc.nodes[display_root(doc, native)?];
    let (meshes, nodes) = model_nodes(doc, &root.children, !project)?;
    let file_up = if native {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let mut mesh = parse_mesh(doc, buffers, |index| meshes.contains(&index), file_up)?;
    let to_native = |[x, y, z]: [f32; 3]| if native { [x, y, z] } else { [x, -z, y] };
    if !native {
        for submesh in &mut mesh.submeshes {
            for vector in submesh.positions.iter_mut().chain(&mut submesh.normals) {
                *vector = to_native(*vector);
            }
        }
    }
    mesh.node_scale = [0.01; 3];
    let mut pivots = Vec::new();
    if project {
        let mut object_ids = BTreeSet::new();
        for index in nodes {
            let node = &doc.nodes[index];
            if node.mesh.is_some() {
                continue;
            }
            let object_id = if native {
                let id = node
                    .extras
                    .get("w3ObjectId")
                    .and_then(serde_json::Value::as_u64)
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|&id| object_ids.insert(id))
                    .ok_or_else(|| unsupported("invalid or duplicate MDX node object id"))?;
                Some(id)
            } else {
                None
            };
            if let Some(position) = node.translation {
                pivots.push(Wc3ModelPivot {
                    name: node.name.clone(),
                    object_id,
                    position: to_native(position),
                });
            }
        }
    }
    Ok(Wc3Model { mesh, pivots })
}
