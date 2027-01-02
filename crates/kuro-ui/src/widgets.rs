use crate::canvas::{Canvas, IconKind, TextAlign, TextStyle};
use crate::layout::{Breakpoint, Rect};
use crate::theme::{BackdropEffect, ChromeStyle, Color, Theme};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub mouse_inside: bool,
    pub mouse_down: bool,
    pub mouse_just_pressed: bool,
    pub mouse_just_released: bool,
    pub wheel_delta: f32,
    pub shift_down: bool,
    pub ctrl_down: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowCommand {
    None,
    Minimize,
    ToggleMaximize,
    Close,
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

#[derive(Debug, Clone, Copy)]
pub struct NavItem<'a> {
    pub label: &'a str,
    pub icon: IconKind,
}

/// Result of rendering the theme-adaptive application shell.
#[derive(Debug, Clone, Copy)]
pub struct ShellLayout {
    /// Main client content rect (right of NavigationView in Fluent mode, below top bar in TopTabStrip mode).
    pub content: Rect,
    /// Slim status bar rect along the bottom of the content region.
    pub status_bar: Rect,
    /// True if the user clicked the quick theme cycle trigger in the chrome.
    pub theme_cycled: bool,
}

/// Stable FNV-1a 64-bit ID helper for smooth animation keys.
pub fn anim_id(key: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in key.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Adaptive desktop UI context over Direct2D + DirectWrite with Win10 Fluent Acrylic, Reveal, and Motion.
pub struct Ui<'a> {
    pub canvas: &'a Canvas,
    pub theme: Theme,
    pub input: InputState,
    pub dt: f32,
    pub active_slider_id: &'a mut Option<u64>,
    pub anims: &'a mut HashMap<u64, f32>,
    pub needs_anim_frame: &'a mut bool,
    pub titlebar_interactive: &'a mut Vec<Rect>,
    pub window_cmd: &'a mut WindowCommand,
}

/// Whether this platform needs kuro-ui to draw its own client-side window caption buttons
/// (Minimize / Maximize / Close) and integrated borderless titlebar strip.
/// - Windows: always true (custom borderless Win32 chrome).
/// - Linux/macOS: false by default so compositor/WM window bars (Hyprland/hyprbars, Sway,
///   GNOME, KDE, macOS) never get duplicated; opt in via `KURO_UI_CSD=1`.
pub fn uses_client_window_controls() -> bool {
    #[cfg(target_os = "windows")]
    {
        true
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("KURO_UI_CSD").ok().as_deref() == Some("1")
    }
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
        self.input.mouse_inside && r.contains(self.input.mouse_x, self.input.mouse_y)
    }

    pub fn clicked(&self, r: Rect) -> bool {
        self.input.mouse_just_released && self.is_hovered(r)
    }

    /// Registers an interactive rect inside the integrated titlebar so WM_NCHITTEST keeps it clickable.
    pub fn reserve_titlebar_hit(&mut self, r: Rect) {
        self.titlebar_interactive.push(r);
    }

    /// Frame-rate-independent exponential Fluent motion damper. Automatically drives the 60fps timer
    /// only while moving and stops at 0% idle CPU once settled.
    pub fn animate_speed(&mut self, id: u64, target: f32, speed: f32) -> f32 {
        let cur = *self.anims.entry(id).or_insert(target);
        let diff = target - cur;
        if diff.abs() < 0.0025 {
            self.anims.insert(id, target);
            return target;
        }
        let factor = 1.0 - (-speed.max(1.0) * self.dt).exp();
        let next = cur + diff * factor;
        self.anims.insert(id, next);
        *self.needs_anim_frame = true;
        next
    }

    pub fn animate(&mut self, id: u64, target: f32) -> f32 {
        let speed = self.theme.effects.motion_speed;
        self.animate_speed(id, target, speed)
    }

    /// Resets an animated value immediately (e.g., to trigger an entrance slide when switching pages).
    pub fn set_anim(&mut self, id: u64, value: f32) {
        self.anims.insert(id, value);
        *self.needs_anim_frame = true;
    }

    pub fn hairline_h(&self, x1: f32, x2: f32, y: f32) {
        self.canvas
            .draw_line(x1, y, x2, y, 1.0, self.theme.colors.border);
    }

    pub fn hairline_v(&self, x: f32, y1: f32, y2: f32) {
        self.canvas
            .draw_line(x, y1, x, y2, 1.0, self.theme.colors.border);
    }

    /// Paints an Acrylic / PaperGrain / Flat navigation or sidebar material pane.
    pub fn fill_material_pane(&self, r: Rect) {
        let c = self.theme.colors;
        let fx = self.theme.effects;
        match fx.backdrop {
            BackdropEffect::Acrylic => {
                // Translucent tint over real DWM GPU Gaussian blur
                self.canvas
                    .fill_rect(r, c.bg_sidebar.with_alpha(fx.acrylic_tint_opacity));
                // Subtle Fluent luminosity gradient (gentle top rim sheen)
                let sheen = if self.theme.is_dark {
                    Color::rgba(255, 255, 255, 11)
                } else {
                    Color::rgba(255, 255, 255, 58)
                };
                self.canvas
                    .fill_linear_gradient_v(r, sheen, Color::rgba(255, 255, 255, 0));
                // Authentic fine Acrylic monochrome noise grain
                self.canvas.fill_noise_overlay(r, fx.noise_opacity);
            }
            BackdropEffect::PaperGrain => {
                self.canvas.fill_rect(r, c.bg_sidebar);
                self.canvas.fill_noise_overlay(r, fx.noise_opacity);
            }
            BackdropEffect::Flat => {
                self.canvas.fill_rect(r, c.bg_sidebar);
            }
        }
    }

    /// Paints the opaque primary content canvas (so Acrylic never reduces text legibility).
    pub fn fill_content_canvas(&self, r: Rect) {
        self.canvas.fill_rect(r, self.theme.colors.bg_canvas);
        if self.theme.effects.backdrop == BackdropEffect::PaperGrain {
            self.canvas
                .fill_noise_overlay(r, self.theme.effects.noise_opacity * 0.7);
        }
    }

    /// Applies authentic Windows 10 Fluent Reveal Highlight:
    /// 1) Proximity Reveal Border (illuminates 1px border of nearby controls around cursor)
    /// 2) Hover Reveal Spotlight (radial light cone following cursor inside hovered control)
    pub fn apply_reveal(&self, r: Rect, radius: f32, hovered: bool, pressed: bool) {
        let fx = self.theme.effects;
        if !fx.reveal_highlight || !self.input.mouse_inside {
            return;
        }
        let light = if self.theme.is_dark {
            Color::rgb(255, 255, 255)
        } else {
            Color::rgb(0, 0, 0)
        };

        if hovered {
            let fill_a = if pressed {
                fx.reveal_fill_alpha * 1.45
            } else {
                fx.reveal_fill_alpha
            };
            self.canvas.fill_reveal_spotlight(
                r,
                radius,
                self.input.mouse_x,
                self.input.mouse_y,
                fx.reveal_fill_radius,
                light.with_alpha(fill_a),
            );
        }

        let border_a = if pressed {
            (fx.reveal_border_alpha * 1.35).min(0.85)
        } else {
            fx.reveal_border_alpha
        };
        self.canvas.stroke_reveal_border(
            r,
            radius,
            1.0,
            self.input.mouse_x,
            self.input.mouse_y,
            fx.reveal_border_radius,
            light.with_alpha(border_a),
        );
    }

    /// Native Windows 10 seamless caption buttons (Minimize, Maximize/Restore, Close).
    /// No-op on platforms where the OS/compositor provides window controls unless `KURO_UI_CSD=1`.
    pub fn window_caption_buttons(&mut self, titlebar: Rect, is_maximized: bool) {
        if !uses_client_window_controls() {
            return;
        }
        let c = self.theme.colors;
        let btn_w = 46.0;
        let btn_h = titlebar.h;
        let close_r = Rect::new(titlebar.right() - btn_w, titlebar.y, btn_w, btn_h);
        let max_r = Rect::new(close_r.x - btn_w, titlebar.y, btn_w, btn_h);
        let min_r = Rect::new(max_r.x - btn_w, titlebar.y, btn_w, btn_h);

        self.reserve_titlebar_hit(min_r);
        self.reserve_titlebar_hit(max_r);
        self.reserve_titlebar_hit(close_r);

        let buttons = [
            (min_r, IconKind::Minimize, anim_id("cap_min"), false, WindowCommand::Minimize),
            (
                max_r,
                if is_maximized { IconKind::Restore } else { IconKind::Maximize },
                anim_id("cap_max"),
                false,
                WindowCommand::ToggleMaximize,
            ),
            (close_r, IconKind::Close, anim_id("cap_close"), true, WindowCommand::Close),
        ];

        for (r, icon, aid, is_close, cmd) in buttons {
            let hov = self.is_hovered(r);
            let t = self.animate_speed(aid, if hov { 1.0 } else { 0.0 }, 24.0);
            if t > 0.01 {
                let bg = if is_close {
                    Color::hex(0xE81123).with_alpha(t)
                } else if self.theme.is_dark {
                    Color::rgba(255, 255, 255, (28.0 * t) as u8)
                } else {
                    Color::rgba(0, 0, 0, (20.0 * t) as u8)
                };
                self.canvas.fill_rect(r, bg);
            }
            let fg = if is_close && t > 0.4 {
                Color::hex(0xFFFFFF)
            } else {
                c.text_primary.lerp(c.text_secondary, 1.0 - t)
            };
            self.canvas.draw_icon(icon, r, fg);
            if self.clicked(r) {
                *self.window_cmd = cmd;
            }
        }
    }

    /// Theme-adaptive application shell:
    /// - `ChromeStyle::FluentNavView` (Win10 Fluent Dark/Light/System): Full-height collapsible Acrylic
    ///   NavigationView extending into the integrated 32px titlebar, gliding 3px accent indicator, Reveal Highlight!
    /// - `ChromeStyle::TopTabStrip` (Omatsuri Sumi/Washi, Zed Dark): Integrated frameless top tab bar + flat canvas!
    pub fn app_shell(
        &mut self,
        viewport: Rect,
        brand: &str,
        nav_items: &[NavItem<'_>],
        active_nav: &mut usize,
        nav_expanded: &mut bool,
        theme_label: &str,
        bp: Breakpoint,
        is_maximized: bool,
        is_focused: bool,
    ) -> ShellLayout {
        let lay = self.theme.layout;
        let c = self.theme.colors;
        let mut theme_cycled = false;

        match lay.chrome {
            ChromeStyle::FluentNavView => {
                // Smoothly animated NavigationView width (auto-collapses on Compact breakpoint)
                let want_open = *nav_expanded && bp != Breakpoint::Compact;
                let target_w = if want_open {
                    lay.nav_width_expanded
                } else {
                    lay.nav_width_compact
                };
                let nav_w = self.animate(anim_id("fluent_nav_w"), target_w);
                let expand_alpha = ((nav_w - lay.nav_width_compact)
                    / (lay.nav_width_expanded - lay.nav_width_compact).max(1.0))
                .clamp(0.0, 1.0);

                let nav_rect = Rect::new(viewport.x, viewport.y, nav_w, viewport.h);
                let right_rect = Rect::new(
                    viewport.x + nav_w,
                    viewport.y,
                    (viewport.w - nav_w).max(0.0),
                    viewport.h,
                );

                // 1. Acrylic left pane (full height from y=0 to bottom) + solid right canvas
                self.fill_material_pane(nav_rect);
                self.fill_content_canvas(right_rect);
                self.hairline_v(nav_rect.right() - 0.5, nav_rect.y, nav_rect.bottom());

                let client_chrome = uses_client_window_controls();
                let title_color = if is_focused {
                    c.text_primary
                } else {
                    c.text_muted
                };

                let list_top = if client_chrome {
                    // Windows borderless: integrated 32px titlebar + caption buttons + hamburger below
                    let titlebar = Rect::new(viewport.x, viewport.y, viewport.w, lay.titlebar_height);
                    if expand_alpha > 0.15 {
                        self.canvas.draw_text(
                            brand,
                            Rect::new(
                                nav_rect.x + 16.0,
                                titlebar.y,
                                (nav_w - 24.0).max(0.0),
                                titlebar.h,
                            ),
                            TextStyle::Caption,
                            TextAlign::Left,
                            true,
                            title_color.with_alpha(expand_alpha),
                        );
                    } else {
                        let b = Rect::new(nav_rect.x + 17.0, titlebar.y + 9.0, 14.0, 14.0);
                        self.canvas.fill_rounded_rect(b, 2.0, c.accent);
                    }
                    self.window_caption_buttons(titlebar, is_maximized);

                    let ham_r = Rect::new(nav_rect.x + 4.0, titlebar.bottom() + 4.0, 40.0, 38.0);
                    let ham_hov = self.is_hovered(ham_r);
                    let ham_down = ham_hov && self.input.mouse_down;
                    if ham_hov {
                        self.canvas.fill_rounded_rect(
                            ham_r,
                            self.theme.radius.sm,
                            c.bg_hover.with_alpha(0.55),
                        );
                    }
                    self.apply_reveal(ham_r, self.theme.radius.sm, ham_hov, ham_down);
                    self.canvas.draw_icon(IconKind::Hamburger, ham_r, c.text_primary);
                    if self.clicked(ham_r) {
                        *nav_expanded = !*nav_expanded;
                    }
                    ham_r.bottom() + 8.0
                } else {
                    // Linux / compositor-managed chrome: no duplicate window buttons, no wasted
                    // empty top strip — clean compact sidebar header with hamburger + brand inline!
                    let ham_r = Rect::new(nav_rect.x + 4.0, nav_rect.y + 8.0, 40.0, 36.0);
                    let ham_hov = self.is_hovered(ham_r);
                    let ham_down = ham_hov && self.input.mouse_down;
                    if ham_hov {
                        self.canvas.fill_rounded_rect(
                            ham_r,
                            self.theme.radius.sm,
                            c.bg_hover.with_alpha(0.55),
                        );
                    }
                    self.apply_reveal(ham_r, self.theme.radius.sm, ham_hov, ham_down);
                    self.canvas.draw_icon(IconKind::Hamburger, ham_r, c.text_primary);
                    if self.clicked(ham_r) {
                        *nav_expanded = !*nav_expanded;
                    }
                    if expand_alpha > 0.12 {
                        self.canvas.draw_text(
                            brand,
                            Rect::new(
                                ham_r.right() + 4.0,
                                ham_r.y,
                                (nav_rect.right() - ham_r.right() - 12.0).max(0.0),
                                ham_r.h,
                            ),
                            TextStyle::Heading,
                            TextAlign::Left,
                            true,
                            title_color.with_alpha(expand_alpha),
                        );
                    }
                    self.hairline_h(
                        nav_rect.x + 10.0,
                        nav_rect.right() - 10.0,
                        ham_r.bottom() + 6.0,
                    );
                    ham_r.bottom() + 14.0
                };

                // 4. Nav Destinations + Gliding 3px Fluent Vertical Accent Indicator
                let item_h = lay.row_height;
                let item_gap = 2.0;

                // Animated vertical position of the active 3px pill!
                let target_pill_y = list_top + (*active_nav as f32) * (item_h + item_gap) + 8.0;
                let pill_y = self.animate_speed(anim_id("fluent_nav_pill_y"), target_pill_y, 20.0);

                for (i, item) in nav_items.iter().enumerate() {
                    let iy = list_top + (i as f32) * (item_h + item_gap);
                    let r = Rect::new(nav_rect.x + 4.0, iy, (nav_rect.w - 8.0).max(0.0), item_h);
                    let sel = *active_nav == i;
                    let hov = self.is_hovered(r);
                    let down = hov && self.input.mouse_down;
                    let hov_t = self.animate_speed(
                        anim_id(&format!("nav_hov_{}", i)),
                        if sel || hov { 1.0 } else { 0.0 },
                        20.0,
                    );

                    if sel {
                        self.canvas.fill_rounded_rect(
                            r,
                            self.theme.radius.sm,
                            c.bg_active.with_alpha(0.65),
                        );
                    } else if hov_t > 0.01 {
                        self.canvas.fill_rounded_rect(
                            r,
                            self.theme.radius.sm,
                            c.bg_hover.with_alpha(0.50 * hov_t),
                        );
                    }

                    // Win10 Reveal Highlight across ALL nav rows!
                    self.apply_reveal(r, self.theme.radius.sm, hov, down);

                    // Icon (always centered in the 40dp left rail slot!)
                    let icon_r = Rect::new(r.x, r.y, 40.0, r.h);
                    let fg = if sel {
                        c.text_primary
                    } else if hov {
                        c.text_primary
                    } else {
                        c.text_secondary
                    };
                    self.canvas.draw_icon(item.icon, icon_r, fg);

                    // Label fades cleanly as the pane expands/collapses
                    if expand_alpha > 0.08 {
                        let lbl_r = Rect::new(
                            r.x + 44.0,
                            r.y,
                            (r.w - 52.0).max(0.0),
                            r.h,
                        );
                        self.canvas.draw_text(
                            item.label,
                            lbl_r,
                            if sel { TextStyle::BodyStrong } else { TextStyle::Body },
                            TextAlign::Left,
                            true,
                            fg.with_alpha(expand_alpha),
                        );
                    }

                    if self.clicked(r) && *active_nav != i {
                        *active_nav = i;
                        // Trigger Win10 Entrance Drill-In slide on page switch!
                        self.set_anim(anim_id("page_entrance"), 0.0);
                    }
                }

                // Draw the gliding 3px Win10 Fluent accent bar on top
                self.canvas.fill_rounded_rect(
                    Rect::new(nav_rect.x + 4.0, pill_y, 3.0, item_h - 16.0),
                    1.5,
                    c.accent,
                );

                // 5. Bottom-pinned Theme Switcher Footer inside the Acrylic Pane
                let foot_r = Rect::new(
                    nav_rect.x + 4.0,
                    nav_rect.bottom() - item_h - 8.0,
                    (nav_rect.w - 8.0).max(0.0),
                    item_h,
                );
                self.hairline_h(nav_rect.x + 10.0, nav_rect.right() - 10.0, foot_r.y - 4.0);
                let f_hov = self.is_hovered(foot_r);
                let f_down = f_hov && self.input.mouse_down;
                if f_hov {
                    self.canvas
                        .fill_rounded_rect(foot_r, self.theme.radius.sm, c.bg_hover.with_alpha(0.55));
                }
                self.apply_reveal(foot_r, self.theme.radius.sm, f_hov, f_down);
                self.canvas
                    .draw_icon(IconKind::Sparkle, Rect::new(foot_r.x, foot_r.y, 40.0, foot_r.h), c.accent);
                if expand_alpha > 0.1 {
                    self.canvas.draw_text(
                        theme_label,
                        Rect::new(foot_r.x + 44.0, foot_r.y, (foot_r.w - 52.0).max(0.0), foot_r.h),
                        TextStyle::Caption,
                        TextAlign::Left,
                        true,
                        c.text_secondary.with_alpha(expand_alpha),
                    );
                }
                if self.clicked(foot_r) {
                    theme_cycled = true;
                }

                // Split right canvas into [optional titlebar strip | main workspace | slim status bar]
                let right_body = if client_chrome {
                    let (right_title, body) = right_rect.split_top(lay.titlebar_height, 0.0);
                    self.hairline_h(right_title.x, right_title.right(), right_title.bottom() - 0.5);
                    body
                } else {
                    right_rect
                };
                let (content, status_bar) = right_body.split_bottom(lay.status_bar_height, 0.0);

                // Outer 1px subtle window frame border (only on borderless client-chrome platforms!)
                if client_chrome && !is_maximized {
                    let frame_border = if is_focused {
                        c.accent.with_alpha(0.45)
                    } else {
                        c.border_strong.with_alpha(0.55)
                    };
                    self.canvas.stroke_rounded_rect(viewport, 0.0, 1.0, frame_border);
                }

                ShellLayout {
                    content,
                    status_bar,
                    theme_cycled,
                }
            }

            ChromeStyle::TopTabStrip => {
                // Opaque editorial / pro-tool top tab chrome (Omatsuri Sumi/Washi & Zed Dark)
                self.fill_content_canvas(viewport);
                let bar_h = lay.titlebar_height + 6.0;
                let (top_r, rest) = viewport.split_top(bar_h, 0.0);
                let (content, status_bar) = rest.split_bottom(lay.status_bar_height, 0.0);

                self.fill_material_pane(top_r);
                self.hairline_h(top_r.x, top_r.right(), top_r.bottom() - 0.5);

                // Brand seal + title
                let seal = Rect::new(top_r.x + 12.0, top_r.y + (top_r.h - 20.0) * 0.5, 20.0, 20.0);
                self.canvas.fill_rounded_rect(seal, 4.0, c.accent);
                self.canvas.draw_text("祭", seal, TextStyle::Caption, TextAlign::Center, true, c.accent_fg);
                let brand_w = (brand.len() as f32 * 7.8 + 10.0).max(88.0);
                let brand_r = Rect::new(seal.right() + 8.0, top_r.y, brand_w, top_r.h);
                self.canvas.draw_text(brand, brand_r, TextStyle::Heading, TextAlign::Left, true, c.text_primary);
                self.hairline_v(brand_r.right() + 4.0, top_r.y + 9.0, top_r.bottom() - 9.0);

                // Flat underline tabs (registered as clickable inside titlebar!)
                let mut tx = brand_r.right() + 14.0;
                for (i, item) in nav_items.iter().enumerate() {
                    let tw = (item.label.len() as f32 * 7.6 + 26.0).max(68.0);
                    let tr = Rect::new(tx, top_r.y, tw, top_r.h);
                    self.reserve_titlebar_hit(tr);
                    let sel = *active_nav == i;
                    let hov = self.is_hovered(tr);
                    if hov && !sel {
                        self.canvas.fill_rect(Rect::new(tr.x, tr.y + 5.0, tr.w, tr.h - 10.0), c.bg_hover);
                    }
                    self.canvas.draw_text(
                        item.label,
                        tr,
                        if sel { TextStyle::BodyStrong } else { TextStyle::Body },
                        TextAlign::Center,
                        true,
                        if sel { c.text_primary } else { c.text_secondary },
                    );
                    if sel {
                        self.canvas.fill_rect(Rect::new(tr.x + 8.0, top_r.bottom() - 2.0, tr.w - 16.0, 2.0), c.accent);
                    }
                    if self.clicked(tr) && *active_nav != i {
                        *active_nav = i;
                        self.set_anim(anim_id("page_entrance"), 0.0);
                    }
                    tx += tw + 2.0;
                }

                // Right theme pill (flush right when compositor owns window controls; left of caption buttons on Windows)
                let client_chrome = uses_client_window_controls();
                let cap_total = if client_chrome { 46.0 * 3.0 } else { 0.0 };
                let pill_w = (theme_label.len() as f32 * 6.6 + 24.0).max(108.0);
                let pill_r = Rect::new(
                    top_r.right() - cap_total - pill_w - 10.0,
                    top_r.y + (top_r.h - 24.0) * 0.5,
                    pill_w,
                    24.0,
                );
                self.reserve_titlebar_hit(pill_r);
                let p_hov = self.is_hovered(pill_r);
                self.canvas.fill_rounded_rect(
                    pill_r,
                    self.theme.radius.md,
                    if p_hov { c.bg_hover } else { c.bg_subtle },
                );
                self.canvas.stroke_rounded_rect(pill_r, self.theme.radius.md, 1.0, c.border);
                self.canvas.draw_text(theme_label, pill_r, TextStyle::Caption, TextAlign::Center, true, c.text_secondary);
                if self.clicked(pill_r) {
                    theme_cycled = true;
                }

                if client_chrome {
                    self.window_caption_buttons(
                        Rect::new(top_r.x, top_r.y, top_r.w, lay.titlebar_height),
                        is_maximized,
                    );
                }

                if client_chrome && !is_maximized {
                    self.canvas.stroke_rounded_rect(viewport, 0.0, 1.0, c.border_strong.with_alpha(0.7));
                }

                ShellLayout {
                    content,
                    status_bar,
                    theme_cycled,
                }
            }
        }
    }

    /// Computes the current Fluent Entrance vertical offset (slides smoothly from `entrance_offset` -> `0`).
    pub fn page_entrance_offset(&mut self) -> f32 {
        let p = self.animate_speed(anim_id("page_entrance"), 1.0, self.theme.effects.motion_speed);
        (1.0 - p) * self.theme.effects.entrance_offset
    }

    /// Slim bottom status bar.
    pub fn status_bar(&self, r: Rect, left_text: &str, right_text: &str, active_tone: Tone) {
        let c = self.theme.colors;
        self.canvas.fill_rect(r, c.bg_surface);
        self.hairline_h(r.x, r.right(), r.y + 0.5);

        self.canvas
            .fill_circle(r.x + 14.0, r.y + r.h * 0.5, 3.5, self.tone_color(active_tone));
        let (l_r, r_r) =
            Rect::new(r.x + 24.0, r.y, (r.w - 36.0).max(0.0), r.h).split_right(300.0, 8.0);
        self.canvas
            .draw_text(left_text, l_r, TextStyle::Caption, TextAlign::Left, true, c.text_secondary);
        self.canvas
            .draw_text(right_text, r_r, TextStyle::Mono, TextAlign::Right, true, c.text_muted);
    }

    /// Flat / Fluent list item row with optional Reveal Highlight & smooth hover.
    pub fn list_row(
        &mut self,
        r: Rect,
        label: &str,
        meta: &str,
        selected: bool,
        dot: Option<Tone>,
    ) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;

        if selected {
            self.canvas.fill_rounded_rect(r, self.theme.radius.sm, c.bg_active);
            self.canvas
                .fill_rounded_rect(Rect::new(r.x, r.y + 7.0, 3.0, r.h - 14.0), 1.5, c.accent);
        } else if hov {
            self.canvas
                .fill_rounded_rect(r, self.theme.radius.sm, c.bg_hover.with_alpha(0.65));
        }
        self.apply_reveal(r, self.theme.radius.sm, hov, down);

        let mut x = r.x + 12.0;
        if let Some(t) = dot {
            self.canvas
                .fill_circle(x + 3.0, r.y + r.h * 0.5, 3.0, self.tone_color(t));
            x += 12.0;
        }
        let meta_w = if meta.is_empty() { 0.0 } else { 44.0 };
        let lbl_r = Rect::new(x, r.y, (r.right() - x - meta_w - 8.0).max(0.0), r.h);
        self.canvas.draw_text(
            label,
            lbl_r,
            if selected { TextStyle::BodyStrong } else { TextStyle::BodySingleLine },
            TextAlign::Left,
            true,
            if selected { c.text_primary } else { c.text_secondary },
        );
        if !meta.is_empty() {
            let m_r = Rect::new(r.right() - meta_w - 8.0, r.y, meta_w, r.h);
            self.canvas
                .draw_text(meta, m_r, TextStyle::Mono, TextAlign::Right, true, c.text_muted);
        }
        self.clicked(r)
    }

    pub fn pane_label(&self, r: Rect, text: &str) {
        self.canvas.draw_text(
            text,
            r,
            TextStyle::Caption,
            TextAlign::Left,
            true,
            self.theme.colors.text_muted,
        );
    }

    /// Tactile physical keycap chip.
    pub fn keycap(&self, x: f32, y: f32, label: &str) -> f32 {
        let c = self.theme.colors;
        let w = (label.len() as f32 * 7.2 + 12.0).max(22.0);
        let h = 21.0;
        let r = Rect::new(x, y, w, h);
        self.canvas.fill_rounded_rect(
            Rect::new(r.x, r.y + 1.0, r.w, r.h),
            self.theme.radius.sm,
            c.border_strong.with_alpha(0.7),
        );
        self.canvas.fill_rounded_rect(r, self.theme.radius.sm, c.bg_subtle);
        self.canvas
            .stroke_rounded_rect(r, self.theme.radius.sm, 1.0, c.border);
        self.canvas
            .draw_text(label, r, TextStyle::Mono, TextAlign::Center, true, c.text_primary);
        w
    }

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

    /// Authentic Win10 Fluent ToggleSwitch row (animated 40x20 pill + Reveal border on hover!).
    pub fn prop_toggle_row(
        &mut self,
        r: Rect,
        title: &str,
        subtitle: &str,
        value: &mut bool,
    ) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;
        if hov {
            self.canvas.fill_rect(r, c.bg_hover.with_alpha(0.38));
        }
        self.apply_reveal(r, 0.0, hov, down);
        self.hairline_h(r.x, r.right(), r.bottom() - 0.5);

        let inner = r.inset_xy(14.0, 6.0);
        let (left, right) = inner.split_right(44.0, 12.0);
        if subtitle.is_empty() {
            self.canvas
                .draw_text(title, left, TextStyle::Body, TextAlign::Left, true, c.text_primary);
        } else {
            let (t1, t2) = left.split_top(17.0, 1.0);
            self.canvas
                .draw_text(title, t1, TextStyle::Body, TextAlign::Left, true, c.text_primary);
            self.canvas
                .draw_text(subtitle, t2, TextStyle::Caption, TextAlign::Left, true, c.text_muted);
        }

        // Smooth animated Fluent ToggleSwitch (40x20 pill)
        let t = self.animate_speed(anim_id(title), if *value { 1.0 } else { 0.0 }, 20.0);
        let sw = Rect::new(right.x + 2.0, right.y + (right.h - 20.0) * 0.5, 40.0, 20.0);

        let off_fill = Color::rgba(0, 0, 0, 0);
        let track_fill = off_fill.lerp(c.accent, t);
        let border_col = c.border_strong.lerp(c.accent, t);
        if track_fill.a > 0.01 {
            self.canvas.fill_rounded_rect(sw, 10.0, track_fill);
        }
        self.canvas.stroke_rounded_rect(sw, 10.0, 1.5, border_col);

        let knob_x = (sw.x + 10.0) + t * (sw.w - 20.0);
        let knob_col = c.text_secondary.lerp(c.accent_fg, t);
        self.canvas.fill_circle(knob_x, sw.y + 10.0, 5.2, knob_col);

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
        let (l, rv) = inner.split_right(inner.w * 0.52, 8.0);
        self.canvas
            .draw_text(key, l, TextStyle::BodySingleLine, TextAlign::Left, true, c.text_secondary);
        self.canvas
            .draw_text(value, rv, TextStyle::Mono, TextAlign::Right, true, c.text_primary);
    }

    /// Fluent / Adaptive Button with Proximity Reveal Border & Hover Spotlight.
    pub fn button(&mut self, r: Rect, label: &str, variant: ButtonVariant) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;

        let (bg, border, fg) = match variant {
            ButtonVariant::Primary => (
                if down {
                    c.accent.darken(0.14)
                } else if hov {
                    c.accent_hover
                } else {
                    c.accent
                },
                c.accent,
                c.accent_fg,
            ),
            ButtonVariant::Secondary => (
                if down {
                    c.bg_active
                } else if hov {
                    c.bg_hover
                } else {
                    c.bg_subtle
                },
                if hov { c.border_strong } else { c.border },
                c.text_primary,
            ),
            ButtonVariant::Ghost => (
                if down {
                    c.bg_active
                } else if hov {
                    c.bg_hover
                } else {
                    Color::rgba(0, 0, 0, 0)
                },
                Color::rgba(0, 0, 0, 0),
                if hov { c.text_primary } else { c.text_secondary },
            ),
            ButtonVariant::Danger => (
                if hov { c.danger } else { c.bg_subtle },
                c.danger.with_alpha(0.55),
                if hov { Color::hex(0xFFFFFF) } else { c.danger },
            ),
        };

        let draw_r = if down { r.inset(0.5) } else { r };
        if bg.a > 0.0 {
            self.canvas.fill_rounded_rect(draw_r, self.theme.radius.sm, bg);
        }
        if border.a > 0.0 {
            self.canvas
                .stroke_rounded_rect(draw_r, self.theme.radius.sm, 1.0, border);
        }
        self.apply_reveal(draw_r, self.theme.radius.sm, hov, down);
        self.canvas
            .draw_text(label, draw_r, TextStyle::BodyStrong, TextAlign::Center, true, fg);
        self.clicked(r)
    }

    /// Tactile hardware deck pad tile — full Win10 Proximity Reveal Grid + Depth Shadow!
    pub fn deck_pad(
        &mut self,
        r: Rect,
        index: &str,
        label: &str,
        hotkey: &str,
        active: bool,
    ) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;
        let draw_r = if down { r.inset(1.0) } else { r };

        if self.theme.effects.depth_shadows && (active || hov) {
            self.canvas
                .draw_soft_shadow(draw_r, self.theme.radius.md, self.theme.is_dark);
        }

        let bg = if active {
            c.bg_active
        } else if hov {
            c.bg_hover
        } else {
            c.bg_surface
        };
        let border = if active {
            c.accent
        } else {
            c.border
        };

        self.canvas.fill_rounded_rect(draw_r, self.theme.radius.md, bg);
        self.canvas.stroke_rounded_rect(
            draw_r,
            self.theme.radius.md,
            if active { 1.5 } else { 1.0 },
            border,
        );
        // Proximity Reveal illuminates borders of neighboring deck pads simultaneously!
        self.apply_reveal(draw_r, self.theme.radius.md, hov, down);

        let inner = draw_r.inset_xy(12.0, 10.0);
        let (top, rest) = inner.split_top(16.0, 4.0);
        let (mid, bot) = rest.split_bottom(18.0, 4.0);
        self.canvas.draw_text(
            index,
            top,
            TextStyle::Mono,
            TextAlign::Left,
            true,
            if active { c.accent } else { c.text_muted },
        );
        self.canvas
            .draw_text(label, mid, TextStyle::BodyStrong, TextAlign::Left, true, c.text_primary);
        self.canvas
            .draw_text(hotkey, bot, TextStyle::Mono, TextAlign::Left, true, c.text_secondary);
        self.clicked(r)
    }

    /// Fluent SearchBox with Reveal border, magnifier icon, clear button, and active focus bar.
    pub fn search_box(
        &mut self,
        r: Rect,
        query: &mut String,
        placeholder: &str,
        focused: bool,
    ) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;

        let bg = if focused {
            c.bg_canvas
        } else if hov {
            c.bg_hover
        } else {
            c.bg_subtle
        };
        self.canvas.fill_rounded_rect(r, self.theme.radius.sm, bg);
        self.canvas.stroke_rounded_rect(
            r,
            self.theme.radius.sm,
            1.0,
            if focused { c.accent } else { c.border_strong },
        );
        if focused {
            self.canvas.fill_rect(
                Rect::new(r.x + 1.0, r.bottom() - 2.0, (r.w - 2.0).max(0.0), 2.0),
                c.accent,
            );
        }
        self.apply_reveal(r, self.theme.radius.sm, hov, down);

        let icon_r = Rect::new(r.x + 4.0, r.y, 28.0, r.h);
        self.canvas
            .draw_icon(IconKind::Search, icon_r, if focused { c.accent } else { c.text_muted });

        let has_q = !query.is_empty();
        let clear_w = if has_q { 28.0 } else { 0.0 };
        let text_r = Rect::new(
            icon_r.right(),
            r.y,
            (r.w - 34.0 - clear_w).max(0.0),
            r.h,
        );
        if has_q {
            let shown = if focused {
                format!("{}|", query)
            } else {
                query.clone()
            };
            self.canvas.draw_text(
                &shown,
                text_r,
                TextStyle::BodySingleLine,
                TextAlign::Left,
                true,
                c.text_primary,
            );
        } else {
            let ph = if focused {
                format!("| {}", placeholder)
            } else {
                placeholder.to_string()
            };
            self.canvas.draw_text(
                &ph,
                text_r,
                TextStyle::BodySingleLine,
                TextAlign::Left,
                true,
                c.text_muted,
            );
        }

        let mut cleared = false;
        if has_q {
            let clr_r = Rect::new(r.right() - clear_w, r.y, clear_w, r.h);
            let chov = self.is_hovered(clr_r);
            self.canvas.draw_icon(
                IconKind::Close,
                clr_r,
                if chov { c.text_primary } else { c.text_muted },
            );
            if self.clicked(clr_r) {
                query.clear();
                cleared = true;
            }
        }
        cleared || self.clicked(r)
    }

    /// Quiet filter chip with Fluent Reveal border.
    pub fn filter_chip(&mut self, r: Rect, label: &str, active: bool) -> bool {
        let c = self.theme.colors;
        let hov = self.is_hovered(r);
        let down = hov && self.input.mouse_down;
        let bg = if active {
            c.accent
        } else if hov {
            c.bg_hover
        } else {
            c.bg_subtle
        };
        let fg = if active { c.accent_fg } else { c.text_secondary };
        self.canvas.fill_rounded_rect(r, self.theme.radius.sm, bg);
        if !active {
            self.canvas
                .stroke_rounded_rect(r, self.theme.radius.sm, 1.0, c.border);
        }
        self.apply_reveal(r, self.theme.radius.sm, hov, down);
        self.canvas
            .draw_text(label, r, TextStyle::Caption, TextAlign::Center, true, fg);
        self.clicked(r)
    }

    /// Interactive vertical scrollbar thumb supporting hover, track-click, and drag.
    pub fn scrollbar(
        &mut self,
        id: u64,
        track: Rect,
        scroll: &mut f32,
        viewport_h: f32,
        content_h: f32,
    ) -> bool {
        let max_scroll = (content_h - viewport_h).max(0.0);
        if max_scroll <= 1.0 || track.h <= 16.0 {
            if *self.active_slider_id == Some(id) && !self.input.mouse_down {
                *self.active_slider_id = None;
            }
            return false;
        }
        let thumb_h = ((viewport_h / content_h) * track.h).clamp(24.0, track.h);
        let travel = (track.h - thumb_h).max(1.0);
        let mut changed = false;

        let hit = Rect::new(track.x - 4.0, track.y, track.w + 8.0, track.h);
        if self.input.mouse_just_pressed && self.is_hovered(hit) {
            *self.active_slider_id = Some(id);
        }
        if !self.input.mouse_down && *self.active_slider_id == Some(id) {
            *self.active_slider_id = None;
        }
        let dragging = *self.active_slider_id == Some(id);
        if dragging {
            let rel = ((self.input.mouse_y - track.y - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
            *scroll = rel * max_scroll;
            changed = true;
        }

        let frac = (*scroll / max_scroll).clamp(0.0, 1.0);
        let thumb_y = track.y + frac * travel;
        let hov = self.is_hovered(hit) || dragging;
        let w = if hov { track.w.max(5.0) } else { 3.5 };
        let thumb_r = Rect::new(track.right() - w, thumb_y, w, thumb_h);
        let col = if dragging {
            self.theme.colors.accent
        } else if hov {
            self.theme.colors.text_secondary.with_alpha(0.75)
        } else {
            self.theme.colors.text_muted.with_alpha(0.45)
        };
        self.canvas.fill_rounded_rect(thumb_r, w * 0.5, col);
        changed
    }

    /// Updates a smooth scroll offset from mouse wheel inside `viewport` and draws an interactive scrollbar thumb.
    pub fn apply_scroll(&mut self, id: u64, viewport: Rect, target_scroll: &mut f32, content_h: f32) -> f32 {
        let max_scroll = (content_h - viewport.h).max(0.0);
        if self.is_hovered(viewport) && self.input.wheel_delta.abs() > 0.001 {
            *target_scroll = (*target_scroll - self.input.wheel_delta * 64.0).clamp(0.0, max_scroll);
        } else {
            *target_scroll = (*target_scroll).clamp(0.0, max_scroll);
        }
        let track = Rect::new(viewport.right() - 7.0, viewport.y + 4.0, 5.0, (viewport.h - 8.0).max(0.0));
        if self.scrollbar(id ^ 0x5343_524F_4C4C, track, target_scroll, viewport.h, content_h) {
            self.anims.insert(id, *target_scroll);
            return *target_scroll;
        }
        self.animate_speed(id, *target_scroll, 22.0)
    }

    /// Multiline cursor-aware text area with real text wrapping, select-all highlight, and OS clipboard.
    pub fn text_area(
        &mut self,
        r: Rect,
        state: &mut TextAreaState,
        placeholder: &str,
        focused: bool,
    ) -> bool {
        self.text_area_styled(r, state, placeholder, focused, true)
    }

    /// Frameless multiline text area for embedding seamlessly inside an elevated composer card (no double border).
    pub fn text_area_frameless(
        &mut self,
        r: Rect,
        state: &mut TextAreaState,
        placeholder: &str,
        focused: bool,
    ) -> bool {
        self.text_area_styled(r, state, placeholder, focused, false)
    }

    fn text_area_styled(
        &mut self,
        r: Rect,
        state: &mut TextAreaState,
        placeholder: &str,
        focused: bool,
        draw_frame: bool,
    ) -> bool {
        let c = self.theme.colors;
        if draw_frame {
            let hov = self.is_hovered(r);
            let bg = if focused {
                c.bg_canvas
            } else if hov {
                c.bg_hover.with_alpha(0.55)
            } else {
                c.bg_subtle
            };
            self.canvas.fill_rounded_rect(r, self.theme.radius.md, bg);
            self.canvas.stroke_rounded_rect(
                r,
                self.theme.radius.md,
                1.0,
                if focused { c.accent } else { c.border_strong },
            );
            if focused {
                self.canvas.fill_rect(
                    Rect::new(r.x + 1.0, r.bottom() - 2.0, (r.w - 2.0).max(0.0), 2.0),
                    c.accent,
                );
            }
            self.apply_reveal(r, self.theme.radius.md, hov, hov && self.input.mouse_down);
        }

        let inner = if draw_frame {
            r.inset_xy(10.0, 8.0)
        } else {
            r.inset_xy(4.0, 4.0)
        };
        self.canvas.push_clip(inner);
        let lh = self.canvas.line_height(TextStyle::BodySingleLine);

        if state.text.is_empty() {
            if focused {
                self.canvas.fill_rect(
                    Rect::new(inner.x, inner.y + 1.0, 1.5, lh - 2.0),
                    c.accent,
                );
            }
            self.canvas.draw_text(
                placeholder,
                Rect::new(inner.x + 4.0, inner.y, (inner.w - 4.0).max(0.0), lh),
                TextStyle::BodySingleLine,
                TextAlign::Left,
                true,
                c.text_muted,
            );
        } else {
            let max_w = (inner.w - 4.0).max(24.0);
            let lines = self
                .canvas
                .layout_wrapped_lines(&state.text, TextStyle::BodySingleLine, max_w);

            // Locate cursor (line index, byte offset in that line) by walking wrapped lines
            let cur_byte = state.cursor.min(state.text.len());
            let mut cursor_line = lines.len().saturating_sub(1);
            let mut cursor_col_text = lines.last().map(|s| s.as_str()).unwrap_or("");
            let mut consumed = 0usize;
            for (li, line) in lines.iter().enumerate() {
                let start = consumed;
                let end = (start + line.len()).min(state.text.len());
                if cur_byte >= start && cur_byte <= end {
                    cursor_line = li;
                    let rel = cur_byte - start;
                    cursor_col_text = if line.is_char_boundary(rel) {
                        &line[..rel]
                    } else {
                        line.as_str()
                    };
                    break;
                }
                consumed = end;
                if consumed < state.text.len() && state.text.as_bytes()[consumed] == b'\n' {
                    consumed += 1;
                } else {
                    while consumed < state.text.len() && state.text.as_bytes()[consumed] == b' ' {
                        if cur_byte <= consumed {
                            break;
                        }
                        consumed += 1;
                    }
                }
            }

            let total_h = (lines.len() as f32) * lh;
            let cursor_y = (cursor_line as f32) * lh;
            if cursor_y < state.scroll_y {
                state.scroll_y = cursor_y;
            } else if cursor_y + lh > state.scroll_y + inner.h {
                state.scroll_y = (cursor_y + lh - inner.h).max(0.0);
            }
            state.scroll_y = state.scroll_y.clamp(0.0, (total_h - inner.h).max(0.0));

            let has_sel_all = state.is_all_selected();
            for (li, line) in lines.iter().enumerate() {
                let y = inner.y + (li as f32) * lh - state.scroll_y;
                if y + lh < inner.y || y > inner.bottom() {
                    continue;
                }
                if has_sel_all && !line.is_empty() {
                    let (lw, _) = self.canvas.measure_text(line, TextStyle::BodySingleLine);
                    self.canvas.fill_rounded_rect(
                        Rect::new(inner.x, y + 1.0, lw.min(inner.w), lh - 2.0),
                        2.0,
                        c.accent.with_alpha(0.28),
                    );
                }
                self.canvas.draw_text(
                    line,
                    Rect::new(inner.x, y, inner.w, lh),
                    TextStyle::BodySingleLine,
                    TextAlign::Left,
                    true,
                    c.text_primary,
                );
            }

            if focused {
                let (cx, _) = self
                    .canvas
                    .measure_text(cursor_col_text, TextStyle::BodySingleLine);
                let cy = inner.y + (cursor_line as f32) * lh - state.scroll_y;
                self.canvas.fill_rect(
                    Rect::new((inner.x + cx).min(inner.right() - 2.0), cy + 1.0, 1.5, lh - 2.0),
                    c.accent,
                );
            }
        }
        self.canvas.pop_clip();
        self.clicked(r)
    }
}

/// Outcome of handling a key event in `TextAreaState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAreaAction {
    None,
    Changed,
    Submit,
}

/// Editable multiline text state with UTF-8 cursor, select-all, and OS clipboard support.
#[derive(Debug, Clone, Default)]
pub struct TextAreaState {
    pub text: String,
    pub cursor: usize,
    pub select_all: bool,
    pub scroll_y: f32,
}

impl TextAreaState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
        self.select_all = false;
        self.scroll_y = 0.0;
    }

    pub fn set_text(&mut self, s: impl Into<String>) {
        self.text = s.into();
        self.cursor = self.text.len();
        self.select_all = false;
        self.scroll_y = 0.0;
    }

    pub fn is_all_selected(&self) -> bool {
        self.select_all && !self.text.is_empty()
    }

    fn clamp_cursor(&mut self) {
        let mut c = self.cursor.min(self.text.len());
        while c > 0 && !self.text.is_char_boundary(c) {
            c -= 1;
        }
        self.cursor = c;
    }

    fn prev_char_boundary(&self, pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        let mut p = pos.min(self.text.len()) - 1;
        while p > 0 && !self.text.is_char_boundary(p) {
            p -= 1;
        }
        p
    }

    fn next_char_boundary(&self, pos: usize) -> usize {
        if pos >= self.text.len() {
            return self.text.len();
        }
        let mut p = pos + 1;
        while p < self.text.len() && !self.text.is_char_boundary(p) {
            p += 1;
        }
        p
    }

    pub fn insert_char(&mut self, ch: char) {
        if ch.is_control() && ch != '\n' {
            return;
        }
        if self.select_all {
            self.text.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        self.clamp_cursor();
        self.text.insert(self.cursor, ch);
        self.cursor += ch.len_utf8();
    }

    pub fn insert_str(&mut self, s: &str) {
        let cleaned = s.replace("\r\n", "\n").replace('\r', "\n");
        if cleaned.is_empty() {
            return;
        }
        if self.select_all {
            self.text.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        self.clamp_cursor();
        self.text.insert_str(self.cursor, &cleaned);
        self.cursor += cleaned.len();
    }

    /// Processes a key event (`vk` + `KeyMods`).
    /// Enter submits; Shift+Enter inserts a newline; Ctrl+A/C/X/V/U/K work with OS clipboard.
    pub fn handle_key(&mut self, vk: u32, mods: crate::app::KeyMods) -> TextAreaAction {
        self.clamp_cursor();
        if mods.ctrl {
            match vk {
                0x41 => {
                    // Ctrl+A
                    if !self.text.is_empty() {
                        self.select_all = true;
                        self.cursor = self.text.len();
                    }
                    return TextAreaAction::None;
                }
                0x43 => {
                    // Ctrl+C
                    if !self.text.is_empty() {
                        crate::clipboard::set_text(&self.text);
                    }
                    return TextAreaAction::None;
                }
                0x58 => {
                    // Ctrl+X
                    if !self.text.is_empty() {
                        crate::clipboard::set_text(&self.text);
                        self.clear();
                        return TextAreaAction::Changed;
                    }
                    return TextAreaAction::None;
                }
                0x56 => {
                    // Ctrl+V
                    if let Some(clip) = crate::clipboard::get_text() {
                        self.insert_str(&clip);
                        return TextAreaAction::Changed;
                    }
                    return TextAreaAction::None;
                }
                0x55 => {
                    // Ctrl+U clear before cursor
                    if self.cursor > 0 {
                        self.text.drain(..self.cursor);
                        self.cursor = 0;
                        self.select_all = false;
                        return TextAreaAction::Changed;
                    }
                    return TextAreaAction::None;
                }
                0x4B => {
                    // Ctrl+K clear after cursor
                    if self.cursor < self.text.len() {
                        self.text.truncate(self.cursor);
                        self.select_all = false;
                        return TextAreaAction::Changed;
                    }
                    return TextAreaAction::None;
                }
                _ => return TextAreaAction::None,
            }
        }

        match vk {
            0x0D => {
                // Enter
                if mods.shift {
                    self.insert_char('\n');
                    TextAreaAction::Changed
                } else {
                    self.select_all = false;
                    TextAreaAction::Submit
                }
            }
            0x08 => {
                // Backspace
                if self.select_all {
                    self.clear();
                    return TextAreaAction::Changed;
                }
                if self.cursor > 0 {
                    let prev = self.prev_char_boundary(self.cursor);
                    self.text.drain(prev..self.cursor);
                    self.cursor = prev;
                    return TextAreaAction::Changed;
                }
                TextAreaAction::None
            }
            0x2E => {
                // Delete
                if self.select_all {
                    self.clear();
                    return TextAreaAction::Changed;
                }
                if self.cursor < self.text.len() {
                    let next = self.next_char_boundary(self.cursor);
                    self.text.drain(self.cursor..next);
                    return TextAreaAction::Changed;
                }
                TextAreaAction::None
            }
            0x25 => {
                // Left
                self.select_all = false;
                self.cursor = self.prev_char_boundary(self.cursor);
                TextAreaAction::None
            }
            0x27 => {
                // Right
                self.select_all = false;
                self.cursor = self.next_char_boundary(self.cursor);
                TextAreaAction::None
            }
            0x24 => {
                // Home
                self.select_all = false;
                self.cursor = 0;
                TextAreaAction::None
            }
            0x23 => {
                // End
                self.select_all = false;
                self.cursor = self.text.len();
                TextAreaAction::None
            }
            _ => TextAreaAction::None,
        }
    }
}
