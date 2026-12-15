//! 朝向来源与 Z-up→Y-up 手性约定的单一接缝（表现层只读派生）。
//!
//! 经典链是 Z-up：绕 +Z、0 指局部 +X、逆时针为正；本项目呈现是 Y-up，
//! `gltf_to_world` 把 glTF 局部顶点按 `yaw` 绕 Y 转到世界。静态摆放（主城 /
//! 树 / 金矿，导出 `angle` 弧度）与动态实体（只读视图离散 `facing`）MUST 经
//! 同一个 [`Facing`] 与同一个 [`presentation_yaw`] 接缝进入呈现，不允许两条
//! 链各自取符号 / 各自烘焙。
//!
//! Z-up→Y-up 的 yaw 符号两支候选一律 `[待核]`：保手性旋转 `(x,z,-y)` 给
//! `yaw=+rad(facing)`、含反射 `(x,z,y)` 给 `yaw=-rad(facing)`（det=-1 是坐标
//! 系约定，MUST NOT 当可调补偿量掩盖）。取哪支须本项目两套来源实测裁决，
//! 裁决前生产入口不选定任一支、不把符号冻结进常量 / 规格；本模块只把两支
//! 候选列出供 A-B 实测与 CPU 回归枚举。
//!
//! 全部是 `f32` / `f64` 表现层几何，MUST NOT 反写 `RtsMatch`、进入 FNV-1a
//! 状态哈希、`SNAPSHOT_VERSION` 定义的快照或 `first_difference()`（ADR 0002）。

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

/// Z-up→Y-up 的两支 yaw 符号候选，均 `[待核]`、须本项目两套来源实测裁决。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YawSignCandidate {
    /// 保手性旋转 `(x,z,-y)`：det=+1，`yaw=+rad(facing)`。
    OrientationPreserving,
    /// 含反射 `(x,z,y)`：det=-1，`yaw=-rad(facing)`。
    Reflected,
}

impl YawSignCandidate {
    /// 候选的 yaw 符号（仅由手性给出，不是可调补偿量）。
    pub fn yaw_sign(self) -> f32 {
        match self {
            Self::OrientationPreserving => 1.0,
            Self::Reflected => -1.0,
        }
    }

    /// 候选的坐标系变换行列式：只有 +1 / -1 两种，MUST NOT 当参数微调。
    pub fn determinant(self) -> i32 {
        match self {
            Self::OrientationPreserving => 1,
            Self::Reflected => -1,
        }
    }

    /// 候选下的表现层 yaw（供两套来源 A-B 实测，不用于生产入口）。
    pub fn yaw(self, facing: Facing) -> f32 {
        facing.radians() * self.yaw_sign()
    }
}

/// 两支候选表：仅供实测 A-B / CPU 回归枚举，生产入口不从中选定一支冻结。
pub const YAW_SIGN_CANDIDATES: [YawSignCandidate; 2] = [
    YawSignCandidate::OrientationPreserving,
    YawSignCandidate::Reflected,
];

/// 朝向缺陷态（测试内经生产展开路径注入；生产入口恒为 `None`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FacingDefectMode {
    /// 正式态：两支由同一 `Facing` 与同一未裁决口径恒等展开。
    #[default]
    None,
    /// 缺陷态①：动态链取与静态链相反的 yaw 符号。
    OppositeYawSign,
    /// 缺陷态②：把 det=-1 的反射当作可调补偿量注入 yaw。
    ReflectionAsCompensation,
}

/// 朝向 → 表现层 yaw 的唯一接缝；两支呈现 MUST 用同一 `Facing` 与同一
/// `mode` 调用，不得各自取符号。
///
/// 正式态保持既有恒等展开（`yaw=rad(facing)`），即**未选定**两支候选中的
/// 任一支；两支的取舍仍是 `[待核]`、不在本函数或常量里冻结。缺陷态只供
/// CPU 回归把旧口径注入同一生产展开路径做改坏验红，生产入口恒传 `None`。
pub fn presentation_yaw(facing: Facing, mode: FacingDefectMode) -> f32 {
    match mode {
        FacingDefectMode::None => facing.radians(),
        FacingDefectMode::OppositeYawSign => -facing.radians(),
        // 反射是坐标约定；把它当连续补偿量只会把符号错误藏进参数。
        FacingDefectMode::ReflectionAsCompensation => facing.radians() * 1.05,
    }
}

#[cfg(test)]
#[path = "orientation_tests.rs"]
mod tests;
