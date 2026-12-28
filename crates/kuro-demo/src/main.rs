#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kuro_ui::{
    detect_os_accent_color, run, BackdropEffect, Breakpoint, ButtonVariant, ChromeStyle, FrameInfo,
    IconKind, KuroApp, NavItem, Rect, TextAlign, TextStyle, Theme, ThemePreset, Tone, Ui,
};

struct ProfileEntry {
    name: &'static str,
    target: &'static str,
    count: &'static str,
    passthrough: bool,
    bindings: &'static [(&'static [&'static str], &'static [&'static str], &'static str)],
}

const PROFILES: &[ProfileEntry] = &[
    ProfileEntry {
        name: "Games & Anti-Cheat",
        target: "*-Win64-Shipping.exe",
        count: "bypass",
        passthrough: true,
        bindings: &[],
    },
    ProfileEntry {
        name: "File Explorer -> Finder",
        target: "CabinetWClass",
        count: "15",
        passthrough: false,
        bindings: &[
            (&["Cmd", "Up"], &["Alt", "Up"], "Parent directory"),
            (&["Cmd", "Down"], &["Enter"], "Open item"),
            (&["Cmd", "Bksp"], &["Delete"], "Move to Recycle Bin"),
            (&["Cmd", "I"], &["Alt", "Enter"], "Get Info / Properties"),
            (&["Cmd", "["], &["Alt", "Left"], "Back"),
            (&["Cmd", "]"], &["Alt", "Right"], "Forward"),
            (&["Cmd", "D"], &["Ctrl", "C", "V"], "Duplicate item"),
        ],
    },
    ProfileEntry {
        name: "WezTerm -> Ghostty",
        target: "wezterm-gui.exe",
        count: "23",
        passthrough: false,
        bindings: &[
            (&["Cmd", "D"], &["Alt", "\\"], "Split pane right"),
            (&["Cmd", "Shift", "D"], &["Alt", "-"], "Split pane down"),
            (&["Cmd", "K"], &["Ctrl", "L"], "Clear terminal"),
            (&["Cmd", "Enter"], &["Alt", "Z"], "Toggle pane zoom"),
            (&["Cmd", "1..9"], &["Alt", "1..9"], "Switch tab directly"),
            (&["Opt", "H/J/K/L"], &["Alt", "H/J/K/L"], "Focus adjacent pane"),
        ],
    },
    ProfileEntry {
        name: "Browsers (Zen / Brave)",
        target: "zen|firefox|brave|chrome",
        count: "19",
        passthrough: false,
        bindings: &[
            (&["Cmd", "C"], &["Ctrl", "C"], "Copy"),
            (&["Cmd", "V"], &["Ctrl", "V"], "Paste"),
            (&["Cmd", "L"], &["Ctrl", "L"], "Focus address bar"),
            (&["Cmd", "["], &["Alt", "Left"], "History back"),
            (&["Cmd", "]"], &["Alt", "Right"], "History forward"),
            (&["Cmd", "Opt", "I"], &["Ctrl", "Shift", "I"], "DevTools"),
            (&["Cmd", "Shift", "T"], &["Ctrl", "Shift", "T"], "Reopen closed tab"),
            (&["Cmd", "Y"], &["Ctrl", "H"], "History"),
        ],
    },
    ProfileEntry {
        name: "Code Editors & IDEs",
        target: "Code|Cursor|zed|devenv",
        count: "10",
        passthrough: false,
        bindings: &[
            (&["Cmd", "P"], &["Ctrl", "P"], "Quick open file"),
            (&["Cmd", "Shift", "P"], &["Ctrl", "Shift", "P"], "Command palette"),
            (&["Cmd", "Opt", "F"], &["Ctrl", "H"], "Find and replace"),
            (&["Cmd", "\\"], &["Ctrl", "\\"], "Split editor"),
            (&["Cmd", "["], &["Ctrl", "["], "Outdent line"),
            (&["Cmd", "]"], &["Ctrl", "]"], "Indent line"),
        ],
    },
    ProfileEntry {
        name: "Global macOS Core",
        target: "(All Windows)",
        count: "63",
        passthrough: false,
        bindings: &[
            (&["Cmd", "Tab"], &["Alt", "Tab"], "Held app switcher"),
            (&["Cmd", "`"], &["Cycle"], "Same-app window cycle"),
            (&["Cmd", "Q"], &["Alt", "F4"], "Quit application"),
            (&["Cmd", "Space"], &["Win", "S"], "System search"),
            (&["Cmd", "Shift", "4"], &["Win", "Shift", "S"], "Region screenshot"),
            (&["Opt", "Left"], &["Ctrl", "Left"], "Word navigation left"),
            (&["Opt", "M"], &["Alt", "M"], "Option -> Alt chord"),
            (&["Caps"], &["Esc", "/", "Hyper"], "Tap Esc / Hold Hyper"),
        ],
    },
];

const DECK_PADS: &[(&str, &str, &str, &str)] = &[
    ("01", "Terminal", "Cmd+1", "Focus WezTerm at D:\\"),
    ("02", "Zen Browser", "Cmd+2", "Switch to browser workspace"),
    ("03", "Mute Mic", "Opt+M", "Toggle WASAPI input mute"),
    ("04", "Screenshot", "Cmd+4", "Region capture to clipboard"),
    ("05", "Split Pane", "Cmd+D", "Split active terminal right"),
    ("06", "Cycle Win", "Cmd+`", "LRU same-app window cycle"),
    ("07", "Play / Pause", "Media", "Global media transport"),
    ("08", "Lock Screen", "Ctrl+Q", "Lock Windows workstation"),
    ("09", "Theme Flip", "Ctrl+T", "Cycle Fluent / Omatsuri / Zed"),
    ("10", "Toggle Hook", "ScrLk", "Pause or resume remapping"),
    ("11", "Dev Docs", "Cmd+L", "Open project workspace"),
    ("12", "Reload", "Cmd+R", "Hot-reload TOML config"),
];

const NAV_ITEMS: &[NavItem<'static>] = &[
    NavItem {
        label: "Keymaps",
        icon: IconKind::Keymaps,
    },
    NavItem {
        label: "Akko-Deck",
        icon: IconKind::Deck,
    },
    NavItem {
        label: "Theme & Effects",
        icon: IconKind::Themes,
    },
];

struct BackboneDemo {
    active_tab: usize,
    nav_expanded: bool,
    selected_profile: usize,
    selected_pad: usize,
    theme_preset: ThemePreset,
    override_acrylic: Option<bool>,
    override_reveal: Option<bool>,
    sync_os_accent: bool,
    hook_enabled: bool,
    mac_mode: bool,
    caps_tap_esc: bool,
    game_bypass: bool,
    autostart_singleton: bool,
    status_msg: String,
}

impl Default for BackboneDemo {
    fn default() -> Self {
        Self {
            active_tab: 0,
            nav_expanded: true,
            selected_profile: 3, // Browsers
            selected_pad: 2,     // Opt+M
            theme_preset: ThemePreset::Win10FluentDark,
            override_acrylic: None,
            override_reveal: None,
            sync_os_accent: false,
            hook_enabled: true,
            mac_mode: true,
            caps_tap_esc: true,
            game_bypass: true,
            autostart_singleton: true,
            status_msg: "Win10 Fluent Acrylic + Reveal active · Ctrl+T cycles theme & layout".into(),
        }
    }
}

impl BackboneDemo {
    fn resolved_theme(&self) -> Theme {
        let mut t = Theme::resolve(self.theme_preset);
        if let Some(acr) = self.override_acrylic {
            t.effects.backdrop = if acr {
                BackdropEffect::Acrylic
            } else {
                BackdropEffect::Flat
            };
        }
        if let Some(rev) = self.override_reveal {
            t.effects.reveal_highlight = rev;
        }
        if self.sync_os_accent {
            if let Some(acc) = detect_os_accent_color() {
                t = t.with_accent(acc);
            }
        }
        t
    }

    fn render_keymaps(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo, slide_y: f32) {
        let c = ui.theme.colors;
        let lay = ui.theme.layout;
        let area = Rect::new(area.x, area.y + slide_y, area.w, area.h);

        let (left_pane, center_and_right) = if info.breakpoint == Breakpoint::Compact {
            (Rect::default(), area)
        } else {
            area.split_left(204.0, 0.0)
        };

        let (center_pane, right_pane) = if info.viewport.w >= 1060.0 {
            center_and_right.split_right(lay.inspector_width, 0.0)
        } else {
            (center_and_right, Rect::default())
        };

        // 1. Profile Master List (quiet surface, 1px hairline separator)
        if left_pane.w > 1.0 {
            ui.canvas.fill_rect(left_pane, c.bg_surface);
            ui.hairline_v(left_pane.right() - 0.5, left_pane.y, left_pane.bottom());

            let inner = left_pane.inset_xy(10.0, 14.0);
            ui.pane_label(Rect::new(inner.x + 8.0, inner.y, inner.w, 20.0), "PROFILES");
            let mut y = inner.y + 26.0;
            let row_h = (lay.row_height - 4.0).clamp(28.0, 38.0);
            for (i, p) in PROFILES.iter().enumerate() {
                let rr = Rect::new(inner.x, y, inner.w, row_h);
                let dot = if p.passthrough {
                    Some(Tone::Warning)
                } else {
                    Some(Tone::Success)
                };
                if ui.list_row(rr, p.name, p.count, self.selected_profile == i, dot) {
                    self.selected_profile = i;
                }
                y += row_h + 2.0;
            }
        }

        // 2. Center Keymap Canvas
        let prof = &PROFILES[self.selected_profile];
        let (hdr, body) = center_pane.split_top(lay.header_height, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(lay.pane_padding, 10.0);
        let is_fluent = lay.chrome == ChromeStyle::FluentNavView;
        let (t1, t2) = h_in.split_top(if is_fluent { 32.0 } else { 22.0 }, 2.0);
        ui.canvas.draw_text(
            prof.name,
            t1,
            if is_fluent { TextStyle::Hero } else { TextStyle::Title },
            TextAlign::Left,
            true,
            c.text_primary,
        );
        ui.canvas.draw_text(
            &format!("target: {}", prof.target),
            t2,
            TextStyle::Mono,
            TextAlign::Left,
            true,
            c.text_muted,
        );

        if prof.passthrough {
            let msg_r = Rect::new(
                body.x + lay.pane_padding,
                body.y + 20.0,
                (body.w - lay.pane_padding * 2.0).max(0.0),
                44.0,
            );
            ui.canvas.draw_text(
                "Passthrough enabled — all physical keys reach this application untouched.",
                msg_r,
                TextStyle::Body,
                TextAlign::Left,
                false,
                c.text_secondary,
            );
        } else {
            let col_hdr = Rect::new(body.x, body.y, body.w, 28.0);
            ui.canvas.fill_rect(col_hdr, c.bg_surface.with_alpha(0.65));
            ui.hairline_h(col_hdr.x, col_hdr.right(), col_hdr.bottom() - 0.5);
            let px = body.x + 16.0;
            let arrow_x = px + 132.0;
            let to_x = px + 154.0;
            let act_x = px + 306.0;
            let act_w = (body.right() - act_x - 12.0).max(0.0);
            ui.canvas.draw_text(
                "MACOS INPUT",
                Rect::new(px, body.y, 130.0, 28.0),
                TextStyle::Caption,
                TextAlign::Left,
                true,
                c.text_muted,
            );
            ui.canvas.draw_text(
                "WINDOWS OUTPUT",
                Rect::new(to_x, body.y, 148.0, 28.0),
                TextStyle::Caption,
                TextAlign::Left,
                true,
                c.text_muted,
            );
            ui.canvas.draw_text(
                "ACTION",
                Rect::new(act_x, body.y, act_w, 28.0),
                TextStyle::Caption,
                TextAlign::Left,
                true,
                c.text_muted,
            );

            let mut ry = body.y + 28.0;
            let row_h = lay.row_height;
            for &(from_keys, to_keys, desc) in prof.bindings {
                let row_r = Rect::new(body.x, ry, body.w, row_h);
                if row_r.bottom() > body.bottom() {
                    break;
                }
                let hov = ui.is_hovered(row_r);
                if hov {
                    ui.canvas.fill_rect(row_r, c.bg_hover.with_alpha(0.38));
                }
                ui.apply_reveal(row_r, 0.0, hov, hov && ui.input.mouse_down);
                ui.hairline_h(row_r.x, row_r.right(), row_r.bottom() - 0.5);

                let ky = ry + (row_h - 21.0) * 0.5;
                ui.key_chord(px, ky, from_keys);
                ui.canvas.draw_text(
                    "→",
                    Rect::new(arrow_x, ry, 20.0, row_h),
                    TextStyle::Body,
                    TextAlign::Center,
                    true,
                    c.text_muted,
                );
                ui.key_chord(to_x, ky, to_keys);
                ui.canvas.draw_text(
                    desc,
                    Rect::new(act_x, ry, act_w, row_h),
                    TextStyle::Body,
                    TextAlign::Left,
                    true,
                    c.text_secondary,
                );
                ry += row_h;
            }
        }

        // 3. Right Inspector Pane
        if right_pane.w > 1.0 {
            ui.canvas.fill_rect(right_pane, c.bg_surface);
            ui.hairline_v(right_pane.x + 0.5, right_pane.y, right_pane.bottom());

            let mut y = right_pane.y + 14.0;
            ui.pane_label(
                Rect::new(right_pane.x + 14.0, y, right_pane.w - 28.0, 20.0),
                "INSPECTOR",
            );
            y += 26.0;

            if ui.prop_toggle_row(
                Rect::new(right_pane.x, y, right_pane.w, 46.0),
                "Hook Active",
                "WH_KEYBOARD_LL",
                &mut self.hook_enabled,
            ) {
                self.status_msg = if self.hook_enabled {
                    "Hook active".into()
                } else {
                    "Hook paused".into()
                };
            }
            y += 46.0;
            if ui.prop_toggle_row(
                Rect::new(right_pane.x, y, right_pane.w, 46.0),
                "Mac Keyboard Mode",
                "LWin=Cmd · LAlt=Opt",
                &mut self.mac_mode,
            ) {
                self.status_msg = if self.mac_mode {
                    "Mac Mode (LWin=Cmd, LAlt=Opt)".into()
                } else {
                    "Win Mode (LAlt=Cmd, LWin=Opt)".into()
                };
            }
            y += 46.0;
            ui.prop_toggle_row(
                Rect::new(right_pane.x, y, right_pane.w, 46.0),
                "CapsLock -> Esc",
                "Hold for Hyper",
                &mut self.caps_tap_esc,
            );
            y += 46.0;
            ui.prop_toggle_row(
                Rect::new(right_pane.x, y, right_pane.w, 46.0),
                "Exclude Games",
                "Auto-bypass titles",
                &mut self.game_bypass,
            );
            y += 46.0;
            ui.prop_toggle_row(
                Rect::new(right_pane.x, y, right_pane.w, 46.0),
                "Singleton Tray",
                "Start on login/wake",
                &mut self.autostart_singleton,
            );
            y += 58.0;

            ui.pane_label(
                Rect::new(right_pane.x + 14.0, y, right_pane.w - 28.0, 20.0),
                "SURFACE & ENGINE",
            );
            y += 22.0;
            let chrome_str = match lay.chrome {
                ChromeStyle::FluentNavView => "Fluent NavView",
                ChromeStyle::TopTabStrip => "Top Tab Strip",
            };
            let mat_str = match ui.theme.effects.backdrop {
                BackdropEffect::Acrylic => "Win10 Acrylic",
                BackdropEffect::PaperGrain => "Paper Grain",
                BackdropEffect::Flat => "Opaque Flat",
            };
            ui.prop_kv_row(Rect::new(right_pane.x, y, right_pane.w, 30.0), "Chrome", chrome_str);
            y += 30.0;
            ui.prop_kv_row(Rect::new(right_pane.x, y, right_pane.w, 30.0), "Material", mat_str);
            y += 30.0;
            ui.prop_kv_row(
                Rect::new(right_pane.x, y, right_pane.w, 30.0),
                "Reveal Light",
                if ui.theme.effects.reveal_highlight { "Enabled" } else { "Off" },
            );
            y += 30.0;
            ui.prop_kv_row(
                Rect::new(right_pane.x, y, right_pane.w, 30.0),
                "DPI Scale",
                &format!("{:.0}%", info.scale * 100.0),
            );
        }
    }

    /// Shows `akko-deck` built on the exact same backbone — hover across the pad grid to feel
    /// authentic Windows 10 Proximity Reveal Border illumination across adjacent pads!
    fn render_deck(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo, slide_y: f32) {
        let c = ui.theme.colors;
        let lay = ui.theme.layout;
        let area = Rect::new(area.x, area.y + slide_y, area.w, area.h);

        let (main_pane, insp) = if info.viewport.w >= 860.0 {
            area.split_right(lay.inspector_width, 0.0)
        } else {
            (area, Rect::default())
        };

        let (hdr, body) = main_pane.split_top(lay.header_height, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(lay.pane_padding, 10.0);
        let is_fluent = lay.chrome == ChromeStyle::FluentNavView;
        let (t1, t2) = h_in.split_top(if is_fluent { 32.0 } else { 22.0 }, 2.0);
        ui.canvas.draw_text(
            "Akko-Deck",
            t1,
            if is_fluent { TextStyle::Hero } else { TextStyle::Title },
            TextAlign::Left,
            true,
            c.text_primary,
        );
        ui.canvas.draw_text(
            "Sweep cursor across pads — neighboring borders catch Fluent Reveal Highlight",
            t2,
            TextStyle::Caption,
            TextAlign::Left,
            true,
            c.text_muted,
        );

        let pad_area = body.inset(lay.pane_padding);
        let max_cols = if info.breakpoint == Breakpoint::Expanded { 4 } else { 3 };
        let (cells, _) = pad_area.adaptive_grid(DECK_PADS.len(), max_cols, 94.0, 8.0, info.breakpoint);
        for (i, (&(num, label, key, _), &rect)) in DECK_PADS.iter().zip(cells.iter()).enumerate() {
            if ui.deck_pad(rect, num, label, key, self.selected_pad == i) {
                self.selected_pad = i;
                self.status_msg = format!("Selected pad {}: {} ({})", num, label, key);
            }
        }

        if insp.w > 1.0 {
            ui.canvas.fill_rect(insp, c.bg_surface);
            ui.hairline_v(insp.x + 0.5, insp.y, insp.bottom());
            let (num, label, key, desc) = DECK_PADS[self.selected_pad];
            let mut y = insp.y + 14.0;
            ui.pane_label(Rect::new(insp.x + 14.0, y, insp.w - 28.0, 20.0), "PAD INSPECTOR");
            y += 26.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 34.0), "Slot", num);
            y += 34.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 34.0), "Action", label);
            y += 34.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 34.0), "Shortcut", key);
            y += 44.0;
            ui.canvas.draw_text(
                desc,
                Rect::new(insp.x + 14.0, y, insp.w - 28.0, 44.0),
                TextStyle::Caption,
                TextAlign::Left,
                false,
                c.text_secondary,
            );
            y += 54.0;
            if ui.button(
                Rect::new(insp.x + 14.0, y, insp.w - 28.0, 34.0),
                "Trigger Test",
                ButtonVariant::Primary,
            ) {
                self.status_msg = format!("Triggered pad {} ({})", num, label);
            }
        }
    }

    /// Theme × Layout × Effect Studio — shows how each theme drives chrome, material, and Reveal!
    fn render_themes(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo, slide_y: f32) {
        let c = ui.theme.colors;
        let lay = ui.theme.layout;
        let area = Rect::new(area.x, area.y + slide_y, area.w, area.h);

        let (main_pane, insp) = if info.viewport.w >= 880.0 {
            area.split_right(lay.inspector_width, 0.0)
        } else {
            (area, Rect::default())
        };

        let (hdr, body) = main_pane.split_top(lay.header_height, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(lay.pane_padding, 10.0);
        let is_fluent = lay.chrome == ChromeStyle::FluentNavView;
        let (t1, t2) = h_in.split_top(if is_fluent { 32.0 } else { 22.0 }, 2.0);
        ui.canvas.draw_text(
            "Theme, Layout & Effects",
            t1,
            if is_fluent { TextStyle::Hero } else { TextStyle::Title },
            TextAlign::Left,
            true,
            c.text_primary,
        );
        ui.canvas.draw_text(
            "Each theme owns its color palette, shell layout geometry, material, and motion profile",
            t2,
            TextStyle::Caption,
            TextAlign::Left,
            true,
            c.text_muted,
        );

        let content = body.inset(lay.pane_padding);
        let (cells, grid_h) = content.adaptive_grid(ThemePreset::ALL.len(), 2, 104.0, 10.0, info.breakpoint);
        for (&preset, &rect) in ThemePreset::ALL.iter().zip(cells.iter()) {
            let p = Theme::resolve(preset);
            let sel = self.theme_preset == preset;
            let hov = ui.is_hovered(rect);
            let down = hov && ui.input.mouse_down;

            if ui.theme.effects.depth_shadows && (sel || hov) {
                ui.canvas
                    .draw_soft_shadow(rect, ui.theme.radius.md, ui.theme.is_dark);
            }
            ui.canvas.fill_rounded_rect(rect, ui.theme.radius.md, p.colors.bg_surface);
            ui.canvas.stroke_rounded_rect(
                rect,
                ui.theme.radius.md,
                if sel { 2.0 } else { 1.0 },
                if sel { c.accent } else { p.colors.border_strong },
            );
            ui.apply_reveal(rect, ui.theme.radius.md, hov, down);

            let inner = rect.inset_xy(12.0, 10.0);
            // Mini layout wireframe thumbnail on the left (shows NavView vs TopTabStrip!)
            let (thumb, text_col) = inner.split_left(64.0, 12.0);
            ui.canvas.fill_rounded_rect(thumb, 2.0, p.colors.bg_canvas);
            ui.canvas.stroke_rounded_rect(thumb, 2.0, 1.0, p.colors.border_strong);
            match p.layout.chrome {
                ChromeStyle::FluentNavView => {
                    let rail = Rect::new(thumb.x + 1.0, thumb.y + 1.0, 18.0, thumb.h - 2.0);
                    ui.canvas.fill_rect(rail, p.colors.bg_sidebar);
                    ui.canvas.fill_rect(Rect::new(rail.x + 2.0, rail.y + 18.0, 2.0, 10.0), p.colors.accent);
                    ui.canvas.draw_line(rail.right(), thumb.y + 1.0, rail.right(), thumb.bottom() - 1.0, 1.0, p.colors.border);
                }
                ChromeStyle::TopTabStrip => {
                    let bar = Rect::new(thumb.x + 1.0, thumb.y + 1.0, thumb.w - 2.0, 12.0);
                    ui.canvas.fill_rect(bar, p.colors.bg_sidebar);
                    ui.canvas.fill_rect(Rect::new(bar.x + 12.0, bar.bottom() - 2.0, 14.0, 2.0), p.colors.accent);
                }
            }

            let (top, rest) = text_col.split_top(20.0, 2.0);
            let (sub, sw_row) = rest.split_top(18.0, 10.0);
            ui.canvas.draw_text(preset.label(), top, TextStyle::BodyStrong, TextAlign::Left, true, p.colors.text_primary);
            ui.canvas.draw_text(preset.subtitle(), sub, TextStyle::Caption, TextAlign::Left, true, p.colors.text_muted);

            let mut sx = sw_row.x;
            for col in [
                p.colors.bg_canvas,
                p.colors.bg_sidebar,
                p.colors.border_strong,
                p.colors.text_primary,
                p.colors.accent,
            ] {
                let sr = Rect::new(sx, sw_row.y, 18.0, 15.0);
                ui.canvas.fill_rounded_rect(sr, 2.0, col);
                ui.canvas.stroke_rounded_rect(sr, 2.0, 1.0, p.colors.border);
                sx += 22.0;
            }

            if ui.clicked(rect) {
                self.theme_preset = preset;
                self.override_acrylic = None;
                self.override_reveal = None;
                self.status_msg = format!(
                    "Theme -> {} ({})",
                    preset.label(),
                    preset.subtitle()
                );
            }
        }

        let (_, lower) = content.split_top(grid_h, 16.0);
        let (btn_r, _) = lower.split_top(34.0, 8.0);
        if ui.button(
            Rect::new(btn_r.x, btn_r.y, 168.0, 34.0),
            "Export Theme TOML",
            ButtonVariant::Secondary,
        ) {
            let resolved = self.resolved_theme();
            if let Ok(toml) = resolved.to_toml_string(self.theme_preset.label()) {
                let path = std::env::temp_dir().join(format!("kuro-{}.toml", self.theme_preset.id()));
                if std::fs::write(&path, toml).is_ok() {
                    self.status_msg = format!("Exported {}", path.display());
                }
            }
        }

        // Right Effects Inspector (live toggle Acrylic, Reveal Highlight, OS Accent!)
        if insp.w > 1.0 {
            ui.canvas.fill_rect(insp, c.bg_surface);
            ui.hairline_v(insp.x + 0.5, insp.y, insp.bottom());
            let mut y = insp.y + 14.0;
            ui.pane_label(Rect::new(insp.x + 14.0, y, insp.w - 28.0, 20.0), "LIVE EFFECTS");
            y += 26.0;

            let mut acrylic_on = ui.theme.effects.backdrop == BackdropEffect::Acrylic;
            if ui.prop_toggle_row(
                Rect::new(insp.x, y, insp.w, 48.0),
                "Win10 Acrylic Backdrop",
                "DWM blur + micro-noise",
                &mut acrylic_on,
            ) {
                self.override_acrylic = Some(acrylic_on);
                self.status_msg = if acrylic_on {
                    "Win10 Acrylic backdrop enabled".into()
                } else {
                    "Opaque flat backdrop enabled".into()
                };
            }
            y += 48.0;

            let mut reveal_on = ui.theme.effects.reveal_highlight;
            if ui.prop_toggle_row(
                Rect::new(insp.x, y, insp.w, 48.0),
                "Reveal Highlight",
                "Cursor radial light & borders",
                &mut reveal_on,
            ) {
                self.override_reveal = Some(reveal_on);
                self.status_msg = if reveal_on {
                    "Win10 Reveal Highlight enabled".into()
                } else {
                    "Reveal Highlight disabled".into()
                };
            }
            y += 48.0;

            if ui.prop_toggle_row(
                Rect::new(insp.x, y, insp.w, 48.0),
                "Sync Windows Accent",
                "Read DWM AccentColor",
                &mut self.sync_os_accent,
            ) {
                self.status_msg = if self.sync_os_accent {
                    "Synced to live Windows DWM accent color".into()
                } else {
                    "Using preset accent color".into()
                };
            }
            y += 60.0;

            ui.pane_label(Rect::new(insp.x + 14.0, y, insp.w - 28.0, 20.0), "ACTIVE TOKENS");
            y += 22.0;
            ui.prop_kv_row(
                Rect::new(insp.x, y, insp.w, 30.0),
                "Accent",
                &c.accent.to_hex_string(),
            );
            y += 30.0;
            ui.prop_kv_row(
                Rect::new(insp.x, y, insp.w, 30.0),
                "Radius",
                &format!("{:.0}/{:.0}/{:.0}dp", ui.theme.radius.sm, ui.theme.radius.md, ui.theme.radius.lg),
            );
            y += 30.0;
            ui.prop_kv_row(
                Rect::new(insp.x, y, insp.w, 30.0),
                "Row Density",
                &format!("{:.0}dp", lay.row_height),
            );
            y += 30.0;
            ui.prop_kv_row(
                Rect::new(insp.x, y, insp.w, 30.0),
                "Motion Speed",
                &format!("{:.0}/s", ui.theme.effects.motion_speed),
            );
        }
    }
}

impl KuroApp for BackboneDemo {
    fn title(&self) -> &str {
        "kuro-ui — Win10 Fluent × Omatsuri Backbone"
    }

    fn initial_size(&self) -> (u32, u32) {
        (1180, 700)
    }

    fn theme_preset(&self) -> ThemePreset {
        self.theme_preset
    }

    fn custom_theme(&self) -> Option<Theme> {
        Some(self.resolved_theme())
    }

    fn on_key_down(&mut self, vk: u32, ctrl: bool) {
        if ctrl {
            match vk {
                0x31 => self.active_tab = 0,
                0x32 => self.active_tab = 1,
                0x33 => self.active_tab = 2,
                0x42 => self.nav_expanded = !self.nav_expanded, // Ctrl+B toggles NavView!
                0x54 => {
                    self.theme_preset = self.theme_preset.next();
                    self.override_acrylic = None;
                    self.override_reveal = None;
                    self.status_msg = format!(
                        "Theme -> {} ({})",
                        self.theme_preset.label(),
                        self.theme_preset.subtitle()
                    );
                }
                _ => {}
            }
        }
    }

    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo) {
        let shell = ui.app_shell(
            info.viewport,
            "Omatsuri · kuro-ui",
            NAV_ITEMS,
            &mut self.active_tab,
            &mut self.nav_expanded,
            self.theme_preset.label(),
            info.breakpoint,
            info.is_maximized,
            info.is_focused,
        );

        if shell.theme_cycled {
            self.theme_preset = self.theme_preset.next();
            self.override_acrylic = None;
            self.override_reveal = None;
            self.status_msg = format!(
                "Theme -> {} ({})",
                self.theme_preset.label(),
                self.theme_preset.subtitle()
            );
        }

        let slide_y = ui.page_entrance_offset();
        ui.canvas.push_clip(shell.content);
        match self.active_tab {
            0 => self.render_keymaps(ui, shell.content, info, slide_y),
            1 => self.render_deck(ui, shell.content, info, slide_y),
            _ => self.render_themes(ui, shell.content, info, slide_y),
        }
        ui.canvas.pop_clip();

        ui.status_bar(
            shell.status_bar,
            &self.status_msg,
            &format!(
                "{:.0}×{:.0} · {} · {}",
                info.viewport.w,
                info.viewport.h,
                self.theme_preset.label(),
                if ui.theme.is_dark { "Dark" } else { "Light" }
            ),
            if self.hook_enabled {
                Tone::Success
            } else {
                Tone::Warning
            },
        );
    }
}

fn main() {
    let _ = run(BackboneDemo::default());
}
