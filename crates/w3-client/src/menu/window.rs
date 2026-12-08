//! 前置菜单窗口宿主：winit 事件循环 + egui-wgpu overlay。
//!
//! 复用 `w3-render::GpuContext` 的 surface / device / queue，只跑 2D overlay，
//! 不装配 `RtsMatch`、不推进 30 Hz 累加器、不提交任何权威命令（ADR 0002）。
//! 房间发现是会话层 UDP 广播，不进 lockstep 帧流；菜单结束后把
//! `LaunchConfig` 交给联机装配入口。

use std::sync::Arc;

use egui_wgpu::ScreenDescriptor;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use super::discovery::{RoomAnnouncer, RoomBeacon, RoomBrowser, StartSignal};
use super::state::{LaunchConfig, MenuAction, MenuOutcome, MenuScreen, MenuState};
use crate::i18n::MENU;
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
    announcer: Option<RoomAnnouncer>,
    browser: Option<RoomBrowser>,
    frames: u32,
}

impl MenuHost {
    fn new() -> Self {
        Self {
            state: MenuState::default(),
            outcome: None,
            window: None,
            gpu: None,
            egui_ctx: egui::Context::default(),
            egui_state: None,
            egui_renderer: None,
            announcer: None,
            browser: None,
            frames: 0,
        }
    }

    /// 按当前屏维护发现层：房主广播、加入方浏览；同一进程不同时持有两端。
    fn sync_discovery(&mut self) {
        if self.state.host {
            self.browser = None;
            if self.state.screen == MenuScreen::Room && self.announcer.is_none() {
                self.announcer = match RoomAnnouncer::new(&[]) {
                    Ok(announcer) => Some(announcer),
                    Err(error) => {
                        log::warn!(target: "w3_client", "room announcer unavailable: error={}", error);
                        None
                    }
                };
            }
            if self.state.screen != MenuScreen::Room {
                self.announcer = None;
            }
        } else {
            self.announcer = None;
            // 加入方在大厅与房间屏都要持有发现端口：房间屏仍需接收房主的
            // Start Game 信号，不能一进房间就释放 browser。
            let browsing = matches!(self.state.screen, MenuScreen::Lan | MenuScreen::Room);
            if browsing && self.browser.is_none() {
                self.browser = match RoomBrowser::new() {
                    Ok(browser) => Some(browser),
                    Err(error) => {
                        log::warn!(target: "w3_client", "room browser unavailable: error={}", error);
                        None
                    }
                };
            }
            if !browsing {
                self.browser = None;
            }
        }
    }

    /// 会话层 tick：只在列表变化时回写状态机，避免每帧清空选中行。
    fn tick_discovery(&mut self) {
        let mut actions = Vec::new();
        if let Some(browser) = self.browser.as_mut() {
            let rooms = browser.poll();
            if rooms != self.state.rooms {
                actions.push(MenuAction::SetRooms(rooms));
            }
            // 房主 Start Game 广播：只接受当前房间身份匹配的信号，
            // 且只在加入方房间屏生效（状态机再判一次 host / screen）。
            for signal in browser.take_start_signals() {
                if signal.relay == self.state.settings.relay
                    && signal.game_name == self.state.settings.game_name
                {
                    actions.push(MenuAction::HostStarted);
                }
            }
        }
        if self.state.host && self.state.screen == MenuScreen::Room {
            if self.frames % ANNOUNCE_EVERY_FRAMES == 0 {
                let beacon =
                    RoomBeacon::from_settings(&self.state.settings, &self.state.settings.relay, 1);
                if let Some(announcer) = self.announcer.as_ref() {
                    if let Err(error) = announcer.announce(&beacon) {
                        log::warn!(target: "w3_client", "room announce failed: error={}", error);
                    }
                }
            }
        }
        self.apply_all(actions);
    }

    fn apply_all(&mut self, actions: Vec<MenuAction>) {
        for action in actions {
            if self.outcome.is_some() {
                return;
            }
            let outcome = self.state.apply(action);
            if matches!(outcome, MenuOutcome::Launch(_)) && self.state.host {
                // 房主点 Start Game 时广播一次信号，加入方据此进入同一对局；
                // 信号只带房间身份，不携带权威命令 / 帧号（ADR 0005）。
                let signal = StartSignal {
                    relay: self.state.settings.relay.clone(),
                    game_name: self.state.settings.game_name.clone(),
                };
                if let Some(announcer) = self.announcer.as_ref() {
                    // 幂等重发 3 次覆盖 UDP 丢包；加入方按信号内容去重，
                    // 不新增协议状态、不进 lockstep 帧流。
                    for attempt in 0..3 {
                        if let Err(error) = announcer.announce_start(&signal) {
                            log::warn!(target: "w3_client", "start signal announce failed: attempt={} error={}", attempt, error);
                        }
                    }
                }
            }
            if !matches!(outcome, MenuOutcome::None) {
                self.outcome = Some(outcome);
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
            actions = super::ui::draw(ctx, &snapshot);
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

impl ApplicationHandler<()> for MenuHost {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let window = match event_loop.create_window(
            Window::default_attributes()
                .with_title(MENU.window_title)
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
                self.sync_discovery();
                self.tick_discovery();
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

/// 运行菜单窗口；返回 `Some(LaunchConfig)` 表示房主点了 Start Game，
/// `None` 表示退出 / 关闭窗口。失败以英文 `key=value` 明确返回。
pub fn run_menu() -> Result<Option<LaunchConfig>, String> {
    let event_loop = EventLoop::builder()
        .build()
        .map_err(|error| format!("menu: reason=event_loop_failed error={error}"))?;
    let mut host = MenuHost::new();
    event_loop
        .run_app(&mut host)
        .map_err(|error| format!("menu: reason=run_app_failed error={error}"))?;
    match host.outcome {
        Some(MenuOutcome::Launch(config)) => Ok(Some(config)),
        _ => Ok(None),
    }
}
