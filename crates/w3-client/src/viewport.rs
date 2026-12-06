//! 内容区视区布局（纯表现层几何，p24 组 2 / design D3）。
//!
//! 经典构图是「底部固定面板 + 顶部细资源条 + 完整宽度 3D 内容区」。本模块
//! 把布局收敛为单一真值源：HUD 用它确定面板高度与底栏三分区，宿主用它
//! 推导内容区 `aspect`、`GpuContext` 的场景视口与 `ScreenProjection` 的视区
//! 偏移，避免「渲染用一套宽高、拾取用另一套」的历史错位。
//!
//! 所有字段都是 `f32` / `u32` 表现层几何，MUST NOT 反写 `RtsMatch`、进入
//! FNV-1a 状态哈希或 `SNAPSHOT_VERSION` 快照（ADR 0002）。窗口尺寸变化只
//! 重算本结构与交换链，MUST NOT 触发 `step()`。

use egui::{Rect, pos2, vec2};

/// 底部固定面板占整窗高度的比例（规格门拍板 25%）。
pub const BOTTOM_PANEL_RATIO: f32 = 0.25;
/// 顶部细资源条占整窗高度的比例。
pub const TOP_BAR_RATIO: f32 = 0.04;
/// 底栏分区数量：小地图 / 命令卡 / 肖像。
pub const BOTTOM_COLUMN_COUNT: usize = 3;
/// 经典左侧全高浮窗的宽度比例，仅作为「不被浮窗覆盖」判据的反例锚。
pub const LEGACY_SIDE_WINDOW_RATIO: f32 = 0.25;

/// 单一逻辑尺寸下的视区布局；坐标原点为整窗左上角，单位为 egui 逻辑点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportLayout {
    width: f32,
    height: f32,
    /// 无窗口 / GPU 的 CPU 回归路径没有 HUD 面板，内容区等于整窗。
    hud_enabled: bool,
}

impl ViewportLayout {
    /// 由逻辑尺寸构造真实窗口布局（有顶栏 / 底栏）。
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: width.max(1.0),
            height: height.max(1.0),
            hud_enabled: true,
        }
    }

    /// 由物理像素尺寸与缩放比构造真实窗口布局。
    pub fn from_physical(width: u32, height: u32, pixels_per_point: f32) -> Self {
        let scale = if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            pixels_per_point
        } else {
            1.0
        };
        Self::new(width as f32 / scale, height as f32 / scale)
    }

    /// 无 HUD 的整窗内容区布局，供无窗口 / GPU 的 CPU 回归使用。
    pub fn full(width: f32, height: f32) -> Self {
        Self {
            width: width.max(1.0),
            height: height.max(1.0),
            hud_enabled: false,
        }
    }

    /// 逻辑尺寸。
    pub fn size(&self) -> [f32; 2] {
        [self.width, self.height]
    }

    /// 顶部细资源条高度（逻辑点）。
    pub fn top_bar_height(&self) -> f32 {
        if self.hud_enabled {
            (self.height * TOP_BAR_RATIO).min(self.height * 0.5)
        } else {
            0.0
        }
    }

    /// 底部固定面板高度（逻辑点）。
    pub fn bottom_panel_height(&self) -> f32 {
        if self.hud_enabled {
            (self.height * BOTTOM_PANEL_RATIO).min(self.height * 0.5)
        } else {
            0.0
        }
    }

    /// 顶部细资源条矩形。
    pub fn top_rect(&self) -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(self.width, self.top_bar_height()))
    }

    /// 3D 内容区矩形：整窗扣除顶栏与底栏，宽度始终等于整窗宽度。
    pub fn content_rect(&self) -> Rect {
        let top = self.top_bar_height();
        Rect::from_min_size(
            pos2(0.0, top),
            vec2(
                self.width,
                (self.height - top - self.bottom_panel_height()).max(1.0),
            ),
        )
    }

    /// 底部固定面板矩形。
    pub fn bottom_rect(&self) -> Rect {
        let bottom = self.bottom_panel_height();
        Rect::from_min_size(pos2(0.0, self.height - bottom), vec2(self.width, bottom))
    }

    /// 底栏三分区：小地图 / 命令卡 / 肖像，等宽且全部位于底栏内。
    pub fn bottom_columns(&self) -> [Rect; BOTTOM_COLUMN_COUNT] {
        let bottom = self.bottom_rect();
        let column = bottom.width() / BOTTOM_COLUMN_COUNT as f32;
        std::array::from_fn(|index| {
            Rect::from_min_size(
                pos2(bottom.min.x + column * index as f32, bottom.min.y),
                vec2(column, bottom.height()),
            )
        })
    }

    /// 物理鼠标坐标是否位于实际场景视口（不包含顶栏或底栏）。
    pub(crate) fn contains_scene_pointer(&self, point: [f64; 2], scale: f32) -> bool {
        let [x, y, width, height] = self.content_physical(scale).map(f64::from);
        point[0] >= x && point[0] < x + width && point[1] >= y && point[1] < y + height
    }

    /// 内容区宽高比：交给 `CameraAction::Resize` 与 `Camera::matrix`。
    pub fn aspect(&self) -> f32 {
        let content = self.content_rect();
        content.width() / content.height().max(1.0)
    }

    /// 内容区的物理像素矩形 `[x, y, width, height]`，供 `SceneViewport` 与
    /// `ScreenProjection::with_viewport` 共用；按缩放比换算后保证不越界。
    pub fn content_physical(&self, pixels_per_point: f32) -> [u32; 4] {
        let scale = if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            pixels_per_point
        } else {
            1.0
        };
        let physical = |value: f32| (value * scale).round().max(0.0) as u32;
        let full_height = physical(self.height);
        let top = physical(self.top_bar_height()).min(full_height);
        let bottom = physical(self.bottom_panel_height()).min(full_height - top);
        [
            0,
            top,
            physical(self.width),
            (full_height - top - bottom).max(1),
        ]
    }
}

#[cfg(test)]
#[path = "viewport_tests.rs"]
mod tests;
