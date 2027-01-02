use crate::layout::{Breakpoint, Rect};
use crate::theme::{Color, Theme, ThemePreset};
use crate::widgets::Ui;

#[cfg(target_os = "windows")]
#[path = "app_win32.rs"]
mod imp;

#[cfg(target_os = "linux")]
#[path = "app_linux.rs"]
mod imp;

/// Modifier flags reported with keyboard events.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyMods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// Thread-safe event-loop waker allowing background threads (RPC, timers, IO)
/// to trigger an immediate UI redraw with 0% idle CPU polling.
#[derive(Clone)]
pub struct Waker {
    inner: imp::PlatformWaker,
}

impl Waker {
    pub(crate) fn new(inner: imp::PlatformWaker) -> Self {
        Self { inner }
    }

    /// Wakes the UI event loop from any thread to paint a fresh frame.
    pub fn wake(&self) {
        self.inner.wake();
    }
}

/// Live per-frame metadata passed to every `KuroApp::render` call.
#[derive(Debug, Clone, Copy)]
pub struct FrameInfo {
    pub viewport: Rect,
    pub dpi: f32,
    pub scale: f32,
    pub dt: f32,
    pub breakpoint: Breakpoint,
    pub os_dark: bool,
    pub os_accent: Option<Color>,
    pub is_maximized: bool,
    pub is_focused: bool,
}

/// Implement this trait to build a high-FPS native adaptive desktop app on `kuro-ui`.
pub trait KuroApp: 'static {
    fn title(&self) -> &str;
    fn window_class(&self) -> &str {
        "KuroUiFluentWindowClass"
    }
    fn initial_size(&self) -> (u32, u32) {
        (1140, 700)
    }
    fn start_hidden(&self) -> bool {
        false
    }
    /// Optional periodic UI refresh timer (ms) while window is visible (e.g. live telemetry).
    fn poll_interval_ms(&self) -> Option<u32> {
        None
    }
    fn theme_preset(&self) -> ThemePreset {
        ThemePreset::Win10FluentDark
    }
    fn custom_theme(&self) -> Option<Theme> {
        None
    }
    fn on_waker(&mut self, _waker: Waker) {}
    fn on_init(&mut self, _hwnd: isize) {}
    /// Return `false` to cancel destruction (e.g., hide to system tray instead).
    fn on_close_request(&mut self, _hwnd: isize) -> bool {
        true
    }
    fn on_destroy(&mut self) {}
    /// Optional escape hatch for custom Win32 messages (tray, hotkeys, power/session, singleton IPC).
    fn on_native_msg(
        &mut self,
        _hwnd: isize,
        _msg: u32,
        _wparam: usize,
        _lparam: isize,
    ) -> Option<isize> {
        None
    }
    fn on_key_event(&mut self, vk: u32, mods: KeyMods) {
        self.on_key_down(vk, mods.ctrl);
    }
    fn on_key_down(&mut self, _vk: u32, _ctrl: bool) {}
    fn on_char(&mut self, _ch: char) {}
    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo);
}

/// Runs a `KuroApp` natively on Linux (Wayland/X11) or Windows (Direct2D/DirectWrite).
pub fn run(app: impl KuroApp) -> Result<(), String> {
    imp::run(app)
}
