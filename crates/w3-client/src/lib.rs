//! w3-client：可玩客户端集成层（P6 批次 B）。
//!
//! 本 crate 是**表现层**，不是权威状态的所有者。唯一的权威写入者仍是
//! `w3_core::RtsMatch`（ADR 0002 §5）；本 crate 只经公开 API 提交命令、
//! 驱动 `step()`，并只读消费 `WorldView` 与事实事件。任何新状态——整数帧
//! 累加器余数、插值 `alpha`、窗口尺寸、选中集合、HUD 布局、相机位姿、
//! `Instant` 宿主时钟——一律为表现层专属，MUST NOT 进入 FNV-1a 状态哈希或
//! `SNAPSHOT_VERSION`（当前 30）定义的快照。
//!
//! 逻辑帧由冻结的 `logic_fps = 30` 整数帧累加器驱动（ADR 0002 §2）：
//! `step()` 不接受 delta、墙钟或刷新率；`RedrawRequested`、垂直同步与 GPU
//! 呈现耗时都不决定逻辑帧数。节拍源 [`app::HostClock`] 只在宿主层把墙钟
//! 增量换算成整数 tick，累加器决定推进多少个整数帧并逐个调用无参 `step()`。
//!
//! `FrameProducer` 是本地与联机对局共用的唯一只读呈现接缝；本地用
//! [`FixedStepClient`]、联机（批次 C）用 `ClientSession` 适配器，两者实现
//! 同一 [`app::StepDriver`] trait，共用 [`app::ClientApp`] 与 `w3-render` 的
//! `Scene` / `GpuContext` / `Camera` 呈现管线（design D1 / D6）。
//!
//! 分层：`w3-core` 零改动且不反向依赖本 crate；本批次依赖 `w3-core` /
//! `w3-render` / `w3-content` / `w3-app`（`freeze_f64` 冻结边界）/ `w3-net`
//! （批次 C 联机适配，只依赖不侵入），UI 用 `egui` 家族（取 MIT 一侧）。
//! 不引入通用游戏引擎（Bevy 等）或任何自动并行 ECS 调度
//! （ADR 0003「明确不做」、design D1）。
//!
//! 批次 C：[`net_driver::NetSessionDriver`] 把 `w3_net::ClientSession` 适配成
//! 同一 [`app::StepDriver`] 接缝，与本地 [`FixedStepClient`] 共用同一呈现
//! 管线；联机模式绝不直接调用 `step()`，唯一推进点是 `w3_net::apply_frame`
//! （一帧内普通命令与玩法命令按含固定 `type_tag` 的统一稳定键归并后全部
//! 提交，恰好一次无参 `step()`），两条路径不叠加。
//!
//! 命令携带由冻结帧号推导的 `ExecuteFrame` / `PlayerId` / `Sequence`；键鼠
//! 坐标到 `SimFixed` 只经 `w3_app::freeze_f64` 冻结边界（ADR 0004），
//! 不新增浮点到权威状态的路径。UI 中文文案走 [`i18n`]，不进日志、权威状态
//! 或状态哈希；字体由玩家本机合法导出的运行时字体提供 CJK 字形，路径由
//! gitignored 配置提供、MUST NOT 入库 / 冻结进编译期常量，缺源中性回落到
//! egui `default_fonts` 内置开源字体与 ASCII 文案（ADR 0001 / ADR 0004）。
//!
//! P8.4 / Q1：[`faction::FactionSelection`] 是开局前窗口内 egui overlay 的
//! 表现层本地只读状态；装配期把它交给既有 `MeleeSetup::with_races`，
//! MUST NOT 新增 `Player.race` 权威状态、不进状态哈希 / 快照（ADR 0002）。
//! P8.4 / Q2：命令卡按本地族只读查表分派训练 / 建造目标，键位 / 格位 /
//! 子菜单栈等既有契约原样保留（design D2）。

pub mod ability_hud;
pub mod accumulator;
pub mod app;
pub mod behavior_evidence;
pub mod camera;
pub mod client;
pub mod client_fonts;
pub mod combat_feedback;
pub mod command_button_view;
pub mod command_icons;
pub mod faction;
pub mod fdf_layout;
pub mod fog;
pub mod hero_panel;
pub mod hud;
pub mod hud_fdf;
pub mod i18n;
pub mod input;
pub mod melee;
pub mod menu;
pub mod minimap_axis;
pub mod minimap_raster;
pub mod model_assembly;
pub mod net_driver;
pub mod presentation;
pub mod real_map;
pub mod rejoin;
pub mod runtime_model_catalog;
pub mod runtime_models;
pub mod tileset_profile;
pub mod unit_labels;
pub mod viewing;
pub mod viewport;

pub use ability_hud::{AbilityHudModel, AbilitySlotHud};
pub use accumulator::{
    FrameAccumulator, FrameAdvance, LOGIC_FPS, MAX_CATCHUP_STEPS, TICKS_PER_LOGIC_FRAME,
    TICKS_PER_SECOND,
};
pub use app::{ClientApp, ClientError, HostClock, StepDriver};
pub use behavior_evidence::{
    BehaviorEvent, BehaviorEvidence, BuildingCategory, EVIDENCE_LOG_PREFIX, KINDS, UnitCategory,
    building_category, unit_category,
};
pub use camera::{CameraAction, CameraState, MAX_ZOOM, MIN_ZOOM, OPENING_PAN, OPENING_ZOOM};
pub use client::FixedStepClient;
pub use faction::{FactionSelection, assemble_from_selection};
pub use fog::{
    FOG_CELL_SPAN_RAW, FOG_DAY_FRAMES, FOG_DETECT_RADIUS_RAW, FOG_FLYING_DEF_IDS, FOG_GRID_SIDE,
    FOG_HALF_EXTENT_RAW, FOG_NIGHT_FRAMES, FOG_OVERLAY_OPACITY_FOGGED, FOG_OVERLAY_OPACITY_MASKED,
    FOG_OVERLAY_OPACITY_VISIBLE, FOG_SIGHT_DAY_RAW, FOG_SIGHT_FLYING_RAW, FOG_SIGHT_NIGHT_RAW,
    FOG_STEALTH_TRIGGER_RADIUS_RAW, FOG_VISION_BLOCK_RADIUS_RAW, FogCell, FogCounts, FogGrid,
    FogNeutralCategory, FogNeutralMarker, FogPhase, day_phase, overlay_opacity, sight_radius_raw,
    visible_neutral_markers,
};
pub use hud::{
    CreepCampHudModel, CreepHudBar, FogHudModel, HeroPortrait, HudAssetError, HudAssets,
    HudInteraction, HudItemBag, HudItemShopFact, HudModel, HudReviveItem, HudSkinTextures,
    HudTownPortalCast, HudUpgradeItem, ItemShopHudModel, MinimapFog, MinimapMarker,
    MinimapMarkerKind, MinimapModel, MinimapPoint, MinimapPointCategory, ReviveHudModel, TopMenu,
    TownHallUpgradeHudModel, UpkeepTier, clock_minute_of_day, derive_upkeep_tier, draw,
    draw_with_layout, format_clock,
};
pub use i18n::{ASCII, MENU, MENU_ASCII, MenuTexts, Texts, UiLocale, ZH, menu_texts, texts};
pub use input::{
    AimState, ClientCommand, InputAction, InputError, InputState, LEAD_FRAMES, LOCAL_PLAYER,
    MovabilityMap, PendingPlacement, ResourceKind, ResourceTargets, ScreenMapper,
    derive_movability, effective_movability, filter_movable,
};
pub use melee::command_card::{
    ButtonDef, CARD_SLOTS, CardCommand, CardId, CardKind, CommandCard, CommandCatalog, GRID_HEIGHT,
    GRID_WIDTH, UpgradeSlot, derive_upgrade_slot, slot,
};
pub use net_driver::NetSessionDriver;
pub use presentation::present;
pub use rejoin::{CatchUpDecision, DegradeReason, RejoinController, RejoinPhase};
pub use viewing::{PlaybackSpeed, SpectatorRegistry, ViewSeat, ViewingSession};
