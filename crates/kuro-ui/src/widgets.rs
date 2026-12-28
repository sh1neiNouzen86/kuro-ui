use crate::canvas::{Canvas, TextAlign, TextStyle};
use crate::layout::{Breakpoint, Rect};
use crate::theme::{Color, Theme};

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_down: bool,
    pub mouse_just_pressed: bool,
    pub mouse_just_released: bool,
    pub wheel_delta: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Subtle,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Gold,
    Success,
    Warning,
    Danger,
}

pub struct NavItem<'a> {
    pub glyph: &'a str,
    pub label: &'a str,
    pub badge: Option<&'a str>,
}

/// Immediate-mode modern desktop UI context over the Direct2D/DirectWrite Canvas.
pub struct Ui<'a> {
    pub canvas: &'a Canvas,
    pub theme: Theme,
    pub input: InputState,
    pub active_slider_id: &'a mut Option<u64>,
}

impl<'a> Ui<'a> {
    pub fn tone_color(&self, tone: Tone) -> Color {
        let c = self.theme.colors;
        match tone {
            Tone::Neutral => c.text_secondary,
            Tone::Accent => c.accent,
            Tone::Gold => c.accent_secondary,
            Tone::Success => c.success,
            Tone::Warning => c.warning,
            Tone::Danger => c.danger,
        }
    }

    pub fn is_hovered(&self, r: Rect) -> bool {
        r.contains(self.input.mouse_x, self.input.mouse_y)
    }

    pub fn clicked(&self, r: Rect) -> bool {
        self.input.mouse_just_released && self.is_hovered(r)
    }

    pub fn divider_h(&self, x1: f32, x2: f32, y: f32) {
        self.canvas.draw_line(x1, y, x2, y, 1.0, self.theme.colors.border);
    }

    pub fn divider_v(&self, x: f32, y1: f32, y2: f32) {
        self.canvas.draw_line(x, y1, x, y2, 1.0, self.theme.colors.border);
    }

    /// Adaptive navigation sidebar: full labeled sidebar on Medium/Expanded, crisp icon rail on Compact.
    pub fn nav_sidebar(
        &self,
        r: Rect,
        brand_mark: &str,
        brand_title: &str,
        brand_sub: &str,
        items: &[NavItem<'_>],
        selected: &mut usize,
        bp: Breakpoint,
        footer_text: &str,
    ) {
        let c = self.theme.colors;
        let compact = bp == Breakpoint::Compact;

        self.canvas.fill_rect(r, c.bg_sidebar);
        self.divider_v(r.right() - 0.5, r.y, r.bottom());

        // Brand header
        let pad = if compact { 8.0 } else { 14.0 };
        let header = Rect::new(r.x + pad, r.y + 14.0, r.w - 2.0 * pad, 42.0);
        if compact {
            let pill = Rect::new(r.x + (r.w - 36.0) * 0.5, r.y + 14.0, 36.0, 36.0);
            self.canvas.fill_rounded_rect(pill, 9.0, c.accent);
            self.canvas.draw_text(brand_mark, pill, TextStyle::Title, TextAlign::Center, true, c.accent_fg);
        } else {
            let (mark_r, txt_r) = header.split_left(34.0, 10.0);
            let pill = Rect::new(mark_r.x, mark_r.y + 4.0, 34.0, 34.0);
            self.canvas.fill_rounded_rect(pill, 8.0, c.accent);
            self.canvas.draw_text(brand_mark, pill, TextStyle::Title, TextAlign::Center, true, c.accent_fg);

            let (t1, t2) = txt_r.split_top(20.0, 2.0);
            self.canvas.draw_text(brand_title, t1, TextStyle::Heading, TextAlign::Left, true, c.text_primary);
            self.canvas.draw_text(brand_sub, t2, TextStyle::Caption, TextAlign::Left, true, c.text_muted);
        }

        self.divider_h(r.x + pad, r.right() - pad, r.y + 66.0);

        // Navigation items
        let mut y = r.y + 78.0;
        let item_h = 36.0;
        for (i, item) in items.iter().enumerate() {
            let ir = Rect::new(r.x + pad, y, r.w - 2.0 * pad, item_h);
            let is_sel = *selected == i;
            let hovered = self.is_hovered(ir);

            if is_sel {
                self.canvas.fill_rounded_rect(ir, self.theme.radius.md, c.bg_surface);
                self.canvas.stroke_rounded_rect(ir, self.theme.radius.md, 1.0, c.border);
                // Crisp Torii vermilion active rail indicator
                let indicator = Rect::new(ir.x + 2.0, ir.y + 8.0, 3.0, ir.h - 16.0);
                self.canvas.fill_rounded_rect(indicator, 2.0, c.accent);
            } else if hovered {
                self.canvas.fill_rounded_rect(ir, self.theme.radius.md, c.bg_hover);
            }

            let fg = if is_sel { c.text_primary } else { c.text_secondary };
            let glyph_col = if is_sel { c.accent } else { c.text_muted };

            if compact {
                self.canvas.draw_text(item.glyph, ir, TextStyle::Heading, TextAlign::Center, true, glyph_col);
            } else {
                let g_r = Rect::new(ir.x + 12.0, ir.y, 20.0, ir.h);
                self.canvas.draw_text(item.glyph, g_r, TextStyle::BodyStrong, TextAlign::Center, true, glyph_col);
                let l_r = Rect::new(ir.x + 36.0, ir.y, ir.w - 64.0, ir.h);
                self.canvas.draw_text(
                    item.label,
                    l_r,
                    if is_sel { TextStyle::BodyStrong } else { TextStyle::Body },
                    TextAlign::Left,
                    true,
                    fg,
                );
                if let Some(badge) = item.badge {
                    let b_r = Rect::new(ir.right() - 34.0, ir.y + 9.0, 26.0, 18.0);
                    self.canvas.fill_rounded_rect(b_r, 9.0, c.bg_subtle);
                    self.canvas.draw_text(badge, b_r, TextStyle::Caption, TextAlign::Center, true, c.text_muted);
                }
            }

            if self.clicked(ir) {
                *selected = i;
            }
            y += item_h + 4.0;
        }

        // Subtle bottom footer
        if !compact && !footer_text.is_empty() {
            let foot = Rect::new(r.x + pad, r.bottom() - 34.0, r.w - 2.0 * pad, 24.0);
            self.divider_h(r.x + pad, r.right() - pad, r.bottom() - 40.0);
            self.canvas.draw_text(footer_text, foot, TextStyle::Caption, TextAlign::Left, true, c.text_muted);
        }
    }

    /// Clean elevated surface card with crisp 1dp border.
    pub fn card<F: FnOnce(&mut Ui<'_>, Rect)>(&mut self, r: Rect, draw_inner: F) {
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.lg, c.bg_surface);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.lg, 1.0, c.border);
        let inner = r.inset(self.theme.space.lg);
        draw_inner(self, inner);
    }

    pub fn section_header(&self, r: Rect, title: &str, subtitle: &str) {
        let (top, bot) = r.split_top(22.0, 2.0);
        self.canvas.draw_text(title, top, TextStyle::Title, TextAlign::Left, true, self.theme.colors.text_primary);
        if !subtitle.is_empty() {
            self.canvas.draw_text(subtitle, bot, TextStyle::Caption, TextAlign::Left, true, self.theme.colors.text_secondary);
        }
    }

    pub fn metric_tile(&self, r: Rect, label: &str, value: &str, detail: &str, tone: Tone) {
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.lg, c.bg_surface);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.lg, 1.0, c.border);

        // Subtle left festival accent bar
        let accent_bar = Rect::new(r.x + 1.0, r.y + 14.0, 3.0, (r.h - 28.0).max(8.0));
        self.canvas.fill_rounded_rect(accent_bar, 2.0, self.tone_color(tone));

        let inner = r.inset_xy(16.0, 12.0);
        let (l_r, rest) = inner.split_top(16.0, 4.0);
        let (v_r, d_r) = rest.split_top(30.0, 4.0);
        self.canvas.draw_text(label, l_r, TextStyle::Caption, TextAlign::Left, true, c.text_secondary);
        self.canvas.draw_text(value, v_r, TextStyle::Display, TextAlign::Left, true, c.text_primary);
        self.canvas.draw_text(detail, d_r, TextStyle::Caption, TextAlign::Left, true, self.tone_color(tone));
    }

    pub fn button(&self, r: Rect, label: &str, variant: ButtonVariant) -> bool {
        let c = self.theme.colors;
        let hovered = self.is_hovered(r);
        let pressed = hovered && self.input.mouse_down;

        let (bg, border, fg) = match variant {
            ButtonVariant::Primary => (
                if pressed { c.accent.with_alpha(0.85) } else if hovered { c.accent_hover } else { c.accent },
                c.accent,
                c.accent_fg,
            ),
            ButtonVariant::Secondary => (
                if pressed { c.bg_active } else if hovered { c.bg_hover } else { c.bg_subtle },
                if hovered { c.border_strong } else { c.border },
                c.text_primary,
            ),
            ButtonVariant::Subtle => (
                if pressed { c.bg_active } else if hovered { c.bg_hover } else { Color::rgba(0, 0, 0, 0) },
                Color::rgba(0, 0, 0, 0),
                if hovered { c.text_primary } else { c.text_secondary },
            ),
            ButtonVariant::Danger => (
                if pressed { c.danger.with_alpha(0.8) } else if hovered { c.danger } else { c.danger.with_alpha(0.16) },
                c.danger.with_alpha(0.6),
                if hovered { Color::hex(0xFFFFFF) } else { c.danger },
            ),
        };

        if bg.a > 0.0 {
            self.canvas.fill_rounded_rect(r, self.theme.radius.md, bg);
        }
        if border.a > 0.0 {
            self.canvas.stroke_rounded_rect(r, self.theme.radius.md, 1.0, border);
        }
        self.canvas.draw_text(label, r, TextStyle::BodyStrong, TextAlign::Center, true, fg);
        self.clicked(r)
    }

    pub fn badge(&self, r: Rect, text: &str, tone: Tone) {
        let col = self.tone_color(tone);
        self.canvas.fill_rounded_rect(r, self.theme.radius.pill, col.with_alpha(0.16));
        self.canvas.stroke_rounded_rect(r, self.theme.radius.pill, 1.0, col.with_alpha(0.35));
        self.canvas.draw_text(text, r, TextStyle::Caption, TextAlign::Center, true, col);
    }

    pub fn segmented_control(&self, r: Rect, labels: &[&str], selected: &mut usize) -> bool {
        if labels.is_empty() {
            return false;
        }
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.md, c.bg_subtle);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.md, 1.0, c.border);

        let inner = r.inset(3.0);
        let slots = inner.hsplit_equal(labels.len(), 3.0);
        let mut changed = false;
        for (i, (&lbl, &sr)) in labels.iter().zip(slots.iter()).enumerate() {
            let is_sel = *selected == i;
            let hov = self.is_hovered(sr);
            if is_sel {
                self.canvas.fill_rounded_rect(sr, self.theme.radius.sm, c.bg_surface);
                self.canvas.stroke_rounded_rect(sr, self.theme.radius.sm, 1.0, c.border_strong);
            } else if hov {
                self.canvas.fill_rounded_rect(sr, self.theme.radius.sm, c.bg_hover);
            }
            let col = if is_sel { c.text_primary } else { c.text_secondary };
            self.canvas.draw_text(
                lbl,
                sr,
                if is_sel { TextStyle::BodyStrong } else { TextStyle::Caption },
                TextAlign::Center,
                true,
                col,
            );
            if self.clicked(sr) && *selected != i {
                *selected = i;
                changed = true;
            }
        }
        changed
    }

    pub fn toggle_row(&self, r: Rect, title: &str, subtitle: &str, value: &mut bool) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        if hov {
            self.canvas.fill_rounded_rect(r, self.theme.radius.md, c.bg_hover.with_alpha(0.55));
        }

        let inner = r.inset_xy(8.0, 6.0);
        let (text_r, switch_box) = inner.split_right(44.0, 12.0);
        if subtitle.is_empty() {
            self.canvas.draw_text(title, text_r, TextStyle::BodyStrong, TextAlign::Left, true, c.text_primary);
        } else {
            let (t1, t2) = text_r.split_top(18.0, 2.0);
            self.canvas.draw_text(title, t1, TextStyle::BodyStrong, TextAlign::Left, true, c.text_primary);
            self.canvas.draw_text(subtitle, t2, TextStyle::Caption, TextAlign::Left, true, c.text_secondary);
        }

        let sw = Rect::new(switch_box.x, switch_box.y + (switch_box.h - 22.0) * 0.5, 42.0, 22.0);
        let track_col = if *value { c.accent } else { c.bg_subtle };
        let border_col = if *value { c.accent } else { c.border_strong };
        self.canvas.fill_rounded_rect(sw, 11.0, track_col);
        self.canvas.stroke_rounded_rect(sw, 11.0, 1.0, border_col);

        let knob_cx = if *value { sw.right() - 11.0 } else { sw.x + 11.0 };
        let knob_col = if *value { c.accent_fg } else { c.text_secondary };
        self.canvas.fill_circle(knob_cx, sw.y + 11.0, 7.5, knob_col);

        if self.clicked(r) {
            *value = !*value;
            true
        } else {
            false
        }
    }

    pub fn progress_bar(&self, r: Rect, fraction: f32, tone: Tone) {
        let f = fraction.clamp(0.0, 1.0);
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.pill, c.bg_subtle);
        if f > 0.005 {
            let fill = Rect::new(r.x, r.y, (r.w * f).max(r.h), r.h);
            self.canvas.fill_rounded_rect(fill, self.theme.radius.pill, self.tone_color(tone));
        }
    }

    pub fn slider(&mut self, id: u64, r: Rect, label: &str, value: &mut f32) -> bool {
        let c = self.theme.colors;
        let (hdr, track_area) = r.split_top(18.0, 6.0);
        let (lbl_r, val_r) = hdr.split_right(54.0, 8.0);
        self.canvas.draw_text(label, lbl_r, TextStyle::Body, TextAlign::Left, true, c.text_primary);
        let pct = format!("{}%", (*value * 100.0).round() as i32);
        self.canvas.draw_text(&pct, val_r, TextStyle::Mono, TextAlign::Right, true, c.accent_secondary);

        let track = Rect::new(track_area.x, track_area.y + (track_area.h - 6.0) * 0.5, track_area.w, 6.0);
        self.progress_bar(track, *value, Tone::Accent);

        let knob_x = track.x + track.w * value.clamp(0.0, 1.0);
        let knob_y = track.y + 3.0;
        let hit = Rect::new(track_area.x - 6.0, track_area.y - 4.0, track_area.w + 12.0, track_area.h + 8.0);

        if self.input.mouse_just_pressed && self.is_hovered(hit) {
            *self.active_slider_id = Some(id);
        }
        if !self.input.mouse_down && *self.active_slider_id == Some(id) {
            *self.active_slider_id = None;
        }

        let mut changed = false;
        if *self.active_slider_id == Some(id) && track.w > 1.0 {
            let next = ((self.input.mouse_x - track.x) / track.w).clamp(0.0, 1.0);
            if (next - *value).abs() > 0.001 {
                *value = next;
                changed = true;
            }
        }

        let active = *self.active_slider_id == Some(id) || self.is_hovered(hit);
        self.canvas.fill_circle(knob_x, knob_y, if active { 8.0 } else { 6.5 }, c.text_primary);
        self.canvas.fill_circle(knob_x, knob_y, 3.5, c.accent);
        changed
    }

    pub fn banner(&self, r: Rect, title: &str, body: &str, tone: Tone) {
        let col = self.tone_color(tone);
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.md, col.with_alpha(0.11));
        self.canvas.stroke_rounded_rect(r, self.theme.radius.md, 1.0, col.with_alpha(0.35));
        let strip = Rect::new(r.x + 1.0, r.y + 8.0, 3.0, (r.h - 16.0).max(8.0));
        self.canvas.fill_rounded_rect(strip, 2.0, col);

        let inner = Rect::new(r.x + 14.0, r.y + 8.0, (r.w - 24.0).max(0.0), (r.h - 16.0).max(0.0));
        let (t1, t2) = inner.split_top(18.0, 2.0);
        self.canvas.draw_text(title, t1, TextStyle::BodyStrong, TextAlign::Left, true, col);
        self.canvas.draw_text(body, t2, TextStyle::Caption, TextAlign::Left, true, c.text_secondary);
    }

    /// Clean native data table with header row, hover highlights, and row selection.
    pub fn data_table(
        &self,
        r: Rect,
        columns: &[(&str, f32)],
        rows: &[Vec<String>],
        selected_row: &mut Option<usize>,
    ) {
        let c = self.theme.colors;
        self.canvas.fill_rounded_rect(r, self.theme.radius.lg, c.bg_surface);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.lg, 1.0, c.border);

        let hdr_h = 34.0;
        let row_h = 34.0;
        let hdr = Rect::new(r.x + 1.0, r.y + 1.0, r.w - 2.0, hdr_h);
        self.canvas.fill_rounded_rect(hdr, self.theme.radius.md, c.bg_subtle);
        self.divider_h(r.x, r.right(), r.y + hdr_h);

        let total_weight: f32 = columns.iter().map(|(_, w)| *w).sum::<f32>().max(1.0);
        let usable_w = (r.w - 24.0).max(0.0);

        let mut cx = r.x + 12.0;
        for &(title, weight) in columns {
            let cw = usable_w * (weight / total_weight);
            self.canvas.draw_text(
                title,
                Rect::new(cx, r.y, cw - 8.0, hdr_h),
                TextStyle::Caption,
                TextAlign::Left,
                true,
                c.text_muted,
            );
            cx += cw;
        }

        let mut ry = r.y + hdr_h + 2.0;
        for (idx, row) in rows.iter().enumerate() {
            if ry + row_h > r.bottom() - 4.0 {
                break;
            }
            let rr = Rect::new(r.x + 4.0, ry, r.w - 8.0, row_h);
            let is_sel = *selected_row == Some(idx);
            let hov = self.is_hovered(rr);

            if is_sel {
                self.canvas.fill_rounded_rect(rr, self.theme.radius.sm, c.accent.with_alpha(0.16));
                self.canvas.stroke_rounded_rect(rr, self.theme.radius.sm, 1.0, c.accent.with_alpha(0.45));
            } else if hov {
                self.canvas.fill_rounded_rect(rr, self.theme.radius.sm, c.bg_hover);
            }

            let mut x = r.x + 12.0;
            for (col_i, &(_, weight)) in columns.iter().enumerate() {
                let cw = usable_w * (weight / total_weight);
                let val = row.get(col_i).map(String::as_str).unwrap_or("");
                let (style, col) = if col_i == 0 {
                    (TextStyle::BodyStrong, c.text_primary)
                } else if col_i == 1 {
                    (TextStyle::Mono, c.accent_secondary)
                } else {
                    (TextStyle::Body, c.text_secondary)
                };
                self.canvas.draw_text(
                    val,
                    Rect::new(x, ry, cw - 8.0, row_h),
                    style,
                    TextAlign::Left,
                    true,
                    col,
                );
                x += cw;
            }

            if self.clicked(rr) {
                *selected_row = Some(idx);
            }
            ry += row_h + 2.0;
        }
    }
}
