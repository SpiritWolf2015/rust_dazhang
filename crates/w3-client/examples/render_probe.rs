//! 离屏整图探针：用真实 `melee` example 的相机参数渲染一帧并写 PNG。
//!
//! 纯本地诊断工具，供 `ViewImage` 离线自证「真实地图 + 真实模型贴图 + GPU
//! 纹理管线」的画面，避免每轮都开真窗口人工观察。它复用与可玩入口相同的
//! 静态装配（`real_map::assemble`）与 `CameraState` 初始视角，并上传真实
//! `texture_2d_array`。
//!
//! 批次 D 4.4 起**删除动态单位探针**：本工具只渲真实静态摆放 / 地形，
//! 不再构造对局 / 动态实体，故不消费任何合成定义或合成世界；动态单位
//! 的真窗口观察归人工，不以离屏截图冒充。
//!
//! 用法（仓库根目录执行）：
//!   `cargo run -p w3-client --example render_probe -- target/probe.png`
//! 输出 PNG 留在本机 `target/`，绝不入库（ADR 0001）。全部是表现层数据，
//! 不进入权威状态 / 状态哈希 / 快照（ADR 0002），`w3-core` 零改动。
//! 基线口径随 `w3-render` 的 FOV35 联动尺度具名常量重标：每次出图打印
//! FOV / 眼距 / 模型显示尺度 / 纹理平铺周期与复算可视宽度，供离屏 A-B 留档。

use std::path::Path;

use w3_client::viewport::ViewportLayout;
use w3_client::{CameraAction, CameraState, OPENING_PAN, OPENING_ZOOM};
use w3_core::WorldView;
use w3_render::{
    Camera, FrameInput, Model, ModelLibrary, Scene, render_headless_rgba_with_textures,
};

/// 离屏静态地图诊断的最小模型库：只含 default 键，动态单位探针已移除。
fn static_library() -> ModelLibrary {
    let mut library = ModelLibrary::default();
    library.insert("default", Model::default());
    library
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (out, zoom, pan, width, height, aspect) = parse_probe_args(&args);

    let (map, _paths) = w3_client::real_map::assemble(Path::new("config.toml"))
        .expect("render_probe: reason=real_map_unavailable");

    // 批次 D 4.4：离屏只渲静态摆放 / 地形，不构造对局与动态单位。
    // `picks` / `boxes` 诊断模式的实体循环因此为空，仅保留地形 / 静态摆放
    // 投影诊断；动态单位真窗口观察归人工。
    let view = WorldView {
        tick: 0,
        rng: 0,
        entities: Vec::new(),
    };
    let library = static_library();

    let mode = args.get(5).map(String::as_str).unwrap_or("");
    // 离屏 A-B 夹具：argv[6] 可选 yaw 增量（度）、argv[5]="assembly-tilt"
    // 走装配期后仰缺陷态，用于与正式态逐帧 billboard 对照；两档都只改
    // 表现层相机 / 注入开关，不动相机常量与权威状态。
    let yaw_degrees = args
        .get(6)
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(0.0);
    let billboard_defect = if mode == "assembly-tilt" {
        w3_render::BillboardDefectMode::AssemblyTilt
    } else {
        w3_render::BillboardDefectMode::None
    };

    // "units" 诊断：只渲动态单位（跳过静态摆放），确认主城 / 农民真实网格
    // 是否加载、是否贴地、彼此间距。仅诊断工具，不入库逻辑。
    let units_only = mode == "units";
    let mut scene = Scene::default().with_billboard_defect(billboard_defect);
    scene.set_terrain_tiles(map.terrain_tiles.clone());
    scene.set_terrain_texture_layers(map.terrain_texture_layers);
    if !units_only {
        scene.set_static_markers(map.markers.clone());
        scene.set_static_model_vertices(map.static_model_vertices.clone());
        scene.set_billboard_node_groups(map.billboard_node_groups.clone());
    }
    scene.set_entity_models(map.entity_models.clone());
    scene.consume(
        FrameInput {
            view: &view,
            events: &[],
        },
        &library,
    );
    // 与真窗口 `resumed` 一致：Resize 更新 aspect，开局焦点经
    // `opening_focus_pan` 单点换算后再设局部视角。
    let mut state = CameraState::new(aspect);
    state.apply(CameraAction::Resize(width, height));
    state.set_opening_view(&map.terrain);
    state.set_initial_view(
        zoom,
        w3_client::camera::opening_focus_pan(pan, &map.terrain),
    );
    state.apply(CameraAction::Rotate(yaw_degrees.to_radians()));
    let view_proj: Camera = state.camera();
    // "no-occlusion" 模式输出剔除前基线，其余模式与真窗口一样做遮挡剔除。
    let occlusion_camera = if mode == "no-occlusion" {
        None
    } else {
        Some(&view_proj)
    };
    // 离屏 A-B：默认走「常驻实例 + 节点层」的 update → startFrame → render
    // 相位；"legacy-stream" 模式退回每帧新建顶点流作对照。两档只改表现层
    // 展开组织，不改相机常量 / 顶点布局 / 权威状态，图全部留本机 target/。
    let resident_phase = mode != "legacy-stream";
    let mut phase_camera = view_proj;
    if resident_phase {
        scene.update(&mut phase_camera, &map.terrain);
    }
    let frame_camera = if resident_phase {
        occlusion_camera.map(|_| &phase_camera)
    } else {
        None
    };
    let mut vertices = if resident_phase {
        scene.start_frame(&map.terrain, frame_camera);
        scene.render_vertices().to_vec()
    } else {
        scene.build_vertices_with_occlusion(&map.terrain, occlusion_camera)
    };
    if units_only {
        // 地形染成深色，突出动态单位模型。
        for v in &mut vertices {
            if v.surface >= 0.0 {
                v.color = [0.15, 0.18, 0.15, 1.0];
                v.tex_mode = 0.0;
            }
        }
        let dynamic: Vec<_> = vertices.iter().filter(|v| v.surface < 0.0).collect();
        println!(
            "units diag: dynamic_vertices={} total={}",
            dynamic.len(),
            vertices.len()
        );
    }

    // 诊断模式（argv[5]="diag"）：把顶点按类别改纯色 + tex_mode=0，用于定位
    // "深灰锯齿三角"究竟是几何洞（背景）还是水/地表着色。仅诊断工具，不入库逻辑。
    let diag = mode == "diag";
    if diag {
        for v in &mut vertices {
            if (0.0..6.0).contains(&v.surface) {
                // 地形陆地：纯绿，tex_mode=0 不采样。
                v.color = [0.0, 1.0, 0.0, 1.0];
                v.tex_mode = 0.0;
            } else if (v.surface - 6.0).abs() < 0.01 {
                // 水面：纯红。
                v.color = [1.0, 0.0, 0.0, 1.0];
                v.tex_mode = 0.0;
            }
        }
    }

    // "picks" 诊断：量化 HUD 投影点 / 框选包围盒 与 真实模型顶点屏幕范围
    // 的错位，定位「框选选不上」根因。仅诊断工具，不入库逻辑。
    if mode == "picks" {
        use w3_render::ScreenProjection;
        let proj = ScreenProjection::new(&view_proj, &map.terrain, width as f32, height as f32);
        let dynamic_world: Vec<[f64; 2]> = vertices
            .iter()
            .filter(|v| v.surface < 0.0)
            .map(|v| [f64::from(v.position[0]), f64::from(v.position[2])])
            .collect();
        for entity in &view.entities {
            let world = [
                f64::from(w3_render::world_to_f32(entity.x)),
                f64::from(w3_render::world_to_f32(entity.y)),
            ];
            let hud = proj.world_to_screen(world);
            let (bmin, bmax) = proj.unit_screen_bounds(world);
            let terrain_y = f64::from(
                map.terrain
                    .height_at_world(world[0] as f32, world[1] as f32),
            );
            let ground = proj.project_world_point(world[0], terrain_y, world[1]);
            // 该单位附近动态模型顶点的屏幕包围盒（最贴近用户看到的位置）。
            let mut dmin = [f64::MAX, f64::MAX];
            let mut dmax = [f64::MIN, f64::MIN];
            let mut count = 0usize;
            for &[wx, wz] in &dynamic_world {
                if (wx - world[0]).abs() < 16.0 && (wz - world[1]).abs() < 16.0 {
                    let p = proj.project_world_point(
                        wx,
                        f64::from(map.terrain.height_at_world(wx as f32, wz as f32)),
                        wz,
                    );
                    for a in 0..2 {
                        dmin[a] = dmin[a].min(p[a]);
                        dmax[a] = dmax[a].max(p[a]);
                    }
                    count += 1;
                }
            }
            println!(
                "pick id={} owner={} world=({:.0},{:.0}) hud=({:.0},{:.0}) ground=({:.0},{:.0}) bounds=[({:.0},{:.0})-({:.0},{:.0})] model_verts={} model_screen=[({:.0},{:.0})-({:.0},{:.0})]",
                entity.id,
                entity.owner,
                world[0],
                world[1],
                hud[0],
                hud[1],
                ground[0],
                ground[1],
                bmin[0],
                bmin[1],
                bmax[0],
                bmax[1],
                count,
                dmin[0],
                dmin[1],
                dmax[0],
                dmax[1],
            );
        }
    }

    let view_proj = view_proj.matrix(&map.terrain);

    let mut rgba = render_headless_rgba_with_textures(
        &vertices,
        &view_proj,
        width,
        height,
        Some(&map.textures),
    )
    .expect("render_probe: reason=headless_render_failed");

    // "boxes" 诊断保持既有语义，实现抽到独立函数以守住函数体行数预算。
    if mode == "boxes" {
        draw_entity_box_diagnostics(
            &mut rgba,
            &scene,
            &state.camera(),
            &map.terrain,
            &view,
            width,
            height,
        );
    }

    w3_render::gpu::readback::write_png(Path::new(&out), &rgba, width, height)
        .expect("render_probe: reason=write_png_failed");
    print_probe_baseline();
    print_billboard_baseline(
        &map.billboard_node_groups,
        &state.camera(),
        &map.terrain,
        billboard_defect,
    );
    println!(
        "probe written: path={} vertices={} texture_layers={} terrain_tiles={} zoom={} pan={:?} mode={} resident_phase={} yaw_delta_deg={} billboard_defect={:?} billboard_groups={}",
        out,
        vertices.len(),
        map.textures.layer_count,
        map.terrain_tiles.as_ref().map_or(0, |t| t.len()),
        zoom,
        pan,
        mode,
        resident_phase,
        yaw_degrees,
        billboard_defect,
        map.billboard_node_groups.len(),
    );
}

/// "boxes" 诊断：真实模型屏幕包围盒画绿框、旧低空平面锚点画红点。
///
/// 用于离屏目视确认「选框贴合模型」的既有诊断语义，仅诊断工具、不入库逻辑。
fn draw_entity_box_diagnostics(
    rgba: &mut Vec<u8>,
    scene: &Scene,
    camera: &Camera,
    terrain: &w3_render::TerrainMesh,
    view: &WorldView,
    width: u32,
    height: u32,
) {
    use w3_render::ScreenProjection;
    let proj = ScreenProjection::new(camera, terrain, width as f32, height as f32);
    let boxes = scene.entity_screen_boxes(terrain, &proj);
    for (id, (bmin, bmax)) in &boxes {
        println!(
            "box id={} size=({:.0}x{:.0}) at=({:.0},{:.0})",
            id,
            bmax[0] - bmin[0],
            bmax[1] - bmin[1],
            bmin[0],
            bmin[1],
        );
    }
    let set = |rgba: &mut Vec<u8>, x: i64, y: i64, color: [u8; 3]| {
        if x < 0 || y < 0 || x >= width as i64 || y >= height as i64 {
            return;
        }
        let i = ((y as u32 * width + x as u32) * 4) as usize;
        rgba[i] = color[0];
        rgba[i + 1] = color[1];
        rgba[i + 2] = color[2];
        rgba[i + 3] = 255;
    };
    // 绿框：真实模型 box（粗 2px 描边）。
    for (_, (min, max)) in &boxes {
        let (x0, y0) = (min[0] as i64, min[1] as i64);
        let (x1, y1) = (max[0] as i64, max[1] as i64);
        for t in 0..2i64 {
            for x in x0..=x1 {
                set(rgba, x, y0 + t, [0, 255, 0]);
                set(rgba, x, y1 - t, [0, 255, 0]);
            }
            for y in y0..=y1 {
                set(rgba, x0 + t, y, [0, 255, 0]);
                set(rgba, x1 - t, y, [0, 255, 0]);
            }
        }
    }
    // 红点：旧低空平面锚点（每个实体 5×5 方块，醒目对比）。
    for entity in &view.entities {
        let world = [
            f64::from(w3_render::world_to_f32(entity.x)),
            f64::from(w3_render::world_to_f32(entity.y)),
        ];
        let p = proj.world_to_screen(world);
        for dx in -2..=2 {
            for dy in -2..=2 {
                set(rgba, p[0] as i64 + dx, p[1] as i64 + dy, [255, 0, 0]);
            }
        }
    }
    println!("boxes diag: entity_boxes={}", boxes.len());
}

// 批次 D 4.4 起不再构造对局 / 动态单位，故无需 spawn 探针函数；
// 动态单位的真窗口观察归人工，不以离屏截图冒充。

/// 打印 FOV35 联动离屏基线：具名常量 + 由同一公式复算的可视世界宽度。
/// 结构化 `key=value` 英文诊断，供 A-B 命令输出留档，不进权威状态。
fn print_probe_baseline() {
    println!(
        "probe baseline: fov_deg={} eye_span_ratio={} model_display_scale={} tile_repeat_world={} visible_width_z15={:.2}",
        w3_render::CAMERA_VERTICAL_FOV_DEGREES,
        w3_render::CAMERA_EYE_SPAN_RATIO,
        w3_render::MODEL_DISPLAY_SCALE,
        w3_render::TILE_REPEAT_WORLD,
        w3_render::camera_opening_visible_width(258.0, 15.0, 2.5),
    );
}

/// 打印逐帧 billboard 的 CPU 数值基线，供离屏 A-B 留档（不进权威状态）。
///
/// 正式态打印由当前相机逆旋转射线复算的局部旋转列；装配期后仰缺陷态打印
/// 固定常量射线。法线列长度为 1 表示 pivot / scale 未被拉伸。
fn print_billboard_baseline(
    groups: &[w3_render::BillboardNodeGroup],
    camera: &Camera,
    terrain: &w3_render::TerrainMesh,
    defect: w3_render::BillboardDefectMode,
) {
    let ray = match defect {
        w3_render::BillboardDefectMode::AssemblyTilt => w3_render::billboard_assembly_ray(),
        _ => w3_render::billboard_camera_ray(camera, terrain),
    };
    let Some(ray) = ray else {
        println!("billboard diag: reason=degenerate_camera_ray");
        return;
    };
    let Some(world) = w3_render::billboard_world_rotation(ray) else {
        println!("billboard diag: reason=degenerate_camera_rotation");
        return;
    };
    let parent_yaw = groups.first().map_or(0.0, |g| g.parent_yaw);
    let local = w3_render::billboard_local_rotation(world, parent_yaw);
    let norm = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    println!(
        "billboard diag: groups={} defect={:?} parent_yaw={:.4} ray=({:.4},{:.4},{:.4}) local_col1_len={:.6} local_col2=({:.4},{:.4},{:.4}) local_col3_len={:.6}",
        groups.len(),
        defect,
        parent_yaw,
        ray[0],
        ray[1],
        ray[2],
        norm(local[0]),
        local[2][0],
        local[2][1],
        local[2][2],
        norm(local[2]),
    );
}

fn parse_probe_args(args: &[String]) -> (String, f32, [f32; 2], u32, u32, f32) {
    let out = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "target/render_probe.png".to_string());
    // 可选 zoom / pan_x / pan_y（argv[2..4]），用于离线批量挑相机参数；
    // 缺省与可玩入口 `melee` / `lan_melee` 的开局取景常量同源，保证离屏
    // 自证用的就是真窗口开局参数。pan 是绝对世界焦点，装配时经同一
    // 换算接缝转成相对地形中心的平移，不另立第二套夹具口径。
    let zoom = args
        .get(2)
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(OPENING_ZOOM);
    let pan = [
        args.get(3)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(OPENING_PAN[0]),
        args.get(4)
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(OPENING_PAN[1]),
    ];
    // 与真窗口内容区一致：1280 宽按「1920×1080 扣除顶部细条与底部 HUD」
    // 的内容区宽高比折算高度，避免离屏用整窗 16:9 冒充内容区取景。
    let layout = ViewportLayout::new(1920.0, 1080.0);
    let [_, _, content_width, content_height] = layout.content_physical(1.0);
    let width: u32 = 1280;
    let height: u32 = (width as f32 * content_height as f32 / content_width as f32).round() as u32;
    let aspect = width as f32 / height as f32;
    (out, zoom, pan, width, height, aspect)
}
