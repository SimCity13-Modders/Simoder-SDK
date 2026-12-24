/* @summary Runtime-armed diagnostic seam surface: SdDiagnosticSeamsV1, SdRenderCaptureSinkV1
 * and SdRenderCaptureControlV1, plus the optional SimoderModule_SetDiagnosticSeamsV1 export.
 *
 * The host (Simoder `crates/simoder-d3d9/src/diagnostic_seams.rs`) exposes inert generic seams
 * that alone change nothing in the game. A separately installed diagnostic mod arms them at
 * runtime for layer-scaling overrides and render-target/texture/draw capture; policy, selection,
 * encoding, scheduling and file output live in the mod. Every seam is disarmed until an admitted
 * owner arms it, and owner teardown clears that owner's arming.
 *
 * Delivery: the current Simoder host probes and calls the optional export before `PrepareV2`, in
 * the order `SetHostExtV2` -> `SetHostHooksV1` -> `SetDiagnosticSeamsV1` ->
 * `SetObservationApiV2` -> `SetSettingsApiV2` -> `SetToolApiV2` -> `SetRendererApiV1` ->
 * `SetUiActionsApiV1` -> `PrepareV2`. A non-SD_OK
 * result from a delivered setter fails preparation. The table is additive to ABI 2.0 and does
 * not change `SdHostApiV2`, `SdHostExtV2`, `hooks.h` or `SD_CONTRACT_SHA256_HEX`.
 */
#ifndef SIMODER_DIAGNOSTIC_SEAMS_H
#define SIMODER_DIAGNOSTIC_SEAMS_H
#include <stddef.h>
#include <stdint.h>
#include "native.h"

/* @summary Schema version of SdDiagnosticSeamsV1, SdRenderCaptureSinkV1 and SdRenderCaptureControlV1. */
#define SD_DIAGNOSTIC_SEAMS_V1_VERSION 1u

#ifdef __cplusplus
extern "C" {
#endif

#pragma pack(push, 4)

/* @summary Render-capture interest callback: non-zero inspects the bound render targets this presentation. */
typedef int32_t (SD_CALL *SdCaptureInterestFn)(uintptr_t device);
/* @summary Render-capture target selection callback: accepted sequence number, or 0 to decline. */
typedef uint64_t (SD_CALL *SdCaptureAcceptFn)(uintptr_t rt, uint32_t width, uint32_t height, uint32_t format);
/* @summary Render-capture pixel callback: raw locked bytes valid only for the duration of the call. */
typedef void (SD_CALL *SdCapturePixelsFn)(uint64_t seq, uintptr_t rt, uint32_t width, uint32_t height, uint32_t format, int32_t pitch, const uint8_t *pixels);
/* @summary Render-capture failure callback: native readback failed at `stage` for `seq`. */
typedef void (SD_CALL *SdCaptureFailedFn)(uint64_t seq, int32_t stage);
/* @summary Render-capture bind callback: a surface became a render target; return non-zero to retain it. */
typedef int32_t (SD_CALL *SdCaptureBindFn)(uintptr_t device, uintptr_t rt, uint32_t index, uint32_t width, uint32_t height, uint32_t format);
/* @summary Render-capture texture callback: a texture was created; return non-zero to retain it. */
typedef int32_t (SD_CALL *SdCaptureTextureFn)(uintptr_t device, uintptr_t texture, uint32_t width, uint32_t height, uint32_t format, uint32_t usage, uint32_t pool, uint32_t levels);
/* @summary Render-capture set-texture callback: a texture was bound for sampling; return its accepted sequence. */
typedef uint64_t (SD_CALL *SdCaptureSetTextureFn)(uintptr_t device, uintptr_t texture, uint32_t sampler, uint32_t width, uint32_t height, uint32_t format, uint32_t usage, uint32_t pool, uint32_t levels);
/* @summary Draw-capture presentation-boundary callback: non-zero keeps recording. */
typedef int32_t (SD_CALL *SdDrawFrameFn)(uintptr_t device);
/* @summary Draw-capture per-draw callback: a negative result ends the native gather for this run. */
typedef int32_t (SD_CALL *SdDrawSinkFn)(const uint8_t *record);

/* @summary Owner-scoped render-capture sink supplied by a diagnostic mod.
 *
 * All seven surface callbacks are required by `install_render_capture`; draw capture is optional
 * and must be supplied as a complete `draw_frame` + `draw_sink` pair with the layout handshake
 * (`draw_record_size` 332 on x86 / 480 on x64, `draw_prefix_bytes` 256,
 * `draw_max_shader_copy_bytes` 65536). The mod owns scheduling, bounds, encoding and output.
 */
typedef struct SdRenderCaptureSinkV1 {
    /* @summary Negotiation header: size = sizeof(SdRenderCaptureSinkV1), version = 1. */
    SdHeader header;
    /* @summary Installing owner handle; must equal the caller's handle. */
    SdHandle owner;
    /* @summary Presentation interest callback (required). */
    SdCaptureInterestFn want_present;
    /* @summary Render-target selection callback (required). */
    SdCaptureAcceptFn accept_target;
    /* @summary Readback pixel delivery callback (required). */
    SdCapturePixelsFn pixels;
    /* @summary Readback failure callback (required). */
    SdCaptureFailedFn failed;
    /* @summary Render-target bind callback (required). */
    SdCaptureBindFn bind;
    /* @summary Texture creation callback (required). */
    SdCaptureTextureFn texture;
    /* @summary Sampling bind callback (required). */
    SdCaptureSetTextureFn set_texture;
    /* @summary Optional draw-capture presentation callback (paired with draw_sink). */
    SdDrawFrameFn draw_frame;
    /* @summary Optional draw-capture record callback (paired with draw_frame). */
    SdDrawSinkFn draw_sink;
    /* @summary Size of the native draw record the mod reads (332 x86 / 480 x64). */
    uint32_t draw_record_size;
    /* @summary Leading shader-byte prefix capacity the mod expects (256). */
    uint32_t draw_prefix_bytes;
    /* @summary Maximum shader bytes the native draw gather may copy (65536). */
    uint32_t draw_max_shader_copy_bytes;
} SdRenderCaptureSinkV1;

/* @summary Host capture primitives called synchronously by the sink callbacks.
 *
 * Every entry is owner-gated to the installed capture owner: a call from another handle is a
 * no-op. `read_surface`/`read_texture` trigger one readback whose pixels arrive through the sink's
 * `pixels` callback; `release_surface`/`release_texture` drop a retained COM reference.
 */
typedef struct SdRenderCaptureControlV1 {
    /* @summary Negotiation header: size = sizeof(SdRenderCaptureControlV1), version = 1. */
    SdHeader header;
    /* @summary Read one retained render target/surface back for `seq`. */
    void (SD_CALL *read_surface)(SdHandle owner, uintptr_t device, uintptr_t surface, uint64_t seq);
    /* @summary Read one retained texture's level 0 back for `seq`. */
    void (SD_CALL *read_texture)(SdHandle owner, uintptr_t texture, uint64_t seq);
    /* @summary Release one retained surface. */
    void (SD_CALL *release_surface)(SdHandle owner, uintptr_t surface);
    /* @summary Release one retained texture. */
    void (SD_CALL *release_texture)(SdHandle owner, uintptr_t texture);
} SdRenderCaptureControlV1;

/* @summary Additive host table delivered to SimoderModule_SetDiagnosticSeamsV1.
 *
 * Layer-scaling mask bits follow `LayerFamily::ALL` in the host: bit 0 terrain-control-uv,
 * 1 height-map-uv, 2 ground-decal-uv, 3 grass-billboard-uv, 4 grass-blade-uv, 5 lot-uv,
 * 6 batched-tangent-uv, 7 decal-uv, 8 roadmask-uv, 9 world-ps-uv; unknown bits are ignored.
 * Token parsing and policy belong to the diagnostic mod. Owner-scoped arming conflicts with
 * another owner's arming (`SD_CONFLICT`); owner teardown clears every seam that owner armed.
 */
typedef struct SdDiagnosticSeamsV1 {
    /* @summary Negotiation header: size = sizeof(SdDiagnosticSeamsV1), version = 1. */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Replace the disabled layer-scaling family mask; returns SD_OK, SD_INVALID, SD_STALE or SD_CONFLICT. */
    SdResult (SD_CALL *set_layer_overrides)(SdHandle owner, uint32_t mask);
    /* @summary Clear this owner's layer-scaling overrides (every family enabled). */
    SdResult (SD_CALL *clear_layer_overrides)(SdHandle owner);
    /* @summary Write the current disabled-family mask (zero when unarmed). */
    SdResult (SD_CALL *layer_overrides)(SdHandle owner, uint32_t *out_mask);
    /* @summary Install this owner's render-capture sink; replaces an existing sink of the same owner. */
    SdResult (SD_CALL *install_render_capture)(SdHandle owner, const SdRenderCaptureSinkV1 *sink);
    /* @summary Remove this owner's render-capture sink and disarm every capture callback. */
    SdResult (SD_CALL *uninstall_render_capture)(SdHandle owner);
    /* @summary Stable host capture-primitive table used by the sink callbacks. */
    const SdRenderCaptureControlV1 *render_capture;
} SdDiagnosticSeamsV1;

#pragma pack(pop)

/* @summary Optional export delivering SdDiagnosticSeamsV1 before PrepareV2. */
typedef SdResult (SD_CALL *SdModuleSetDiagnosticSeamsV1)(const SdDiagnosticSeamsV1 *api);

#if defined(_WIN32) && !defined(_WIN64)
typedef char check_SdRenderCaptureSinkV1[(sizeof(SdRenderCaptureSinkV1) == 64) ? 1 : -1];
typedef char check_SdRenderCaptureControlV1[(sizeof(SdRenderCaptureControlV1) == 24) ? 1 : -1];
typedef char check_SdDiagnosticSeamsV1[(sizeof(SdDiagnosticSeamsV1) == 40) ? 1 : -1];
typedef char check_SdRenderCaptureSinkV1_pixels[(offsetof(SdRenderCaptureSinkV1, pixels) == 24) ? 1 : -1];
typedef char check_SdRenderCaptureSinkV1_draw_frame[(offsetof(SdRenderCaptureSinkV1, draw_frame) == 44) ? 1 : -1];
typedef char check_SdRenderCaptureSinkV1_record[(offsetof(SdRenderCaptureSinkV1, draw_record_size) == 52) ? 1 : -1];
typedef char check_SdDiagnosticSeamsV1_layer[(offsetof(SdDiagnosticSeamsV1, layer_overrides) == 24) ? 1 : -1];
typedef char check_SdDiagnosticSeamsV1_capture[(offsetof(SdDiagnosticSeamsV1, render_capture) == 36) ? 1 : -1];
#endif

#ifdef __cplusplus
}
#endif
#endif