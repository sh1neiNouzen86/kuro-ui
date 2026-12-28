use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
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

    pub fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }
}

/// Restrained semantic color tokens (95% quiet neutral, 5% surgical accent).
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
        // Crisp, restrained desktop radii (Zed / WinUI — not bubbly)
        Self {
            sm: 3.0,
            md: 5.0,
            lg: 7.0,
            pill: 999.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ThemePreset {
    /// Quiet Sumi Ink × surgical Torii vermilion seal (Omatsuri editorial dark).
    OmatsuriSumi = 0,
    /// Muji / Washi handmade paper × Sumi ink × single vermilion hanko seal.
    OmatsuriWashi = 1,
    /// Authentic Zed editor flat pro dark.
    ZedDark = 2,
    /// Authentic Windows 11 Photos / WinUI Mica Dark.
    WinUiDark = 3,
    /// Authentic Windows 11 Photos / WinUI Mica Light.
    WinUiLight = 4,
    /// Follows Windows Dark / Light mode automatically.
    System = 5,
}

impl ThemePreset {
    pub const ALL: [ThemePreset; 6] = [
        ThemePreset::OmatsuriSumi,
        ThemePreset::OmatsuriWashi,
        ThemePreset::ZedDark,
        ThemePreset::WinUiDark,
        ThemePreset::WinUiLight,
        ThemePreset::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::OmatsuriSumi => "Omatsuri Sumi",
            ThemePreset::OmatsuriWashi => "Omatsuri Washi",
            ThemePreset::ZedDark => "Zed Dark",
            ThemePreset::WinUiDark => "WinUI Dark",
            ThemePreset::WinUiLight => "WinUI Light",
            ThemePreset::System => "System Auto",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ThemePreset::OmatsuriSumi => "omatsuri-sumi",
            ThemePreset::OmatsuriWashi => "omatsuri-washi",
            ThemePreset::ZedDark => "zed-dark",
            ThemePreset::WinUiDark => "winui-dark",
            ThemePreset::WinUiLight => "winui-light",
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
            ThemePreset::OmatsuriSumi => Self::omatsuri_sumi(),
            ThemePreset::OmatsuriWashi => Self::omatsuri_washi(),
            ThemePreset::ZedDark => Self::zed_dark(),
            ThemePreset::WinUiDark => Self::winui_dark(),
            ThemePreset::WinUiLight => Self::winui_light(),
            ThemePreset::System => {
                let mut t = if detect_os_dark_mode() {
                    Self::winui_dark()
                } else {
                    Self::winui_light()
                };
                t.preset = ThemePreset::System;
                t
            }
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
                accent: Color::hex(0xD94A2E),        // Surgical Torii Vermilion seal
                accent_hover: Color::hex(0xE6593D),
                accent_fg: Color::hex(0xFFFDF9),
                accent_secondary: Color::hex(0xD6A154), // Muted warm gold
                success: Color::hex(0x6BA368),
                warning: Color::hex(0xD6A154),
                danger: Color::hex(0xD64949),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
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
            radius: RadiusTokens::default(),
        }
    }

    /// Authentic Zed Pro Tool Dark — flat split-panes, slate hairlines, crisp blue focus.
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
            radius: RadiusTokens::default(),
        }
    }

    /// Authentic Windows 11 Photos / WinUI 3 Fluent Dark.
    pub fn winui_dark() -> Self {
        Self {
            preset: ThemePreset::WinUiDark,
            is_dark: true,
            colors: ColorTokens {
                bg_canvas: Color::hex(0x1C1C1C),
                bg_sidebar: Color::hex(0x202020),
                bg_surface: Color::hex(0x272727),
                bg_subtle: Color::hex(0x2D2D2D),
                bg_hover: Color::hex(0x333333),
                bg_active: Color::hex(0x3B3B3B),
                border: Color::hex(0x333333),
                border_strong: Color::hex(0x474747),
                text_primary: Color::hex(0xF3F3F3),
                text_secondary: Color::hex(0xA6A6A6),
                text_muted: Color::hex(0x767676),
                accent: Color::hex(0x60CDFF),
                accent_hover: Color::hex(0x7AD6FF),
                accent_fg: Color::hex(0x0F0F0F),
                accent_secondary: Color::hex(0x99EBFF),
                success: Color::hex(0x6CCB5F),
                warning: Color::hex(0xFCE100),
                danger: Color::hex(0xFF99A4),
            },
            space: SpacingTokens::default(),
            radius: RadiusTokens::default(),
        }
    }

    /// Authentic Windows 11 Photos / WinUI 3 Fluent Light.
    pub fn winui_light() -> Self {
        Self {
            preset: ThemePreset::WinUiLight,
            is_dark: false,
            colors: ColorTokens {
                bg_canvas: Color::hex(0xF3F3F3),
                bg_sidebar: Color::hex(0xF9F9F9),
                bg_surface: Color::hex(0xFFFFFF),
                bg_subtle: Color::hex(0xEFEFEF),
                bg_hover: Color::hex(0xE9E9E9),
                bg_active: Color::hex(0xE0E0E0),
                border: Color::hex(0xE5E5E5),
                border_strong: Color::hex(0xCCCCCC),
                text_primary: Color::hex(0x1A1A1A),
                text_secondary: Color::hex(0x616161),
                text_muted: Color::hex(0x8C8C8C),
                accent: Color::hex(0x005FB8),
                accent_hover: Color::hex(0x1975C5),
                accent_fg: Color::hex(0xFFFFFF),
                accent_secondary: Color::hex(0x0078D4),
                success: Color::hex(0x0F7B0F),
                warning: Color::hex(0x9D5D00),
                danger: Color::hex(0xC42B1C),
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
            preset: ThemePreset::OmatsuriSumi,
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
        let t = Theme::omatsuri_sumi();
        let s = t.to_toml_string("Omatsuri Sumi").unwrap();
        let parsed = Theme::from_toml_str(&s).unwrap();
        assert!(parsed.is_dark);
        assert_eq!(parsed.colors.accent.to_hex_string(), "#D94A2E");
    }
}
