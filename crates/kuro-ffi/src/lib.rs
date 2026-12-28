use kuro_ui::{
    detect_os_dark_mode, Breakpoint, ColorTokens, EffectTokens, LayoutTokens, Theme, ThemePreset,
};
use std::ffi::{c_char, CString};
use std::ptr;

static VERSION_CSTR: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

fn preset_from_u32(v: u32) -> Option<ThemePreset> {
    match v {
        0 => Some(ThemePreset::Win10FluentDark),
        1 => Some(ThemePreset::Win10FluentLight),
        2 => Some(ThemePreset::OmatsuriSumi),
        3 => Some(ThemePreset::OmatsuriWashi),
        4 => Some(ThemePreset::ZedDark),
        5 => Some(ThemePreset::System),
        _ => None,
    }
}

fn bp_from_u32(v: u32) -> Breakpoint {
    match v {
        0 => Breakpoint::Compact,
        1 => Breakpoint::Medium,
        _ => Breakpoint::Expanded,
    }
}

#[no_mangle]
pub extern "C" fn kuro_abi_version() -> u32 {
    2
}

#[no_mangle]
pub extern "C" fn kuro_version() -> *const c_char {
    VERSION_CSTR.as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn kuro_detect_os_dark_mode() -> bool {
    detect_os_dark_mode()
}

#[no_mangle]
pub extern "C" fn kuro_breakpoint_for_width(width_dip: f32) -> u32 {
    Breakpoint::from_width(width_dip) as u32
}

#[no_mangle]
pub extern "C" fn kuro_sidebar_width_for_breakpoint(bp: u32) -> f32 {
    bp_from_u32(bp).sidebar_width()
}

#[no_mangle]
pub extern "C" fn kuro_grid_columns_for_breakpoint(bp: u32, max_cols: u32) -> u32 {
    bp_from_u32(bp).grid_columns(max_cols as usize) as u32
}

#[no_mangle]
pub unsafe extern "C" fn kuro_resolve_theme_colors(
    preset: u32,
    out_colors: *mut ColorTokens,
    out_is_dark: *mut bool,
) -> bool {
    if out_colors.is_null() {
        return false;
    }
    let Some(p) = preset_from_u32(preset) else {
        return false;
    };
    let theme = Theme::resolve(p);
    *out_colors = theme.colors;
    if !out_is_dark.is_null() {
        *out_is_dark = theme.is_dark;
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn kuro_resolve_theme_layout_effects(
    preset: u32,
    out_layout: *mut LayoutTokens,
    out_effects: *mut EffectTokens,
) -> bool {
    let Some(p) = preset_from_u32(preset) else {
        return false;
    };
    let theme = Theme::resolve(p);
    if !out_layout.is_null() {
        *out_layout = theme.layout;
    }
    if !out_effects.is_null() {
        *out_effects = theme.effects;
    }
    true
}

#[no_mangle]
pub extern "C" fn kuro_export_theme_toml(preset: u32) -> *mut c_char {
    let Some(p) = preset_from_u32(preset) else {
        return ptr::null_mut();
    };
    let theme = Theme::resolve(p);
    match theme.to_toml_string(p.label()) {
        Ok(s) => CString::new(s).map(CString::into_raw).unwrap_or(ptr::null_mut()),
        Err(_) => ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn kuro_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}
