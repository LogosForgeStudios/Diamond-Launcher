/*
 * Minimal DiamondAPI v7 WebAssembly mod in C.
 *
 * Build with clang (LLVM 15+):
 *   clang --target=wasm32 -nostdlib -O2 \
 *     -Wl,--no-entry -Wl,--export-memory -Wl,--allow-undefined \
 *     src/mod.c -o mod.wasm
 *
 * Package with:
 *   python3 ../../tools/diamond-mod-cli.py pack .
 */

#include <stdint.h>

#define DIAMOND_IMPORT(name) \
    __attribute__((import_module("diamond"), import_name(#name)))

#define DIAMOND_EXPORT(name) \
    __attribute__((export_name(#name)))

DIAMOND_IMPORT(log)
extern void dmod_host_log(const char *ptr, int32_t len);

DIAMOND_IMPORT(get_api_version)
extern int32_t dmod_host_get_api_version(void);

DIAMOND_IMPORT(is_in_world)
extern int32_t dmod_host_is_in_world(void);

DIAMOND_IMPORT(hud_rect)
extern void dmod_host_hud_rect(float x, float y, float w, float h, int32_t argb);

DIAMOND_IMPORT(hud_text)
extern void dmod_host_hud_text(float x, float y, const char *ptr, int32_t len, int32_t argb, float scale);

/* Simple bump allocator in static linear memory for host-to-guest string/payload writes. */
static uint8_t g_heap[4096];
static int32_t g_heap_offset = 0;

static int32_t cstr_len(const char *s) {
    int32_t n = 0;
    while (s[n] != '\0') {
        n++;
    }
    return n;
}

static void log_cstr(const char *s) {
    dmod_host_log(s, cstr_len(s));
}

DIAMOND_EXPORT(dmod_alloc)
int32_t dmod_alloc(int32_t size) {
    if (size <= 0) {
        return 0;
    }
    int32_t aligned = (size + 7) & ~7;
    if (g_heap_offset + aligned > (int32_t)sizeof(g_heap)) {
        g_heap_offset = 0;
    }
    int32_t ptr = (int32_t)(uintptr_t)&g_heap[g_heap_offset];
    g_heap_offset += aligned;
    return ptr;
}

DIAMOND_EXPORT(dmod_pre_launch)
void dmod_pre_launch(void) {
    log_cstr("example_c_mod: dmod_pre_launch()");
}

DIAMOND_EXPORT(dmod_init)
void dmod_init(void) {
    int32_t api_ver = dmod_host_get_api_version();
    if (api_ver >= 7) {
        log_cstr("example_c_mod: initialized on DiamondAPI v7+");
    } else {
        log_cstr("example_c_mod: initialized on legacy DiamondAPI");
    }
}

DIAMOND_EXPORT(dmod_tick)
void dmod_tick(void) {
    /* Runs at 20 Hz while active. */
}

DIAMOND_EXPORT(dmod_hud)
void dmod_hud(float screen_w, float screen_h) {
    (void)screen_w;
    (void)screen_h;
    if (!dmod_host_is_in_world()) {
        return;
    }
    const char *label = "C Mod Active";
    dmod_host_hud_rect(8.0f, 8.0f, 96.0f, 16.0f, (int32_t)0x88000000u);
    dmod_host_hud_text(14.0f, 12.0f, label, cstr_len(label), (int32_t)0xFF55FF55u, 1.0f);
}
