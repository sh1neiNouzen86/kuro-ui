pub mod app;
pub mod canvas;
pub mod layout;
pub mod theme;
pub mod widgets;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use app::{run, FrameInfo, KuroApp};
pub use canvas::{Canvas, IconKind, RgbaImage, TextAlign, TextStyle};
pub use layout::{Breakpoint, Rect};
pub use theme::{
    detect_os_accent_color, detect_os_dark_mode, BackdropEffect, ChromeStyle, Color, ColorTokens,
    EffectTokens, LayoutTokens, RadiusTokens, SpacingTokens, Theme, ThemeFile, ThemePreset,
};
pub use widgets::{anim_id, ButtonVariant, InputState, NavItem, ShellLayout, Tone, Ui, WindowCommand};

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn exports_crate_version() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert!(!VERSION.is_empty());
    }
}
