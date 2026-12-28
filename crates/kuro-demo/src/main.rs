#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kuro_ui::{
    run, Breakpoint, ButtonVariant, FrameInfo, KuroApp, Rect, TextAlign, TextStyle, Theme,
    ThemePreset, Tone, Ui,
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
    ("09", "Theme Flip", "Ctrl+T", "Cycle Sumi / Washi / Zed / WinUI"),
    ("10", "Toggle Hook", "ScrLk", "Pause or resume remapping"),
    ("11", "Dev Docs", "Cmd+L", "Open project workspace"),
    ("12", "Reload", "Cmd+R", "Hot-reload TOML config"),
];

struct BackboneDemo {
    active_tab: usize, // 0=Keymaps (Omatsuri), 1=Deck (Akko-Deck), 2=Themes
    selected_profile: usize,
    selected_pad: usize,
    theme_preset: ThemePreset,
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
            selected_profile: 3, // Browsers selected by default
            selected_pad: 2,     // Opt+M selected by default
            theme_preset: ThemePreset::OmatsuriSumi,
            hook_enabled: true,
            mac_mode: true,
            caps_tap_esc: true,
            game_bypass: true,
            autostart_singleton: true,
            status_msg: "Hook active · Mac Mode (LWin=Cmd, LAlt=Opt)".into(),
        }
    }
}

impl BackboneDemo {
    fn render_keymaps(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let c = ui.theme.colors;

        // Responsive split: Master List (232dp) | Keymap Canvas | Right Inspector (260dp on >=1000dp)
        let (left_pane, center_and_right) = if info.breakpoint == Breakpoint::Compact {
            (Rect::default(), area)
        } else {
            area.split_left(228.0, 0.0)
        };

        let (center_pane, right_pane) = if info.viewport.w >= 980.0 {
            center_and_right.split_right(268.0, 0.0)
        } else {
            (center_and_right, Rect::default())
        };

        // 1. Left Master List (flat quiet surface, 1px right hairline)
        if left_pane.w > 1.0 {
            ui.canvas.fill_rect(left_pane, c.bg_sidebar);
            ui.hairline_v(left_pane.right() - 0.5, left_pane.y, left_pane.bottom());

            let inner = left_pane.inset_xy(10.0, 12.0);
            ui.pane_label(Rect::new(inner.x + 8.0, inner.y, inner.w, 20.0), "PROFILES");
            let mut y = inner.y + 26.0;
            for (i, p) in PROFILES.iter().enumerate() {
                let rr = Rect::new(inner.x, y, inner.w, 30.0);
                let dot = if p.passthrough { Some(Tone::Warning) } else { Some(Tone::Success) };
                if ui.list_row(rr, p.name, p.count, self.selected_profile == i, dot) {
                    self.selected_profile = i;
                }
                y += 32.0;
            }
        }

        // 2. Center Workspace (full-bleed flat table with tactile keycaps — ZERO floating cards!)
        let prof = &PROFILES[self.selected_profile];
        let (hdr, body) = center_pane.split_top(58.0, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(18.0, 10.0);
        let (t1, t2) = h_in.split_top(22.0, 2.0);
        ui.canvas.draw_text(prof.name, t1, TextStyle::Title, TextAlign::Left, true, c.text_primary);
        ui.canvas.draw_text(
            &format!("target: {}", prof.target),
            t2,
            TextStyle::Mono,
            TextAlign::Left,
            true,
            c.text_muted,
        );

        if prof.passthrough {
            let msg_r = Rect::new(body.x + 18.0, body.y + 20.0, body.w - 36.0, 44.0);
            ui.canvas.draw_text(
                "Passthrough enabled — all physical keys reach this application untouched.",
                msg_r,
                TextStyle::Body,
                TextAlign::Left,
                false,
                c.text_secondary,
            );
        } else {
            // Flat column header strip
            let col_hdr = Rect::new(body.x, body.y, body.w, 28.0);
            ui.canvas.fill_rect(col_hdr, c.bg_sidebar.with_alpha(0.6));
            ui.hairline_h(col_hdr.x, col_hdr.right(), col_hdr.bottom() - 0.5);
            ui.canvas.draw_text("MACOS INPUT", Rect::new(body.x + 18.0, body.y, 160.0, 28.0), TextStyle::Caption, TextAlign::Left, true, c.text_muted);
            ui.canvas.draw_text("WINDOWS OUTPUT", Rect::new(body.x + 196.0, body.y, 160.0, 28.0), TextStyle::Caption, TextAlign::Left, true, c.text_muted);
            ui.canvas.draw_text("ACTION", Rect::new(body.x + 368.0, body.y, (body.w - 384.0).max(0.0), 28.0), TextStyle::Caption, TextAlign::Left, true, c.text_muted);

            let mut ry = body.y + 28.0;
            for &(from_keys, to_keys, desc) in prof.bindings {
                let row_r = Rect::new(body.x, ry, body.w, 38.0);
                if row_r.bottom() > body.bottom() {
                    break;
                }
                if ui.is_hovered(row_r) {
                    ui.canvas.fill_rect(row_r, c.bg_hover.with_alpha(0.45));
                }
                ui.hairline_h(row_r.x, row_r.right(), row_r.bottom() - 0.5);

                ui.key_chord(body.x + 18.0, ry + 8.0, from_keys);
                ui.canvas.draw_text("→", Rect::new(body.x + 170.0, ry, 20.0, 38.0), TextStyle::Body, TextAlign::Center, true, c.text_muted);
                ui.key_chord(body.x + 196.0, ry + 8.0, to_keys);
                ui.canvas.draw_text(
                    desc,
                    Rect::new(body.x + 368.0, ry, (body.w - 384.0).max(0.0), 38.0),
                    TextStyle::Body,
                    TextAlign::Left,
                    true,
                    c.text_secondary,
                );
                ry += 38.0;
            }
        }

        // 3. Right Inspector Pane (Zed / WinUI Photos inspector — flat surface, 1px left hairline)
        if right_pane.w > 1.0 {
            ui.canvas.fill_rect(right_pane, c.bg_sidebar);
            ui.hairline_v(right_pane.x + 0.5, right_pane.y, right_pane.bottom());

            let mut y = right_pane.y + 12.0;
            ui.pane_label(Rect::new(right_pane.x + 14.0, y, right_pane.w - 28.0, 20.0), "INSPECTOR");
            y += 26.0;

            if ui.prop_toggle_row(Rect::new(right_pane.x, y, right_pane.w, 46.0), "Hook Active", "WH_KEYBOARD_LL", &mut self.hook_enabled) {
                self.status_msg = if self.hook_enabled { "Hook active".into() } else { "Hook paused".into() };
            }
            y += 46.0;
            if ui.prop_toggle_row(Rect::new(right_pane.x, y, right_pane.w, 46.0), "Mac Keyboard Mode", "LWin=Cmd · LAlt=Opt", &mut self.mac_mode) {
                self.status_msg = if self.mac_mode {
                    "Mac Mode (LWin=Cmd, LAlt=Opt)".into()
                } else {
                    "Win Mode (LAlt=Cmd, LWin=Opt)".into()
                };
            }
            y += 46.0;
            ui.prop_toggle_row(Rect::new(right_pane.x, y, right_pane.w, 46.0), "CapsLock -> Esc", "Hold for Hyper", &mut self.caps_tap_esc);
            y += 46.0;
            ui.prop_toggle_row(Rect::new(right_pane.x, y, right_pane.w, 46.0), "Exclude Games", "Auto-bypass titles", &mut self.game_bypass);
            y += 46.0;
            ui.prop_toggle_row(Rect::new(right_pane.x, y, right_pane.w, 46.0), "Singleton Tray", "Start on login/wake", &mut self.autostart_singleton);
            y += 58.0;

            ui.pane_label(Rect::new(right_pane.x + 14.0, y, right_pane.w - 28.0, 20.0), "RUNTIME");
            y += 22.0;
            ui.prop_kv_row(Rect::new(right_pane.x, y, right_pane.w, 30.0), "Breakpoint", info.breakpoint.label());
            y += 30.0;
            ui.prop_kv_row(Rect::new(right_pane.x, y, right_pane.w, 30.0), "Renderer", "Direct2D / DW");
            y += 30.0;
            ui.prop_kv_row(Rect::new(right_pane.x, y, right_pane.w, 30.0), "DPI Scale", &format!("{:.0}%", info.scale * 100.0));
        }
    }

    /// Shows how `akko-deck` builds on the exact same `kuro-ui` backbone!
    fn render_deck(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let c = ui.theme.colors;
        let (main_pane, insp) = if info.viewport.w >= 760.0 {
            area.split_right(268.0, 0.0)
        } else {
            (area, Rect::default())
        };

        let (hdr, body) = main_pane.split_top(54.0, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(18.0, 10.0);
        let (t1, t2) = h_in.split_top(20.0, 2.0);
        ui.canvas.draw_text("Akko-Deck · Pad Surface", t1, TextStyle::Title, TextAlign::Left, true, c.text_primary);
        ui.canvas.draw_text("Same kuro-ui backbone — tactile grid + flat property inspector", t2, TextStyle::Caption, TextAlign::Left, true, c.text_muted);

        let pad_area = body.inset(18.0);
        let max_cols = if info.breakpoint == Breakpoint::Expanded { 4 } else { 3 };
        let (cells, _) = pad_area.adaptive_grid(DECK_PADS.len(), max_cols, 94.0, 10.0, info.breakpoint);
        for (i, (&(num, label, key, _), &rect)) in DECK_PADS.iter().zip(cells.iter()).enumerate() {
            if ui.deck_pad(rect, num, label, key, self.selected_pad == i) {
                self.selected_pad = i;
                self.status_msg = format!("Selected pad {}: {} ({})", num, label, key);
            }
        }

        if insp.w > 1.0 {
            ui.canvas.fill_rect(insp, c.bg_sidebar);
            ui.hairline_v(insp.x + 0.5, insp.y, insp.bottom());
            let (num, label, key, desc) = DECK_PADS[self.selected_pad];
            let mut y = insp.y + 14.0;
            ui.pane_label(Rect::new(insp.x + 14.0, y, insp.w - 28.0, 20.0), "PAD INSPECTOR");
            y += 26.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 32.0), "Slot", num);
            y += 32.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 32.0), "Action", label);
            y += 32.0;
            ui.prop_kv_row(Rect::new(insp.x, y, insp.w, 32.0), "Shortcut", key);
            y += 42.0;
            ui.canvas.draw_text(
                desc,
                Rect::new(insp.x + 14.0, y, insp.w - 28.0, 44.0),
                TextStyle::Caption,
                TextAlign::Left,
                false,
                c.text_secondary,
            );
            y += 54.0;
            if ui.button(Rect::new(insp.x + 14.0, y, insp.w - 28.0, 30.0), "Trigger Test", ButtonVariant::Primary) {
                self.status_msg = format!("Triggered pad {} ({})", num, label);
            }
        }
    }

    fn render_themes(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let c = ui.theme.colors;
        let (hdr, body) = area.split_top(54.0, 0.0);
        ui.hairline_h(hdr.x, hdr.right(), hdr.bottom() - 0.5);
        let h_in = hdr.inset_xy(18.0, 10.0);
        let (t1, t2) = h_in.split_top(20.0, 2.0);
        ui.canvas.draw_text("Themes & Design Tokens", t1, TextStyle::Title, TextAlign::Left, true, c.text_primary);
        ui.canvas.draw_text("95% quiet neutral surfaces · 5% surgical accent · TOML & Penpot synced", t2, TextStyle::Caption, TextAlign::Left, true, c.text_muted);

        let content = body.inset(18.0);
        let (cells, grid_h) = content.adaptive_grid(ThemePreset::ALL.len(), 3, 76.0, 10.0, info.breakpoint);
        for (&preset, &rect) in ThemePreset::ALL.iter().zip(cells.iter()) {
            let p = Theme::resolve(preset);
            let sel = self.theme_preset == preset;
            ui.canvas.fill_rounded_rect(rect, ui.theme.radius.md, p.colors.bg_surface);
            ui.canvas.stroke_rounded_rect(
                rect,
                ui.theme.radius.md,
                if sel { 1.5 } else { 1.0 },
                if sel { c.accent } else { p.colors.border_strong },
            );
            let inner = rect.inset_xy(12.0, 10.0);
            let (top, bot) = inner.split_top(20.0, 10.0);
            ui.canvas.draw_text(preset.label(), top, TextStyle::BodyStrong, TextAlign::Left, true, p.colors.text_primary);
            let mut sx = bot.x;
            for col in [p.colors.bg_canvas, p.colors.bg_sidebar, p.colors.border_strong, p.colors.text_primary, p.colors.accent] {
                let sr = Rect::new(sx, bot.y, 18.0, 16.0);
                ui.canvas.fill_rounded_rect(sr, 3.0, col);
                ui.canvas.stroke_rounded_rect(sr, 3.0, 1.0, p.colors.border);
                sx += 22.0;
            }
            if ui.clicked(rect) {
                self.theme_preset = preset;
                self.status_msg = format!("Theme switched -> {}", preset.label());
            }
        }

        let (_, lower) = content.split_top(grid_h, 16.0);
        let (btn_r, _) = lower.split_top(30.0, 8.0);
        if ui.button(Rect::new(btn_r.x, btn_r.y, 150.0, 30.0), "Export Theme TOML", ButtonVariant::Secondary) {
            let resolved = Theme::resolve(self.theme_preset);
            if let Ok(toml) = resolved.to_toml_string(self.theme_preset.label()) {
                let path = std::env::temp_dir().join(format!("kuro-{}.toml", self.theme_preset.id()));
                if std::fs::write(&path, toml).is_ok() {
                    self.status_msg = format!("Exported {}", path.display());
                }
            }
        }
    }
}

impl KuroApp for BackboneDemo {
    fn title(&self) -> &str {
        "kuro-ui — Zed × WinUI × Omatsuri Backbone"
    }

    fn initial_size(&self) -> (u32, u32) {
        (1120, 680)
    }

    fn theme_preset(&self) -> ThemePreset {
        self.theme_preset
    }

    fn on_key_down(&mut self, vk: u32, ctrl: bool) {
        if ctrl {
            match vk {
                0x31 => self.active_tab = 0,
                0x32 => self.active_tab = 1,
                0x33 => self.active_tab = 2,
                0x54 => self.theme_preset = self.theme_preset.next(),
                _ => {}
            }
        }
    }

    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo) {
        let (top_r, rest) = info.viewport.split_top(38.0, 0.0);
        let (workspace, bottom_r) = rest.split_bottom(24.0, 0.0);

        if ui.top_bar(
            top_r,
            "Omatsuri",
            &["Keymaps", "Akko-Deck", "Themes"],
            &mut self.active_tab,
            self.theme_preset.label(),
        ) {
            self.theme_preset = self.theme_preset.next();
            self.status_msg = format!("Theme -> {}", self.theme_preset.label());
        }

        match self.active_tab {
            0 => self.render_keymaps(ui, workspace, info),
            1 => self.render_deck(ui, workspace, info),
            _ => self.render_themes(ui, workspace, info),
        }

        ui.status_bar(
            bottom_r,
            &self.status_msg,
            &format!(
                "{:.0}×{:.0} · {} · {}",
                info.viewport.w,
                info.viewport.h,
                self.theme_preset.label(),
                if ui.theme.is_dark { "Dark" } else { "Light" }
            ),
            if self.hook_enabled { Tone::Success } else { Tone::Warning },
        );
    }
}

fn main() {
    let _ = run(BackboneDemo::default());
}
