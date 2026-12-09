//! 导出地图两个初始 `sloc` 的单源派生（D1 / ADR 0004）。
//!
//! 联机路径与单机 `melee` 夹具路径共用同一份装配口径：联机路径以本机合法
//! 导出 `ParsedMap` 的两个 `sloc` 为真值源，经 [`project_sloc`] 的既有冻结
//! 边界 `w3_app::freeze_f64` 与 `/64` 整数投影（与 `real_map::WORLD_SCALE
//! =1/64` 同源）派生两席主城落点与一次性开局镜头焦点；零资产合成夹具不能读
//! 导出文件，改由 [`EI_SLOC_WORLD`] 编译期常量锚定**同一对 `sloc` 的同一投影**
//! （见 `axis_alignment_tests.rs` 的同源断言），MUST NOT 再出现 `(-74,38)`
//! / `OPENING_PAN=[-67,47]` 那套「天然无树空地」硬编码偏移口径。
//!
//! 四层同轴（权威坐标 ↔ 地形 / 树 / 金矿 ↔ 相机 ↔ 小地图归一化轴）由
//! `axis_alignment_tests.rs` 锁定：WC3 X/Y 水平坐标系、`centerOffset` 由
//! `origin` 承担、`tileSize=128` / `WORLD_SCALE=1/64`，Y 翻转至多一次且只在
//! 小地图写入 / UV 的呈现层边界。本模块全部为装配层 / 表现层只读派生，
//! 不新增权威状态字段、不进 FNV-1a 状态哈希或 `SNAPSHOT_VERSION`（19）快照。

use w3_core::SimFixed;

use super::lan_start::{COORDINATE_DIVISOR, WORKER_OFFSETS};

/// 本机导出 `units.yaml` 两个 `sloc` 的冻结 WC3 X/Y（合成夹具锚，非读资产）。
/// 只作编译期常量：联机路径的真值源始终是 `ParsedMap.units` 的 `sloc`。
pub const EI_SLOC_EXPORT: [(f64, f64); 2] = [(-5184.0, 2944.0), (4672.0, 2944.0)];

/// 同一对 `sloc` 的静态世界整数投影（世界单位）。
///
/// `-5184/64 = -81`、`2944/64 = 46`、`4672/64 = 73`：与
/// `freeze_f64(v).raw() / COORDINATE_DIVISOR / SCALE` 逐项一致，由
/// `axis_alignment_tests.rs` 的 `SeatPlan::from_map` 同源断言锁定。
pub const EI_SLOC_WORLD: [(i64, i64); 2] = [(-81, 46), (73, 46)];

/// 由导出 `sloc` 的 WC3 X/Y 经既有冻结边界与整数投影给出静态世界 Q47.16 raw。
///
/// `f64` 原样 1:1 冻结、不平移（ADR 0004 §1-3）；`/64` 只作装配层呈现对齐
/// 投影，与 `WORLD_SCALE=1/64` 同源，MUST NOT 新增浮点到权威状态的路径。
/// 失败以英文 `key=value` 显式返回，不静默降级。
pub fn project_sloc(x: f64, y: f64) -> Result<(SimFixed, SimFixed), String> {
    let frozen_x =
        w3_app::freeze_f64(x).map_err(|error| format!("reason=invalid_start_x error={error}"))?;
    let frozen_y =
        w3_app::freeze_f64(y).map_err(|error| format!("reason=invalid_start_y error={error}"))?;
    Ok((
        SimFixed::from_raw(frozen_x.raw() / COORDINATE_DIVISOR),
        SimFixed::from_raw(frozen_y.raw() / COORDINATE_DIVISOR),
    ))
}

/// 本地席位一次性开局镜头焦点（表现层 `f32` 世界单位），由同一 `sloc` 落点
/// 单源派生；镜头参数 MUST NOT 进权威状态 / 哈希 / 快照（R10.5 / ADR 0002）。
///
/// `sloc` 落点即焦点基准，再加**取景 pad**：取自 `WORKER_OFFSETS`（同一冻结
/// 开局农民偏移）按 `COORDINATE_DIVISOR` 投影后的簇中心，使一屏同时纳入主城
/// 与农民簇（参考对照「出生点 4」相机开局取景由主城世界坐标单源派生）。pad
/// 只作用于表现层取景，MUST NOT 反写权威坐标、不引入第二套落点坐标系。
pub const fn opening_pan() -> [f32; 2] {
    let mut sum_x = 0i64;
    let mut sum_y = 0i64;
    let mut index = 0;
    while index < WORKER_OFFSETS.len() {
        sum_x += WORKER_OFFSETS[index].0;
        sum_y += WORKER_OFFSETS[index].1;
        index += 1;
    }
    let count = WORKER_OFFSETS.len() as i64;
    // 农民簇偏移中心经 `/64` 投影后的一半作为取景 pad（纯表现层参数）。
    let pad_x = sum_x / count / COORDINATE_DIVISOR / 2;
    let pad_y = sum_y / count / COORDINATE_DIVISOR / 2;
    [
        (EI_SLOC_WORLD[0].0 + pad_x) as f32,
        (EI_SLOC_WORLD[0].1 + pad_y) as f32,
    ]
}

/// 席位序 → `sloc` 静态世界落点（编译期常量，合成夹具共用口径）。
pub const fn start_world(seat_index: usize) -> (i64, i64) {
    EI_SLOC_WORLD[seat_index]
}
