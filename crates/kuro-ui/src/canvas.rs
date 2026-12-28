use crate::layout::Rect;
use crate::theme::Color;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_POINT_2F,
    D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1BitmapBrush, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1SolidColorBrush, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_BRUSH_PROPERTIES,
    D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, D2D1_BITMAP_PROPERTIES,
    D2D1_BRUSH_PROPERTIES, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_EXTEND_MODE_WRAP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_PRESENT_OPTIONS_IMMEDIATELY,
    D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_LIGHT,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_FONT_WEIGHT_SEMI_LIGHT,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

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
}

struct FontSet {
    hero: IDWriteTextFormat,
    display: IDWriteTextFormat,
    title: IDWriteTextFormat,
    heading: IDWriteTextFormat,
    body: IDWriteTextFormat,
    body_single: IDWriteTextFormat,
    body_strong: IDWriteTextFormat,
    caption: IDWriteTextFormat,
    mono: IDWriteTextFormat,
}

/// High-throughput Direct2D + DirectWrite renderer with cached GPU brushes,
/// single-pass tiled Acrylic micro-noise, and zero-stall DWM presentation.
pub struct Canvas {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    target: Option<ID2D1HwndRenderTarget>,
    solid_brush: Option<ID2D1SolidColorBrush>,
    noise_brush: Option<ID2D1BitmapBrush>,
    _noise_bitmap: Option<ID2D1Bitmap>,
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
        if !wrap {
            let trimming = windows::Win32::Graphics::DirectWrite::DWRITE_TRIMMING {
                granularity: windows::Win32::Graphics::DirectWrite::DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            if let Ok(ellipsis) = dw.CreateEllipsisTrimmingSign(&fmt) {
                let _ = fmt.SetTrimming(&trimming, &ellipsis);
            }
        }
        Ok(fmt)
    }
}

fn create_noise_resources(
    rt: &ID2D1HwndRenderTarget,
) -> (Option<ID2D1Bitmap>, Option<ID2D1BitmapBrush>) {
    const DIM: u32 = 128;
    let mut pixels = vec![0u8; (DIM * DIM * 4) as usize];
    let mut state: u32 = 0xA341_316C;
    for chunk in pixels.chunks_exact_mut(4) {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let v = (state & 0xFF) as u8;
        chunk[0] = v;
        chunk[1] = v;
        chunk[2] = v;
        chunk[3] = 255;
    }
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    unsafe {
        let Ok(bmp) = rt.CreateBitmap(
            D2D_SIZE_U {
                width: DIM,
                height: DIM,
            },
            Some(pixels.as_ptr() as *const _),
            DIM * 4,
            &props,
        ) else {
            return (None, None);
        };
        let bb_props = D2D1_BITMAP_BRUSH_PROPERTIES {
            extendModeX: D2D1_EXTEND_MODE_WRAP,
            extendModeY: D2D1_EXTEND_MODE_WRAP,
            interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
        };
        let brush_props = D2D1_BRUSH_PROPERTIES {
            opacity: 0.02,
            transform: windows::Foundation::Numerics::Matrix3x2::identity(),
        };
        let brush = rt
            .CreateBitmapBrush(&bmp, Some(&bb_props), Some(&brush_props))
            .ok();
        (Some(bmp), brush)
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
                hero: make_format(&dwrite, ui_face, 26.0, DWRITE_FONT_WEIGHT_LIGHT, false)?,
                display: make_format(&dwrite, ui_face, 22.0, DWRITE_FONT_WEIGHT_SEMI_LIGHT, false)?,
                title: make_format(&dwrite, ui_face, 17.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                heading: make_format(&dwrite, ui_face, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                body: make_format(&dwrite, ui_face, 13.0, DWRITE_FONT_WEIGHT_NORMAL, true)?,
                body_single: make_format(&dwrite, ui_face, 13.0, DWRITE_FONT_WEIGHT_NORMAL, false)?,
                body_strong: make_format(&dwrite, ui_face, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, false)?,
                caption: make_format(&dwrite, ui_face, 11.5, DWRITE_FONT_WEIGHT_NORMAL, false)?,
                mono: make_format(&dwrite, mono_face, 12.0, DWRITE_FONT_WEIGHT_NORMAL, false)?,
            };

            Ok(Self {
                d2d,
                dwrite,
                target: None,
                solid_brush: None,
                noise_brush: None,
                _noise_bitmap: None,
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
            // D2D1_PRESENT_OPTIONS_IMMEDIATELY avoids blocking the Win32 message thread on VSync;
            // DWM already double-buffers and vsyncs desktop composition with zero tearing.
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: px_w.max(1),
                    height: px_h.max(1),
                },
                presentOptions: D2D1_PRESENT_OPTIONS_IMMEDIATELY,
            };
            let rt = self.d2d.CreateHwndRenderTarget(&rt_props, &hwnd_props)?;
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            self.solid_brush = rt.CreateSolidColorBrush(&Color::hex(0xFFFFFF).to_d2d(), None).ok();
            let (bmp, bb) = create_noise_resources(&rt);
            self._noise_bitmap = bmp;
            self.noise_brush = bb;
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

    pub fn end_draw(&mut self) {
        if let Some(rt) = &self.target {
            let res = unsafe { rt.EndDraw(None, None) };
            if res.is_err() {
                self.target = None;
                self.solid_brush = None;
                self.noise_brush = None;
                self._noise_bitmap = None;
            }
        }
    }

    #[inline]
    fn solid(&self, color: Color) -> Option<&ID2D1SolidColorBrush> {
        let brush = self.solid_brush.as_ref()?;
        unsafe {
            brush.SetColor(&color.to_d2d());
        }
        Some(brush)
    }

    pub fn push_clip(&self, r: Rect) {
        if let Some(rt) = &self.target {
            unsafe {
                rt.PushAxisAlignedClip(&to_d2d_rect(r), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            }
        }
    }

    pub fn pop_clip(&self) {
        if let Some(rt) = &self.target {
            unsafe {
                rt.PopAxisAlignedClip();
            }
        }
    }

    pub fn fill_rect(&self, r: Rect, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        unsafe {
            let dr = to_d2d_rect(r);
            rt.FillRectangle(&dr, brush);
        }
    }

    pub fn fill_rounded_rect(&self, r: Rect, radius: f32, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: to_d2d_rect(r),
                radiusX: rad,
                radiusY: rad,
            };
            rt.FillRoundedRectangle(&rr, brush);
        }
    }

    pub fn stroke_rounded_rect(&self, r: Rect, radius: f32, width: f32, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        let half = width * 0.5;
        let inset_r = Rect::new(
            r.x + half,
            r.y + half,
            (r.w - width).max(0.0),
            (r.h - width).max(0.0),
        );
        let rad = radius.min(inset_r.w * 0.5).min(inset_r.h * 0.5).max(0.0);
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: to_d2d_rect(inset_r),
                radiusX: rad,
                radiusY: rad,
            };
            rt.DrawRoundedRectangle(&rr, brush, width, None);
        }
    }

    pub fn fill_linear_gradient_v(&self, r: Rect, top_color: Color, bottom_color: Color) {
        let Some(rt) = &self.target else { return };
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: top_color.to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: bottom_color.to_d2d(),
                },
            ];
            let Ok(coll) =
                rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            else {
                return;
            };
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: r.x, y: r.y },
                endPoint: D2D_POINT_2F {
                    x: r.x,
                    y: r.bottom(),
                },
            };
            if let Ok(brush) = rt.CreateLinearGradientBrush(&props, None, &coll) {
                let dr = to_d2d_rect(r);
                rt.FillRectangle(&dr, &brush);
            }
        }
    }

    /// Single-draw GPU tiled monochrome noise pass via wrapped ID2D1BitmapBrush.
    pub fn fill_noise_overlay(&self, r: Rect, opacity: f32) {
        if opacity <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (Some(rt), Some(bb)) = (&self.target, &self.noise_brush) else {
            return;
        };
        unsafe {
            bb.SetOpacity(opacity.clamp(0.0, 0.20));
            let dr = to_d2d_rect(r);
            rt.FillRectangle(&dr, bb);
        }
    }

    pub fn fill_reveal_spotlight(
        &self,
        r: Rect,
        radius: f32,
        mouse_x: f32,
        mouse_y: f32,
        glow_radius: f32,
        light_color: Color,
    ) {
        if glow_radius <= 1.0 || light_color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        if mouse_x < r.x - glow_radius
            || mouse_x > r.right() + glow_radius
            || mouse_y < r.y - glow_radius
            || mouse_y > r.bottom() + glow_radius
        {
            return;
        }
        let Some(rt) = &self.target else { return };
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: light_color.to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.55,
                    color: light_color.with_alpha(light_color.a * 0.35).to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: light_color.with_alpha(0.0).to_d2d(),
                },
            ];
            let Ok(coll) =
                rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            else {
                return;
            };
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F {
                    x: mouse_x,
                    y: mouse_y,
                },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: glow_radius,
                radiusY: glow_radius,
            };
            if let Ok(brush) = rt.CreateRadialGradientBrush(&props, None, &coll) {
                let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
                let rr = D2D1_ROUNDED_RECT {
                    rect: to_d2d_rect(r),
                    radiusX: rad,
                    radiusY: rad,
                };
                rt.FillRoundedRectangle(&rr, &brush);
            }
        }
    }

    pub fn stroke_reveal_border(
        &self,
        r: Rect,
        radius: f32,
        width: f32,
        mouse_x: f32,
        mouse_y: f32,
        glow_radius: f32,
        light_color: Color,
    ) {
        if glow_radius <= 1.0 || light_color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        if mouse_x < r.x - glow_radius
            || mouse_x > r.right() + glow_radius
            || mouse_y < r.y - glow_radius
            || mouse_y > r.bottom() + glow_radius
        {
            return;
        }
        let Some(rt) = &self.target else { return };
        let half = width * 0.5;
        let inset_r = Rect::new(
            r.x + half,
            r.y + half,
            (r.w - width).max(0.0),
            (r.h - width).max(0.0),
        );
        let rad = radius.min(inset_r.w * 0.5).min(inset_r.h * 0.5).max(0.0);

        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: light_color.to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 0.45,
                    color: light_color.with_alpha(light_color.a * 0.45).to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: light_color.with_alpha(0.0).to_d2d(),
                },
            ];
            let Ok(coll) =
                rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            else {
                return;
            };
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F {
                    x: mouse_x,
                    y: mouse_y,
                },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: glow_radius,
                radiusY: glow_radius,
            };
            if let Ok(brush) = rt.CreateRadialGradientBrush(&props, None, &coll) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: to_d2d_rect(inset_r),
                    radiusX: rad,
                    radiusY: rad,
                };
                rt.DrawRoundedRectangle(&rr, &brush, width, None);
            }
        }
    }

    pub fn draw_soft_shadow(&self, r: Rect, radius: f32, dark_mode: bool) {
        let base_a = if dark_mode { 0.22 } else { 0.08 };
        let passes = [
            (0.0, 2.0, 1.0, base_a),
            (-1.0, 5.0, 2.0, base_a * 0.45),
        ];
        for (dx, dy, spread, a) in passes {
            let sr = Rect::new(r.x + dx, r.y + dy, r.w + spread, r.h + spread * 0.5);
            self.fill_rounded_rect(sr, radius + 1.0, Color::rgba(0, 0, 0, (a * 255.0) as u8));
        }
    }

    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color) {
        if color.a <= 0.001 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        unsafe {
            rt.DrawLine(
                D2D_POINT_2F { x: x1, y: y1 },
                D2D_POINT_2F { x: x2, y: y2 },
                brush,
                width,
                None,
            );
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, color: Color) {
        if color.a <= 0.001 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        unsafe {
            let e = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: radius,
                radiusY: radius,
            };
            rt.FillEllipse(&e, brush);
        }
    }

    pub fn stroke_circle(&self, cx: f32, cy: f32, radius: f32, width: f32, color: Color) {
        if color.a <= 0.001 {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        unsafe {
            let e = D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: cx, y: cy },
                radiusX: radius,
                radiusY: radius,
            };
            rt.DrawEllipse(&e, brush, width, None);
        }
    }

    pub fn draw_icon(&self, kind: IconKind, r: Rect, color: Color) {
        let cx = (r.x + r.w * 0.5).floor() + 0.5;
        let cy = (r.y + r.h * 0.5).floor() + 0.5;
        match kind {
            IconKind::Hamburger => {
                for dy in [-4.0, 0.0, 4.0] {
                    self.draw_line(cx - 7.0, cy + dy, cx + 7.0, cy + dy, 1.0, color);
                }
            }
            IconKind::Keymaps => {
                let kr = Rect::new(cx - 7.5, cy - 5.0, 15.0, 10.0);
                self.stroke_rounded_rect(kr, 1.5, 1.0, color);
                for dx in [-4.0, 0.0, 4.0] {
                    self.draw_line(cx + dx - 1.0, cy - 2.0, cx + dx + 1.0, cy - 2.0, 1.2, color);
                }
                self.draw_line(cx - 4.0, cy + 2.0, cx + 4.0, cy + 2.0, 1.2, color);
            }
            IconKind::Deck => {
                let s = 5.5;
                let g = 2.5;
                for row in 0..2 {
                    for col in 0..2 {
                        let rx = cx - s - g * 0.5 + col as f32 * (s + g);
                        let ry = cy - s - g * 0.5 + row as f32 * (s + g);
                        self.stroke_rounded_rect(Rect::new(rx, ry, s, s), 1.0, 1.0, color);
                    }
                }
            }
            IconKind::Themes => {
                self.stroke_circle(cx, cy, 6.5, 1.1, color);
                self.fill_circle(cx - 2.5, cy - 2.0, 1.1, color);
                self.fill_circle(cx + 2.5, cy - 2.0, 1.1, color);
                self.fill_circle(cx - 2.0, cy + 2.5, 1.1, color);
                self.fill_circle(cx + 2.5, cy + 2.0, 1.5, color);
            }
            IconKind::Settings => {
                self.stroke_circle(cx, cy, 3.0, 1.1, color);
                self.stroke_circle(cx, cy, 6.2, 1.0, color.with_alpha(color.a * 0.85));
                for (dx, dy) in [(0.0, -7.5), (0.0, 7.5), (-7.5, 0.0), (7.5, 0.0)] {
                    self.draw_line(cx + dx * 0.72, cy + dy * 0.72, cx + dx, cy + dy, 1.3, color);
                }
            }
            IconKind::Minimize => {
                self.draw_line(cx - 5.0, cy + 0.5, cx + 5.0, cy + 0.5, 1.0, color);
            }
            IconKind::Maximize => {
                self.stroke_rounded_rect(Rect::new(cx - 5.0, cy - 5.0, 10.0, 10.0), 0.0, 1.0, color);
            }
            IconKind::Restore => {
                self.stroke_rounded_rect(Rect::new(cx - 5.0, cy - 3.0, 8.0, 8.0), 0.0, 1.0, color);
                self.draw_line(cx - 3.0, cy - 5.0, cx + 5.0, cy - 5.0, 1.0, color);
                self.draw_line(cx + 5.0, cy - 5.0, cx + 5.0, cy + 3.0, 1.0, color);
            }
            IconKind::Close => {
                self.draw_line(cx - 4.5, cy - 4.5, cx + 4.5, cy + 4.5, 1.1, color);
                self.draw_line(cx + 4.5, cy - 4.5, cx - 4.5, cy + 4.5, 1.1, color);
            }
            IconKind::ChevronRight => {
                self.draw_line(cx - 2.0, cy - 4.0, cx + 2.5, cy, 1.2, color);
                self.draw_line(cx + 2.5, cy, cx - 2.0, cy + 4.0, 1.2, color);
            }
            IconKind::Sparkle => {
                self.draw_line(cx, cy - 6.0, cx, cy + 6.0, 1.1, color);
                self.draw_line(cx - 6.0, cy, cx + 6.0, cy, 1.1, color);
                self.draw_line(cx - 3.5, cy - 3.5, cx + 3.5, cy + 3.5, 1.0, color);
                self.draw_line(cx + 3.5, cy - 3.5, cx - 3.5, cy + 3.5, 1.0, color);
            }
            IconKind::Shield => {
                self.draw_line(cx, cy - 6.5, cx + 5.5, cy - 4.0, 1.1, color);
                self.draw_line(cx + 5.5, cy - 4.0, cx + 5.0, cy + 1.5, 1.1, color);
                self.draw_line(cx + 5.0, cy + 1.5, cx, cy + 6.5, 1.1, color);
                self.draw_line(cx, cy + 6.5, cx - 5.0, cy + 1.5, 1.1, color);
                self.draw_line(cx - 5.0, cy + 1.5, cx - 5.5, cy - 4.0, 1.1, color);
                self.draw_line(cx - 5.5, cy - 4.0, cx, cy - 6.5, 1.1, color);
            }
            IconKind::Search => {
                self.stroke_circle(cx - 1.5, cy - 1.5, 4.5, 1.2, color);
                self.draw_line(cx + 2.0, cy + 2.0, cx + 6.0, cy + 6.0, 1.3, color);
            }
            IconKind::Usb => {
                self.draw_line(cx, cy - 6.0, cx, cy + 6.0, 1.2, color);
                self.fill_circle(cx, cy + 5.5, 1.8, color);
                self.draw_line(cx, cy + 1.5, cx - 4.0, cy - 2.0, 1.1, color);
                self.draw_line(cx, cy - 0.5, cx + 4.0, cy - 3.5, 1.1, color);
                self.fill_circle(cx - 4.0, cy - 2.5, 1.3, color);
                self.fill_circle(cx + 4.0, cy - 4.0, 1.3, color);
            }
            IconKind::Lightbulb => {
                self.stroke_circle(cx, cy - 1.5, 4.5, 1.1, color);
                self.draw_line(cx - 2.5, cy + 4.5, cx + 2.5, cy + 4.5, 1.2, color);
                self.draw_line(cx - 1.5, cy + 6.5, cx + 1.5, cy + 6.5, 1.2, color);
            }
            IconKind::Bell => {
                self.stroke_rounded_rect(Rect::new(cx - 4.5, cy - 5.0, 9.0, 8.0), 4.0, 1.1, color);
                self.draw_line(cx - 6.0, cy + 3.5, cx + 6.0, cy + 3.5, 1.2, color);
                self.fill_circle(cx, cy + 5.5, 1.2, color);
            }
            IconKind::Refresh => {
                self.stroke_circle(cx, cy, 5.5, 1.1, color);
                self.draw_line(cx + 3.5, cy - 5.5, cx + 6.5, cy - 2.0, 1.2, color);
            }
            IconKind::Sliders => {
                for (dy, kx) in [(-4.0, -2.5), (0.0, 3.0), (4.0, -1.0)] {
                    self.draw_line(cx - 6.5, cy + dy, cx + 6.5, cy + dy, 1.0, color);
                    self.fill_circle(cx + kx, cy + dy, 2.0, color);
                }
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
        if color.a <= 0.001 || r.w <= 0.5 || r.h <= 0.5 || text.is_empty() {
            return;
        }
        let (Some(rt), Some(brush)) = (&self.target, self.solid(color)) else {
            return;
        };
        let _ = &self.dwrite;
        let fmt = match style {
            TextStyle::Hero => &self.fonts.hero,
            TextStyle::Display => &self.fonts.display,
            TextStyle::Title => &self.fonts.title,
            TextStyle::Heading => &self.fonts.heading,
            TextStyle::Body => &self.fonts.body,
            TextStyle::BodySingleLine => &self.fonts.body_single,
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
            let dr = to_d2d_rect(r);
            rt.DrawText(
                &wide,
                fmt,
                &dr,
                brush,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
                windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL,
            );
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
