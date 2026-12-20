//! 对局 HUD 的 FDF 布局只读投影（M8 / R13.1 / R13.6 / ADR 0002 §5）。
//!
//! 前置菜单经 `MenuSkin::layout()` 消费 [`FdfLayout`]；对局 HUD 在装配期由
//! `crate::fdf_layout::load_layout` 从同一个 `fdf_dir` 配置键产出等价的只读
//! 投影，绘制期只经 [`FdfLayout::rect_for`] / [`FdfLayout::slots`] 只读查表
//! 派生 owned 矩形与槽位，复用既有 egui 底栏绘制，不新开第二套呈现管线、
//! 第二状态所有者或第二套 12 格命令卡（design D1 / D3 / D5）。
//!
//! 全部字段是纯整数归一化矩形或 egui 逻辑像素矩形的表现层值拷贝，
//! MUST NOT 反写 `RtsMatch` / 权威状态、进 FNV-1a 状态哈希、
//! `SNAPSHOT_VERSION`（当前 24）快照或 `first_difference()`；不引入
//! `HashMap` 迭代、墙钟、`f64` 权威坐标或渲染帧率（ADR 0002 / ADR 0004）。
//! 无 `fdf_dir` / FDF 非法时投影为空，HUD 中性回落既有程序化皮肤布局，
//! 由装配层以英文结构化 `key=value` 日志报告 `scope=presentation_only`
//! 与 `fallback=procedural_skin` 原因；布局变化只改只读呈现、不改模拟推进。

use std::collections::BTreeMap;

use egui::{Rect, pos2};

use crate::fdf_layout::{FdfFallback, FdfLayout, FdfRect};

/// HUD 只读布局键：`rect_for` 的查表键，属表现层结构键（不冒充原版真值）。
/// 前三项与 `HUD_SKIN_SLOTS` 的底栏瓦片同名，命中即覆盖对应分区。
pub const HUD_RECT_KEYS: [&'static str; 5] = [
    "Minimap",
    "ResourceBar",
    "bottom_tile",
    "command_tile",
    "portrait_tile",
];

/// 底栏三分区键（小地图 / 肖像 / 命令卡的稳定序）。
pub const HUD_REGION_KEYS: [&'static str; 3] = ["bottom_tile", "portrait_tile", "command_tile"];

/// 单个皮肤槽位的只读投影（槽名 + 归一化整数矩形，owned 值拷贝）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudFdfSlot {
    pub slot: &'static str,
    pub rect: FdfRect,
}

/// 一份 FDF 布局的对局 HUD 只读投影（表现层 owned 数据，无权威写句柄）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudFdfProjection {
    /// 命中的命名矩形（按 `&'static str` 键稳定序）。
    rects: BTreeMap<&'static str, FdfRect>,
    /// `FdfLayout::slots()` 的槽位值拷贝（保持既有稳定序）。
    slots: Vec<HudFdfSlot>,
    fallback: FdfFallback,
}

impl HudFdfProjection {
    /// 从只读布局投影派生；只查 `rect_for` / `slots()`，不修改布局本身。
    pub fn derive(layout: &FdfLayout) -> Self {
        let rects = HUD_RECT_KEYS
            .iter()
            .filter_map(|&key| layout.rect_for(key).map(|rect| (key, rect)))
            .collect();
        let slots = layout
            .slots()
            .iter()
            .map(|slot| HudFdfSlot {
                slot: slot.slot,
                rect: slot.rect,
            })
            .collect();
        Self {
            rects,
            slots,
            fallback: layout.fallback(),
        }
    }

    /// 按布局键只读查矩形；缺项返回 `None`，由绘制层回落程序化皮肤。
    pub fn rect_for(&self, key: &str) -> Option<FdfRect> {
        self.rects.get(key).copied()
    }

    /// 槽位投影（稳定序，owned 值拷贝）。
    pub fn slots(&self) -> &[HudFdfSlot] {
        &self.slots
    }

    /// 降级原因；`None` 表示布局源可用。
    pub fn fallback(&self) -> FdfFallback {
        self.fallback
    }

    /// 是否缺源 / 非法格式（中性回落既有程序化皮肤布局）。
    pub fn is_degraded(&self) -> bool {
        self.fallback != FdfFallback::None
    }

    /// 归一化整数矩形换算成视口逻辑像素；与 `MenuSkin::apply` 的
    /// `FdfRect::project` + 视口原点平移同一口径，纯整数 → `f32` 呈现换算。
    pub fn project(&self, viewport: Rect) -> HudFdfRects {
        let width = viewport.width().max(1.0) as u32;
        let height = viewport.height().max(1.0) as u32;
        let convert = |rect: FdfRect| {
            let projected = rect.project(width, height);
            Rect::from_min_max(
                pos2(
                    viewport.min.x + projected.x0 as f32,
                    viewport.min.y + projected.y0 as f32,
                ),
                pos2(
                    viewport.min.x + projected.x1 as f32,
                    viewport.min.y + projected.y1 as f32,
                ),
            )
        };
        HudFdfRects {
            rects: self
                .rects
                .iter()
                .map(|(&key, &rect)| (key, convert(rect)))
                .collect(),
            slots: self
                .slots
                .iter()
                .map(|slot| (slot.slot, convert(slot.rect)))
                .collect(),
        }
    }
}

/// 已投影到视口的只读矩形 / 槽位表，供 HUD 绘制层逐帧只读查表。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudFdfRects {
    rects: BTreeMap<&'static str, Rect>,
    slots: Vec<(&'static str, Rect)>,
}

impl HudFdfRects {
    /// 按布局键查视口矩形；缺项时调用方回落既有程序化皮肤。
    pub fn rect(&self, key: &str) -> Option<Rect> {
        self.rects.get(key).copied()
    }

    /// 底栏三分区矩形；三键未全部命中返回 `None`，逐项程序化兜底。
    pub fn regions(&self) -> Option<[Rect; 3]> {
        Some([
            self.rect(HUD_REGION_KEYS[0])?,
            self.rect(HUD_REGION_KEYS[1])?,
            self.rect(HUD_REGION_KEYS[2])?,
        ])
    }

    /// 槽位矩形（按 `slots()` 稳定序），供底栏贴图逐槽绘制。
    pub fn slots(&self) -> &[(&'static str, Rect)] {
        &self.slots
    }
}
