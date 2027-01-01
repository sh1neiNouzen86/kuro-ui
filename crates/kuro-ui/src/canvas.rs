use crate::layout::Rect;
use crate::theme::Color;

#[cfg(target_os = "windows")]
#[path = "canvas_win32.rs"]
mod imp;

#[cfg(target_os = "linux")]
#[path = "canvas_linux.rs"]
mod imp;

pub use imp::Canvas;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    Hero,
    Display,
    Title,
    Heading,
    Body,
    BodySingleLine,
    BodyStrong,
    Caption,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Hamburger,
    Keymaps,
    Deck,
    Themes,
    Settings,
    Minimize,
    Maximize,
    Restore,
    Close,
    ChevronRight,
    Sparkle,
    Shield,
    Search,
    Usb,
    Lightbulb,
    Bell,
    Refresh,
    Sliders,
    Cloud,
    Folder,
    Pen,
    Layers,
    HardDrive,
    ArrowRight,
    Plus,
    Check,
}

/// Owned RGBA8 bitmap for rendering thumbnails (Concepts, Sketch, Notes, Freeform previews).
#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    /// Straight RGBA8 bytes (`width * height * 4`).
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
        if pixels.len() != expected {
            return None;
        }
        Some(Self {
            width,
            height,
            pixels,
        })
    }
}

/// Shared crisp vector icon painter built directly on `Canvas` primitives.
pub(crate) fn paint_vector_icon(canvas: &Canvas, kind: IconKind, r: Rect, color: Color) {
    let cx = (r.x + r.w * 0.5).floor() + 0.5;
    let cy = (r.y + r.h * 0.5).floor() + 0.5;
    match kind {
        IconKind::Hamburger => {
            for dy in [-4.0, 0.0, 4.0] {
                canvas.draw_line(cx - 7.0, cy + dy, cx + 7.0, cy + dy, 1.0, color);
            }
        }
        IconKind::Keymaps => {
            let kr = Rect::new(cx - 7.5, cy - 5.0, 15.0, 10.0);
            canvas.stroke_rounded_rect(kr, 1.5, 1.0, color);
            for dx in [-4.0, 0.0, 4.0] {
                canvas.draw_line(cx + dx - 1.0, cy - 2.0, cx + dx + 1.0, cy - 2.0, 1.2, color);
            }
            canvas.draw_line(cx - 4.0, cy + 2.0, cx + 4.0, cy + 2.0, 1.2, color);
        }
        IconKind::Deck => {
            let s = 5.5;
            let g = 2.5;
            for row in 0..2 {
                for col in 0..2 {
                    let rx = cx - s - g * 0.5 + col as f32 * (s + g);
                    let ry = cy - s - g * 0.5 + row as f32 * (s + g);
                    canvas.stroke_rounded_rect(Rect::new(rx, ry, s, s), 1.0, 1.0, color);
                }
            }
        }
        IconKind::Themes => {
            canvas.stroke_circle(cx, cy, 6.5, 1.1, color);
            canvas.fill_circle(cx - 2.5, cy - 2.0, 1.1, color);
            canvas.fill_circle(cx + 2.5, cy - 2.0, 1.1, color);
            canvas.fill_circle(cx - 2.0, cy + 2.5, 1.1, color);
            canvas.fill_circle(cx + 2.5, cy + 2.0, 1.5, color);
        }
        IconKind::Settings => {
            canvas.stroke_circle(cx, cy, 3.0, 1.1, color);
            canvas.stroke_circle(cx, cy, 6.2, 1.0, color.with_alpha(color.a * 0.85));
            for (dx, dy) in [(0.0, -7.5), (0.0, 7.5), (-7.5, 0.0), (7.5, 0.0)] {
                canvas.draw_line(cx + dx * 0.72, cy + dy * 0.72, cx + dx, cy + dy, 1.3, color);
            }
        }
        IconKind::Minimize => {
            canvas.draw_line(cx - 5.0, cy + 0.5, cx + 5.0, cy + 0.5, 1.0, color);
        }
        IconKind::Maximize => {
            canvas.stroke_rounded_rect(Rect::new(cx - 5.0, cy - 5.0, 10.0, 10.0), 0.0, 1.0, color);
        }
        IconKind::Restore => {
            canvas.stroke_rounded_rect(Rect::new(cx - 5.0, cy - 3.0, 8.0, 8.0), 0.0, 1.0, color);
            canvas.draw_line(cx - 3.0, cy - 5.0, cx + 5.0, cy - 5.0, 1.0, color);
            canvas.draw_line(cx + 5.0, cy - 5.0, cx + 5.0, cy + 3.0, 1.0, color);
        }
        IconKind::Close => {
            canvas.draw_line(cx - 4.5, cy - 4.5, cx + 4.5, cy + 4.5, 1.1, color);
            canvas.draw_line(cx + 4.5, cy - 4.5, cx - 4.5, cy + 4.5, 1.1, color);
        }
        IconKind::ChevronRight => {
            canvas.draw_line(cx - 2.0, cy - 4.0, cx + 2.5, cy, 1.2, color);
            canvas.draw_line(cx + 2.5, cy, cx - 2.0, cy + 4.0, 1.2, color);
        }
        IconKind::Sparkle => {
            canvas.draw_line(cx, cy - 6.0, cx, cy + 6.0, 1.1, color);
            canvas.draw_line(cx - 6.0, cy, cx + 6.0, cy, 1.1, color);
            canvas.draw_line(cx - 3.5, cy - 3.5, cx + 3.5, cy + 3.5, 1.0, color);
            canvas.draw_line(cx + 3.5, cy - 3.5, cx - 3.5, cy + 3.5, 1.0, color);
        }
        IconKind::Shield => {
            canvas.draw_line(cx, cy - 6.5, cx + 5.5, cy - 4.0, 1.1, color);
            canvas.draw_line(cx + 5.5, cy - 4.0, cx + 5.0, cy + 1.5, 1.1, color);
            canvas.draw_line(cx + 5.0, cy + 1.5, cx, cy + 6.5, 1.1, color);
            canvas.draw_line(cx, cy + 6.5, cx - 5.0, cy + 1.5, 1.1, color);
            canvas.draw_line(cx - 5.0, cy + 1.5, cx - 5.5, cy - 4.0, 1.1, color);
            canvas.draw_line(cx - 5.5, cy - 4.0, cx, cy - 6.5, 1.1, color);
        }
        IconKind::Search => {
            canvas.stroke_circle(cx - 1.5, cy - 1.5, 4.5, 1.2, color);
            canvas.draw_line(cx + 2.0, cy + 2.0, cx + 6.0, cy + 6.0, 1.3, color);
        }
        IconKind::Usb => {
            canvas.draw_line(cx, cy - 6.0, cx, cy + 6.0, 1.2, color);
            canvas.fill_circle(cx, cy + 5.5, 1.8, color);
            canvas.draw_line(cx, cy + 1.5, cx - 4.0, cy - 2.0, 1.1, color);
            canvas.draw_line(cx, cy - 0.5, cx + 4.0, cy - 3.5, 1.1, color);
            canvas.fill_circle(cx - 4.0, cy - 2.5, 1.3, color);
            canvas.fill_circle(cx + 4.0, cy - 4.0, 1.3, color);
        }
        IconKind::Lightbulb => {
            canvas.stroke_circle(cx, cy - 1.5, 4.5, 1.1, color);
            canvas.draw_line(cx - 2.5, cy + 4.5, cx + 2.5, cy + 4.5, 1.2, color);
            canvas.draw_line(cx - 1.5, cy + 6.5, cx + 1.5, cy + 6.5, 1.2, color);
        }
        IconKind::Bell => {
            canvas.stroke_rounded_rect(Rect::new(cx - 4.5, cy - 5.0, 9.0, 8.0), 4.0, 1.1, color);
            canvas.draw_line(cx - 6.0, cy + 3.5, cx + 6.0, cy + 3.5, 1.2, color);
            canvas.fill_circle(cx, cy + 5.5, 1.2, color);
        }
        IconKind::Refresh => {
            canvas.stroke_circle(cx, cy, 5.5, 1.1, color);
            canvas.draw_line(cx + 3.5, cy - 5.5, cx + 6.5, cy - 2.0, 1.2, color);
        }
        IconKind::Sliders => {
            for (dy, kx) in [(-4.0, -2.5), (0.0, 3.0), (4.0, -1.0)] {
                canvas.draw_line(cx - 6.5, cy + dy, cx + 6.5, cy + dy, 1.0, color);
                canvas.fill_circle(cx + kx, cy + dy, 2.0, color);
            }
        }
        IconKind::Cloud => {
            canvas.stroke_rounded_rect(Rect::new(cx - 7.0, cy - 1.0, 14.0, 6.0), 3.0, 1.1, color);
            canvas.stroke_circle(cx - 1.5, cy - 2.0, 3.8, 1.1, color);
            canvas.stroke_circle(cx + 3.0, cy - 0.5, 2.6, 1.1, color);
        }
        IconKind::Folder => {
            canvas.stroke_rounded_rect(Rect::new(cx - 7.0, cy - 3.5, 14.0, 9.0), 1.5, 1.1, color);
            canvas.draw_line(cx - 7.0, cy - 3.5, cx - 5.0, cy - 5.5, 1.1, color);
            canvas.draw_line(cx - 5.0, cy - 5.5, cx - 0.5, cy - 5.5, 1.1, color);
            canvas.draw_line(cx - 0.5, cy - 5.5, cx + 1.0, cy - 3.5, 1.1, color);
        }
        IconKind::Pen => {
            canvas.draw_line(cx - 5.5, cy + 5.5, cx + 4.5, cy - 4.5, 1.3, color);
            canvas.draw_line(cx + 2.5, cy - 6.0, cx + 6.0, cy - 2.5, 1.2, color);
            canvas.draw_line(cx - 6.0, cy + 6.0, cx - 3.0, cy + 5.0, 1.1, color);
        }
        IconKind::Layers => {
            canvas.draw_line(cx, cy - 6.0, cx + 6.5, cy - 2.5, 1.1, color);
            canvas.draw_line(cx + 6.5, cy - 2.5, cx, cy + 1.0, 1.1, color);
            canvas.draw_line(cx, cy + 1.0, cx - 6.5, cy - 2.5, 1.1, color);
            canvas.draw_line(cx - 6.5, cy - 2.5, cx, cy - 6.0, 1.1, color);
            canvas.draw_line(cx - 6.5, cy + 1.5, cx, cy + 5.0, 1.1, color);
            canvas.draw_line(cx, cy + 5.0, cx + 6.5, cy + 1.5, 1.1, color);
        }
        IconKind::HardDrive => {
            canvas.stroke_rounded_rect(Rect::new(cx - 7.0, cy - 4.5, 14.0, 9.0), 2.0, 1.1, color);
            canvas.draw_line(cx - 7.0, cy + 1.0, cx + 7.0, cy + 1.0, 1.0, color);
            canvas.fill_circle(cx + 4.0, cy + 2.8, 1.0, color);
        }
        IconKind::ArrowRight => {
            canvas.draw_line(cx - 6.0, cy, cx + 5.5, cy, 1.2, color);
            canvas.draw_line(cx + 2.0, cy - 3.5, cx + 5.5, cy, 1.2, color);
            canvas.draw_line(cx + 2.0, cy + 3.5, cx + 5.5, cy, 1.2, color);
        }
        IconKind::Plus => {
            canvas.draw_line(cx - 5.5, cy, cx + 5.5, cy, 1.3, color);
            canvas.draw_line(cx, cy - 5.5, cx, cy + 5.5, 1.3, color);
        }
        IconKind::Check => {
            canvas.draw_line(cx - 5.0, cy + 0.5, cx - 1.5, cy + 4.0, 1.4, color);
            canvas.draw_line(cx - 1.5, cy + 4.0, cx + 5.5, cy - 3.5, 1.4, color);
        }
    }
}
