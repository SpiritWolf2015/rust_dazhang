//! 真实窗口宿主应用（B2：累加器节拍接入 winit 事件循环；tasks 4.1、7.3）。
//!
//! [`ClientApp`] 组合复用 `w3-render` 的 [`GpuContext`] / [`Scene`] / [`Camera`]
//! 与 [`FrameProducer`] 接缝（design D1 CARP、D6），本地模式用
//! [`FixedStepClient`]、联机模式用 [`crate::net_driver::NetSessionDriver`]，
//! 两者实现同一 [`StepDriver`] trait，共用同一呈现管线。
//!
//! **时钟归客户端宿主**（design D2 SRP）：[`HostClock`] 是唯一使用墙钟
//! （`std::time::Instant`）的地方，只把经过的纳秒换算成**整数 tick** 后喂给
//! [`FixedStepClient::advance`]；累加器为纯整数状态机，决定本轮推进多少个
//! 整数逻辑帧，并逐个调用**无参** `RtsMatch::step()`。
//!
//! 硬红线：
//! - `RedrawRequested` / VSync / GPU 耗时 MUST NOT 决定逻辑帧数（节拍在
//!   `about_to_wait` 累计，呈现只读）；
//! - `WindowEvent::Resized` 只更新 aspect 与交换链，MUST NOT 触发 `step()`；
//! - 墙钟 `Instant` 只存在于本宿主层，MUST NOT 进入 `w3-core`、状态哈希或快照；
//! - 命令只经 `submit_command` / `submit_gameplay_command` 提交，失败显式报错；
//! - HUD 只读，选中集合 / 相机位姿 / 累加器余数一律表现层专属。

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use egui_wgpu::ScreenDescriptor;
use w3_content::{RgbaImage, TextureArrayBuilder};
use w3_core::{CommandError, DefId, EntityId, Event, GameplayCommandError, Snapshot, WorldView};
use w3_render::{
    BakedModel, BillboardNodeGroup, Camera, FrameInput, FrameProducer, GpuContext, ModelLibrary,
    RenderError, RenderFogVisibility, Scene, SceneVertex, SceneViewport, StaticMarker, TeamPalette,
    TerrainMesh, TerrainTextureLayers,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::accumulator::{FrameAdvance, TICKS_PER_SECOND};
use crate::behavior_evidence::BehaviorEvidence;
use crate::camera::{
    CameraAction, CameraState, OPENING_PAN, OPENING_ZOOM, PAN_STEP, YAW_STEP, ZOOM_STEP,
};
use crate::client::FixedStepClient;
use crate::faction::FactionSelection;
use crate::fdf_layout::{FdfFallback, FdfLayout};
use crate::fog::FogGrid;
use crate::hud::{self, HudAssets, HudModel, HudSkinTextures, MinimapBackdrop, minimap_backdrop};
use crate::i18n::{Texts, ZH};
use crate::input::{
    AimState, ClientCommand, InputAction, InputError, InputState, LOCAL_PLAYER, MovabilityMap,
    ResourceTargets, ScreenMapper,
};
use crate::melee::EntityKind;
use crate::melee::command_card::CommandCatalog;
use crate::real_map::HudSkinImages;
use crate::runtime_model_catalog::{RuntimeModelCatalog, build_blight_vertices, load_blight_image};
use crate::runtime_models::RuntimeModelPlan;
use crate::viewport::{ContentViewport, ViewportLayout};

const NANOS_PER_SECOND: u128 = 1_000_000_000;
/// 真实小地图底图的降采样网格边长：与运行时栅格化 256×256 画布 1:1，
/// Nearest 不拉伸（纯表现层参数，不进权威状态 / 哈希）。程序化降级底仍用
/// `MINIMAP_PROCEDURAL_GRID=32`，两者不混用。
const MINIMAP_RASTER_GRID: usize = crate::minimap_raster::MINIMAP_RASTER_SIZE;

/// F1..F9 映射到编组编号（表现层，不进权威状态）。
fn assign_group_number(key: KeyCode) -> Option<u8> {
    match key {
        KeyCode::F1 => Some(1),
        KeyCode::F2 => Some(2),
        KeyCode::F3 => Some(3),
        KeyCode::F4 => Some(4),
        KeyCode::F5 => Some(5),
        KeyCode::F6 => Some(6),
        KeyCode::F7 => Some(7),
        KeyCode::F8 => Some(8),
        KeyCode::F9 => Some(9),
        _ => None,
    }
}

/// 数字键 1..9 映射到按组选择编号。
fn select_group_number(key: KeyCode) -> Option<u8> {
    match key {
        KeyCode::Digit1 => Some(1),
        KeyCode::Digit2 => Some(2),
        KeyCode::Digit3 => Some(3),
        KeyCode::Digit4 => Some(4),
        KeyCode::Digit5 => Some(5),
        KeyCode::Digit6 => Some(6),
        KeyCode::Digit7 => Some(7),
        KeyCode::Digit8 => Some(8),
        KeyCode::Digit9 => Some(9),
        _ => None,
    }
}

/// 宿主错误；错误文本一律英文（CODEBUDDY.md §3）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientError {
    /// 普通命令被内核拒绝。
    Command(CommandError),
    /// 玩法命令被内核拒绝。
    Gameplay(GameplayCommandError),
    /// 输入翻译前置条件不满足。
    Input(InputError),
    /// 网络提交 / 轮询失败（详情以英文结构化 `key=value` 日志输出）。
    Network,
    /// 只读会话（待补发 / 追帧 / 降级观战席位）拒绝提交命令，避免破坏 lockstep。
    ReadOnly,
}

impl std::fmt::Display for ClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Command(error) => write!(f, "command rejected: {error:?}"),
            Self::Gameplay(error) => write!(f, "gameplay command rejected: {error}"),
            Self::Input(error) => write!(f, "input rejected: {error}"),
            Self::Network => f.write_str("network input failed"),
            Self::ReadOnly => f.write_str("input rejected: read-only session"),
        }
    }
}

/// 宿主时钟：把墙钟增量换算成整数 tick 的**唯一**位置（宿主层）。
///
/// 内部只做整数纳秒运算（无浮点、无 delta 传给 `step()`）。`Instant` 不外泄，
/// 换算结果 `u64` tick 是纯整数，喂给累加器后由累加器决定逻辑帧数。
#[derive(Debug, Default)]
pub struct HostClock {
    last: Option<Instant>,
    carry_nanos: u128,
}

impl HostClock {
    /// 创建未启动的宿主时钟（首次 `poll_ticks` 返回 0）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 取走自上次调用以来累计的整数 tick 数。
    ///
    /// 墙钟只在此处读取；`carry_nanos` 保留不足一个 tick 的余数，避免
    /// 长时间运行的整数截断漂移。全程无浮点运算。
    pub fn poll_ticks(&mut self) -> u64 {
        let now = Instant::now();
        let delta_nanos = match self.last {
            Some(last) => now.saturating_duration_since(last).as_nanos(),
            None => 0,
        };
        self.last = Some(now);
        let scaled = delta_nanos
            .saturating_mul(TICKS_PER_SECOND as u128)
            .saturating_add(self.carry_nanos);
        let ticks = scaled / NANOS_PER_SECOND;
        self.carry_nanos = scaled % NANOS_PER_SECOND;
        ticks.min(u64::MAX as u128) as u64
    }
}

/// 本地与联机共用的呈现管线驱动接缝（design D6 / LSP）。
///
/// 累加器 / 时钟归客户端宿主；`FrameProducer` 只负责交出当前只读视图与
/// 事件拷贝，MUST NOT 推进模拟。联机模式的
/// [`crate::net_driver::NetSessionDriver`] 实现本 trait 即可复用同一
/// [`ClientApp`]，网络帧到达 MUST NOT 驱动累加器。
pub trait StepDriver: FrameProducer {
    /// 按整数 tick 推进累加器（由累加器调用无参 `step()`）。
    fn advance_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance;
    /// 只经两个公开提交入口入队命令；失败显式返回错误。
    fn enqueue(&mut self, command: ClientCommand) -> Result<(), ClientError>;
    /// 只读视图（用于输入命中测试与 HUD，不推进模拟）。
    fn view(&self) -> WorldView;
    /// 只读快照拷贝（用于 HUD 资源 / 生产队列，不推进模拟）。
    fn snapshot(&self) -> Snapshot;
    /// 真实规则下的当前移动资格；合成夹具返回空，沿用其装配与速度判据。
    fn authority_movability(&self, _view: &WorldView) -> Option<MovabilityMap> {
        None
    }

    /// 已绑定的本席（Melee Welcome）；默认 `None` 为本地 / 普通联机夹具。
    ///
    /// 只作表现层只读身份提示，MUST NOT 推进模拟、改命令排序或进状态哈希。
    fn bound_seat(&self) -> Option<u8> {
        None
    }
}

pub(crate) fn authority_movability(
    sim: &w3_core::RtsMatch,
    view: &WorldView,
) -> Option<MovabilityMap> {
    let rules = sim.definitions().melee_mechanisms();
    rules.combat.rooted_ancients_block_move.then(|| {
        view.entities
            .iter()
            .map(|entity| {
                let can_move =
                    w3_core::EntityId::new(entity.id).is_some_and(|id| sim.is_movable_entity(id));
                (entity.id, can_move)
            })
            .collect()
    })
}

impl StepDriver for FixedStepClient {
    fn advance_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        self.advance(elapsed_ticks)
    }

    fn enqueue(&mut self, command: ClientCommand) -> Result<(), ClientError> {
        match command {
            ClientCommand::Simulation(command) => self
                .submit_command(command)
                .map(|_| ())
                .map_err(ClientError::Command),
            ClientCommand::Gameplay(command) => self
                .submit_gameplay_command(command)
                .map(|_| ())
                .map_err(ClientError::Gameplay),
        }
    }

    fn authority_movability(&self, view: &WorldView) -> Option<MovabilityMap> {
        authority_movability(self.sim(), view)
    }

    fn view(&self) -> WorldView {
        self.sim().read_view()
    }

    fn snapshot(&self) -> Snapshot {
        self.sim().capture_snapshot()
    }
}

/// 真实 winit 窗口应用：装配固定步进、输入、HUD、相机与 egui。
pub struct ClientApp<P: StepDriver> {
    driver: P,
    scene: Scene,
    terrain: TerrainMesh,
    library: ModelLibrary,
    start_locations: BTreeSet<u64>,
    camera: CameraState,
    input: InputState,
    hud_assets: HudAssets,
    texts: Texts,
    /// 真实小地图底图的 CPU 降采样颜色网格（纯表现层，注入后 HUD 只读绘制）。
    minimap_backdrop: Option<MinimapBackdrop>,
    terrain_minimap_backdrop: Option<MinimapBackdrop>,
    /// 装配层注入的小地图静态图标规格（世界单位，表现层只读）。
    minimap_icon_specs: Vec<crate::minimap_raster::MinimapIconSpec>,
    /// 装配层注入的实体类型标签（表现层专属，不进权威状态 / 哈希 / 快照）。
    entity_kinds: BTreeMap<u64, EntityKind>,
    /// 装配层注入的可移动性只读映射（由 client 侧冻结定义 `speed_raw`
    /// 派生，design D1）。表现层专属，MUST NOT 进权威状态 / 哈希 / 快照。
    /// 未注入时为空映射，沿用既有「未登记实体视为可移动」行为。
    movability: MovabilityMap,
    /// 装配层注入的 `EntityId → DefId` 只读关联（表现层专属，供 HUD
    /// 命令卡按定义表派生；MUST NOT 进权威状态 / 状态哈希 / 快照，tasks 1.4）。
    entity_defs: BTreeMap<u64, DefId>,
    /// 当前对局注入的命令卡目录（FNV 单路径装配接缝）。`None` 时输入翻译层
    /// 保持 `CommandCatalog::standard()` 与按族 A 组夹具目录；纯表现层只读
    /// 状态，MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002）。
    command_catalog: Option<CommandCatalog>,
    /// 开局前选族（表现层本地只读状态，Q1）。确认后由装配层用同一份
    /// `FactionSelection` 经 `MeleeSetup::with_races` 派生开局；本字段
    /// MUST NOT 进权威状态 / 状态哈希 / 快照 / `first_difference()`（ADR 0002）。
    faction: FactionSelection,
    /// 是否显示开局前选族 overlay（`playable.rs` 冒烟窗口不注入，Q1 / D8）。
    faction_overlay: bool,
    /// 命令卡点击待翻译的输入动作（表现层，在 GPU 借用结束后提交）。
    pending_input_action: Option<InputAction>,
    /// 选族 overlay 的待应用结果（表现层，在 GPU 借用结束后经
    /// `apply_faction_selection` 统一装配，与 `pending_input_action` 同一
    /// 收口模式；MUST NOT 反写模拟状态 / 进哈希 / 快照，ADR 0002）。
    pending_faction_selection: Option<FactionSelection>,
    /// 真实模型贴图数组（上传 GPU `texture_2d_array`，纯表现层）。
    textures: Option<w3_content::TextureArray>,
    /// 装配层注入的本机 HUD 皮肤 PNG（上传前暂存的纯表现层 CPU 数据）。
    /// 运行时读取玩家本机 `local_data/`，仓库零资产（ADR 0001）。
    hud_skin_images: HudSkinImages,
    /// 已上传的 egui 皮肤纹理句柄；`TextureHandle` drop 会释放纹理，
    /// 故 MUST 由 `ClientApp` 持有到窗口结束，不能只在局部作用域借用。
    hud_skin_handles: Vec<egui::TextureHandle>,
    /// 本机导出命令卡 / 英雄 / 背包图标路径 → 动态图标表下标（稳定序）。
    command_icon_indices: BTreeMap<String, usize>,
    /// 暂存的动态图标 RGBA8 图像（按稳定路径序上传，缺项显式报告）。
    command_icon_images: BTreeMap<String, RgbaImage>,
    /// 本机导出 PNG 的单位 / 命令回退图标（按语义键稳定序上传）。
    fallback_icon_images: BTreeMap<&'static str, RgbaImage>,
    /// 本机导出表的单位展示名与护甲（表现层只读查表，不进哈希）。
    unit_info: crate::unit_labels::UnitInfoTable,

    window: Option<Arc<Window>>,
    gpu: Option<GpuContext>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    egui_renderer: Option<egui_wgpu::Renderer>,

    /// 唯一墙钟，只在宿主层用于换算整数 tick。
    clock: HostClock,
    cursor: [f64; 2],
    dragging: bool,
    /// 每个本地视角一份的权威迷雾态 owned 只读投影（M3 / R10.1 / R10.5）。
    /// 只由 `FogGrid::observe()` 从只读快照的 `fog_of_war` 分槽权威态拷贝，
    /// 不跨帧累积、MUST NOT 另立第二套网格或反写 `RtsMatch` / 状态哈希 /
    /// 快照 / `first_difference()`（ADR 0002 §5 / D4）。
    /// `RefCell` 只服务 `hud_model(&self)` 的本地只读派生，不引入异步或并行。
    fog_grid: RefCell<FogGrid>,
    /// 地图全亮（房间 Map Revealed 选项）：每次刷新投影后把三态格强制
    /// 设为 VISIBLE。只改 owned 投影、不进权威状态 / 状态哈希 / 快照，
    /// 下一次 `observe()` 即被权威态覆盖（R10.5 / ADR 0002 §5）。
    revealed_map: bool,
    /// 迷雾 / HUD 的本地视角 `PlayerId`。默认 [`LOCAL_PLAYER`]；真实导出地图
    /// 的 `sloc` owner 投影席位为 0 / 1，联机窗口可经
    /// [`Self::with_fog_local_player`] 对齐到相机对准的己方席位。纯表现层，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照；输入翻译仍用 `InputState` 的
    /// 本地玩家口径，两者互不影响。
    fog_local_player: u8,
    /// 已从 Welcome 配置的本席（`Some` 后不再 rebase、不再重置镜头）。
    /// 纯表现层只读状态，MUST NOT 进权威状态 / 哈希 / 快照（P25 / D2）。
    local_seat: Option<u8>,
    /// 裁判观战只读形态：不绑定本席呈现身份、不翻译键鼠为命令、
    /// 不提交对局输入，只经同一帧流只读消费视图与事件（ADR 0002 §5）。
    /// 纯表现层专属，MUST NOT 进权威状态 / 哈希 / 快照。
    read_only_view: bool,
    /// 由席位起始点冻结坐标派生的一次性开局镜头平移（表现层 `f32`）。
    seat_camera_pan: Option<[f32; 2]>,
    /// 帧 0 冻结批、原始摆放来源与派生段只读投影（应用后用实际实体核对
    /// 视图绑定）。p26 派生静态摆放先占 `EntityId` 1..=N，核对须按实际
    /// 生成顺序偏移。纯表现层只读数据，MUST NOT 进权威状态 / 哈希 / 快照。
    opening_binding_source: Option<(
        Vec<w3_core::Command>,
        Vec<w3_content::UnitPlacement>,
        crate::runtime_models::DerivedPlacementSources,
        Option<crate::runtime_models::OpeningModelKeys>,
    )>,
    /// 帧 0 视图绑定是否已核对（一次性，重复 Welcome / 重绘不重复执行）。
    opening_binding_checked: bool,
    last_events: Vec<Event>,
    max_frames: u32,
    frames: u32,
    last_error: Option<ClientError>,
    /// 房间颜色覆盖（纯表现层只读）：默认恒等，未注入时呈现逐字节不变。
    /// MUST NOT 进权威状态 / 状态哈希 / 快照（ADR 0002 §5）。
    team_palette: TeamPalette,
    /// 可选本机合法导出字体目录（gitignored 配置提供，MUST NOT 入库）。
    /// 缺项由 `client_fonts` 中性回落到 `default_fonts` + ASCII 文案。
    cjk_font_dir: Option<PathBuf>,
    /// 对局 HUD 的 FDF 布局只读投影（与前置菜单同一 `fdf_dir` 装配口径）。
    /// 装配期由 `fdf_layout::load_layout` 产出一次，绘制期只经
    /// `hud_fdf::HudFdfProjection` 查表，不逐帧读文件；纯表现层 owned 数据，
    /// MUST NOT 反写权威状态 / FNV-1a 状态哈希 / v30 快照 /
    /// `first_difference()`（ADR 0002 §5）。
    hud_layout: FdfLayout,
    /// AI 行为证据只读观察层：每呈现帧复用 `StepDriver::snapshot()` 的同一份
    /// owned 只读快照拷贝派生四类事件，去重集合 / 上一帧摘要一律表现层专属，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照 / `first_difference()`
    /// （ADR 0002 §5）。与本地 / 联机两条 `StepDriver` 实现共用同一接缝。
    evidence: BehaviorEvidence,
    /// 运行时 `DefId → 真实 glTF` 数据驱动线索表（表现层只读派生）。
    runtime_catalog: Option<RuntimeModelCatalog>,
    /// `models_dir` 用于缺失资源报错时给出具体补导路径。
    models_dir: Option<PathBuf>,
    /// 统一贴图数组构建器：懒烘焙新实体模型时增量追加贴图并更新 GPU。
    texture_builder: Option<TextureArrayBuilder>,
    /// 动态实体类型键 → 真实烘焙模型（懒烘焙后同步到 `Scene`）。
    entity_models: BTreeMap<String, BakedModel>,
    /// 腐地 PNG 在统一 `TextureArray` 中的层索引。
    blight_layer: Option<f32>,
    /// 上一帧已构造的腐地格集合（稳定序，相同时不重建顶点）。
    blight_cells: BTreeSet<(i32, i32)>,
    /// 腐地派生只读诊断是否已记录一次（表现层）。
    blight_logged: bool,
    /// 本席最近金矿是否已从应用帧 0 后的只读快照补绑（表现层）。
    local_mine_bound: bool,
    /// 扎根古树 / 静止建筑实体 ID：插值 MUST 跳过，保持静止渲染。
    static_entity_ids: BTreeSet<u64>,
}

impl<P: StepDriver + 'static> ClientApp<P> {
    /// 装配应用；`max_frames` 限制呈现帧数，便于无人值守验收。
    pub fn new(driver: P, terrain: TerrainMesh, library: ModelLibrary, max_frames: u32) -> Self {
        let extent = terrain.columns.max(terrain.rows) as f64 * terrain.cell_size as f64;
        let _ = extent; // HUD 拾取映射在 `mapper` 内按当前地形实时计算
        // 只读诊断：地表 surface 分布用于核查是否误用暗色 / 腐地风格贴图。
        let mut surfaces = std::collections::BTreeMap::new();
        for vertex in &terrain.vertices {
            *surfaces.entry(vertex.surface as i32).or_insert(0usize) += 1;
        }
        log::info!(
            target: "w3_client",
            "terrain surface histogram: {:?} scope=presentation_only",
            surfaces
        );
        Self {
            driver,
            scene: Scene::default(),
            terrain,
            library,
            start_locations: BTreeSet::new(),
            camera: CameraState::default(),
            input: InputState::default(),
            hud_assets: HudAssets::degraded(),
            texts: ZH,
            minimap_backdrop: None,
            terrain_minimap_backdrop: None,
            minimap_icon_specs: Vec::new(),
            entity_kinds: BTreeMap::new(),
            // 默认空映射：群体 Move 前由 `input::effective_movability` 从只读
            // 视图 `EntityView.speed` 现算兜底，所有实体都有可移动性判据，
            // 空映射不再等价「全部可移动」缺陷态（design D5 / R1.4）。
            // 装配期定义可经 `with_movability` 注入，未注入时由兜底覆盖。
            movability: MovabilityMap::new(),
            entity_defs: BTreeMap::new(),
            command_catalog: None,
            faction: FactionSelection::default(),
            faction_overlay: false,
            pending_input_action: None,
            pending_faction_selection: None,
            textures: None,
            hud_skin_images: HudSkinImages::default(),
            hud_skin_handles: Vec::new(),
            command_icon_indices: BTreeMap::new(),
            command_icon_images: BTreeMap::new(),
            fallback_icon_images: BTreeMap::new(),
            unit_info: crate::unit_labels::UnitInfoTable::default(),
            window: None,
            gpu: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            egui_renderer: None,
            clock: HostClock::new(),
            cursor: [0.0; 2],
            dragging: false,
            cjk_font_dir: None,
            hud_layout: FdfLayout::degraded("missing_config_key"),
            fog_grid: RefCell::new(FogGrid::new(LOCAL_PLAYER)),
            revealed_map: false,
            fog_local_player: LOCAL_PLAYER,
            local_seat: None,
            read_only_view: false,
            seat_camera_pan: None,
            opening_binding_source: None,
            opening_binding_checked: false,
            last_events: Vec::new(),
            max_frames,
            frames: 0,
            last_error: None,
            team_palette: TeamPalette::default(),
            evidence: BehaviorEvidence::new(),
            runtime_catalog: None,
            models_dir: None,
            texture_builder: None,
            entity_models: BTreeMap::new(),
            blight_layer: None,
            blight_cells: BTreeSet::new(),
            blight_logged: false,
            local_mine_bound: false,
            static_entity_ids: BTreeSet::new(),
        }
    }

    /// 注入房间颜色覆盖：同时作用于 `Scene` 实例队伍色与 HUD 只读派生。
    pub fn with_team_palette(mut self, palette: TeamPalette) -> Self {
        self.scene.set_team_palette(palette);
        self.team_palette = palette;
        self
    }

    /// 注入实体类型标签（表现层数据），供命令卡 / 选择面板只读派生。
    /// 不改动既有 `new` 签名，既有入口不受影响。
    pub fn with_entity_kinds(mut self, kinds: BTreeMap<u64, EntityKind>) -> Self {
        self.entity_kinds = kinds;
        self
    }

    /// 注入可移动性只读映射（表现层数据，design D1）。
    /// 由装配期 `MeleeSetup::movability(&defs)` 从 client 侧冻结定义
    /// `UnitDef.speed_raw` 派生；群体 `Move` 只作用于该映射判定可移动的实体。
    /// 不改动既有 `new` 签名，未注入时沿用既有行为。
    pub fn with_movability(mut self, movability: MovabilityMap) -> Self {
        self.movability = movability;
        self
    }

    /// 注入装配层 `EntityId → DefId` 只读关联（表现层数据，tasks 1.4）。
    /// HUD 命令卡与 `InputState` 命令翻译键表据此按定义表派生，二者**同源**
    /// （B1 接线）：既写 HUD 显示侧的 `self.entity_defs`，也经
    /// `set_entity_defs` 注入输入翻译侧并立即重建当前卡 / 键表，消除
    /// 「显示卡已切 Worker / 翻译键表恒 Main」的两个真值源分叉。运行时
    /// 动态实体缺关联时按定义表回退通用卡；不进权威状态 / 哈希 / 快照。
    /// 不改动既有 `new` 签名，既有入口不受影响。
    pub fn with_entity_defs(mut self, defs: BTreeMap<u64, DefId>) -> Self {
        self.input.set_entity_defs(defs.clone());
        self.entity_defs = defs;
        self
    }

    /// 注入当前对局命令卡目录（FNV 单路径装配接缝）。同时把同一份目录灌入
    /// 输入翻译层，使 HUD 显示卡与「键 → 命令」翻译**同源**（B1 接线 /
    /// R13.1）；纯表现层只读状态，MUST NOT 进权威状态 / 哈希 / 快照。
    /// 不改动 `new` 签名，A 组未注入入口保持既有行为逐字节不变。
    pub fn with_command_catalog(mut self, catalog: CommandCatalog) -> Self {
        self.input.set_catalog(catalog.clone());
        self.command_catalog = Some(catalog);
        self
    }

    /// 注入本地席位金矿实体（装配期只读数据，块二十二 R3.3 / R1.5）。
    /// 转发到 [`InputState::set_local_mine`]，使交互 `Gather` 的 `mine` 指向
    /// frame-0 已 `Spawn` 的真实矿、单矿上限 / 储量耗尽在真人交互路径生效；
    /// 不改动 `new` 签名，未注入时沿用既有回落全局近似行为。表现层专属，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照。
    pub fn with_local_mine(mut self, mine: EntityId) -> Self {
        self.input.set_local_mine(mine);
        self
    }

    /// 注入只读资源点集合（金矿 / 树木），供右键真实资源点采集；
    /// 纯表现层数据，MUST NOT 进权威状态 / 状态哈希 / 快照（R1.4 / R3.3）。
    pub fn with_resource_targets(mut self, targets: ResourceTargets) -> Self {
        self.input.set_resource_targets(targets);
        self
    }

    /// 过滤联机开局中的逻辑起始点，只作用于渲染、迷雾以及输入的实体视图。
    pub fn with_start_locations(mut self, ids: BTreeSet<u64>) -> Self {
        self.start_locations = ids;
        self
    }

    fn presentation_view(&self, mut view: WorldView) -> WorldView {
        if !self.start_locations.is_empty() {
            view.entities
                .retain(|entity| !self.start_locations.contains(&entity.id));
        }
        view
    }

    /// 对齐迷雾 / HUD 的本地视角 `PlayerId` 到真实导出地图的起始席位。
    ///
    /// `sloc` owner 投影席位为 0 / 1，与联机 session 的 `<player-id>` 1 / 2
    /// 不重合；开局镜头对准 owner=0 的己方基地，若迷雾仍按 [`LOCAL_PLAYER`]
    /// 过滤，己方主城与农民会被判为「非己方且不在 VISIBLE 格」而不呈现。
    /// 调用后重建表现层 `FogGrid`，输入翻译口径不变。纯表现层只读状态，
    /// MUST NOT 进权威状态 / 状态哈希 / 快照。
    pub fn with_fog_local_player(mut self, local_player: u8) -> Self {
        self.fog_local_player = local_player;
        self.fog_grid = RefCell::new(FogGrid::new(local_player));
        self
    }

    /// 注入房间 Map Revealed 选项（地图全亮）。表现层只读，不改
    /// `FogGrid::observe()` 的整数帧派生口径、不进权威状态 / 哈希 / 快照。
    pub fn with_revealed_map(mut self, revealed: bool) -> Self {
        self.revealed_map = revealed;
        self
    }

    /// 由 Welcome 本席统一配置呈现身份与一次性开局镜头（P25 / D2）。
    ///
    /// `seat` 同时驱动：输入身份（`InputState::set_local_player`，命令
    /// `PlayerId`）、迷雾 / 小地图 / HUD 资源与命令卡的本地视角
    /// （`fog_local_player` + 重建 `FogGrid`）、以及一次性开局镜头焦点。
    /// 命令卡目录 / P24 视口与投影 / `ScreenMapper` 仍走既有同一接缝，
    /// 不建第二套呈现代码、不建第二份 `RtsMatch`。重复调用同一席位幂等，
    /// 不同席位（冲突 Welcome）显式以英文结构化日志拒绝、不 rebase。
    /// 全部为表现层只读派生，MUST NOT 进权威状态 / 哈希 / 快照（ADR 0002）。
    pub fn with_local_seat(mut self, seat: u8, camera_pan: Option<[f32; 2]>) -> Self {
        self.seat_camera_pan = camera_pan;
        self.apply_local_seat(seat);
        self
    }

    /// 一次性应用本席配置；`local_seat` 已确立后重复 Welcome 不再生效。
    pub fn apply_local_seat(&mut self, seat: u8) {
        if let Some(bound) = self.local_seat {
            if bound != seat {
                log::warn!(
                    target: "w3_client",
                    "conflicting local seat ignored: bound={} incoming={} action=no_rebase",
                    bound,
                    seat,
                );
            }
            return;
        }
        self.local_seat = Some(seat);
        self.input.set_local_player(seat);
        self.fog_local_player = seat;
        self.fog_grid = RefCell::new(FogGrid::new(seat));
        // 两路分支共用同一套开局 yaw 口径：`Some(pan)` 与 `None` 都只覆盖
        // 缩放 / 焦点，`yaw` 停在 `CameraState::default()`，夹具专用 -52°
        // MUST NOT 经 else 分支进入真窗口呈现路径。
        // 唯一换算接缝：`seat_camera_pan` / `OPENING_PAN` 是绝对世界焦点，
        // `Camera::eye_and_target` 的 pan 是相对地形中心的平移；`Some(pan)`
        // 与 `None` 两路、`with_local_seat` 与 `sync_local_seat` 每帧入口
        // 都经此处，夹具 MUST NOT 各自再补一次地形中心。
        let focus = self.seat_camera_pan.unwrap_or(OPENING_PAN);
        let pan = crate::camera::opening_focus_pan(focus, &self.terrain);
        self.camera.set_initial_view(OPENING_ZOOM, pan);
        log::info!(
            target: "w3_client",
            "local seat configured: seat={} scope=presentation_only",
            seat,
        );
    }

    /// 已配置的本席（验收 / 诊断用，纯表现层只读）。
    pub fn local_seat(&self) -> Option<u8> {
        self.local_seat
    }

    /// 注入裁判观战只读形态（`false` 时既有真人形态逐字节不变）。
    ///
    /// 只读形态下 `sync_local_seat` 不把观战席当成本席、
    /// `apply_input` 显式返回 `ClientError::ReadOnly`，窗口仍复用同一
    /// `StepDriver` 帧流 / `Scene` / `GpuContext` 呈现管线。
    pub fn with_read_only_view(mut self, read_only: bool) -> Self {
        self.read_only_view = read_only;
        self
    }

    /// 当前是否为裁判观战只读形态（验收 / 诊断用，纯表现层只读）。
    pub fn is_read_only_view(&self) -> bool {
        self.read_only_view
    }

    /// 注入帧 0 冻结批、原始摆放来源与派生段只读投影，供应用后用实际实体
    /// 核对视图绑定。
    ///
    /// 只记录同一冻结批的稳定顺序、来源与内核实际生成的派生实体 ID，不预测
    /// `EntityId` 起始值、不建第二套呈现代码、不反写权威状态
    /// （P25 / D2 / D6 / p26）。
    pub fn with_opening_binding_source(
        mut self,
        commands: Vec<w3_core::Command>,
        placements: Vec<w3_content::UnitPlacement>,
        derived: crate::runtime_models::DerivedPlacementSources,
    ) -> Self {
        self.opening_binding_source = Some((commands, placements, derived, None));
        self
    }

    /// 按同一经典帧 0 来源核对模型绑定，不从席位代表键猜模型。
    pub fn with_classic_binding_source(
        mut self,
        opening: crate::melee::classic_opening::ClassicOpening,
        placements: Vec<w3_content::UnitPlacement>,
        derived: crate::runtime_models::DerivedPlacementSources,
    ) -> Self {
        self.opening_binding_source = Some((
            opening.batch.commands,
            placements,
            derived,
            Some(opening.keys),
        ));
        self
    }

    /// 帧 0 应用后用实际已生成实体核对视图绑定；只核对一次。
    ///
    /// 只读 `WorldView` 与 `ModelLibrary`，失败以英文 `key=value` 明确报告，
    /// 不静默降级、不改镜头 / 哈希 / 快照、不推进模拟。
    fn verify_opening_binding_once(&mut self) {
        if self.opening_binding_checked || self.opening_binding_source.is_none() {
            return;
        }
        let view = self.driver.view();
        if view.tick == 0 {
            return;
        }
        self.opening_binding_checked = true;
        let Some((commands, placements, derived, keys)) = self.opening_binding_source.as_ref()
        else {
            return;
        };
        match crate::runtime_models::verify_opening_models(
            &self.library,
            commands,
            &view,
            placements,
            derived,
            keys.as_ref(),
        ) {
            Ok(verified) => log::info!(
                target: "w3_client",
                "opening binding audit passed: tick={} verified={} scope=presentation_only",
                view.tick,
                verified,
            ),
            Err(error) => log::error!(
                target: "w3_client",
                "opening binding audit failed: tick={} error={}",
                view.tick,
                error,
            ),
        }
    }

    /// 从驱动读取已绑定本席并只配置一次（每帧入口，真窗口 `about_to_wait`
    /// 与零资产 CPU 回归共用同一条链）；重复 Welcome 不 rebase / 不改镜头。
    ///
    /// `Some(pan)` / `None` 两路分支共用单套开局 yaw，夹具专用 -52° MUST NOT
    /// 经本入口进入真窗口呈现路径。纯表现层，不推进模拟 / 不改哈希快照。
    pub fn sync_local_seat(&mut self) {
        // 裁判观战席 0 不是权威席，MUST NOT 被当成本席配置输入身份。
        if self.read_only_view {
            return;
        }
        if self.local_seat.is_none() {
            if let Some(seat) = self.driver.bound_seat() {
                self.apply_local_seat(seat);
            }
        }
    }

    /// 注入开局前选族（表现层本地只读状态，Q1），并启用窗口内 egui
    /// 选族 overlay、按本地族只读查表刷新命令卡目录（Q2）。
    ///
    /// `MeleeSetup` 已在 example 装配期由同一份 `FactionSelection` 经
    /// `with_races` 派生；本 builder 只把表现层状态带给 HUD 与输入翻译层，
    /// MUST NOT 反写模拟状态、不进 FNV-1a 状态哈希 / 快照（ADR 0002）。
    /// 不改动 `new` 签名，`playable.rs` 冒烟窗口不调用即保持既有 HUD。
    pub fn with_faction_selection(mut self, faction: FactionSelection) -> Self {
        self.faction = faction;
        self.faction_overlay = true;
        // 已注入 FNV 单路径目录时不被 A 组按族夹具目录覆盖。
        if self.command_catalog.is_none() {
            self.input
                .set_catalog(CommandCatalog::for_race(faction.local_race));
        }
        // Q3：按选族把 14 个真实模型键占位 + 两席位段绑定注入 `library`，
        // 使运行时新实体按 owner 席位段命中真实 glTF 网格。纯表现层只读。
        RuntimeModelPlan::from_faction(faction).bind_seats(&mut self.library);
        self
    }

    /// 只读当前开局前选族（验收用；纯表现层状态）。
    pub fn faction_selection(&self) -> FactionSelection {
        self.faction
    }

    /// 应用选族 overlay 的交互结果（表现层状态机，Q1 / Q2）。
    ///
    /// 确认后把 `(local_race, ai_race)` 经既有 `MeleeSetup::with_races`
    /// 真经派生**表现层只读** `EntityId → DefId` 关联（Q1「传参再装配」），
    /// 并按本地族只读查表刷新命令卡目录（Q2）。`CommandKind::Spawn` 字节
    /// 族无关（P8.0 决策），故 MUST NOT 重建 `RtsMatch`、不提交任何命令、
    /// 不进 FNV-1a 状态哈希 / 快照 / `first_difference()`（ADR 0002）。
    /// HUD 显示侧 `entity_defs` 与输入翻译侧同源刷新（B1 接线）。
    pub fn apply_faction_selection(&mut self, faction: FactionSelection) {
        self.faction = faction;
        let defs = faction.assemble_setup().def_ids().clone();
        self.input.set_entity_defs(defs.clone());
        self.entity_defs = defs;
        // 已注入 FNV 单路径目录时不被 A 组按族夹具目录覆盖。
        if self.command_catalog.is_none() {
            self.input
                .set_catalog(CommandCatalog::for_race(faction.local_race));
        }
        // Q3：改选族后段绑定同步刷新（幂等），保持 Q1 / Q2 / Q3 表现层只读
        // 状态同源；MUST NOT 触碰 driver / 权威状态 / 哈希 / 快照。
        RuntimeModelPlan::from_faction(faction).bind_seats(&mut self.library);
    }

    /// 注入导出地图的静态摆放（真实地图入口用，纯表现层）。
    /// `consume` 不触碰这些标记；既有入口不受影响。
    pub fn with_static_markers(mut self, markers: Vec<StaticMarker>) -> Self {
        self.terrain_minimap_backdrop =
            Some(hud::procedural_minimap_backdrop(&self.terrain, &markers));
        self.scene.set_static_markers(markers);
        self
    }

    /// 注入真实地表 tileset 贴图（6 层 RGBA8，纯表现层 CPU 采样数据）。
    /// `None` 时地形回退到 6 色调色板；既有入口不受影响。
    pub fn with_terrain_tiles(mut self, tiles: Option<Vec<RgbaImage>>) -> Self {
        self.scene.set_terrain_tiles(tiles);
        self
    }

    /// 注入地形 GPU 平铺贴图层索引（真 GPU 纹理管线，纯表现层）。
    /// `None` 时地形回退 CPU 顶点色；既有入口不受影响。
    pub fn with_terrain_texture_layers(mut self, layers: Option<TerrainTextureLayers>) -> Self {
        self.scene.set_terrain_texture_layers(layers);
        self
    }

    /// 注入真实小地图底图并降采样为颜色网格（纯 CPU，不上传 GPU 纹理）。
    /// 自研导出不产 `war3mapMap.png` 时显式以英文结构化日志记录缺失，
    /// 由 [`Self::minimap_backdrop`] 降级到程序化彩色底图，不静默画黑块。
    pub fn with_minimap_image(mut self, image: Option<RgbaImage>) -> Self {
        self.minimap_backdrop = match image {
            Some(image) => Some(minimap_backdrop(&image, MINIMAP_RASTER_GRID)),
            None => {
                log::warn!(
                    target: "w3_client",
                    "minimap image unavailable: reason=export_has_no_war3mapMap_png scope=presentation_only fallback=procedural_backdrop"
                );
                None
            }
        };
        self
    }

    /// 注入小地图静态图标规格（世界单位，纯表现层）；归一化在
    /// `collect_hud_model` 用与单位点 / 视口框同一 `minimap_axis` 完成。
    pub fn with_minimap_icon_specs(
        mut self,
        specs: Vec<crate::minimap_raster::MinimapIconSpec>,
    ) -> Self {
        self.minimap_icon_specs = specs;
        self
    }

    /// 注入真实地图静态摆放的 glTF 模型（预展开顶点，纯表现层）。
    /// 非空时替代程序化几何；既有入口不受影响。
    pub fn with_static_model_vertices(mut self, vertices: Vec<SceneVertex>) -> Self {
        self.scene.set_static_model_vertices(vertices);
        self
    }

    /// 注入静态树 / 装饰物的逐帧 billboard 节点组（pivot + 局部偏移范围）。
    /// 纯表现层只读派生，`Scene` 每帧按相机重算节点局部旋转；既有入口不受影响。
    pub fn with_billboard_node_groups(mut self, groups: Vec<BillboardNodeGroup>) -> Self {
        self.scene.set_billboard_node_groups(groups);
        self
    }

    /// 注入动态实体类型键 → 真实烘焙模型（纯表现层）。
    pub fn with_entity_models(mut self, models: BTreeMap<String, BakedModel>) -> Self {
        self.entity_models = models.clone();
        self.scene.set_entity_models(models);
        self
    }

    /// 注入 `DefId → 真实 glTF` 数据驱动目录与贴图构建器（懒烘焙运行期实体）。
    pub fn with_runtime_model_catalog(
        mut self,
        catalog: RuntimeModelCatalog,
        models_dir: Option<PathBuf>,
        builder: TextureArrayBuilder,
    ) -> Self {
        self.runtime_catalog = Some(catalog);
        self.models_dir = models_dir;
        self.texture_builder = Some(builder);
        self
    }

    /// 注入真实模型贴图数组（上传 GPU `texture_2d_array`，纯表现层）。
    /// 无本机资产时传 `None`，shader 走占位纹理 / 顶点色路径。
    pub fn with_textures(mut self, textures: Option<w3_content::TextureArray>) -> Self {
        self.textures = textures;
        self
    }

    /// 注入本机自研导出的 HUD 皮肤贴图（表现层 CPU 数据，仓库零资产）。
    /// 真正上传 egui 纹理在窗口创建、`egui_ctx` 可用之后；
    /// 未注入或全部解码失败时 [`HudSkinTextures::default`] 让 HUD 完全
    /// 退化为既有程序化皮肤，不崩、不改权威状态 / 哈希 / 快照。
    pub fn with_hud_skin_images(mut self, images: HudSkinImages) -> Self {
        self.hud_skin_images = images;
        self
    }

    /// 注入本机合法 UI PNG 图标真值路径与纹理根目录（表现层只读，仓库零资产）。
    ///
    /// 图标路径按稳定升序映射到动态图标表下标；单张缺失 / 解码失败以英文
    /// 结构化 `key=value` 日志明确报告并只降级该格，不阻断对局（ADR 0001）。
    pub fn with_command_icon_sources(
        mut self,
        truth: &w3_content::CommandCardTruth,
        textures_root: &std::path::Path,
    ) -> Self {
        self.command_icon_indices = crate::melee::truth_command_card::icon_indices(truth);
        for (path, _) in &self.command_icon_indices {
            let file = std::path::Path::new(path);
            let candidate = if file.extension().is_some() {
                textures_root.join(file)
            } else {
                textures_root.join(file).with_extension("png")
            };
            match w3_content::load_rgba(&candidate) {
                Ok(image) => {
                    self.command_icon_images.insert(path.clone(), image);
                }
                Err(error) => {
                    log::warn!(
                        target: "w3_client",
                        "command icon unavailable: path={} reason=decode_failed error={} scope=presentation_only fallback=procedural_skin",
                        path,
                        error
                    );
                }
            }
        }
        log::info!(
            target: "w3_client",
            "command icons loaded: count={} total={} scope=presentation_only",
            self.command_icon_images.len(),
            self.command_icon_indices.len()
        );
        self
    }

    /// 从本机 `local_data/textures` 注入单位 / 命令图标回退映射（表现层只读）。
    ///
    /// 真值命令卡缺 `Icon` 列时按语义键从 `ReplaceableTextures/CommandButtons/`
    /// 与 `UI/Widgets/Console/Human/` 的真实 PNG 回退；缺项显式记录英文日志。
    pub fn with_local_icon_fallbacks(mut self, textures_root: &std::path::Path) -> Self {
        self.fallback_icon_images = crate::command_icons::load_fallback_icons(textures_root);
        self
    }

    /// 从本机 `slk_dir` 注入单位展示名与护甲只读查表（表现层只读）。
    pub fn with_unit_info_dir(mut self, slk_dir: Option<&std::path::Path>) -> Self {
        self.unit_info = crate::unit_labels::UnitInfoTable::load(slk_dir);
        self
    }

    /// 注入可选的本机合法导出字体目录（表现层只读，仓库零资产）。
    /// 缺字体时由 `client_fonts` 中性回落 `default_fonts` + ASCII 文案。
    pub fn with_cjk_font_dir(mut self, dir: Option<PathBuf>) -> Self {
        self.cjk_font_dir = dir;
        self
    }

    /// 注入可选的本机 FDF 布局目录（gitignored 配置提供，MUST NOT 入库）。
    /// 与前置菜单 `MenuSkin::load` 走同一个 `fdf_layout::load_layout` 投影；
    /// 缺项 / 非法格式显式降级，HUD 回落既有程序化皮肤布局。
    pub fn with_fdf_dir(mut self, dir: Option<PathBuf>) -> Self {
        self.hud_layout = crate::fdf_layout::load_layout(dir.as_deref());
        self
    }

    /// 注入已解析的只读 FDF 布局投影（CPU 装配与回归用，不读本机资产）。
    pub fn with_fdf_layout(mut self, layout: FdfLayout) -> Self {
        self.hud_layout = layout;
        self
    }

    /// 对局 HUD 的只读布局投影（诊断 / 回归，不产出权威状态）。
    pub fn hud_layout(&self) -> &FdfLayout {
        &self.hud_layout
    }

    /// 把暂存的 PNG 逐槽上传为 egui 纹理并返回可 `Copy` 的 id 集合。
    ///
    /// 逐项显式失败：维度 / 像素长度不符时以英文 `key=value` 日志报告并
    /// 跳过该槽，MUST NOT panic（egui `ColorImage` 构造内部有 assert）。
    /// 句柄存入 [`Self::hud_skin_handles`] 防止被 drop 释放纹理。
    fn upload_hud_skin_textures(&mut self) -> HudSkinTextures {
        let images = std::mem::take(&mut self.hud_skin_images);
        let mut ids = HudSkinTextures::default();
        for (slot, image) in images.into_entries() {
            let (width, height) = (image.width as usize, image.height as usize);
            let expected = match width.checked_mul(height).and_then(|n| n.checked_mul(4)) {
                Some(expected) => expected,
                None => {
                    log::warn!(
                        target: "w3_client",
                        "hud skin texture rejected: slot={} reason=size_overflow width={} height={} scope=presentation_only fallback=procedural_skin",
                        slot, width, height
                    );
                    continue;
                }
            };
            if width == 0 || height == 0 || image.pixels.len() != expected {
                log::warn!(
                    target: "w3_client",
                    "hud skin texture rejected: slot={} reason=invalid_rgba_dimensions width={} height={} pixels={} expected={} scope=presentation_only fallback=procedural_skin",
                    slot, width, height, image.pixels.len(), expected
                );
                continue;
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([width, height], &image.pixels);
            let handle = self.egui_ctx.load_texture(
                format!("w3_client_hud_skin_{slot}"),
                color,
                Default::default(),
            );
            let id = handle.id();
            if !ids.set(slot, id) {
                log::warn!(
                    target: "w3_client",
                    "hud skin texture rejected: slot={} reason=unknown_slot scope=presentation_only fallback=procedural_skin",
                    slot
                );
            }
            self.hud_skin_handles.push(handle);
        }
        for (path, image) in std::mem::take(&mut self.command_icon_images) {
            let Some(&index) = self.command_icon_indices.get(&path) else {
                continue;
            };
            let width = image.width as usize;
            let height = image.height as usize;
            if width == 0 || height == 0 || image.pixels.len() != width * height * 4 {
                log::warn!(
                    target: "w3_client",
                    "command icon rejected: path={} reason=invalid_rgba_dimensions scope=presentation_only fallback=procedural_skin",
                    path
                );
                continue;
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([width, height], &image.pixels);
            let handle = self.egui_ctx.load_texture(
                format!("w3_client_command_icon_{index}"),
                color,
                Default::default(),
            );
            ids.dynamic_icons[index] = Some(handle.id());
            self.hud_skin_handles.push(handle);
        }
        for (key, image) in std::mem::take(&mut self.fallback_icon_images) {
            let width = image.width as usize;
            let height = image.height as usize;
            if width == 0 || height == 0 || image.pixels.len() != width * height * 4 {
                log::warn!(
                    target: "w3_client",
                    "fallback icon rejected: key={} reason=invalid_rgba_dimensions scope=presentation_only",
                    key
                );
                continue;
            }
            let color = egui::ColorImage::from_rgba_unmultiplied([width, height], &image.pixels);
            let handle = self.egui_ctx.load_texture(
                format!("w3_client_fallback_icon_{key}"),
                color,
                Default::default(),
            );
            let id = handle.id();
            if !ids.set_fallback_icon(key, id) {
                log::warn!(
                    target: "w3_client",
                    "fallback icon rejected: key={} reason=unknown_slot scope=presentation_only",
                    key
                );
            }
            self.hud_skin_handles.push(handle);
        }
        log::info!(
            target: "w3_client",
            "hud skin textures uploaded: count={} dynamic_icons={} fallback_icons={} scope=presentation_only",
            ids.len(),
            ids.dynamic_icons.iter().filter(|icon| icon.is_some()).count(),
            ids.fallback_icons.iter().filter(|icon| icon.is_some()).count()
        );
        ids
    }

    /// 设置初始相机（拉近到局部战场视角 + 平移到出生点，纯表现层）。
    ///
    /// 真实 WC3 模型按真实比例时，默认 `zoom=1` 俯瞰全图会把农民 / 建筑压成
    /// 几个像素。此 builder 让可玩入口一打开就呈现可辨的局部战场（RTS 常规
    /// 视角），玩家仍可用滚轮 / WASD 自由缩放平移查看全图。不改 `CameraState`
    /// 全局默认，既有入口与验收测试不受影响；`set_initial_view` 显式赋值并
    /// clamp，不隐含依赖默认 zoom、重复调用幂等。`pan` 沿用相机相对地形
    /// 中心的平移语义，绝对焦点换算统一走 `camera::opening_focus_pan`。
    pub fn with_initial_camera(mut self, zoom: f32, pan: [f32; 2]) -> Self {
        self.camera.set_initial_view(zoom, pan);
        self
    }

    /// 设置与可玩入口共用的开局镜头，不改变驱动或逻辑帧。
    pub fn with_opening_camera(mut self) -> Self {
        self.camera.set_opening_view(&self.terrain);
        self
    }

    /// 运行 winit 事件循环直到关闭或达到 `max_frames`。
    pub fn run(mut self) -> Result<(), RenderError> {
        let event_loop = EventLoop::builder()
            .build()
            .map_err(|e| RenderError::Surface(format!("event loop: {e:?}")))?;
        event_loop
            .run_app(&mut self)
            .map_err(|e| RenderError::Surface(format!("run_app: {e:?}")))
    }

    /// 只读驱动句柄（验收用）。
    pub fn driver(&self) -> &P {
        &self.driver
    }

    /// 可写驱动句柄（验收用；只能调公开 API，字段私有）。
    pub fn driver_mut(&mut self) -> &mut P {
        &mut self.driver
    }

    /// 只读输入翻译状态（验收用；纯表现层只读，不改权威状态）。
    /// 供 CPU 回归核对当前卡 / 键表 / 瞄准态 / 放置态与 HUD 显示同源。
    pub fn input(&self) -> &InputState {
        &self.input
    }

    /// 只读当前表现层迷雾网格（验收用；owned 值拷贝）。
    ///
    /// Q7 已知限制：变速 / 多视角 / 观战 / 断线重连已经用户 2026-11-30
    /// 拍板纳入 1.0（R12.3 后半句 / R12.5，见 `WC3-MELEE-RULES.md` §15
    /// 拍板决策行）；`viewing::ViewingSession` 已承接变速 / 多视角 / 观战
    /// 三个只读表现层状态，块二十七 `rejoin::RejoinController` 已承接客户端
    /// 断线重连会话接线与中途加入降级契约（只读门 / 追帧 / 降级观战席位）。
    /// 当前迷雾实现只按「从当前实例首次观察到的整数帧号起算」累积已探索层；
    /// 回放从帧 0 重放可重建完整已探索层，中途加入降级契约只约束命令提交
    /// 行为、MUST NOT 臆造迷雾已探索层 / 权威状态为「已核」
    /// （R12.3 / R12.5 / design D5）。
    pub fn fog_grid(&self) -> FogGrid {
        self.fog_grid.borrow().clone()
    }

    /// 只从只读快照的权威迷雾分槽态拷贝刷新本地投影；同一 `tick` 幂等。
    ///
    /// 三态格的唯一写入者是 `w3-core`，本函数 MUST NOT 揭示 / 降级 /
    /// 累积；相机操作、重绘、插值帧丢失、网络帧抖动 / 乱序 / 重传
    /// MUST NOT 驱动本派生（ADR 0002 §2-3 / R10.5 / D4）。
    fn observe_fog(&self, view: &WorldView, snapshot: &Snapshot, events: &[Event]) -> FogGrid {
        let mut grid = self.fog_grid.borrow_mut();
        grid.observe(
            view,
            snapshot,
            events,
            &self.entity_defs,
            self.fog_local_player,
        );
        if self.revealed_map {
            grid.reveal_all();
        }
        grid.clone()
    }

    /// 把表现层三态网格投影成 `Scene` 的两组只读整数编号。
    fn render_fog_visibility(view: &WorldView, fog: &FogGrid) -> RenderFogVisibility {
        RenderFogVisibility {
            visible_entity_ids: fog.visible_entity_ids(view),
            remembered_entity_ids: fog.remembered_entity_ids(view),
        }
    }

    /// 只读当前小地图底图：优先装配期注入的真实底图，缺失时按地形高度场 /
    /// 地表层与静态摆放密度派生程序化彩色底图。纯表现层派生，MUST NOT 进
    /// 权威状态 / 状态哈希 / 快照（ADR 0002 §5），不读任何资产文件。
    fn minimap_backdrop(&self) -> Option<MinimapBackdrop> {
        self.minimap_backdrop
            .clone()
            .or_else(|| self.terrain_minimap_backdrop.clone())
            .or_else(|| Some(hud::procedural_minimap_backdrop(&self.terrain, &[])))
    }

    /// 只读当前 HUD 展示数据；不改变任何权威状态。
    pub fn hud_model(&self) -> HudModel {
        let view = self.presentation_view(self.driver.view());
        let snapshot = self.driver.snapshot();
        let fog = self.observe_fog(&view, &snapshot, &self.last_events);
        let (width, height) = self.viewport_size();
        let mapper = self.mapper(width, height);
        self.collect_hud_model(&view, &snapshot, &self.last_events, &mapper, &fog)
    }

    /// 用一份**只读快照拷贝**派生 HUD 展示数据（验收用，不推进模拟）。
    ///
    /// 与 `hud_model()` 共用同一个 `collect_hud_model` 接缝，便于核对 HUD
    /// 资源 / 迷雾 / 小地图确实按 `fog_local_player` 的本席口径派生；
    /// 拷贝里的差异只存在于表现层，MUST NOT 反写权威状态 / 哈希 / 快照。
    pub fn hud_model_for_snapshot(&self, snapshot: Snapshot) -> HudModel {
        let view = self.presentation_view(self.driver.view());
        let (width, height) = self.viewport_size();
        let mapper = self.mapper(width, height);
        let fog = self.observe_fog(&view, &snapshot, &self.last_events);
        self.collect_hud_model(&view, &snapshot, &self.last_events, &mapper, &fog)
    }

    fn collect_hud_model(
        &self,
        view: &WorldView,
        snapshot: &Snapshot,
        events: &[Event],
        mapper: &ScreenMapper,
        fog: &FogGrid,
    ) -> HudModel {
        let defs = self.presentation_entity_defs(snapshot);
        let mut kinds = self.entity_kinds.clone();
        for (&id, &def) in &defs {
            if let Some(kind) = EntityKind::from_opening_definition(def) {
                kinds.entry(id).or_insert(kind);
            }
        }
        let mut model = HudModel::collect_with_fog(
            view,
            snapshot,
            self.input.selection(),
            events,
            mapper,
            self.fog_local_player,
            fog,
        )
        .with_kinds(kinds)
        .with_entity_defs(defs)
        .with_active_card(self.input.current_card())
        .with_minimap_backdrop(self.minimap_backdrop())
        .with_minimap_icons(crate::minimap_raster::normalize_icons(
            &self.minimap_icon_specs,
            mapper.world_span as f32,
        ))
        .with_faction(self.faction)
        .with_faction_overlay(self.faction_overlay)
        .with_team_palette(self.team_palette)
        .with_grouped_ids(self.input.grouped_ids())
        .with_unit_info(self.unit_info.clone());
        if let Some(catalog) = &self.command_catalog {
            model = model.with_catalog(catalog.clone());
        }
        model.with_presentation_views(
            snapshot,
            events,
            &self.texts,
            self.command_icon_indices.clone(),
        )
    }

    /// 真实定义目录读取当前只读快照，包括首帧后新增的实体；不预测编号。
    fn presentation_entity_defs(&self, snapshot: &Snapshot) -> BTreeMap<u64, DefId> {
        let mut defs = self.entity_defs.clone();
        if self.command_catalog.is_some() {
            defs.extend(snapshot.positions.iter().filter_map(|pos| {
                (pos.def_id != 0 && !self.start_locations.contains(&pos.entity))
                    .then_some((pos.entity, pos.def_id))
            }));
        }
        defs
    }

    /// 最近一次显式错误（输入 / 命令提交失败），供验收读取。
    pub fn last_error(&self) -> Option<ClientError> {
        self.last_error
    }

    /// 只读行为证据观察器（验收用）；去重集合是表现层专属数据。
    pub fn behavior_evidence(&self) -> &BehaviorEvidence {
        &self.evidence
    }

    /// 最近一次输入是否因「选中集合全为不可移动实体」而无可执行目标。
    /// 表现层只读反馈位，供 HUD / 验收读取；不进权威状态 / 哈希 / 快照。
    pub fn no_movable_target(&self) -> bool {
        self.input.no_movable_target()
    }

    /// 由宿主显式喂入整数 tick（验收用；真实循环由 [`HostClock`] 驱动）。
    /// 返回值中的 `steps` 即本轮推进的整数逻辑帧数，`step()` 全程无参。
    pub fn advance_with_ticks(&mut self, elapsed_ticks: u64) -> FrameAdvance {
        self.driver.advance_ticks(elapsed_ticks)
    }

    /// 应用一个归一化输入动作（验收与 winit 事件共用同一路径）。
    pub fn apply_input(&mut self, action: InputAction) -> Result<Vec<ClientCommand>, ClientError> {
        // 裁判观战：输入动作 MUST NOT 产出 / 上行任何命令，显式失败不静默降级。
        if self.read_only_view {
            log::warn!(
                target: "w3_client",
                "input rejected in referee view: reason=observer_read_only action={:?}",
                action,
            );
            return Err(ClientError::ReadOnly);
        }
        let view = self.presentation_view(self.driver.view());
        let (width, height) = self.viewport_size();
        let mapper = self.mapper(width, height);
        let events = self.last_events.clone();
        if self.command_catalog.is_some() && !matches!(action, InputAction::SelectDrag(_)) {
            let defs = self.presentation_entity_defs(&self.driver.snapshot());
            self.input.set_entity_defs(defs);
        }
        let authoritative = self.driver.authority_movability(&view);
        let movability = authoritative.as_ref().unwrap_or(&self.movability);
        let commands = self
            .input
            .apply(action, &view, &mapper, &events, movability)
            .map_err(ClientError::Input)?;
        if !matches!(
            action,
            InputAction::SelectStart(_) | InputAction::SelectDrag(_) | InputAction::SelectEnd(_)
        ) {
            let kinds: Vec<&str> = commands
                .iter()
                .map(|command| match command {
                    ClientCommand::Simulation(_) => "sim",
                    ClientCommand::Gameplay(_) => "gameplay",
                })
                .collect();
            let economy = self
                .driver
                .snapshot()
                .gameplay
                .players
                .get(&self.input.local_player())
                .map(|player| {
                    (
                        player.gold,
                        player.lumber,
                        player.supply_used,
                        player.supply_cap,
                    )
                });
            log::info!(
                target: "w3_client",
                "input command resolved: action={:?} count={} kinds={} economy={:?} scope=presentation_only",
                action,
                commands.len(),
                kinds.join(","),
                economy
            );
        }
        for command in &commands {
            self.driver.enqueue(command.clone())?;
        }
        Ok(commands)
    }

    /// 左键手势归一化决策（纯表现层只读，B1 收口）：瞄准 / 放置态下左键
    /// 为「定点」，产出 `AimPoint` 复用右键同一命令生成处；否则按下为框选
    /// `SelectStart`。释放仅在框选拖拽中提交 `SelectEnd`，定点手势的释放
    /// 无动作（其按下已提交 `AimPoint`，MUST NOT 再覆盖选中集合）。
    ///
    /// `dragging` 为宿主当前框选拖拽标志（表现层）：定点手势置 false、
    /// `SelectStart` 手势置 true，供 `CursorMoved` 判定是否发 `SelectDrag`，
    /// 不破坏既有框选 drag 状态。键盘 M/A 瞄准与 chords 放置态因此在真窗口
    /// 有生产 `AimPoint` 的路径。供 `route_game_event` 与 CPU 回归共用，
    /// 保持「事件层 / 回归」同一决策真值源。
    pub fn left_click_action(
        &self,
        pressed: bool,
        dragging: bool,
        point: [f64; 2],
    ) -> Option<InputAction> {
        if pressed {
            if self.input.aim() != AimState::None || self.input.placement().is_some() {
                Some(InputAction::AimPoint(point))
            } else {
                Some(InputAction::SelectStart(point))
            }
        } else if dragging {
            Some(InputAction::SelectEnd(point))
        } else {
            None
        }
    }

    /// 应用一个归一化相机动作（纯表现层状态）。
    pub fn apply_camera(&mut self, action: CameraAction) {
        self.camera.apply(action);
    }

    /// 当前相机（表现层位姿，交给 `w3-render` 生成 MVP）。
    pub fn camera(&self) -> Camera {
        self.camera.camera()
    }

    /// HUD 字体 / 文案资源状态。
    pub fn hud_assets(&self) -> HudAssets {
        self.hud_assets
    }

    /// HUD i18n 文案。
    pub fn texts(&self) -> Texts {
        self.texts
    }

    /// 只读选中集合（表现层）。
    pub fn selection(&self) -> &std::collections::BTreeSet<u64> {
        self.input.selection()
    }

    fn viewport_size(&self) -> (f64, f64) {
        match &self.gpu {
            Some(gpu) => (gpu.width as f64, gpu.height as f64),
            None => (1280.0, 720.0),
        }
    }

    /// 当前窗口布局（表现层只读）；无窗口 / GPU 的 CPU 回归路径不扣除 HUD。
    pub fn viewport_layout(&self) -> ViewportLayout {
        let (width, height) = self.viewport_size();
        if self.gpu.is_some() && self.window.is_some() {
            ViewportLayout::from_physical(
                width as u32,
                height as u32,
                self.pixels_per_point() as f32,
            )
        } else {
            ViewportLayout::full(width as f32, height as f32)
        }
    }

    /// 内容区单一参数组（矩形 / aspect / 高比同源），投影、视口、裁剪与
    /// 拾取 MUST 全部从这里取；`Resized` 后只重算本组与交换链。
    pub fn content_viewport(&self) -> ContentViewport {
        self.viewport_layout()
            .content_viewport(self.pixels_per_point() as f32)
    }

    /// 3D 内容区物理矩形，与 `ScreenProjection::with_viewport` 同源。
    pub fn scene_viewport(&self) -> SceneViewport {
        self.content_viewport().scene_viewport()
    }

    fn pixels_per_point(&self) -> f64 {
        self.window
            .as_ref()
            .map_or(1.0, |window| window.scale_factor() as f64)
    }

    fn mapper(&self, width: f64, height: f64) -> ScreenMapper {
        let extent = (self.terrain.columns.max(self.terrain.rows) as f64
            * self.terrain.cell_size as f64)
            .max(1.0);
        // 拾取复用与 `render_one` 同源的 `Camera::matrix` 投影，消除
        // 「渲染用透视、拾取用线性」两套口径造成的框选 / 命中错位。
        // 矩形 / aspect / 矩阵 / 拾取来自同一份 `ContentViewport`：宽高给出
        // 视区尺寸、原点给出整窗坐标偏移，与 `GpuContext::set_scene_viewport`
        // 的视口与裁剪完全一致，框选与拾取不出现第二套投影口径。
        let projection = self
            .content_viewport()
            .projection(&self.camera.camera(), &self.terrain);
        // winit 鼠标与 GPU 交换链是物理像素，egui HUD 是逻辑像素；把窗口
        // 缩放比交给 `ScreenMapper`，HUD 绘制前经 `to_logical` 换算。
        let pixels_per_point = self.pixels_per_point();
        // 单一真值源：从 Scene 真实模型顶点逐点投影出每个实体的屏幕包围盒，
        // 注入 mapper，让 HUD 标记 / 选中框 / 框选命中 / 敌方拾取全部基于用户
        // 实际看到的模型几何，消除旧「低空四面体」口径的错位。boxes 为物理
        // 像素（与鼠标坐标一致），HUD 消费时经 `to_logical` 换算。
        let boxes = self.scene.entity_screen_boxes(&self.terrain, &projection);
        ScreenMapper::new(
            width,
            height,
            extent,
            [self.camera.pan()[0] as f64, self.camera.pan()[1] as f64],
            self.camera.zoom() as f64,
        )
        .with_projection(projection)
        .with_pixels_per_point(pixels_per_point)
        .with_entity_boxes(boxes)
    }

    /// 当前拾取映射（供验收 / 诊断读取，不推进模拟）。
    pub fn screen_mapper(&self) -> ScreenMapper {
        let (width, height) = self.viewport_size();
        self.mapper(width, height)
    }

    /// 按只读权威 `Snapshot.positions` 懒烘焙运行期实体的真实 glTF 模型。
    ///
    /// 与 `AssetMissing` / `ModelKeyMissing` 不同：`DefId` 来自权威快照而非
    /// `EntityView.speed` 启发式，因此祭坛 / 兵营 / 英雄 / 古树都能命中真实
    /// `unitUI.yaml` 的 `file` 列；任何解析失败以英文结构化错误列出
    /// `entity` / `def_id` / `expected_gltf` / 补导命令，并跳过几何绘制。
    /// 全程表现层只读派生，MUST NOT 反写权威状态 / 哈希 / 快照。
    fn sync_runtime_models(&mut self, snapshot: &Snapshot) {
        let Some(catalog) = self.runtime_catalog.take() else {
            return;
        };
        let mut builder = self.texture_builder.take();
        let models_dir = self
            .models_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("local_data/models"));
        let mut new_models = BTreeMap::new();
        let mut reported = BTreeSet::new();
        for position in &snapshot.positions {
            let entity = position.entity;
            let def_id = position.def_id;
            if self.library.is_static_only(entity) || def_id == 0 {
                continue;
            }
            let result = match builder.as_mut() {
                Some(textures) => catalog.bake_entity_model(
                    entity,
                    def_id,
                    &models_dir,
                    textures,
                    &mut new_models,
                ),
                None => Err(format!(
                    "runtime_model_bake: reason=texture_builder_unavailable entity={entity} def_id={def_id}"
                )),
            };
            match result {
                Ok(key) => {
                    self.library
                        .insert(key.clone(), w3_render::Model::default());
                    self.library.bind_entity(entity, &key);
                }
                Err(error) => {
                    if reported.insert(def_id) {
                        log::error!(target: "w3_client", "{}", error);
                    }
                    self.library.bind_static_only(entity);
                }
            }
        }
        if !new_models.is_empty() {
            self.entity_models.extend(new_models);
            self.scene.set_entity_models(self.entity_models.clone());
            if let (Some(textures), Some(gpu)) = (builder.as_ref(), self.gpu.as_mut()) {
                let array = textures.build();
                gpu.update_scene_textures(&array);
                self.textures = Some(array);
            }
        }
        self.static_entity_ids.clear();
        for (&id, &rooted) in &snapshot.faction_mechanics.rooted_ancients {
            if rooted {
                self.static_entity_ids.insert(id.value());
            }
        }
        for position in &snapshot.positions {
            if snapshot
                .defs
                .faction_role(position.def_id)
                .is_some_and(|role| role.is_building && !role.uprootable)
            {
                self.static_entity_ids.insert(position.entity);
            }
        }
        self.sync_blight_overlay(snapshot);
        self.runtime_catalog = Some(catalog);
        self.texture_builder = builder;
    }

    /// 按只读权威腐地格与不死族建筑占地派生真实腐地贴图四边形。
    fn sync_blight_overlay(&mut self, snapshot: &Snapshot) {
        let Some(layer) = self.blight_layer else {
            return;
        };
        let mut cells = snapshot.faction_mechanics.blight_cells.clone();
        let cell_size = self.terrain.cell_size;
        let mut undead_buildings = 0usize;
        for position in &snapshot.positions {
            if !position.alive {
                continue;
            }
            let is_undead_building =
                snapshot
                    .defs
                    .faction_role(position.def_id)
                    .is_some_and(|role| {
                        role.is_building && role.slot.code() == w3_core::FactionSlot::Third.code()
                    });
            if !is_undead_building {
                continue;
            }
            undead_buildings += 1;
            let scale = crate::real_map::WORLD_SCALE as f32 / w3_core::SCALE as f32;
            let x = position.x as f32 * scale;
            let y = position.y as f32 * scale;
            let cx = ((x - self.terrain.origin[0]) / cell_size).floor() as i32;
            let cy = ((y - self.terrain.origin[1]) / cell_size).floor() as i32;
            cells.insert((cx, cy));
        }
        // 只读诊断：区分权威腐地格与非空派生覆盖，定位地表视觉来源。
        if !self.blight_logged || cells.len() != self.blight_cells.len() {
            self.blight_logged = true;
            log::info!(
                target: "w3_client",
                "blight overlay derived: authority_cells={} undead_buildings={} total_cells={} scope=presentation_only",
                snapshot.faction_mechanics.blight_cells.len(),
                undead_buildings,
                cells.len()
            );
        }
        if cells == self.blight_cells {
            return;
        }
        let vertices = build_blight_vertices(&cells, &self.terrain, cell_size, layer);
        self.scene.set_blight_vertices(vertices);
        self.blight_cells = cells;
    }

    /// 帧 0 应用后由只读快照补绑本席最近金矿（表现层只读，不进哈希）。
    ///
    /// Welcome 绑定早于帧 0 命令应用，彼时快照只有静态摆放、没有本席主城，
    /// `local_mine_for_seat` 会返回 `EntityId::NONE`；此处在首个应用帧
    /// 后按同一冻结边界重算一次，使 `G` 键采集指向真实金矿。
    fn sync_local_mine(&mut self, snapshot: &w3_core::Snapshot) {
        if self.local_mine_bound
            || self.read_only_view
            || self.input.default_mine() != w3_core::EntityId::NONE
        {
            return;
        }
        let Some(seat) = self.local_seat else {
            return;
        };
        let focus = self.seat_camera_pan.unwrap_or([0.0, 0.0]);
        let mine = crate::melee::lan_launch::local_mine_for_seat(snapshot, seat, focus);
        if mine != w3_core::EntityId::NONE {
            self.input.set_local_mine(mine);
            self.local_mine_bound = true;
            // 只读诊断：本席金矿的权威 owner / def_id / 定义层角色，供采集链路核对。
            let sample = snapshot
                .positions
                .iter()
                .find(|position| position.entity == mine.value())
                .map(|position| {
                    format!(
                        "owner={},def={},role={:?}",
                        position.owner,
                        position.def_id,
                        snapshot.defs.faction_role(position.def_id)
                    )
                })
                .unwrap_or_else(|| "missing".into());
            log::info!(
                target: "w3_client",
                "local mine rebound: seat={} mine={} authority={} scope=presentation_only",
                seat,
                mine.value(),
                sample
            );
        }
    }

    /// 窗口创建前把真实腐地 PNG 追加到统一贴图数组，取得层索引。
    fn prepare_blight_texture(&mut self) {
        let path = self
            .runtime_catalog
            .as_ref()
            .and_then(|catalog| catalog.blight_texture.clone());
        match load_blight_image(path.as_deref()) {
            Ok(image) => {
                if let Some(builder) = self.texture_builder.as_mut() {
                    let layer = builder.push("@blight_overlay", &image) as f32;
                    self.blight_layer = Some(layer);
                    self.textures = Some(builder.build());
                    log::info!(
                        target: "w3_client",
                        "blight texture loaded: path={} layer={} scope=presentation_only",
                        path.as_deref().map(|p| p.display().to_string()).unwrap_or_default(),
                        layer
                    );
                }
            }
            Err(error) => log::error!(target: "w3_client", "{}", error),
        }
    }

    fn render_one(&mut self) -> Result<(), RenderError> {
        // 只交出当前只读视图与事件拷贝；逻辑帧推进绝不在此发生。
        let (view, events) = self.driver.next_frame();
        let view = self.presentation_view(view);
        let snapshot = self.driver.snapshot();
        // 每帧同步只读资源点集合（金矿 / 树木），右键采集绑定真实权威实体。
        self.input
            .set_resource_targets(ResourceTargets::from_snapshot(&snapshot));
        self.sync_local_mine(&snapshot);
        // 数据驱动模型绑定与腐地派生：只读消费权威快照，不改 step() / 哈希。
        self.sync_runtime_models(&snapshot);
        let gpu = self
            .gpu
            .as_ref()
            .ok_or_else(|| RenderError::GpuUnavailable("gpu context not ready".into()))?;
        let window = self
            .window
            .as_ref()
            .ok_or_else(|| RenderError::GpuUnavailable("window not ready".into()))?;
        // AI 行为证据只读观察：复用同一份 owned 快照拷贝，四类事件只在权威
        // 状态变化时各打一次日志。经 `StepDriver` 接缝覆盖本地与联机两条
        // 路径（联机即 `apply_frame` 推进后的权威状态），不改 `step()` 次数、
        // 不提交命令、不新增权威状态字段。
        self.evidence.observe(&snapshot);
        // 迷雾只由整数帧号与只读输入派生；随后把两组编号交给 `Scene`。
        let fog = self.observe_fog(&view, &snapshot, &events);
        self.scene
            .set_fog_visibility(Some(Self::render_fog_visibility(&view, &fog)));
        self.scene.consume(
            FrameInput {
                view: &view,
                events: &events,
            },
            &self.library,
        );
        // alpha 只来自累加器余数，仅存在于表现层；扎根古树 / 静止建筑不插值。
        let alpha = self.driver.interpolation_alpha();
        self.scene
            .interpolate_all_except(alpha, &self.static_entity_ids);
        // 每帧参数逼近沿用 `CameraState::apply` / `set_initial_view` 既有
        // 表现层入口（Warsmash `applyAtRate*` / `moveToAndFace` 语义），不另立
        // 第二套相机口径；`ScreenProjection` 仍与 `Camera::matrix` 同源。
        // 相位 update → startFrame → render：常驻实例 / 批次 / 节点槽位跨帧
        // 复用、dirty 门控只重算相机与 billboard 节点，顶点布局零改动。
        let mut camera = self.camera.camera();
        self.scene.update(&mut camera, &self.terrain);
        self.scene.start_frame(&self.terrain, Some(&camera));
        let vertices = self.scene.render_vertices();
        let view_proj = camera.matrix(&self.terrain);

        let (width, height) = self.viewport_size();
        let mapper = self.mapper(width, height);
        let hud_model = self.collect_hud_model(&view, &snapshot, &events, &mapper, &fog);
        self.last_events = events.clone();

        let texts = self.texts;
        let hud_assets = self.hud_assets;
        // 同一份装配期只读 FDF 投影；绘制期只查表，不逐帧读文件 / 不写状态。
        let hud_layout = &self.hud_layout;
        let raw_input = self
            .egui_state
            .as_mut()
            .ok_or_else(|| RenderError::Surface("egui state not ready".into()))?
            .take_egui_input(window.as_ref());
        let mut interaction = hud::HudInteraction::default();
        let output = self.egui_ctx.run_pass(raw_input, |ctx| {
            interaction = hud::draw_with_layout(ctx, &hud_model, &texts, hud_assets, hud_layout);
        });
        // 英雄头像列点击只改表现层选中集合，不生成命令、不改状态哈希。
        if let Some(hero) = interaction.hero_select {
            self.input.set_selection([hero].into_iter().collect());
        }
        // 小地图点击只平移表现层相机，MUST NOT 生成权威命令或改变哈希。
        if let Some(click) = interaction.minimap_click {
            let extent = hud_model.minimap.extent;
            // 与栅格 `(height-1-j)` / HUD `v=1.0-v` 共享的同一次北朝上翻转：
            // 屏幕 Y 向下，故北朝上世界 Y 取反；只平移表现层相机。
            let flip = crate::minimap_raster::north_up_axis_flip(extent).unwrap_or(false);
            let target_y = if flip {
                (0.5 - click[1]) * extent
            } else {
                (click[1] - 0.5) * extent
            };
            let target = [(click[0] - 0.5) * extent, target_y];
            let current = self.camera.pan();
            self.camera.apply(CameraAction::Pan([
                target[0] - current[0],
                target[1] - current[1],
            ]));
        }
        // 命令卡点击：键盘与点击都归一化为同一个 `InputAction`、汇入同一
        // `InputState::apply`，不携带「命令来源标记」（D1 / C2 / R13.6）。
        // 12 格网格点击优先回传格位下标（`command_slot`）：真值卡缺热键时
        // 仍能从同一张卡精确还原 `CardCommand`；经典键字母与既有 `command_action`
        // 映射保留为兼容回退（BREAKING 无）。
        let pending = if let Some(slot) = interaction.command_slot {
            Some(InputAction::CardSlot(slot))
        } else if let Some(key) = interaction.command_hotkey {
            Some(InputAction::Hotkey(key))
        } else {
            interaction.command_action.map(|action| match action {
                hud::CommandAction::Gather => InputAction::Gather,
                // p21：HUD 兼容回退与物理键同构，归一到 `Hotkey` 键表，
                // 经 `key_actions` → `apply_card_command` 取当前对局定义目标。
                hud::CommandAction::Build => InputAction::Hotkey('b'),
                hud::CommandAction::Train => InputAction::Hotkey('t'),
                hud::CommandAction::Cancel => InputAction::CancelTrain,
                hud::CommandAction::Stop => InputAction::Stop,
                // P19 / R13.2：`H` 保持位置即时生效、`P` 巡逻进瞄准态。
                hud::CommandAction::HoldPosition => InputAction::HoldPosition,
                hud::CommandAction::Patrol => InputAction::PatrolAim,
                hud::CommandAction::Move | hud::CommandAction::Attack => {
                    InputAction::ContextAction(self.cursor)
                }
                hud::CommandAction::BuyItem => InputAction::Hotkey('g'),
            })
        };
        // `gpu` 的不可变借用仍在，故只记录待处理动作；由
        // `RedrawRequested` 分支在借用结束后统一提交。
        if pending.is_some() {
            self.pending_input_action = pending;
        }
        // 开局前选族 overlay：把交互合并成新的表现层本地只读状态，记为
        // 待应用；由 `RedrawRequested` 在 GPU 借用结束后统一装配（Q1）。
        // 不生成权威命令、不触碰模拟状态 / 哈希 / 快照（ADR 0002）。
        let mut faction = self.faction;
        let mut faction_changed = false;
        if let Some(race) = interaction.faction_local {
            faction = faction.with_local_race(race);
            faction_changed = true;
        }
        if let Some(race) = interaction.faction_ai {
            faction = faction.with_ai_race(race);
            faction_changed = true;
        }
        if interaction.faction_confirm {
            faction = faction.confirm();
            faction_changed = true;
        }
        if faction_changed {
            self.pending_faction_selection = Some(faction);
        }
        let egui::FullOutput {
            platform_output,
            mut textures_delta,
            shapes,
            pixels_per_point,
            ..
        } = output;
        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        // egui 叠加层铺满整窗交换链；3D 场景视口是其中的内容区子矩形，
        // `ScreenProjection` 以同一尺寸 + 原点偏移映射到整窗坐标，
        // 故 HUD 逻辑坐标、鼠标物理坐标与场景视口三者口径一致。
        let screen = ScreenDescriptor {
            size_in_pixels: [gpu.width, gpu.height],
            pixels_per_point,
        };
        let mut renderer = self.egui_renderer.take();

        let result = gpu.render_frame_with_overlay(
            &vertices,
            &view_proj,
            |device, queue, color_view, format, encoder| {
                let painter = renderer.get_or_insert_with(|| {
                    egui_wgpu::Renderer::new(device, format, egui_wgpu::RendererOptions::default())
                });
                for (id, deltas) in &textures_delta.set {
                    for delta in deltas {
                        painter.update_texture(device, queue, *id, delta);
                    }
                }
                let _callbacks =
                    painter.update_buffers(device, queue, encoder, &paint_jobs, &screen);
                let color_attachments = [Some(wgpu::RenderPassColorAttachment {
                    view: color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })];
                // 单独作用域确保 render pass 先 drop，编码器随后才能 finish。
                {
                    let mut pass = encoder
                        .begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("w3-client egui hud pass"),
                            color_attachments: &color_attachments,
                            depth_stencil_attachment: None,
                            ..Default::default()
                        })
                        .forget_lifetime();
                    painter.render(&mut pass, &paint_jobs, &screen);
                }
                // delta 已全部应用：清空后再丢弃，满足 egui `TexturesDelta`
                // 的 Drop 契约（未处理 delta 会触发 debug_assert）。纯表现层。
                for id in &textures_delta.free {
                    painter.free_texture(id);
                }
                textures_delta.clear();
            },
        );
        self.egui_renderer = renderer;
        result?;

        self.egui_state
            .as_mut()
            .expect("egui state checked above")
            .handle_platform_output(window.as_ref(), platform_output);
        self.frames += 1;
        Ok(())
    }

    /// 把未被 egui 消费的 winit 事件归一化为输入 / 相机动作。
    fn route_game_event(&mut self, event: &WindowEvent) {
        match event {
            WindowEvent::CursorMoved { .. } => {
                if self.dragging
                    && self
                        .apply_input(InputAction::SelectDrag(self.cursor))
                        .is_err()
                {
                    // 拖拽只改表现层状态，失败也仅记录，不改变模拟推进。
                    log::warn!(target: "w3_client", "select drag ignored: reason=input_error");
                }
            }
            WindowEvent::MouseInput { state, button, .. } => match (state, button) {
                (ElementState::Pressed, MouseButton::Left) => {
                    // 瞄准 / 放置态下左键是定点（AimPoint），否则是框选起点；
                    // 与 CPU 回归共用 `left_click_action` 同一决策真值源（B1）。
                    if let Some(action) = self.left_click_action(true, self.dragging, self.cursor) {
                        self.dragging = matches!(action, InputAction::SelectStart(_));
                        self.report_input(action);
                    }
                }
                (ElementState::Released, MouseButton::Left) => {
                    // 仅框选拖拽提交 SelectEnd；定点手势的释放无动作（其按下
                    // 已提交 AimPoint），MUST NOT 覆盖瞄准 / 放置态已定的命令。
                    if let Some(action) = self.left_click_action(false, self.dragging, self.cursor)
                    {
                        self.report_input(action);
                    }
                    self.dragging = false;
                }
                (ElementState::Released, MouseButton::Right) => {
                    self.report_input(InputAction::ContextAction(self.cursor));
                }
                _ => {}
            },
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => *y,
                    MouseScrollDelta::PixelDelta(delta) => delta.y as f32 / 32.0,
                };
                self.camera.apply(CameraAction::Zoom(lines * ZOOM_STEP));
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyQ) => {
                        self.report_input(InputAction::Cast(self.cursor));
                    }
                    PhysicalKey::Code(KeyCode::KeyT) => {
                        self.report_input(InputAction::Hotkey('t'));
                    }
                    PhysicalKey::Code(KeyCode::KeyC) => {
                        self.report_input(InputAction::CancelTrain);
                    }
                    PhysicalKey::Code(KeyCode::KeyG) => {
                        self.report_input(InputAction::Gather);
                    }
                    PhysicalKey::Code(KeyCode::KeyB) => {
                        self.report_input(InputAction::Hotkey('b'));
                    }
                    PhysicalKey::Code(KeyCode::KeyH) => {
                        self.report_input(InputAction::Stop);
                    }
                    PhysicalKey::Code(KeyCode::KeyW) => {
                        self.camera.apply(CameraAction::Pan([0.0, PAN_STEP]));
                    }
                    PhysicalKey::Code(KeyCode::KeyS) => {
                        self.camera.apply(CameraAction::Pan([0.0, -PAN_STEP]));
                    }
                    PhysicalKey::Code(KeyCode::KeyA) => {
                        self.camera.apply(CameraAction::Pan([-PAN_STEP, 0.0]));
                    }
                    PhysicalKey::Code(KeyCode::KeyD) => {
                        self.camera.apply(CameraAction::Pan([PAN_STEP, 0.0]));
                    }
                    PhysicalKey::Code(KeyCode::KeyZ) => {
                        self.camera.apply(CameraAction::Rotate(-YAW_STEP));
                    }
                    PhysicalKey::Code(KeyCode::KeyX) => {
                        self.camera.apply(CameraAction::Rotate(YAW_STEP));
                    }
                    // 经典键里与既有相机 / 夹具键位不冲突的字母：直接
                    // 归一化为 `InputAction::Hotkey`，由当前卡键表在
                    // `InputState::apply` 内翻译（D1 / R13.2）。
                    //
                    // D6（不静默改相机键位）：经典 `A` / `S` / `H` 与现状
                    // `WASD` 相机平移、`H`=Stop 冲突，其物理绑定一律
                    // `[待核 / 待用户拍板]`，MUST NOT 在此把 `KeyA` /
                    // `KeyS` 从相机平移悄悄改成攻击 / 停止。这些经典动作
                    // 经「命令卡 12 格点击 + `Hotkey` 归一化」落地，冲突
                    // 字母的最终绑定（相机改绑方向键 / 修饰键 / 经典键加
                    // 修饰键 / `F1`–`F9` 是否保留为可配置别名）留待人拍板，
                    // 详见 `decision-memo.md` 待确认项。既有相机键位一个
                    // 不删、一个不改。
                    PhysicalKey::Code(KeyCode::KeyM) => {
                        self.report_input(InputAction::Hotkey('m'));
                    }
                    PhysicalKey::Code(KeyCode::Escape) => {
                        self.report_input(InputAction::CancelMenu);
                    }
                    PhysicalKey::Code(KeyCode::Tab) => {
                        self.report_input(InputAction::CycleSubgroup);
                    }
                    PhysicalKey::Code(key) => {
                        if let Some(group) = assign_group_number(key) {
                            self.report_input(InputAction::AssignGroup(group));
                        } else if let Some(group) = select_group_number(key) {
                            self.report_input(InputAction::SelectGroup(group));
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// 输入动作统一入口：失败以英文结构化日志明确报告，MUST NOT 静默降级。
    fn report_input(&mut self, action: InputAction) {
        if let Err(error) = self.apply_input(action) {
            log::warn!(target: "w3_client", "input action rejected: action={:?} error={}", action, error);
            self.last_error = Some(error);
        }
    }
}

impl<P: StepDriver + 'static> ApplicationHandler<()> for ClientApp<P> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        // 窗口标题走 i18n 层，只存在于表现层，不进日志 / 权威状态 / 状态哈希。
        // 默认 1920×1080 逻辑尺寸，便于人工窗口冒烟；高 DPI 由 winit 换算。
        let window = match event_loop.create_window(
            Window::default_attributes()
                .with_title(self.texts.window_title)
                .with_inner_size(winit::dpi::LogicalSize::new(1920.0, 1080.0)),
        ) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                log::error!(target: "w3_client", "window creation failed: error={}", error);
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        log::info!(target: "w3_client", "window created: width={} height={} scale_factor={}", size.width, size.height, window.scale_factor());
        self.prepare_blight_texture();
        let mut gpu = match GpuContext::new_with_textures(
            &window,
            size.width,
            size.height,
            self.textures.as_ref(),
        ) {
            Ok(gpu) => gpu,
            Err(error) => {
                log::error!(target: "w3_client", "gpu init failed: error={}", error);
                event_loop.exit();
                return;
            }
        };
        // 交换链仍是整窗（egui 叠加层铺满），3D 场景视口按整窗扣除顶部
        // 细条与底部 HUD 后的内容区设置；aspect 只由内容区尺寸给出。
        let scale = window.scale_factor() as f32;
        let viewport =
            ViewportLayout::from_physical(size.width, size.height, scale).content_viewport(scale);
        gpu.set_scene_viewport(viewport.scene_viewport());
        self.camera.apply_content_viewport(&viewport);
        self.egui_state = Some(egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref() as &dyn wgpu::rwh::HasDisplayHandle,
            Some(window.scale_factor() as f32),
            None,
            None,
        ));
        // 皮肤纹理只在 `egui_ctx` 可用后上传，句柄留在 `ClientApp` 防释放。
        let skin = self.upload_hud_skin_textures();
        // FDF 布局缺源 / 非法格式：英文结构化日志明确报告并中性回落到
        // 既有程序化皮肤布局，逐帧身份与 30 Hz 整数帧推进不变。
        if let FdfFallback::ProceduralSkin(reason) = self.hud_layout.fallback() {
            log::error!(
                target: "w3_client",
                "hud fdf layout unavailable: reason={} key=fdf_dir scope=presentation_only action=skip_fdf_layout hint=\"run w3-export --fdf-dir\"",
                reason
            );
        }
        // 运行时本机导出字体注入；缺源由 `font_definitions` 显式降级并保留
        // `default_fonts` 中性回落，文案档位只影响表现层、不改命令翻译链。
        let (fonts, outcome) = crate::client_fonts::font_definitions(self.cjk_font_dir.as_deref());
        self.texts = *crate::i18n::texts(outcome.locale());
        self.hud_assets = match HudAssets::from_fonts(&self.egui_ctx, fonts) {
            Ok(assets) => assets.with_skin(skin),
            Err(error) => {
                log::warn!(target: "w3_client", "hud font unavailable: error={} element=text_labels fallback=skip_text", error);
                HudAssets::degraded().with_skin(skin)
            }
        };
        self.gpu = Some(gpu);
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        // egui 总能收到鼠标事件；游戏鼠标另外按实际场景矩形判定。
        let consumed = match (&self.window, &mut self.egui_state) {
            (Some(window), Some(state)) => state.on_window_event(window.as_ref(), &event).consumed,
            _ => false,
        };
        let route = match &event {
            // 即使光标已经移到 HUD，也不能保留上一次在场景内的坐标。
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = [position.x, position.y];
                !consumed || self.dragging
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } if self.dragging => true,
            WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } => {
                !consumed
                    && self
                        .viewport_layout()
                        .contains_scene_pointer(self.cursor, self.pixels_per_point() as f32)
            }
            _ => !consumed,
        };
        if route {
            self.route_game_event(&event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                // 只更新交换链、内容区视口与宽高比，MUST NOT 触发 step()；
                // 视口 / 裁剪 / aspect / 投影由同一组内容区参数构造。
                let scale = self.pixels_per_point() as f32;
                let viewport = ViewportLayout::from_physical(size.width, size.height, scale)
                    .content_viewport(scale);
                if let Some(gpu) = &mut self.gpu {
                    gpu.resize(size.width, size.height);
                    gpu.set_scene_viewport(viewport.scene_viewport());
                }
                self.camera.apply_content_viewport(&viewport);
            }
            WindowEvent::RedrawRequested => {
                // 呈现只读：逻辑帧数在 about_to_wait 由整数 tick 决定。
                if let Err(error) = self.render_one() {
                    log::error!(target: "w3_client", "render failed: frame={} error={}", self.frames, error);
                }
                // 命令卡点击：GPU 借用结束后，经既有公开提交入口入队。
                if let Some(action) = self.pending_input_action.take() {
                    self.report_input(action);
                }
                // 选族确认：GPU 借用结束后统一装配表现层只读状态（Q1）。
                // 权威状态 / 哈希 / 快照零改动（ADR 0002）。
                if let Some(faction) = self.pending_faction_selection.take() {
                    self.apply_faction_selection(faction);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.frames >= self.max_frames {
            event_loop.exit();
            return;
        }
        // 唯一节拍源：宿主层把墙钟增量换算成整数 tick，累加器决定逻辑帧数，
        // 再逐个调用无参 step()。RedrawRequested / VSync / GPU 耗时不参与。
        let ticks = self.clock.poll_ticks();
        self.driver.advance_ticks(ticks);
        // Welcome 授予的本席只配置一次；重复 Welcome 不 rebase / 不改镜头。
        self.sync_local_seat();
        // 帧 0 应用后才用实际已生成实体核对视图绑定，不猜 `EntityId` 起始值。
        self.verify_opening_binding_once();
        // 网络帧到达 / 抖动 / 重传 / 乱序只改命令到达，不改这里的整数 tick
        // 与 `step()` 次数；迷雾在下次呈现按当前 `tick` 重算。一次推进多帧
        // 时中间帧的已探索层只从当前实例首次观察起算，Q7 降级契约见
        // [`ClientApp::fog_grid`]，MUST NOT 冒充「从帧 0 重放派生」已核。
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

#[cfg(test)]
#[path = "keybt_fnv_tests.rs"]
mod keybt_fnv_tests;
