//! 小地图归一化轴与「至多一次翻转」只读判据（D2 / D4，批次 B 栅格化接缝）。
//!
//! 权威坐标、地形高度场 / 树 / 金矿、`camera_pan(seat)` 焦点与小地图归一化轴
//! 共用 WC3 X/Y 水平坐标系：`centerOffset` 由 `origin` 承担、`tileSize=128`、
//! `WORLD_SCALE=1/64`（ADR 0004:24-26，参考对照「出生点 3」「小地图 2/3」）。
//! 四层之间 MUST NOT 出现 Y 翻转；Y 翻转至多一次，只发生在把归一化轴写入
//! 屏幕 / UV 的呈现层边界（`v=1.0-v` 或 `(height-1-j)`）。
//!
//! 本模块是批次 B（`contain + 居中 pad`、`256×256` 运行时栅格化）的归一化轴
//! 接缝：只提供纯函数，不持有 `RtsMatch`、不写权威状态 / 状态哈希 / 快照，
//! 方向完全由调用方传入的地标数据推出，不硬编码翻转方向。

/// 世界单位坐标 → 归一化轴（无翻转、无平移；`world/extent + 0.5`）。
///
/// `extent` 是地形跨度（表现层参数）；`[0,1]` 钳制由 `hud::normalize_world`
/// 在喂入 `MinimapModel` 时完成，本函数只给出轴的线性口径。
pub fn normalized_axis(world: f64, extent: f32) -> f32 {
    (world / f64::from(extent.max(1.0)) + 0.5) as f32
}

/// 由两处地标（北 / 南）的归一化轴值推出写入边界是否需要一次 `v=1.0-v`。
///
/// egui 屏幕 Y 向下、UV 北朝上：北地标归一化值大于南地标时，恰需一次写入
/// 翻转把北朝上摆正；方向由输入数据推出，不预设。两点重合或非有限值
/// （判据退化）时显式返回 `None`，MUST NOT 静默假定方向。
pub fn north_up_write_flip(north_normalized: f32, south_normalized: f32) -> Option<bool> {
    let delta = north_normalized - south_normalized;
    if delta == 0.0 || !delta.is_finite() {
        return None;
    }
    Some(delta > 0.0)
}

/// 批次 B 栅格化写入行：翻转至多一次 `(height-1-j)`，否则行主序 `j`。
pub fn write_row(j: usize, height: usize, flip: bool) -> usize {
    if flip {
        height.saturating_sub(1).saturating_sub(j)
    } else {
        j
    }
}
