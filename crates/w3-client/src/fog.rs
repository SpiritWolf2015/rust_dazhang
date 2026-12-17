//! 战争迷雾：表现层本地只读派生（P8.5e / R10.1 / R10.5 / §0.3 T3 / ADR 0002 §5）。
//!
//! 本模块是**表现层专属**，MUST NOT 进入 `w3-core` 权威状态、FNV-1a 状态哈希、
//! `SNAPSHOT_VERSION`（当前 20）定义的快照或 `first_difference()`。唯一的权威写入者
//! 仍是 `RtsMatch`；迷雾网格 / 当前可见 / 已探索层 / 雾遮罩全部是
//! [`FogGrid`] 内的表现层本地跨帧累积状态，每个本地视角一份（design D5）。
//!
//! 派生输入固定为：只读 `WorldView`（`tick` / `entities` 的 `x` / `y` /
//! `owner` / `alive`）+ 事实事件拷贝 + 只读 `Snapshot`（`creep_camps` /
//! `item_shop` / `defs`）+ 装配期 `entity_defs`。派生全程使用 `i64` / `i128`
//! 整数运算，MUST NOT 读取墙钟 / `SystemTime` / `Instant` / 渲染帧率 /
//! `HashMap` 迭代顺序 / `f64` / 表现层独立随机源；昼夜相位只由整数帧号
//! `tick % (day_frames + night_frames)` 派生（R10.1 / R10.2）。
//!
//! 视野半径昼 / 夜、昼夜时长、格子分辨率、视野阻挡、隐身触发 / 反隐半径、
//! 雾遮罩不透明度全部为**表现层合成原创编译期整数常量 `[待核]`**（B 类）。
//! 它们 MUST NOT 进 `w3-core::FrozenDefinitions` / `UnitDef` /
//! `compute_defs_hash` / `defs_hash` / `content_hash`：否则定义层内容变化会
//! 改变 golden hash 基线，与 P8.5e 当时「保持 7 不 bump」决策自相矛盾（design D3 / Q6；
//! P9 已按 Q2 / Q3 拍板 bump 8、P11 已按 Q5 拍板三者同步 bump 9，两次均按当期
//! 版本重取 golden hash 基线；本行属历史沿革叙述，按先例保留并加夹注）。
//! 数值不含任何 MPQ 派生数据 / 真实导出 JSON / PNG / GLB / Warsmash
//! `GRID_STEP` / `PATHING_RATIO` / `DYING_UNIT_VISION_RADIUS`、godot 网页值
//! 或 `melee.jui` JASS UI 帧定义值；不读 `config.toml`、零文件 IO（ADR 0001 / §14）。
//!
//! 参考项目对照（design.md「## 参考项目对照」，只读语义、零代码复制）：
//! 三态 / 单调累积 / 每帧降级重算借 Warsmash `CFogState` 与
//! `CPlayerFogOfWar` 语义（AGPLv3，仅语义）；小地图点「喂入前过滤」借
//! godot `SHARED_MINIMAP.md`（MIT，仅结构）；「派生缓存不进快照、恢复后重建」
//! 借 `rts_kernel_cs` `FRAMEWORK.md` / `MOVEMENT.md`（MIT，仅语义）。
//! `vera20k` 把 fog 进状态哈希 / 快照 / `first_difference()` 是**对照差异、
//! 明确不借鉴**（R10.5 / §0.3 T3）。

use std::collections::{BTreeMap, BTreeSet};

use w3_core::{DefId, Event, SCALE, Snapshot, WorldView, shop_fixture_id};

// ---------------------------------------------------------------------------
// 表现层合成原创编译期整数常量 `[待核]`（B 类，MUST NOT 进 FrozenDefinitions）
// ---------------------------------------------------------------------------

/// 迷雾网格每边格数 `[待核]`；合成原创整数，非任何参考项目数值。
pub const FOG_GRID_SIDE: usize = 64;

/// 每个迷雾格覆盖的世界跨度（Q47.16 raw）`[待核]`；合成原创整数。
pub const FOG_CELL_SPAN_RAW: i64 = 4 * SCALE;

/// 网格世界半跨度（Q47.16 raw）；由格子数与格跨度纯整数派生，居中于世界原点。
pub const FOG_HALF_EXTENT_RAW: i64 = (FOG_GRID_SIDE as i64) * FOG_CELL_SPAN_RAW / 2;

/// 昼间视野半径（Q47.16 raw）`[待核]`；合成原创整数，非权威 / 导出事实。
///
/// 16 世界单位由真窗口根因反推：本席主城 `(-81,46)` 与起始金矿
/// `(-88,56)` 相距 `sqrt(149)≈12.2` 世界单位，旧值 12 恰在揭示圈外；
/// 揭示按格中心判定，起始矿所在格中心与主城相距 `sqrt(169)=13` 世界
/// 单位，故取 16 留格半跨度余量。数值只属表现层合成编译期常量，
/// 不含 Warsmash `GRID_STEP` / `PATHING_RATIO` 等 MPQ 派生或导出数值，
/// MUST NOT 进权威状态 / 状态哈希 / 快照（R10.1 / R10.5 / ADR 0002）。
pub const FOG_SIGHT_DAY_RAW: i64 = 16 * SCALE;

/// 夜间视野半径（Q47.16 raw）`[待核]`；合成原创整数，昼值更大（R10.1 / R10.2）。
pub const FOG_SIGHT_NIGHT_RAW: i64 = 7 * SCALE;

/// 飞行单位视野半径（Q47.16 raw）`[待核]`；飞行视野不受地形限制（R5.6）。
pub const FOG_SIGHT_FLYING_RAW: i64 = 16 * SCALE;

/// 昼时长（整数逻辑帧）`[待核]`；参考既有冻结昼夜常量的量级、非权威复制。
pub const FOG_DAY_FRAMES: u64 = 600;

/// 夜时长（整数逻辑帧）`[待核]`；与昼时长合成同一周期，纯整数帧派生。
pub const FOG_NIGHT_FRAMES: u64 = 480;

/// MASKED 格雾遮罩不透明度（0..255）`[待核]`；合成原创整数。
pub const FOG_OVERLAY_OPACITY_MASKED: u8 = 224;

/// FOGGED 格雾遮罩不透明度（0..255）`[待核]`；合成原创整数。
pub const FOG_OVERLAY_OPACITY_FOGGED: u8 = 128;

/// VISIBLE 格雾遮罩不透明度 `[待核]`；完全透明、不遮挡地形底图。
pub const FOG_OVERLAY_OPACITY_VISIBLE: u8 = 0;

/// 视野阻挡半径 `[待核]`：至今未接线到任何玩法行为。
///
/// 仍只登记为表现层合成原创编译期整数常量，MUST NOT 进 `FrozenDefinitions`；
/// R5.6 视野阻挡作为玩法行为不在本期闭环内（design「## 范围边界」/ Q2），
/// 不实现、不静默窄化。R10.4 隐身反隐 / S3 暗夜夜间隐身 / R8.4 野怪睡眠的
/// **核心结算**由 `FactionMechanicsState` 承担，**表现层可见性消费**已于
/// 2026-11-29 接线进 `FogGrid::observe()`（只读 `detected`），但本半径不参与
/// 该派生：隐身是否生效 / 是否被反隐揭示一律以核心权威判定为准，表现层
/// MUST NOT 自算半径形成第二套口径（R10.5 / §0.3 T3）。
pub const FOG_VISION_BLOCK_RADIUS_RAW: i64 = 5 * SCALE;

/// 隐身触发半径 `[待核]`：表现层不接线，触发由核心结算进 `cloaked`。
pub const FOG_STEALTH_TRIGGER_RADIUS_RAW: i64 = 3 * SCALE;

/// 反隐半径 `[待核]`：表现层不接线，揭示由核心结算进 `detected`。
pub const FOG_DETECT_RADIUS_RAW: i64 = 9 * SCALE;

/// 合成飞行类别 `DefId` 集合 `[待核]`（表现层专用，非经典 rawcode / 权威定义）。
///
/// 只读视图 `EntityView` 没有 `def_id` / `is_flying`（Q5 不扩展投影字段），
/// 故飞行分类走装配期 `entity_defs` 查表 + 表现层合成常量；查不到的运行时
/// 动态实体按地面视野处理（Q5 已知限制：`entity_defs` 只覆盖 frame-0 实体）。
pub const FOG_FLYING_DEF_IDS: &[DefId] = &[97_001, 97_002];

// ---------------------------------------------------------------------------
// 三态网格
// ---------------------------------------------------------------------------

/// 迷雾格三态：未探索 MASKED / 已探索 FOGGED / 当前可见 VISIBLE（R10.1）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FogCell {
    /// 从未进入过视野；地形与实体均不可呈现。
    #[default]
    Masked,
    /// 曾进入过视野、当前不在视野；地形底图保留，敌方变化不可见。
    Fogged,
    /// 当前在己方存活单位视野内；地形与实体按本帧只读视图呈现。
    Visible,
}

impl FogCell {
    /// 稳定单字节编码，供只读投影 / 断言使用，不依赖枚举内存布局。
    pub const fn code(self) -> u8 {
        match self {
            Self::Masked => 0,
            Self::Fogged => 1,
            Self::Visible => 2,
        }
    }

    /// 是否当前可见（R10.1）；小地图单位点过滤的唯一可见性判据。
    pub const fn is_visible(self) -> bool {
        matches!(self, Self::Visible)
    }

    /// 是否「已探索但当前不可见」（FOGGED）；冻结上一已知态用（R10.1）。
    pub const fn is_fogged(self) -> bool {
        matches!(self, Self::Fogged)
    }

    /// 是否已探索（FOGGED / VISIBLE）；单调累积，MUST NOT 回退为 MASKED。
    pub const fn is_explored(self) -> bool {
        !matches!(self, Self::Masked)
    }
}

/// 昼夜相位（R10.2）；只由整数帧号派生，与墙钟 / 太阳时无关。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FogPhase {
    /// 昼：使用 [`FOG_SIGHT_DAY_RAW`]。
    #[default]
    Day,
    /// 夜：使用 [`FOG_SIGHT_NIGHT_RAW`]。
    Night,
}

impl FogPhase {
    /// 是否白昼。
    pub const fn is_day(self) -> bool {
        matches!(self, Self::Day)
    }

    /// 稳定单字节编码。
    pub const fn code(self) -> u8 {
        match self {
            Self::Day => 0,
            Self::Night => 1,
        }
    }
}

/// 由整数帧号纯派生的昼夜相位：`phase = tick % (day_frames + night_frames)`。
pub const fn day_phase(tick: u64) -> FogPhase {
    if tick % (FOG_DAY_FRAMES + FOG_NIGHT_FRAMES) < FOG_DAY_FRAMES {
        FogPhase::Day
    } else {
        FogPhase::Night
    }
}

/// 视野半径数据驱动：昼 / 夜两值合成常量；飞行单位不受地形限制（R5.6）。
///
/// 本期最小闭环不实现任何地形遮挡（R5.6 视野阻挡作为玩法行为属 Q2 范围外），
/// 因此飞行类别只切换到 [`FOG_SIGHT_FLYING_RAW`]、天然不受地形裁切；
/// 地面单位按昼夜相位取对应半径。纯整数、无 `f64`、无独立随机源。
pub const fn sight_radius_raw(phase: FogPhase, flying: bool) -> i64 {
    if flying {
        FOG_SIGHT_FLYING_RAW
    } else if phase.is_day() {
        FOG_SIGHT_DAY_RAW
    } else {
        FOG_SIGHT_NIGHT_RAW
    }
}

/// 三态网格计数（只读投影用，owned 值拷贝）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FogCounts {
    pub masked: usize,
    pub fogged: usize,
    pub visible: usize,
    /// 已探索格数（FOGGED + VISIBLE），单调不减。
    pub explored: usize,
}

/// 只读 Snapshot 查表得到的中立实体类别（P8.5c / P8.5d 交接，R8.1 / R9.1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FogNeutralCategory {
    /// 野怪营地（`Snapshot.creep_camps.camps` 的 home 锚点）。
    CreepCamp,
    /// 野怪单位（`Snapshot.creep_camps.creeps` / `Snapshot.positions`）。
    Creep,
    /// 地面掉落物品（`Snapshot.creep_camps.ground_items`，不是实体、不在 `read_view()`）。
    GroundItem,
    /// 中立商店（`Snapshot.defs.item_shop().shops` 冻结坐标 + `Snapshot.item_shop` 登记）。
    Shop,
}

impl FogNeutralCategory {
    /// 稳定单字节编码。
    pub const fn code(self) -> u8 {
        match self {
            Self::CreepCamp => 0,
            Self::Creep => 1,
            Self::GroundItem => 2,
            Self::Shop => 3,
        }
    }
}

/// 中立实体的只读投影标记（owned 值拷贝，位置来自只读 Snapshot）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FogNeutralMarker {
    pub id: u64,
    /// 世界坐标 x（Q47.16 raw）。
    pub x: i64,
    /// 世界坐标 y（Q47.16 raw）。
    pub y: i64,
    pub category: FogNeutralCategory,
}

/// 表现层本地三态迷雾网格：每个本地视角一份、跨帧累积（design D1 / D5）。
///
/// 结构上只持有 `Vec<FogCell>` 与只读派生的元数据，不持有 `RtsMatch` 句柄，
/// 因此**无法反写**权威状态；也 MUST NOT 被塞进 `Snapshot` /
/// `compute_state_hash()` / `first_difference()`（R10.5 / ADR 0002 §5）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FogGrid {
    cells: Vec<FogCell>,
    local_player: u8,
    last_tick: Option<u64>,
    phase: FogPhase,
    event_count: usize,
    snapshot_tick: u64,
    visible_markers: Vec<FogNeutralMarker>,
    /// R10.4 / S3 表现层只读派生：本帧「隐身且未被反隐揭示」的实体编号集合。
    ///
    /// 由 `observe()` 从只读 `Snapshot.faction_mechanics` 的 `stealth` /
    /// `detected` 派生，供可见性过滤消费；MUST NOT 反写权威状态、不进
    /// FNV-1a 状态哈希 / 快照 / `first_difference()`（R10.5 / §0.3 T3）。
    /// 昼夜相位 / 夜间隐身 / 反隐半径是否生效由核心 `FactionMechanicsState`
    /// 结算进 `cloaked` / `detected`，表现层只消费结果、不重算判定。
    stealth_hidden: BTreeSet<u64>,
}

impl FogGrid {
    /// 干净环境构造：网格初始全 MASKED，零文件 IO、不读 `config.toml`。
    pub fn new(local_player: u8) -> Self {
        Self {
            cells: vec![FogCell::Masked; FOG_GRID_SIDE * FOG_GRID_SIDE],
            local_player,
            last_tick: None,
            phase: FogPhase::Day,
            event_count: 0,
            snapshot_tick: 0,
            visible_markers: Vec::new(),
            stealth_hidden: BTreeSet::new(),
        }
    }

    /// 网格每边格数（表现层合成常量 `[待核]`）。
    pub const fn side(&self) -> usize {
        FOG_GRID_SIDE
    }

    /// 只读三态格序列（行优先、稳定顺序），供回放逐帧比对与断言。
    pub fn cells(&self) -> &[FogCell] {
        &self.cells
    }

    /// 最近一次重算的整数帧号；未重算时返回 `None`。
    pub const fn last_tick(&self) -> Option<u64> {
        self.last_tick
    }

    /// 本地视角编号。
    pub const fn local_player(&self) -> u8 {
        self.local_player
    }

    /// 当前昼夜相位（纯整数帧派生）。
    pub const fn phase(&self) -> FogPhase {
        self.phase
    }

    /// 本批次事实事件拷贝的条数（只读消费，不改权威状态）。
    pub const fn event_count(&self) -> usize {
        self.event_count
    }

    /// 只读 Snapshot 最近帧号（只读一致性元数据，不进哈希 / 快照）。
    pub const fn snapshot_tick(&self) -> u64 {
        self.snapshot_tick
    }

    /// 当前 VISIBLE 格内的中立实体标记（已从只读 Snapshot 查表并过滤）。
    pub fn visible_markers(&self) -> &[FogNeutralMarker] {
        &self.visible_markers
    }

    /// 地图全亮（经典 Map Revealed）：把三态格整体设为 VISIBLE。
    ///
    /// 纯表现层只读派生，MUST NOT 进权威状态 / FNV-1a 状态哈希 / 快照
    /// （R10.5 / ADR 0002 §5）。调用方须在 `observe()` 之后调用，否则会被
    /// 下一帧的重算覆盖；不新增权威字段、不改昼夜相位与事件计数。
    pub fn reveal_all(&mut self) {
        for cell in &mut self.cells {
            *cell = FogCell::Visible;
        }
    }

    /// 三态格计数（owned 值拷贝）。
    pub fn counts(&self) -> FogCounts {
        let mut counts = FogCounts::default();
        for cell in &self.cells {
            match cell {
                FogCell::Masked => counts.masked += 1,
                FogCell::Fogged => counts.fogged += 1,
                FogCell::Visible => counts.visible += 1,
            }
        }
        counts.explored = counts.fogged + counts.visible;
        counts
    }

    /// 世界坐标（Q47.16 raw）→ 行优先格索引；越界钳到边缘格，纯整数、确定性。
    fn cell_index(raw: i64) -> usize {
        let span = FOG_CELL_SPAN_RAW as i128;
        let half = FOG_HALF_EXTENT_RAW as i128;
        let shifted = (raw as i128) + half;
        let index = shifted.div_euclid(span);
        index.clamp(0, (FOG_GRID_SIDE - 1) as i128) as usize
    }

    /// 格中心的世界坐标（Q47.16 raw），用二倍坐标避免中点非整数，纯 `i128`。
    fn cell_center_raw(index: usize) -> i128 {
        let span = FOG_CELL_SPAN_RAW as i128;
        let half = FOG_HALF_EXTENT_RAW as i128;
        -half + (2 * index as i128 + 1) * span / 2
    }

    /// 查询世界坐标所在格的三态；只读、纯整数。
    pub fn cell_at(&self, x: i64, y: i64) -> FogCell {
        let gx = Self::cell_index(x);
        let gy = Self::cell_index(y);
        self.cells[gy * FOG_GRID_SIDE + gx]
    }

    /// 该世界坐标是否当前可见（R10.1）；小地图 / Scene 可见性过滤的统一判据。
    pub fn is_visible(&self, x: i64, y: i64) -> bool {
        self.cell_at(x, y).is_visible()
    }

    /// 当前可见的实体编号集合（供 `Scene` 动态实例过滤，R10.1 / design D6）。
    ///
    /// 己方单位按本地视角恒呈现；敌方 / 中立实体只在 VISIBLE 格内呈现。
    /// 在场性（`alive`）由调用方与可见性分两层处理；本方法只读视图。
    /// R10.4 / S3：隐身且本帧未被反隐揭示的敌方实体额外从集合剔除；过滤集合
    /// 来自 `stealth_hidden`（纯表现层只读派生、不反写权威状态）。
    pub fn visible_entity_ids(&self, view: &WorldView) -> BTreeSet<u64> {
        let mut ids = BTreeSet::new();
        for entity in &view.entities {
            if !entity.alive {
                continue;
            }
            // 己方隐身单位恒可见（自己看得见自己），只对非己方套用隐身过滤。
            if entity.owner != self.local_player && self.stealth_hidden.contains(&entity.id) {
                continue;
            }
            if entity.owner == self.local_player || self.is_visible(entity.x, entity.y) {
                ids.insert(entity.id);
            }
        }
        ids
    }

    /// 处于 FOGGED 格的「冻结上一已知态」实体编号集合（R10.1 / design D6）。
    ///
    /// 己方单位恒不属于冻结集合；MASKED 格实体不呈现，VISIBLE 格实体按本帧
    /// 只读 `WorldView` 重建最新状态，故只在 FOGGED 格保留上一已知态。
    /// 本方法只读，`BTreeSet` 稳定顺序、无墙钟 / 渲染帧率 / 随机源。
    /// R10.4 / S3：隐身且未被反隐揭示的实体不保留上一已知态，与
    /// `visible_entity_ids` 用同一只读过滤集合。
    pub fn remembered_entity_ids(&self, view: &WorldView) -> BTreeSet<u64> {
        let mut ids = BTreeSet::new();
        for entity in &view.entities {
            if !entity.alive || entity.owner == self.local_player {
                continue;
            }
            if self.stealth_hidden.contains(&entity.id) {
                continue;
            }
            if self.cell_at(entity.x, entity.y).is_fogged() {
                ids.insert(entity.id);
            }
        }
        ids
    }

    /// 圆形揭示：把落在 `radius_raw` 半径内的格批量升为 VISIBLE。
    ///
    /// 只改表现层网格；稳定行优先遍历、`i128` 平方距离、无随机源、无 `f64`。
    /// MASKED 与 FOGGED 都升为 VISIBLE，但永不再写回 MASKED（单调累积）。
    fn reveal_circle(&mut self, x: i64, y: i64, radius_raw: i64) {
        let span = FOG_CELL_SPAN_RAW as i128;
        let radius = radius_raw as i128;
        let radius_sq = radius * radius;
        let gx = Self::cell_index(x) as i128;
        let gy = Self::cell_index(y) as i128;
        let reach = radius.div_euclid(span) + 1;
        let side = FOG_GRID_SIDE as i128;
        for dy in -reach..=reach {
            let cy = gy + dy;
            if !(0..side).contains(&cy) {
                continue;
            }
            let center_y = Self::cell_center_raw(cy as usize);
            let ddy = center_y - y as i128;
            for dx in -reach..=reach {
                let cx = gx + dx;
                if !(0..side).contains(&cx) {
                    continue;
                }
                let center_x = Self::cell_center_raw(cx as usize);
                let ddx = center_x - x as i128;
                if ddx * ddx + ddy * ddy <= radius_sq {
                    self.cells[(cy * side + cx) as usize] = FogCell::Visible;
                }
            }
        }
    }

    /// 每逻辑帧重算当前可见（R10.1 / design D1）：先把上一帧全部 VISIBLE
    /// **批量降为 FOGGED**，再按本帧己方存活单位与合成视野半径做圆形揭示。
    ///
    /// 派生输入 = 只读 `WorldView`（`tick` / `entities`）+ 事实事件拷贝 +
    /// 只读 `Snapshot` + 装配期 `entity_defs`；MUST 只读取、无 `RtsMatch`
    /// 字段写入路径、无墙钟 / `SystemTime` / `Instant` / 渲染帧率 /
    /// `HashMap` 迭代顺序 / `f64` / 表现层独立随机源。
    ///
    /// 同一 `tick` 重复调用是**幂等**的（不重复降级 / 揭示），故相机操作、
    /// 重绘、插值帧丢失、网络帧抖动 / 乱序 / 重传都 MUST NOT 驱动本派生
    /// （ADR 0002 §2-3 / ADR 0005 §4）；`tick` 回退同样不重算，回放从帧 0
    /// 按同一权威状态序列逐帧重放得到同一网格（R12.4 / design D5）。
    pub fn observe(
        &mut self,
        view: &WorldView,
        snapshot: &Snapshot,
        events: &[Event],
        entity_defs: &BTreeMap<u64, DefId>,
        local_player: u8,
    ) {
        if let Some(last) = self.last_tick {
            if view.tick <= last {
                return;
            }
        }
        // 1) 批量降级：VISIBLE → FOGGED；FOGGED 单调保留，绝不回退 MASKED。
        for cell in &mut self.cells {
            if *cell == FogCell::Visible {
                *cell = FogCell::Fogged;
            }
        }
        // 2) 昼夜相位只由整数帧号派生。
        self.phase = day_phase(view.tick);
        // 3) 按本帧己方存活单位 `x` / `y` / `owner` / `alive` 做圆形揭示。
        for entity in &view.entities {
            if !entity.alive || entity.owner != local_player {
                continue;
            }
            let flying = entity_defs
                .get(&entity.id)
                .is_some_and(|def_id| FOG_FLYING_DEF_IDS.contains(def_id));
            let radius = sight_radius_raw(self.phase, flying);
            self.reveal_circle(entity.x, entity.y, radius);
        }
        // 4) 承接 P8.5c / P8.5d：中立实体位置 / 类别经只读 Snapshot 查表，
        //    按当前可见格过滤；地面物品不是实体、MUST NOT 只靠 WorldView.entities。
        self.visible_markers = visible_neutral_markers(snapshot, self);
        // 5) 记录只读元数据（事实事件拷贝条数 / 只读快照帧号），不进哈希 / 快照。
        self.event_count = events.len();
        self.snapshot_tick = snapshot.tick;
        self.local_player = local_player;
        self.last_tick = Some(view.tick);
        // 6) R10.4 / S3 隐身 / 反隐表现层只读消费：核心
        //    `FactionMechanicsState` 已按昼夜相位 / 夜间隐身 / 反隐半径
        //    把结果写进 `stealth[].cloaked` 与 `detected`（本帧被揭示）。
        //    表现层只登记「隐身且本帧未被反隐揭示」的实体编号，不重算
        //    判定、不反写权威状态、不进哈希 / 快照 / `first_difference()`
        //    （R10.5 / §0.3 T3）。`BTreeMap` 稳定键序、纯整数、无随机源。
        let mut hidden = BTreeSet::new();
        for (entity, record) in &snapshot.faction_mechanics.stealth {
            if record.cloaked && !snapshot.faction_mechanics.detected.contains(entity) {
                hidden.insert(entity.value());
            }
        }
        self.stealth_hidden = hidden;
    }

    /// 当前因隐身且未被反隐揭示而对本地视角隐藏的实体编号（只读）。
    ///
    /// 纯表现层派生结果，MUST NOT 进权威状态 / 状态哈希 / 快照
    /// （R10.5 / §0.3 T3）；供可见性回归与 HUD 只读消费。
    pub fn stealth_hidden(&self) -> &BTreeSet<u64> {
        &self.stealth_hidden
    }
}

/// 从只读 `Snapshot` 查表派生「当前 VISIBLE 格内」的中立实体标记。
///
/// 复用 `sim_match.rs:233-243` 既有「只读投影查表」范式：事实事件的 entity
/// 只是线索，位置 / 类别一律从 owned 只读 `Snapshot` 取得。地面物品 / 商店
/// 不是 `EntityStore` 实体、不出现在 `read_view()`（`creep.rs:34-38`），
/// MUST 走只读 Snapshot（R1.1 / R8.1 / R9.1 / R10.5）。
/// 纯只读、`BTreeMap` 稳定键序、无 `HashMap` 迭代顺序、无 `f64`、无随机源。
pub fn visible_neutral_markers(snapshot: &Snapshot, grid: &FogGrid) -> Vec<FogNeutralMarker> {
    let mut markers = Vec::new();

    // 营地：`Snapshot.creep_camps.camps` 的 home 锚点（R8.1）。
    for (&camp_id, camp) in &snapshot.creep_camps.camps {
        if grid.is_visible(camp.home_x, camp.home_y) {
            markers.push(FogNeutralMarker {
                id: u64::from(camp_id),
                x: camp.home_x,
                y: camp.home_y,
                category: FogNeutralCategory::CreepCamp,
            });
        }
    }

    // 野怪：当前位置取 `Snapshot.positions`，类别取 `Snapshot.creep_camps.creeps`
    // 登记（home 锚点兜底），MUST NOT 把中立敌对野怪误当可移动单位（R8.1 / R1.4）。
    for (&entity, creep) in &snapshot.creep_camps.creeps {
        let (x, y) = snapshot
            .positions
            .iter()
            .find(|record| record.entity == entity.value())
            .map(|record| (record.x, record.y))
            .unwrap_or((creep.home_x, creep.home_y));
        if grid.is_visible(x, y) {
            markers.push(FogNeutralMarker {
                id: entity.value(),
                x,
                y,
                category: FogNeutralCategory::Creep,
            });
        }
    }

    // 地面物品：只在 `Snapshot.creep_camps.ground_items` 登记，不在 read_view()
    // 实体集合中（creep.rs:34-38）；位置 / 类别 MUST 从这里查表（R9.1 / R10.5）。
    for (&entity, item) in &snapshot.creep_camps.ground_items {
        if grid.is_visible(item.x, item.y) {
            markers.push(FogNeutralMarker {
                id: entity.value(),
                x: item.x,
                y: item.y,
                category: FogNeutralCategory::GroundItem,
            });
        }
    }

    // 中立商店：`Snapshot.defs.item_shop().shops` 冻结坐标 +
    // `Snapshot.item_shop.refresh_counts` 活跃登记；商店不是实体（R9.1）。
    for (&shop_id, shop) in &snapshot.defs.item_shop().shops {
        if !snapshot.item_shop.refresh_counts.contains_key(&shop_id) {
            continue;
        }
        if grid.is_visible(shop.x, shop.y) {
            markers.push(FogNeutralMarker {
                id: shop_fixture_id(shop_id),
                x: shop.x,
                y: shop.y,
                category: FogNeutralCategory::Shop,
            });
        }
    }

    markers
}

/// 只读雾遮罩不透明度（纯整数、无资源 IO）；供 HUD / Scene 遮罩呈现。
///
/// MASKED / FOGGED / VISIBLE 三态分别取合成常量 `[待核]`；
/// VISIBLE 完全透明，底图 / 相机视口框独立于迷雾遮罩（R10.1）。
pub const fn overlay_opacity(cell: FogCell) -> u8 {
    match cell {
        FogCell::Masked => FOG_OVERLAY_OPACITY_MASKED,
        FogCell::Fogged => FOG_OVERLAY_OPACITY_FOGGED,
        FogCell::Visible => FOG_OVERLAY_OPACITY_VISIBLE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3_core::{
        EntityId, EntityView, MatchConfig, RtsMatch, SimFixed, StaticWorld, StealthRecord,
    };

    /// 合成一个己方存活单位视图；整数坐标、无浮点、无墙钟。
    fn own_entity(id: u64, x: i64, y: i64) -> EntityView {
        EntityView {
            id,
            x,
            y,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 1,
            alive: true,
            has_target: false,
        }
    }

    /// Map Revealed：地图全亮在表现层三态格上真生效（形态①改坏验红元断言）。
    #[test]
    fn reveal_all_marks_every_cell_visible() {
        let mut grid = FogGrid::new(1);
        assert!(grid.cells().iter().all(|cell| *cell == FogCell::Masked));
        assert_eq!(grid.counts().masked, FOG_GRID_SIDE * FOG_GRID_SIDE);
        grid.reveal_all();
        assert!(grid.cells().iter().all(|cell| *cell == FogCell::Visible));
        assert_eq!(grid.counts().visible, FOG_GRID_SIDE * FOG_GRID_SIDE);
        assert_eq!(grid.counts().masked, 0);
        // 不改派生元数据：整数帧 / 相位 / 本地视角保持干净环境值。
        assert_eq!(grid.last_tick(), None);
        assert_eq!(grid.local_player(), 1);
        assert_eq!(grid.phase(), FogPhase::Day);
    }

    #[test]
    fn grid_starts_fully_masked_without_file_io() {
        let grid = FogGrid::new(1);
        assert_eq!(grid.side(), FOG_GRID_SIDE, "reason=synthetic_grid_side");
        assert_eq!(
            grid.cells().len(),
            FOG_GRID_SIDE * FOG_GRID_SIDE,
            "reason=full_grid"
        );
        assert!(
            grid.cells().iter().all(|cell| *cell == FogCell::Masked),
            "reason=initial_all_masked"
        );
        assert_eq!(grid.counts().masked, FOG_GRID_SIDE * FOG_GRID_SIDE);
        assert_eq!(grid.counts().explored, 0);
        assert_eq!(grid.last_tick(), None);
    }

    #[test]
    fn day_phase_is_pure_integer_frame_modulo() {
        assert!(day_phase(0).is_day(), "reason=tick_zero_is_day");
        assert!(
            day_phase(FOG_DAY_FRAMES - 1).is_day(),
            "reason=last_day_frame"
        );
        assert!(
            !day_phase(FOG_DAY_FRAMES).is_day(),
            "reason=first_night_frame"
        );
        assert!(
            day_phase(FOG_DAY_FRAMES + FOG_NIGHT_FRAMES).is_day(),
            "reason=period_wraps"
        );
    }

    #[test]
    fn sight_radius_is_data_driven_by_phase_and_flying() {
        assert_eq!(
            sight_radius_raw(FogPhase::Day, false),
            FOG_SIGHT_DAY_RAW,
            "reason=day_ground"
        );
        assert_eq!(
            sight_radius_raw(FogPhase::Night, false),
            FOG_SIGHT_NIGHT_RAW,
            "reason=night_ground"
        );
        assert_eq!(
            sight_radius_raw(FogPhase::Day, true),
            FOG_SIGHT_FLYING_RAW,
            "reason=flying_ignores_terrain"
        );
        assert_eq!(
            sight_radius_raw(FogPhase::Night, true),
            FOG_SIGHT_FLYING_RAW,
            "reason=flying_night_unchanged"
        );
        // 昼值放宽到 16 后复核三值关系：昼仍严格大于夜、飞行值与昼同量级，
        // 且飞行类别不受昼夜相位影响（R10.1 / R10.2 / R5.6）。
        assert!(
            FOG_SIGHT_NIGHT_RAW < FOG_SIGHT_DAY_RAW,
            "reason=day_wider_than_night"
        );
        assert_eq!(
            FOG_SIGHT_FLYING_RAW, FOG_SIGHT_DAY_RAW,
            "reason=flying_matches_relaxed_day"
        );
    }

    /// 真窗口「没有金矿」根因的 CPU 回归：中立静态预放金矿 MUST 落在
    /// 主城开局昼视野揭示圈内，且经 `observe → visible_entity_ids` 真实
    /// 派生路径被呈现。形态①：同一 `reveal_circle` 路径把半径退回 12
    /// 必失败、恢复 16 通过；距离平方元断言防判据恒真。
    #[test]
    fn ei_start_mine_is_inside_opening_day_sight() {
        const MINE_ID: u64 = 8;
        let hall = (-81 * SCALE, 46 * SCALE);
        let mine = (-88 * SCALE, 56 * SCALE);
        let mut entities = vec![own_entity(1, hall.0, hall.1)];
        // 五个农民沿 +X 展开（合成 fixture，不读导出数据、不进权威状态）。
        for (index, dx) in [6i64, 7, 8, 9, 10].into_iter().enumerate() {
            entities.push(own_entity(2 + index as u64, hall.0 + dx * SCALE, hall.1));
        }
        entities.push(EntityView {
            id: MINE_ID,
            x: mine.0,
            y: mine.1,
            facing: 0,
            speed: 0,
            hp: 100,
            owner: 0,
            alive: true,
            has_target: false,
        });
        let view = WorldView {
            tick: 0,
            rng: 0,
            entities,
        };
        // 与 `observe` 相同的揭示函数 / 可见集合判据，只有半径不同。
        let mine_visible_with_radius = |radius_raw: i64| {
            let mut grid = FogGrid::new(1);
            grid.reveal_circle(hall.0, hall.1, radius_raw);
            grid.visible_entity_ids(&view).contains(&MINE_ID)
        };
        let legacy = 12 * SCALE;
        assert_ne!(
            FOG_SIGHT_DAY_RAW, legacy,
            "reason=day_radius_must_be_relaxed"
        );
        assert!(
            !mine_visible_with_radius(legacy),
            "reason=legacy_radius_hides_start_mine"
        );
        assert!(
            mine_visible_with_radius(FOG_SIGHT_DAY_RAW),
            "reason=formal_radius_reveals_start_mine"
        );
        // 正式生产路径：只读视图 + 只读快照 + 整数帧昼夜相位。
        let mut grid = FogGrid::new(1);
        grid.observe(&view, &owned_snapshot(), &[], &BTreeMap::new(), 1);
        assert_eq!(grid.phase(), FogPhase::Day, "reason=opening_tick_is_day");
        assert!(grid.is_visible(mine.0, mine.1), "reason=mine_cell_visible");
        assert!(
            grid.visible_entity_ids(&view).contains(&MINE_ID),
            "reason=neutral_start_mine_is_presented"
        );
        // 元断言：矿到主城距离平方严格落在 12² 与 16² 之间，证明这条
        // 判据确实依赖半径放宽，不是「恒真集合」自比较。
        let dx = i128::from(mine.0 - hall.0);
        let dy = i128::from(mine.1 - hall.1);
        let distance_sq = dx * dx + dy * dy;
        let legacy_sq = i128::from(legacy) * i128::from(legacy);
        let formal_sq = i128::from(FOG_SIGHT_DAY_RAW) * i128::from(FOG_SIGHT_DAY_RAW);
        assert_eq!(distance_sq, 149 * i128::from(SCALE) * i128::from(SCALE));
        assert!(
            distance_sq > legacy_sq && distance_sq < formal_sq,
            "reason=radius_criterion_has_discriminating_power distance_sq={distance_sq}"
        );
    }

    /// 合成一个敌方存活单位视图；整数坐标、无墙钟、无渲染帧率。
    fn enemy_entity(id: u64, x: i64, y: i64) -> EntityView {
        EntityView {
            id,
            x,
            y,
            facing: 0,
            speed: 3 * SCALE,
            hp: 100,
            owner: 2,
            alive: true,
            has_target: false,
        }
    }

    #[test]
    fn explored_layer_never_rolls_back_to_masked() {
        let mut grid = FogGrid::new(1);
        grid.reveal_circle(0, 0, FOG_SIGHT_DAY_RAW);
        let before = grid.counts();
        assert!(before.visible > 0, "reason=reveal_creates_visible_cells");
        assert!(before.explored > 0, "reason=visible_implies_explored");
        // 模拟每帧「先降级再揭示」：VISIBLE 批量降为 FOGGED，不得回退 MASKED。
        for cell in &mut grid.cells {
            if *cell == FogCell::Visible {
                *cell = FogCell::Fogged;
            }
        }
        let after = grid.counts();
        assert_eq!(after.visible, 0, "reason=visible_cells_are_downgraded");
        assert_eq!(after.fogged, before.visible, "reason=fogged_is_monotonic");
        assert_eq!(
            after.explored, before.explored,
            "reason=explored_layer_does_not_shrink"
        );
        assert_eq!(
            after.masked, before.masked,
            "reason=masked_cells_do_not_grow"
        );
    }

    #[test]
    fn render_visibility_sets_split_visible_fogged_and_masked_entities() {
        let mut grid = FogGrid::new(1);
        let row = FogGrid::cell_index(0);
        let own_col = FogGrid::cell_index(0);
        let fogged_col = FogGrid::cell_index(10 * FOG_CELL_SPAN_RAW);
        let masked_col = FogGrid::cell_index(20 * FOG_CELL_SPAN_RAW);
        grid.cells[row * FOG_GRID_SIDE + own_col] = FogCell::Visible;
        grid.cells[row * FOG_GRID_SIDE + fogged_col] = FogCell::Fogged;
        grid.cells[row * FOG_GRID_SIDE + masked_col] = FogCell::Masked;
        let view = WorldView {
            tick: 3,
            rng: 0,
            entities: vec![
                own_entity(1, 0, 0),
                enemy_entity(2, 10 * FOG_CELL_SPAN_RAW, 0),
                enemy_entity(3, 20 * FOG_CELL_SPAN_RAW, 0),
            ],
        };
        assert_eq!(
            grid.visible_entity_ids(&view),
            [1u64].into_iter().collect(),
            "reason=own_and_visible_cells_only"
        );
        assert_eq!(
            grid.remembered_entity_ids(&view),
            [2u64].into_iter().collect(),
            "reason=fogged_cells_keep_last_known_state"
        );
        assert!(
            !grid.visible_entity_ids(&view).contains(&3),
            "reason=masked_enemy_is_hidden"
        );
    }

    /// 由真实 `RtsMatch` 取得 owned 只读快照，避免手写伪造 `Snapshot`。
    fn owned_snapshot() -> Snapshot {
        let world = StaticWorld::open_world(
            16,
            16,
            SimFixed::from_int(8).expect("fog: reason=world_fixed_failed"),
        );
        RtsMatch::create_with_world(
            MatchConfig {
                seed: 0xF06,
                logic_fps: 30,
                content_hash: 0xC0_FF_EE,
            },
            world,
        )
        .capture_snapshot()
    }

    /// 三实体视图：1 己方 / 2、3 敌方，同处 (0, 0) 的 VISIBLE 格。
    fn stealth_view() -> WorldView {
        WorldView {
            tick: 3,
            rng: 0,
            entities: vec![
                own_entity(1, 0, 0),
                enemy_entity(2, 0, 0),
                enemy_entity(3, 0, 0),
            ],
        }
    }

    /// R10.4 / S3 隐身 / 反隐表现层只读派生正向 + 形态①反向验证：
    /// 隐身且本帧未被反隐揭示的敌方实体 MUST NOT 进入可见集合；己方恒可见；
    /// `detected` 揭示 / `stealth` 清空两个退化态都必须恢复可见，元断言防止
    /// 谓词退化成恒真（CODEBUDDY.md §5）。
    #[test]
    fn stealth_visibility_is_derived_and_reverse_validated() {
        let base = owned_snapshot();
        let view = stealth_view();

        // 正确态：2 号敌方隐身、未被反隐；3 号不隐身；己方 1 恒可见。
        let mut cloaked = base.clone();
        cloaked.faction_mechanics.stealth.insert(
            EntityId::new(2).expect("fog: reason=entity_id_2"),
            StealthRecord {
                cloaked: true,
                night_only: false,
            },
        );
        let mut grid = FogGrid::new(1);
        grid.observe(&view, &cloaked, &[], &BTreeMap::new(), 1);
        let formal = grid.visible_entity_ids(&view);
        assert!(formal.contains(&1), "reason=own_unit_always_visible");
        assert!(formal.contains(&3), "reason=non_cloaked_enemy_visible");
        assert!(!formal.contains(&2), "reason=cloaked_enemy_is_hidden");
        assert!(
            grid.stealth_hidden().contains(&2),
            "reason=derived_hidden_set"
        );

        // 退化态 A：2 号被反隐揭示（detected 登记），可见性恢复。
        let mut revealed = cloaked.clone();
        revealed
            .faction_mechanics
            .detected
            .insert(EntityId::new(2).expect("fog: reason=entity_id_2"));
        let mut grid_a = FogGrid::new(1);
        grid_a.observe(&view, &revealed, &[], &BTreeMap::new(), 1);
        assert!(
            grid_a.visible_entity_ids(&view).contains(&2),
            "reason=detected_restores_visibility"
        );
        assert!(
            grid_a.stealth_hidden().is_empty(),
            "reason=detected_clears_hidden_set"
        );

        // 退化态 B：清空 stealth（无隐身登记），可见性恢复。
        let mut no_stealth = base.clone();
        no_stealth.faction_mechanics.stealth.clear();
        let mut grid_b = FogGrid::new(1);
        grid_b.observe(&view, &no_stealth, &[], &BTreeMap::new(), 1);
        assert!(
            grid_b.visible_entity_ids(&view).contains(&2),
            "reason=no_stealth_restores_visibility"
        );

        // 元断言：两退化态都与正确态相反，证明接线有判别力、不是恒真。
        let formal_hides_2 = !formal.contains(&2);
        let degenerate_reveals_2 = grid_a.visible_entity_ids(&view).contains(&2)
            && grid_b.visible_entity_ids(&view).contains(&2);
        assert!(formal_hides_2, "reason=formal_must_hide_cloaked");
        assert!(degenerate_reveals_2, "reason=degenerate_must_reveal");
        assert!(
            formal_hides_2 && degenerate_reveals_2,
            "reason=meta_assertion_detects_regression"
        );
    }

    /// 己方隐身单位恒可见（不因 stealth 登记被隐藏），且 observe 不反写权威
    /// 状态：调用前后只读 Snapshot 相等；派生结果不属于核心哈希字段集合
    /// （R10.5 / §0.3 T3）。
    #[test]
    fn own_cloaked_unit_stays_visible_and_snapshot_is_untouched() {
        let mut snapshot = owned_snapshot();
        snapshot.faction_mechanics.stealth.insert(
            EntityId::new(1).expect("fog: reason=entity_id_1"),
            StealthRecord {
                cloaked: true,
                night_only: false,
            },
        );
        let before = snapshot.clone();
        let view = WorldView {
            tick: 2,
            rng: 0,
            entities: vec![own_entity(1, 0, 0)],
        };
        let mut grid = FogGrid::new(1);
        grid.observe(&view, &snapshot, &[], &BTreeMap::new(), 1);
        assert_eq!(snapshot, before, "reason=observe_does_not_mutate_snapshot");
        assert!(
            grid.visible_entity_ids(&view).contains(&1),
            "reason=own_cloaked_unit_always_visible"
        );
        assert!(
            !w3_core::faction_mechanics::FACTION_HASHED_FIELDS
                .iter()
                .any(|field| field.contains("fog") || field.contains("visible")),
            "reason=fog_visibility_not_in_authoritative_hash_fields"
        );
    }

    /// night_only=true 但 cloaked=false MUST NOT 隐藏：昼夜隐身是否生效由核心
    /// settle 写进 cloaked，表现层只消费 cloaked、不重算昼夜相位（避免两套口径）。
    #[test]
    fn night_only_without_cloaked_does_not_hide() {
        let mut snapshot = owned_snapshot();
        snapshot.faction_mechanics.stealth.insert(
            EntityId::new(2).expect("fog: reason=entity_id_2"),
            StealthRecord {
                cloaked: false,
                night_only: true,
            },
        );
        let view = stealth_view();
        let mut grid = FogGrid::new(1);
        grid.observe(&view, &snapshot, &[], &BTreeMap::new(), 1);
        assert!(
            grid.stealth_hidden().is_empty(),
            "reason=cloaked_flag_is_the_only_visibility_gate"
        );
        assert!(
            grid.visible_entity_ids(&view).contains(&2),
            "reason=night_only_without_cloaked_is_visible"
        );
    }
}
