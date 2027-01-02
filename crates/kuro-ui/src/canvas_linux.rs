use crate::canvas::{paint_vector_icon, IconKind, RgbaImage, TextAlign, TextStyle};
use crate::layout::Rect;
use crate::theme::Color;
use cosmic_text::{
    Attrs, Buffer, Color as TextColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight,
    Wrap,
};
use std::cell::RefCell;
use tiny_skia::{
    Color as SkColor, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint,
    Path, PathBuilder, Pixmap, Point, RadialGradient, SpreadMode, Stroke, Transform,
};

struct CanvasState {
    pixmap: Pixmap,
    scale: f32,
    clips: Vec<Rect>,
    clip_mask: Option<Mask>,
    font_system: FontSystem,
    swash_cache: SwashCache,
    sans_family: Option<String>,
    mono_family: Option<String>,
}

fn pick_installed_family(fs: &FontSystem, candidates: &[&str], require_bold: bool) -> Option<String> {
    let db = fs.db();
    for &cand in candidates {
        let mut has_reg = false;
        let mut has_bold = false;
        for f in db.faces() {
            if f.families
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(cand))
            {
                if f.weight.0 <= 450 {
                    has_reg = true;
                }
                if f.weight.0 >= 600 {
                    has_bold = true;
                }
            }
        }
        if has_reg && (!require_bold || has_bold) {
            return Some(cand.to_string());
        }
    }
    None
}

/// Pure-Rust anti-aliased Linux/Wayland canvas backed by `tiny-skia` + `cosmic-text`.
pub struct Canvas {
    state: RefCell<CanvasState>,
}

impl Canvas {
    pub fn new(scale: f32) -> Self {
        let pixmap = Pixmap::new(1, 1).expect("1x1 pixmap");
        let mut font_system = FontSystem::new();
        let sans_family = pick_installed_family(
            &font_system,
            &[
                "Noto Sans",
                "Inter",
                "IBM Plex Sans",
                "Liberation Sans",
                "DejaVu Sans",
                "Cantarell",
                "Adwaita Sans",
            ],
            true,
        )
        .or_else(|| {
            pick_installed_family(
                &font_system,
                &["Noto Sans", "Adwaita Sans", "Liberation Sans", "DejaVu Sans"],
                false,
            )
        });
        let mono_family = pick_installed_family(
            &font_system,
            &[
                "JetBrainsMono Nerd Font",
                "JetBrains Mono",
                "Adwaita Mono",
                "IBM Plex Mono",
                "Liberation Mono",
                "DejaVu Sans Mono",
            ],
            false,
        );
        if let Some(ref s) = sans_family {
            font_system.db_mut().set_sans_serif_family(s);
        }
        if let Some(ref m) = mono_family {
            font_system.db_mut().set_monospace_family(m);
        }
        Self {
            state: RefCell::new(CanvasState {
                pixmap,
                scale: scale.max(1.0),
                clips: Vec::with_capacity(8),
                clip_mask: None,
                font_system,
                swash_cache: SwashCache::new(),
                sans_family,
                mono_family,
            }),
        }
    }

    pub fn set_scale(&self, scale: f32) {
        self.state.borrow_mut().scale = scale.max(1.0);
    }

    pub fn ensure_size(&self, px_w: u32, px_h: u32) {
        let w = px_w.max(1);
        let h = px_h.max(1);
        let mut st = self.state.borrow_mut();
        if st.pixmap.width() != w || st.pixmap.height() != h {
            if let Some(pm) = Pixmap::new(w, h) {
                st.pixmap = pm;
                st.clip_mask = None;
            }
        }
    }

    pub fn begin_draw(&self, clear: Color) {
        let mut st = self.state.borrow_mut();
        st.clips.clear();
        st.clip_mask = None;
        st.pixmap.fill(to_sk_color(clear));
    }

    /// Copies the premultiplied RGBA pixmap into a `softbuffer` 0x00RRGGBB u32 slice.
    pub fn present_to_xrgb(&self, dst: &mut [u32]) {
        let st = self.state.borrow();
        let src = st.pixmap.data();
        let n = dst.len().min(src.len() / 4);
        for i in 0..n {
            let o = i * 4;
            let r = src[o] as u32;
            let g = src[o + 1] as u32;
            let b = src[o + 2] as u32;
            dst[i] = (r << 16) | (g << 8) | b;
        }
    }

    pub fn push_clip(&self, r: Rect) {
        let mut st = self.state.borrow_mut();
        let eff = if let Some(prev) = st.clips.last().copied() {
            intersect_rect(prev, r)
        } else {
            r
        };
        st.clips.push(eff);
        rebuild_clip_mask(&mut st);
    }

    pub fn pop_clip(&self) {
        let mut st = self.state.borrow_mut();
        st.clips.pop();
        rebuild_clip_mask(&mut st);
    }

    pub fn fill_rect(&self, r: Rect, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(sk_r) = tiny_skia::Rect::from_xywh(r.x * scale, r.y * scale, r.w * scale, r.h * scale) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = false;
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.fill_rect(sk_r, &paint, Transform::identity(), clip_mask.as_ref());
    }

    pub fn fill_rounded_rect(&self, r: Rect, radius: f32, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = rounded_rect_path(
            r.x * scale,
            r.y * scale,
            r.w * scale,
            r.h * scale,
            radius * scale,
        ) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = true;
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            clip_mask.as_ref(),
        );
    }

    pub fn stroke_rounded_rect(&self, r: Rect, radius: f32, width: f32, color: Color) {
        if color.a <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let half = width * 0.5;
        let inset_r = Rect::new(
            r.x + half,
            r.y + half,
            (r.w - width).max(0.0),
            (r.h - width).max(0.0),
        );
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = rounded_rect_path(
            inset_r.x * scale,
            inset_r.y * scale,
            inset_r.w * scale,
            inset_r.h * scale,
            radius * scale,
        ) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: (width * scale).max(1.0),
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            Transform::identity(),
            clip_mask.as_ref(),
        );
    }

    pub fn fill_linear_gradient_v(&self, r: Rect, top_color: Color, bottom_color: Color) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(sk_r) = tiny_skia::Rect::from_xywh(r.x * scale, r.y * scale, r.w * scale, r.h * scale) else {
            return;
        };
        let Some(shader) = LinearGradient::new(
            Point::from_xy(r.x * scale, r.y * scale),
            Point::from_xy(r.x * scale, r.bottom() * scale),
            vec![
                GradientStop::new(0.0, to_sk_color(top_color)),
                GradientStop::new(1.0, to_sk_color(bottom_color)),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: false,
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.fill_rect(sk_r, &paint, Transform::identity(), clip_mask.as_ref());
    }

    pub fn fill_noise_overlay(&self, r: Rect, opacity: f32) {
        if opacity <= 0.001 || r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        // Subtle deterministic grain tint for PaperGrain / Acrylic without per-pixel allocation overhead
        self.fill_rect(r, Color::rgba(255, 255, 255, (opacity * 120.0).min(12.0) as u8));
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
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = rounded_rect_path(
            r.x * scale,
            r.y * scale,
            r.w * scale,
            r.h * scale,
            radius * scale,
        ) else {
            return;
        };
        let Some(shader) = RadialGradient::new(
            Point::from_xy(mouse_x * scale, mouse_y * scale),
            Point::from_xy(mouse_x * scale, mouse_y * scale),
            glow_radius * scale,
            vec![
                GradientStop::new(0.0, to_sk_color(light_color)),
                GradientStop::new(0.55, to_sk_color(light_color.with_alpha(light_color.a * 0.35))),
                GradientStop::new(1.0, to_sk_color(light_color.with_alpha(0.0))),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            clip_mask.as_ref(),
        );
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
        let half = width * 0.5;
        let inset_r = Rect::new(
            r.x + half,
            r.y + half,
            (r.w - width).max(0.0),
            (r.h - width).max(0.0),
        );
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = rounded_rect_path(
            inset_r.x * scale,
            inset_r.y * scale,
            inset_r.w * scale,
            inset_r.h * scale,
            radius * scale,
        ) else {
            return;
        };
        let Some(shader) = RadialGradient::new(
            Point::from_xy(mouse_x * scale, mouse_y * scale),
            Point::from_xy(mouse_x * scale, mouse_y * scale),
            glow_radius * scale,
            vec![
                GradientStop::new(0.0, to_sk_color(light_color)),
                GradientStop::new(0.45, to_sk_color(light_color.with_alpha(light_color.a * 0.45))),
                GradientStop::new(1.0, to_sk_color(light_color.with_alpha(0.0))),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Default::default()
        };
        let stroke = Stroke {
            width: (width * scale).max(1.0),
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            Transform::identity(),
            clip_mask.as_ref(),
        );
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
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let mut pb = PathBuilder::new();
        pb.move_to(x1 * scale, y1 * scale);
        pb.line_to(x2 * scale, y2 * scale);
        let Some(path) = pb.finish() else { return };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: (width * scale).max(1.0),
            line_cap: LineCap::Round,
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            Transform::identity(),
            clip_mask.as_ref(),
        );
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, radius: f32, color: Color) {
        if color.a <= 0.001 || radius <= 0.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = PathBuilder::from_circle(cx * scale, cy * scale, radius * scale) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = true;
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            clip_mask.as_ref(),
        );
    }

    pub fn stroke_circle(&self, cx: f32, cy: f32, radius: f32, width: f32, color: Color) {
        if color.a <= 0.001 || radius <= 0.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let Some(path) = PathBuilder::from_circle(cx * scale, cy * scale, radius * scale) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_color(to_sk_color(color));
        paint.anti_alias = true;
        let stroke = Stroke {
            width: (width * scale).max(1.0),
            ..Default::default()
        };
        let CanvasState { pixmap, clip_mask, .. } = &mut *st;
        pixmap.stroke_path(
            &path,
            &paint,
            &stroke,
            Transform::identity(),
            clip_mask.as_ref(),
        );
    }

    pub fn draw_icon(&self, kind: IconKind, r: Rect, color: Color) {
        paint_vector_icon(self, kind, r, color);
    }

    /// Renders an RGBA8 thumbnail scaled to fit inside `r` with aspect-preserving cover/contain.
    pub fn draw_rgba_image(&self, img: &RgbaImage, r: Rect) {
        if r.w <= 1.0 || r.h <= 1.0 {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let dst_x = (r.x * scale).round() as i32;
        let dst_y = (r.y * scale).round() as i32;
        let dst_w = (r.w * scale).round().max(1.0) as i32;
        let dst_h = (r.h * scale).round().max(1.0) as i32;

        let clip = st.clips.last().copied().map(|c| {
            (
                (c.x * scale).floor() as i32,
                (c.y * scale).floor() as i32,
                (c.right() * scale).ceil() as i32,
                (c.bottom() * scale).ceil() as i32,
            )
        });

        let pm_w = st.pixmap.width() as i32;
        let pm_h = st.pixmap.height() as i32;
        let data = st.pixmap.data_mut();

        let src_w = img.width as f32;
        let src_h = img.height as f32;
        let scale_fit = (dst_w as f32 / src_w).min(dst_h as f32 / src_h);
        let draw_w = (src_w * scale_fit).round().max(1.0) as i32;
        let draw_h = (src_h * scale_fit).round().max(1.0) as i32;
        let ox = dst_x + (dst_w - draw_w) / 2;
        let oy = dst_y + (dst_h - draw_h) / 2;

        for py in 0..draw_h {
            let ty = oy + py;
            if ty < 0 || ty >= pm_h {
                continue;
            }
            if let Some((_, cy0, _, cy1)) = clip {
                if ty < cy0 || ty >= cy1 {
                    continue;
                }
            }
            let sy = ((py as f32 / draw_h as f32) * src_h)
                .clamp(0.0, src_h - 1.0) as u32;
            for px in 0..draw_w {
                let tx = ox + px;
                if tx < 0 || tx >= pm_w {
                    continue;
                }
                if let Some((cx0, _, cx1, _)) = clip {
                    if tx < cx0 || tx >= cx1 {
                        continue;
                    }
                }
                let sx = ((px as f32 / draw_w as f32) * src_w)
                    .clamp(0.0, src_w - 1.0) as u32;
                let si = ((sy * img.width + sx) * 4) as usize;
                let sa = img.pixels[si + 3] as u32;
                if sa == 0 {
                    continue;
                }
                let di = ((ty as u32 * pm_w as u32 + tx as u32) * 4) as usize;
                if sa == 255 {
                    data[di] = img.pixels[si];
                    data[di + 1] = img.pixels[si + 1];
                    data[di + 2] = img.pixels[si + 2];
                    data[di + 3] = 255;
                } else {
                    let inv = 255 - sa;
                    data[di] = ((img.pixels[si] as u32 * sa + data[di] as u32 * inv) / 255) as u8;
                    data[di + 1] = ((img.pixels[si + 1] as u32 * sa + data[di + 1] as u32 * inv) / 255) as u8;
                    data[di + 2] = ((img.pixels[si + 2] as u32 * sa + data[di + 2] as u32 * inv) / 255) as u8;
                    data[di + 3] = 255;
                }
            }
        }
    }

    pub fn line_height(&self, style: TextStyle) -> f32 {
        style_spec(style).1
    }

    /// Measures single-line text dimensions `(width, height)` in DIPs using real glyph shaping.
    pub fn measure_text(&self, text: &str, style: TextStyle) -> (f32, f32) {
        let (font_size, line_h, weight, mono, _) = style_spec(style);
        if text.is_empty() {
            return (0.0, line_h);
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let metrics = Metrics::new(font_size * scale, line_h * scale);
        let sans_ref = st.sans_family.clone();
        let mono_ref = st.mono_family.clone();
        let family = if mono {
            mono_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::Monospace)
        } else {
            sans_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::SansSerif)
        };
        let attrs = Attrs::new().family(family).weight(weight);
        let mut buffer = Buffer::new(&mut st.font_system, metrics);
        buffer.set_wrap(&mut st.font_system, Wrap::None);
        buffer.set_size(&mut st.font_system, None, None);
        buffer.set_text(&mut st.font_system, text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut st.font_system, false);
        let w = buffer
            .layout_runs()
            .next()
            .map(|run| run.line_w / scale)
            .unwrap_or(0.0);
        (w, line_h)
    }

    /// Wraps `text` (preserving explicit newlines and empty lines) to `max_width` DIPs
    /// using real `cosmic-text` glyph shaping.
    pub fn layout_wrapped_lines(&self, text: &str, style: TextStyle, max_width: f32) -> Vec<String> {
        let (font_size, line_h, weight, mono, _) = style_spec(style);
        if text.is_empty() {
            return vec![String::new()];
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let metrics = Metrics::new(font_size * scale, line_h * scale);
        let max_w = (max_width.max(16.0)) * scale;
        let sans_ref = st.sans_family.clone();
        let mono_ref = st.mono_family.clone();
        let family = if mono {
            mono_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::Monospace)
        } else {
            sans_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::SansSerif)
        };
        let attrs = Attrs::new().family(family).weight(weight);

        let mut out = Vec::new();
        for para in text.split('\n') {
            if para.is_empty() {
                out.push(String::new());
                continue;
            }
            let mut buffer = Buffer::new(&mut st.font_system, metrics);
            buffer.set_wrap(&mut st.font_system, Wrap::WordOrGlyph);
            buffer.set_size(&mut st.font_system, Some(max_w), None);
            buffer.set_text(&mut st.font_system, para, attrs, Shaping::Advanced);
            buffer.shape_until_scroll(&mut st.font_system, false);
            let mut emitted = false;
            for run in buffer.layout_runs() {
                emitted = true;
                if run.glyphs.is_empty() {
                    out.push(String::new());
                    continue;
                }
                let start = run.glyphs.iter().map(|g| g.start).min().unwrap_or(0);
                let end = run.glyphs.iter().map(|g| g.end).max().unwrap_or(start);
                if start <= end && end <= run.text.len() && run.text.is_char_boundary(start) && run.text.is_char_boundary(end) {
                    out.push(run.text[start..end].to_string());
                } else {
                    out.push(run.text.to_string());
                }
            }
            if !emitted {
                out.push(String::new());
            }
        }
        if out.is_empty() {
            out.push(String::new());
        }
        out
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
        self.draw_text_highlighted(text, r, style, align, v_center, color, &[], Color::rgba(0, 0, 0, 0));
    }

    /// Draws text and paints exact glyph-aligned highlight pills behind every case-insensitive
    /// occurrence of any non-empty needle in `needles` (works for single-line AND wrapped text).
    pub fn draw_text_highlighted(
        &self,
        text: &str,
        r: Rect,
        style: TextStyle,
        align: TextAlign,
        v_center: bool,
        color: Color,
        needles: &[String],
        highlight_bg: Color,
    ) {
        if color.a <= 0.001 || r.w <= 1.0 || r.h <= 1.0 || text.is_empty() {
            return;
        }
        let mut st = self.state.borrow_mut();
        let scale = st.scale;
        let (font_size, line_h, weight, mono, wrap) = style_spec(style);

        let metrics = Metrics::new(font_size * scale, line_h * scale);
        let max_w = (r.w * scale).max(4.0);
        let max_h = (r.h * scale).max(line_h * scale);

        let sans_ref = st.sans_family.clone();
        let mono_ref = st.mono_family.clone();
        let family = if mono {
            mono_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::Monospace)
        } else {
            sans_ref
                .as_deref()
                .map(Family::Name)
                .unwrap_or(Family::SansSerif)
        };
        let attrs = Attrs::new().family(family).weight(weight);

        let mut buffer = Buffer::new(&mut st.font_system, metrics);
        buffer.set_wrap(
            &mut st.font_system,
            if wrap { Wrap::WordOrGlyph } else { Wrap::None },
        );
        buffer.set_size(&mut st.font_system, Some(max_w), Some(max_h));
        buffer.set_text(&mut st.font_system, text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut st.font_system, false);

        // Clean ellipsis trimming for single-line text that genuinely exceeds max_w
        if !wrap {
            let first_w = buffer
                .layout_runs()
                .next()
                .map(|run| run.line_w)
                .unwrap_or(0.0);
            if first_w > max_w && text.chars().count() > 2 {
                let chars: Vec<char> = text.chars().collect();
                let mut lo = 1usize;
                let mut hi = chars.len();
                let mut best = String::from("…");
                while lo <= hi {
                    let mid = (lo + hi) / 2;
                    let mut cand: String = chars[..mid].iter().collect();
                    cand.push('…');
                    buffer.set_text(&mut st.font_system, &cand, attrs, Shaping::Advanced);
                    buffer.shape_until_scroll(&mut st.font_system, false);
                    let w = buffer
                        .layout_runs()
                        .next()
                        .map(|run| run.line_w)
                        .unwrap_or(0.0);
                    if w <= max_w {
                        best = cand;
                        lo = mid + 1;
                    } else if mid == 0 {
                        break;
                    } else {
                        hi = mid - 1;
                    }
                }
                buffer.set_text(&mut st.font_system, &best, attrs, Shaping::Advanced);
                buffer.shape_until_scroll(&mut st.font_system, false);
            }
        }

        // Exact symmetric line-count height for drift-free vertical centering
        let mut line_count = 0usize;
        let mut line_widths: Vec<f32> = Vec::new();
        for run in buffer.layout_runs() {
            line_count += 1;
            line_widths.push(run.line_w);
        }
        let total_h = (line_count.max(1) as f32) * (line_h * scale);

        let base_y = if v_center {
            r.y * scale + ((r.h * scale - total_h) * 0.5).max(0.0)
        } else {
            r.y * scale
        };

        let rect_clip = (
            (r.x * scale).floor() as i32,
            (r.y * scale).floor() as i32,
            (r.right() * scale).ceil() as i32,
            (r.bottom() * scale).ceil() as i32,
        );
        let eff_clip = if let Some(c) = st.clips.last().copied() {
            (
                rect_clip.0.max((c.x * scale).floor() as i32),
                rect_clip.1.max((c.y * scale).floor() as i32),
                rect_clip.2.min((c.right() * scale).ceil() as i32),
                rect_clip.3.min((c.bottom() * scale).ceil() as i32),
            )
        } else {
            rect_clip
        };

        let first_w = line_widths.first().copied().unwrap_or(0.0);
        let base_x = match align {
            TextAlign::Left => r.x * scale,
            TextAlign::Center => r.x * scale + ((r.w * scale - first_w) * 0.5).max(0.0),
            TextAlign::Right => r.x * scale + (r.w * scale - first_w).max(0.0),
        };

        // Paint exact glyph-aligned highlight pills BEFORE drawing glyphs
        if !needles.is_empty() && highlight_bg.a > 0.001 {
            let hr = (highlight_bg.r.clamp(0.0, 1.0) * 255.0).round() as u32;
            let hg = (highlight_bg.g.clamp(0.0, 1.0) * 255.0).round() as u32;
            let hb = (highlight_bg.b.clamp(0.0, 1.0) * 255.0).round() as u32;
            let ha = (highlight_bg.a.clamp(0.0, 1.0) * 255.0).round() as u32;
            let inv_ha = 255 - ha;
            let pm_w = st.pixmap.width() as i32;
            let pm_h = st.pixmap.height() as i32;
            let pad_x = (1.5 * scale).round() as i32;

            // Collect highlight rects in physical pixels
            let mut hi_rects: Vec<(i32, i32, i32, i32)> = Vec::new();
            for run in buffer.layout_runs() {
                let spans = find_case_insensitive_byte_spans(run.text, needles);
                if spans.is_empty() {
                    continue;
                }
                let y0 = (base_y + run.line_top + 1.0 * scale).floor() as i32;
                let y1 = (base_y + run.line_top + run.line_height - 1.0 * scale).ceil() as i32;
                for (ms, me) in spans {
                    let mut min_x = f32::MAX;
                    let mut max_x = f32::MIN;
                    for g in run.glyphs {
                        if g.end > ms && g.start < me {
                            min_x = min_x.min(g.x);
                            max_x = max_x.max(g.x + g.w);
                        }
                    }
                    if max_x > min_x {
                        let x0 = (base_x + min_x).floor() as i32 - pad_x;
                        let x1 = (base_x + max_x).ceil() as i32 + pad_x;
                        hi_rects.push((x0, y0, x1, y1));
                    }
                }
            }
            if !hi_rects.is_empty() {
                let data = st.pixmap.data_mut();
                for (x0, y0, x1, y1) in hi_rects {
                    let cx0 = x0.max(eff_clip.0).max(0);
                    let cy0 = y0.max(eff_clip.1).max(0);
                    let cx1 = x1.min(eff_clip.2).min(pm_w);
                    let cy1 = y1.min(eff_clip.3).min(pm_h);
                    for py in cy0..cy1 {
                        let row_off = (py as u32 * pm_w as u32) as usize;
                        for px in cx0..cx1 {
                            let idx = (row_off + px as usize) * 4;
                            data[idx] = ((hr * ha + data[idx] as u32 * inv_ha) / 255) as u8;
                            data[idx + 1] = ((hg * ha + data[idx + 1] as u32 * inv_ha) / 255) as u8;
                            data[idx + 2] = ((hb * ha + data[idx + 2] as u32 * inv_ha) / 255) as u8;
                            data[idx + 3] = 255;
                        }
                    }
                }
            }
        }

        let cr = (color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let cg = (color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let cb = (color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        let ca = (color.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        let tc = TextColor::rgba(cr, cg, cb, ca);

        let pm_w = st.pixmap.width() as i32;
        let pm_h = st.pixmap.height() as i32;

        let CanvasState {
            pixmap,
            font_system,
            swash_cache,
            ..
        } = &mut *st;
        let data = pixmap.data_mut();

        buffer.draw(font_system, swash_cache, tc, |gx, gy, w, h, glyph_color| {
            let a = glyph_color.a() as u32;
            if a == 0 || w == 0 || h == 0 {
                return;
            }
            let px = gx + base_x.round() as i32;
            let py = gy + base_y.round() as i32;
            if px < eff_clip.0 || px >= eff_clip.2 || py < eff_clip.1 || py >= eff_clip.3 {
                return;
            }
            if px < 0 || px >= pm_w || py < 0 || py >= pm_h {
                return;
            }
            let idx = ((py as u32 * pm_w as u32 + px as u32) * 4) as usize;
            let eff_a = (a * ca as u32) / 255;
            let inv = 255 - eff_a;
            data[idx] = ((cr as u32 * eff_a + data[idx] as u32 * inv) / 255) as u8;
            data[idx + 1] = ((cg as u32 * eff_a + data[idx + 1] as u32 * inv) / 255) as u8;
            data[idx + 2] = ((cb as u32 * eff_a + data[idx + 2] as u32 * inv) / 255) as u8;
            data[idx + 3] = 255;
        });
    }
}

fn find_case_insensitive_byte_spans(haystack: &str, needles: &[String]) -> Vec<(usize, usize)> {
    // Map lowercase string back to original byte offsets (UTF-8 safe for any language)
    let mut lower = String::with_capacity(haystack.len());
    let mut byte_map: Vec<usize> = Vec::with_capacity(haystack.len() + 1);
    for (orig_b, ch) in haystack.char_indices() {
        for lc in ch.to_lowercase() {
            let start_len = lower.len();
            lower.push(lc);
            for _ in start_len..lower.len() {
                byte_map.push(orig_b);
            }
        }
    }
    byte_map.push(haystack.len());

    let mut out = Vec::new();
    for raw_n in needles {
        let n = raw_n.trim().to_lowercase();
        if n.is_empty() {
            continue;
        }
        let mut pos = 0;
        while pos < lower.len() {
            if let Some(rel) = lower[pos..].find(&n) {
                let s = pos + rel;
                let e = s + n.len();
                let orig_s = byte_map[s];
                let orig_e = byte_map[e.min(byte_map.len() - 1)];
                if orig_e > orig_s {
                    out.push((orig_s, orig_e));
                }
                pos = e;
            } else {
                break;
            }
        }
    }
    out
}

fn to_sk_color(c: Color) -> SkColor {
    SkColor::from_rgba(
        c.r.clamp(0.0, 1.0),
        c.g.clamp(0.0, 1.0),
        c.b.clamp(0.0, 1.0),
        c.a.clamp(0.0, 1.0),
    )
    .unwrap_or(SkColor::TRANSPARENT)
}

fn intersect_rect(a: Rect, b: Rect) -> Rect {
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    let x2 = a.right().min(b.right());
    let y2 = a.bottom().min(b.bottom());
    Rect::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
}

fn rebuild_clip_mask(st: &mut CanvasState) {
    let Some(c) = st.clips.last().copied() else {
        st.clip_mask = None;
        return;
    };
    let w = st.pixmap.width();
    let h = st.pixmap.height();
    let Some(mut mask) = Mask::new(w, h) else {
        st.clip_mask = None;
        return;
    };
    let scale = st.scale;
    if let Some(r) = tiny_skia::Rect::from_xywh(
        (c.x * scale).max(0.0),
        (c.y * scale).max(0.0),
        (c.w * scale).max(0.0),
        (c.h * scale).max(0.0),
    ) {
        let path = PathBuilder::from_rect(r);
        mask.fill_path(&path, FillRule::Winding, false, Transform::identity());
    }
    st.clip_mask = Some(mask);
}

fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let rad = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if rad < 0.5 {
        return tiny_skia::Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let k = rad * 0.55228475;
    let mut pb = PathBuilder::new();
    pb.move_to(x + rad, y);
    pb.line_to(x + w - rad, y);
    pb.cubic_to(x + w - rad + k, y, x + w, y + rad - k, x + w, y + rad);
    pb.line_to(x + w, y + h - rad);
    pb.cubic_to(
        x + w,
        y + h - rad + k,
        x + w - rad + k,
        y + h,
        x + w - rad,
        y + h,
    );
    pb.line_to(x + rad, y + h);
    pb.cubic_to(x + rad - k, y + h, x, y + h - rad + k, x, y + h - rad);
    pb.line_to(x, y + rad);
    pb.cubic_to(x, y + rad - k, x + rad - k, y, x + rad, y);
    pb.close();
    pb.finish()
}

fn style_spec(style: TextStyle) -> (f32, f32, Weight, bool, bool) {
    match style {
        TextStyle::Hero => (26.0, 32.0, Weight::LIGHT, false, false),
        TextStyle::Display => (21.0, 26.0, Weight::NORMAL, false, false),
        TextStyle::Title => (17.0, 22.0, Weight::BOLD, false, false),
        TextStyle::Heading => (14.0, 19.0, Weight::BOLD, false, false),
        TextStyle::Body => (13.0, 18.0, Weight::NORMAL, false, true),
        TextStyle::BodySingleLine => (13.0, 18.0, Weight::NORMAL, false, false),
        TextStyle::BodyStrong => (13.0, 18.0, Weight::BOLD, false, false),
        TextStyle::Caption => (11.5, 15.0, Weight::NORMAL, false, false),
        TextStyle::Mono => (11.5, 15.5, Weight::NORMAL, true, false),
    }
}
