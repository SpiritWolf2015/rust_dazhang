//! 静态导出角与动态只读视图共用原生 Z-up 朝向，不反写权威模拟。

use w3_core::ANGLE_SCALE;

/// 经典 Z-up 朝向的规整表示（弧度；0 指局部 +X、绕 +Z 逆时针为正）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facing(f32);

impl Facing {
    /// 静态摆放来源：本机导出的 `angle`（弧度）。
    ///
    /// `f64` 只是导出侧的几何数值，经既有冻结边界进入呈现层后以 `f32`
    /// 派生，不进权威状态 / 哈希 / 快照；非有限值退化为 0。
    pub fn from_export_radians(angle: f64) -> Self {
        Self(if angle.is_finite() { angle as f32 } else { 0.0 })
    }

    /// 动态实体来源：只读 `WorldView` 的离散角（一整圈 = `ANGLE_SCALE`）。
    pub fn from_discrete(raw: i64) -> Self {
        Self(raw as f32 / ANGLE_SCALE as f32 * std::f32::consts::TAU)
    }

    /// 由已规整的弧度构造（表现层实例位姿交给同一展开接缝时用）。
    pub fn from_radians(radians: f32) -> Self {
        Self(if radians.is_finite() { radians } else { 0.0 })
    }

    /// 规整后的经典朝向（弧度）。
    pub fn radians(self) -> f32 {
        self.0
    }
}

#[cfg(test)]
#[path = "orientation_tests.rs"]
mod tests;
