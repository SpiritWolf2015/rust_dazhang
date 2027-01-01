//! 前置菜单窗口宿主：winit 事件循环 + egui-wgpu overlay。
//!
//! 复用 `w3-render::GpuContext` 的 surface / device / queue，只跑 2D overlay，
//! 不装配 `RtsMatch`、不推进 30 Hz 累加器、不提交任何权威命令（ADR 0002）。
//! 房间发现走 UDP 广播（仅发现），房间会话走 TCP 星型（房主中心），二者
//! 都不进 lockstep 帧流；菜单结束后把 `LaunchConfig` 交给联机装配入口。

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui_wgpu::ScreenDescriptor;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use super::discovery::{
    RoomAnnouncer, RoomBeacon, RoomBrowser, RoomIdentity, RoomSearchListener, RoomSearcher,
};
use super::map_identity::{MapIdentity, compute_identity, verify_identity};
use super::session::{RejectReason, RoomEvent, RoomGuest, RoomHost, RoomMessage};
use super::skin::MenuSkin;
use super::state::{ChatLine, LaunchConfig, MenuAction, MenuOutcome, MenuScreen, MenuState};
use crate::i18n::{MenuTexts, menu_texts};
use crate::real_map::{RealMapPaths, load_paths};
use w3_render::GpuContext;

/// 房主广播间隔（呈现帧数；墙钟不驱动模拟，纯会话层节流）。
const ANNOUNCE_EVERY_FRAMES: u32 = 30;

/// 菜单窗口应用；`outcome` 在事件循环结束后由 [`run_menu`] 读取。
struct MenuHost {
    state: MenuState,
    outcome: Option<MenuOutcome>,
    window: Option<Arc<Window>>,
    gpu: Option<GpuContext>,
    egui_ctx: egui::Context,
    egui_state: Option<egui_winit::State>,
    egui_renderer: Option<egui_wgpu::Renderer>,
    /// UDP 发现层端点。
    announcer: Option<RoomAnnouncer>,
    search_listener: Option<RoomSearchListener>,
    searcher: Option<RoomSearcher>,
    browser: Option<RoomBrowser>,
    /// TCP 房间会话端点（房主 / 加入方互斥）。
    host_session: Option<RoomHost>,
    guest_session: Option<RoomGuest>,
    /// 加入方 TCP 目标（从房间列表的 host 字段解析）。
    guest_target: Option<SocketAddr>,
    /// 大厅搜索请求是否已发过一次（进入大厅时发，刷新按钮再发）。
    search_sent: bool,
    frames: u32,
    /// 会话层倒计时截止时刻（墙钟只驱动房间握手，不驱动 30 Hz 累加器）。
    countdown_deadline: Option<Instant>,
    /// 本机导出目录变更后待重算的权威摘要（开始倒计时前刷新一次）。
    identity_stale: bool,
    /// 经典皮肤（表现层只读派生，缺源时中性回落）。
    skin: MenuSkin,
    /// i18n 文案档位：字体可用走中文，缺源中性回落 ASCII。
    texts: &'static MenuTexts,
}

impl MenuHost {
    fn new(paths: Option<&RealMapPaths>) -> Self {
        // 字体注入点：运行时读本机合法导出字体，缺源中性回落 default_fonts + ASCII。
        let egui_ctx = egui::Context::default();
        let texts = menu_texts(
            crate::client_fonts::configure(
                &egui_ctx,
                paths.and_then(|paths| paths.fonts_dir.as_deref()),
            )
            .locale(),
        );
        let mut skin = MenuSkin::load(paths);
        skin.upload(&egui_ctx);
        Self {
            state: MenuState::default(),
            outcome: None,
            window: None,
            gpu: None,
            egui_ctx,
            egui_state: None,
            egui_renderer: None,
            announcer: None,
            search_listener: None,
            searcher: None,
            browser: None,
            host_session: None,
            guest_session: None,
            guest_target: None,
            search_sent: false,
            frames: 0,
            countdown_deadline: None,
            identity_stale: false,
            skin,
            texts,
        }
    }

    /// 计算本机导出身份摘要（只在进入房间 / 开始倒计时时调用，不逐帧计算）。
    fn local_identity(&self) -> Result<MapIdentity, String> {
        compute_identity(
            Path::new(&self.state.settings.map_dir),
            Path::new(&self.state.settings.defs_dir),
        )
    }

    /// 装配前同源预检：本机摘要 MUST 与房主权威摘要逐项一致。
    fn preflight_identity(&self) -> Result<MapIdentity, String> {
        let actual = self.local_identity()?;
        verify_identity(&self.state.expected_identity, &actual)?;
        Ok(actual)
    }

    /// 把预检失败以英文结构化日志留痕，并在房间聊天落一行 ASCII 提示。
    fn report_preflight_failure(&mut self, error: &str) {
        let texts = self.texts;
        log::warn!(target: "w3_client", "room preflight failed: error={}", error);
        self.state.apply(MenuAction::AppendChat(ChatLine {
            sender: "System".into(),
            text: texts.chat_preflight_failed.into(),
        }));
    }

    /// 按当前屏维护发现层与 TCP 会话端点；所有 socket 非阻塞，不阻塞重绘。
    fn sync_sessions(&mut self) {
        let screen = self.state.screen;
        if self.state.host {
            self.browser = None;
            self.searcher = None;
            self.guest_session = None;
            let hosting = matches!(screen, MenuScreen::CreateGame | MenuScreen::Room);
            if hosting {
                // 房主会话票据：由会话地址 + 房间名稳定派生，加入方经
                // `JoinAccept` 同步，仅作会话层一致性留痕，不进权威状态。
                if self.state.session_id == 0 {
                    let identity = format!(
                        "{}|{}",
                        self.state.settings.session, self.state.settings.game_name
                    );
                    self.state.session_id = w3_net::melee::fnv1a64(identity.as_bytes());
                }
                if self.announcer.is_none() {
                    self.announcer =
                        ok_or_warn(RoomAnnouncer::new(&[]), "room announcer unavailable");
                }
                if self.search_listener.is_none() {
                    self.search_listener = ok_or_warn(
                        RoomSearchListener::new(),
                        "room search listener unavailable",
                    );
                }
                if screen == MenuScreen::Room && self.host_session.is_none() {
                    // 房主权威导出摘要：只在进入房间时算一次，JoinAccept
                    // 与开局预检都以它为基准；目录改动在开始倒计时时刷新。
                    match self.local_identity() {
                        Ok(identity) => self.state.expected_identity = identity,
                        Err(error) => {
                            log::warn!(target: "w3_client", "room host identity failed: error={}", error);
                        }
                    }
                    self.identity_stale = false;
                    let address = self.state.settings.session.clone();
                    self.host_session =
                        ok_or_warn(RoomHost::bind(&address), "room host bind failed");
                }
            } else {
                self.close_host();
            }
        } else {
            self.close_host();
            let browsing = matches!(screen, MenuScreen::Lan | MenuScreen::Room);
            if browsing && self.browser.is_none() {
                self.browser = ok_or_warn(RoomBrowser::new(), "room browser unavailable");
            }
            if !browsing {
                self.browser = None;
                self.searcher = None;
                self.search_sent = false;
            }
            if screen == MenuScreen::Lan && !self.search_sent {
                if self.searcher.is_none() {
                    self.searcher = ok_or_warn(RoomSearcher::new(), "room searcher unavailable");
                }
                if let Some(searcher) = self.searcher.as_ref() {
                    if let Err(error) = searcher.send_search() {
                        log::warn!(target: "w3_client", "room search send failed: error={}", error);
                    }
                }
                self.search_sent = true;
            }
            if screen == MenuScreen::Room && self.guest_session.is_none() {
                if let Some(target) = self.guest_target {
                    match RoomGuest::connect(target) {
                        Ok(mut guest) => {
                            let request = RoomMessage::JoinRequest {
                                name: self.state.player_name.clone(),
                            };
                            if let Err(error) = guest.send(&request) {
                                log::warn!(target: "w3_client", "room join send failed: error={}", error);
                            }
                            self.guest_session = Some(guest);
                        }
                        Err(error) => {
                            log::warn!(target: "w3_client", "room join failed: error={}", error);
                            self.apply_all(vec![MenuAction::Back]);
                        }
                    }
                }
            }
            if screen != MenuScreen::Room {
                self.guest_session = None;
                self.guest_target = None;
            }
        }
    }

    /// 房主退出房间：广播撤销并释放发现 / 会话端点。
    fn close_host(&mut self) {
        if self.host_session.is_some() {
            let identity = self.room_identity();
            if let Some(announcer) = self.announcer.as_ref() {
                if let Err(error) = announcer.announce_decreate(&identity) {
                    log::warn!(target: "w3_client", "room decreate failed: error={}", error);
                }
            }
        }
        self.host_session = None;
        self.announcer = None;
        self.search_listener = None;
    }

    fn room_identity(&self) -> RoomIdentity {
        RoomIdentity {
            relay: self.state.settings.relay.clone(),
            game_name: self.state.settings.game_name.clone(),
        }
    }

    fn room_beacon(&self) -> RoomBeacon {
        let players = 1 + self
            .host_session
            .as_ref()
            .map(|session| session.client_count() as u8)
            .unwrap_or(0);
        RoomBeacon::from_settings(&self.state.settings, &self.state.settings.session, players)
    }

    /// 每帧非阻塞驱动发现层与 TCP 会话，产出的动作统一回写状态机。
    fn tick_sessions(&mut self) {
        let texts = self.texts;
        let mut actions = Vec::new();
        if self.state.host {
            let beacon = self.room_beacon();
            if let (Some(listener), Some(announcer)) =
                (self.search_listener.as_ref(), self.announcer.as_ref())
            {
                for ip in listener.poll() {
                    if let Err(error) = announcer.send_game_info(&beacon, ip) {
                        log::warn!(target: "w3_client", "game info unicast failed: error={}", error);
                    }
                }
            }
            if let Some(session) = self.host_session.as_mut() {
                match session.poll() {
                    Ok(events) => {
                        handle_host_events(&mut self.state, session, events, texts, &mut actions)
                    }
                    Err(error) => {
                        log::warn!(target: "w3_client", "room host poll failed: error={}", error);
                    }
                }
                session.compact();
            }
            if self.state.screen == MenuScreen::Room && self.frames % ANNOUNCE_EVERY_FRAMES == 0 {
                if let Some(announcer) = self.announcer.as_ref() {
                    if let Err(error) = announcer.announce(&beacon) {
                        log::warn!(target: "w3_client", "room announce failed: error={}", error);
                    }
                }
            }
        } else {
            if let Some(browser) = self.browser.as_mut() {
                let rooms = browser.poll();
                if rooms != self.state.rooms {
                    actions.push(MenuAction::SetRooms(rooms));
                }
            }
            if let Some(guest) = self.guest_session.as_mut() {
                match guest.poll() {
                    Ok(messages) => {
                        for message in messages {
                            collect_guest_actions(message, texts, &mut actions);
                        }
                    }
                    Err(error) => {
                        log::warn!(target: "w3_client", "room guest poll failed: error={}", error);
                        actions.push(MenuAction::AppendChat(ChatLine {
                            sender: "System".into(),
                            text: texts.chat_disconnected.into(),
                        }));
                        actions.push(MenuAction::Back);
                    }
                }
            }
        }
        self.apply_all(actions);
        self.tick_countdown();
    }

    fn apply_all(&mut self, actions: Vec<MenuAction>) {
        if actions.is_empty() {
            return;
        }
        let mut launched = false;
        for action in &actions {
            if self.outcome.is_some() {
                break;
            }
            if matches!(action, MenuAction::RefreshRooms) {
                self.search_sent = false;
            }
            if let MenuAction::JoinRoom(index) = action {
                self.guest_target = self
                    .state
                    .rooms
                    .get(*index)
                    .and_then(|room| room.host.parse::<SocketAddr>().ok());
                if self.guest_target.is_none() {
                    log::warn!(target: "w3_client", "room join address invalid: index={}", index);
                }
            }
            let outcome = self.state.apply(action.clone());
            if matches!(outcome, MenuOutcome::Launch(_)) {
                launched = true;
            }
            if !matches!(outcome, MenuOutcome::None) {
                self.outcome = Some(outcome);
            }
        }
        // 房主不在自己的广播接收列表里，聊天本地另行落地一行。
        for action in &actions {
            if let MenuAction::SendChat(text) = action {
                if self.state.host && !text.trim().is_empty() {
                    self.state.apply(MenuAction::AppendChat(ChatLine {
                        sender: self.state.player_name.clone(),
                        text: text.clone(),
                    }));
                }
            }
        }
        let outgoing = self.outgoing_messages(&actions);
        self.send_outgoing(outgoing);
        if launched && self.state.host {
            self.on_host_start();
        }
        // 本机导出目录改动只标记 stale，不在每次击键时重算 6 MiB 摘要；
        // 开始倒计时前由 `on_countdown` 刷新一次并广播权威摘要。
        if self.state.host
            && actions.iter().any(|action| {
                matches!(action, MenuAction::SetMapDir(_) | MenuAction::SetDefsDir(_))
            })
        {
            self.identity_stale = true;
        }
        if self.state.host
            && actions
                .iter()
                .any(|action| matches!(action, MenuAction::StartGame))
            && self.state.countdown > 0
        {
            self.on_countdown();
        }
        if !self.state.host
            && actions
                .iter()
                .any(|action| matches!(action, MenuAction::BeginCountdown(_)))
        {
            self.on_guest_countdown();
        }
    }

    /// 房主点 Start Game：刷新权威摘要 → 广播倒计时 → 本机装配前预检。
    fn on_countdown(&mut self) {
        if self.identity_stale {
            match self.local_identity() {
                Ok(identity) => {
                    self.state.expected_identity = identity;
                    if let Some(session) = self.host_session.as_mut() {
                        if let Err(error) =
                            session.broadcast(&RoomMessage::MapIdentity { identity })
                        {
                            log::warn!(target: "w3_client", "room identity broadcast failed: error={}", error);
                        }
                    }
                }
                Err(error) => self.report_preflight_failure(&error),
            }
            self.identity_stale = false;
        }
        let seconds = self.state.countdown;
        self.countdown_deadline = Some(Instant::now() + Duration::from_secs(u64::from(seconds)));
        if let Some(session) = self.host_session.as_mut() {
            if let Err(error) = session.broadcast(&RoomMessage::CountdownStart { seconds }) {
                log::warn!(target: "w3_client", "room countdown broadcast failed: error={}", error);
            }
        }
        match self.preflight_identity() {
            Ok(_) => {
                self.state.apply(MenuAction::MarkLoaded(0));
            }
            Err(error) => self.report_preflight_failure(&error),
        }
    }

    /// 加入方收到倒计时：做同一份装配前预检，通过后回 `LoadComplete`。
    fn on_guest_countdown(&mut self) {
        let seconds = self.state.countdown;
        self.countdown_deadline = Some(Instant::now() + Duration::from_secs(u64::from(seconds)));
        match self.preflight_identity() {
            Ok(_) => {
                let slot = self.state.local_slot as u8;
                self.state.apply(MenuAction::MarkLoaded(slot));
                self.send_outgoing(vec![RoomMessage::LoadComplete { slot }]);
            }
            Err(error) => self.report_preflight_failure(&error),
        }
    }

    /// 每帧推进会话层倒计时；归零后由房主裁决是否广播 `StartGame`。
    fn tick_countdown(&mut self) {
        let texts = self.texts;
        let Some(deadline) = self.countdown_deadline else {
            return;
        };
        let remaining = deadline
            .saturating_duration_since(Instant::now())
            .as_secs_f64()
            .ceil() as u8;
        if remaining > 0 {
            if self.state.countdown != remaining {
                self.state.apply(MenuAction::SetCountdown(remaining));
            }
            return;
        }
        self.countdown_deadline = None;
        self.state.apply(MenuAction::SetCountdown(0));
        if self.state.host {
            let present = self
                .host_session
                .as_ref()
                .map(|session| session.accepted_slots())
                .unwrap_or_else(|| vec![0]);
            if self.state.all_loaded(&present) {
                // 收齐全部在场席位的预检确认才启动；`apply_all` 检测到
                // Launch 后在 `on_host_start` 广播 StartGame 并撤销房间。
                self.apply_all(vec![MenuAction::LaunchNow]);
                return;
            }
            log::warn!(
                target: "w3_client",
                "room countdown aborted: reason=load_incomplete present={} loaded={}",
                present.len(),
                self.state.loaded_slots.len(),
            );
            self.state.apply(MenuAction::CancelCountdown);
            self.state.apply(MenuAction::AppendChat(ChatLine {
                sender: "System".into(),
                text: texts.chat_load_incomplete.into(),
            }));
        } else {
            // 加入方未等到房主 StartGame：取消倒计时留在房间，不擅自启动。
            self.state.apply(MenuAction::CancelCountdown);
            self.state.apply(MenuAction::AppendChat(ChatLine {
                sender: "System".into(),
                text: texts.chat_load_incomplete.into(),
            }));
        }
    }

    /// 用户动作 → 会话消息（用 apply 之后的权威槽位值，保证两端同源）。
    fn outgoing_messages(&self, actions: &[MenuAction]) -> Vec<RoomMessage> {
        let mut out = Vec::new();
        for action in actions {
            match action {
                MenuAction::SetSlotRace(index, _)
                | MenuAction::SetSlotColor(index, _)
                | MenuAction::SetSlotTeam(index, _)
                | MenuAction::SetSlotHandicap(index, _)
                | MenuAction::SetSlotKind(index, _)
                | MenuAction::SetSlotDifficulty(index, _) => {
                    if let Some(slot) = self.state.settings.slots.get(*index).copied() {
                        if self.state.host {
                            out.push(RoomMessage::SlotUpdate {
                                index: *index as u8,
                                slot,
                            });
                        } else if *index == self.state.local_slot {
                            out.push(RoomMessage::SlotRequest {
                                index: *index as u8,
                                slot,
                            });
                        }
                    }
                }
                MenuAction::SetRevealed(_)
                | MenuAction::SetTeamsTogether(_)
                | MenuAction::SetLockTeams(_)
                | MenuAction::SetStartingResources(_)
                | MenuAction::SetGameSpeed(_)
                | MenuAction::SetObserverMode(_)
                    if self.state.host =>
                {
                    out.push(RoomMessage::MapOptions {
                        options: self.state.settings.options,
                    });
                }
                MenuAction::SendChat(text) if !text.trim().is_empty() => {
                    out.push(RoomMessage::Chat {
                        sender: self.state.local_slot as u8,
                        text: text.clone(),
                    });
                }
                // 倒计时 / StartGame / LoadComplete 由对应握手阶段统一发，
                // 不在这里重复发。
                _ => {}
            }
        }
        out
    }

    fn send_outgoing(&mut self, messages: Vec<RoomMessage>) {
        if let Some(session) = self.host_session.as_mut() {
            for message in messages {
                if let Err(error) = session.broadcast(&message) {
                    log::warn!(target: "w3_client", "room broadcast failed: error={}", error);
                }
            }
        } else if let Some(guest) = self.guest_session.as_mut() {
            for message in messages {
                if let Err(error) = guest.send(&message) {
                    log::warn!(target: "w3_client", "room guest send failed: error={}", error);
                }
            }
        }
    }

    /// 房主收齐全员 `LoadComplete` 后：TCP 广播开始 + UDP 撤销房间。
    fn on_host_start(&mut self) {
        if let Some(session) = self.host_session.as_mut() {
            if let Err(error) = session.broadcast(&RoomMessage::StartGame) {
                log::warn!(target: "w3_client", "room start broadcast failed: error={}", error);
            }
        }
        let identity = self.room_identity();
        if let Some(announcer) = self.announcer.as_ref() {
            if let Err(error) = announcer.announce_decreate(&identity) {
                log::warn!(target: "w3_client", "room decreate failed: error={}", error);
            }
        }
    }

    fn render_one(&mut self) -> Result<(), String> {
        let Some(window) = self.window.as_ref() else {
            return Ok(());
        };
        let Some(gpu) = self.gpu.as_ref() else {
            return Ok(());
        };
        let raw_input = self
            .egui_state
            .as_mut()
            .ok_or("menu: reason=egui_state_not_ready")?
            .take_egui_input(window.as_ref());
        // 绘制层只读消费状态的快照；动作在 GPU 借用结束后统一回写。
        let snapshot = self.state.clone();
        let mut actions = Vec::new();
        let output = self.egui_ctx.run_pass(raw_input, |ctx| {
            actions = super::ui::draw_with_texts(ctx, &snapshot, &self.skin, self.texts);
        });
        let egui::FullOutput {
            platform_output,
            mut textures_delta,
            shapes,
            pixels_per_point,
            ..
        } = output;
        let paint_jobs = self.egui_ctx.tessellate(shapes, pixels_per_point);
        let screen = ScreenDescriptor {
            size_in_pixels: [gpu.width, gpu.height],
            pixels_per_point,
        };
        let mut renderer = self.egui_renderer.take();
        gpu.render_overlay_only(|device, queue, color_view, format, encoder| {
            let painter = renderer.get_or_insert_with(|| {
                egui_wgpu::Renderer::new(device, format, egui_wgpu::RendererOptions::default())
            });
            for (id, deltas) in &textures_delta.set {
                for delta in deltas {
                    painter.update_texture(device, queue, *id, delta);
                }
            }
            let _callbacks = painter.update_buffers(device, queue, encoder, &paint_jobs, &screen);
            let color_attachments = [Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.04,
                        g: 0.05,
                        b: 0.08,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })];
            {
                let mut pass = encoder
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("w3-client menu pass"),
                        color_attachments: &color_attachments,
                        depth_stencil_attachment: None,
                        ..Default::default()
                    })
                    .forget_lifetime();
                painter.render(&mut pass, &paint_jobs, &screen);
            }
            for id in &textures_delta.free {
                painter.free_texture(id);
            }
            textures_delta.clear();
        })
        .map_err(|error| format!("menu: reason=render_failed error={error}"))?;
        self.egui_renderer = renderer;
        self.egui_state
            .as_mut()
            .expect("egui state checked above")
            .handle_platform_output(window.as_ref(), platform_output);
        self.frames = self.frames.saturating_add(1);
        self.apply_all(actions);
        Ok(())
    }
}

/// 房主事件 → 状态机动作 + 权威广播（自由函数，借用与 `host_session` 分离）。
fn handle_host_events(
    state: &mut MenuState,
    session: &mut RoomHost,
    events: Vec<RoomEvent>,
    texts: &'static MenuTexts,
    actions: &mut Vec<MenuAction>,
) {
    for event in events {
        match event {
            RoomEvent::JoinRequest { client, name } => {
                let slot = state
                    .settings
                    .slots
                    .iter()
                    .enumerate()
                    .skip(1)
                    .find(|(_, slot)| slot.kind == super::state::SlotKind::Open)
                    .map(|(index, _)| index as u8);
                let Some(slot) = slot else {
                    let _ = session.reject_join(client, RejectReason::Full);
                    continue;
                };
                let accept = RoomMessage::JoinAccept {
                    slot,
                    game_name: state.settings.game_name.clone(),
                    map_name: state.settings.map_name.clone(),
                    relay: state.settings.relay.clone(),
                    options: state.settings.options,
                    slots: state.settings.slots.clone(),
                    session_id: state.session_id,
                    identity: state.expected_identity,
                };
                if let Err(error) = session.accept_join(client, slot, &accept) {
                    log::warn!(target: "w3_client", "room accept failed: error={}", error);
                    continue;
                }
                if let Some(current) = state.settings.slots.get(slot as usize).copied() {
                    let _ = session.broadcast(&RoomMessage::SlotUpdate {
                        index: slot,
                        slot: current,
                    });
                }
                actions.push(MenuAction::AppendChat(ChatLine {
                    sender: "System".into(),
                    text: format!("{} {}", name, texts.chat_joined),
                }));
            }
            RoomEvent::SlotRequest {
                client,
                index,
                slot,
            } => {
                if session.slot_of(client) != Some(index) {
                    log::warn!(target: "w3_client", "room slot request rejected: reason=slot_mismatch client={}", client);
                    continue;
                }
                actions.push(MenuAction::ApplyHostSlot { index, slot });
                if let Err(error) = session.broadcast(&RoomMessage::SlotUpdate { index, slot }) {
                    log::warn!(target: "w3_client", "room slot broadcast failed: error={}", error);
                }
            }
            RoomEvent::Chat { client, text } => {
                let sender = session.slot_of(client).unwrap_or(0);
                if let Err(error) = session.broadcast(&RoomMessage::Chat {
                    sender,
                    text: text.clone(),
                }) {
                    log::warn!(target: "w3_client", "room chat broadcast failed: error={}", error);
                }
                actions.push(MenuAction::AppendChat(ChatLine {
                    sender: format!("P{sender}"),
                    text,
                }));
            }
            RoomEvent::LoadComplete { client, slot } => {
                if session.slot_of(client) != Some(slot) {
                    log::warn!(
                        target: "w3_client",
                        "room load complete rejected: reason=slot_mismatch client={} slot={}",
                        client,
                        slot,
                    );
                    continue;
                }
                actions.push(MenuAction::MarkLoaded(slot));
            }
            RoomEvent::Disconnected { client } => {
                if let Some(slot) = session.slot_of(client) {
                    let _ = session.broadcast(&RoomMessage::Leave { slot });
                    actions.push(MenuAction::AppendChat(ChatLine {
                        sender: "System".into(),
                        text: format!("P{} {}", slot, texts.chat_left),
                    }));
                }
            }
            RoomEvent::Connected { .. } => {}
        }
    }
}

/// 把 `Result` 的失败以英文结构化日志留痕，降级为 `None`（不 panic）。
fn ok_or_warn<T>(result: Result<T, String>, context: &str) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            log::warn!(target: "w3_client", "{}: error={}", context, error);
            None
        }
    }
}

/// 加入方会话消息 → 状态机动作。
fn collect_guest_actions(
    message: RoomMessage,
    texts: &'static MenuTexts,
    actions: &mut Vec<MenuAction>,
) {
    match message {
        RoomMessage::JoinAccept {
            slot,
            game_name,
            map_name,
            relay,
            options,
            slots,
            session_id,
            identity,
        } => actions.push(MenuAction::ApplyRoomSnapshot {
            slot,
            game_name,
            map_name,
            relay,
            options,
            slots,
            session_id,
            identity,
        }),
        RoomMessage::SlotUpdate { index, slot } => {
            actions.push(MenuAction::ApplyRemoteSlot { index, slot });
        }
        RoomMessage::MapOptions { options } => {
            actions.push(MenuAction::ApplyRemoteOptions(options));
        }
        RoomMessage::MapIdentity { identity } => {
            actions.push(MenuAction::ApplyRemoteIdentity(identity));
        }
        RoomMessage::Chat { sender, text } => actions.push(MenuAction::AppendChat(ChatLine {
            sender: format!("P{sender}"),
            text,
        })),
        RoomMessage::CountdownStart { seconds } => {
            actions.push(MenuAction::BeginCountdown(seconds));
            actions.push(MenuAction::AppendChat(ChatLine {
                sender: "System".into(),
                text: texts.chat_starting.into(),
            }));
        }
        RoomMessage::StartGame => actions.push(MenuAction::HostStarted),
        RoomMessage::JoinReject { reason } => {
            log::debug!(target: "w3_client", "room join rejected: reason={:?}", reason);
            actions.push(MenuAction::AppendChat(ChatLine {
                sender: "System".into(),
                text: texts.chat_rejected.into(),
            }));
            actions.push(MenuAction::Back);
        }
        RoomMessage::Leave { slot } => {
            // 槽位回 Open 由房主权威广播决定，这里只留系统行。
            actions.push(MenuAction::AppendChat(ChatLine {
                sender: "System".into(),
                text: format!("P{} {}", slot, texts.chat_left),
            }));
        }
        _ => {
            log::debug!(target: "w3_client", "room guest ignored message: kind={:?}", message.kind());
        }
    }
}

impl ApplicationHandler<()> for MenuHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let window = match event_loop.create_window(
            Window::default_attributes()
                .with_title(self.texts.window_title)
                .with_inner_size(winit::dpi::LogicalSize::new(1024.0, 768.0)),
        ) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                log::error!(target: "w3_client", "menu window creation failed: error={}", error);
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        let gpu = match GpuContext::new(&window, size.width, size.height) {
            Ok(gpu) => gpu,
            Err(error) => {
                log::error!(target: "w3_client", "menu gpu init failed: error={}", error);
                event_loop.exit();
                return;
            }
        };
        self.egui_state = Some(egui_winit::State::new(
            self.egui_ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref() as &dyn wgpu::rwh::HasDisplayHandle,
            Some(window.scale_factor() as f32),
            None,
            None,
        ));
        self.gpu = Some(gpu);
        self.window = Some(window);
        log::info!(
            target: "w3_client",
            "menu window ready: width={} height={} screen={:?}",
            size.width,
            size.height,
            self.state.screen,
        );
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(state)) = (&self.window, &mut self.egui_state) {
            let _ = state.on_window_event(window.as_ref(), &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.render_one() {
                    log::error!(target: "w3_client", "menu render failed: frame={} error={}", self.frames, error);
                }
                self.sync_sessions();
                self.tick_sessions();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.outcome.is_some() {
            event_loop.exit();
            return;
        }
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

/// 运行菜单窗口；返回 `Some(LaunchConfig)` 表示进入对局，
/// `None` 表示退出 / 关闭窗口。失败以英文 `key=value` 明确返回。
pub fn run_menu() -> Result<Option<LaunchConfig>, String> {
    let event_loop = EventLoop::builder()
        .build()
        .map_err(|error| format!("menu: reason=event_loop_failed error={error}"))?;
    // 可选本机导出配置：缺配置 / 缺键由字体与皮肤装配点显式降级，不静默合成默认。
    let paths = match load_paths(Path::new("config.toml")) {
        Ok(paths) => Some(paths),
        Err(error) => {
            log::warn!(
                target: "w3_client",
                "menu presentation config unavailable: error={} scope=presentation_only fallback=default_widgets",
                error
            );
            None
        }
    };
    let mut host = MenuHost::new(paths.as_ref());
    event_loop
        .run_app(&mut host)
        .map_err(|error| format!("menu: reason=run_app_failed error={error}"))?;
    match host.outcome {
        Some(MenuOutcome::Launch(config)) => Ok(Some(config)),
        _ => Ok(None),
    }
}
