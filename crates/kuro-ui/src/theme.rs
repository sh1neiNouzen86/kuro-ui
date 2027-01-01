use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
#[cfg(target_os = "windows")]
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub const fn hex(rgb: u32) -> Self {
        Self::rgb(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        )
    }

    pub fn from_hex_str(s: &str) -> Option<Self> {
        let clean = s.trim().trim_start_matches('#');
        if clean.len() == 6 {
            let v = u32::from_str_radix(clean, 16).ok()?;
            Some(Self::hex(v))
        } else if clean.len() == 8 {
            let v = u32::from_str_radix(clean, 16).ok()?;
            Some(Self::rgba(
                ((v >> 24) & 0xFF) as u8,
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
            ))
        } else {
            None
        }
    }

    pub fn to_hex_string(self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    pub fn with_alpha(self, alpha: f32) -> Self {
        Self {
            a: alpha.clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    pub fn lighten(self, amount: f32) -> Self {
        self.lerp(Color::rgb(255, 255, 255), amount)
    }

    pub fn darken(self, amount: f32) -> Self {
        self.lerp(Color::rgb(0, 0, 0), amount)
    }

    pub fn luminance(self) -> f32 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    /// Packed 0xAABBGGRR DWORD for Win10 DWM SetWindowCompositionAttribute Acrylic tint.
    pub fn to_abgr_u32(self) -> u32 {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u32;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u32;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u32;
        let a = (self.a.clamp(0.0, 1.0) * 255.0).round() as u32;
        (a << 24) | (b << 16) | (g << 8) | r
    }

    #[cfg(target_os = "windows")]
    pub fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }
}

/// Restrained semantic color tokens.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ColorTokens {
    pub bg_canvas: Color,
    pub bg_sidebar: Color,
    pub bg_surface: Color,
    pub bg_subtle: Color,
    pub bg_hover: Color,
    pub bg_active: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_fg: Color,
    pub accent_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SpacingTokens {
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
    pub xxl: f32,
}

impl Default for SpacingTokens {
    fn default() -> Self {
        Self {
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 20.0,
            xxl: 28.0,
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RadiusTokens {
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub pill: f32,
}

impl Default for RadiusTokens {
    fn default() -> Self {
        // Authentic Win10 Fluent crisp geometry (2px controls, 4px containers)
        Self {
            sm: 2.0,
            md: 4.0,
            lg: 6.0,
            pill: 999.0,
        }
    }
}

/// Top-level shell chrome layout driven directly by the active theme.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChromeStyle {
    /// Windows 10 Fluent NavigationView: full-height Acrylic left pane extending into the titlebar,
    /// collapsible via hamburger to a 48dp icon rail, with gliding 3px vertical accent indicator.
    FluentNavView = 0,
    /// Flat pro-tool / editorial top tab strip (Zed / Omatsuri Sumi & Washi).
    TopTabStrip = 1,
}

/// Surface material & backdrop behavior driven directly by the active theme.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackdropEffect {
    /// True Windows 10 DWM Acrylic blur-behind + tint + micro-noise grain (graceful fallback on Win7).
    Acrylic = 0,
    /// Subtle warm paper / sumi ink surface grain without glass transparency.
    PaperGrain = 1,
    /// Pure opaque flat pro-tool surfaces (zero blur, zero noise).
    Flat = 2,
}

/// Theme-owned layout geometry tokens — changing theme reshapes shell layout & density, not just colors.
#[repr(C)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct LayoutTokens {
    pub chrome: ChromeStyle,
    pub titlebar_height: f32,
    pub nav_width_expanded: f32,
    pub nav_width_compact: f32,
    pub inspector_width: f32,
    pub row_height: f32,
    pub header_height: f32,
    pub pane_padding: f32,
    pub status_bar_height: f32,
}

impl LayoutTokens {
    pub const fn win10_fluent() -> Self {
        Self {
            chrome: ChromeStyle::FluentNavView,
            titlebar_height: 32.0,
            nav_width_expanded: 224.0,
            nav_width_compact: 48.0,
            inspector_width: 256.0,
            row_height: 40.0,
            header_height: 70.0,
            pane_padding: 20.0,
            status_bar_height: 26.0,
        }
    }

    pub const fn omatsuri_editorial() -> Self {
        Self {
            chrome: ChromeStyle::TopTabStrip,
            titlebar_height: 32.0,
            nav_width_expanded: 224.0,
            nav_width_compact: 52.0,
            inspector_width: 268.0,
            row_height: 36.0,
            header_height: 60.0,
            pane_padding: 18.0,
            status_bar_height: 24.0,
        }
    }

    pub const fn zed_compact() -> Self {
        Self {
            chrome: ChromeStyle::TopTabStrip,
            titlebar_height: 30.0,
            nav_width_expanded: 212.0,
            nav_width_compact: 48.0,
            inspector_width: 256.0,
            row_height: 30.0,
            header_height: 52.0,
            pane_padding: 14.0,
            status_bar_height: 22.0,
        }
    }
}

impl Default for LayoutTokens {
    fn default() -> Self {
        Self::win10_fluent()
    }
}

/// Theme-owned visual effects & motion tokens (Light, Depth, Material, Motion).
#[repr(C)]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EffectTokens {
    pub backdrop: BackdropEffect,
    /// Opacity of the Acrylic navigation pane over the DWM blurred desktop (0.55..0.92).
    pub acrylic_tint_opacity: f32,
    /// Procedural micro-noise texture opacity (0.0..0.06).
    pub noise_opacity: f32,
    /// Enables Windows 10 Fluent Reveal Highlight (cursor-tracked radial border glow & hover spotlight).
    pub reveal_highlight: bool,
    /// Proximity radius (in DIPs) for Reveal border illumination across neighboring controls.
    pub reveal_border_radius: f32,
    /// Spotlight radius (in DIPs) for Reveal surface fill on hovered controls.
    pub reveal_fill_radius: f32,
    /// Peak opacity of the Reveal border glow.
    pub reveal_border_alpha: f32,
    /// Peak opacity of the Reveal hover fill spotlight.
    pub reveal_fill_alpha: f32,
    /// Subtle ambient drop shadow under elevated panels/cards.
    pub depth_shadows: bool,
    /// Exponential damping speed for Fluent animations (higher = snappier).
    pub motion_speed: f32,
    /// Vertical entrance slide distance (in DIPs) when switching views.
    pub entrance_offset: f32,
}

impl EffectTokens {
    pub const fn win10_fluent_dark() -> Self {
        Self {
            backdrop: BackdropEffect::Acrylic,
            acrylic_tint_opacity: 0.76,
            noise_opacity: 0.016,
            reveal_highlight: true,
            reveal_border_radius: 96.0,
            reveal_fill_radius: 144.0,
            reveal_border_alpha: 0.48,
            reveal_fill_alpha: 0.15,
            depth_shadows: true,
            motion_speed: 16.0,
            entrance_offset: 14.0,
        }
    }

    pub const fn win10_fluent_light() -> Self {
        Self {
            backdrop: BackdropEffect::Acrylic,
            acrylic_tint_opacity: 0.82,
            noise_opacity: 0.014,
            reveal_highlight: true,
            reveal_border_radius: 96.0,
            reveal_fill_radius: 144.0,
            reveal_border_alpha: 0.34,
            reveal_fill_alpha: 0.11,
            depth_shadows: true,
            motion_speed: 16.0,
            entrance_offset: 14.0,
        }
    }

    pub const fn omatsuri_paper(dark: bool) -> Self {
        Self {
            backdrop: BackdropEffect::PaperGrain,
            acrylic_tint_opacity: 1.0,
            noise_opacity: if dark { 0.022 } else { 0.018 },
            reveal_highlight: false,
            reveal_border_radius: 64.0,
            reveal_fill_radius: 96.0,
            reveal_border_alpha: 0.18,
            reveal_fill_alpha: 0.06,
            depth_shadows: false,
            motion_speed: 12.0,
            entrance_offset: 8.0,
        }
    }

    pub const fn zed_flat() -> Self {
        Self {
            backdrop: BackdropEffect::Flat,
            acrylic_tint_opacity: 1.0,
            noise_opacity: 0.0,
            reveal_highlight: false,
            reveal_border_radius: 0.0,
            reveal_fill_radius: 0.0,
            reveal_border_alpha: 0.0,
            reveal_fill_alpha: 0.0,
            depth_shadows: false,
            motion_speed: 26.0,
            entrance_offset: 0.0,
        }
    }
}

impl Default for EffectTokens {
    fn default() -> Self {
        Self::win10_fluent_dark()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ThemePreset {
    /// Authentic Windows 10 Fluent Design Dark (Acrylic NavigationView + Reveal Highlight + Motion).
    Win10FluentDark = 0,
    /// Authentic Windows 10 Fluent Design Light (Light Acrylic NavigationView + Reveal Highlight).
    Win10FluentLight = 1,
    /// Quiet Sumi Ink × surgical Torii vermilion seal (Omatsuri editorial dark).
    OmatsuriSumi = 2,
    /// Muji / Washi handmade paper × Sumi ink × single vermilion hanko seal.
    OmatsuriWashi = 3,
    /// Authentic Zed Pro Tool Dark (flat dense split-panes, zero blur).
    ZedDark = 4,
    /// Follows Windows Dark / Light mode + Windows System Accent automatically.
    System = 5,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 6] = [
        ThemePreset::Win10FluentDark,
        ThemePreset::Win10FluentLight,
        ThemePreset::OmatsuriSumi,
        ThemePreset::OmatsuriWashi,
        ThemePreset::ZedDark,
        ThemePreset::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::Win10FluentDark => "Win10 Fluent Dark",
            ThemePreset::Win10FluentLight => "Win10 Fluent Light",
            ThemePreset::OmatsuriSumi => "Omatsuri Sumi",
            ThemePreset::OmatsuriWashi => "Omatsuri Washi",
            ThemePreset::ZedDark => "Zed Dark",
            ThemePreset::System => "System Fluent Auto",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ThemePreset::Win10FluentDark => "Acrylic NavView · Reveal · Depth",
            ThemePreset::Win10FluentLight => "Light Acrylic · Reveal · Depth",
            ThemePreset::OmatsuriSumi => "Top Tabs · Sumi Grain · Calm",
            ThemePreset::OmatsuriWashi => "Top Tabs · Washi Paper · Calm",
            ThemePreset::ZedDark => "Compact Tabs · Flat · Snappy",
            ThemePreset::System => "OS Dark/Light + DWM Accent",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemePreset::Win10FluentDark => "win10-fluent-dark",
            ThemePreset::Win10FluentLight => "win10-fluent-light",
            ThemePreset::OmatsuriSumi => "omatsuri-sumi",
            ThemePreset::OmatsuriWashi => "omatsuri-washi",
            ThemePreset::ZedDark => "zed-dark",
            ThemePreset::System => "system",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub is_dark: bool,
    pub bg_canvas: String,
    pub bg_sidebar: String,
    pub bg_surface: String,
    pub bg_subtle: String,
    pub bg_hover: String,
    pub bg_active: String,
    pub border: String,
    pub border_strong: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub accent: String,
    pub accent_hover: String,
    pub accent_fg: String,
    pub accent_secondary: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    #[serde(default)]
    pub space: SpacingTokens,
    #[serde(default)]
    pub radius: RadiusTokens,
    #[serde(default)]
    pub layout: LayoutTokens,
    #[serde(default)]
    pub effects: EffectTokens,
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub preset: ThemePreset,
    pub is_dark: bool,
    pub colors: ColorTokens,
    pub space: SpacingTokens,
    pub radius: RadiusTokens,
    pub layout: LayoutTokens,
    pub effects: EffectTokens,
}

impl Theme {
    pub fn resolve(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::Win10FluentDark => Self::win10_fluent_dark(),
            ThemePreset::Win10FluentLight => Self::win10_fluent_light(),
            ThemePreset::OmatsuriSumi => Self::omatsuri_sumi(),
            ThemePreset::OmatsuriWashi => Self::omatsuri_washi(),
            ThemePreset::ZedDark => Self::zed_dark(),
            ThemePreset::System => {
                let mut t = if detect_os_dark_mode() {
                    Self::win10_fluent_dark()
                } else {
                    Self::win10_fluent_light()
                };
                t.preset = ThemePreset::System;
                if let Some(os_accent) = detect_os_accent_color() {
                    t = t.with_accent(os_accent);
                }
                t
            }
        }
    }

    /// Re-tints primary & hover accents cleanly while preserving contrast for foreground text.
    pub fn with_accent(mut self, accent: Color) -> Self {
        let adjusted = if self.is_dark && accent.luminance() < 0.25 {
            accent.lighten(0.22)
        } else if !self.is_dark && accent.luminance() > 0.65 {
            accent.darken(0.22)
        } else {
            accent
        };
        self.colors.accent = adjusted;
        self.colors.accent_hover = if self.is_dark {
            adjusted.lighten(0.14)
        } else {
            adjusted.darken(0.12)
        };
        self.colors.accent_fg = if adjusted.luminance() > 0.56 {
            Color::hex(0x111111)
        } else {
            Color::hex(0xFFFFFF)
        };
        self.colors.accent_secondary = adjusted.lighten(0.28);
        self
    }

    /// Authentic Windows 10 Fluent Design System Dark:
    /// Deep #171717 canvas, Acrylic #1F1F1F navigation pane, crisp 2px/4px geometry,
    /// Reveal Highlight light borders, and classic Fluent Azure #0078D4 / #429CE3 accent.
    pub fn win10_fluent_dark() -> Self {
        Self {
            preset: ThemePreset::Win10FluentDark,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x171717),
                bg_sidebar: Color::hex(0x1F1F1F),
                bg_surface: Color::hex(0x222222),
                bg_subtle: Color::hex(0x2B2B2B),
                bg_hover: Color::hex(0x333333),
                bg_active: Color::hex(0x3D3D3D),
                border: Color::hex(0x323232),
                border_strong: Color::hex(0x5A5A5A),
                text_primary: Color::hex(0xFFFFFF),
                text_secondary: Color::hex(0xC2C2C2),
                text_muted: Color::hex(0x8A8A8A),
                accent: Color::hex(0x0078D4),
                accent_hover: Color::hex(0x2891E3),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x4CC2FF),
                success: Color::hex(0x10893E),
                warning: Color::hex(0xFFB900),
                danger: Color::hex(0xE81123),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens {
                sm: 2.0,
                md: 3.0,
                lg: 4.0,
                pill: 999.0,
            },
            layout: LayoutTokens::win10_fluent(),
            effects: EffectTokens::win10_fluent_dark(),
        }
    }

    /// Authentic Windows 10 Fluent Design System Light:
    /// Crisp #FFFFFF canvas, translucent Acrylic #E8E8E8 navigation pane,
    /// sharp 2px/4px geometry, dark-tinted Reveal Highlight borders, and Fluent Blue #0078D4.
    pub fn win10_fluent_light() -> Self {
        Self {
            preset: ThemePreset::Win10FluentLight,
            is_dark: false,
            colors: ColorTokens {
                bg_canvas: Color::hex(0xFFFFFF),
                bg_sidebar: Color::hex(0xF2F2F2),
                bg_surface: Color::hex(0xF7F7F7),
                bg_subtle: Color::hex(0xEBEBEB),
                bg_hover: Color::hex(0xE0E0E0),
                bg_active: Color::hex(0xD2D2D2),
                border: Color::hex(0xD9D9D9),
                border_strong: Color::hex(0x9A9A9A),
                text_primary: Color::hex(0x000000),
                text_secondary: Color::hex(0x555555),
                text_muted: Color::hex(0x767676),
                accent: Color::hex(0x0078D4),
                accent_hover: Color::hex(0x106EBE),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x005A9E),
                success: Color::hex(0x107C10),
                warning: Color::hex(0x9D5D00),
                danger: Color::hex(0xE81123),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens {
                sm: 2.0,
                md: 3.0,
                lg: 4.0,
                pill: 999.0,
            },
            layout: LayoutTokens::win10_fluent(),
            effects: EffectTokens::win10_fluent_light(),
        }
    }

    /// Quiet Japanese Sumi ink & cedar charcoal with a single restrained vermilion seal.
    pub fn omatsuri_sumi() -> Self {
        Self {
            preset: ThemePreset::OmatsuriSumi,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x131211),
                bg_sidebar: Color::hex(0x181715),
                bg_surface: Color::hex(0x1D1B19),
                bg_subtle: Color::hex(0x23201D),
                bg_hover: Color::hex(0x2A2723),
                bg_active: Color::hex(0x322E29),
                border: Color::hex(0x2A2723),
                border_strong: Color::hex(0x3D3832),
                text_primary: Color::hex(0xEAE4DC),
                text_secondary: Color::hex(0x9E968B),
                text_muted: Color::hex(0x69635B),
                accent: Color::hex(0xD94A2E),
                accent_hover: Color::hex(0xE6593D),
                accent_fg: Color::hex(0xFFFDF9),
                accent_secondary: Color::hex(0xD6A154),
                success: Color::hex(0x6BA368),
                warning: Color::hex(0xD6A154),
                danger: Color::hex(0xD64949),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens {
                sm: 3.0,
                md: 5.0,
                lg: 7.0,
                pill: 999.0,
            },
            layout: LayoutTokens::omatsuri_editorial(),
            effects: EffectTokens::omatsuri_paper(true),
        }
    }

    /// Muji / Washi editorial paper — serene, high-contrast, single hanko vermilion accent.
    pub fn omatsuri_washi() -> Self {
        Self {
            preset: ThemePreset::OmatsuriWashi,
            is_dark: false,
            colors: ColorTokens {
                bg_canvas: Color::hex(0xF8F6F1),
                bg_sidebar: Color::hex(0xF1EEE7),
                bg_surface: Color::hex(0xFFFFFF),
                bg_subtle: Color::hex(0xEBE7DE),
                bg_hover: Color::hex(0xE4DFD4),
                bg_active: Color::hex(0xDCD6C9),
                border: Color::hex(0xE2DDD2),
                border_strong: Color::hex(0xCBC4B6),
                text_primary: Color::hex(0x1B1917),
                text_secondary: Color::hex(0x635D54),
                text_muted: Color::hex(0x91897E),
                accent: Color::hex(0xC4381E),
                accent_hover: Color::hex(0xAD2E17),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0xA67021),
                success: Color::hex(0x3A7738),
                warning: Color::hex(0xA67021),
                danger: Color::hex(0xBA2D2D),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens {
                sm: 3.0,
                md: 5.0,
                lg: 7.0,
                pill: 999.0,
            },
            layout: LayoutTokens::omatsuri_editorial(),
            effects: EffectTokens::omatsuri_paper(false),
        }
    }

    /// Authentic Zed Pro Tool Dark — flat compact split-panes, slate hairlines, zero blur.
    pub fn zed_dark() -> Self {
        Self {
            preset: ThemePreset::ZedDark,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x1E2025),
                bg_sidebar: Color::hex(0x191B20),
                bg_surface: Color::hex(0x23262D),
                bg_subtle: Color::hex(0x282C34),
                bg_hover: Color::hex(0x2E333D),
                bg_active: Color::hex(0x353B47),
                border: Color::hex(0x2E333D),
                border_strong: Color::hex(0x414856),
                text_primary: Color::hex(0xDCE0E8),
                text_secondary: Color::hex(0x8E96A6),
                text_muted: Color::hex(0x5E6575),
                accent: Color::hex(0x6C9EF8),
                accent_hover: Color::hex(0x82AEFA),
                accent_fg: Color::hex(0x14171D),
                accent_secondary: Color::hex(0xE5C07B),
                success: Color::hex(0x7EC17E),
                warning: Color::hex(0xE5C07B),
                danger: Color::hex(0xE06C75),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens {
                sm: 2.0,
                md: 3.0,
                lg: 4.0,
                pill: 999.0,
            },
            layout: LayoutTokens::zed_compact(),
            effects: EffectTokens::zed_flat(),
        }
    }

    pub fn to_toml_string(&self, name: &str) -> Result<String, toml::ser::Error> {
        let tf = ThemeFile {
            name: name.to_string(),
            is_dark: self.is_dark,
            bg_canvas: self.colors.bg_canvas.to_hex_string(),
            bg_sidebar: self.colors.bg_sidebar.to_hex_string(),
            bg_surface: self.colors.bg_surface.to_hex_string(),
            bg_subtle: self.colors.bg_subtle.to_hex_string(),
            bg_hover: self.colors.bg_hover.to_hex_string(),
            bg_active: self.colors.bg_active.to_hex_string(),
            border: self.colors.border.to_hex_string(),
            border_strong: self.colors.border_strong.to_hex_string(),
            text_primary: self.colors.text_primary.to_hex_string(),
            text_secondary: self.colors.text_secondary.to_hex_string(),
            text_muted: self.colors.text_muted.to_hex_string(),
            accent: self.colors.accent.to_hex_string(),
            accent_hover: self.colors.accent_hover.to_hex_string(),
            accent_fg: self.colors.accent_fg.to_hex_string(),
            accent_secondary: self.colors.accent_secondary.to_hex_string(),
            success: self.colors.success.to_hex_string(),
            warning: self.colors.warning.to_hex_string(),
            danger: self.colors.danger.to_hex_string(),
            space: self.space,
            radius: self.radius,
            layout: self.layout,
            effects: self.effects,
        };
        toml::to_string_pretty(&tf)
    }

    pub fn from_toml_str(s: &str) -> Result<Self, String> {
        let tf: ThemeFile = toml::from_str(s).map_err(|e| e.to_string())?;
        let parse = |name: &str, v: &str| {
            Color::from_hex_str(v).ok_or_else(|| format!("invalid hex color for '{}': '{}'", name, v))
        };
        Ok(Self {
            preset: ThemePreset::Win10FluentDark,
            is_dark: tf.is_dark,
            colors: ColorTokens {
                bg_canvas: parse("bg_canvas", &tf.bg_canvas)?,
                bg_sidebar: parse("bg_sidebar", &tf.bg_sidebar)?,
                bg_surface: parse("bg_surface", &tf.bg_surface)?,
                bg_subtle: parse("bg_subtle", &tf.bg_subtle)?,
                bg_hover: parse("bg_hover", &tf.bg_hover)?,
                bg_active: parse("bg_active", &tf.bg_active)?,
                border: parse("border", &tf.border)?,
                border_strong: parse("border_strong", &tf.border_strong)?,
                text_primary: parse("text_primary", &tf.text_primary)?,
                text_secondary: parse("text_secondary", &tf.text_secondary)?,
                text_muted: parse("text_muted", &tf.text_muted)?,
                accent: parse("accent", &tf.accent)?,
                accent_hover: parse("accent_hover", &tf.accent_hover)?,
                accent_fg: parse("accent_fg", &tf.accent_fg)?,
                accent_secondary: parse("accent_secondary", &tf.accent_secondary)?,
                success: parse("success", &tf.success)?,
                warning: parse("warning", &tf.warning)?,
                danger: parse("danger", &tf.danger)?,
            },
            space: tf.space,
            radius: tf.radius,
            layout: tf.layout,
            effects: tf.effects,
        })
    }

    pub fn load_file(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::from_toml_str(&text)
    }
}

#[cfg(target_os = "windows")]
pub fn detect_os_dark_mode() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        let subkey = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = RegQueryValueExW(
            hkey,
            w!("AppsUseLightTheme"),
            None,
            None,
            Some(&mut value as *mut u32 as *mut u8),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        ok && value == 0
    }
}

#[cfg(not(target_os = "windows"))]
pub fn detect_os_dark_mode() -> bool {
    if let Some(bg) = read_omarchy_color("background") {
        return bg.luminance() < 0.45;
    }
    if let Ok(gtk) = std::env::var("GTK_THEME") {
        if gtk.to_ascii_lowercase().contains("light") {
            return false;
        }
    }
    true
}

/// Reads the live OS Accent Color (Win32 DWM AccentColor on Windows, Omarchy colors.toml on Linux).
#[cfg(target_os = "windows")]
pub fn detect_os_accent_color() -> Option<Color> {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        let subkey = w!("Software\\Microsoft\\Windows\\DWM");
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey, 0, KEY_READ, &mut hkey).is_err() {
            return None;
        }
        let mut abgr: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = RegQueryValueExW(
            hkey,
            w!("AccentColor"),
            None,
            None,
            Some(&mut abgr as *mut u32 as *mut u8),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !ok || abgr == 0 {
            return None;
        }
        let r = (abgr & 0xFF) as u8;
        let g = ((abgr >> 8) & 0xFF) as u8;
        let b = ((abgr >> 16) & 0xFF) as u8;
        Some(Color::rgb(r, g, b))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn detect_os_accent_color() -> Option<Color> {
    read_omarchy_color("accent").or_else(|| read_omarchy_color("color4"))
}

#[cfg(not(target_os = "windows"))]
fn read_omarchy_color(key: &str) -> Option<Color> {
    let home = std::env::var_os("HOME")?;
    let candidates = [
        std::path::PathBuf::from(&home).join(".config/omarchy/current/theme/colors.toml"),
        std::path::PathBuf::from(&home).join(".config/omarchy/themed/colors.toml"),
    ];
    for path in candidates {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = toml::from_str::<toml::Value>(&text) else {
            continue;
        };
        if let Some(hex) = val.get(key).and_then(|v| v.as_str()) {
            if let Some(c) = Color::from_hex_str(hex) {
                return Some(c);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fluent_theme_toml_roundtrip() {
        let t = Theme::win10_fluent_dark();
        let s = t.to_toml_string("Win10 Fluent Dark").unwrap();
        let parsed = Theme::from_toml_str(&s).unwrap();
        assert!(parsed.is_dark);
        assert_eq!(parsed.layout.chrome, ChromeStyle::FluentNavView);
        assert_eq!(parsed.effects.backdrop, BackdropEffect::Acrylic);
        assert!(parsed.effects.reveal_highlight);
        assert_eq!(parsed.colors.accent.to_hex_string(), "#0078D4");
    }

    #[test]
    fn theme_layout_differs_by_preset() {
        let fluent = Theme::win10_fluent_dark();
        let zed = Theme::zed_dark();
        assert_eq!(fluent.layout.chrome, ChromeStyle::FluentNavView);
        assert_eq!(zed.layout.chrome, ChromeStyle::TopTabStrip);
        assert!(fluent.effects.reveal_highlight);
        assert!(!zed.effects.reveal_highlight);
    }
}
