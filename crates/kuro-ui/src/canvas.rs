use crate::layout::Rect;
use crate::theme::Color;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    Display,
    Title,
    Heading,
    Body,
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

struct FontSet {
    display: IDWriteTextFormat,
    title: IDWriteTextFormat,
    heading: IDWriteTextFormat,
    body: IDWriteTextFormat,
    body_strong: IDWriteTextFormat,
    caption: IDWriteTextFormat,
    mono: IDWriteTextFormat,
}

/// Hardware-accelerated Direct2D + DirectWrite renderer (native on Windows 7, 10, and 11).
pub struct Canvas {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    target: Option<ID2D1HwndRenderTarget>,
    fonts: FontSet,
    dpi: f32,
}

fn make_format(
    dw: &IDWriteFactory,
    family: PCWSTR,
    size: f32,
    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    wrap: bool,
) -> windows::core::Result<IDWriteTextFormat> {
    unsafe {
        let fmt = dw.CreateTextFormat(
            family,
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!("en-US"),
        )?;
        let _ = fmt.SetWordWrapping(if wrap {
            DWRITE_WORD_WRAPPING_WRAP
        } else {
            DWRITE_WORD_WRAPPING_NO_WRAP
        });
        Ok(fmt)
    }
}

impl Canvas {
    pub fn new(dpi: f32) -> windows::core::Result<Self> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;

            let ui_face = w!("Segoe UI");
            let mono_face = w!("Consolas");

            let fonts = FontSet {
                display: make_format(&dwrite, ui_face, 24.0, DWRITE_FONT_WEIGHT_BOLD, false)?,
                title: make_format(&dwrite, ui_face, 17.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                heading: make_format(&dwrite, ui_face, 13.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                body: make_format(&dwrite, ui_face, 13.0, DWRITE_FONT_WEIGHT_NORMAL, true)?,
                body_strong: make_format(&dwrite, ui_face, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                caption: make_format(&dwrite, ui_face, 11.5, DWRITE_FONT_WEIGHT_NORMAL, false)?,
                mono: make_format(&dwrite, mono_face, 12.0, DWRITE_FONT_WEIGHT_NORMAL, false)?,
            };

            Ok(Self {
                d2d,
                dwrite,
                target: None,
                fonts,
                dpi: dpi.max(96.0),
            })
        }
    }

    pub fn set_dpi(&mut self, dpi: f32) {
        self.dpi = dpi.max(96.0);
        if let Some(rt) = &self.target {
            unsafe {
                rt.SetDpi(self.dpi, self.dpi);
            }
        }
    }

    pub fn ensure_target(&mut self, hwnd: HWND, px_w: u32, px_h: u32) -> windows::core::Result<()> {
        if self.target.is_some() {
            return Ok(());
        }
        unsafe {
            let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: self.dpi,
                dpiY: self.dpi,
                ..Default::default()
            };
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: px_w.max(1),
                    height: px_h.max(1),
                },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let rt = self.d2d.CreateHwndRenderTarget(&rt_props, &hwnd_props)?;
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            self.target = Some(rt);
        }
        Ok(())
    }

    pub fn resize(&mut self, px_w: u32, px_h: u32) {
        if let Some(rt) = &self.target {
            let sz = D2D_SIZE_U {
                width: px_w.max(1),
                height: px_h.max(1),
            };
            let _ = unsafe { rt.Resize(&sz) };
        }
    }

    pub fn begin_draw(&self, clear: Color) {
        if let Some(rt) = &self.target {
            unsafe {
                rt.BeginDraw();
                rt.Clear(Some(&clear.to_d2d()));
            }
        }
    }

    /// Ends drawing; drops target if device was lost so next frame recreates cleanly.
    pub fn end_draw(&mut self) {
        if let Some(rt) = &self.target {
            let res = unsafe { rt.EndDraw(None, None) };
            if res.is_err() {
                self.target = None;
            }
        }
    }

    pub fn fill_rect(&self, r: Rect, color: Color) {
        let Some(rt) = &self.target else { return };
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                let dr = to_d2d_rect(r);
                rt.FillRectangle(&dr, &brush);
            }
        }
    }

    pub fn fill_rounded_rect(&self, r: Rect, radius: f32, color: Color) {
        let Some(rt) = &self.target else { return };
        let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: to_d2d_rect(r),
                    radiusX: rad,
                    radiusY: rad,
                };
                rt.FillRoundedRectangle(&rr, &brush);
            }
        }
    }

    pub fn stroke_rounded_rect(&self, r: Rect, radius: f32, width: f32, color: Color) {
        let Some(rt) = &self.target else { return };
        let half = width * 0.5;
        let inset_r = Rect::new(r.x + half, r.y + half, (r.w - width).max(0.0), (r.h - width).max(0.0));
        let rad = radius.min(inset_r.w * 0.5).min(inset_r.h * 0.5).max(0.0);
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: to_d2d_rect(inset_r),
                    radiusX: rad,
                    radiusY: rad,
                };
                rt.DrawRoundedRectangle(&rr, &brush, width, None);
            }
        }
    }

    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color) {
        let Some(rt) = &self.target else { return };
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                rt.DrawLine(
                    D2D_POINT_2F { x: x1, y: y1 },
                    D2D_POINT_2F { x: x2, y: y2 },
                    &brush,
                    width,
                    None,
                );
            }
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, color: Color) {
        let Some(rt) = &self.target else { return };
        unsafe {
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                let e = D2D1_ELLIPSE {
                    point: D2D_POINT_2F { x: cx, y: cy },
                    radiusX: radius,
                    radiusY: radius,
                };
                rt.FillEllipse(&e, &brush);
            }
        }
    }

    pub fn draw_text(
        &self,
        text: &str,
        r: Rect,
        style: TextStyle,
        align: TextAlign,
        v_center: bool,
        color: Color,
    ) {
        let Some(rt) = &self.target else { return };
        let _ = &self.dwrite;
        let fmt = match style {
            TextStyle::Display => &self.fonts.display,
            TextStyle::Title => &self.fonts.title,
            TextStyle::Heading => &self.fonts.heading,
            TextStyle::Body => &self.fonts.body,
            TextStyle::BodyStrong => &self.fonts.body_strong,
            TextStyle::Caption => &self.fonts.caption,
            TextStyle::Mono => &self.fonts.mono,
        };
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let _ = fmt.SetTextAlignment(match align {
                TextAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                TextAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                TextAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = fmt.SetParagraphAlignment(if v_center {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            });
            if let Ok(brush) = rt.CreateSolidColorBrush(&color.to_d2d(), None) {
                let dr = to_d2d_rect(r);
                rt.DrawText(
                    &wide,
                    fmt,
                    &dr,
                    &brush,
                    windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
                );
            }
        }
    }
}

fn to_d2d_rect(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.x,
        top: r.y,
        right: r.right(),
        bottom: r.bottom(),
    }
}
