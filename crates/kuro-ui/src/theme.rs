use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

/// Normalized RGBA color (0.0..=1.0).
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

    pub fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }
}

/// Semantic color tokens — never hardcode raw hex in views.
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
            xl: 24.0,
            xxl: 32.0,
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
        Self {
            sm: 5.0,
            md: 8.0,
            lg: 12.0,
            pill: 999.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ThemePreset {
    /// Omatsuri Festival Night — Sumi ink, Torii vermilion, Chōchin lantern gold, warm washi text.
    OmatsuriNight = 0,
    /// Omatsuri Festival Washi — Warm handmade washi paper, sumi ink, torii vermilion.
    OmatsuriWashi = 1,
    /// Follows Windows Dark / Light mode automatically (Omatsuri Night <-> Omatsuri Washi).
    System = 2,
    /// Neutral Fluent/Linear dark slate.
    NativeDark = 3,
    /// Clean neutral daylight alabaster.
    CrispLight = 4,
    /// macOS Pro graphite dark.
    Graphite = 5,
    /// Omarchy / Tokyo Night obsidian.
    TokyoNight = 6,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 7] = [
        ThemePreset::OmatsuriNight,
        ThemePreset::OmatsuriWashi,
        ThemePreset::System,
        ThemePreset::NativeDark,
        ThemePreset::CrispLight,
        ThemePreset::Graphite,
        ThemePreset::TokyoNight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::OmatsuriNight => "Omatsuri Night",
            ThemePreset::OmatsuriWashi => "Omatsuri Washi",
            ThemePreset::System => "System (Auto)",
            ThemePreset::NativeDark => "Native Dark",
            ThemePreset::CrispLight => "Crisp Light",
            ThemePreset::Graphite => "macOS Graphite",
            ThemePreset::TokyoNight => "Tokyo Night",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemePreset::OmatsuriNight => "omatsuri-night",
            ThemePreset::OmatsuriWashi => "omatsuri-washi",
            ThemePreset::System => "system",
            ThemePreset::NativeDark => "native-dark",
            ThemePreset::CrispLight => "crisp-light",
            ThemePreset::Graphite => "graphite",
            ThemePreset::TokyoNight => "tokyo-night",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Configurable TOML representation for custom or user-edited themes.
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
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub preset: ThemePreset,
    pub is_dark: bool,
    pub colors: ColorTokens,
    pub space: SpacingTokens,
    pub radius: RadiusTokens,
}

impl Theme {
    pub fn resolve(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::OmatsuriNight => Self::omatsuri_night(),
            ThemePreset::OmatsuriWashi => Self::omatsuri_washi(),
            ThemePreset::System => {
                let mut t = if detect_os_dark_mode() {
                    Self::omatsuri_night()
                } else {
                    Self::omatsuri_washi()
                };
                t.preset = ThemePreset::System;
                t
            }
            ThemePreset::NativeDark => Self::native_dark(),
            ThemePreset::CrispLight => Self::crisp_light(),
            ThemePreset::Graphite => Self::graphite(),
            ThemePreset::TokyoNight => Self::tokyo_night(),
        }
    }

    /// Signature Omatsuri Festival Night: Sumi ink × Torii vermilion × Chōchin lantern gold.
    pub fn omatsuri_night() -> Self {
        Self {
            preset: ThemePreset::OmatsuriNight,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x141210),
                bg_sidebar: Color::hex(0x1A1714),
                bg_surface: Color::hex(0x201C18),
                bg_subtle: Color::hex(0x28231D),
                bg_hover: Color::hex(0x312A23),
                bg_active: Color::hex(0x3D342B),
                border: Color::hex(0x383028),
                border_strong: Color::hex(0x4F4337),
                text_primary: Color::hex(0xF5EFE6),
                text_secondary: Color::hex(0xBBAEA0),
                text_muted: Color::hex(0x7E7266),
                accent: Color::hex(0xE04F33),        // Torii Vermilion (Shu-iro)
                accent_hover: Color::hex(0xEE6146),
                accent_fg: Color::hex(0xFFFDF9),
                accent_secondary: Color::hex(0xE8A849), // Chōchin Lantern Gold
                success: Color::hex(0x6FAF6B),       // Matcha Moss
                warning: Color::hex(0xE8A849),       // Warm Lantern Amber
                danger: Color::hex(0xD94141),        // Festival Crimson
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    /// Signature Omatsuri Festival Washi: Warm handmade paper × Sumi ink × Torii vermilion.
    pub fn omatsuri_washi() -> Self {
        Self {
            preset: ThemePreset::OmatsuriWashi,
            is_dark: false,
            colors: ColorTokens {
                bg_canvas: Color::hex(0xF7F3EC),
                bg_sidebar: Color::hex(0xEFE9DF),
                bg_surface: Color::hex(0xFFFDF9),
                bg_subtle: Color::hex(0xEBE3D7),
                bg_hover: Color::hex(0xE3D9CA),
                bg_active: Color::hex(0xD8CCB9),
                border: Color::hex(0xDDD3C4),
                border_strong: Color::hex(0xC4B6A1),
                text_primary: Color::hex(0x1C1814),
                text_secondary: Color::hex(0x5E5448),
                text_muted: Color::hex(0x8D8071),
                accent: Color::hex(0xC93B21),        // Deep Torii Vermilion
                accent_hover: Color::hex(0xB3311A),
                accent_fg: Color::hex(0xFFFDF9),
                accent_secondary: Color::hex(0xB87A1E), // Antique Gold
                success: Color::hex(0x3D7A3A),
                warning: Color::hex(0xB87A1E),
                danger: Color::hex(0xC22E2E),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    pub fn native_dark() -> Self {
        Self {
            preset: ThemePreset::NativeDark,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x131417),
                bg_sidebar: Color::hex(0x181A1F),
                bg_surface: Color::hex(0x1C1E24),
                bg_subtle: Color::hex(0x23262E),
                bg_hover: Color::hex(0x2A2E38),
                bg_active: Color::hex(0x323744),
                border: Color::hex(0x2C303A),
                border_strong: Color::hex(0x3E4452),
                text_primary: Color::hex(0xF1F3F7),
                text_secondary: Color::hex(0xA1A7B5),
                text_muted: Color::hex(0x6E7485),
                accent: Color::hex(0x3B82F6),
                accent_hover: Color::hex(0x2563EB),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x38BDF8),
                success: Color::hex(0x22C55E),
                warning: Color::hex(0xEAB308),
                danger: Color::hex(0xEF4444),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    pub fn crisp_light() -> Self {
        Self {
            preset: ThemePreset::CrispLight,
            is_dark: false,
            colors: ColorTokens {
                bg_canvas: Color::hex(0xF5F6F8),
                bg_sidebar: Color::hex(0xECEEF2),
                bg_surface: Color::hex(0xFFFFFF),
                bg_subtle: Color::hex(0xF0F2F5),
                bg_hover: Color::hex(0xE4E7EE),
                bg_active: Color::hex(0xD8DCE6),
                border: Color::hex(0xDFE2EA),
                border_strong: Color::hex(0xC5CAD6),
                text_primary: Color::hex(0x15171C),
                text_secondary: Color::hex(0x525866),
                text_muted: Color::hex(0x838A9B),
                accent: Color::hex(0x2563EB),
                accent_hover: Color::hex(0x1D4ED8),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x0284C7),
                success: Color::hex(0x16A34A),
                warning: Color::hex(0xCA8A04),
                danger: Color::hex(0xDC2626),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    pub fn graphite() -> Self {
        Self {
            preset: ThemePreset::Graphite,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x1B1C1E),
                bg_sidebar: Color::hex(0x212226),
                bg_surface: Color::hex(0x26282C),
                bg_subtle: Color::hex(0x2E3036),
                bg_hover: Color::hex(0x363940),
                bg_active: Color::hex(0x40434C),
                border: Color::hex(0x363840),
                border_strong: Color::hex(0x4B4E59),
                text_primary: Color::hex(0xECEEF2),
                text_secondary: Color::hex(0xA6AAB4),
                text_muted: Color::hex(0x767A84),
                accent: Color::hex(0x0A84FF),
                accent_hover: Color::hex(0x409CFF),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x64D2FF),
                success: Color::hex(0x30D158),
                warning: Color::hex(0xFFD60A),
                danger: Color::hex(0xFF453A),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            preset: ThemePreset::TokyoNight,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x1A1B26),
                bg_sidebar: Color::hex(0x16161E),
                bg_surface: Color::hex(0x1F2335),
                bg_subtle: Color::hex(0x24283B),
                bg_hover: Color::hex(0x292E42),
                bg_active: Color::hex(0x33467C),
                border: Color::hex(0x313752),
                border_strong: Color::hex(0x414868),
                text_primary: Color::hex(0xC0CAF5),
                text_secondary: Color::hex(0xA9B1D6),
                text_muted: Color::hex(0x565F89),
                accent: Color::hex(0x7AA2F7),
                accent_hover: Color::hex(0x89B4FA),
                accent_fg: Color::hex(0x16161E),
                accent_secondary: Color::hex(0xBB9AF7),
                success: Color::hex(0x9ECE6A),
                warning: Color::hex(0xE0AF68),
                danger: Color::hex(0xF7768E),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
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
        };
        toml::to_string_pretty(&tf)
    }

    pub fn from_toml_str(s: &str) -> Result<Self, String> {
        let tf: ThemeFile = toml::from_str(s).map_err(|e| e.to_string())?;
        let parse = |name: &str, v: &str| {
            Color::from_hex_str(v).ok_or_else(|| format!("invalid hex color for '{}': '{}'", name, v))
        };
        Ok(Self {
            preset: ThemePreset::OmatsuriNight,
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
        })
    }

    pub fn load_file(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::from_toml_str(&text)
    }
}

/// Detects Windows 10/11 dark mode via HKCU Personalize registry; cleanly returns false on Windows 7.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omatsuri_theme_toml_roundtrip() {
        let t = Theme::omatsuri_night();
        let s = t.to_toml_string("Omatsuri Night").unwrap();
        let parsed = Theme::from_toml_str(&s).unwrap();
        assert_eq!(parsed.is_dark, true);
        assert_eq!(parsed.colors.accent.to_hex_string(), "#E04F33");
        assert_eq!(parsed.colors.accent_secondary.to_hex_string(), "#E8A849");
    }
}
