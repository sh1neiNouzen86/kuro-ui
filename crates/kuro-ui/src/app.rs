use crate::canvas::Canvas;
use crate::layout::{Breakpoint, Rect};
use crate::theme::{Theme, ThemePreset};
use crate::widgets::{InputState, Ui};
use std::cell::RefCell;
use std::ffi::c_void;
use windows::core::{w, PCSTR, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, EndPaint, GetDC, GetDeviceCaps, InvalidateRect, ReleaseDC, LOGPIXELSY, PAINTSTRUCT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, LoadCursorW,
    PostQuitMessage, RegisterClassExW, SetProcessDPIAware, ShowWindow, TranslateMessage,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, IDC_ARROW, MSG, SW_SHOW, WM_DESTROY, WM_DPICHANGED,
    WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_PAINT, WM_SETTINGCHANGE, WM_SIZE, WNDCLASSEXW, WS_OVERLAPPEDWINDOW,
};

/// Live per-frame metadata passed to every `KuroApp::render` call.
#[derive(Debug, Clone, Copy)]
pub struct FrameInfo {
    pub viewport: Rect,
    pub dpi: f32,
    pub scale: f32,
    pub breakpoint: Breakpoint,
    pub os_dark: bool,
}

/// Implement this trait to build a native adaptive desktop app on the `kuro-ui` backbone.
pub trait KuroApp: 'static {
    fn title(&self) -> &str;
    fn initial_size(&self) -> (u32, u32) {
        (1080, 720)
    }
    fn theme_preset(&self) -> ThemePreset {
        ThemePreset::OmatsuriNight
    }
    fn custom_theme(&self) -> Option<Theme> {
        None
    }
    fn on_key_down(&mut self, _vk: u32, _ctrl: bool) {}
    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo);
}

struct Runtime {
    app: Box<dyn KuroApp>,
    canvas: Canvas,
    dpi: f32,
    input: InputState,
    active_slider_id: Option<u64>,
    last_dark_titlebar: Option<bool>,
}

thread_local! {
    static RT: RefCell<Option<Runtime>> = const { RefCell::new(None) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Win7-safe dynamic Per-Monitor V2 DPI setup.
fn init_dpi() -> f32 {
    unsafe {
        if let Ok(hmod) = LoadLibraryW(w!("user32.dll")) {
            if let Some(proc) = GetProcAddress(hmod, PCSTR(b"SetProcessDpiAwarenessContext\0".as_ptr())) {
                type FnType = unsafe extern "system" fn(isize) -> i32;
                let f: FnType = std::mem::transmute(proc);
                let _ = f(-4); // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
            } else {
                let _ = SetProcessDPIAware();
            }
        } else {
            let _ = SetProcessDPIAware();
        }
        let hdc = GetDC(HWND::default());
        let dpi = if hdc.is_invalid() { 96 } else { GetDeviceCaps(hdc, LOGPIXELSY) };
        if !hdc.is_invalid() {
            ReleaseDC(HWND::default(), hdc);
        }
        (dpi as f32).max(96.0)
    }
}

/// Dynamically applies Win10/11 dark titlebar & Win11 rounded corners via dwmapi.dll (safe no-op on Win7).
fn apply_dwm_chrome(hwnd: HWND, dark: bool) {
    unsafe {
        let Ok(hmod) = LoadLibraryW(w!("dwmapi.dll")) else { return };
        let Some(proc) = GetProcAddress(hmod, PCSTR(b"DwmSetWindowAttribute\0".as_ptr())) else { return };
        type DwmFn = unsafe extern "system" fn(HWND, u32, *const c_void, u32) -> i32;
        let f: DwmFn = std::mem::transmute(proc);

        let val: i32 = if dark { 1 } else { 0 };
        // DWMWA_USE_IMMERSIVE_DARK_MODE (20 on Win10 2004+/Win11, 19 on Win10 1903)
        let _ = f(hwnd, 20, &val as *const i32 as *const c_void, 4);
        let _ = f(hwnd, 19, &val as *const i32 as *const c_void, 4);
    }
}

fn render_frame(hwnd: HWND, rt: &mut Runtime) {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    let px_w = (rc.right - rc.left).max(1) as u32;
    let px_h = (rc.bottom - rc.top).max(1) as u32;
    if rt.canvas.ensure_target(hwnd, px_w, px_h).is_err() {
        return;
    }

    let scale = rt.dpi / 96.0;
    let dip_w = px_w as f32 / scale;
    let dip_h = px_h as f32 / scale;

    let theme = rt
        .app
        .custom_theme()
        .unwrap_or_else(|| Theme::resolve(rt.app.theme_preset()));

    if rt.last_dark_titlebar != Some(theme.is_dark) {
        apply_dwm_chrome(hwnd, theme.is_dark);
        rt.last_dark_titlebar = Some(theme.is_dark);
    }

    let info = FrameInfo {
        viewport: Rect::new(0.0, 0.0, dip_w, dip_h),
        dpi: rt.dpi,
        scale,
        breakpoint: Breakpoint::from_width(dip_w),
        os_dark: crate::theme::detect_os_dark_mode(),
    };

    rt.canvas.begin_draw(theme.colors.bg_canvas);
    {
        let mut ui = Ui {
            canvas: &rt.canvas,
            theme,
            input: rt.input,
            active_slider_id: &mut rt.active_slider_id,
        };
        rt.app.render(&mut ui, &info);
    }
    rt.canvas.end_draw();

    // Clear per-frame edge-triggered input flags
    rt.input.mouse_just_pressed = false;
    rt.input.mouse_just_released = false;
    rt.input.wheel_delta = 0.0;
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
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
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let px = (lparam.0 & 0xFFFF) as i16 as f32;
            let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            RT.with(|cell| {
                if let Ok(mut b) = cell.try_borrow_mut() {
                    if let Some(rt) = b.as_mut() {
                        let scale = rt.dpi / 96.0;
                        rt.input.mouse_x = px / scale;
                        rt.input.mouse_y = py / scale;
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
            let ctrl = (windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x11) as u16 & 0x8000) != 0;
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
            RT.with(|cell| {
                let _ = cell.try_borrow_mut().map(|mut b| b.take());
            });
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Runs a `KuroApp` natively on Windows 7, 10, or 11 with hardware-accelerated Direct2D/DirectWrite.
pub fn run(app: impl KuroApp) -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let dpi = init_dpi();
    let canvas = Canvas::new(dpi)?;
    let (init_w, init_h) = app.initial_size();
    let title_w = wide(app.title());
    let cls_w = wide("KuroUiWindowClass");

    let rt = Runtime {
        app: Box::new(app),
        canvas,
        dpi,
        input: InputState::default(),
        active_slider_id: None,
        last_dark_titlebar: None,
    };
    RT.with(|cell| *cell.borrow_mut() = Some(rt));

    unsafe {
        let hinst = GetModuleHandleW(None)?;
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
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

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = InvalidateRect(hwnd, None, false);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CoUninitialize();
    }
    Ok(())
}
