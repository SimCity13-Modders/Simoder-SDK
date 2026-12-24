/* @summary Additive host semantic table (`SdSemanticHostApiV2`, schema version 7) and the
 * owner-bound v7 game-operation permit (`SdGameOperationPermit`).
 *
 * The current Simoder host publishes this table through the `SdHostApiV2::semantic` slot
 * (`semantic_api_ptr` in the host/MCP Rust declarations) and keeps the address stable until
 * process exit. The host implementation is
 * `crates/simoder-d3d9/src/win32_semantic_abi.rs` (`SdSemanticHostApiV2Raw`). The table is
 * populated at `version = 7` in every build: the automation host is unconditional, not a Cargo
 * feature.
 *
 * The frozen ABI 2.0 baseline in `native.h` types the slot as `const SdSemanticApi *`; that
 * baseline `SdSemanticApi` layout remains the reserved U2a candidate and is not published by the
 * current host. A consumer that reads the slot casts it to `const SdSemanticHostApiV2 *` after
 * checking `header.size` and `header.version`; the current host stores the exact table size
 * (`44` bytes on x86, `80` bytes on x64) and `version = 7` (`header` maps to the leading `size`
 * and `version` fields of the host and MCP declarations).
 *
 * The layout is append-only across versions 1..=7. A module must check `header.version` and
 * `header.size` before reading a field introduced after the version it negotiated:
 * - v1: `eval_ui_js`
 * - v2: `log_message`
 * - v3: `list_mod_tools`, `invoke_mod_tool`
 * - v4: `set_mod_enabled`, `runtime_snapshot`
 * - v5: `install_debug_tool_overlay`
 * - v6: `game_operation` (optional slot; populated by the current host)
 * - v7: `scoped_game_operation` (optional slot; populated by the current host)
 *
 * The table is not a sandbox and does not grant an agent session. Game operations still require
 * the armed automation scope, a current owner/client grant, user consent and per-request
 * admission. This header is additive to ABI 2.0 and does not change `SdHostApiV2`,
 * `SdModuleDescriptorV2`, `SdHostExtV2`, `hooks.h`, `diagnostic_seams.h` or
 * `SD_CONTRACT_SHA256_HEX`.
 */
#ifndef SIMODER_SEMANTIC_HOST_H
#define SIMODER_SEMANTIC_HOST_H
#include <stddef.h>
#include <stdint.h>
#include "native.h"

/* @summary Schema version of SdSemanticHostApiV2 published by the current host (`7`). */
#define SD_SEMANTIC_HOST_API_V2_SCHEMA_VERSION 7u

#ifdef __cplusplus
extern "C" {
#endif

/* @summary v1 EAWebKit UI-script evaluator callback.
 * @param script_ptr UTF-8 JavaScript source (1..=131072 bytes).
 * @param script_len Byte length of script_ptr.
 * @param arg_ptr Optional UTF-8 JSON argument bytes (<= 131072 bytes; null when arg_len is 0).
 * @param arg_len Byte length of arg_ptr.
 * @param out_buf Caller output buffer for the UTF-8 result.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual output length; written even when returning SD_BUFFER_SMALL.
 * @param timeout_ms Bounded evaluation timeout in milliseconds.
 * @return SD_OK with result bytes, SD_BUFFER_SMALL with the required length, SD_DEADLINE on
 * timeout, SD_NOT_READY before EAWebKit readiness, or another explicit SdResult error.
 */
typedef SdResult (SD_CALL *SdSemanticEvalUiJsFn)(
    const uint8_t *script_ptr, size_t script_len,
    const uint8_t *arg_ptr, size_t arg_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len,
    uint32_t timeout_ms);

/* @summary v2 attributed log-message callback.
 * @param level 0 trace, 1 debug, 2 info, 3 warn, 4 (or higher) error.
 * @param source_ptr UTF-8 log source (1..=128 bytes).
 * @param source_len Byte length of source_ptr.
 * @param msg_ptr UTF-8 log message (1..=4096 bytes).
 * @param msg_len Byte length of msg_ptr.
 * @return SD_OK or SD_INVALID for an out-of-range or non-UTF-8 argument.
 */
typedef SdResult (SD_CALL *SdSemanticLogMessageFn)(
    uint32_t level,
    const uint8_t *source_ptr, size_t source_len,
    const uint8_t *msg_ptr, size_t msg_len);

/* @summary v3 mod-tool listing callback.
 * @param out_buf Caller output buffer for a UTF-8 JSON array of tool descriptors.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual output length; written even when returning SD_BUFFER_SMALL.
 * @return SD_OK, SD_BUFFER_SMALL with the required length, or another explicit SdResult error.
 */
typedef SdResult (SD_CALL *SdSemanticListModToolsFn)(
    uint8_t *out_buf, size_t out_cap, size_t *out_len);

/* @summary v3 mod-tool invocation callback with explicit caller grants.
 * @param name_ptr UTF-8 tool name (1..=256 bytes).
 * @param name_len Byte length of name_ptr.
 * @param args_ptr Optional UTF-8 JSON arguments (<= 131072 bytes; defaults to `{}` when empty).
 * @param args_len Byte length of args_ptr.
 * @param grants_ptr Optional UTF-8 JSON array of grant strings (<= 16384 bytes).
 * @param grants_len Byte length of grants_ptr.
 * @param out_buf Caller output buffer for a UTF-8 JSON result or UTF-8 error message.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual output length; written even when returning SD_BUFFER_SMALL.
 * @return SD_OK with a JSON result, or another explicit SdResult error with the diagnostic text
 * in out_buf (SD_BUFFER_SMALL when out_cap is too small).
 */
typedef SdResult (SD_CALL *SdSemanticInvokeModToolFn)(
    const uint8_t *name_ptr, size_t name_len,
    const uint8_t *args_ptr, size_t args_len,
    const uint8_t *grants_ptr, size_t grants_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len);

/* @summary v4 game-thread mod enable/disable callback.
 * @param id_ptr UTF-8 canonical mod id (1..=256 bytes).
 * @param id_len Byte length of id_ptr.
 * @param enabled `0` disable, `1` enable.
 * @param out Caller diagnostic buffer (non-null, at least 4096 bytes).
 * @param cap Capacity of out in bytes.
 * @param len Required/actual message length.
 * @return SD_OK on success (empty message); the host refuses toggling `simoder.devtools` and
 * `simoder.devtools.mcp`; another explicit SdResult error carries a diagnostic in out.
 */
typedef SdResult (SD_CALL *SdSemanticSetModEnabledFn)(
    const uint8_t *id_ptr, size_t id_len, uint32_t enabled,
    uint8_t *out, size_t cap, size_t *len);

/* @summary v4 read-only loader snapshot callback.
 * @param out Caller output buffer for UTF-8 JSON.
 * @param cap Capacity of out in bytes.
 * @param len Required/actual output length.
 * @return SD_OK with JSON, SD_CAPABILITY_UNAVAILABLE when no snapshot exists yet, or another
 * explicit SdResult error.
 */
typedef SdResult (SD_CALL *SdSemanticRuntimeSnapshotFn)(
    uint8_t *out, size_t cap, size_t *len);

/* @summary v5 game-thread retail debug-tool overlay installation callback.
 * @param category Retail tool category selector.
 * @param ui_category Retail UI category selector.
 * @param out Caller diagnostic buffer (non-null, at least 4096 bytes).
 * @param cap Capacity of out in bytes.
 * @param len Required/actual message length.
 * @return SD_OK with a bounded JSON result, or another explicit SdResult error with a diagnostic
 * message in out.
 */
typedef SdResult (SD_CALL *SdSemanticInstallDebugToolOverlayFn)(
    uint32_t category, uint32_t ui_category,
    uint8_t *out, size_t cap, size_t *len);

/* @summary v6 named game-operation callback.
 * @param request UTF-8 JSON operation request (1..=effective maximum; default 65536 bytes,
 * overridable through the host game-operation request limit).
 * @param request_len Byte length of request.
 * @param out_buf Caller output buffer for the UTF-8 JSON reply.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual reply length; written even when returning SD_BUFFER_SMALL.
 * @param timeout_ms Caller timeout in milliseconds (clamped to the effective host maximum;
 * default 30000).
 * @return SD_OK with the reply, SD_BUFFER_SMALL with the required length, SD_INVALID for a
 * malformed/oversized request, SD_CAPABILITY_UNAVAILABLE when the seam is unavailable, or another
 * explicit SdResult error.
 */
typedef SdResult (SD_CALL *SdSemanticGameOperationFn)(
    const uint8_t *request, size_t request_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len,
    uint32_t timeout_ms);

/* @summary Nonblocking authorization check stored in a v7 permit.
 * @param context Caller-owned opaque context from SdGameOperationPermit::context.
 * @return SD_OK only while the request client consent, grant and owning generation are current;
 * any other code authorizes refusal (SD_DENIED). Must not block or reenter the host.
 */
typedef SdResult (SD_CALL *SdSemanticGameOperationCheckFn)(uintptr_t context);

/* @summary Borrowed controller permit for one v7 scoped game-operation call.
 *
 * The host copies and borrows this structure only for the duration of the synchronous
 * `scoped_game_operation` callback and clears the borrow when that callback returns. A module must
 * not retain the pointer, call `check` after the callback returns, or invoke the operation after
 * the permit expires; late checks return SD_DENIED.
 */
typedef struct SdGameOperationPermit {
    /* @summary Native owner handle issued by the loader. */
    SdHandle owner;
    /* @summary Authenticated session registration id; non-zero, used to scope status lookup. */
    uint64_t scope;
    /* @summary Nonblocking live-authorization callback; must be non-null. */
    SdSemanticGameOperationCheckFn check;
    /* @summary Caller-owned opaque context passed to check; valid for this call only. */
    uintptr_t context;
} SdGameOperationPermit;

/* @summary v7 owner-bound game-operation callback with a live permit and operation status
 * handle.
 * @param permit Borrowed controller permit, valid only during this callback.
 * @param request UTF-8 JSON operation request (1..=effective maximum; default 65536 bytes).
 * @param request_len Byte length of request.
 * @param out_buf Caller output buffer for the UTF-8 JSON reply.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual reply length; must be non-null.
 * @param out_id Operation status handle; must be non-null. The host writes 0 when no operation
 * was published; a non-zero id is published before enqueue so a timed-out or failed reply can be
 * resolved through a status request.
 * @param timeout_ms Caller timeout in milliseconds (clamped to the effective host maximum).
 * @return SD_OK with the reply, SD_BUFFER_SMALL with the required length, SD_DENIED when the
 * permit or authority is no longer current, SD_INVALID for a malformed/oversized request, or
 * another explicit SdResult error. Never retry a non-zero out_id automatically.
 */
typedef SdResult (SD_CALL *SdSemanticScopedGameOperationFn)(
    const SdGameOperationPermit *permit,
    const uint8_t *request, size_t request_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len,
    uint64_t *out_id, uint32_t timeout_ms);

/* @summary Additive host semantic table published at `SdHostApiV2::semantic`.
 *
 * `header` maps to the leading `size` and `version` fields of the host and MCP declarations.
 * The current host publishes `size = 44` on x86 (`80` on x64) and `version = 7` in every build;
 * versioned fields after the caller's negotiated version are absent from shorter tables.
 */
typedef struct SdSemanticHostApiV2 {
    /* @summary Negotiation header: size = sizeof(SdSemanticHostApiV2), version = 7 on the current host. */
    SdHeader header;
    /* @summary v1 EAWebKit UI-script evaluator; non-null. */
    SdSemanticEvalUiJsFn eval_ui_js;
    /* @summary v2 attributed log-message callback; non-null. */
    SdSemanticLogMessageFn log_message;
    /* @summary v3 mod-tool listing callback; non-null. */
    SdSemanticListModToolsFn list_mod_tools;
    /* @summary v3 mod-tool invocation callback; non-null. */
    SdSemanticInvokeModToolFn invoke_mod_tool;
    /* @summary v4 game-thread mod enable/disable callback; non-null. */
    SdSemanticSetModEnabledFn set_mod_enabled;
    /* @summary v4 read-only loader snapshot callback; non-null. */
    SdSemanticRuntimeSnapshotFn runtime_snapshot;
    /* @summary v5 retail debug-tool overlay installation callback; non-null. */
    SdSemanticInstallDebugToolOverlayFn install_debug_tool_overlay;
    /* @summary v6 named game-operation callback; optional slot, populated by the current host. */
    SdSemanticGameOperationFn game_operation;
    /* @summary v7 owner-bound game-operation callback; optional slot, populated by the current host. */
    SdSemanticScopedGameOperationFn scoped_game_operation;
} SdSemanticHostApiV2;

#if defined(_WIN32) && !defined(_WIN64)
/* @summary Compile-only x86 size assertion. */
typedef char check_SdSemanticHostApiV2[(sizeof(SdSemanticHostApiV2) == 44) ? 1 : -1];
/* @summary Compile-only x86 offset assertions. */
typedef char check_SdSemanticHostApiV2_eval_ui_js[(offsetof(SdSemanticHostApiV2, eval_ui_js) == 8) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_log_message[(offsetof(SdSemanticHostApiV2, log_message) == 12) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_list_mod_tools[(offsetof(SdSemanticHostApiV2, list_mod_tools) == 16) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_invoke_mod_tool[(offsetof(SdSemanticHostApiV2, invoke_mod_tool) == 20) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_set_mod_enabled[(offsetof(SdSemanticHostApiV2, set_mod_enabled) == 24) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_runtime_snapshot[(offsetof(SdSemanticHostApiV2, runtime_snapshot) == 28) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_install_overlay[(offsetof(SdSemanticHostApiV2, install_debug_tool_overlay) == 32) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_game_operation[(offsetof(SdSemanticHostApiV2, game_operation) == 36) ? 1 : -1];
typedef char check_SdSemanticHostApiV2_scoped_operation[(offsetof(SdSemanticHostApiV2, scoped_game_operation) == 40) ? 1 : -1];
/* @summary Compile-only x86 size and offset assertions for the v7 permit. */
typedef char check_SdGameOperationPermit[(sizeof(SdGameOperationPermit) == 24) ? 1 : -1];
typedef char check_SdGameOperationPermit_owner[(offsetof(SdGameOperationPermit, owner) == 0) ? 1 : -1];
typedef char check_SdGameOperationPermit_scope[(offsetof(SdGameOperationPermit, scope) == 8) ? 1 : -1];
typedef char check_SdGameOperationPermit_check[(offsetof(SdGameOperationPermit, check) == 16) ? 1 : -1];
typedef char check_SdGameOperationPermit_context[(offsetof(SdGameOperationPermit, context) == 20) ? 1 : -1];
#endif

#ifdef __cplusplus
}
#endif
#endif
