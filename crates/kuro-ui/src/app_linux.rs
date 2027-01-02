use crate::app::{FrameInfo, KeyMods, KuroApp, Waker};
use crate::canvas::Canvas;
use crate::layout::{Breakpoint, Rect};
use crate::theme::{detect_os_accent_color, detect_os_dark_mode, ChromeStyle, Color, Theme};
use crate::widgets::{uses_client_window_controls, InputState, Ui, WindowCommand};
use softbuffer::{Context, Surface};
use std::collections::HashMap;
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::platform::wayland::WindowAttributesExtWayland;
use winit::window::{Window, WindowAttributes, WindowId};

#[derive(Clone)]
pub(crate) struct PlatformWaker {
    proxy: EventLoopProxy<()>,
}

impl PlatformWaker {
    pub(crate) fn wake(&self) {
        let _ = self.proxy.send_event(());
    }
}

struct LinuxRuntime<A: KuroApp> {
    app: A,
    window: Option<Rc<Window>>,
    _context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    canvas: Canvas,
    input: InputState,
    modifiers: ModifiersState,
    active_slider_id: Option<u64>,
    anims: HashMap<u64, f32>,
    last_frame: Instant,
    next_poll: Option<Instant>,
    needs_anim_frame: bool,
    is_focused: bool,
    os_dark: bool,
    os_accent: Option<Color>,
    titlebar_interactive: Vec<Rect>,
    titlebar_height: f32,
}

impl<A: KuroApp> LinuxRuntime<A> {
    fn new(app: A) -> Self {
        let poll = app
            .poll_interval_ms()
            .map(|ms| Instant::now() + Duration::from_millis(ms.max(50) as u64));
        Self {
            app,
            window: None,
            _context: None,
            surface: None,
            canvas: Canvas::new(1.0),
            input: InputState::default(),
            modifiers: ModifiersState::empty(),
            active_slider_id: None,
            anims: HashMap::new(),
            last_frame: Instant::now(),
            next_poll: poll,
            needs_anim_frame: false,
            is_focused: true,
            os_dark: detect_os_dark_mode(),
            os_accent: detect_os_accent_color(),
            titlebar_interactive: Vec::with_capacity(16),
            titlebar_height: 32.0,
        }
    }

    fn request_redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    fn paint(&mut self, event_loop: &ActiveEventLoop) {
        let (Some(win), Some(surface)) = (self.window.clone(), self.surface.as_mut()) else {
            return;
        };
        let phys = win.inner_size();
        if phys.width == 0 || phys.height == 0 {
            return;
        }
        let scale = win.scale_factor().max(1.0) as f32;
        self.canvas.set_scale(scale);
        self.canvas.ensure_size(phys.width, phys.height);

        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame = now;

        let dip_w = phys.width as f32 / scale;
        let dip_h = phys.height as f32 / scale;

        let theme = self
            .app
            .custom_theme()
            .unwrap_or_else(|| Theme::resolve(self.app.theme_preset()));
        self.titlebar_height = if uses_client_window_controls() {
            theme.layout.titlebar_height
        } else if theme.layout.chrome == ChromeStyle::TopTabStrip {
            theme.layout.titlebar_height + 6.0
        } else {
            0.0
        };
        self.titlebar_interactive.clear();

        let info = FrameInfo {
            viewport: Rect::new(0.0, 0.0, dip_w, dip_h),
            dpi: 96.0 * scale,
            scale,
            dt,
            breakpoint: Breakpoint::from_width(dip_w),
            os_dark: self.os_dark,
            os_accent: self.os_accent,
            is_maximized: win.is_maximized(),
            is_focused: self.is_focused,
        };

        let mut needs_anim_frame = false;
        let mut window_cmd = WindowCommand::None;

        self.canvas.begin_draw(theme.colors.bg_canvas);
        {
            let mut ui = Ui {
                canvas: &self.canvas,
                theme,
                input: self.input,
                dt,
                active_slider_id: &mut self.active_slider_id,
                anims: &mut self.anims,
                needs_anim_frame: &mut needs_anim_frame,
                titlebar_interactive: &mut self.titlebar_interactive,
                window_cmd: &mut window_cmd,
            };
            self.app.render(&mut ui, &info);
        }

        self.needs_anim_frame = needs_anim_frame;
        self.input.mouse_just_pressed = false;
        self.input.mouse_just_released = false;
        self.input.wheel_delta = 0.0;

        if let (Some(nz_w), Some(nz_h)) = (NonZeroU32::new(phys.width), NonZeroU32::new(phys.height))
        {
            if surface.resize(nz_w, nz_h).is_ok() {
                if let Ok(mut buf) = surface.buffer_mut() {
                    self.canvas.present_to_xrgb(&mut buf);
                    let _ = buf.present();
                }
            }
        }

        match window_cmd {
            WindowCommand::None => {}
            WindowCommand::Minimize => win.set_minimized(true),
            WindowCommand::ToggleMaximize => win.set_maximized(!win.is_maximized()),
            WindowCommand::Close => {
                if self.app.on_close_request(0) {
                    self.app.on_destroy();
                    event_loop.exit();
                }
            }
        }
    }
}

fn map_key_to_vk(ev: &KeyEvent) -> Option<u32> {
    match &ev.logical_key {
        Key::Named(NamedKey::Escape) => Some(0x1B),
        Key::Named(NamedKey::Enter) => Some(0x0D),
        Key::Named(NamedKey::Backspace) => Some(0x08),
        Key::Named(NamedKey::Delete) => Some(0x2E),
        Key::Named(NamedKey::Space) => Some(0x20),
        Key::Named(NamedKey::Tab) => Some(0x09),
        Key::Named(NamedKey::PageUp) => Some(0x21),
        Key::Named(NamedKey::PageDown) => Some(0x22),
        Key::Named(NamedKey::End) => Some(0x23),
        Key::Named(NamedKey::Home) => Some(0x24),
        Key::Named(NamedKey::ArrowLeft) => Some(0x25),
        Key::Named(NamedKey::ArrowUp) => Some(0x26),
        Key::Named(NamedKey::ArrowRight) => Some(0x27),
        Key::Named(NamedKey::ArrowDown) => Some(0x28),
        Key::Named(NamedKey::Insert) => Some(0x2D),
        Key::Character(s) => {
            let ch = s.chars().next()?;
            match ch {
                '\\' | '|' => Some(0xDC),
                '/' | '?' => Some(0xBF),
                '[' | '{' => Some(0xDB),
                ']' | '}' => Some(0xDD),
                _ => {
                    let up = ch.to_ascii_uppercase();
                    if up.is_ascii_alphanumeric() {
                        Some(up as u32)
                    } else {
                        None
                    }
                }
            }
        }
        _ => None,
    }
}

impl<A: KuroApp> ApplicationHandler<()> for LinuxRuntime<A> {
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, _event: ()) {
        self.request_redraw();
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (init_w, init_h) = self.app.initial_size();
        let attrs = WindowAttributes::default()
            .with_title(self.app.title())
            .with_name(self.app.window_class(), self.app.window_class())
            .with_inner_size(LogicalSize::new(init_w as f64, init_h as f64))
            .with_decorations(false)
            .with_visible(!self.app.start_hidden());

        let Ok(win) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let win = Rc::new(win);
        win.set_ime_allowed(true);
        let ctx = Context::new(win.clone()).ok();
        let surface = ctx
            .as_ref()
            .and_then(|c| Surface::new(c, win.clone()).ok());
        self.window = Some(win.clone());
        self._context = ctx;
        self.surface = surface;
        self.app.on_init(0);
        win.request_redraw();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                if self.app.on_close_request(0) {
                    self.app.on_destroy();
                    event_loop.exit();
                }
            }
            WindowEvent::Focused(f) => {
                self.is_focused = f;
                self.request_redraw();
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                self.request_redraw();
            }
            WindowEvent::ModifiersChanged(m) => {
                self.modifiers = m.state();
                self.input.shift_down = self.modifiers.shift_key();
                self.input.ctrl_down =
                    self.modifiers.control_key() || self.modifiers.super_key();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self
                    .window
                    .as_ref()
                    .map(|w| w.scale_factor().max(1.0) as f32)
                    .unwrap_or(1.0);
                self.input.mouse_x = position.x as f32 / scale;
                self.input.mouse_y = position.y as f32 / scale;
                self.input.mouse_inside = true;
                self.request_redraw();
            }
            WindowEvent::CursorLeft { .. } => {
                self.input.mouse_inside = false;
                self.input.mouse_x = -9999.0;
                self.input.mouse_y = -9999.0;
                self.request_redraw();
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                match state {
                    ElementState::Pressed => {
                        // Allow native Wayland/Hyprland window drag from empty titlebar area
                        let in_titlebar = self.input.mouse_y >= 0.0
                            && self.input.mouse_y < self.titlebar_height
                            && !self
                                .titlebar_interactive
                                .iter()
                                .any(|r| r.contains(self.input.mouse_x, self.input.mouse_y));
                        if in_titlebar {
                            if let Some(w) = &self.window {
                                let _ = w.drag_window();
                            }
                        } else {
                            self.input.mouse_down = true;
                            self.input.mouse_just_pressed = true;
                        }
                    }
                    ElementState::Released => {
                        self.input.mouse_down = false;
                        self.input.mouse_just_released = true;
                    }
                }
                self.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 36.0,
                };
                self.input.wheel_delta += dy;
                self.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let ctrl = self.modifiers.control_key() || self.modifiers.super_key();
                let shift = self.modifiers.shift_key();
                let alt = self.modifiers.alt_key();
                let mods = KeyMods { ctrl, shift, alt };
                if let Some(vk) = map_key_to_vk(&event) {
                    self.app.on_key_event(vk, mods);
                }
                if !ctrl && !alt {
                    let mut emitted = false;
                    if let Some(txt) = &event.text {
                        for ch in txt.chars() {
                            if !ch.is_control() {
                                self.app.on_char(ch);
                                emitted = true;
                            }
                        }
                    }
                    if !emitted {
                        match &event.logical_key {
                            Key::Character(s) => {
                                for ch in s.chars() {
                                    if !ch.is_control() {
                                        self.app.on_char(ch);
                                    }
                                }
                            }
                            Key::Named(NamedKey::Space) => {
                                self.app.on_char(' ');
                            }
                            _ => {}
                        }
                    }
                }
                self.request_redraw();
            }
            WindowEvent::Ime(Ime::Commit(txt)) => {
                for ch in txt.chars() {
                    if !ch.is_control() {
                        self.app.on_char(ch);
                    }
                }
                self.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                self.paint(event_loop);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if self.needs_anim_frame {
            self.request_redraw();
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(16)));
            return;
        }
        if let Some(ms) = self.app.poll_interval_ms() {
            let due = self.next_poll.unwrap_or(now);
            if now >= due {
                self.next_poll = Some(now + Duration::from_millis(ms.max(50) as u64));
                self.request_redraw();
            }
            if let Some(next) = self.next_poll {
                event_loop.set_control_flow(ControlFlow::WaitUntil(next));
                return;
            }
        }
        event_loop.set_control_flow(ControlFlow::Wait);
    }
}

pub fn run(mut app: impl KuroApp) -> Result<(), String> {
    let event_loop = EventLoop::<()>::with_user_event()
        .build()
        .map_err(|e| format!("winit event loop error: {e}"))?;
    let waker = Waker::new(PlatformWaker {
        proxy: event_loop.create_proxy(),
    });
    app.on_waker(waker);
    let mut rt = LinuxRuntime::new(app);
    event_loop
        .run_app(&mut rt)
        .map_err(|e| format!("winit run error: {e}"))
}
