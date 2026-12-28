#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "kuro_ui.h"

int main(void) {
    assert(kuro_abi_version() == KURO_UI_ABI_VERSION);
    printf("[kuro-ui C ABI] v%s (ABI v%u)\n", kuro_version(), kuro_abi_version());

    assert(kuro_breakpoint_for_width(520.0f) == KURO_BP_COMPACT);
    assert(kuro_breakpoint_for_width(800.0f) == KURO_BP_MEDIUM);
    assert(kuro_breakpoint_for_width(1200.0f) == KURO_BP_EXPANDED);
    assert(kuro_grid_columns_for_breakpoint(KURO_BP_COMPACT, 3) == 1);
    assert(kuro_grid_columns_for_breakpoint(KURO_BP_EXPANDED, 3) == 3);

    KuroColorTokens tokens;
    KuroLayoutTokens layout;
    KuroEffectTokens effects;
    bool is_dark = false;
    assert(kuro_resolve_theme_colors(KURO_THEME_WIN10_FLUENT_DARK, &tokens, &is_dark));
    assert(is_dark == true);
    assert(tokens.accent.b > 0.8f); /* Win10 Fluent Azure #0078D4 */

    assert(kuro_resolve_theme_layout_effects(KURO_THEME_WIN10_FLUENT_DARK, &layout, &effects));
    assert(layout.chrome == KURO_CHROME_FLUENT_NAV_VIEW);
    assert(effects.backdrop == KURO_BACKDROP_ACRYLIC);
    assert(effects.reveal_highlight == true);

    assert(kuro_resolve_theme_layout_effects(KURO_THEME_ZED_DARK, &layout, &effects));
    assert(layout.chrome == KURO_CHROME_TOP_TAB_STRIP);
    assert(effects.backdrop == KURO_BACKDROP_FLAT);
    assert(effects.reveal_highlight == false);

    char* toml = kuro_export_theme_toml(KURO_THEME_WIN10_FLUENT_DARK);
    assert(toml != NULL && strstr(toml, "#0078D4") != NULL && strstr(toml, "fluent-nav-view") != NULL);
    printf("[kuro-ui C ABI] Exported Win10 Fluent Dark TOML (%zu bytes)\n", strlen(toml));
    kuro_free_string(toml);

    printf("[kuro-ui C ABI] All assertions passed cleanly!\n");
    return 0;
}
