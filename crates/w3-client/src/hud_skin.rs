//! 底栏美术拼图、小地图与命令卡（纯表现层）。
//!
//! 人族贴图的上缘、下缘分别采样。底栏绘制和交互共享控制台坐标，
//! 不加载文件、不触碰权威状态（ADR 0001 / 0002）。
//! 这是对本机 PNG 开孔的适配，不是通用 FDF 布局解析器。

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use w3_core::DayNightPhase;
use w3_render::{StaticMarker, StaticShape, TerrainMesh, team_color};

use super::{
    GRID_HEIGHT, GRID_WIDTH, HudInteraction, HudModel, HudSkinTextures, MinimapBackdrop,
    MinimapFog, MinimapIconKind, MinimapMarkerKind, TopMenu, ViewportLayout, clock_minute_of_day,
    compat_action, format_clock, slot, to_color,
};
use crate::command_icons::icon_key_for_button;
use crate::hud_fdf::HudFdfRects;
use crate::i18n::{Texts, UiLocale};
use crate::melee::command_card::{ButtonDef, CardCommand};
use crate::melee::{EntityKind, Race};

/// 命令卡列数：命令目录与本机图集均有四列。
pub const HUD_CARD_COLUMNS: usize = GRID_WIDTH as usize;
/// 命令卡行数。
pub const HUD_CARD_ROWS: usize = GRID_HEIGHT as usize;
/// 命令卡总格数。
pub const HUD_CARD_SLOTS: usize = HUD_CARD_COLUMNS * HUD_CARD_ROWS;
/// 程序化小地图底图的网格边长（纯表现层参数）。
pub const MINIMAP_PROCEDURAL_GRID: usize = 32;

// 皮肤调色板：程序化色块，无字体 / 图标资产（ADR 0001）。
const SKIN_PANEL_BG: Color32 = Color32::from_rgb(28, 24, 20);
const SKIN_BEVEL_LIGHT: Color32 = Color32::from_rgb(112, 92, 62);
const SKIN_GOLD: Color32 = Color32::from_rgb(176, 142, 66);
const SKIN_BUTTON_ACTIVE: Color32 = Color32::from_rgb(96, 78, 48);
const SKIN_DISABLED: Color32 = Color32::from_rgb(24, 22, 20);
const SKIN_TEXT: Color32 = Color32::from_rgb(232, 216, 176);
const SKIN_HP_BG: Color32 = Color32::from_rgb(72, 20, 20);
const SKIN_MINIMAP_FALLBACK: Color32 = Color32::from_rgb(38, 74, 40);

// 顶栏资源 PNG 缺失时的程序化图标颜色。
const ICON_GOLD: Color32 = Color32::from_rgb(226, 184, 68);
const ICON_LUMBER: Color32 = Color32::from_rgb(128, 92, 52);
const ICON_SUPPLY: Color32 = Color32::from_rgb(178, 196, 210);

/// 地表 / 水体 / 树带调色板（归一化 RGBA，纯表现层色块）。
///
/// 六色调色板按地表层索引查表；蓝水与深绿树带由地形高度、水体属性与
/// 静态摆放密度派生，不读任何贴图文件（ADR 0001）。
const TERRAIN_COLORS: [[f32; 4]; 6] = [
    [0.38, 0.64, 0.30, 1.0],
    [0.46, 0.70, 0.36, 1.0],
    [0.64, 0.52, 0.34, 1.0],
    [0.20, 0.46, 0.76, 1.0],
    [0.32, 0.58, 0.28, 1.0],
    [0.70, 0.56, 0.38, 1.0],
];
const WATER_COLOR: [f32; 4] = [0.16, 0.40, 0.72, 1.0];
const TREE_BELT_COLOR: [f32; 4] = [0.12, 0.34, 0.16, 1.0];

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

// 控制台拼图的虚拟像素坐标：中间状态区弹性填充，左右开孔保持各自锚点。
const CONSOLE_WIDTH: f32 = 1600.0;
const BOTTOM_START: f32 = 184.0;
const TILE_HEIGHT: f32 = 512.0;
const PORTRAIT_END: f32 = 604.0;
const RIGHT_START: f32 = 1024.0;

pub(super) struct ConsoleLayout {
    bottom: Rect,
    edge_scale: f32,
    /// FDF 只读投影命中的三分区矩形；`None` 时逐项回落程序化皮肤。
    projected_regions: Option<[Rect; 3]>,
    /// FDF 只读投影命中的小地图开孔。
    projected_minimap: Option<Rect>,
    /// FDF 只读投影槽位（稳定序），供底栏贴图逐槽绘制。
    projected_slots: Vec<(&'static str, Rect)>,
}

impl ConsoleLayout {
    pub(super) fn new(bottom: Rect) -> Self {
        Self {
            bottom,
            edge_scale: Self::edge_scale(bottom),
            projected_regions: None,
            projected_minimap: None,
            projected_slots: Vec::new(),
        }
    }

    /// 从同一份只读 FDF 投影表装配布局；空投影与 `new` 逐字节等价。
    /// 只查表、不写回投影，也不改 12 格命令卡与既有交互矩形数量。
    pub(super) fn with_projection(bottom: Rect, rects: &HudFdfRects) -> Self {
        Self {
            bottom,
            edge_scale: Self::edge_scale(bottom),
            projected_regions: rects.regions(),
            projected_minimap: rects.rect("Minimap"),
            projected_slots: rects.slots().to_vec(),
        }
    }

    fn edge_scale(bottom: Rect) -> f32 {
        (bottom.height() / (TILE_HEIGHT - BOTTOM_START)).min(bottom.width() / CONSOLE_WIDTH)
    }

    fn x(&self, x: f32) -> f32 {
        let left = self.bottom.left() + PORTRAIT_END * self.edge_scale;
        let right = self.bottom.right() - (CONSOLE_WIDTH - RIGHT_START) * self.edge_scale;
        if x <= PORTRAIT_END {
            self.bottom.left() + x * self.edge_scale
        } else if x >= RIGHT_START {
            self.bottom.right() - (CONSOLE_WIDTH - x) * self.edge_scale
        } else {
            left + (right - left) * ((x - PORTRAIT_END) / (RIGHT_START - PORTRAIT_END))
        }
    }

    fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        let y = |value| {
            self.bottom.top()
                + (value - BOTTOM_START) / (TILE_HEIGHT - BOTTOM_START) * self.bottom.height()
        };
        Rect::from_min_max(pos2(self.x(x0), y(y0)), pos2(self.x(x1), y(y1)))
    }

    fn regions(&self) -> [Rect; 3] {
        if let Some(regions) = self.projected_regions {
            return regions;
        }
        let band = |x0, x1| self.rect(x0, BOTTOM_START, x1, TILE_HEIGHT);
        [
            band(0.0, 405.0),
            band(405.0, 1195.0),
            band(1195.0, CONSOLE_WIDTH),
        ]
    }

    fn minimap(&self) -> Rect {
        self.projected_minimap
            .unwrap_or_else(|| self.rect(18.0, 220.0, 297.0, 498.0))
    }

    fn command_cell(&self, column: usize, row: usize) -> Rect {
        if let Some(regions) = self.projected_regions {
            // 命令卡分区等分成既有 4×3 网格，12 格与格位索引不变。
            let card = regions[2];
            let cell_w = card.width() / HUD_CARD_COLUMNS as f32;
            let cell_h = card.height() / HUD_CARD_ROWS as f32;
            return Rect::from_min_size(
                pos2(
                    card.min.x + column as f32 * cell_w,
                    card.min.y + row as f32 * cell_h,
                ),
                vec2(cell_w, cell_h),
            );
        }
        let x = RIGHT_START + 208.0 + 87.0 * column as f32;
        let y = 244.0 + 87.0 * row as f32;
        self.rect(x, y, x + 82.0, y + 82.0)
    }
}

/// 底部四张瓦片依次接缝。第二张拆成两段，只拉伸中间状态区。
pub(super) fn draw_console(painter: &egui::Painter, layout: &ConsoleLayout, skin: HudSkinTextures) {
    for rect in layout.regions() {
        painter.rect_filled(rect, CornerRadius::ZERO, SKIN_PANEL_BG);
    }
    let tiles = [
        (skin.bottom_tile, 0.0, 512.0, 0.0, 1.0),
        (skin.portrait_tile, 512.0, PORTRAIT_END, 0.0, 92.0 / 512.0),
        (
            skin.portrait_tile,
            PORTRAIT_END,
            RIGHT_START,
            92.0 / 512.0,
            1.0,
        ),
        (skin.command_tile, RIGHT_START, 1536.0, 0.0, 1.0),
        (skin.strip_tile, 1536.0, CONSOLE_WIDTH, 0.0, 1.0),
    ];
    for (texture, x0, x1, u0, u1) in tiles {
        let rect = layout.rect(x0, BOTTOM_START, x1, TILE_HEIGHT);
        if let Some(id) = texture {
            let uv = Rect::from_min_max(pos2(u0, BOTTOM_START / TILE_HEIGHT), pos2(u1, 1.0));
            painter.image(id, rect, uv, Color32::WHITE);
        } else {
            painter.line_segment(
                [rect.left_top(), rect.right_top()],
                Stroke::new(1.0, SKIN_GOLD),
            );
        }
    }
    // FDF 只读投影槽位逐槽绘制（与前置菜单 `MenuSkin::apply` 同一口径）：
    // 缺纹理 id 的槽只描边、不伪造贴图；投影为空时本循环不执行，
    // 既有程序化皮肤输出逐字节不变。纯表现层，不触碰权威状态。
    for (slot, rect) in &layout.projected_slots {
        if let Some(id) = skin.get(slot) {
            painter.image(id, *rect, full_uv(), Color32::WHITE);
        } else {
            painter.rect_stroke(
                *rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, SKIN_BEVEL_LIGHT),
                StrokeKind::Inside,
            );
        }
    }
}

/// 由实际地形与树木摆放派生底图，不用摆放数量伪造树带。
pub fn procedural_minimap_backdrop(
    terrain: &TerrainMesh,
    markers: &[StaticMarker],
) -> MinimapBackdrop {
    let grid = MINIMAP_PROCEDURAL_GRID;
    let extent = (terrain.columns.max(terrain.rows) as f32 * terrain.cell_size).max(1.0);
    let flip = crate::minimap_raster::north_up_axis_flip(extent).unwrap_or(false);
    let row = |gy| crate::minimap_axis::write_row(gy, grid, flip);
    let mut colors = vec![WATER_COLOR; grid * grid];
    for gy in 0..grid {
        for gx in 0..grid {
            let [x, y] = [gx, gy].map(|i| ((i as f32 + 0.5) / grid as f32 - 0.5) * extent);
            let ix = ((x - terrain.origin[0]) / terrain.cell_size).round() as usize;
            let iy = ((y - terrain.origin[1]) / terrain.cell_size).round() as usize;
            let in_map = [x, y]
                .into_iter()
                .zip(terrain.origin)
                .zip([terrain.columns, terrain.rows])
                .all(|((axis, origin), count)| {
                    axis >= origin
                        && axis <= origin + count.saturating_sub(1) as f32 * terrain.cell_size
                });
            let color = if !in_map && !terrain.vertices.is_empty() {
                WATER_COLOR
            } else {
                terrain
                    .vertices
                    .get(iy * terrain.columns as usize + ix)
                    .map_or(TERRAIN_COLORS[4], |v| {
                        if v.water > v.position[2] + 1.6 {
                            WATER_COLOR
                        } else {
                            TERRAIN_COLORS[(v.surface as usize).min(TERRAIN_COLORS.len() - 1)]
                        }
                    })
            };
            colors[row(gy) * grid + gx] = color;
        }
    }
    for marker in markers
        .iter()
        .filter(|marker| marker.shape == StaticShape::Tree)
    {
        let [gx, gy] =
            [marker.x, marker.y].map(|axis| ((axis / extent + 0.5) * grid as f32).floor() as isize);
        if (0..grid as isize).contains(&gx) && (0..grid as isize).contains(&gy) {
            colors[row(gy as usize) * grid + gx as usize] = TREE_BELT_COLOR;
        }
    }
    MinimapBackdrop { grid, colors }
}

/// 顶栏只读控件 / 昼夜时钟 / 维护费 / 三资源依次排布；不改变 3D 视区尺寸。
pub(super) fn draw_resource_strip(
    ui: &mut Ui,
    rect: Rect,
    model: &HudModel,
    texts: &Texts,
    skin: HudSkinTextures,
    interaction: &mut HudInteraction,
) {
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, CornerRadius::ZERO, SKIN_PANEL_BG);
    let cell_width = (rect.height() * 2.6).min(rect.width() * 0.14);
    let edge = (rect.height() * 0.18).min(rect.width() * 0.02);
    let slots_right = rect.right() - edge;
    let resources = [
        (skin.icon_gold, ICON_GOLD, model.gold.to_string()),
        (skin.icon_lumber, ICON_LUMBER, model.lumber.to_string()),
        (
            skin.icon_supply,
            ICON_SUPPLY,
            format!("{}/{}", model.supply_used, model.supply_cap),
        ),
    ];
    for (index, (texture, color, value)) in resources.into_iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(slots_right - (3 - index) as f32 * cell_width, rect.top()),
            vec2(cell_width, rect.height()),
        );
        let p = painter.with_clip_rect(cell);
        p.rect_filled(cell.shrink(1.0), CornerRadius::same(3), SKIN_DISABLED);
        p.rect_stroke(
            cell.shrink(1.0),
            CornerRadius::same(3),
            Stroke::new(1.0, SKIN_BEVEL_LIGHT),
            StrokeKind::Inside,
        );
        let size = (rect.height() * 0.55).min(cell_width * 0.30);
        let icon = Rect::from_center_size(
            pos2(cell.left() + cell_width * 0.25, cell.center().y),
            vec2(size, size),
        );
        if texture.is_some() {
            paint_skin(&p, icon, texture, Color32::WHITE);
        } else {
            p.rect_filled(icon, CornerRadius::same(2), color);
        }
        p.text(
            pos2(cell.left() + cell_width * 0.46, cell.center().y),
            egui::Align2::LEFT_CENTER,
            value,
            egui::FontId::proportional((rect.height() * 0.40).clamp(8.0, 22.0)),
            SKIN_TEXT,
        );
    }
    let minute = clock_minute_of_day(model.day_night, model.day_night_elapsed_frames);
    draw_clock(&painter, rect, model.day_night, skin, format_clock(minute));
    draw_top_buttons(ui, rect, model, texts, interaction);
}

/// 顶栏左侧按钮（任务 / 菜单 / 盟友 / 聊天）与维护费档位文本。
fn draw_top_buttons(
    ui: &mut Ui,
    rect: Rect,
    model: &HudModel,
    texts: &Texts,
    interaction: &mut HudInteraction,
) {
    let edge = (rect.height() * 0.18).min(rect.width() * 0.02);
    // 顶栏按钮走 ASCII i18n 档：本机导出的 CJK 字体 cmap 不覆盖全部
    // 汉字，ASCII 文案避免单字裁切 / 缺字形；文案仍只来自 i18n，不进日志。
    let chrome = crate::i18n::texts(UiLocale::Ascii);
    let buttons = [
        (chrome.quests_button, TopMenu::Quests),
        (chrome.menu_button, TopMenu::Menu),
        (chrome.allies_button, TopMenu::Allies),
        (chrome.chat_button, TopMenu::Chat),
    ];
    let button_width = (rect.height() * 3.0).min((rect.width() * 0.32) / 4.0);
    let font_size = (rect.height() * 0.30).clamp(9.0, 16.0);
    for (index, (label, menu)) in buttons.into_iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(rect.left() + edge + index as f32 * button_width, rect.top()),
            vec2(button_width, rect.height()),
        );
        let response = ui.interact(
            cell,
            ui.scope_id().with(("top_menu", index)),
            Sense::click(),
        );
        let background = if response.hovered() {
            SKIN_BUTTON_ACTIVE.gamma_multiply(1.25)
        } else {
            SKIN_BUTTON_ACTIVE
        };
        let p = ui.painter().with_clip_rect(cell);
        p.rect_filled(cell.shrink(1.0), CornerRadius::same(3), background);
        p.rect_stroke(
            cell.shrink(1.0),
            CornerRadius::same(3),
            Stroke::new(1.0, SKIN_BEVEL_LIGHT),
            StrokeKind::Inside,
        );
        p.text(
            cell.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(font_size),
            SKIN_TEXT,
        );
        if response.clicked() {
            interaction.top_menu = Some(menu);
        }
    }
    let upkeep_x = rect.left() + edge + 4.0 * button_width + edge;
    ui.painter().text(
        pos2(upkeep_x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        model.upkeep_tier.label(chrome),
        egui::FontId::proportional((rect.height() * 0.34).clamp(8.0, 18.0)),
        SKIN_TEXT,
    );
    if let Some(winner) = model.winner {
        ui.painter().text(
            pos2(upkeep_x + rect.width() * 0.14, rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{} {} {}", texts.victory, texts.winner, winner),
            egui::FontId::proportional((rect.height() * 0.36).clamp(8.0, 20.0)),
            SKIN_TEXT,
        );
    }
}

/// 左侧英雄头像列：头像、等级、生命 / 魔法双条；点击单选对应英雄。
pub(super) fn draw_hero_column(
    ctx: &egui::Context,
    model: &HudModel,
    texts: &Texts,
    skin: HudSkinTextures,
    layout: &ViewportLayout,
    interaction: &mut HudInteraction,
) {
    if model.heroes.is_empty() {
        return;
    }
    let top = layout.top_bar_height() + 6.0;
    let bottom = layout.bottom_rect().top() - 6.0;
    let card_w = 68.0;
    let card_h = 84.0;
    egui::Area::new(egui::Id::unique("w3_client_hero_column"))
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_clip_rect(Rect::from_min_max(
                pos2(0.0, top),
                pos2(card_w + 8.0, bottom),
            ));
            for (index, hero) in model.heroes.iter().enumerate() {
                let y0 = top + index as f32 * (card_h + 4.0);
                if y0 + card_h > bottom {
                    break;
                }
                let card = Rect::from_min_size(pos2(4.0, y0), vec2(card_w, card_h));
                let response =
                    ui.interact(card, ui.scope_id().with(("hero", hero.id)), Sense::click());
                let p = ui.painter().with_clip_rect(card);
                p.rect_filled(card, CornerRadius::same(4), SKIN_PANEL_BG);
                p.rect_stroke(
                    card,
                    CornerRadius::same(4),
                    Stroke::new(
                        if hero.selected || response.hovered() {
                            2.0
                        } else {
                            1.0
                        },
                        if hero.selected {
                            SKIN_GOLD
                        } else {
                            SKIN_BEVEL_LIGHT
                        },
                    ),
                    StrokeKind::Inside,
                );
                let portrait = Rect::from_min_size(
                    pos2(card.left() + 4.0, card.top() + 4.0),
                    vec2(card_w - 8.0, card_h * 0.55),
                );
                let portrait_icon = crate::command_icons::unit_icon_key(hero.def_id)
                    .and_then(|key| skin.fallback_icon(key))
                    .or_else(|| skin.get("icon_paladin"));
                paint_skin(&p, portrait, portrait_icon, SKIN_GOLD);
                let badge = Rect::from_min_size(
                    pos2(portrait.right() - 18.0, portrait.top() + 2.0),
                    vec2(16.0, 14.0),
                );
                p.rect_filled(badge, CornerRadius::same(2), SKIN_PANEL_BG);
                p.text(
                    badge.center(),
                    egui::Align2::CENTER_CENTER,
                    hero.level.to_string(),
                    egui::FontId::proportional(11.0),
                    SKIN_GOLD,
                );
                let bar_h = 6.0;
                let hp_bar = Rect::from_min_size(
                    pos2(card.left() + 4.0, portrait.bottom() + 3.0),
                    vec2(card_w - 8.0, bar_h),
                );
                let hp_frac = (hero.hp as f32 / hero.max_hp.max(1) as f32).clamp(0.0, 1.0);
                draw_hero_bar(&p, hp_bar, hp_frac, Color32::from_rgb(84, 196, 84));
                let mana_bar = Rect::from_min_size(
                    pos2(hp_bar.left(), hp_bar.bottom() + 2.0),
                    vec2(hp_bar.width(), bar_h),
                );
                let mana_frac = (hero.mana as f32 / hero.max_mana.max(1) as f32).clamp(0.0, 1.0);
                draw_hero_bar(&p, mana_bar, mana_frac, Color32::from_rgb(76, 128, 220));
                p.text(
                    pos2(card.center().x, mana_bar.bottom() + 2.0),
                    egui::Align2::CENTER_TOP,
                    format!(
                        "{} {}/{}  {}/{}",
                        texts.level, hero.hp, hero.max_hp, hero.mana, hero.max_mana
                    ),
                    egui::FontId::proportional(8.0),
                    SKIN_TEXT,
                );
                if response.clicked() {
                    interaction.hero_select = Some(hero.id);
                }
            }
        });
}

/// 头像列 HP / MP 条；数值全部来自只读快照。
fn draw_hero_bar(p: &egui::Painter, bar: Rect, fraction: f32, fill: Color32) {
    p.rect_filled(bar, CornerRadius::ZERO, SKIN_DISABLED);
    let width = bar.width() * fraction;
    if width > 0.0 {
        p.rect_filled(
            Rect::from_min_size(bar.min, vec2(width, bar.height())),
            CornerRadius::ZERO,
            fill,
        );
    }
}

/// 天空图在圆形开孔内取样，不把昼夜贴图覆盖到石框和相邻区域；旁侧显示时钟。
fn draw_clock(
    painter: &egui::Painter,
    rect: Rect,
    phase: DayNightPhase,
    skin: HudSkinTextures,
    clock_label: String,
) {
    let height = rect.height();
    let center = pos2(rect.center().x, rect.top() + height * 0.35);
    let frame = Rect::from_min_size(
        pos2(center.x - height, rect.top()),
        vec2(height * 2.0, height),
    );
    paint_skin(painter, frame, skin.clock_frame, Color32::WHITE);
    let radius = height * 0.24;
    if let Some(id) = skin.clock_sky {
        let u = match phase {
            DayNightPhase::Day => 0.06,
            DayNightPhase::Night => 0.50,
        };
        let mut disc = egui::Mesh::with_texture(id);
        disc.vertices.push(egui::epaint::Vertex {
            pos: center,
            uv: pos2(u, 0.43),
            color: Color32::WHITE,
        });
        const SIDES: u32 = 24;
        for index in 0..=SIDES {
            let angle = std::f32::consts::TAU * index as f32 / SIDES as f32;
            let (sin, cos) = angle.sin_cos();
            disc.vertices.push(egui::epaint::Vertex {
                pos: center + vec2(cos, sin) * radius,
                uv: pos2(u + cos * 0.05, 0.43 + sin * 0.10),
                color: Color32::WHITE,
            });
            if index < SIDES {
                disc.add_triangle(0, index + 1, index + 2);
            }
        }
        painter.add(egui::Shape::mesh(disc));
    } else {
        let color = match phase {
            DayNightPhase::Day => ICON_GOLD,
            DayNightPhase::Night => Color32::from_rgb(82, 110, 166),
        };
        painter.circle_filled(center, radius, color);
    }
    painter.text(
        pos2(center.x + height * 0.34, center.y),
        egui::Align2::LEFT_CENTER,
        clock_label,
        egui::FontId::proportional((rect.height() * 0.32).clamp(8.0, 16.0)),
        SKIN_TEXT,
    );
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
                        vec2(cell_w, cell_h),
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
                            vec2(cell_w, cell_h),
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
                vec2(cell_w, cell_h),
            ),
            CornerRadius::ZERO,
            Color32::from_black_alpha(*opacity),
        );
    }
}

/// 静态图标颜色（参考对照「小地图 4」：金矿 / 出生点 / 中立 / 野怪分类）。
/// 原作 `UI/Minimap/` 图标为可选叠加层；未上传时以稳定色块回退，不改底图。
fn minimap_icon_color(kind: MinimapIconKind) -> Color32 {
    match kind {
        MinimapIconKind::GoldMine => SKIN_GOLD,
        MinimapIconKind::StartLocation => Color32::from_rgb(235, 235, 235),
        MinimapIconKind::NeutralBuilding => Color32::from_rgb(128, 128, 144),
        MinimapIconKind::Creep => Color32::from_rgb(180, 72, 56),
    }
}

/// 静态图标与单位点 / 视口框共用同一归一化轴与同一个开孔矩形。
fn draw_minimap_icons(painter: &egui::Painter, inner: Rect, icons: &[super::MinimapIcon]) {
    for icon in icons {
        let center = pos2(
            inner.min.x + icon.nx * inner.width(),
            inner.min.y + icon.ny * inner.height(),
        );
        painter.circle_filled(center, 2.5, minimap_icon_color(icon.kind));
    }
}

/// 分类标记颜色：金矿 / 树木 / 营地 / 商店 / 掉落 / 建筑（队伍色）。
fn minimap_marker_color(kind: MinimapMarkerKind, owner: u8, model: &HudModel) -> Color32 {
    match kind {
        MinimapMarkerKind::GoldMine => SKIN_GOLD,
        MinimapMarkerKind::Tree => Color32::from_rgb(64, 156, 64),
        MinimapMarkerKind::CreepCamp => Color32::from_rgb(180, 72, 56),
        MinimapMarkerKind::Shop => Color32::from_rgb(120, 168, 220),
        MinimapMarkerKind::GroundItem => Color32::from_rgb(216, 216, 118),
        MinimapMarkerKind::Building => to_color(team_color(model.team_palette.color_index(owner))),
    }
}

/// 从同一份只读快照派生的建筑 / 金矿 / 树木 / 营地标记；形状区分资源类别。
fn draw_minimap_markers(painter: &egui::Painter, inner: Rect, model: &HudModel) {
    for marker in &model.minimap.markers {
        let center = pos2(
            inner.min.x + marker.nx * inner.width(),
            inner.min.y + marker.ny * inner.height(),
        );
        let color = minimap_marker_color(marker.kind, marker.owner, model);
        match marker.kind {
            MinimapMarkerKind::GoldMine | MinimapMarkerKind::GroundItem => {
                // 菱形金矿 / 物品标记。
                let r = if marker.selected { 3.5 } else { 2.8 };
                let diamond = vec![
                    pos2(center.x, center.y - r),
                    pos2(center.x + r, center.y),
                    pos2(center.x, center.y + r),
                    pos2(center.x - r, center.y),
                ];
                painter.add(egui::Shape::convex_polygon(diamond, color, Stroke::NONE));
            }
            MinimapMarkerKind::Building => {
                let r = if marker.selected { 3.0 } else { 2.4 };
                painter.rect_filled(
                    Rect::from_center_size(center, vec2(r * 2.0, r * 2.0)),
                    CornerRadius::ZERO,
                    color,
                );
            }
            MinimapMarkerKind::Tree => {
                painter.circle_filled(center, 1.8, color);
            }
            MinimapMarkerKind::CreepCamp | MinimapMarkerKind::Shop => {
                let r = 3.0;
                let triangle = vec![
                    pos2(center.x, center.y - r),
                    pos2(center.x + r, center.y + r),
                    pos2(center.x - r, center.y + r),
                ];
                painter.add(egui::Shape::convex_polygon(triangle, color, Stroke::NONE));
            }
        }
    }
}

/// 小地图的裁剪、绘制和点击都使用同一个开孔。
pub(super) fn draw_minimap_region(
    ui: &mut Ui,
    model: &HudModel,
    interaction: &mut HudInteraction,
    layout: &ConsoleLayout,
) {
    let inner = layout.minimap();
    let response = ui.interact(inner, ui.scope_id().with("minimap"), Sense::click());
    let painter = ui.painter().with_clip_rect(inner);
    draw_backdrop(&painter, inner, model.minimap.backdrop.as_ref());
    if let Some(fog) = &model.minimap.fog {
        draw_fog_overlay(&painter, inner, fog);
    }
    draw_minimap_icons(&painter, inner, &model.minimap.icons);
    draw_minimap_markers(&painter, inner, model);
    for point in &model.minimap.points {
        let center = pos2(
            inner.min.x + point.nx * inner.width(),
            inner.min.y + point.ny * inner.height(),
        );
        let radius = if point.selected { 3.5 } else { 2.0 };
        painter.circle_filled(
            center,
            radius,
            to_color(team_color(model.team_palette.color_index(point.owner))),
        );
    }
    if let Some(corners) = model.minimap.viewport {
        let corners = corners.map(|[x, y]| {
            pos2(
                inner.left() + x * inner.width(),
                inner.top() + y * inner.height(),
            )
        });
        for index in 0..corners.len() {
            painter.line_segment(
                [corners[index], corners[(index + 1) % corners.len()]],
                Stroke::new(1.0, Color32::WHITE),
            );
        }
    }
    if let Some(position) = response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
    {
        interaction.minimap_click = Some([
            ((position.x - inner.min.x) / inner.width()).clamp(0.0, 1.0),
            ((position.y - inner.min.y) / inner.height()).clamp(0.0, 1.0),
        ]);
    }
}

/// 选中信息画入肖像边上的状态区；没有选中时保留空面板。
///
/// 英雄选中时画独立英雄面板（肖像 / HP-MP 双条 / 等级 / 技能网格 / 六格背包）；
/// 生产建筑训练中画 `Training (Ns)` 进度条与队列格；二者均不复用 4×3 命令卡空槽
/// （R4.1 / R7 / R13.1 / R13.5）。
pub(super) fn draw_selection_region(
    ui: &mut Ui,
    model: &HudModel,
    texts: &Texts,
    layout: &ConsoleLayout,
    skin: HudSkinTextures,
) {
    if let Some(hero) = &model.hero_panel {
        draw_hero_panel(ui, model, hero, texts, layout, skin);
        return;
    }
    if let Some(training) = &model.training {
        draw_training_progress(ui, model, training, texts, layout, skin);
        return;
    }
    let Some(panel) = &model.selection_panel else {
        return;
    };
    let portrait = layout.rect(431.0, 309.0, 579.0, 449.0);
    let painter = ui.painter().with_clip_rect(portrait);
    painter.rect_filled(
        portrait,
        CornerRadius::same(10),
        to_color(team_color(model.team_palette.color_index(panel.owner))).gamma_multiply(0.45),
    );
    let icon = model
        .units
        .iter()
        .find(|unit| unit.id == panel.id)
        .and_then(|unit| crate::command_icons::unit_icon_key(unit.def_id))
        .and_then(|key| skin.fallback_icon(key))
        .or_else(|| match model.kinds.get(&panel.id) {
            Some(EntityKind::Peasant) if model.faction.local_race == Race::Human => {
                skin.get("icon_peasant")
            }
            Some(EntityKind::TownHall) if model.faction.local_race == Race::Human => {
                skin.get("icon_town_hall")
            }
            _ => None,
        });
    let image_size = portrait.width().min(portrait.height()) * 0.92;
    let image_rect = Rect::from_center_size(portrait.center(), vec2(image_size, image_size));
    // 底栏图集已画出肖像外框，开孔内只放肖像，不再叠第二层边框。
    paint_skin(&painter, image_rect, icon, Color32::WHITE);
    let bar = layout.rect(431.0, 457.0, 579.0, 475.0);
    let fraction = (panel.hp as f32 / panel.max_hp.max(1) as f32).clamp(0.0, 1.0);
    let filled = Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height()));
    ui.painter()
        .rect_filled(bar, CornerRadius::ZERO, SKIN_HP_BG);
    ui.painter()
        .rect_filled(filled, CornerRadius::ZERO, Color32::from_rgb(84, 196, 84));
    if fraction > 0.0 {
        paint_skin_crop(ui.painter(), filled, skin.hp_fill, fraction);
    }
    let details = layout.rect(615.0, 290.0, 1008.0, 493.0);
    let painter = ui.painter().with_clip_rect(details);
    let font_size = (layout.bottom.height() / 16.0).clamp(9.0, 20.0);
    let selected: Vec<_> = model
        .units
        .iter()
        .filter(|unit| unit.selected && unit.alive)
        .collect();
    let primary = selected.iter().copied().find(|unit| unit.id == panel.id);
    let name = primary
        .and_then(|unit| model.unit_info.name(unit.def_id))
        .map(|raw| {
            let mut chars = raw.chars();
            chars.next().map_or(String::new(), |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .unwrap_or_else(|| panel.label.to_owned());
    painter.text(
        pos2(details.center().x, details.top() + font_size * 0.2),
        egui::Align2::CENTER_TOP,
        if selected.len() > 1 {
            format!("{} x{}", name, selected.len())
        } else {
            name
        },
        egui::FontId::proportional(font_size),
        SKIN_GOLD,
    );
    let hp = primary.map_or(panel.hp, |unit| unit.hp);
    let max_hp = primary.map_or(panel.max_hp, |unit| unit.max_hp);
    let mana = primary.map_or(0, |unit| unit.mana);
    let max_mana = primary.map_or(0, |unit| unit.max_mana);
    let attack = primary.map_or(0, |unit| unit.attack);
    let armor = primary.map_or(0, |unit| unit.armor);
    let mut y = details.top() + font_size * 1.7;
    for line in [
        format!("{} {}/{}", texts.hp, hp, max_hp),
        format!("{} {}/{}", texts.mana, mana, max_mana),
        format!("{} {}   {} {}", texts.attack, attack, texts.armor, armor),
    ] {
        painter.text(
            pos2(details.center().x, y),
            egui::Align2::CENTER_TOP,
            line,
            egui::FontId::proportional(font_size * 0.78),
            SKIN_TEXT,
        );
        y += font_size * 1.12;
    }
    // 生产队列进度与剩余项数（只读派生，消除底栏中部空白）。
    if let Some(first) = model.queue.first() {
        let progress = format!(
            "{}: {:.1}s ({} items)",
            texts.queue,
            first.remaining_frames as f32 / 30.0,
            model.queue.len()
        );
        let bar = Rect::from_min_size(
            pos2(details.left() + font_size * 1.2, y + font_size * 0.3),
            vec2(details.width() - font_size * 2.4, font_size * 0.45),
        );
        painter.rect_filled(bar, CornerRadius::same(2), SKIN_DISABLED);
        let fraction =
            (0.35 + 0.45 * (1.0 - (first.remaining_frames % 30) as f32 / 30.0)).clamp(0.0, 1.0);
        painter.rect_filled(
            Rect::from_min_size(bar.min, vec2(bar.width() * fraction, bar.height())),
            CornerRadius::same(2),
            SKIN_GOLD,
        );
        painter.text(
            pos2(details.center().x, y + font_size * 0.9),
            egui::Align2::CENTER_TOP,
            progress,
            egui::FontId::proportional(font_size * 0.72),
            SKIN_TEXT,
        );
    }
}

/// 动作图标的回退映射：先查本机语义图标，再查既有 HUD 皮肤槽位。
fn command_icon(button: ButtonDef, race: Race, skin: HudSkinTextures) -> Option<egui::TextureId> {
    if let Some(key) = icon_key_for_button(&button, race)
        && let Some(id) = skin.fallback_icon(key)
    {
        return Some(id);
    }
    let slot = match button.command {
        CardCommand::MoveAim => "icon_move",
        CardCommand::AttackAim => "icon_attack",
        CardCommand::PatrolAim => "icon_patrol",
        CardCommand::Stop => "icon_stop",
        CardCommand::HoldPosition => "icon_hold",
        CardCommand::Gather if button.label == "Gather" => "icon_gather",
        CardCommand::OpenBuildMenu if race == Race::Human => "icon_build",
        CardCommand::OpenTrainMenu if race == Race::Human => "icon_footman",
        CardCommand::CancelTrain => "icon_cancel",
        CardCommand::TrainUnit { .. } if race == Race::Human => match button.label {
            "Footman" => "icon_footman",
            "Ranged" => "icon_rifleman",
            "Siege" => "icon_mortar",
            "Hero" => "icon_paladin",
            "Altar" => "icon_altar",
            "Farm" => "icon_farm",
            "Barracks" => "icon_barracks",
            "Smithy" => "icon_smithy",
            "Hall" => "icon_town_hall",
            _ => return None,
        },
        CardCommand::ShopItem { .. } => "icon_cancel",
        _ => return None,
    };
    skin.get(slot)
}

/// 命令按钮的短标签：训练 / 建造格优先从本机导出单位名派生，并限长适配格宽。
fn button_short_label(
    view: &crate::command_button_view::CommandButtonView,
    model: &HudModel,
) -> String {
    let is_generic = matches!(view.label.as_str(), "Train" | "Build");
    let raw = if is_generic && let Some(name) = model.unit_info.name(view.def_id) {
        let mut chars = name.chars();
        chars.next().map_or(String::new(), |first| {
            first.to_uppercase().collect::<String>() + chars.as_str()
        })
    } else {
        view.label.clone()
    };
    raw.chars().take(10).collect()
}

/// 直接按原目录格位绘制，第四列跨越瓦片边界也使用同一个点击矩形。
///
/// 空格位画禁用态，不复用为英雄装备栏；禁用按钮（冷却 / 资源不足 / 法力不足）
/// 显示 tooltip 但不生成命令（R13.1 / `melee-presentation-parity`）。
pub(super) fn draw_command_region(
    ui: &mut Ui,
    model: &HudModel,
    interaction: &mut HudInteraction,
    layout: &ConsoleLayout,
    skin: HudSkinTextures,
) {
    // 未注入真值视图的兼容入口（诊断 / 旧回归）：直接由 12 格定义表构造视图，
    // 保持既有槽位、热键与图标行为逐字节不变。
    let views: Vec<Option<crate::command_button_view::CommandButtonView>> =
        if model.command_buttons.iter().any(Option::is_some) {
            model.command_buttons.to_vec()
        } else {
            (0..HUD_CARD_SLOTS)
                .map(|index| {
                    model
                        .command_card
                        .as_ref()
                        .and_then(|card| card.at(index as u8))
                        .map(|button| crate::command_button_view::CommandButtonView {
                            slot: button.slot,
                            def_id: button.def_id,
                            command: button.command,
                            hotkey: (button.hotkey != ' ').then_some(button.hotkey),
                            label: button.label.to_owned(),
                            icon_path: None,
                            icon_index: None,
                            tooltip: format!("[{}] {}", button.hotkey, button.label),
                            disabled: None,
                        })
                })
                .collect()
        };
    for row in 0..HUD_CARD_ROWS {
        for column in 0..HUD_CARD_COLUMNS {
            let index = slot(column as u8, row as u8);
            let cell = layout.command_cell(column, row);
            let Some(view) = views.get(index as usize).and_then(|slot| slot.as_ref()) else {
                let p = ui.painter().with_clip_rect(cell);
                p.rect_filled(cell.shrink(1.0), CornerRadius::same(2), SKIN_DISABLED);
                p.rect_stroke(
                    cell.shrink(1.0),
                    CornerRadius::same(2),
                    Stroke::new(1.0, SKIN_BEVEL_LIGHT.gamma_multiply(0.45)),
                    StrokeKind::Inside,
                );
                continue;
            };
            let disabled = view.disabled.is_some();
            let response =
                ui.interact(cell, ui.scope_id().with(("command", index)), Sense::click());
            let color = if disabled {
                SKIN_DISABLED
            } else if response.hovered() {
                SKIN_BUTTON_ACTIVE.gamma_multiply(1.25)
            } else {
                SKIN_BUTTON_ACTIVE
            };
            ui.painter().rect_filled(cell, CornerRadius::ZERO, color);
            let painter = ui.painter().with_clip_rect(cell);
            let icon = skin.dynamic_icon(view.icon_index).or_else(|| {
                model.command_card.as_ref().and_then(|card| {
                    card.at(index)
                        .and_then(|button| command_icon(button, model.faction.local_race, skin))
                })
            });
            if let Some(icon) = icon {
                let tint = if disabled {
                    Color32::from_gray(90)
                } else if response.hovered() {
                    Color32::WHITE
                } else {
                    Color32::from_gray(235)
                };
                paint_skin(&painter, cell.shrink(2.0), Some(icon), tint);
            } else {
                // 无图标时保留可读热键与短标签，不留纯蓝空槽。
                let hotkey_size = (cell.height() * 0.30).clamp(9.0, 20.0);
                if let Some(hotkey) = view.hotkey {
                    painter.text(
                        pos2(cell.center().x, cell.top() + cell.height() * 0.36),
                        egui::Align2::CENTER_CENTER,
                        hotkey.to_ascii_uppercase(),
                        egui::FontId::proportional(hotkey_size),
                        if disabled {
                            Color32::DARK_GRAY
                        } else {
                            SKIN_GOLD
                        },
                    );
                }
                let label = button_short_label(view, model);
                painter.text(
                    pos2(cell.center().x, cell.bottom() - cell.height() * 0.16),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional((cell.height() * 0.14).clamp(7.0, 12.0)),
                    if disabled {
                        Color32::DARK_GRAY
                    } else {
                        SKIN_TEXT
                    },
                );
            }
            paint_button_border(&painter, cell, skin.button_border);
            // 禁用态（资源不足 / 冷却 / 法力不足）叠加暗色遮罩与短提示。
            if let Some(reason) = view.disabled {
                painter.rect_filled(
                    cell.shrink(2.0),
                    CornerRadius::ZERO,
                    Color32::from_black_alpha(110),
                );
                let reason_text = match reason {
                    crate::command_button_view::ButtonDisableReason::InsufficientGold => "G",
                    crate::command_button_view::ButtonDisableReason::InsufficientLumber => "L",
                    crate::command_button_view::ButtonDisableReason::InsufficientSupply => "S",
                    crate::command_button_view::ButtonDisableReason::InsufficientMana => "M",
                    crate::command_button_view::ButtonDisableReason::Cooldown(_) => "CD",
                };
                painter.text(
                    pos2(
                        cell.max.x - cell.width() * 0.14,
                        cell.bottom() - cell.height() * 0.13,
                    ),
                    egui::Align2::CENTER_CENTER,
                    reason_text,
                    egui::FontId::proportional((cell.height() * 0.14).clamp(7.0, 12.0)),
                    Color32::from_rgb(232, 104, 88),
                );
            }
            if let Some(hotkey) = view.hotkey {
                let badge = Rect::from_min_size(
                    pos2(cell.max.x - cell.width() * 0.24, cell.min.y + 1.0),
                    vec2(cell.width() * 0.22, cell.height() * 0.19),
                );
                painter.rect_filled(badge, CornerRadius::same(2), SKIN_PANEL_BG);
                painter.text(
                    badge.center(),
                    egui::Align2::CENTER_CENTER,
                    hotkey.to_ascii_uppercase(),
                    egui::FontId::proportional((cell.height() * 0.13).clamp(8.0, 12.0)),
                    SKIN_TEXT,
                );
            }
            let response = response.on_hover_text(view.tooltip.clone());
            if response.clicked() {
                log::info!(
                    target: "w3_client",
                    "command card click: slot={} def_id={} disabled={:?} scope=presentation_only",
                    index,
                    view.def_id,
                    view.disabled
                );
            }
            if response.clicked() && !disabled {
                interaction.command_slot = Some(index);
                if let Some(hotkey) = view.hotkey {
                    interaction.command_hotkey = Some(hotkey);
                }
                interaction.command_action = Some(compat_action(view.command));
            }
        }
    }
}

/// 绘制英雄面板：肖像 + HP/MP 双条 + 等级 + 技能网格 + 独立六格 Inventory。
fn draw_hero_panel(
    ui: &mut Ui,
    model: &HudModel,
    hero: &crate::hero_panel::HeroPanelView,
    texts: &Texts,
    layout: &ConsoleLayout,
    skin: HudSkinTextures,
) {
    let painter = ui.painter();
    let portrait = layout.rect(431.0, 309.0, 579.0, 449.0);
    let icon = hero
        .portrait_icon_index
        .and_then(|index| skin.dynamic_icon(Some(index)));
    // 底栏图集已画出肖像外框，开孔内只放肖像。
    paint_skin(&painter, portrait.shrink(4.0), icon, Color32::WHITE);
    let font_size = (layout.bottom.height() / 16.0).clamp(9.0, 18.0);
    let badge = pos2(portrait.max.x - 12.0, portrait.min.y + 11.0);
    painter.circle_filled(badge, 10.0, Color32::from_rgb(30, 48, 30));
    painter.text(
        badge,
        egui::Align2::CENTER_CENTER,
        hero.level.to_string(),
        egui::FontId::proportional(font_size),
        SKIN_TEXT,
    );
    let hp_bar = layout.rect(431.0, 457.0, 579.0, 475.0);
    let mana_bar = layout.rect(431.0, 479.0, 579.0, 495.0);
    draw_console_bar(
        painter,
        hp_bar,
        hero.hp as f32 / hero.max_hp.max(1) as f32,
        Color32::from_rgb(84, 196, 84),
        SKIN_HP_BG,
    );
    draw_console_bar(
        painter,
        mana_bar,
        hero.mana as f32 / hero.max_mana.max(1) as f32,
        Color32::from_rgb(72, 132, 236),
        Color32::from_rgb(20, 28, 72),
    );
    let details = layout.rect(615.0, 290.0, 1008.0, 493.0);
    let text_painter = painter.with_clip_rect(details);
    text_painter.text(
        pos2(details.min.x + 6.0, details.min.y),
        egui::Align2::LEFT_TOP,
        format!(
            "{} {} | {} {} | {} {}/{} | {} {}/{}",
            texts.hero,
            hero.hero,
            texts.level,
            hero.level,
            texts.hp,
            hero.hp,
            hero.max_hp,
            texts.mana,
            hero.mana,
            hero.max_mana
        ),
        egui::FontId::proportional(font_size),
        SKIN_TEXT,
    );
    // 技能按钮网格（最多 4 格，冷却 / 法力不足禁用态变暗）。
    let ability_top = details.min.y + font_size * 1.8;
    let cell = vec2(46.0, 46.0);
    for (index, ability) in hero.abilities.iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(
                details.min.x + 6.0 + index as f32 * (cell.x + 4.0),
                ability_top,
            ),
            cell,
        );
        let disabled = ability.disabled.is_some();
        text_painter.rect_filled(
            rect,
            CornerRadius::ZERO,
            if disabled {
                SKIN_DISABLED
            } else {
                SKIN_BUTTON_ACTIVE
            },
        );
        if let Some(icon) = skin.dynamic_icon(ability.icon_index) {
            paint_skin(
                &text_painter.with_clip_rect(rect),
                rect.shrink(2.0),
                Some(icon),
                if disabled {
                    Color32::from_gray(110)
                } else {
                    Color32::WHITE
                },
            );
        }
        let mut tip = format!("{} #{}", texts.abilities, ability.ability);
        if let Some(reason) = ability.disabled {
            tip.push_str(" - ");
            tip.push_str(&reason.label(texts));
        }
        let _ = ui
            .interact(
                rect,
                ui.scope_id().with(("hero_ability", index)),
                Sense::click(),
            )
            .on_hover_text(tip);
    }
    // 独立六格 Inventory：仅英雄面板出现，与 4×3 命令卡格位分离。
    let inv_top = ability_top + cell.y + font_size * 1.6;
    text_painter.text(
        pos2(details.min.x + 6.0, inv_top - font_size * 1.2),
        egui::Align2::LEFT_TOP,
        texts.inventory,
        egui::FontId::proportional(font_size),
        SKIN_TEXT,
    );
    for slot in &hero.inventory {
        let rect = Rect::from_min_size(
            pos2(
                details.min.x + 6.0 + slot.slot_index as f32 * (cell.x + 4.0),
                inv_top,
            ),
            cell,
        );
        text_painter.rect_filled(rect, CornerRadius::ZERO, SKIN_DISABLED);
        if let Some(icon) = skin.dynamic_icon(slot.icon_index) {
            paint_skin(
                &text_painter.with_clip_rect(rect),
                rect.shrink(2.0),
                Some(icon),
                Color32::WHITE,
            );
        }
        if slot.quantity > 1 {
            text_painter.text(
                pos2(rect.max.x - 6.0, rect.max.y - 6.0),
                egui::Align2::RIGHT_BOTTOM,
                slot.quantity.to_string(),
                egui::FontId::proportional(font_size * 0.7),
                SKIN_TEXT,
            );
        }
    }
    let _ = model;
}

/// 绘制生产建筑 `Training (Ns)` 进度条与等待队列格（只读派生）。
fn draw_training_progress(
    ui: &mut Ui,
    model: &HudModel,
    training: &crate::command_button_view::TrainingProgressView,
    texts: &Texts,
    layout: &ConsoleLayout,
    skin: HudSkinTextures,
) {
    let painter = ui.painter();
    let portrait = layout.rect(431.0, 309.0, 579.0, 449.0);
    let icon = training
        .queue
        .first()
        .and_then(|slot| skin.dynamic_icon(slot.icon_index));
    paint_skin(&painter, portrait.shrink(4.0), icon, Color32::WHITE);
    let details = layout.rect(615.0, 290.0, 1008.0, 493.0);
    let clipped = painter.with_clip_rect(details);
    let font_size = (layout.bottom.height() / 14.0).clamp(9.0, 22.0);
    clipped.text(
        pos2(details.center().x, details.top()),
        egui::Align2::CENTER_TOP,
        &training.label,
        egui::FontId::proportional(font_size),
        SKIN_TEXT,
    );
    let bar = Rect::from_min_size(
        pos2(details.min.x + 12.0, details.top() + font_size * 2.0),
        vec2(details.width() - 24.0, 10.0),
    );
    clipped.rect_filled(bar, CornerRadius::ZERO, SKIN_HP_BG);
    clipped.rect_filled(
        Rect::from_min_size(bar.min, vec2(bar.width() * training.fraction, bar.height())),
        CornerRadius::ZERO,
        SKIN_GOLD,
    );
    // 队列格：按稳定序号顺序绘制图标与序号（与只读 `production` 一致）。
    let cell = vec2(38.0, 38.0);
    let row_top = bar.max.y + 10.0;
    for (index, item) in training.queue.iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(
                details.min.x + 12.0 + index as f32 * (cell.x + 4.0),
                row_top,
            ),
            cell,
        );
        clipped.rect_filled(rect, CornerRadius::ZERO, SKIN_BUTTON_ACTIVE);
        if let Some(icon) = skin.dynamic_icon(item.icon_index) {
            paint_skin(
                &clipped.with_clip_rect(rect),
                rect.shrink(2.0),
                Some(icon),
                Color32::WHITE,
            );
        }
        clipped.text(
            pos2(rect.max.x - 4.0, rect.max.y - 4.0),
            egui::Align2::RIGHT_BOTTOM,
            (item.sequence + 1).to_string(),
            egui::FontId::proportional(font_size * 0.65),
            SKIN_TEXT,
        );
    }
    clipped.text(
        pos2(details.min.x + 12.0, row_top + cell.y + 8.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{} {} | {} {}",
            texts.queue,
            training.queue.len(),
            texts.production,
            training.current_unit_def
        ),
        egui::FontId::proportional(font_size * 0.75),
        SKIN_TEXT,
    );
    let _ = model;
}

/// 绘制一段底栏进度条（背景 + 填充）。
fn draw_console_bar(
    painter: &egui::Painter,
    rect: Rect,
    fraction: f32,
    fill: Color32,
    bg: Color32,
) {
    painter.rect_filled(rect, CornerRadius::ZERO, bg);
    let filled = Rect::from_min_size(
        rect.min,
        vec2(rect.width() * fraction.clamp(0.0, 1.0), rect.height()),
    );
    painter.rect_filled(filled, CornerRadius::ZERO, fill);
}

/// 底栏的小地图、肖像 / 状态、命令卡分区。
pub fn bottom_region_rects(width: f32, height: f32) -> [Rect; 3] {
    ConsoleLayout::new(ViewportLayout::new(width, height).bottom_rect()).regions()
}

/// 皮肤色板只读导出，供 CPU 回归核对「可用格 / 禁用格视觉可区分」。
pub fn skin_palette() -> [Color32; 3] {
    [SKIN_PANEL_BG, SKIN_BUTTON_ACTIVE, SKIN_DISABLED]
}
