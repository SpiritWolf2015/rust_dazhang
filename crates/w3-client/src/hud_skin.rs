//! 底栏美术皮肤、程序化小地图底图与九宫格命令卡投影（表现层专属）。
//!
//! 本模块只消费只读 [`HudModel`] 与 [`Texts`] 文案，产出 egui 绘制调用与
//! [`HudInteraction`] 的点击结果，MUST NOT 持有 `RtsMatch`、调用 `step()`、
//! 提交命令或改写权威状态（ADR 0002 §5）。所有颜色 / 几何都是程序化色块，
//! 不加载任何资产文件、不读 MPQ 派生数据（ADR 0001）。UI 文案走 i18n
//! 边界，不进日志、权威状态或状态哈希（CODEBUDDY.md §3）。
//!
//! 经典构图：左侧彩色小地图、中间选中肖像 / 状态、右侧 3×3 命令卡，
//! 顶部细资源条；分区矩形仍由 [`ViewportLayout::bottom_columns`] 单一
//! 真值源给出，本模块只在分区内部排版（p24 规格门拍板比例不动）。
//!
//! 皮肤贴图接缝：装配层把本机 `local_data/textures/UI` 的 PNG 上传成
//! egui `TextureHandle`，只把可 `Copy` 的 [`HudSkinTextures`] 传进来。
//! FDF 布局未导出，故瓦片到三区 / 按钮 / 图标的分工是**按视觉语义的近似
//! 拼接**（`[待核]`），不冒充 1:1 经典布局；任一 id 缺失即该槽退化为
//! 程序化色块，全部缺失时与既有程序化皮肤逐像素同构。贴图只产生 egui
//! 绘制形状，MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002 §5）。

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use w3_render::{TerrainMesh, team_color};

use super::{
    ButtonDef, GRID_HEIGHT, GRID_WIDTH, HudInteraction, HudModel, HudSkinTextures, MinimapBackdrop,
    MinimapFog, ViewportLayout, compat_action, slot, to_color,
};
use crate::i18n::Texts;

/// 九宫格列数（经典命令卡观感的表现层投影）。
pub const HUD_CARD_COLUMNS: usize = 3;
/// 九宫格行数。
pub const HUD_CARD_ROWS: usize = 3;
/// 九宫格总格数。
pub const HUD_CARD_SLOTS: usize = HUD_CARD_COLUMNS * HUD_CARD_ROWS;
/// 程序化小地图底图的网格边长（纯表现层参数）。
pub const MINIMAP_PROCEDURAL_GRID: usize = 32;

// 皮肤调色板：程序化色块，无字体 / 图标资产（ADR 0001）。
const SKIN_PANEL_BG: Color32 = Color32::from_rgb(28, 24, 20);
const SKIN_BEVEL_LIGHT: Color32 = Color32::from_rgb(112, 92, 62);
const SKIN_BEVEL_DARK: Color32 = Color32::from_rgb(12, 10, 8);
const SKIN_GOLD: Color32 = Color32::from_rgb(176, 142, 66);
const SKIN_BUTTON: Color32 = Color32::from_rgb(62, 52, 38);
const SKIN_BUTTON_ACTIVE: Color32 = Color32::from_rgb(96, 78, 48);
const SKIN_DISABLED: Color32 = Color32::from_rgb(24, 22, 20);
const SKIN_TEXT: Color32 = Color32::from_rgb(232, 216, 176);
const SKIN_HP_BG: Color32 = Color32::from_rgb(72, 20, 20);
const SKIN_MINIMAP_FALLBACK: Color32 = Color32::from_rgb(38, 74, 40);

// 资源条图标色块：金 / 木 / 人口 / 帧号，均为程序化绘制。
const ICON_GOLD: Color32 = Color32::from_rgb(226, 184, 68);
const ICON_LUMBER: Color32 = Color32::from_rgb(128, 92, 52);
const ICON_SUPPLY: Color32 = Color32::from_rgb(178, 196, 210);
const ICON_TICK: Color32 = Color32::from_rgb(96, 168, 190);

/// 地表 / 水体 / 树带调色板（归一化 RGBA，纯表现层色块）。
///
/// 六色调色板按地表层索引查表；蓝水与深绿树带由地形高度、水体属性与
/// 静态摆放密度派生，不读任何贴图文件（ADR 0001）。
const TERRAIN_COLORS: [[f32; 4]; 6] = [
    [0.24, 0.46, 0.20, 1.0],
    [0.30, 0.52, 0.25, 1.0],
    [0.46, 0.35, 0.22, 1.0],
    [0.13, 0.33, 0.58, 1.0],
    [0.20, 0.42, 0.19, 1.0],
    [0.52, 0.39, 0.25, 1.0],
];
const WATER_COLOR: [f32; 4] = [0.10, 0.28, 0.55, 1.0];
const TREE_BELT_COLOR: [f32; 4] = [0.07, 0.24, 0.10, 1.0];

/// egui 纹理的整幅 UV（左上 0,0 到右下 1,1）。
fn full_uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

/// 在矩形上叠一张皮肤贴图；无纹理 id 时不绘制（该槽程序化皮肤兜底）。
fn paint_skin(
    painter: &egui::Painter,
    rect: Rect,
    texture: Option<egui::TextureId>,
    tint: Color32,
) {
    if let Some(id) = texture {
        painter.image(id, rect, full_uv(), tint);
    }
}

/// 按横向比例裁切贴图（血量条按当前血量只取贴图左侧一段，不拉伸色带）。
fn paint_skin_crop(
    painter: &egui::Painter,
    rect: Rect,
    texture: Option<egui::TextureId>,
    uv_max_x: f32,
) {
    if let Some(id) = texture {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(uv_max_x.clamp(0.0, 1.0), 1.0));
        painter.image(id, rect, uv, Color32::WHITE);
    }
}

/// 用 `human-activebutton.png` 的四条边给可用按钮叠边框，中心留空给热键
/// 文案；贴图整体不透明，若整幅覆盖会遮住 i18n 标签，故只取边缘 UV。
fn paint_button_border(painter: &egui::Painter, rect: Rect, texture: Option<egui::TextureId>) {
    let Some(id) = texture else {
        return;
    };
    let edge = 0.18;
    let bw = rect.width() * edge;
    let bh = rect.height() * edge;
    let strips = [
        (
            Rect::from_min_size(rect.min, vec2(rect.width(), bh)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, edge)),
        ),
        (
            Rect::from_min_size(pos2(rect.min.x, rect.max.y - bh), vec2(rect.width(), bh)),
            Rect::from_min_max(pos2(0.0, 1.0 - edge), pos2(1.0, 1.0)),
        ),
        (
            Rect::from_min_size(rect.min, vec2(bw, rect.height())),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(edge, 1.0)),
        ),
        (
            Rect::from_min_size(pos2(rect.max.x - bw, rect.min.y), vec2(bw, rect.height())),
            Rect::from_min_max(pos2(1.0 - edge, 0.0), pos2(1.0, 1.0)),
        ),
    ];
    for (target, uv) in strips {
        painter.image(id, target, uv, Color32::WHITE);
    }
}

/// 给分区画程序化皮肤底框（亮上左、暗下右的斜角 + 金色细边），
/// 再叠该分区的本机石质瓦片；无瓦片时程序化底框原样保留。
///
/// 拼接口径 `[待核]`：FDF 未导出，瓦片按视觉语义拉伸覆盖整区。
fn skin_frame(painter: &egui::Painter, rect: Rect, tile: Option<egui::TextureId>) {
    painter.rect_filled(rect, CornerRadius::ZERO, SKIN_PANEL_BG);
    let bevel = 2.0;
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(rect.width(), bevel)),
        CornerRadius::ZERO,
        SKIN_BEVEL_LIGHT,
    );
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(bevel, rect.height())),
        CornerRadius::ZERO,
        SKIN_BEVEL_LIGHT,
    );
    painter.rect_filled(
        Rect::from_min_size(
            pos2(rect.min.x, rect.max.y - bevel),
            vec2(rect.width(), bevel),
        ),
        CornerRadius::ZERO,
        SKIN_BEVEL_DARK,
    );
    painter.rect_filled(
        Rect::from_min_size(
            pos2(rect.max.x - bevel, rect.min.y),
            vec2(bevel, rect.height()),
        ),
        CornerRadius::ZERO,
        SKIN_BEVEL_DARK,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, SKIN_GOLD),
        StrokeKind::Inside,
    );
    paint_skin(painter, rect, tile, Color32::WHITE);
}

/// 由地形高度场 / 地表层 / 静态摆放密度派生程序化彩色小地图底图。
///
/// 真实 `war3mapMap.png` 自研导出不产时用它顶替纯黑底：按顶点 `surface`
/// 查六色调色板（绿陆地 / 棕土路 / 蓝水），按 `water` / `water_level` 与
/// 高度判水，按静态摆放数量的确定性整数混合派生深绿树带，再由高度差
/// 调整亮度。纯函数、无文件 IO、无墙钟、无 `HashMap` 迭代顺序，
/// MUST NOT 进入状态哈希 / 快照（ADR 0002 §5）。
pub fn procedural_minimap_backdrop(
    terrain: &TerrainMesh,
    static_marker_count: usize,
) -> MinimapBackdrop {
    let grid = MINIMAP_PROCEDURAL_GRID;
    let columns = terrain.columns.max(1) as usize;
    let rows = terrain.rows.max(1) as usize;
    let mut heights = terrain
        .vertices
        .iter()
        .map(|vertex| vertex.position[1])
        .collect::<Vec<f32>>();
    heights.push(0.0);
    let min_height = heights.iter().copied().fold(f32::INFINITY, f32::min);
    let max_height = heights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let span = (max_height - min_height).max(1.0);
    let mut colors = Vec::with_capacity(grid * grid);
    for gy in 0..grid {
        for gx in 0..grid {
            let ix = (gx * columns / grid).min(columns - 1);
            let iy = (gy * rows / grid).min(rows - 1);
            let vertex = terrain.vertices.get(iy * columns + ix);
            let height = vertex.map_or(0.0, |v| v.position[1]);
            let surface = vertex.map_or(0.0, |v| v.surface);
            let water = vertex.map_or(0.0, |v| v.water);
            let layer = vertex.map_or(0.0, |v| v.layer);
            let base = (surface.max(0.0).min(1.0e6) as usize) % TERRAIN_COLORS.len();
            // 确定性空间混合：无墙钟 / 随机流，同一地形逐帧同色。
            let surface_code = (base + gx / 4 + gy / 5) % TERRAIN_COLORS.len();
            let tree_code = (gx * 7
                + gy * 13
                + static_marker_count * 5
                + surface_code * 3
                + (layer.max(0.0).min(1.0e6) as usize))
                % 11;
            let mut color =
                if water > 0.0 || (terrain.water_level > 0.0 && height <= terrain.water_level) {
                    WATER_COLOR
                } else if tree_code < 2 {
                    TREE_BELT_COLOR
                } else {
                    TERRAIN_COLORS[surface_code]
                };
            // 高度场只调亮度，不改地表类别，也不反写模拟。
            let shade = 0.86 + 0.28 * ((height - min_height) / span).clamp(0.0, 1.0);
            for channel in 0..3 {
                color[channel] = (color[channel] * shade).clamp(0.0, 1.0);
            }
            colors.push(color);
        }
    }
    MinimapBackdrop { grid, colors }
}

/// 把定义表 4×3 的 12 格投影成 3×3 九宫格展示格位。
///
/// 前 3 列 × 3 行按既有 [`slot`] 公式读取定义表；第 4 列仍有按钮时按稳定
/// 格位顺序补入展示空格，保证命令卡点击不丢任何既有命令，而「键 → action」
/// 表仍由 `CommandCatalog` 单一真值源给出（R13.1 / R13.6）。纯只读投影，
/// MUST NOT 进权威状态 / 哈希 / 快照。
pub fn nine_grid_buttons(card: &super::CommandCard) -> [Option<ButtonDef>; HUD_CARD_SLOTS] {
    let mut cells = [None; HUD_CARD_SLOTS];
    for y in 0..HUD_CARD_ROWS {
        for x in 0..HUD_CARD_COLUMNS {
            cells[y * HUD_CARD_COLUMNS + x] = card.at(slot(x as u8, y as u8));
        }
    }
    for x in HUD_CARD_COLUMNS..GRID_WIDTH as usize {
        for y in 0..GRID_HEIGHT as usize {
            let button = card.at(slot(x as u8, y as u8));
            if let (Some(button), Some(cell)) = (button, cells.iter_mut().find(|c| c.is_none())) {
                *cell = Some(button);
            }
        }
    }
    cells
}

/// 资源条单元：图标式色块（可叠本机图标 PNG）+ i18n 标签 + 数值 + 竖直分隔。
fn resource_cell(
    ui: &mut Ui,
    icon: Color32,
    icon_texture: Option<egui::TextureId>,
    label: &str,
    value: String,
) {
    let (rect, _) = ui.allocate_exact_size(vec2(11.0, 11.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, icon);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::ZERO,
        Stroke::new(1.0, SKIN_GOLD),
        StrokeKind::Inside,
    );
    paint_skin(ui.painter(), rect, icon_texture, Color32::WHITE);
    ui.label(egui::RichText::new(format!("{} {}", label, value)).color(SKIN_TEXT));
    let available = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [
            pos2(available.min.x + 4.0, available.min.y + 3.0),
            pos2(available.min.x + 4.0, available.max.y - 3.0),
        ],
        Stroke::new(1.0, SKIN_BEVEL_LIGHT),
    );
    ui.add_space(9.0);
}

/// 顶部细资源条：图标色块 / 分隔 / 对齐的观感，不绘制 `Status:` 调试前缀。
/// 左端叠本机窄瓦片作装饰条，四格图标可叠本机导出 PNG；纹理缺失时
/// 程序化色块 / 金线完全不变（拼接口径 `[待核]`）。
pub(super) fn draw_resource_strip(
    ui: &mut Ui,
    model: &HudModel,
    texts: &Texts,
    skin: HudSkinTextures,
) {
    let rect = ui.available_rect_before_wrap();
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, SKIN_PANEL_BG);
    ui.painter().rect_filled(
        Rect::from_min_size(pos2(rect.min.x, rect.max.y - 2.0), vec2(rect.width(), 2.0)),
        CornerRadius::ZERO,
        SKIN_GOLD,
    );
    let accent = Rect::from_min_size(rect.min, vec2(24.0, rect.height()));
    paint_skin(ui.painter(), accent, skin.strip_tile, Color32::WHITE);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        resource_cell(
            ui,
            ICON_TICK,
            skin.icon_tick,
            texts.tick,
            model.tick.to_string(),
        );
        resource_cell(
            ui,
            ICON_GOLD,
            skin.icon_gold,
            texts.gold,
            model.gold.to_string(),
        );
        resource_cell(
            ui,
            ICON_LUMBER,
            skin.icon_lumber,
            texts.lumber,
            model.lumber.to_string(),
        );
        resource_cell(
            ui,
            ICON_SUPPLY,
            skin.icon_supply,
            texts.supply,
            format!("{}/{}", model.supply_used, model.supply_cap),
        );
        if let Some(winner) = model.winner {
            ui.label(
                egui::RichText::new(format!("{} {} {}", texts.victory, texts.winner, winner))
                    .color(SKIN_TEXT),
            );
        }
    });
}

/// 绘制小地图底图网格；底图缺失 / 为空时显式报告并降级为彩色棋盘。
fn draw_backdrop(painter: &egui::Painter, rect: Rect, backdrop: Option<&MinimapBackdrop>) {
    match backdrop {
        Some(backdrop)
            if backdrop.grid > 0 && backdrop.colors.len() == backdrop.grid * backdrop.grid =>
        {
            let cell_w = rect.width() / backdrop.grid as f32;
            let cell_h = rect.height() / backdrop.grid as f32;
            for (index, color) in backdrop.colors.iter().enumerate() {
                let gx = (index % backdrop.grid) as f32;
                let gy = (index / backdrop.grid) as f32;
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(rect.min.x + gx * cell_w, rect.min.y + gy * cell_h),
                        vec2(cell_w.ceil(), cell_h.ceil()),
                    ),
                    CornerRadius::ZERO,
                    to_color(*color),
                );
            }
        }
        _ => {
            log::warn!(
                target: "w3_client",
                "minimap backdrop unavailable: reason=missing_or_empty_grid scope=presentation_only fallback=colored_checker"
            );
            let side = 8usize;
            let cell_w = rect.width() / side as f32;
            let cell_h = rect.height() / side as f32;
            for gy in 0..side {
                for gx in 0..side {
                    let color = if (gx + gy) % 3 == 0 {
                        SKIN_MINIMAP_FALLBACK
                    } else {
                        to_color(TERRAIN_COLORS[(gx + gy) % TERRAIN_COLORS.len()])
                    };
                    painter.rect_filled(
                        Rect::from_min_size(
                            pos2(
                                rect.min.x + gx as f32 * cell_w,
                                rect.min.y + gy as f32 * cell_h,
                            ),
                            vec2(cell_w.ceil(), cell_h.ceil()),
                        ),
                        CornerRadius::ZERO,
                        color,
                    );
                }
            }
        }
    }
}

/// 叠在底图之上、单位点之下的三态雾遮罩。
fn draw_fog_overlay(painter: &egui::Painter, rect: Rect, fog: &MinimapFog) {
    if fog.grid == 0 || fog.opacities.len() != fog.grid * fog.grid {
        log::warn!(
            target: "w3_client",
            "fog overlay unavailable: reason=invalid_grid scope=presentation_only action=skip_fog_overlay grid={} cells={}",
            fog.grid,
            fog.opacities.len()
        );
        return;
    }
    let cell_w = rect.width() / fog.grid as f32;
    let cell_h = rect.height() / fog.grid as f32;
    for (index, opacity) in fog.opacities.iter().enumerate() {
        if *opacity == 0 {
            continue;
        }
        let gx = (index % fog.grid) as f32;
        let gy = (index / fog.grid) as f32;
        painter.rect_filled(
            Rect::from_min_size(
                pos2(rect.min.x + gx * cell_w, rect.min.y + gy * cell_h),
                vec2(cell_w.ceil(), cell_h.ceil()),
            ),
            CornerRadius::ZERO,
            Color32::from_black_alpha(*opacity),
        );
    }
}

/// 左侧小地图分区：彩色底图 + 雾遮罩 + 单位点 + 当前视区框 + 点击平移。
///
/// 边长取底栏高度的方形（经典比例），点击只回传归一化表现层坐标，
/// MUST NOT 生成权威命令（R13.6 / ADR 0002）。
pub(super) fn draw_minimap_region(
    ui: &mut Ui,
    model: &HudModel,
    texts: &Texts,
    interaction: &mut HudInteraction,
    panel_height: f32,
    skin: HudSkinTextures,
) {
    let rect = ui.available_rect_before_wrap();
    skin_frame(ui.painter(), rect, skin.bottom_tile);
    let side = panel_height.min(rect.width()).max(32.0) * 0.88;
    // 底图与命中矩形同源：painter 分配的响应矩形就是绘制区域。
    let (response, painter) = ui.allocate_painter(vec2(side + 20.0, side + 20.0), Sense::click());
    let inner = response.rect.shrink(10.0);
    painter.rect_filled(response.rect, CornerRadius::ZERO, SKIN_DISABLED);
    painter.rect_stroke(
        response.rect,
        CornerRadius::ZERO,
        Stroke::new(1.5, SKIN_GOLD),
        StrokeKind::Inside,
    );
    draw_backdrop(&painter, inner, model.minimap.backdrop.as_ref());
    if let Some(fog) = &model.minimap.fog {
        draw_fog_overlay(&painter, inner, fog);
    }
    for point in &model.minimap.points {
        let center = pos2(
            inner.min.x + point.nx * inner.width(),
            inner.min.y + point.ny * inner.height(),
        );
        let radius = if point.selected { 3.5 } else { 2.0 };
        painter.circle_filled(center, radius, to_color(team_color(point.owner)));
    }
    painter.rect_stroke(
        inner.shrink(side * 0.14),
        CornerRadius::ZERO,
        Stroke::new(1.5, Color32::LIGHT_GRAY),
        StrokeKind::Outside,
    );
    if response.clicked() {
        let position = response.interact_pointer_pos().unwrap_or(inner.center());
        interaction.minimap_click = Some([
            ((position.x - inner.min.x) / inner.width()).clamp(0.0, 1.0),
            ((position.y - inner.min.y) / inner.height()).clamp(0.0, 1.0),
        ]);
    }
    ui.label(egui::RichText::new(texts.minimap).color(SKIN_TEXT));
}

/// 中间选中肖像 / 状态分区：肖像色块 + 名称 + 血量条 + 己方资源占位。
/// 肖像框叠本机遮罩贴图、血量填充叠本机色带贴图，缺失即程序化色块。
pub(super) fn draw_selection_region(
    ui: &mut Ui,
    model: &HudModel,
    texts: &Texts,
    skin: HudSkinTextures,
) {
    let rect = ui.available_rect_before_wrap();
    skin_frame(ui.painter(), rect, skin.portrait_tile);
    let side = (rect.height() * 0.42).clamp(36.0, 112.0);
    let (portrait, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let color = match &model.selection_panel {
        Some(panel) => to_color(team_color(panel.owner)),
        None => SKIN_BUTTON,
    };
    ui.painter()
        .rect_filled(portrait, CornerRadius::ZERO, color);
    ui.painter().rect_stroke(
        portrait,
        CornerRadius::ZERO,
        Stroke::new(2.0, SKIN_GOLD),
        StrokeKind::Inside,
    );
    paint_skin(ui.painter(), portrait, skin.portrait_mask, Color32::WHITE);
    match &model.selection_panel {
        Some(panel) => {
            ui.label(
                egui::RichText::new(format!("{} #{}", panel.label, panel.id)).color(SKIN_TEXT),
            );
            let fraction = (panel.hp as f32 / panel.max_hp.max(1) as f32).clamp(0.0, 1.0);
            let width = rect.width() * 0.72;
            let (bar, _) = ui.allocate_exact_size(vec2(width, 9.0), Sense::hover());
            ui.painter()
                .rect_filled(bar, CornerRadius::ZERO, SKIN_HP_BG);
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, vec2(width * fraction, 9.0)),
                CornerRadius::ZERO,
                Color32::from_rgb(84, 196, 84),
            );
            paint_skin_crop(
                ui.painter(),
                Rect::from_min_size(bar.min, vec2(width * fraction, 9.0)),
                skin.hp_fill,
                fraction,
            );
            ui.label(
                egui::RichText::new(format!("{}: {}/{}", texts.hp, panel.hp, panel.max_hp))
                    .color(SKIN_TEXT),
            );
        }
        None => {
            // 无选中：中性占位 + 己方资源 / 主城状态，不堆调试字段。
            ui.label(egui::RichText::new(texts.no_selection).color(SKIN_TEXT));
            ui.label(
                egui::RichText::new(format!(
                    "{} {} | {} {} | {} {}/{}",
                    texts.gold,
                    model.gold,
                    texts.lumber,
                    model.lumber,
                    texts.supply,
                    model.supply_used,
                    model.supply_cap
                ))
                .color(SKIN_TEXT),
            );
            ui.label(
                egui::RichText::new(format!(
                    "{} {} {}",
                    texts.town_hall,
                    texts.town_hall_tier,
                    model.town_hall.tiers.len()
                ))
                .color(SKIN_TEXT),
            );
        }
    }
}

/// 右侧 3×3 命令卡分区：可用格与禁用格颜色 / 边框可区分。
///
/// 文案取 `ButtonDef.label`（i18n 边界）与快捷键字母，点击归一化为
/// `HudInteraction::command_hotkey`，与键盘走同一 `InputState::apply`（D1）。
pub(super) fn draw_command_region(
    ui: &mut Ui,
    model: &HudModel,
    texts: &Texts,
    interaction: &mut HudInteraction,
    skin: HudSkinTextures,
) {
    let rect = ui.available_rect_before_wrap();
    skin_frame(ui.painter(), rect, skin.command_tile);
    let cells = match &model.command_card {
        Some(card) => nine_grid_buttons(card),
        None => [None; HUD_CARD_SLOTS],
    };
    let side = (rect.height() / (HUD_CARD_ROWS as f32 + 0.6)).clamp(24.0, 72.0);
    ui.add_space(4.0);
    for y in 0..HUD_CARD_ROWS {
        ui.horizontal(|ui| {
            for x in 0..HUD_CARD_COLUMNS {
                let index = y * HUD_CARD_COLUMNS + x;
                match cells[index] {
                    Some(button) => {
                        let text = format!("[{}] {}", button.hotkey, button.label);
                        let response = ui.add_sized(
                            vec2(side, side),
                            egui::Button::new(egui::RichText::new(text).color(SKIN_TEXT))
                                .fill(SKIN_BUTTON_ACTIVE),
                        );
                        // 边框贴图只取四条边，热键 / i18n 文案仍清晰可见。
                        paint_button_border(ui.painter(), response.rect, skin.button_border);
                        if response.clicked() {
                            interaction.command_hotkey = Some(button.hotkey);
                            interaction.command_action = Some(compat_action(button.command));
                        }
                    }
                    None => {
                        let (cell, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
                        ui.painter()
                            .rect_filled(cell, CornerRadius::ZERO, SKIN_DISABLED);
                        ui.painter().rect_stroke(
                            cell,
                            CornerRadius::ZERO,
                            Stroke::new(1.0, SKIN_BEVEL_DARK),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
        });
    }
    // 空选中时保留一格提示，不显示调试字段；文案仍走 i18n 边界。
    if model.command_card.is_none() {
        ui.label(egui::RichText::new(texts.no_selection).color(SKIN_TEXT));
    }
}

/// 三区分区判据的单一来源：分区矩形由 `ViewportLayout` 给出。
///
/// 供 CPU 回归核对「小地图 / 肖像 / 命令卡」三区互不重叠、都在底栏内，
/// 不修改布局本身（p24 规格门拍板的 25% 与顶部 4% 不变）。
pub fn bottom_region_rects(width: f32, height: f32) -> [Rect; 3] {
    let layout = ViewportLayout::new(width, height);
    layout.bottom_columns()
}

/// 皮肤色板只读导出，供 CPU 回归核对「可用格 / 禁用格视觉可区分」。
pub fn skin_palette() -> [Color32; 3] {
    [SKIN_PANEL_BG, SKIN_BUTTON_ACTIVE, SKIN_DISABLED]
}
