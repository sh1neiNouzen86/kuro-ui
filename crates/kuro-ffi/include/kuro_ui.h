/*
 * kuro_ui.h — Stable C99 / C++ ABI for the kuro-ui Adaptive Desktop Design Backbone
 * MIT License © 2026 sh1neiNouzen86
 */

#ifndef KURO_UI_H
#define KURO_UI_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define KURO_UI_ABI_VERSION 2u

typedef enum KuroThemePreset {
    KURO_THEME_WIN10_FLUENT_DARK  = 0,
    KURO_THEME_WIN10_FLUENT_LIGHT = 1,
    KURO_THEME_OMATSURI_SUMI      = 2,
    KURO_THEME_OMATSURI_WASHI     = 3,
    KURO_THEME_ZED_DARK           = 4,
    KURO_THEME_SYSTEM             = 5
} KuroThemePreset;

typedef enum KuroChromeStyle {
    KURO_CHROME_FLUENT_NAV_VIEW = 0,
    KURO_CHROME_TOP_TAB_STRIP   = 1
} KuroChromeStyle;

typedef enum KuroBackdropEffect {
    KURO_BACKDROP_ACRYLIC     = 0,
    KURO_BACKDROP_PAPER_GRAIN = 1,
    KURO_BACKDROP_FLAT        = 2
} KuroBackdropEffect;

typedef enum KuroBreakpoint {
    KURO_BP_COMPACT  = 0,
    KURO_BP_MEDIUM   = 1,
    KURO_BP_EXPANDED = 2
} KuroBreakpoint;

typedef struct KuroColor {
    float r, g, b, a;
} KuroColor;

typedef struct KuroColorTokens {
    KuroColor bg_canvas;
    KuroColor bg_sidebar;
    KuroColor bg_surface;
    KuroColor bg_subtle;
    KuroColor bg_hover;
    KuroColor bg_active;
    KuroColor border;
    KuroColor border_strong;
    KuroColor text_primary;
    KuroColor text_secondary;
    KuroColor text_muted;
    KuroColor accent;
    KuroColor accent_hover;
    KuroColor accent_fg;
    KuroColor accent_secondary;
    KuroColor success;
    KuroColor warning;
    KuroColor danger;
} KuroColorTokens;

typedef struct KuroLayoutTokens {
    KuroChromeStyle chrome;
    float titlebar_height;
    float nav_width_expanded;
    float nav_width_compact;
    float inspector_width;
    float row_height;
    float header_height;
    float pane_padding;
    float status_bar_height;
} KuroLayoutTokens;

typedef struct KuroEffectTokens {
    KuroBackdropEffect backdrop;
    float acrylic_tint_opacity;
    float noise_opacity;
    bool reveal_highlight;
    float reveal_border_radius;
    float reveal_fill_radius;
    float reveal_border_alpha;
    float reveal_fill_alpha;
    bool depth_shadows;
    float motion_speed;
    float entrance_offset;
} KuroEffectTokens;

uint32_t kuro_abi_version(void);
const char* kuro_version(void);
bool kuro_detect_os_dark_mode(void);
KuroBreakpoint kuro_breakpoint_for_width(float width_dip);
float kuro_sidebar_width_for_breakpoint(KuroBreakpoint bp);
uint32_t kuro_grid_columns_for_breakpoint(KuroBreakpoint bp, uint32_t max_cols);
bool kuro_resolve_theme_colors(KuroThemePreset preset, KuroColorTokens* out_colors, bool* out_is_dark);
bool kuro_resolve_theme_layout_effects(
    KuroThemePreset preset,
    KuroLayoutTokens* out_layout,
    KuroEffectTokens* out_effects
);
char* kuro_export_theme_toml(KuroThemePreset preset);
void kuro_free_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* KURO_UI_H */
