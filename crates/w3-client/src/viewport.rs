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
use w3_render::{Camera, SceneViewport, ScreenProjection, TerrainMesh};

use crate::camera::CameraAction;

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

    /// 内容区宽高比（逻辑点口径）；物理同源参数组由
    /// [`Self::content_viewport`] 给出，交给 `CameraAction::Resize` 与
    /// `Camera::matrix` 的 aspect MUST 只取该组的 [`ContentViewport::aspect`]。
    pub fn aspect(&self) -> f32 {
        let content = self.content_rect();
        content.width() / content.height().max(1.0)
    }

    /// 由同一布局与缩放比构造内容区的**唯一一组参数**（生产入口）。
    ///
    /// 矩形（物理像素）、`aspect`、内容区高比一次算出；投影矩阵 / 视口 /
    /// 裁剪 / 拾取全部由 [`ContentViewport`] 的方法复用，绝不出现第二套口径。
    /// 内容区比例（约 76% vs 71%）的裁决属 `[待核]` 表现层参数、须真窗口
    /// 人工拍板后写入常量，本批次只落同源构造与既有具名常量、不冻结新值。
    pub fn content_viewport(&self, pixels_per_point: f32) -> ContentViewport {
        let rect = self.content_physical(pixels_per_point);
        let full_height = (self.height * Self::scale(pixels_per_point))
            .round()
            .max(1.0);
        ContentViewport::from_parts(
            rect,
            rect[2] as f32 / rect[3].max(1) as f32,
            rect[3] as f32 / full_height,
        )
    }

    fn scale(pixels_per_point: f32) -> f32 {
        if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            pixels_per_point
        } else {
            1.0
        }
    }

    /// 内容区的物理像素矩形 `[x, y, width, height]`，供 `SceneViewport` 与
    /// `ScreenProjection::with_viewport` 共用；按缩放比换算后保证不越界。
    pub fn content_physical(&self, pixels_per_point: f32) -> [u32; 4] {
        let scale = Self::scale(pixels_per_point);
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

/// 内容区单一参数组：矩形 / `aspect` / 高比同源，投影、视口、裁剪与拾取
/// MUST 全部由这一组参数构造（规格「内容区视口比例与 aspect 同源」）。
///
/// 全部是 `u32` / `f32` 表现层几何，MUST NOT 进权威状态、FNV-1a 状态哈希
/// 或 `SNAPSHOT_VERSION` 定义的快照；`WindowEvent::Resized` 只重算这组参数
/// 与交换链，MUST NOT 触发 `step()`。比例差由视口口径吸收，MUST NOT 由眼距 /
/// 模型显示尺度 / 纹理平铺尺度等补偿量掩盖。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContentViewport {
    /// 内容区物理矩形 `[x, y, width, height]`（整窗左上角为原点）。
    rect: [u32; 4],
    /// 内容区宽高比，与 `rect` 同源。
    aspect: f32,
    /// 内容区高度占整窗高度的比例（供高比 ↔ aspect 联动判据）。
    height_ratio: f32,
}

impl ContentViewport {
    /// 显式参数构造：生产入口是 [`ViewportLayout::content_viewport`]；本方法
    /// 供零资产 CPU 回归把旧比例 / 不同源 aspect 注入**同一条生产展开路径**
    /// 做改坏验红，生产代码 MUST NOT 自行拼第二组参数。
    pub fn from_parts(rect: [u32; 4], aspect: f32, height_ratio: f32) -> Self {
        Self {
            rect,
            aspect,
            height_ratio,
        }
    }

    /// 内容区物理矩形 `[x, y, width, height]`。
    pub fn rect(&self) -> [u32; 4] {
        self.rect
    }

    /// 内容区宽高比（交给 `CameraState` 与 `Camera::matrix`）。
    pub fn aspect(&self) -> f32 {
        self.aspect
    }

    /// 内容区高度占整窗高度的比例。
    pub fn height_ratio(&self) -> f32 {
        self.height_ratio
    }

    /// 场景视口 / 裁剪矩形：与投影的 `width` / `height` / `offset` 同源。
    pub fn scene_viewport(&self) -> SceneViewport {
        let [x, y, width, height] = self.rect;
        SceneViewport {
            x,
            y,
            width,
            height,
        }
    }

    /// 唯一的 `Resize` 输入动作：宽高直接取同一内容区矩形。
    pub fn resize_action(&self) -> CameraAction {
        CameraAction::Resize(self.rect[2], self.rect[3])
    }

    /// 由同一内容区矩形构造拾取投影；矩阵取 `Camera::matrix` 的唯一公式，
    /// 框选 / 拾取不出现第二套投影口径。
    pub fn projection(&self, camera: &Camera, terrain: &TerrainMesh) -> ScreenProjection {
        let [x, y, width, height] = self.rect;
        ScreenProjection::with_viewport(
            camera,
            terrain,
            width as f32,
            height as f32,
            [x as f32, y as f32],
        )
    }
}

#[cfg(test)]
#[path = "viewport_tests.rs"]
mod tests;
