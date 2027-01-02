//! winit 键鼠 → 权威命令的翻译层（tasks 5.1–5.6、design D3）。
//!
//! 本模块是**纯表现层逻辑**：只消费只读 [`WorldView`] 与屏幕坐标，产出
//! [`ClientCommand`]（普通命令 / 玩法命令）。它不持有 `RtsMatch`、不写入任何
//! 权威字段；命令最终只经 `submit_command` / `submit_gameplay_command` 提交。
//!
//! 选中集合、框选矩形、序号计数器一律是表现层专属状态，MUST NOT 进入
//! FNV-1a 状态哈希或 `SNAPSHOT_VERSION`（当前 30）快照。执行帧由冻结的
//! 整数帧号推导（`WorldView::tick + LEAD_FRAMES`），MUST NOT 用墙钟或呈现帧号。
//!
//! 屏幕 `f64` → 世界 `f64` 的拾取运算只发生在表现层；任何将进入权威状态的
//! 坐标都 MUST 经既有冻结边界 [`w3_app::freeze_f64`]（ADR 0004）转成 `SimFixed`，
//! 不新增浮点到权威状态的路径。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use w3_app::freeze_f64;
use w3_core::{
    Command, CommandKind, DefId, DefinitionTables, EntityId, Event, Frame, FrozenDefinitions,
    GameplayCommand, GameplayCommandKind, SCALE, SimFixed, Snapshot, WorldView,
};

use crate::melee::command_card::{CardCommand, CardId, CardKind, CommandCatalog};

/// A 组兼容夹具的通用兵营目标值（逐字节等价于合成夹具编译期常量）。
/// `CommandAction::Build` 兼容动作沿用该默认值以保持 A 组闭环零退化；
/// FNV 可玩链路的建造 / 训练命令经命令卡 12 格由注入 `FrozenDefinitions`
/// 派生（批次 C 3.1 / 3.2），本遗留动作不作为可玩对局的目标来源。
const COMPAT_BUILD_UNIT_DEF: DefId = 4;

/// 表现层只读可移动性映射：`EntityId → 是否可移动`。
///
/// 装配期由 client 侧冻结定义 [`FrozenDefinitions::units`] 的
/// `UnitDef::speed_raw` 派生（design D1），经 [`crate::app::ClientApp`]
/// 注入输入翻译层。该映射是表现层专属数据，MUST NOT 进入 FNV-1a 状态哈希、
/// `SNAPSHOT_VERSION`（当前 30）快照或任何权威状态字段（ADR 0002）。
/// 本映射只登记 frame-0 装配实体；群体 `Move` 前 MUST 经
/// [`effective_movability`] 用只读视图补齐运行时动态实体判据，再把产出的
/// 有效映射交给 [`filter_movable`]，不做类型白名单推断。
pub type MovabilityMap = BTreeMap<u64, bool>;

/// 装配期从 client 侧冻结定义派生 `EntityId → 可移动性` 映射（design D1）。
///
/// 判据只由 [`DefinitionTables::is_movable_def`] 的定义层三层数据给出：
/// 中立建筑类别 → 四族建筑角色（`is_building` 且非 `uprootable`）→
/// `UnitDef::speed_raw`；MUST NOT 另立单判据、名称白名单或 `DefId` 数值白名单。
/// 先用 `defs.units().contains_key(&def_id)` 判登记：未登记 `DefId` 在本层
/// 显式保守记 `false`、不生成 `Move`（内核该查表的 `None => true` 是既有
/// 语义、本 change 不修订，表现层不放行未知类型）；仅登记 `DefId` 才做只读
/// 查表。`entity_defs` 是装配层记录的 `EntityId → DefId` 关联（不是运行时视图）。
pub fn derive_movability(
    defs: &FrozenDefinitions,
    entity_defs: &BTreeMap<u64, DefId>,
) -> MovabilityMap {
    let tables = DefinitionTables::new(defs);
    entity_defs
        .iter()
        .map(|(&id, &def_id)| {
            let movable = defs.units().contains_key(&def_id) && tables.is_movable_def(def_id);
            (id, movable)
        })
        .collect()
}

/// 按只读可移动性映射从选中集合筛出可生成 `Move` 的实体（design D1）。
///
/// `BTreeSet` 迭代即稳定 `EntityId` 顺序，落点分配只作用于筛后集合；
/// 映射显式登记为 `false` 的建筑 / 金矿 / 树木 MUST NOT 生成 `Move`。
pub fn filter_movable(selection: &BTreeSet<u64>, movability: &MovabilityMap) -> Vec<u64> {
    selection
        .iter()
        .copied()
        .filter(|id| movability.get(id).copied().unwrap_or(true))
        .collect()
}

/// 合并装配期映射与当前只读视图，产出群体 `Move` 使用的有效可移动性映射
/// （design D2 / D3 分层判据，R1.4 / R13.6）。
///
/// 判据按**实体来源分层**，两条来源 MUST NOT 互相替代：
/// - `base` 已登记的 frame-0 装配实体**原样保留**（P8.0 D1 权威判据，
///   来自 `UnitDef.speed_raw`）。`Builder::spawn` 因 `CommandQueue::submit`
///   的 `speed > 0` 校验把 frame-0 建筑的 `speed` 抬到 `max(1)`，其运行时
///   视图 `speed > 0` 无法区分建筑，故 MUST NOT 用视图 speed 覆盖已登记项，
///   否则 R1 bug 从 frame-0 路径复发。
/// - `base` 未登记的运行时动态实体（`Train` / `Build` 产出，不在装配期
///   `def_ids` 关联中）按只读 `EntityView.speed != 0` 补一条判据：内核
///   `complete_production` 以真实 `def.speed_raw` 写入 `UnitState.speed`
///   （建筑 `0`、单位 `> 0`），视图 speed 在此才是可靠判据。
///
/// 纯函数、每次 `apply` 从当前 `view` 现算，不持久化映射、不监听生产事件、
/// 不反写模拟状态；有效映射是表现层只读派生数据，MUST NOT 进入 FNV-1a
/// 状态哈希、`SNAPSHOT_VERSION`（当前 30）快照或任何权威状态字段（ADR 0002）。
/// 已登记项优先（原样保留），仅对未登记项按视图 speed 补齐，因此默认空映射
/// （`ClientApp::new`）下 view 里所有实体也都有判据，不再等价「全部可移动」
/// 缺陷态（design D5）。
pub fn effective_movability(base: &MovabilityMap, view: &WorldView) -> MovabilityMap {
    let mut effective = base.clone();
    for entity in &view.entities {
        effective
            .entry(entity.id)
            .or_insert_with(|| entity.speed != 0);
    }
    effective
}

/// 命令提前量：执行帧 = 当前冻结逻辑帧号 + 该常量（整数帧，ADR 0002 §2）。
/// 固定值，与 `Instant` / 呈现帧号 / 刷新率无关。
pub const LEAD_FRAMES: u64 = 1;

/// 右键资源点的类别（只读派生，表现层专属）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceKind {
    /// 中立金矿：生成 `GameplayCommandKind::Gather`。
    GoldMine,
    /// 树木 / 木材资源点：生成 `GameplayCommandKind::HarvestLumber`。
    Tree,
}

/// 表现层只读资源点目标集合（`EntityId → 类别`），从只读快照派生。
///
/// 判据只用冻结定义层类别表与权威金矿登记：树木来自
/// `FrozenDefinitions::is_lumber_resource`，金矿来自金矿权威登记或定义层
/// 金矿类型；MUST NOT 用单位名或 `DefId` 数值白名单（R1.2 / R1.5）。
/// 纯表现层派生数据，MUST NOT 进 FNV-1a 状态哈希 / 快照（ADR 0002）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceTargets {
    /// 中立金矿实体编号（稳定升序）。
    pub mines: BTreeSet<u64>,
    /// 树木 / 木材资源点实体编号（稳定升序）。
    pub trees: BTreeSet<u64>,
}

impl ResourceTargets {
    /// 从只读快照派生资源点集合；所有集合均来自同一帧权威快照。
    pub fn from_snapshot(snapshot: &Snapshot) -> Self {
        let gold_mine_def = w3_app::definition_id("ngol");
        let mut targets = Self::default();
        for position in &snapshot.positions {
            if !position.alive {
                continue;
            }
            let id = match EntityId::new(position.entity) {
                Some(id) => id,
                None => continue,
            };
            if snapshot.defs.is_lumber_resource(position.def_id) {
                targets.trees.insert(position.entity);
            } else if position.def_id == gold_mine_def
                || snapshot.faction_mechanics.mines.contains_key(&id)
                || snapshot
                    .melee_mechanisms
                    .gold_mine_remaining
                    .contains_key(&id)
            {
                targets.mines.insert(position.entity);
            }
        }
        targets
    }

    /// 按实体编号查资源点类别；未登记返回 `None`。
    pub fn kind_of(&self, entity: u64) -> Option<ResourceKind> {
        if self.mines.contains(&entity) {
            Some(ResourceKind::GoldMine)
        } else if self.trees.contains(&entity) {
            Some(ResourceKind::Tree)
        } else {
            None
        }
    }
}

/// 本地玩家编号（表现层配置）。
pub const LOCAL_PLAYER: u8 = 1;

/// 施法默认技能与生产默认单位定义编号；合成配置，不是任何导出资产。
pub const DEFAULT_ABILITY: u32 = 10;
pub const DEFAULT_UNIT_DEF: u32 = 1;

/// 单个选中单位在屏幕上可拾取的半径（像素）。
const PICK_RADIUS: f64 = 24.0;

/// 翻译层产出的命令；宿主据其类型选择两个公开提交入口之一。
#[derive(Clone, Debug, PartialEq)]
pub enum ClientCommand {
    /// 普通命令，经 `RtsMatch::submit_command` 提交。
    Simulation(Command),
    /// 玩法命令，经 `RtsMatch::submit_gameplay_command` 提交。
    Gameplay(GameplayCommand),
}

/// 输入翻译错误：显式返回，MUST NOT 静默降级（tasks 5.5）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// 没有选中单位却请求了需要施法者 / 生产者的动作。
    NoSelection,
    /// 需要敌方目标的动作没有拾取到目标。
    NoTarget,
    /// 屏幕坐标或视口尺寸非法（NaN / 非正）。
    InvalidScreenPoint,
    /// 世界坐标经冻结边界转换失败（ADR 0004）。
    Frozen(w3_app::FrozenError),
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSelection => f.write_str("no unit selected for input action"),
            Self::NoTarget => f.write_str("no target entity picked for input action"),
            Self::InvalidScreenPoint => f.write_str("invalid screen point or viewport"),
            Self::Frozen(error) => write!(f, "freeze boundary rejected coordinate: {error}"),
        }
    }
}

/// 屏幕 ↔ 世界（XZ 平面）的拾取映射，纯表现层 `f64`。
///
/// `world_span` 为视口覆盖的世界宽度，`pan` / `zoom` 来自表现层相机状态。
/// 注入 `ScreenProjection` 后，`screen_to_world` 以 y=0 地面为基准；未注入
/// 时退回轴对齐线性映射（供单元测试）。结果 MUST 经 `freeze_f64` 冻结后
/// 才进入权威状态。不使用三角函数或超越函数，跨平台差异与确定性无关。
///
/// **实体屏幕包围盒**：注入 `entity_boxes`（由 `Scene::entity_screen_boxes`
/// 从真实模型逐顶点投影）后，`entity_screen_box` / `entity_screen_center`
/// 是 HUD 标记与框选命中的**单一真值源**，替代旧 `world_to_screen` /
/// `unit_screen_bounds` 那套按程序化四面体低空平面估算的口径（会与放大 4×
/// 且贴地的真实模型错位上百像素）。未注入时回退旧方法，既有单测零改动。
#[derive(Clone, Debug)]
pub struct ScreenMapper {
    pub width: f64,
    pub height: f64,
    pub world_span: f64,
    pub pan: [f64; 2],
    pub zoom: f64,
    /// 与渲染相机同源的精确投影；`None` 时退回线性映射（供单元测试）。
    projection: Option<w3_render::ScreenProjection>,
    /// 物理像素 / 逻辑像素（窗口 `scale_factor`）；默认 1.0 表示无缩放。
    pixels_per_point: f64,
    /// 实体 ID → 真实模型屏幕包围盒（物理像素）；`None` = 回退旧口径。
    entity_boxes: Option<Arc<BTreeMap<u64, ([f64; 2], [f64; 2])>>>,
}

impl ScreenMapper {
    /// 由视口尺寸、地形覆盖范围与相机状态构造映射。
    pub fn new(width: f64, height: f64, world_span: f64, pan: [f64; 2], zoom: f64) -> Self {
        Self {
            width,
            height,
            world_span,
            pan,
            zoom,
            projection: None,
            pixels_per_point: 1.0,
            entity_boxes: None,
        }
    }

    /// 注入与 `Camera::matrix` 同源的精确投影，使拾取与呈现口径一致。
    pub fn with_projection(mut self, projection: w3_render::ScreenProjection) -> Self {
        self.projection = Some(projection);
        self
    }

    /// 当前内容区在地面基准平面上的四角，用于小地图视野框。
    pub(crate) fn viewport_ground_corners(&self) -> Option<[[f64; 2]; 4]> {
        let projection = self.projection?;
        let [x, y] = projection.viewport_offset().map(f64::from);
        let [w, h] = projection.viewport_size().map(f64::from);
        Some([
            projection.screen_to_world([x, y])?,
            projection.screen_to_world([x + w, y])?,
            projection.screen_to_world([x + w, y + h])?,
            projection.screen_to_world([x, y + h])?,
        ])
    }

    /// 注入窗口缩放比：winit 鼠标与 GPU 交换链是物理像素，egui HUD 是
    /// 逻辑像素；HUD 绘制前 MUST 经 `to_logical` 换算，否则高 DPI 下
    /// 选中框 / 血条会整体偏移 `pixels_per_point` 倍。
    pub fn with_pixels_per_point(mut self, pixels_per_point: f64) -> Self {
        self.pixels_per_point = if pixels_per_point.is_finite() && pixels_per_point > 0.0 {
            pixels_per_point
        } else {
            1.0
        };
        self
    }

    /// 注入由 `Scene::entity_screen_boxes` 产出的真实模型屏幕包围盒，作为
    /// HUD 标记 / 选中框 / 框选命中的单一真值源。纯表现层，不进权威状态。
    pub fn with_entity_boxes(mut self, boxes: BTreeMap<u64, ([f64; 2], [f64; 2])>) -> Self {
        self.entity_boxes = Some(Arc::new(boxes));
        self
    }

    /// 实体真实模型屏幕包围盒（物理像素）：命中测试 / 框选用。
    ///
    /// - 未注入 boxes（验收用合成 mapper / 线性映射单测）：回退旧
    ///   `unit_screen_bounds`，保证既有单测零改动。
    /// - 已注入但缺该 id（首帧前 scene 空、运行时新实体尚未 `consume`、
    ///   相机背后实体被投影过滤）：**不回退旧 24 单位四面体巨框**（那会在
    ///   zoom=7 下一框选中全屏、正是「选不上 / 乱选」根因），改用一个以
    ///   `world_to_screen` 为中心、`PICK_RADIUS` 为半径的紧致 box，使命中
    ///   自然收敛到单位逻辑点附近、绝不产生近全屏框。该实体在下一帧
    ///   `consume` 后即有真实 box，短窗口内降级可接受。
    pub fn entity_screen_box(&self, id: u64, world: [f64; 2]) -> ([f64; 2], [f64; 2]) {
        if let Some(boxes) = &self.entity_boxes {
            if let Some(&b) = boxes.get(&id) {
                return b;
            }
            let center = self.world_to_screen(world);
            return (
                [center[0] - PICK_RADIUS, center[1] - PICK_RADIUS],
                [center[0] + PICK_RADIUS, center[1] + PICK_RADIUS],
            );
        }
        self.unit_screen_bounds(world)
    }

    /// 实体真实模型屏幕包围盒的中心（物理像素）：HUD 队伍色点 / 选中框
    /// 锚点。未注入 boxes 时回退 `world_to_screen`，既有行为零改动。
    pub fn entity_screen_center(&self, id: u64, world: [f64; 2]) -> [f64; 2] {
        if let Some(boxes) = &self.entity_boxes {
            if let Some(&(min, max)) = boxes.get(&id) {
                return [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
            }
        }
        self.world_to_screen(world)
    }

    /// 物理屏幕坐标 → egui 逻辑坐标。
    pub fn to_logical(&self, point: [f64; 2]) -> [f64; 2] {
        [
            point[0] / self.pixels_per_point,
            point[1] / self.pixels_per_point,
        ]
    }

    /// 物理屏幕包围盒 → egui 逻辑包围盒。
    pub fn to_logical_bounds(&self, bounds: ([f64; 2], [f64; 2])) -> ([f64; 2], [f64; 2]) {
        (self.to_logical(bounds.0), self.to_logical(bounds.1))
    }

    /// 逻辑视口尺寸（物理尺寸 / 缩放比），供 HUD 布局与自测使用。
    pub fn logical_size(&self) -> [f64; 2] {
        [
            self.width / self.pixels_per_point,
            self.height / self.pixels_per_point,
        ]
    }

    /// 屏幕像素坐标 → 世界 `f64` 坐标（尚未冻结，仅表现层使用）。
    pub fn screen_to_world(&self, point: [f64; 2]) -> Result<[f64; 2], InputError> {
        if !point.iter().all(|v| v.is_finite())
            || self.width <= 0.0
            || self.height <= 0.0
            || self.world_span <= 0.0
            || self.zoom <= 0.0
            || !self.zoom.is_finite()
        {
            return Err(InputError::InvalidScreenPoint);
        }
        if let Some(projection) = self.projection {
            return projection
                .screen_to_world(point)
                .ok_or(InputError::InvalidScreenPoint);
        }
        let scale = self.world_span / self.zoom;
        Ok([
            self.pan[0] + (point[0] / self.width - 0.5) * scale,
            self.pan[1] + (point[1] / self.height - 0.5) * scale,
        ])
    }

    /// 世界 `f64` 坐标 → 屏幕像素坐标（用于框选 / 命中测试，不进权威状态）。
    pub fn world_to_screen(&self, world: [f64; 2]) -> [f64; 2] {
        if let Some(projection) = self.projection {
            return projection.world_to_screen(world);
        }
        let scale = (self.world_span / self.zoom).max(f64::MIN_POSITIVE);
        [
            ((world[0] - self.pan[0]) / scale + 0.5) * self.width,
            ((world[1] - self.pan[1]) / scale + 0.5) * self.height,
        ]
    }

    /// 单位占位标记在屏幕上的保守包围盒，供框选 / 命中 / HUD 使用。
    pub fn unit_screen_bounds(&self, world: [f64; 2]) -> ([f64; 2], [f64; 2]) {
        if let Some(projection) = self.projection {
            return projection.unit_screen_bounds(world);
        }
        let center = self.world_to_screen(world);
        (
            [center[0] - PICK_RADIUS, center[1] - PICK_RADIUS],
            [center[0] + PICK_RADIUS, center[1] + PICK_RADIUS],
        )
    }

    /// 屏幕坐标 → 冻结的 `SimFixed` 世界坐标，走既有冻结边界（ADR 0004）。
    pub fn freeze_point(&self, point: [f64; 2]) -> Result<(SimFixed, SimFixed), InputError> {
        let world = self.screen_to_world(point)?;
        let x = freeze_f64(world[0]).map_err(InputError::Frozen)?;
        let y = freeze_f64(world[1]).map_err(InputError::Frozen)?;
        Ok((x, y))
    }
}

/// 中性的输入动作：宿主把 winit 事件归一化为此枚举，翻译层不依赖 winit。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputAction {
    /// 左键按下，开始框选（只改表现层状态）。
    SelectStart([f64; 2]),
    /// 左键拖拽，更新框选矩形。
    SelectDrag([f64; 2]),
    /// 左键释放，提交选中集合；不生成任何命令。
    SelectEnd([f64; 2]),
    /// 右键：拾取到敌方单位则攻击，否则移动到该点。
    ContextAction([f64; 2]),
    /// 施法（`Q`）：以选中首个单位为施法者、该屏幕点拾取的敌方单位为目标。
    Cast([f64; 2]),
    /// 生产（`T`）：以选中首个单位为生产者，训练战斗单位。
    Train,
    /// 取消生产（`C`）：以选中首个单位为生产者，取消队首。
    CancelTrain,
    /// 采集（`G`）：对选中农民逐一下达 `Gather`。
    Gather,
    /// 建造（`B`）：以选中单位为生产者，建造兵营。
    Build,
    /// 停止（`H`）：清空选中单位当前订单。
    Stop,
    /// 编组（F1..F9）：把当前选中集合记入表现层编组。
    AssignGroup(u8),
    /// 按组选择（1..9）：恢复表现层编组选中集合。
    SelectGroup(u8),
    /// 经典键 / 命令卡点击统一归一化：只携带被按下的字母，由当前卡的
    /// 「键 → action」表在 `apply` 内翻译（R13.2 / D1）。键盘与点击都回传它，
    /// MUST NOT 携带「命令来源标记」进命令面（C2 / R13.6）。
    Hotkey(char),
    /// 命令卡点击归一化：携带 12 格下标，由当前真值卡还原精确 `CardCommand`。
    /// 与 `Hotkey` 共用同一 `InputState::apply` / `apply_card_command` 命令面；
    /// 真值卡缺导出热键时点击仍可生效（D1 / R13.1）。
    CardSlot(u8),
    /// `M` 移动瞄准：进入表现层瞄准态，不生成命令。
    MoveAim,
    /// `A` 攻击瞄准：点敌方单位走既有 `Attack`，点地面走 `AttackMove`
    /// （R13.2:279 的 `[待核]` 语义由 P19 承接，不再空命令）。
    AttackAim,
    /// `P` 巡逻瞄准：进入表现层瞄准态，定点后产出 `Patrol`（R13.2:273）。
    PatrolAim,
    /// `H` 保持位置：即时产出 `HoldPosition`（R13.2:272），不需定点。
    HoldPosition,
    /// 瞄准 / 放置态下的左键定点：复用右键同一命令生成处（D5 / R13.6）。
    AimPoint([f64; 2]),
    /// `Esc`：清空子菜单栈 / 放置态 / 瞄准态 / 队列，不生成命令（R13.3）。
    CancelMenu,
    /// `Tab`：混编同类型子组切换（表现层游标，R13.4）。
    CycleSubgroup,
    /// `Shift` 队列开关：true 时后续 `Move` 经既有 `append` 字段排队。
    SetQueue(bool),
}

/// 表现层放置态内容：待左键定点的既有 `Train { is_building }` 参数。
///
/// 纯表现层局部状态，MUST NOT 进入权威状态 / FNV-1a 状态哈希 /
/// `SNAPSHOT_VERSION`（当前 30）快照（D3 / ADR 0002）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingPlacement {
    pub unit_def: u32,
    pub is_building: bool,
}

/// 表现层瞄准态：`M` 移动 / `A` 攻击移动 / `P` 巡逻的待定点状态。
///
/// 纯表现层局部状态，MUST NOT 进入权威状态 / 状态哈希 / 快照（D3 / ADR 0002）。
/// `A` 瞄准态既承载「点敌方单位 → 既有 `Attack`」也承载「点地面 →
/// `AttackMove`」，两种语义在 `context_commands` 里按拾取结果分流（R13.2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AimState {
    None,
    Move,
    Attack,
    Patrol,
}

/// 定点地面命令的类型：决定 `context_commands` 在点地面时产出的命令面。
///
/// 纯表现层局部枚举，MUST NOT 进入权威状态 / 哈希 / 快照（ADR 0002）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroundCommand {
    /// 右键 / `M`：既有 `Move`。
    Move,
    /// `A` 点地面：`AttackMove`（点敌方单位仍走既有 `Attack`）。
    AttackMove,
    /// `P` 点地面：`Patrol`（点敌方单位仍走既有 `Attack`）。
    Patrol,
}

/// 表现层输入状态：选中集合、框选矩形、命令序号。全部非权威。
#[derive(Clone, Debug)]
pub struct InputState {
    local_player: u8,
    selection: BTreeSet<u64>,
    drag_start: Option<[f64; 2]>,
    drag_current: Option<[f64; 2]>,
    next_sequence: u32,
    /// 编组（表现层专属，不进权威状态 / 哈希 / 快照）。
    groups: BTreeMap<u8, BTreeSet<u64>>,
    /// 群体移动分组号（非 0，按稳定实体 ID 分配落点）。
    next_group: u32,
    /// 最近一次输入是否因「选中集合全为不可移动实体」而无可执行目标。
    /// 表现层只读反馈位，MUST NOT 进入权威状态 / 状态哈希 / 快照。
    no_movable_target: bool,
    /// 子菜单栈：当前卡 ID 序列。空表示按选中集合类型定主卡；栈顶为
    /// 当前子卡。纯表现层局部状态，MUST NOT 进入权威状态 / FNV-1a 状态
    /// 哈希 / `SNAPSHOT_VERSION`（当前 30）快照（D3 / ADR 0002 / R13.3）。
    submenu_stack: Vec<CardId>,
    /// 放置态：待左键定点的建造命令（既有 `Train { is_building }` 参数）。
    /// 纯表现层局部状态，MUST NOT 进入权威状态 / 状态哈希 / 快照（D3）。
    placement: Option<PendingPlacement>,
    /// 瞄准态：`M` 移动 / `A` 攻击的待定点状态。纯表现层局部状态，
    /// MUST NOT 进入权威状态 / 状态哈希 / 快照（D5 / ADR 0002）。
    aim: AimState,
    /// 当前卡的「键 → action」表；每次 `apply` 由当前卡 `clear()` 后重建，
    /// 使同一字母随卡与选中集合决定含义、旧卡绑定失效（R13.2 / R13.3）。
    /// 纯表现层局部状态，MUST NOT 进入权威状态 / 状态哈希 / 快照。
    key_actions: BTreeMap<char, CardCommand>,
    /// 当前卡 ID（子菜单栈顶或按选中集合类型定的主卡），表现层只读。
    current_card: CardId,
    /// 混编选中集合的同类型子组游标（`Tab`），表现层只读。
    subgroup_cursor: usize,
    /// `Shift` 队列开关：true 时后续 `Move` 命令带 `append: true` 入队，
    /// 逐条经既有命令面、不改 `ExecuteFrame → PlayerId → Sequence →
    /// Arrival` 排序键（R13.4 / ADR 0002）。表现层只读。
    queue_append: bool,
    /// 注入的表现层只读定义表（DIP）：按钮 / 键位 / 格位单一真值源，
    /// 同时作为反向验证注入退化目录的接缝。不进权威状态 / 哈希 / 快照。
    catalog: CommandCatalog,
    /// 注入的装配层 `EntityId → DefId` 只读关联，用于按定义表派生当前卡与
    /// 子组分类（Risks / tasks 1.4）。表现层只读，MUST NOT 进权威状态。
    entity_defs: BTreeMap<u64, u32>,
    /// 本地席位 frame-0 已 `Spawn` 的真实金矿实体，供交互 `Gather` 填
    /// `mine` 目标，使块二十一的单矿上限 / 储量耗尽在真人交互路径生效。
    /// 装配期只读注入（DIP）；未注入为 `EntityId::NONE`，`Gather` 回落既有
    /// 全局近似、既有入口逐字节不变。MUST NOT 进权威状态 / 哈希 / 快照。
    local_mine: EntityId,
    /// 只读资源点目标集合（金矿 / 树木），由只读快照派生后注入；
    /// 供右键采集拾取真实中立实体，MUST NOT 进权威状态 / 哈希 / 快照。
    resource_targets: ResourceTargets,
}

impl Default for InputState {
    fn default() -> Self {
        Self::new(LOCAL_PLAYER)
    }
}

impl InputState {
    /// 创建空选中集合的输入状态。
    pub fn new(local_player: u8) -> Self {
        let catalog = CommandCatalog::standard();
        let key_actions = catalog.key_actions(CardId::Main);
        Self {
            local_player,
            selection: BTreeSet::new(),
            drag_start: None,
            drag_current: None,
            next_sequence: 1,
            groups: BTreeMap::new(),
            next_group: 1,
            no_movable_target: false,
            submenu_stack: Vec::new(),
            placement: None,
            aim: AimState::None,
            key_actions,
            current_card: CardId::Main,
            subgroup_cursor: 0,
            queue_append: false,
            catalog,
            entity_defs: BTreeMap::new(),
            local_mine: EntityId::NONE,
            resource_targets: ResourceTargets::default(),
        }
    }

    /// 注入本地席位金矿实体（装配期只读数据，块二十二 R3.3 / R1.5）。
    /// 与 `with_entity_defs` 同型 builder：生产装配注入 `MeleeSetup::local_mine`,
    /// 未调用时保持 `EntityId::NONE`、回落既有全局近似（既有行为逐字节不变）。
    pub fn with_local_mine(mut self, mine: EntityId) -> Self {
        self.local_mine = mine;
        self
    }

    /// 就地注入本地席位金矿实体（`ClientApp::with_local_mine` 装配接线用）。
    /// 纯表现层局部状态，MUST NOT 进权威状态 / 状态哈希 / 快照。
    pub fn set_local_mine(&mut self, mine: EntityId) {
        self.local_mine = mine;
    }

    /// 只读当前交互 `Gather` 使用的金矿目标（验收 / 诊断用）。
    pub fn default_mine(&self) -> EntityId {
        self.local_mine
    }

    /// 注入只读资源点集合（装配期 / 每帧同步，纯表现层）。
    pub fn with_resource_targets(mut self, targets: ResourceTargets) -> Self {
        self.resource_targets = targets;
        self
    }

    /// 就地同步只读资源点集合；不改变任何权威状态 / 哈希 / 快照。
    pub fn set_resource_targets(&mut self, targets: ResourceTargets) {
        self.resource_targets = targets;
    }

    /// 只读当前资源点集合（验收 / 诊断用）。
    pub fn resource_targets(&self) -> &ResourceTargets {
        &self.resource_targets
    }

    /// 仅选中一个实体（英雄头像列点击，表现层选中集合，不生成命令）。
    pub fn set_selection(&mut self, ids: BTreeSet<u64>) {
        self.selection = ids;
        self.submenu_stack.clear();
        self.refresh_card();
    }

    /// 所有已登记编组的成员并集（稳定 `EntityId` 序），供 HUD 仅对
    /// 选中 / 编组单位绘制队伍色点，消除全场紫点（R13.6）。
    pub fn grouped_ids(&self) -> BTreeSet<u64> {
        let mut ids = BTreeSet::new();
        for members in self.groups.values() {
            ids.extend(members.iter().copied());
        }
        ids
    }

    /// 注入装配层 `EntityId → DefId` 只读关联（表现层数据，D2 / tasks 1.4）。
    /// 用于由定义表派生当前命令卡与混编子组分类；不改动既有 `new` 签名、
    /// 未注入时未登记实体按通用类型派生，不进权威状态 / 哈希 / 快照。
    pub fn with_entity_defs(mut self, defs: BTreeMap<u64, u32>) -> Self {
        self.entity_defs = defs;
        self
    }

    /// 就地注入装配层 `EntityId → DefId` 只读关联，并立即按当前选中集合
    /// 重建当前卡 / 键表（`ClientApp::with_entity_defs` 装配接线用，B1）。
    ///
    /// 与 HUD 显示卡的 `entity_defs` 同源、消除两个真值源分叉；只改表现层
    /// 局部状态，MUST NOT 进权威状态 / FNV-1a 状态哈希 / 快照。
    /// `ClientApp::new`（未注入）保持既有空关联行为不变。
    pub fn set_entity_defs(&mut self, defs: BTreeMap<u64, u32>) {
        self.entity_defs = defs;
        self.refresh_card();
    }

    /// 注入表现层只读定义表（DIP）。生产实现用 `CommandCatalog::standard()`；
    /// 本接缝供反向验证注入退化目录（全局静态键表）经真实 `apply` 路径
    /// 证明「同一字母随卡切换」断言失败（C5 / D9）。
    pub fn with_catalog(mut self, catalog: CommandCatalog) -> Self {
        self.catalog = catalog;
        self.key_actions = self.catalog.key_actions(self.current_card);
        self
    }

    /// 就地切换命令卡定义表（Q2 按本地族只读查表刷新）。
    ///
    /// 选族是表现层本地只读状态：切换目录只重建当前卡的「键 → action」
    /// 表，MUST NOT 反写模拟状态、不进 FNV-1a 状态哈希 / 快照（ADR 0002）。
    /// 与 [`InputState::set_entity_defs`] 同源，供 HUD 显示侧与输入翻译侧
    /// 保持一致（B1 接线）。
    pub fn set_catalog(&mut self, catalog: CommandCatalog) {
        self.catalog = catalog;
        self.refresh_card();
    }

    /// 只读当前命令卡定义表（供验收 / 诊断读取按族目录）。
    pub fn catalog(&self) -> &CommandCatalog {
        &self.catalog
    }

    /// 当前卡 ID（表现层只读）。
    pub fn current_card(&self) -> CardId {
        self.current_card
    }

    /// 子菜单栈深度（表现层只读，`Esc` 清空后为 0）。
    pub fn submenu_depth(&self) -> usize {
        self.submenu_stack.len()
    }

    /// 当前放置态（表现层只读）。
    pub fn placement(&self) -> Option<PendingPlacement> {
        self.placement
    }

    /// 当前瞄准态（表现层只读）。
    pub fn aim(&self) -> AimState {
        self.aim
    }

    /// 当前 `Shift` 队列开关（表现层只读）。
    pub fn queue_append(&self) -> bool {
        self.queue_append
    }

    /// 当前混编子组游标（表现层只读）。
    pub fn subgroup_cursor(&self) -> usize {
        self.subgroup_cursor
    }

    /// 当前卡的「键 → action」表（表现层只读，供验收 / 反向验证核对）。
    pub fn key_actions(&self) -> &BTreeMap<char, CardCommand> {
        &self.key_actions
    }

    /// 由子菜单栈 + 选中集合类型定当前卡，并 `clear()` 后重建键表。
    ///
    /// 每次 `apply` 都重建，使同一字母随当前卡与选中集合决定含义、旧卡
    /// 绑定失效（R13.2 / R13.3）。纯表现层，零权威状态写入。
    fn refresh_card(&mut self) {
        let card = self.submenu_stack.last().copied().unwrap_or_else(|| {
            let kinds: Vec<CardKind> = self
                .selection
                .iter()
                .filter_map(|id| {
                    self.entity_defs
                        .get(id)
                        .map(|&def| self.catalog.kind_of(def))
                })
                .collect();
            self.catalog.primary_card(&kinds)
        });
        self.current_card = card;
        self.key_actions.clear();
        // 真值目录按选中实体定义查卡；未注入真值卡时与 `key_actions(card)` 一致。
        let primary_def = self
            .selection
            .iter()
            .filter_map(|id| self.entity_defs.get(id).copied())
            .next();
        self.key_actions = match primary_def {
            Some(def_id) => self
                .catalog
                .card_for_def(def_id, card)
                .filled()
                .into_iter()
                .map(|button| (button.hotkey, button.command))
                .collect(),
            None => self.catalog.key_actions(card),
        };
    }

    /// 最近一次输入是否因全为不可移动实体而无可执行目标（明确反馈位）。
    ///
    /// 该反馈只在表现层供 HUD / 验收读取，不生成任何命令、不改写权威状态。
    pub fn no_movable_target(&self) -> bool {
        self.no_movable_target
    }

    /// 取下一个非 0 群体移动分组号；表现层单调递增，不进权威状态。
    fn take_group(&mut self) -> u32 {
        let group = self.next_group.max(1);
        self.next_group = group.wrapping_add(1).max(1);
        group
    }

    /// 只读选中集合（`BTreeSet` 稳定顺序，不引入 `HashMap` 迭代顺序）。
    pub fn selection(&self) -> &BTreeSet<u64> {
        &self.selection
    }

    /// 当前框选矩形（屏幕像素坐标），供 HUD 绘制选中框。
    pub fn drag_rect(&self) -> Option<([f64; 2], [f64; 2])> {
        self.drag_start.zip(self.drag_current)
    }

    /// 本地玩家编号。
    pub fn local_player(&self) -> u8 {
        self.local_player
    }

    /// 由 Welcome 本席设置输入身份（表现层只读状态，P25 / D2）。
    ///
    /// 只改命令 `PlayerId` 的取值口径，不重建权威状态、不提交命令、不改
    /// `ExecuteFrame` 的稳定推导；重复设置为同一席位幂等，MUST NOT 进
    /// FNV-1a 状态哈希 / `SNAPSHOT_VERSION`（当前 30）快照（ADR 0002）。
    pub fn set_local_player(&mut self, seat: u8) {
        self.local_player = seat;
    }

    /// 取下一个命令序号（表现层单调递增，按冻结帧号提交）。
    fn take_sequence(&mut self) -> u32 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        sequence
    }

    /// 由冻结逻辑帧号推导执行帧；`tick` 来自只读 `WorldView`，不是墙钟 /
    /// 呈现帧号（ADR 0002 §2、§3）。
    fn execute_frame(&self, view: &WorldView) -> Frame {
        Frame::new(view.tick.saturating_add(LEAD_FRAMES))
    }

    fn simulation(&mut self, view: &WorldView, kind: CommandKind) -> ClientCommand {
        ClientCommand::Simulation(Command::new(
            self.execute_frame(view),
            self.local_player,
            self.take_sequence(),
            kind,
        ))
    }

    fn gameplay(&mut self, view: &WorldView, kind: GameplayCommandKind) -> ClientCommand {
        ClientCommand::Gameplay(GameplayCommand::new(
            self.execute_frame(view),
            self.local_player,
            self.take_sequence(),
            kind,
        ))
    }

    /// 提交框选：只更新表现层选中集合，MUST NOT 生成命令、不改状态哈希。
    fn commit_selection(&mut self, view: &WorldView, mapper: &ScreenMapper) {
        self.selection.clear();
        let (start, end) = match self.drag_rect() {
            Some(rect) => rect,
            None => return,
        };
        let min_x = start[0].min(end[0]);
        let max_x = start[0].max(end[0]);
        let min_y = start[1].min(end[1]);
        let max_y = start[1].max(end[1]);
        // 阈值只区分「单击」与「拖框」，命中判定改用单位标记屏幕包围盒。
        let is_click = (max_x - min_x).abs() < 4.0 && (max_y - min_y).abs() < 4.0;
        // 单击候选只保留一个最近者；`(距离平方, EntityId)` 的字典序同时给出
        // 等距时的稳定 ID 打破平局，与 `view.entities` 的迭代次序无关。
        let mut nearest: Option<(f64, u64)> = None;

        for entity in &view.entities {
            // 只把本席存活实体纳入可指挥的选中集合：敌方 / 中立受既有可见性
            // 限制只读查看，或经 `pick_enemy` 成为合法目标，MUST NOT 从它们
            // 派生可发命令主体（P25 / D2 / R1.4 / R13.6）。
            if !entity.alive || entity.owner != self.local_player {
                continue;
            }
            let world = [
                entity.x as f64 / SCALE as f64,
                entity.y as f64 / SCALE as f64,
            ];
            // 单一真值源：用 Scene 真实模型顶点投影的实体屏幕包围盒判定命中，
            // 替代旧 `unit_screen_bounds`（24 世界单位四面体估算，放大后近乎
            // 全屏、拖框选不准）。未注入 boxes 时回退旧口径，既有测试零改动。
            let (unit_min, unit_max) = mapper.entity_screen_box(entity.id, world);
            if is_click {
                // 命中不做额外外扩：加法发光四边形已把包围盒撑大，再扩
                // `PICK_RADIUS` 会把邻近实体一并卷入候选（B 批拾取缺陷态）。
                // 未注入 boxes 的回退 box 自身仍含 24 像素半径，此处不动它。
                let inside = end[0] >= unit_min[0]
                    && end[0] <= unit_max[0]
                    && end[1] >= unit_min[1]
                    && end[1] <= unit_max[1];
                if inside {
                    let center = mapper.entity_screen_center(entity.id, world);
                    let dx = center[0] - end[0];
                    let dy = center[1] - end[1];
                    let distance = dx * dx + dy * dy;
                    if nearest.is_none_or(|(d, id)| (distance, entity.id) < (d, id)) {
                        nearest = Some((distance, entity.id));
                    }
                }
            } else {
                // 框选只收选择中心落在拖框矩形内者（含边界），取代「包围盒与
                // 拖框相交」：生命之树的大包围盒与只圈小单位的框相交也不入
                // selection；拖大框覆盖其中心时仍可混选建筑。
                let center = mapper.entity_screen_center(entity.id, world);
                let inside = center[0] >= min_x
                    && center[0] <= max_x
                    && center[1] >= min_y
                    && center[1] <= max_y;
                if inside {
                    self.selection.insert(entity.id);
                }
            }
        }
        if let Some((_, id)) = nearest {
            self.selection.insert(id);
        }
        // 表现层只读诊断：框选命中结果与本席单位投影中心，便于真窗口链路定位。
        let centers: Vec<String> = view
            .entities
            .iter()
            .filter(|entity| entity.alive && entity.owner == self.local_player)
            .take(16)
            .map(|entity| {
                let center = mapper.entity_screen_center(
                    entity.id,
                    [
                        entity.x as f64 / SCALE as f64,
                        entity.y as f64 / SCALE as f64,
                    ],
                );
                format!("{}:{:.0},{:.0}", entity.id, center[0], center[1])
            })
            .collect();
        log::info!(
            target: "w3_client",
            "selection drag resolved: rect=[{:.0},{:.0}]..[{:.0},{:.0}] selected={} local_centers={} scope=presentation_only",
            min_x,
            min_y,
            max_x,
            max_y,
            self.selection.len(),
            centers.join("|")
        );
        self.drag_start = None;
        self.drag_current = None;
    }

    /// 拾取屏幕点处的敌方单位（`owner != local_player`），返回其 `EntityId`。
    fn pick_enemy(
        &self,
        view: &WorldView,
        mapper: &ScreenMapper,
        point: [f64; 2],
    ) -> Option<EntityId> {
        let mut best: Option<(f64, u64)> = None;
        for entity in &view.entities {
            if !entity.alive
                || entity.owner == self.local_player
                || self.resource_targets.kind_of(entity.id).is_some()
            {
                continue;
            }
            let world = [
                entity.x as f64 / SCALE as f64,
                entity.y as f64 / SCALE as f64,
            ];
            let (unit_min, unit_max) = mapper.entity_screen_box(entity.id, world);
            let inside = point[0] >= unit_min[0] - PICK_RADIUS
                && point[0] <= unit_max[0] + PICK_RADIUS
                && point[1] >= unit_min[1] - PICK_RADIUS
                && point[1] <= unit_max[1] + PICK_RADIUS;
            if inside {
                let center = mapper.entity_screen_center(entity.id, world);
                let distance = (center[0] - point[0]).hypot(center[1] - point[1]);
                if best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, entity.id));
                }
            }
        }
        let (_, id) = best?;
        EntityId::new(id)
    }

    /// 拾取屏幕点处的中立资源点（金矿 / 树木），返回类别与 `EntityId`。
    ///
    /// 只从当前只读快照派生的资源点定义集合中命中，并要求实体存活且非本席，
    /// 避免把敌方单位误判成资源点（R1.4 / R3.3）。
    fn pick_resource(
        &self,
        view: &WorldView,
        mapper: &ScreenMapper,
        point: [f64; 2],
    ) -> Option<(ResourceKind, EntityId)> {
        let mut best: Option<(f64, ResourceKind, EntityId)> = None;
        let mut nearest: Option<(f64, u64, String)> = None;
        for entity in &view.entities {
            // 真实 War3 地图的金矿 / 树木 owner 为 15 / 12（非 `NEUTRAL_OWNER=0`），
            // 故只以只读快照派生的资源定义集合为准，不再以 owner==0 误拒（R1.4 / R3.3）。
            if !entity.alive
                || entity.owner == self.local_player
                || (!self.resource_targets.mines.contains(&entity.id)
                    && !self.resource_targets.trees.contains(&entity.id))
            {
                continue;
            }
            let kind = self.resource_targets.kind_of(entity.id)?;
            let world = [
                entity.x as f64 / SCALE as f64,
                entity.y as f64 / SCALE as f64,
            ];
            let (unit_min, unit_max) = mapper.entity_screen_box(entity.id, world);
            let center = mapper.entity_screen_center(entity.id, world);
            let distance = (center[0] - point[0]).hypot(center[1] - point[1]);
            if nearest.as_ref().is_none_or(|(d, _, _)| distance < *d) {
                nearest = Some((
                    distance,
                    entity.id,
                    format!(
                        "{:?}:{}@{:.0},{:.0} box=[{:.0},{:.0}]..[{:.0},{:.0}]",
                        kind,
                        entity.id,
                        center[0],
                        center[1],
                        unit_min[0],
                        unit_min[1],
                        unit_max[0],
                        unit_max[1]
                    ),
                ));
            }
            let inside = point[0] >= unit_min[0] - PICK_RADIUS
                && point[0] <= unit_max[0] + PICK_RADIUS
                && point[1] >= unit_min[1] - PICK_RADIUS
                && point[1] <= unit_max[1] + PICK_RADIUS;
            if !inside {
                continue;
            }
            // 金矿建筑周围常与树木包围盒重叠：命中金矿时优先于树木，
            // 避免右键金矿被近处树抢走而误发 `HarvestLumber`（R3.3）。
            let rank = |kind: ResourceKind| match kind {
                ResourceKind::GoldMine => 0u8,
                ResourceKind::Tree => 1u8,
            };
            if best.is_none_or(|(best_distance, best_kind, _)| {
                (rank(kind), distance) < (rank(best_kind), best_distance)
            }) {
                let id = EntityId::new(entity.id)?;
                best = Some((distance, kind, id));
            }
        }
        if best.is_none() && !self.selection.is_empty() {
            if let Some((distance, _, detail)) = nearest {
                log::info!(
                    target: "w3_client",
                    "resource pick miss: point=[{:.0},{:.0}] nearest_distance={:.0} nearest={} scope=presentation_only",
                    point[0],
                    point[1],
                    distance,
                    detail
                );
            }
        }
        let (distance, kind, id) = best?;
        if !self.selection.is_empty() {
            log::info!(
                target: "w3_client",
                "resource pick hit: point=[{:.0},{:.0}] kind={:?} id={} distance={:.0} scope=presentation_only",
                point[0],
                point[1],
                kind,
                id.value(),
                distance
            );
        }
        Some((kind, id))
    }

    /// 从当前选中集合筛出己方工人（只读定义表判据 + 可移动性分层判据）。
    ///
    /// 优先由装配期 `entity_defs` 查 `CommandCatalog::kind_of` 判 `Worker`；
    /// 未登记定义时保守按「己方存活、可移动」兼容既有合成夹具，
    /// 建筑 / 金矿 / 树木一律排除（R1.4 / R13.6）。
    fn selected_workers(&self, view: &WorldView, movability: &MovabilityMap) -> Vec<EntityId> {
        let effective = effective_movability(movability, view);
        filter_movable(&self.selection, &effective)
            .into_iter()
            .filter(|&id| {
                view.entities.iter().any(|entity| {
                    entity.id == id
                        && entity.alive
                        && entity.owner == self.local_player
                        && entity.speed != 0
                })
            })
            .filter(|&id| {
                self.entity_defs
                    .get(&id)
                    .is_none_or(|&def_id| self.catalog.kind_of(def_id) == CardKind::Worker)
            })
            .filter_map(EntityId::new)
            .collect()
    }

    fn first_selected(&self) -> Option<EntityId> {
        self.selection
            .iter()
            .copied()
            .next()
            .and_then(EntityId::new)
    }

    /// 处理一个归一化输入动作，返回需要提交的命令（可能为空）。
    ///
    /// `view` / `events` / `movability` 都是只读输入；事件仅用于展示，
    /// 不参与命令生成。`movability` 是装配期由 client 侧冻结定义
    /// `UnitDef.speed_raw` 派生的表现层只读映射，只用于群体 `Move` 过滤
    /// （design D1），MUST NOT 进入权威状态 / 状态哈希 / 快照。
    /// 提交失败由宿主显式报告，本层对不满足前置条件的动作显式返回错误。
    pub fn apply(
        &mut self,
        action: InputAction,
        view: &WorldView,
        mapper: &ScreenMapper,
        _events: &[Event],
        movability: &MovabilityMap,
    ) -> Result<Vec<ClientCommand>, InputError> {
        self.no_movable_target = false;
        // 每次输入先按「当前卡 + 选中集合」重建键→action 表，键盘与
        // 命令卡点击都归一化进本方法、共用唯一命令生成处（D1 / D5）。
        self.refresh_card();
        match action {
            InputAction::SelectStart(point) => {
                self.drag_start = Some(point);
                self.drag_current = Some(point);
                Ok(Vec::new())
            }
            InputAction::SelectDrag(point) => {
                if self.drag_start.is_some() {
                    self.drag_current = Some(point);
                }
                Ok(Vec::new())
            }
            InputAction::SelectEnd(point) => {
                self.drag_current = Some(point);
                self.commit_selection(view, mapper);
                // 新选中结果必须立即生效，不能沿用上一个实体的子菜单或键表。
                self.submenu_stack.clear();
                self.refresh_card();
                // 选中是表现层状态：不生成命令、哈希不变。
                Ok(Vec::new())
            }
            InputAction::ContextAction(point) => {
                // 右键与键盘 `M` / `A` 瞄准定点共用同一命令生成处：
                // 拾取中立资源点 → 既有 `Gather` / `HarvestLumber`；
                // 拾取敌方 → 既有 `Attack`，否则 → 经 R1.4 分层过滤的
                // 既有 `Move`（D2 / D5 / R13.6 / C3）。
                self.context_commands(point, view, mapper, movability, GroundCommand::Move)
            }
            InputAction::Cast(point) => {
                let caster = self.first_selected().ok_or(InputError::NoSelection)?;
                let target = self
                    .pick_enemy(view, mapper, point)
                    .ok_or(InputError::NoTarget)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::Cast {
                        caster,
                        ability: DEFAULT_ABILITY,
                        target,
                    },
                )])
            }
            InputAction::Train => {
                let producer = self.first_selected().ok_or(InputError::NoSelection)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::Train {
                        producer,
                        unit_def: DEFAULT_UNIT_DEF,
                        is_building: false,
                    },
                )])
            }
            InputAction::CancelTrain => {
                let producer = self.first_selected().ok_or(InputError::NoSelection)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::CancelTrain { producer, index: 0 },
                )])
            }
            InputAction::Gather => self.gather_commands(view),
            InputAction::Build => {
                let producer = self.first_selected().ok_or(InputError::NoSelection)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::Train {
                        producer,
                        unit_def: COMPAT_BUILD_UNIT_DEF,
                        is_building: true,
                    },
                )])
            }
            InputAction::Stop => self.stop_commands(view),
            InputAction::HoldPosition => self.hold_position_commands(view, movability),
            InputAction::AssignGroup(group) => {
                self.groups.insert(group, self.selection.clone());
                Ok(Vec::new())
            }
            InputAction::SelectGroup(group) => {
                if let Some(members) = self.groups.get(&group) {
                    self.selection = members.clone();
                }
                Ok(Vec::new())
            }
            InputAction::Hotkey(key) => {
                // 键盘与命令卡点击都归一化到此：查当前卡键表得既有命令面
                // 动作，未绑定字母显式不生成命令（不静默降级）。
                let command = self.key_actions.get(&key).copied();
                log::info!(
                    target: "w3_client",
                    "hotkey resolved: key={} card={:?} selection={} bound={:?} scope=presentation_only",
                    key,
                    self.current_card,
                    self.selection.len(),
                    command
                );
                match command {
                    Some(command) => self.apply_card_command(command, view, movability),
                    None => Ok(Vec::new()),
                }
            }
            InputAction::CardSlot(slot) => {
                // 与 HUD `derive_command_card` 同源：按选中首个实体定义取真值卡，
                // 缺真值时回落编译期目录卡；格位下标直接还原按钮命令。
                let primary_def = self
                    .selection
                    .iter()
                    .filter_map(|id| self.entity_defs.get(id).copied())
                    .next();
                let command = match primary_def {
                    Some(def_id) => self
                        .catalog
                        .card_for_def(def_id, self.current_card)
                        .at(slot)
                        .map(|button| button.command),
                    None => self
                        .catalog
                        .card(self.current_card)
                        .at(slot)
                        .map(|button| button.command),
                };
                log::info!(
                    target: "w3_client",
                    "card slot resolved: slot={} card={:?} selection={} def={:?} command={:?} scope=presentation_only",
                    slot,
                    self.current_card,
                    self.selection.len(),
                    primary_def,
                    command
                );
                match command {
                    Some(command) => self.apply_card_command(command, view, movability),
                    None => Ok(Vec::new()),
                }
            }
            InputAction::MoveAim => self.apply_card_command(CardCommand::MoveAim, view, movability),
            InputAction::AttackAim => {
                self.apply_card_command(CardCommand::AttackAim, view, movability)
            }
            InputAction::PatrolAim => {
                self.apply_card_command(CardCommand::PatrolAim, view, movability)
            }
            InputAction::AimPoint(point) => self.aim_point(point, view, mapper, movability),
            InputAction::CancelMenu => {
                self.cancel_menu();
                Ok(Vec::new())
            }
            InputAction::CycleSubgroup => {
                self.cycle_subgroup();
                Ok(Vec::new())
            }
            InputAction::SetQueue(append) => {
                self.queue_append = append;
                Ok(Vec::new())
            }
        }
    }

    // ---- 以下为表现层只读派生辅助方法：命令仍只经既有命令面产出 ----

    /// 右键地面 / 敌方目标与键盘 `M` / `A` / `P` 瞄准定点共用的唯一命令生成处。
    ///
    /// 拾取到中立金矿 / 树木时，选中的己方工人分别走既有 `Gather` /
    /// `HarvestLumber`（R1.4 / R3.3）；拾取到敌方单位一律走既有 `Attack`
    /// （指定目标入口，R1.3 / R13.2）；点地面按 `ground` 产出 `Move` /
    /// `AttackMove` / `Patrol` 三者之一：
    /// `A` 点地面 MUST 产出 `AttackMove`（R13.2:279 的 `[待核]` 语义由
    /// P19 承接，不再空命令）、`P` 点地面产出 `Patrol`（R13.2:273）。
    /// 全部地面命令经 `effective_movability` 分层判据 + `filter_movable`
    /// 过滤，建筑 / 金矿 / 树木 / 运行时建筑 MUST NOT 生成任何地面命令
    /// （R1.4 / R13.6 / C3），落点按筛后集合稳定 `EntityId` 顺序分配。
    fn context_commands(
        &mut self,
        point: [f64; 2],
        view: &WorldView,
        mapper: &ScreenMapper,
        movability: &MovabilityMap,
        ground: GroundCommand,
    ) -> Result<Vec<ClientCommand>, InputError> {
        if self.selection.is_empty() {
            return Err(InputError::NoSelection);
        }
        let selected: Vec<EntityId> = self
            .selection
            .iter()
            .copied()
            .filter_map(EntityId::new)
            .collect();
        let view_resources = view
            .entities
            .iter()
            .filter(|entity| {
                entity.alive
                    && entity.owner != self.local_player
                    && self.resource_targets.kind_of(entity.id).is_some()
            })
            .count();
        log::info!(
            target: "w3_client",
            "context command resolve: point=[{:.0},{:.0}] selection={} mines={} trees={} view_resources={} view_entities={} scope=presentation_only",
            point[0],
            point[1],
            selected.len(),
            self.resource_targets.mines.len(),
            self.resource_targets.trees.len(),
            view_resources,
            view.entities.len()
        );
        // 右键中立资源点优先于敌方拾取与地面命令：只有己方工人生成
        // `Gather` / `HarvestLumber`，建筑 / 金矿 / 树木绝不生成 `Move`
        // （R1.4 / R3.3 / design D2）。
        if let Some((kind, target)) = self.pick_resource(view, mapper, point) {
            let workers = self.selected_workers(view, movability);
            if workers.is_empty() {
                log::warn!(
                    target: "w3_client",
                    "no worker selected for resource target: reason=immovable_or_non_worker selected={} target={}",
                    self.selection.len(),
                    target.value()
                );
                self.no_movable_target = true;
                return Ok(Vec::new());
            }
            return Ok(workers
                .into_iter()
                .map(|worker| match kind {
                    ResourceKind::GoldMine => self.gameplay(
                        view,
                        GameplayCommandKind::Gather {
                            unit: worker,
                            mine: target,
                        },
                    ),
                    ResourceKind::Tree => self.gameplay(
                        view,
                        GameplayCommandKind::HarvestLumber {
                            worker,
                            tree: target,
                        },
                    ),
                })
                .collect());
        }
        if let Some(target) = self.pick_enemy(view, mapper, point) {
            return Ok(selected
                .into_iter()
                .map(|attacker| self.simulation(view, CommandKind::Attack { attacker, target }))
                .collect());
        }
        let (x, y) = mapper.freeze_point(point)?;
        // 群体命令用分层判据产出的有效映射过滤（design D2 / D3）：
        // frame-0 已登记项原样保留，运行时动态实体由只读视图 speed
        // 补齐；建筑 / 金矿 / 树木 / 运行时建筑在此被筛除，落点按
        // 筛后集合的稳定 EntityId 顺序分配，不因过滤改变。有效映射
        // 每次从当前只读视图现算，不持久化、不进权威状态。
        let effective = effective_movability(movability, view);
        let movers: Vec<EntityId> = filter_movable(&self.selection, &effective)
            .into_iter()
            .filter_map(EntityId::new)
            .collect();
        if movers.is_empty() {
            // 全为不可移动实体：不生成空命令、不改权威状态 / 哈希，
            // 以英文结构化日志明确报告并置反馈位（表现层只读）。
            log::warn!(
                target: "w3_client",
                "no movable target in selection: reason=all_immovable selected={}",
                self.selection.len()
            );
            self.no_movable_target = true;
            return Ok(Vec::new());
        }
        // 多选时共用一个非 0 分组号，由内核按稳定实体 ID 分配落点。
        let group = if movers.len() > 1 {
            self.take_group()
        } else {
            0
        };
        // `append` 只来自表现层 `Shift` 队列开关；既有命令面 /
        // 排序键 / golden hash 不变（R13.4 / ADR 0002）。
        let append = self.queue_append;
        Ok(movers
            .into_iter()
            .map(|entity| {
                let kind = match ground {
                    GroundCommand::Move => CommandKind::Move {
                        entity,
                        x,
                        y,
                        group,
                        append,
                    },
                    GroundCommand::AttackMove => CommandKind::AttackMove {
                        entity,
                        x,
                        y,
                        group,
                        append,
                    },
                    GroundCommand::Patrol => CommandKind::Patrol {
                        entity,
                        x,
                        y,
                        group,
                        append,
                    },
                };
                self.simulation(view, kind)
            })
            .collect())
    }

    /// 既有 `Gather` 命令生成（键盘 `G` / 命令卡点击与既有夹具共用）。
    /// `mine` 取装配期注入的本地席位真实金矿实体；未注入为
    /// `EntityId::NONE`，回落既有全局近似、既有入口逐字节不变。
    fn gather_commands(&mut self, view: &WorldView) -> Result<Vec<ClientCommand>, InputError> {
        if self.selection.is_empty() {
            return Err(InputError::NoSelection);
        }
        let selected: Vec<EntityId> = self
            .selection
            .iter()
            .copied()
            .filter_map(EntityId::new)
            .collect();
        let mine = self.local_mine;
        Ok(selected
            .into_iter()
            .map(|unit| self.gameplay(view, GameplayCommandKind::Gather { unit, mine }))
            .collect())
    }

    /// 既有 `Stop` 命令生成（`S` 只做 Stop，MUST NOT 合并 Hold，R13.2）。
    fn stop_commands(&mut self, view: &WorldView) -> Result<Vec<ClientCommand>, InputError> {
        if self.selection.is_empty() {
            return Err(InputError::NoSelection);
        }
        let selected: Vec<EntityId> = self
            .selection
            .iter()
            .copied()
            .filter_map(EntityId::new)
            .collect();
        Ok(selected
            .into_iter()
            .map(|entity| self.simulation(view, CommandKind::Stop { entity }))
            .collect())
    }

    /// `H` 保持位置命令生成（R13.2:272 / R13.2:280）。
    ///
    /// 产出 `HoldPosition` 而非 `Stop`，两者 MUST NOT 合并。与 `M` / `A` /
    /// `P` 一样复用 R1.4 / R13.6 的 `effective_movability` + `filter_movable`
    /// 分层判据：建筑 / 金矿 / 树木 / 运行时建筑 MUST NOT 出现在命令生成
    /// 集合（表现层只读派生，内核 `is_movable_entity` 另有权威兜底）。
    fn hold_position_commands(
        &mut self,
        view: &WorldView,
        movability: &MovabilityMap,
    ) -> Result<Vec<ClientCommand>, InputError> {
        if self.selection.is_empty() {
            return Err(InputError::NoSelection);
        }
        let effective = effective_movability(movability, view);
        let movers: Vec<EntityId> = filter_movable(&self.selection, &effective)
            .into_iter()
            .filter_map(EntityId::new)
            .collect();
        if movers.is_empty() {
            log::warn!(
                target: "w3_client",
                "no movable target in selection: reason=all_immovable selected={}",
                self.selection.len()
            );
            self.no_movable_target = true;
            return Ok(Vec::new());
        }
        Ok(movers
            .into_iter()
            .map(|entity| self.simulation(view, CommandKind::HoldPosition { entity }))
            .collect())
    }

    /// 执行一个定义表动作（由 `Hotkey` 翻译或显式经典键到达）。
    ///
    /// 只映射到既有命令面：`Move` / `Attack` / `Stop` 与
    /// `Gather` / `Train` / `CancelTrain`；子菜单 / 放置态只改表现层局部
    /// 状态、不生成权威命令（D1 / D3 / R13.6）。
    fn apply_card_command(
        &mut self,
        command: CardCommand,
        view: &WorldView,
        movability: &MovabilityMap,
    ) -> Result<Vec<ClientCommand>, InputError> {
        match command {
            CardCommand::MoveAim => {
                self.aim = AimState::Move;
                Ok(Vec::new())
            }
            CardCommand::AttackAim => {
                self.aim = AimState::Attack;
                Ok(Vec::new())
            }
            CardCommand::PatrolAim => {
                self.aim = AimState::Patrol;
                Ok(Vec::new())
            }
            CardCommand::HoldPosition => self.hold_position_commands(view, movability),
            CardCommand::Stop => self.stop_commands(view),
            CardCommand::Gather => self.gather_commands(view),
            CardCommand::OpenBuildMenu => {
                self.push_submenu(CardId::Build);
                Ok(Vec::new())
            }
            CardCommand::OpenTrainMenu => {
                self.push_submenu(CardId::Train);
                Ok(Vec::new())
            }
            CardCommand::TrainUnit {
                unit_def,
                is_building,
            } => {
                if is_building {
                    // 建造项转放置态，左键定点才产出既有 `Train`（R13.3）。
                    self.placement = Some(PendingPlacement {
                        unit_def,
                        is_building,
                    });
                    Ok(Vec::new())
                } else {
                    // 生产建筑训练键直接产出既有 `Train`。
                    let producer = self.first_selected().ok_or(InputError::NoSelection)?;
                    Ok(vec![self.gameplay(
                        view,
                        GameplayCommandKind::Train {
                            producer,
                            unit_def,
                            is_building: false,
                        },
                    )])
                }
            }
            CardCommand::CancelTrain => {
                let producer = self.first_selected().ok_or(InputError::NoSelection)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::CancelTrain { producer, index: 0 },
                )])
            }
            CardCommand::ShopItem { item_def } => {
                // 商店格只映射到既有 `BuyItem` 命令面，绝不误发 `Gather`（R13.1 / R9.1）。
                let unit = self.first_selected().ok_or(InputError::NoSelection)?;
                Ok(vec![self.gameplay(
                    view,
                    GameplayCommandKind::BuyItem {
                        unit,
                        item: item_def,
                    },
                )])
            }
        }
    }

    /// 子菜单入口入栈，并立即按栈顶重建键表（下一次 `apply` 的
    /// `refresh_card` 也会重建、结果一致）：使同一字母随卡切换、旧卡
    /// 绑定失效，且 getter 能即时反映当前卡（R13.2 / R13.3）。
    fn push_submenu(&mut self, card: CardId) {
        self.submenu_stack.push(card);
        self.current_card = card;
        self.key_actions.clear();
        self.key_actions = self.catalog.key_actions(card);
    }

    /// 瞄准 / 放置态下的左键定点。
    ///
    /// 放置态 → 产出既有 `Train { is_building: true }`；移动瞄准 → 复用
    /// `context_commands`（R1.4 过滤）；攻击瞄准 → 仅既有 `Attack` 指定
    /// 目标入口。定点后清空一次性瞄准 / 放置态，不生成新命令变体。
    fn aim_point(
        &mut self,
        point: [f64; 2],
        view: &WorldView,
        mapper: &ScreenMapper,
        movability: &MovabilityMap,
    ) -> Result<Vec<ClientCommand>, InputError> {
        if let Some(placement) = self.placement.take() {
            self.aim = AimState::None;
            let producer = self.first_selected().ok_or(InputError::NoSelection)?;
            // 既有 `Train` 命令面不携带放置坐标，定点只作表现层触发；
            // 坐标不进权威状态、不改哈希 / 快照（R13.3 / ADR 0002）。
            return Ok(vec![self.gameplay(
                view,
                GameplayCommandKind::Train {
                    producer,
                    unit_def: placement.unit_def,
                    is_building: placement.is_building,
                },
            )]);
        }
        match self.aim {
            AimState::Move => {
                self.aim = AimState::None;
                self.context_commands(point, view, mapper, movability, GroundCommand::Move)
            }
            AimState::Attack => {
                self.aim = AimState::None;
                self.context_commands(point, view, mapper, movability, GroundCommand::AttackMove)
            }
            AimState::Patrol => {
                self.aim = AimState::None;
                self.context_commands(point, view, mapper, movability, GroundCommand::Patrol)
            }
            AimState::None => Ok(Vec::new()),
        }
    }

    /// `Esc` 取消：清空子菜单栈 / 放置态 / 瞄准态 / 队列，不生成命令，
    /// 并立即回主卡重建键表（R13.3）。
    fn cancel_menu(&mut self) {
        self.submenu_stack.clear();
        self.placement = None;
        self.aim = AimState::None;
        self.queue_append = false;
        self.refresh_card();
    }

    /// `Tab` 混编同类型子组切换：按装配层 `DefId` 把选中集合分子组，
    /// 游标循环后把表现层 `selection` 收窄到当前子组。命令分发仍按
    /// R1.4 过滤（建筑进入子组也不响应 `Move`）。不改权威状态 / 哈希。
    fn cycle_subgroup(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        let mut groups: BTreeMap<u32, BTreeSet<u64>> = BTreeMap::new();
        for &id in &self.selection {
            let key = self.entity_defs.get(&id).copied().unwrap_or(0);
            groups.entry(key).or_default().insert(id);
        }
        let subgroups: Vec<&BTreeSet<u64>> = groups.values().collect();
        if subgroups.len() <= 1 {
            return;
        }
        self.subgroup_cursor = (self.subgroup_cursor + 1) % subgroups.len();
        self.selection = subgroups[self.subgroup_cursor].clone();
    }
}
