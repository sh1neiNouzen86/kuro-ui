pub mod app;
pub mod canvas;
pub mod clipboard;
pub mod layout;
pub mod theme;
pub mod widgets;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use app::{run, FrameInfo, KeyMods, KuroApp, Waker};
pub use canvas::{Canvas, IconKind, RgbaImage, TextAlign, TextStyle};
pub use layout::{Breakpoint, Rect};
pub use theme::{
    detect_os_accent_color, detect_os_dark_mode, BackdropEffect, ChromeStyle, Color, ColorTokens,
    EffectTokens, LayoutTokens, RadiusTokens, SpacingTokens, Theme, ThemeFile, ThemePreset,
};
pub use widgets::{
    anim_id, ButtonVariant, InputState, NavItem, ShellLayout, TextAreaAction, TextAreaState, Tone,
    Ui, WindowCommand,
};

#[cfg(test)]
mod tests {
    use super::{Canvas, KeyMods, TextAreaAction, TextAreaState, TextStyle, VERSION};

    #[test]
    fn exports_crate_version() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
        assert!(!VERSION.is_empty());
    }

    #[test]
    fn text_area_cursor_and_multiline_editing() {
        let mut st = TextAreaState::new();
        st.insert_str("hello world");
        assert_eq!(st.cursor, 11);
        st.handle_key(0x24, KeyMods::default()); // Home
        assert_eq!(st.cursor, 0);
        st.handle_key(0x27, KeyMods::default()); // Right
        assert_eq!(st.cursor, 1);
        st.insert_char('!');
        assert_eq!(st.text, "h!ello world");
        let act = st.handle_key(
            0x0D,
            KeyMods {
                shift: true,
                ..Default::default()
            },
        );
        assert_eq!(act, TextAreaAction::Changed);
        assert!(st.text.contains('\n'));
        let act = st.handle_key(0x0D, KeyMods::default());
        assert_eq!(act, TextAreaAction::Submit);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn canvas_measure_and_wrap() {
        let c = Canvas::new(1.0);
        let (w, h) = c.measure_text("hello world", TextStyle::BodySingleLine);
        assert!(w > 10.0);
        assert!(h >= 15.0);
        let lines = c.layout_wrapped_lines(
            "the quick brown fox jumps over the lazy dog\n\nsecond para",
            TextStyle::Body,
            90.0,
        );
        assert!(lines.len() >= 4, "expected wrapped lines, got: {lines:?}");
        assert!(lines.iter().any(|l| l.is_empty()), "expected preserved blank line");
    }
}
