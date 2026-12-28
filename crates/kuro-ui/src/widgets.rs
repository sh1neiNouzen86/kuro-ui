use crate::canvas::{Canvas, TextAlign, TextStyle};
use crate::layout::Rect;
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
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

/// Zero-slop Zed / WinUI / Muji desktop UI primitive context over Direct2D + DirectWrite.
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

    pub fn hairline_h(&self, x1: f32, x2: f32, y: f32) {
        self.canvas.draw_line(x1, y, x2, y, 1.0, self.theme.colors.border);
    }

    pub fn hairline_v(&self, x: f32, y1: f32, y2: f32) {
        self.canvas.draw_line(x, y1, x, y2, 1.0, self.theme.colors.border);
    }

    /// Zed / WinUI Photos flat top tab & command strip (38dp tall, 1px bottom hairline, zero bloat).
    pub fn top_bar(
        &self,
        r: Rect,
        brand: &str,
        tabs: &[&str],
        active_tab: &mut usize,
        right_pill: &str,
    ) -> bool {
        let c = self.theme.colors;
        self.canvas.fill_rect(r, c.bg_sidebar);
        self.hairline_h(r.x, r.right(), r.bottom() - 0.5);

        // Brand seal (minimal square + name)
        let seal = Rect::new(r.x + 12.0, r.y + (r.h - 20.0) * 0.5, 20.0, 20.0);
        self.canvas.fill_rounded_rect(seal, 4.0, c.accent);
        self.canvas.draw_text("祭", seal, TextStyle::Caption, TextAlign::Center, true, c.accent_fg);

        let brand_r = Rect::new(seal.right() + 8.0, r.y, 92.0, r.h);
        self.canvas.draw_text(brand, brand_r, TextStyle::Heading, TextAlign::Left, true, c.text_primary);
        self.hairline_v(brand_r.right() + 4.0, r.y + 9.0, r.bottom() - 9.0);

        // Flat underline tabs (Zed / WinUI style)
        let mut tx = brand_r.right() + 14.0;
        for (i, &label) in tabs.iter().enumerate() {
            let tw = (label.len() as f32 * 7.6 + 24.0).max(66.0);
            let tr = Rect::new(tx, r.y, tw, r.h);
            let is_sel = *active_tab == i;
            let hov = self.is_hovered(tr);

            if hov && !is_sel {
                self.canvas.fill_rect(Rect::new(tr.x, tr.y + 5.0, tr.w, tr.h - 10.0), c.bg_hover);
            }
            self.canvas.draw_text(
                label,
                tr,
                if is_sel { TextStyle::BodyStrong } else { TextStyle::Body },
                TextAlign::Center,
                true,
                if is_sel { c.text_primary } else { c.text_secondary },
            );
            if is_sel {
                // Crisp 2px bottom indicator
                self.canvas.fill_rect(Rect::new(tr.x + 8.0, r.bottom() - 2.0, tr.w - 16.0, 2.0), c.accent);
            }
            if self.clicked(tr) {
                *active_tab = i;
            }
            tx += tw + 2.0;
        }

        // Right-aligned quiet theme/action pill
        let pill_w = (right_pill.len() as f32 * 6.8 + 26.0).max(96.0);
        let pill_r = Rect::new(r.right() - pill_w - 12.0, r.y + (r.h - 24.0) * 0.5, pill_w, 24.0);
        let hov = self.is_hovered(pill_r);
        self.canvas.fill_rounded_rect(
            pill_r,
            self.theme.radius.md,
            if hov { c.bg_hover } else { c.bg_subtle },
        );
        self.canvas.stroke_rounded_rect(pill_r, self.theme.radius.md, 1.0, c.border);
        self.canvas.draw_text(right_pill, pill_r, TextStyle::Caption, TextAlign::Center, true, c.text_secondary);
        self.clicked(pill_r)
    }

    /// Slim 24dp bottom status bar (Zed / Ghostty / WinUI style).
    pub fn status_bar(&self, r: Rect, left_text: &str, right_text: &str, active_tone: Tone) {
        let c = self.theme.colors;
        self.canvas.fill_rect(r, c.bg_sidebar);
        self.hairline_h(r.x, r.right(), r.y + 0.5);

        self.canvas.fill_circle(r.x + 14.0, r.y + r.h * 0.5, 3.5, self.tone_color(active_tone));
        let (l_r, r_r) = Rect::new(r.x + 24.0, r.y, (r.w - 36.0).max(0.0), r.h).split_right(260.0, 8.0);
        self.canvas.draw_text(left_text, l_r, TextStyle::Caption, TextAlign::Left, true, c.text_secondary);
        self.canvas.draw_text(right_text, r_r, TextStyle::Mono, TextAlign::Right, true, c.text_muted);
    }

    /// Flat list item row for Master pane (28dp height, quiet highlight, right count).
    pub fn list_row(&self, r: Rect, label: &str, meta: &str, selected: bool, dot: Option<Tone>) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);

        if selected {
            self.canvas.fill_rounded_rect(r, self.theme.radius.sm, c.bg_active);
            self.canvas.fill_rect(Rect::new(r.x, r.y + 6.0, 2.0, r.h - 12.0), c.accent);
        } else if hov {
            self.canvas.fill_rounded_rect(r, self.theme.radius.sm, c.bg_hover);
        }

        let mut x = r.x + 10.0;
        if let Some(t) = dot {
            self.canvas.fill_circle(x + 3.0, r.y + r.h * 0.5, 3.0, self.tone_color(t));
            x += 12.0;
        }
        let meta_w = if meta.is_empty() { 0.0 } else { 42.0 };
        let lbl_r = Rect::new(x, r.y, (r.right() - x - meta_w - 8.0).max(0.0), r.h);
        self.canvas.draw_text(
            label,
            lbl_r,
            if selected { TextStyle::BodyStrong } else { TextStyle::Body },
            TextAlign::Left,
            true,
            if selected { c.text_primary } else { c.text_secondary },
        );
        if !meta.is_empty() {
            let m_r = Rect::new(r.right() - meta_w - 8.0, r.y, meta_w, r.h);
            self.canvas.draw_text(meta, m_r, TextStyle::Mono, TextAlign::Right, true, c.text_muted);
        }
        self.clicked(r)
    }

    /// Quiet uppercase section label inside a pane (11px muted tracking).
    pub fn pane_label(&self, r: Rect, text: &str) {
        self.canvas.draw_text(text, r, TextStyle::Caption, TextAlign::Left, true, self.theme.colors.text_muted);
    }

    /// Tactile physical keycap chip (like macOS Settings / Raycast / Linear).
    pub fn keycap(&self, x: f32, y: f32, label: &str) -> f32 {
        let c = self.theme.colors;
        let w = (label.len() as f32 * 7.2 + 12.0).max(22.0);
        let h = 21.0;
        let r = Rect::new(x, y, w, h);
        // Subtle 1px bottom bevel + clean flat top
        self.canvas.fill_rounded_rect(Rect::new(r.x, r.y + 1.0, r.w, r.h), self.theme.radius.sm, c.border_strong);
        self.canvas.fill_rounded_rect(r, self.theme.radius.sm, c.bg_subtle);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.sm, 1.0, c.border);
        self.canvas.draw_text(label, r, TextStyle::Mono, TextAlign::Center, true, c.text_primary);
        w
    }

    /// Renders a key chord like `["Cmd", "Shift", "4"]` as tactile keycaps and returns total width.
    pub fn key_chord(&self, x: f32, y: f32, keys: &[&str]) -> f32 {
        let mut cx = x;
        for (i, &k) in keys.iter().enumerate() {
            cx += self.keycap(cx, y, k);
            if i + 1 < keys.len() {
                cx += 4.0;
            }
        }
        cx - x
    }

    /// Clean WinUI / macOS System Settings property row (hairline bottom, label left, value/control right).
    pub fn prop_toggle_row(&self, r: Rect, title: &str, subtitle: &str, value: &mut bool) -> bool {
        let c = self.theme.colors;
        if self.is_hovered(r) {
            self.canvas.fill_rect(r, c.bg_hover.with_alpha(0.45));
        }
        self.hairline_h(r.x, r.right(), r.bottom() - 0.5);

        let inner = r.inset_xy(14.0, 6.0);
        let (left, right) = inner.split_right(38.0, 12.0);
        if subtitle.is_empty() {
            self.canvas.draw_text(title, left, TextStyle::Body, TextAlign::Left, true, c.text_primary);
        } else {
            let (t1, t2) = left.split_top(17.0, 1.0);
            self.canvas.draw_text(title, t1, TextStyle::Body, TextAlign::Left, true, c.text_primary);
            self.canvas.draw_text(subtitle, t2, TextStyle::Caption, TextAlign::Left, true, c.text_muted);
        }

        // Restrained WinUI/macOS compact switch (34x18 — NOT giant bright orange!)
        let sw = Rect::new(right.x, right.y + (right.h - 18.0) * 0.5, 34.0, 18.0);
        let track = if *value { c.accent } else { c.bg_subtle };
        let border = if *value { c.accent } else { c.border_strong };
        self.canvas.fill_rounded_rect(sw, 9.0, track);
        self.canvas.stroke_rounded_rect(sw, 9.0, 1.0, border);
        let knob_x = if *value { sw.right() - 9.0 } else { sw.x + 9.0 };
        self.canvas.fill_circle(knob_x, sw.y + 9.0, 6.0, if *value { c.accent_fg } else { c.text_secondary });

        if self.clicked(r) {
            *value = !*value;
            true
        } else {
            false
        }
    }

    pub fn prop_kv_row(&self, r: Rect, key: &str, value: &str) {
        let c = self.theme.colors;
        self.hairline_h(r.x, r.right(), r.bottom() - 0.5);
        let inner = r.inset_xy(14.0, 4.0);
        let (l, rv) = inner.split_right(inner.w * 0.55, 8.0);
        self.canvas.draw_text(key, l, TextStyle::Body, TextAlign::Left, true, c.text_secondary);
        self.canvas.draw_text(value, rv, TextStyle::Mono, TextAlign::Right, true, c.text_primary);
    }

    pub fn button(&self, r: Rect, label: &str, variant: ButtonVariant) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;

        let (bg, border, fg) = match variant {
            ButtonVariant::Primary => (
                if down { c.accent.with_alpha(0.85) } else if hov { c.accent_hover } else { c.accent },
                c.accent,
                c.accent_fg,
            ),
            ButtonVariant::Secondary => (
                if down { c.bg_active } else if hov { c.bg_hover } else { c.bg_subtle },
                if hov { c.border_strong } else { c.border },
                c.text_primary,
            ),
            ButtonVariant::Ghost => (
                if down { c.bg_active } else if hov { c.bg_hover } else { Color::rgba(0, 0, 0, 0) },
                Color::rgba(0, 0, 0, 0),
                if hov { c.text_primary } else { c.text_secondary },
            ),
            ButtonVariant::Danger => (
                if hov { c.danger } else { c.bg_subtle },
                c.danger.with_alpha(0.5),
                if hov { Color::hex(0xFFFFFF) } else { c.danger },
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

    /// Tactile hardware deck pad tile (for akko-deck & macro pad apps!).
    pub fn deck_pad(&self, r: Rect, index: &str, label: &str, hotkey: &str, active: bool) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let bg = if active {
            c.bg_active
        } else if hov {
            c.bg_hover
        } else {
            c.bg_surface
        };
        let border = if active {
            c.accent
        } else if hov {
            c.border_strong
        } else {
            c.border
        };

        self.canvas.fill_rounded_rect(r, self.theme.radius.md, bg);
        self.canvas.stroke_rounded_rect(r, self.theme.radius.md, if active { 1.5 } else { 1.0 }, border);

        let inner = r.inset_xy(10.0, 8.0);
        let (top, rest) = inner.split_top(16.0, 4.0);
        let (mid, bot) = rest.split_bottom(18.0, 4.0);
        self.canvas.draw_text(index, top, TextStyle::Mono, TextAlign::Left, true, if active { c.accent } else { c.text_muted });
        self.canvas.draw_text(label, mid, TextStyle::BodyStrong, TextAlign::Left, true, c.text_primary);
        self.canvas.draw_text(hotkey, bot, TextStyle::Mono, TextAlign::Left, true, c.text_secondary);
        self.clicked(r)
    }
}
