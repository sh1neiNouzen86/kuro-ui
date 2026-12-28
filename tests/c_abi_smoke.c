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
    bool is_dark = false;
    assert(kuro_resolve_theme_colors(KURO_THEME_OMATSURI_NIGHT, &tokens, &is_dark));
    assert(is_dark == true);
    assert(tokens.accent.r > 0.8f); /* Torii vermilion #E04F33 */

    char* toml = kuro_export_theme_toml(KURO_THEME_OMATSURI_NIGHT);
    assert(toml != NULL && strstr(toml, "#E04F33") != NULL);
    printf("[kuro-ui C ABI] Exported Omatsuri Night TOML (%zu bytes)\n", strlen(toml));
    kuro_free_string(toml);

    printf("[kuro-ui C ABI] All assertions passed cleanly!\n");
    return 0;
}
