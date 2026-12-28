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

#define KURO_UI_ABI_VERSION 1u

typedef enum KuroThemePreset {
    KURO_THEME_OMATSURI_NIGHT = 0,
    KURO_THEME_OMATSURI_WASHI = 1,
    KURO_THEME_SYSTEM         = 2,
    KURO_THEME_NATIVE_DARK    = 3,
    KURO_THEME_CRISP_LIGHT    = 4,
    KURO_THEME_GRAPHITE       = 5,
    KURO_THEME_TOKYO_NIGHT    = 6
} KuroThemePreset;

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

uint32_t kuro_abi_version(void);
const char* kuro_version(void);
bool kuro_detect_os_dark_mode(void);
KuroBreakpoint kuro_breakpoint_for_width(float width_dip);
float kuro_sidebar_width_for_breakpoint(KuroBreakpoint bp);
uint32_t kuro_grid_columns_for_breakpoint(KuroBreakpoint bp, uint32_t max_cols);
bool kuro_resolve_theme_colors(KuroThemePreset preset, KuroColorTokens* out_colors, bool* out_is_dark);
char* kuro_export_theme_toml(KuroThemePreset preset);
void kuro_free_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* KURO_UI_H */
