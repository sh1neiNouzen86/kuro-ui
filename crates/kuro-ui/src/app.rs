use crate::canvas::Canvas;
use crate::layout::{Breakpoint, Rect};
use crate::theme::{detect_os_accent_color, detect_os_dark_mode, BackdropEffect, Color, Theme, ThemePreset};
use crate::widgets::{InputState, Ui, WindowCommand};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::time::Instant;
use windows::core::{w, PCSTR, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetDC, GetDeviceCaps, InvalidateRect, ReleaseDC, ScreenToClient,
    LOGPIXELSY, PAINTSTRUCT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, GetWindowRect, IsWindowVisible, IsZoomed, KillTimer, LoadCursorW,
    PostMessageW, PostQuitMessage, RegisterClassExW, SetProcessDPIAware, SetTimer, SetWindowPos,
    ShowWindow, TranslateMessage, CS_DBLCLKS, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, HTBOTTOM,
    HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCAPTION, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT,
    HTTOPRIGHT, IDC_ARROW, MSG, NCCALCSIZE_PARAMS, SM_CXFRAME, SM_CXPADDEDBORDER, SWP_FRAMECHANGED,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
    WM_ACTIVATE, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_ENTERSIZEMOVE, WM_ERASEBKGND,
    WM_EXITSIZEMOVE, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCCALCSIZE, WM_NCHITTEST, WM_PAINT, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER, WNDCLASSEXW,
    WS_OVERLAPPEDWINDOW,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const TIMER_ANIM_ID: usize = 1;
const TIMER_POLL_ID: usize = 2;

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
    fn on_init(&mut self, _hwnd: isize) {}
    /// Return `false` to cancel destruction (e.g., hide to system tray instead).
    fn on_close_request(&mut self, _hwnd: isize) -> bool {
        true
    }
    fn on_destroy(&mut self, _hwnd: isize) {}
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
    fn on_key_down(&mut self, _vk: u32, _ctrl: bool) {}
    fn on_char(&mut self, _ch: char) {}
    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DwmBackdropState {
    dark: bool,
    backdrop: BackdropEffect,
    in_size_move: bool,
}

struct Runtime {
    app: Box<dyn KuroApp>,
    canvas: Canvas,
    dpi: f32,
    input: InputState,
    active_slider_id: Option<u64>,
    anims: HashMap<u64, f32>,
    last_frame: Instant,
    timer_running: bool,
    high_res_timer: bool,
    tracking_mouse_leave: bool,
    is_focused: bool,
    in_size_move: bool,
    os_dark: bool,
    os_accent: Option<Color>,
    last_backdrop: Option<DwmBackdropState>,
    titlebar_height: f32,
    titlebar_interactive_rects: Vec<Rect>,
}

thread_local! {
    static RT: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_high_res_timer(enable: bool) {
    unsafe {
        let Ok(winmm) = LoadLibraryW(w!("winmm.dll")) else {
            return;
        };
        let sym = if enable {
            PCSTR(b"timeBeginPeriod\0".as_ptr())
        } else {
            PCSTR(b"timeEndPeriod\0".as_ptr())
        };
        if let Some(proc) = GetProcAddress(winmm, sym) {
            type TimerFn = unsafe extern "system" fn(u32) -> u32;
            let f: TimerFn = std::mem::transmute(proc);
            let _ = f(1);
        }
    }
}

fn init_dpi() -> f32 {
    unsafe {
        if let Ok(hmod) = LoadLibraryW(w!("user32.dll")) {
            if let Some(proc) =
                GetProcAddress(hmod, PCSTR(b"SetProcessDpiAwarenessContext\0".as_ptr()))
            {
                type FnType = unsafe extern "system" fn(isize) -> i32;
                let f: FnType = std::mem::transmute(proc);
                let _ = f(-4);
            } else {
                let _ = SetProcessDPIAware();
            }
        } else {
            let _ = SetProcessDPIAware();
        }
        let hdc = GetDC(HWND::default());
        let dpi = if hdc.is_invalid() {
            96
        } else {
            GetDeviceCaps(hdc, LOGPIXELSY)
        };
        if !hdc.is_invalid() {
            ReleaseDC(HWND::default(), hdc);
        }
        (dpi as f32).max(96.0)
    }
}

#[repr(C)]
struct Margins {
    cx_left: i32,
    cx_right: i32,
    cy_top: i32,
    cy_bottom: i32,
}

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

/// Applies Win10 DWM Acrylic with the official Win10 drag/resize optimization:
/// while `in_size_move` is true, drops `ACCENT_ENABLE_ACRYLICBLURBEHIND` (4) to
/// `ACCENT_ENABLE_BLURBEHIND` (3) so dragging/resizing stays 120fps silky smooth,
/// then immediately restores Acrylic on `WM_EXITSIZEMOVE`.
fn apply_dwm_backdrop(hwnd: HWND, theme: &Theme, in_size_move: bool) {
    unsafe {
        if let Ok(dwm) = LoadLibraryW(w!("dwmapi.dll")) {
            if let Some(proc) = GetProcAddress(dwm, PCSTR(b"DwmSetWindowAttribute\0".as_ptr())) {
                type DwmAttrFn = unsafe extern "system" fn(HWND, u32, *const c_void, u32) -> i32;
                let f: DwmAttrFn = std::mem::transmute(proc);
                let val: i32 = if theme.is_dark { 1 } else { 0 };
                let _ = f(hwnd, 20, &val as *const i32 as *const c_void, 4);
                let _ = f(hwnd, 19, &val as *const i32 as *const c_void, 4);
            }
            if let Some(proc) =
                GetProcAddress(dwm, PCSTR(b"DwmExtendFrameIntoClientArea\0".as_ptr()))
            {
                type DwmExtendFn = unsafe extern "system" fn(HWND, *const Margins) -> i32;
                let f: DwmExtendFn = std::mem::transmute(proc);
                let margins = if theme.effects.backdrop == BackdropEffect::Acrylic {
                    Margins {
                        cx_left: -1,
                        cx_right: -1,
                        cy_top: -1,
                        cy_bottom: -1,
                    }
                } else {
                    Margins {
                        cx_left: 0,
                        cx_right: 0,
                        cy_top: 1,
                        cy_bottom: 0,
                    }
                };
                let _ = f(hwnd, &margins);
            }
        }

        if let Ok(user32) = LoadLibraryW(w!("user32.dll")) {
            if let Some(proc) =
                GetProcAddress(user32, PCSTR(b"SetWindowCompositionAttribute\0".as_ptr()))
            {
                type SetWcaFn =
                    unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> i32;
                let set_wca: SetWcaFn = std::mem::transmute(proc);

                let mut policy = if theme.effects.backdrop == BackdropEffect::Acrylic {
                    if in_size_move {
                        // Fast DWM blur during interactive drag/resize (eliminates Win10 Acrylic drag lag!)
                        AccentPolicy {
                            accent_state: 3, // ACCENT_ENABLE_BLURBEHIND
                            accent_flags: 0,
                            gradient_color: 0,
                            animation_id: 0,
                        }
                    } else {
                        let tint = theme
                            .colors
                            .bg_sidebar
                            .with_alpha(1.0 / 255.0)
                            .to_abgr_u32();
                        AccentPolicy {
                            accent_state: 4, // ACCENT_ENABLE_ACRYLICBLURBEHIND
                            accent_flags: 2,
                            gradient_color: tint,
                            animation_id: 0,
                        }
                    }
                } else {
                    AccentPolicy {
                        accent_state: 0, // ACCENT_DISABLED
                        accent_flags: 0,
                        gradient_color: 0,
                        animation_id: 0,
                    }
                };
                let mut data = WindowCompositionAttribData {
                    attrib: 19,
                    pv_data: &mut policy as *mut AccentPolicy as *mut c_void,
                    cb_data: std::mem::size_of::<AccentPolicy>(),
                };
                let _ = set_wca(hwnd, &mut data);
            }
        }
    }
}

fn render_frame(hwnd: HWND, rt: &mut Runtime) {
    let mut rc = RECT::default();
    let is_maximized = unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
        IsZoomed(hwnd).as_bool()
    };
    let px_w = (rc.right - rc.left).max(1) as u32;
    let px_h = (rc.bottom - rc.top).max(1) as u32;
    if rt.canvas.ensure_target(hwnd, px_w, px_h).is_err() {
        return;
    }

    let now = Instant::now();
    let dt = (now - rt.last_frame).as_secs_f32().clamp(0.001, 0.05);
    rt.last_frame = now;

    let scale = rt.dpi / 96.0;
    let dip_w = px_w as f32 / scale;
    let dip_h = px_h as f32 / scale;

    let theme = rt
        .app
        .custom_theme()
        .unwrap_or_else(|| Theme::resolve(rt.app.theme_preset()));

    let desired_backdrop = DwmBackdropState {
        dark: theme.is_dark,
        backdrop: theme.effects.backdrop,
        in_size_move: rt.in_size_move,
    };
    if rt.last_backdrop != Some(desired_backdrop) {
        apply_dwm_backdrop(hwnd, &theme, rt.in_size_move);
        rt.last_backdrop = Some(desired_backdrop);
    }

    rt.titlebar_height = theme.layout.titlebar_height;
    rt.titlebar_interactive_rects.clear();

    let info = FrameInfo {
        viewport: Rect::new(0.0, 0.0, dip_w, dip_h),
        dpi: rt.dpi,
        scale,
        dt,
        breakpoint: Breakpoint::from_width(dip_w),
        os_dark: rt.os_dark,
        os_accent: rt.os_accent,
        is_maximized,
        is_focused: rt.is_focused,
    };

    let clear_color = if theme.effects.backdrop == BackdropEffect::Acrylic {
        Color::rgba(0, 0, 0, 0)
    } else {
        theme.colors.bg_canvas
    };

    let mut needs_anim_frame = false;
    let mut window_cmd = WindowCommand::None;

    rt.canvas.begin_draw(clear_color);
    {
        let mut ui = Ui {
            canvas: &rt.canvas,
            theme,
            input: rt.input,
            dt,
            active_slider_id: &mut rt.active_slider_id,
            anims: &mut rt.anims,
            needs_anim_frame: &mut needs_anim_frame,
            titlebar_interactive: &mut rt.titlebar_interactive_rects,
            window_cmd: &mut window_cmd,
        };
        rt.app.render(&mut ui, &info);
    }
    rt.canvas.end_draw();

    rt.input.mouse_just_pressed = false;
    rt.input.mouse_just_released = false;
    rt.input.wheel_delta = 0.0;

    // On-demand 120Hz (8ms) high-resolution animation timer; automatically stops at 0% idle CPU.
    unsafe {
        if needs_anim_frame && !rt.timer_running {
            if !rt.high_res_timer {
                set_high_res_timer(true);
                rt.high_res_timer = true;
            }
            let _ = SetTimer(hwnd, TIMER_ANIM_ID, 8, None);
            rt.timer_running = true;
        } else if !needs_anim_frame && rt.timer_running {
            let _ = KillTimer(hwnd, TIMER_ANIM_ID);
            rt.timer_running = false;
            if rt.high_res_timer {
                set_high_res_timer(false);
                rt.high_res_timer = false;
            }
        }
    }

    unsafe {
        match window_cmd {
            WindowCommand::None => {}
            WindowCommand::Minimize => {
                let _ = ShowWindow(hwnd, SW_MINIMIZE);
            }
            WindowCommand::ToggleMaximize => {
                if IsZoomed(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                } else {
                    let _ = ShowWindow(hwnd, SW_MAXIMIZE);
                }
            }
            WindowCommand::Close => {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

unsafe fn handle_nchittest(hwnd: HWND, lparam: LPARAM) -> LRESULT {
    let sx = (lparam.0 & 0xFFFF) as i16 as i32;
    let sy = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
    let mut pt = POINT { x: sx, y: sy };
    let mut win_rc = RECT::default();
    let _ = GetWindowRect(hwnd, &mut win_rc);

    let maximized = IsZoomed(hwnd).as_bool();
    if !maximized {
        let border = 6;
        let left = sx < win_rc.left + border;
        let right = sx >= win_rc.right - border;
        let top = sy < win_rc.top + border;
        let bottom = sy >= win_rc.bottom - border;
        if top && left {
            return LRESULT(HTTOPLEFT as isize);
        }
        if top && right {
            return LRESULT(HTTOPRIGHT as isize);
        }
        if bottom && left {
            return LRESULT(HTBOTTOMLEFT as isize);
        }
        if bottom && right {
            return LRESULT(HTBOTTOMRIGHT as isize);
        }
        if top {
            return LRESULT(HTTOP as isize);
        }
        if bottom {
            return LRESULT(HTBOTTOM as isize);
        }
        if left {
            return LRESULT(HTLEFT as isize);
        }
        if right {
            return LRESULT(HTRIGHT as isize);
        }
    }

    let _ = ScreenToClient(hwnd, &mut pt);
    let mut is_caption = false;
    RT.with(|cell| {
        if let Ok(b) = cell.try_borrow() {
            if let Some(rt) = b.as_ref() {
                let scale = rt.dpi / 96.0;
                let dx = pt.x as f32 / scale;
                let dy = pt.y as f32 / scale;
                if dy >= 0.0 && dy < rt.titlebar_height {
                    let over_interactive = rt
                        .titlebar_interactive_rects
                        .iter()
                        .any(|r| r.contains(dx, dy));
                    if !over_interactive {
                        is_caption = true;
                    }
                }
            }
        }
    });

    if is_caption {
        LRESULT(HTCAPTION as isize)
    } else {
        LRESULT(HTCLIENT as isize)
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // Allow app-level native message interception (tray, global hotkeys, power/session, singleton IPC)
    let custom_res = RT.with(|cell| {
        if let Ok(mut b) = cell.try_borrow_mut() {
            if let Some(rt) = b.as_mut() {
                return rt.app.on_native_msg(hwnd.0 as isize, msg, wparam.0, lparam.0);
            }
        }
        None
    });
    if let Some(r) = custom_res {
        let _ = InvalidateRect(hwnd, None, false);
        return LRESULT(r);
    }

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_NCCALCSIZE => {
            if wparam.0 != 0 {
                if IsZoomed(hwnd).as_bool() {
                    let params = &mut *(lparam.0 as *mut NCCALCSIZE_PARAMS);
                    let pad = GetSystemMetrics(SM_CXFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER);
                    params.rgrc[0].left += pad;
                    params.rgrc[0].top += pad;
                    params.rgrc[0].right -= pad;
                    params.rgrc[0].bottom -= pad;
                }
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_NCHITTEST => handle_nchittest(hwnd, lparam),
        WM_ENTERSIZEMOVE => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.in_size_move = true;
                        let theme = rt
                            .app
                            .custom_theme()
                            .unwrap_or_else(|| Theme::resolve(rt.app.theme_preset()));
                        apply_dwm_backdrop(hwnd, &theme, true);
                        rt.last_backdrop = Some(DwmBackdropState {
                            dark: theme.is_dark,
                            backdrop: theme.effects.backdrop,
                            in_size_move: true,
                        });
                    }
                }
            });
            LRESULT(0)
        }
        WM_EXITSIZEMOVE => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.in_size_move = false;
                        rt.last_backdrop = None;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            let active = (wparam.0 & 0xFFFF) != 0;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.is_focused = active;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_SIZE => {
            let w = (lparam.0 & 0xFFFF) as u32;
            let h = ((lparam.0 >> 16) & 0xFFFF) as u32;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.canvas.resize(w, h);
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as f32;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.dpi = new_dpi.max(96.0);
                        rt.canvas.set_dpi(rt.dpi);
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.os_dark = detect_os_dark_mode();
                        rt.os_accent = detect_os_accent_color();
                        rt.last_backdrop = None;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let px = (lparam.0 & 0xFFFF) as i16 as f32;
            let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut need_track = false;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        let scale = rt.dpi / 96.0;
                        rt.input.mouse_x = px / scale;
                        rt.input.mouse_y = py / scale;
                        rt.input.mouse_inside = true;
                        if !rt.tracking_mouse_leave {
                            rt.tracking_mouse_leave = true;
                            need_track = true;
                        }
                    }
                }
            });
            if need_track {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.tracking_mouse_leave = false;
                        rt.input.mouse_inside = false;
                        rt.input.mouse_x = -9999.0;
                        rt.input.mouse_y = -9999.0;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.input.mouse_down = true;
                        rt.input.mouse_just_pressed = true;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.input.mouse_down = false;
                        rt.input.mouse_just_released = true;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.input.wheel_delta += delta;
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = (wparam.0 & 0xFFFF) as u32;
            let ctrl = (GetKeyState(0x11) as u16 & 0x8000) != 0;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        rt.app.on_key_down(vk, ctrl);
                    }
                }
            });
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam.0 as u32) {
                RT.with(|cell| {
                    if let Ok(mut b) = cell.try_borrow_mut() {
                        if let Some(rt) = b.as_mut() {
                            rt.app.on_char(ch);
                        }
                    }
                });
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_ANIM_ID {
                let _ = InvalidateRect(hwnd, None, false);
            } else if wparam.0 == TIMER_POLL_ID && IsWindowVisible(hwnd).as_bool() {
                let _ = InvalidateRect(hwnd, None, false);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let allow_close = RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        return rt.app.on_close_request(hwnd.0 as isize);
                    }
                }
                true
            });
            if allow_close {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut ps);
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        render_frame(hwnd, rt);
                    }
                }
            });
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY => {
            let _ = KillTimer(hwnd, TIMER_ANIM_ID);
            let _ = KillTimer(hwnd, TIMER_POLL_ID);
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(mut rt) = b.take() {
                        if rt.high_res_timer {
                            set_high_res_timer(false);
                        }
                        rt.app.on_destroy(hwnd.0 as isize);
                    }
                }
            });
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Runs a `KuroApp` natively on Windows 7, 10, or 11 with Direct2D/DirectWrite + Win10 Acrylic.
pub fn run(app: impl KuroApp) -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let dpi = init_dpi();
    let canvas = Canvas::new(dpi)?;
    let (init_w, init_h) = app.initial_size();
    let start_hidden = app.start_hidden();
    let poll_ms = app.poll_interval_ms();
    let title_w = wide(app.title());
    let cls_w = wide(app.window_class());

    let rt = Runtime {
        app: Box::new(app),
        canvas,
        dpi,
        input: InputState::default(),
        active_slider_id: None,
        anims: HashMap::new(),
        last_frame: Instant::now(),
        timer_running: false,
        high_res_timer: false,
        tracking_mouse_leave: false,
        is_focused: !start_hidden,
        in_size_move: false,
        os_dark: detect_os_dark_mode(),
        os_accent: detect_os_accent_color(),
        last_backdrop: None,
        titlebar_height: 32.0,
        titlebar_interactive_rects: Vec::with_capacity(16),
    };
    RT.with(|cell| *cell.borrow_mut() = Some(rt));

    unsafe {
        let hinst = GetModuleHandleW(None)?;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: PCWSTR(cls_w.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let scale = dpi / 96.0;
        let hwnd = CreateWindowExW(
            Default::default(),
            PCWSTR(cls_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            (init_w as f32 * scale) as i32,
            (init_h as f32 * scale) as i32,
            None,
            None,
            hinst,
            None,
        )?;

        RT.with(|cell| {
            if let Ok(mut b) = cell.try_borrow_mut() {
                if let Some(rt) = b.as_mut() {
                    rt.app.on_init(hwnd.0 as isize);
                }
            }
        });

        if let Some(ms) = poll_ms {
            let _ = SetTimer(hwnd, TIMER_POLL_ID, ms.max(50), None);
        }

        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
        let _ = ShowWindow(hwnd, if start_hidden { SW_HIDE } else { SW_SHOW });
        if !start_hidden {
            let _ = InvalidateRect(hwnd, None, false);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
    Ok(())
}
