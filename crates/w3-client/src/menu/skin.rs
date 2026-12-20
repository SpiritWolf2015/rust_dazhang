//! 前置菜单经典皮肤：本机导出 UI PNG + FDF 布局投影的表现层只读派生
//! （M8 / 2.1 / 2.2 / R13.1 / R13.6 / 设计 D3 / D5）。
//!
//! 复用既有 `winit + egui-wgpu` overlay 宿主与只读 `MenuState` → `MenuAction`
//! 链路，MUST NOT 新写窗口宿主 / 第二套呈现管线 / 命令来源标记；只在同一个
//! egui `Ui` 上替换控件外观与背景贴图，选族 / 颜色 / 队伍 / 血量百分比 /
//! 地图选项字段原样不动。皮肤资源运行时读本机 `local_data/`、MUST NOT 入库，
//! 全部为纯表现层数据，MUST NOT 进权威状态 / FNV-1a 状态哈希 /
//! `SNAPSHOT_VERSION`（当前 24）快照 / `first_difference()`（ADR 0002 §5）。
//!
//! 单张贴图缺失 / 解码失败只降级该槽、其余槽继续加载，英文结构化日志含
//! 槽位与 `scope=presentation_only`；缺配置键 / 非法 FDF 由
//! [`crate::fdf_layout::load_layout`] 显式降级到既有程序化皮肤布局。

use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, pos2};

use crate::fdf_layout::FdfLayout;
use crate::hud::HudSkinTextures;
use crate::real_map::{HUD_SKIN_SLOTS, HudSkinImages, RealMapPaths, load_hud_skin_images};

/// 经典皮肤调色板（与程序化底栏同色系，纯表现层参数）。
const SKIN_BG: Color32 = Color32::from_rgb(28, 24, 20);
const SKIN_INACTIVE: Color32 = Color32::from_rgb(52, 43, 32);
const SKIN_ACTIVE: Color32 = Color32::from_rgb(96, 78, 48);
const SKIN_TEXT: Color32 = Color32::from_rgb(232, 216, 176);
const SKIN_BEVEL: Color32 = Color32::from_rgb(112, 92, 62);

/// 整幅贴图的 UV。
fn full_uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

/// 只读皮肤投影：CPU 图像 → egui 纹理 id 集合 + FDF 布局矩形。
pub struct MenuSkin {
    /// 纹理句柄必须保活到窗口结束，否则 egui 释放对应 id。
    handles: Vec<egui::TextureHandle>,
    textures: HudSkinTextures,
    /// 待上传的 CPU 图像（上传一次后取走）。
    images: Option<HudSkinImages>,
    layout: FdfLayout,
}

impl MenuSkin {
    /// 无皮肤基线：空贴图集合 + 显式降级布局，不改变 egui 默认控件外观。
    pub fn degraded() -> Self {
        Self {
            handles: Vec::new(),
            textures: HudSkinTextures::default(),
            images: None,
            layout: FdfLayout::degraded("default_widgets"),
        }
    }

    /// CPU 装配（测试与合成数据用，不读本机资产）。
    pub fn from_parts(images: HudSkinImages, layout: FdfLayout) -> Self {
        Self {
            handles: Vec::new(),
            textures: HudSkinTextures::default(),
            images: Some(images),
            layout,
        }
    }

    /// 从 gitignored 本机配置的可选目录装配；缺项逐项显式降级。
    pub fn load(paths: Option<&RealMapPaths>) -> Self {
        let Some(paths) = paths else {
            log::warn!(
                target: "w3_client",
                "menu skin unavailable: reason=missing_config key=config.toml scope=presentation_only fallback=default_widgets"
            );
            return Self::degraded();
        };
        let layout = crate::fdf_layout::load_layout(paths.fdf_dir.as_deref());
        let images = match paths.ui_texture_dir.as_deref() {
            Some(dir) => load_hud_skin_images(dir),
            None => {
                log::warn!(
                    target: "w3_client",
                    "menu skin unavailable: reason=missing_config_key key=ui_texture_dir scope=presentation_only fallback=default_widgets"
                );
                HudSkinImages::default()
            }
        };
        log::info!(
            target: "w3_client",
            "menu skin assembled: loaded={} total={} scope=presentation_only",
            images.len(),
            HUD_SKIN_SLOTS.len()
        );
        Self::from_parts(images, layout)
    }

    /// 已登记槽位数量（纯诊断，表现层只读）。
    pub fn loaded_slots(&self) -> usize {
        self.textures.len()
    }

    pub fn textures(&self) -> HudSkinTextures {
        self.textures
    }

    pub fn layout(&self) -> &FdfLayout {
        &self.layout
    }

    /// 逐槽把 CPU 图像上传成 egui 纹理（复用既有 `Context::load_texture`
    /// 接缝，不新开 GPU 管线）；单槽非法只跳过该槽。
    pub fn upload(&mut self, ctx: &egui::Context) {
        let Some(images) = self.images.take() else {
            return;
        };
        for (slot, image) in images.into_entries() {
            let (width, height) = (image.width as usize, image.height as usize);
            let expected = match width.checked_mul(height).and_then(|n| n.checked_mul(4)) {
                Some(expected) => expected,
                None => {
                    log::warn!(
                        target: "w3_client",
                        "menu skin slot unavailable: slot={} reason=size_overflow scope=presentation_only fallback=default_widgets",
                        slot
                    );
                    continue;
                }
            };
            if width == 0 || height == 0 || image.pixels.len() != expected {
                log::warn!(
                    target: "w3_client",
                    "menu skin slot unavailable: slot={} reason=invalid_rgba_dimensions scope=presentation_only fallback=default_widgets",
                    slot
                );
                continue;
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([width, height], &image.pixels);
            let handle = ctx.load_texture(
                format!("w3_client_menu_skin_{slot}"),
                color,
                Default::default(),
            );
            let id = handle.id();
            if !self.textures.set(slot, id) {
                log::warn!(
                    target: "w3_client",
                    "menu skin slot unavailable: slot={} reason=unknown_slot scope=presentation_only fallback=default_widgets",
                    slot
                );
                continue;
            }
            self.handles.push(handle);
        }
    }

    /// 替换 egui 默认控件外观并绘制只读贴图投影；不产出 / 拦截任何动作。
    pub fn apply(&self, ui: &mut egui::Ui) {
        if self.textures.is_empty() && self.layout.is_degraded() {
            return;
        }
        let mut visuals = ui.style().visuals.clone();
        visuals.widgets.noninteractive.bg_fill = SKIN_BG;
        visuals.widgets.inactive.bg_fill = SKIN_INACTIVE;
        visuals.widgets.hovered.bg_fill = SKIN_ACTIVE;
        visuals.widgets.active.bg_fill = SKIN_ACTIVE;
        visuals.widgets.noninteractive.fg_stroke.color = SKIN_BEVEL;
        visuals.override_text_color = Some(SKIN_TEXT);
        ui.ctx().set_visuals(visuals);
        let viewport = ui.ctx().viewport_rect();
        let painter = ui.painter();
        if let Some(id) = self.textures.get("bottom_tile") {
            painter.image(id, viewport, full_uv(), Color32::from_white_alpha(220));
        }
        let width = viewport.width().max(1.0) as u32;
        let height = viewport.height().max(1.0) as u32;
        for slot in self.layout.slots() {
            let rect = slot.rect.project(width, height);
            // `project` 已把归一化整数矩形换算成视口像素整数，直接平移到视口原点。
            let target = Rect::from_min_max(
                pos2(
                    viewport.min.x + rect.x0 as f32,
                    viewport.min.y + rect.y0 as f32,
                ),
                pos2(
                    viewport.min.x + rect.x1 as f32,
                    viewport.min.y + rect.y1 as f32,
                ),
            );
            if let Some(id) = self.textures.get(slot.slot) {
                painter.image(id, target, full_uv(), Color32::WHITE);
            } else {
                painter.rect_stroke(
                    target,
                    CornerRadius::ZERO,
                    Stroke::new(1.0, SKIN_BEVEL),
                    StrokeKind::Inside,
                );
            }
        }
    }
}
