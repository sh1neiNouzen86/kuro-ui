#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use kuro_ui::{
    run, Breakpoint, ButtonVariant, FrameInfo, KuroApp, NavItem, Rect, TextAlign, TextStyle,
    Theme, ThemePreset, Tone, Ui,
};

struct DemoApp {
    tab: usize,
    theme_preset: ThemePreset,
    density_mode: usize, // 0 = Comfortable, 1 = Compact
    opt_auto_dark: bool,
    opt_reduce_motion: bool,
    opt_hardware_accel: bool,
    opt_game_passthrough: bool,
    lantern_glow: f32,
    selected_row: Option<usize>,
    status_note: String,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self {
            tab: 0,
            theme_preset: ThemePreset::OmatsuriNight,
            density_mode: 0,
            opt_auto_dark: true,
            opt_reduce_motion: false,
            opt_hardware_accel: true,
            opt_game_passthrough: true,
            lantern_glow: 0.72,
            selected_row: Some(1),
            status_note: "Omatsuri Festival theme active — resize window to test Compact / Medium / Expanded breakpoints.".into(),
        }
    }
}

impl DemoApp {
    fn render_overview(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let gap = ui.theme.space.md;
        let (hdr, rest) = area.split_top(50.0, gap);
        let (hdr_left, hdr_right) = hdr.split_right(236.0, gap);
        ui.section_header(
            hdr_left,
            "Omatsuri Festival Backbone",
            "Native Direct2D / DirectWrite adaptive desktop template (Win 7 / 10 / 11)",
        );

        let btns = hdr_right.hsplit_equal(2, 8.0);
        if ui.button(
            Rect::new(btns[0].x, btns[0].y + 8.0, btns[0].w, 32.0),
            "Cycle Theme",
            ButtonVariant::Secondary,
        ) {
            self.theme_preset = self.theme_preset.next();
            self.status_note = format!("Switched theme to {}", self.theme_preset.label());
        }
        if ui.button(
            Rect::new(btns[1].x, btns[1].y + 8.0, btns[1].w, 32.0),
            "Export TOML",
            ButtonVariant::Primary,
        ) {
            let resolved = Theme::resolve(self.theme_preset);
            if let Ok(toml) = resolved.to_toml_string(self.theme_preset.label()) {
                let path = std::env::temp_dir().join(format!("kuro-{}.toml", self.theme_preset.id()));
                if std::fs::write(&path, toml).is_ok() {
                    self.status_note = format!("Exported theme tokens to {}", path.display());
                }
            }
        }

        // Responsive KPI metric strip (3 cols on Expanded, 2 on Medium, 1 on Compact!)
        let (tiles, tiles_h) = rest.adaptive_grid(3, 3, 92.0, gap, info.breakpoint);
        ui.metric_tile(
            tiles[0],
            "ACTIVE BREAKPOINT",
            match info.breakpoint {
                Breakpoint::Compact => "Compact",
                Breakpoint::Medium => "Medium",
                Breakpoint::Expanded => "Expanded",
            },
            &format!("{:.0} × {:.0} dp", info.viewport.w, info.viewport.h),
            Tone::Accent,
        );
        ui.metric_tile(
            tiles[1],
            "RENDERER & DPI",
            &format!("{:.0}%", info.scale * 100.0),
            &format!("Direct2D · {:.0} DPI", info.dpi),
            Tone::Gold,
        );
        ui.metric_tile(
            tiles[2],
            "THEME ENGINE",
            self.theme_preset.label(),
            if ui.theme.is_dark { "Dark Surface · Crisp Hairlines" } else { "Washi Light · Crisp Hairlines" },
            Tone::Success,
        );

        let (_, body) = rest.split_top(tiles_h, gap);
        let (banner_r, lower) = body.split_top(54.0, gap);
        ui.banner(banner_r, "Adaptive Layout Live", &self.status_note, Tone::Gold);

        // Responsive 2-column content cards (stacks 1-col on Compact!)
        let (cards, _) = lower.adaptive_grid(2, 2, 240.0, gap, info.breakpoint);
        if let Some(&c0) = cards.first() {
            ui.card(c0, |ui, inner| {
                let (h, r) = inner.split_top(26.0, 10.0);
                ui.canvas.draw_text("Adaptive Behavior", h, TextStyle::Heading, TextAlign::Left, true, ui.theme.colors.text_primary);
                let (t1, r) = r.split_top(44.0, 6.0);
                let (t2, r) = r.split_top(44.0, 6.0);
                let (t3, _) = r.split_top(44.0, 6.0);
                ui.toggle_row(t1, "OS Dark/Light Sync", "React to WM_SETTINGCHANGE", &mut self.opt_auto_dark);
                ui.toggle_row(t2, "Hardware Direct2D", "Win7 / Win10 / Win11 native GPU", &mut self.opt_hardware_accel);
                ui.toggle_row(t3, "Game Passthrough", "Zero-interference fullscreen hook", &mut self.opt_game_passthrough);
            });
        }
        if let Some(&c1) = cards.get(1) {
            ui.card(c1, |ui, inner| {
                let (h, r) = inner.split_top(26.0, 10.0);
                ui.canvas.draw_text("Festival Atmosphere", h, TextStyle::Heading, TextAlign::Left, true, ui.theme.colors.text_primary);
                let (s1, r) = r.split_top(44.0, 14.0);
                ui.slider(1, s1, "Chōchin Lantern Warmth", &mut self.lantern_glow);
                let (lbl, r) = r.split_top(18.0, 6.0);
                ui.canvas.draw_text("Density", lbl, TextStyle::Caption, TextAlign::Left, true, ui.theme.colors.text_secondary);
                let (seg, r) = r.split_top(34.0, 14.0);
                ui.segmented_control(seg, &["Comfortable", "Compact"], &mut self.density_mode);
                let (p_lbl, r) = r.split_top(18.0, 6.0);
                ui.canvas.draw_text("Token Coverage", p_lbl, TextStyle::Caption, TextAlign::Left, true, ui.theme.colors.text_secondary);
                let (bar, _) = r.split_top(8.0, 0.0);
                ui.progress_bar(bar, self.lantern_glow, Tone::Gold);
            });
        }
    }

    fn render_components(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let gap = ui.theme.space.md;
        let (hdr, rest) = area.split_top(48.0, gap);
        ui.section_header(hdr, "Component Kit", "Zero-slop native primitives built on semantic design tokens");

        let (cards, _) = rest.adaptive_grid(2, 2, 230.0, gap, info.breakpoint);
        if let Some(&c0) = cards.first() {
            ui.card(c0, |ui, inner| {
                let (h, r) = inner.split_top(24.0, 12.0);
                ui.canvas.draw_text("Buttons & Badges", h, TextStyle::Heading, TextAlign::Left, true, ui.theme.colors.text_primary);
                let (row1, r) = r.split_top(34.0, 12.0);
                let bs = row1.hsplit_equal(4, 8.0);
                if ui.button(bs[0], "Primary", ButtonVariant::Primary) {
                    self.status_note = "Clicked Primary button".into();
                }
                if ui.button(bs[1], "Secondary", ButtonVariant::Secondary) {
                    self.status_note = "Clicked Secondary button".into();
                }
                if ui.button(bs[2], "Subtle", ButtonVariant::Subtle) {
                    self.status_note = "Clicked Subtle button".into();
                }
                if ui.button(bs[3], "Danger", ButtonVariant::Danger) {
                    self.status_note = "Clicked Danger button".into();
                }

                let (row2, r) = r.split_top(24.0, 14.0);
                let badges = row2.hsplit_equal(5, 6.0);
                ui.badge(badges[0], "Vermilion", Tone::Accent);
                ui.badge(badges[1], "Lantern", Tone::Gold);
                ui.badge(badges[2], "Active", Tone::Success);
                ui.badge(badges[3], "Warning", Tone::Warning);
                ui.badge(badges[4], "Error", Tone::Danger);

                let (b_r, _) = r.split_top(52.0, 0.0);
                ui.banner(b_r, "Status Feedback", &self.status_note, Tone::Accent);
            });
        }
        if let Some(&c1) = cards.get(1) {
            ui.card(c1, |ui, inner| {
                let (h, r) = inner.split_top(24.0, 12.0);
                ui.canvas.draw_text("Controls & Meters", h, TextStyle::Heading, TextAlign::Left, true, ui.theme.colors.text_primary);
                let (t1, r) = r.split_top(42.0, 8.0);
                ui.toggle_row(t1, "Reduced Motion", "Respect accessibility preferences", &mut self.opt_reduce_motion);
                let (s1, r) = r.split_top(44.0, 12.0);
                ui.slider(2, s1, "Festival Accent Intensity", &mut self.lantern_glow);
                let (p1, r) = r.split_top(8.0, 8.0);
                let (p2, _) = r.split_top(8.0, 0.0);
                ui.progress_bar(p1, 0.84, Tone::Success);
                ui.progress_bar(p2, 0.48, Tone::Gold);
            });
        }
    }

    fn render_table(&mut self, ui: &mut Ui<'_>, area: Rect) {
        let gap = ui.theme.space.md;
        let (hdr, rest) = area.split_top(48.0, gap);
        ui.section_header(hdr, "Data Table & Profiles", "Click any row to inspect — crisp monospace alignment");

        let columns = [
            ("Profile", 2.2),
            ("Match Pattern", 2.0),
            ("Mode", 1.2),
            ("Status", 1.0),
        ];
        let rows = vec![
            vec!["Games & Anti-Cheat".into(), "*-Win64-Shipping.exe".into(), "Passthrough".into(), "Active".into()],
            vec!["Explorer -> Finder".into(), "CabinetWClass".into(), "macOS Finder".into(), "Active".into()],
            vec!["WezTerm -> Ghostty".into(), "wezterm-gui.exe".into(), "Splits & Tabs".into(), "Active".into()],
            vec!["Browsers (Zen/Brave)".into(), "zen|brave|chrome".into(), "Full Overlay".into(), "Active".into()],
            vec!["Code Editors & IDEs".into(), "Code|Cursor|zed".into(), "macOS IDE".into(), "Active".into()],
            vec!["Global macOS Core".into(), "(All Windows)".into(), "Cmd / Opt".into(), "Active".into()],
        ];
        ui.data_table(rest, &columns, &rows, &mut self.selected_row);
    }

    fn render_themes(&mut self, ui: &mut Ui<'_>, area: Rect, info: &FrameInfo) {
        let gap = ui.theme.space.md;
        let (hdr, rest) = area.split_top(48.0, gap);
        ui.section_header(
            hdr,
            "Configurable Theme Studio",
            "Built-in Omatsuri Festival + System/Fluent/macOS themes, exportable to TOML & Penpot Tokens",
        );

        let (grid, grid_h) = rest.adaptive_grid(ThemePreset::ALL.len(), 3, 74.0, gap, info.breakpoint);
        for (&preset, &rect) in ThemePreset::ALL.iter().zip(grid.iter()) {
            let preview = Theme::resolve(preset);
            let is_sel = self.theme_preset == preset;
            let hov = ui.is_hovered(rect);

            ui.canvas.fill_rounded_rect(rect, ui.theme.radius.lg, preview.colors.bg_surface);
            ui.canvas.stroke_rounded_rect(
                rect,
                ui.theme.radius.lg,
                if is_sel { 2.0 } else { 1.0 },
                if is_sel {
                    ui.theme.colors.accent
                } else if hov {
                    ui.theme.colors.border_strong
                } else {
                    preview.colors.border
                },
            );

            let inner = rect.inset_xy(12.0, 10.0);
            let (top, bot) = inner.split_top(22.0, 8.0);
            ui.canvas.draw_text(
                preset.label(),
                top,
                TextStyle::BodyStrong,
                TextAlign::Left,
                true,
                preview.colors.text_primary,
            );

            // Live 5-swatch strip
            let swatches = [
                preview.colors.bg_canvas,
                preview.colors.accent,
                preview.colors.accent_secondary,
                preview.colors.success,
                preview.colors.text_primary,
            ];
            let mut sx = bot.x;
            for sc in swatches {
                let sr = Rect::new(sx, bot.y, 18.0, 18.0);
                ui.canvas.fill_rounded_rect(sr, 4.0, sc);
                ui.canvas.stroke_rounded_rect(sr, 4.0, 1.0, preview.colors.border_strong);
                sx += 24.0;
            }

            if ui.clicked(rect) {
                self.theme_preset = preset;
                self.status_note = format!("Applied theme preset: {}", preset.label());
            }
        }

        let (_, lower) = rest.split_top(grid_h, gap);
        let (tok_card, _) = lower.split_top(145.0, 0.0);
        ui.card(tok_card, |ui, inner| {
            let (h, r) = inner.split_top(22.0, 8.0);
            ui.canvas.draw_text(
                &format!("Active Tokens — {} (Ctrl+T cycles themes)", self.theme_preset.label()),
                h,
                TextStyle::Heading,
                TextAlign::Left,
                true,
                ui.theme.colors.text_primary,
            );
            let c = ui.theme.colors;
            let lines = [
                format!("bg_canvas={}   bg_surface={}   border={}", c.bg_canvas.to_hex_string(), c.bg_surface.to_hex_string(), c.border.to_hex_string()),
                format!("accent={}      accent_secondary={}   success={}", c.accent.to_hex_string(), c.accent_secondary.to_hex_string(), c.success.to_hex_string()),
                format!("text_primary={} text_secondary={}   text_muted={}", c.text_primary.to_hex_string(), c.text_secondary.to_hex_string(), c.text_muted.to_hex_string()),
            ];
            let mut y = r.y;
            for line in lines {
                ui.canvas.draw_text(&line, Rect::new(r.x, y, r.w, 20.0), TextStyle::Mono, TextAlign::Left, true, c.text_secondary);
                y += 22.0;
            }
        });
    }
}

impl KuroApp for DemoApp {
    fn title(&self) -> &str {
        "kuro-ui — Omatsuri Festival Adaptive Desktop Backbone"
    }

    fn initial_size(&self) -> (u32, u32) {
        (1100, 720)
    }

    fn theme_preset(&self) -> ThemePreset {
        self.theme_preset
    }

    fn on_key_down(&mut self, vk: u32, ctrl: bool) {
        if ctrl {
            match vk {
                0x31 => self.tab = 0, // Ctrl+1
                0x32 => self.tab = 1, // Ctrl+2
                0x33 => self.tab = 2, // Ctrl+3
                0x34 => self.tab = 3, // Ctrl+4
                0x54 => self.theme_preset = self.theme_preset.next(), // Ctrl+T
                _ => {}
            }
        }
    }

    fn render(&mut self, ui: &mut Ui<'_>, info: &FrameInfo) {
        let sb_w = info.breakpoint.sidebar_width();
        let (sidebar, main_area) = info.viewport.split_left(sb_w, 0.0);

        let nav = [
            NavItem { glyph: "◈", label: "Overview", badge: None },
            NavItem { glyph: "⊞", label: "Components", badge: Some("10") },
            NavItem { glyph: "☰", label: "Data & Rules", badge: Some("6") },
            NavItem { glyph: "◐", label: "Themes", badge: Some("7") },
        ];
        ui.nav_sidebar(
            sidebar,
            "祭",
            "Omatsuri",
            "kuro-ui backbone",
            &nav,
            &mut self.tab,
            info.breakpoint,
            &format!("{} · {:.0}%", info.breakpoint.label(), info.scale * 100.0),
        );

        let pad = if info.breakpoint == Breakpoint::Compact { 14.0 } else { 22.0 };
        let content = main_area.inset(pad);
        match self.tab {
            0 => self.render_overview(ui, content, info),
            1 => self.render_components(ui, content, info),
            2 => self.render_table(ui, content),
            _ => self.render_themes(ui, content, info),
        }
    }
}

fn main() {
    let _ = run(DemoApp::default());
}
