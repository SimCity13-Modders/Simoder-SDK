/* @summary Additive native seam-hooks surface: SdHostHooksV1, SdHookFrame and SdHookValue.
 *
 * This header is separate from `native.h` and `host_ext.h` so the frozen ABI 2.0 baseline and
 * `SdHostExtV2` layout stay unchanged. Hosts deliver `SdHostHooksV1` through the optional
 * `SimoderModule_SetHostHooksV1` export after `SimoderModule_SetHostExtV2` and before
 * `SimoderModule_PrepareV2`. Every hook still installs through the host's single hook registry,
 * so ordering, fixed-base refusal and owner-generation ownership are identical to Lua/JS mods.
 *
 * The metadata buffers (`list_targets`, `describe_target`, `list_hooks`, `inspect_target`) are
 * UTF-8 JSON. Callers pass `out_buf`/`out_cap` and receive the required byte length in `out_len`;
 * a short buffer returns `SD_BUFFER_SMALL` with `out_len` set so the call can be retried. The
 * host caps a single response at 262144 bytes (`SD_RESOURCE_LIMIT` beyond that).
 */
#ifndef SIMODER_HOOKS_H
#define SIMODER_HOOKS_H
#include <stddef.h>
#include <stdint.h>
#include "native.h"

/* @summary Schema version of SdHostHooksV1 and SdHookFrame. */
#define SD_HOST_HOOKS_V1_VERSION 1u

/* @summary Input and output bounds enforced by the host. */
#define SD_HOOKS_MAX_TARGET_BYTES 128u
#define SD_HOOKS_MAX_KEY_BYTES    128u
#define SD_HOOKS_MAX_FIELD_BYTES  64u
#define SD_HOOKS_MAX_JSON_BYTES   262144u

/* @summary Hook kind codes for SdHostHooksV1::register_hook and SdHookFrame::kind. */
#define SD_HOOK_KIND_PRE      0u
#define SD_HOOK_KIND_POST     1u
#define SD_HOOK_KIND_OVERRIDE 2u

/* @summary Value type tags for SdHookValue::type. Pointer values are never representable. */
#define SD_HOOK_VALUE_I32 1u
#define SD_HOOK_VALUE_U32 2u
#define SD_HOOK_VALUE_F32 3u
#define SD_HOOK_VALUE_F64 4u
#define SD_HOOK_VALUE_U64 5u

#ifdef __cplusplus
extern "C" {
#endif

#pragma pack(push, 4)

/* @summary One typed value crossing a native hook frame.
 * @remarks `bits` carries the low 32 bits for I32/U32/F32 and the full 64 bits for F64/U64.
 * `reserved` must be 0. Pointer-typed slots are opaque to native modules: reads fail with
 * SD_DENIED and no tag can write a pointer value; non-finite floats are rejected.
 */
typedef struct SdHookValue {
    /* @summary One of SD_HOOK_VALUE_*. */
    uint32_t type;
    /* @summary Reserved; must be 0. */
    uint32_t reserved;
    /* @summary Raw payload bits. */
    uint64_t bits;
} SdHookValue;

/* @summary Per-invocation hook frame; valid only during the callback that received it. */
typedef struct SdHookFrame {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Owner handle of the module generation being invoked. */
    SdHandle owner;
    /* @summary SD_HOOK_KIND_* of the current callback stage. */
    uint32_t kind;
    /* @summary Byte length of target_ptr. */
    uint32_t target_len;
    /* @summary UTF-8 canonical target id bytes; not NUL-terminated. */
    const uint8_t *target_ptr;
    /* @summary 1 when the invocation has a receiver or verified field layout, else 0. */
    uint32_t self_present;
    /* @summary Number of declared positional arguments. */
    uint32_t arg_count;
    /* @summary Read one positional argument by zero-based index. */
    SdResult (SD_CALL *get_arg)(const struct SdHookFrame *frame, uint32_t index, SdHookValue *out);
    /* @summary Replace one writable positional argument by zero-based index. */
    SdResult (SD_CALL *set_arg)(const struct SdHookFrame *frame, uint32_t index, const SdHookValue *value);
    /* @summary Read the current return/fallback; *present is 1 when a value exists, else 0. */
    SdResult (SD_CALL *get_return)(const struct SdHookFrame *frame, SdHookValue *out, uint32_t *present);
    /* @summary Replace the current return/fallback value. */
    SdResult (SD_CALL *set_return)(const struct SdHookFrame *frame, const SdHookValue *value);
    /* @summary Block the body from a pre hook; fallback may be NULL for void/unset returns. */
    SdResult (SD_CALL *block)(const struct SdHookFrame *frame, const SdHookValue *fallback);
    /* @summary Call the next lower override or the base body (override callbacks only). */
    SdResult (SD_CALL *next)(const struct SdHookFrame *frame, SdHookValue *out, uint32_t *present);
    /* @summary Read one named self field from the live receiver. */
    SdResult (SD_CALL *get_field)(const struct SdHookFrame *frame, const uint8_t *name_ptr, uint32_t name_len, SdHookValue *out);
    /* @summary Write one named self field on the live receiver. */
    SdResult (SD_CALL *set_field)(const struct SdHookFrame *frame, const uint8_t *name_ptr, uint32_t name_len, const SdHookValue *value);
} SdHookFrame;

/* @summary Native hook callback.
 * @param user Caller-supplied pointer passed unchanged from register_hook.
 * @param frame Stack-owned frame valid only until this function returns.
 * @return SD_OK to continue; any other SdResult is reported as a hook fault without aborting the game.
 * Callback mutation goes through the frame accessors; the hook result never chooses a return value.
 */
typedef SdResult (SD_CALL *SdHookCallback)(void *user, const struct SdHookFrame *frame);

/* @summary Owner-scoped seam-hook table delivered to SimoderModule_SetHostHooksV1. */
typedef struct SdHostHooksV1 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Register a pre/post/override callback on a catalogued target.
     * @param owner Calling module owner; must be active and match this table.
     * @param kind SD_HOOK_KIND_PRE, SD_HOOK_KIND_POST or SD_HOOK_KIND_OVERRIDE.
     * @param target_ptr UTF-8 canonical target id, alias or legacy seam (1..=128 bytes).
     * @param target_len Byte length of target_ptr.
     * @param key_ptr Optional UTF-8 uniqueness key (empty/NULL uses the kind's default key).
     * @param key_len Byte length of key_ptr.
     * @param priority Ascending dispatch priority; equal priorities use registration order.
     * @param callback Non-NULL hook callback.
     * @param user Context passed to callback.
     * @param out_hook_id Receives the host hook id on SD_OK.
     * @return SD_OK, SD_INVALID, SD_STALE, SD_DENIED or SD_OPERATION_FAILED.
     * Fixed loader base seams refuse override with SD_DENIED; a repeated (owner, origin,
     * target, kind, key) adopts the previous generation's record instead of duplicating it.
     */
    SdResult (SD_CALL *register_hook)(
        SdHandle owner,
        uint32_t kind,
        const uint8_t *target_ptr,
        uint32_t target_len,
        const uint8_t *key_ptr,
        uint32_t key_len,
        int32_t priority,
        SdHookCallback callback,
        void *user,
        uint64_t *out_hook_id
    );
    /* @summary Remove one hook owned by the calling module generation.
     * @return SD_OK, SD_INVALID (unknown/foreign id), SD_STALE or SD_DENIED.
     */
    SdResult (SD_CALL *unregister_hook)(SdHandle owner, uint64_t hook_id);
    /* @summary Write a UTF-8 JSON array of hookable target ids.
     * @param out_buf Caller buffer; may be NULL when out_cap is 0 to query the length.
     * @param out_cap Capacity of out_buf in bytes.
     * @param out_len Required byte length; written even on SD_BUFFER_SMALL.
     * @return SD_OK, SD_BUFFER_SMALL, SD_INVALID, SD_STALE or SD_RESOURCE_LIMIT.
     */
    SdResult (SD_CALL *list_targets)(SdHandle owner, uint8_t *out_buf, uint32_t out_cap, uint32_t *out_len);
    /* @summary Write the UTF-8 JSON descriptor for one target/alias/seam.
     * @return SD_OK, SD_BUFFER_SMALL, SD_INVALID or SD_STALE.
     */
    SdResult (SD_CALL *describe_target)(
        SdHandle owner,
        const uint8_t *target_ptr,
        uint32_t target_len,
        uint8_t *out_buf,
        uint32_t out_cap,
        uint32_t *out_len
    );
    /* @summary Write a UTF-8 JSON array of hook records for one target (or all when target_len is 0). */
    SdResult (SD_CALL *list_hooks)(
        SdHandle owner,
        const uint8_t *target_ptr,
        uint32_t target_len,
        uint8_t *out_buf,
        uint32_t out_cap,
        uint32_t *out_len
    );
    /* @summary Write the UTF-8 JSON ordered chain inspection for one target. */
    SdResult (SD_CALL *inspect_target)(
        SdHandle owner,
        const uint8_t *target_ptr,
        uint32_t target_len,
        uint8_t *out_buf,
        uint32_t out_cap,
        uint32_t *out_len
    );
} SdHostHooksV1;

#pragma pack(pop)

/* @summary Optional export called after SetHostExtV2 and before PrepareV2 to deliver SdHostHooksV1.
 * @param api Host-owned table retained for the loaded-module lifetime; NULL is SD_INVALID.
 * @return SD_OK, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetHostHooksV1)(const SdHostHooksV1 *api);

#if defined(_WIN32) && !defined(_WIN64)
typedef char check_SdHookValue[(sizeof(SdHookValue) == 16) ? 1 : -1];
typedef char check_SdHookFrame[(sizeof(SdHookFrame) == 68) ? 1 : -1];
typedef char check_SdHostHooksV1[(sizeof(SdHostHooksV1) == 40) ? 1 : -1];
typedef char check_SdHookValue_bits[(offsetof(SdHookValue, bits) == 8) ? 1 : -1];
typedef char check_SdHookFrame_get_arg[(offsetof(SdHookFrame, get_arg) == 36) ? 1 : -1];
typedef char check_SdHookFrame_get_field[(offsetof(SdHookFrame, get_field) == 60) ? 1 : -1];
typedef char check_SdHostHooksV1_inspect[(offsetof(SdHostHooksV1, inspect_target) == 36) ? 1 : -1];
#endif

#ifdef __cplusplus
}
#endif
#endif
