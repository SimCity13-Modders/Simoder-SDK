/* @summary Additive host extensions: SdHostExtV2, shared vehicle tick chain (SdVehicleDtUpdateApi),
 * read-only observations (SdObservationApiV2), per-mod settings (SdSettingsApiV2) and native tool
 * registration (SdToolApiV2).
 *
 * This header is separate from `native.h` so the ABI 2.0 baseline
 * (`SD_CONTRACT_SHA256_HEX`, `SdHostApiV2`, `SdModuleDescriptorV2`) stays
 * frozen. Hosts deliver `SdHostExtV2` through the optional
 * `SimoderModule_SetHostExtV2` export before `SimoderModule_PrepareV2`.
 */
#ifndef SIMODER_HOST_EXT_H
#define SIMODER_HOST_EXT_H
#include <stddef.h>
#include <stdint.h>
#include "native.h"

/* @summary Schema version of SdHostExtV2. */
#define SD_HOST_EXT_V2_VERSION 1u
/* @summary Schema version of SdVehicleDtUpdateApi. */
#define SD_VEHICLE_DT_UPDATE_API_VERSION 1u
/* @summary Schema version of SdObservationApiV2. */
#define SD_OBSERVATION_API_V2_VERSION 1u
/* @summary Schema version of SdSettingsApiV2. */
#define SD_SETTINGS_API_V2_VERSION 1u
/* @summary Schema version of SdToolApiV2. */
#define SD_TOOL_API_V2_VERSION 1u
/* @summary Schema version of SdRendererApiV1. */
#define SD_RENDERER_API_V1_VERSION 1u
/* @summary Schema version of SdUiActionsApiV1. */
#define SD_UI_ACTIONS_API_V1_VERSION 1u

/* @summary Log level constants passed to SdHostExtV2::log_message. */
#define SD_LOG_TRACE 0u
#define SD_LOG_DEBUG 1u
#define SD_LOG_INFO  2u
#define SD_LOG_WARN  3u
#define SD_LOG_ERROR 4u

/* @summary Path kinds queried via SdHostExtV2::query_mod_path. */
#define SD_PATH_MOD_DIR    1u
#define SD_PATH_CONFIG_DIR 2u
#define SD_PATH_LOGS_DIR   3u
#define SD_PATH_GAME_ROOT  4u
#define SD_PATH_MOD_ID     5u

#ifdef __cplusplus
extern "C" {
#endif

/* @summary Pre-tick callback invoked before cTransportVehicle::DtUpdate(this, dt).
 * @param user Caller-supplied context pointer.
 * @param vehicle_this 32-bit cTransportVehicle object pointer.
 * @param dt Frame delta in simulation units.
 */
typedef void (SD_CALL *SdVehicleDtPreCallback)(void *user, uint32_t vehicle_this, float dt);

/* @summary Post-tick callback invoked after cTransportVehicle::DtUpdate(this, dt).
 * @param user Caller-supplied context pointer.
 * @param vehicle_this 32-bit cTransportVehicle object pointer.
 * @param dt Frame delta in simulation units.
 * @param engine_dt_ns Elapsed nanoseconds inside the engine call.
 */
typedef void (SD_CALL *SdVehicleDtPostCallback)(
    void *user,
    uint32_t vehicle_this,
    float dt,
    uint64_t engine_dt_ns
);

#pragma pack(push, 4)
/* @summary Host-owned shared cTransportVehicle::DtUpdate hook chain. */
typedef struct SdVehicleDtUpdateApi {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Subscribe a (pre, post) callback pair for owner. */
    SdResult (SD_CALL *subscribe)(
        SdHandle owner,
        SdVehicleDtPreCallback pre,
        SdVehicleDtPostCallback post,
        void *user,
        SdHandle *out_subscription
    );
    /* @summary Remove a previously registered subscription for owner. */
    SdResult (SD_CALL *unsubscribe)(SdHandle owner, SdHandle subscription);
} SdVehicleDtUpdateApi;

/* @summary Additive host services delivered to SimoderModule_SetHostExtV2 before PrepareV2. */
typedef struct SdHostExtV2 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Emit an attributed UTF-8 log message (1..=4096 bytes) into Simoder's log pipeline. */
    SdResult (SD_CALL *log_message)(
        SdHandle owner,
        uint32_t level,
        const uint8_t *msg_ptr,
        size_t msg_len
    );
    /* @summary Query a host-managed UTF-8 path or identifier by SD_PATH_*. */
    SdResult (SD_CALL *query_mod_path)(
        SdHandle owner,
        uint32_t kind,
        uint8_t *out_buf,
        size_t out_cap,
        size_t *out_len
    );
    /* @summary Optional shared cTransportVehicle::DtUpdate chain; NULL if unsupported. */
    const SdVehicleDtUpdateApi *vehicle_dt_update;
} SdHostExtV2;

/* @summary Owner-checked read-only observation callback (SdObservationApiV2::observe).
 * @param owner Host-issued owner handle of this module generation.
 * @param kind_ptr UTF-8 observation kind token ([a-z0-9-]{1,32}).
 * @param kind_len Byte length of kind_ptr.
 * @param request_ptr UTF-8 JSON object request bytes (empty means {}).
 * @param request_len Byte length of request_ptr (<= 8192).
 * @param out_buf Caller response buffer (UTF-8 JSON).
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual response length; required even when returning BUFFER_SMALL.
 * @return SD_OK or an explicit SdResult error; never reads game/EAWebKit state or mutates anything.
 */
typedef SdResult (SD_CALL *SdObserveFn)(
    SdHandle owner,
    const uint8_t *kind_ptr, size_t kind_len,
    const uint8_t *request_ptr, size_t request_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len
);

/* @summary Additive read-only host observation table delivered to SetObservationApiV2. */
typedef struct SdObservationApiV2 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Owner-checked observation callback; non-NULL. */
    SdObserveFn observe;
} SdObservationApiV2;

/* @summary Owner-checked per-mod settings read callback (SdSettingsApiV2::get_settings).
 * @param owner Host-issued owner handle of this module generation.
 * @param out_buf Caller response buffer for the active owner's settings document as a UTF-8 JSON
 * object; NULL or a too-small buffer returns SD_BUFFER_SMALL with the required length.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual response length; required even when returning SD_BUFFER_SMALL.
 * @return SD_OK with UTF-8 JSON, SD_BUFFER_SMALL with the required length, SD_STALE for a
 * deactivated owner, SD_RESOURCE_LIMIT for a document above 64 KiB, or another explicit error.
 * Never reads or writes another mod's settings; there is no modId parameter.
 */
typedef SdResult (SD_CALL *SdSettingsGetFn)(
    SdHandle owner,
    uint8_t *out_buf,
    size_t out_cap,
    size_t *out_len
);

/* @summary Owner-checked per-mod settings mutation callback, used for both set_settings and
 * patch_settings.
 * @param owner Host-issued owner handle of this module generation.
 * @param json_ptr UTF-8 JSON object bytes (1..=65536 bytes).
 * @param json_len Byte length of json_ptr.
 * @return SD_OK, SD_STALE for a deactivated owner, SD_INVALID for a malformed non-object payload,
 * SD_RESOURCE_LIMIT above 64 KiB, or another explicit error. No modId parameter: the target is the
 * caller's registered identity.
 */
typedef SdResult (SD_CALL *SdSettingsMutateFn)(
    SdHandle owner,
    const uint8_t *json_ptr,
    size_t json_len
);

/* @summary Owner-checked per-mod settings reset callback (SdSettingsApiV2::reset_settings).
 * @param owner Host-issued owner handle of this module generation.
 * @return SD_OK when the active owner's document was removed or already absent, SD_STALE for a
 * deactivated owner, or another explicit error.
 */
typedef SdResult (SD_CALL *SdSettingsResetFn)(SdHandle owner);

/* @summary Additive per-mod settings table delivered to SetSettingsApiV2.
 * All callbacks are strictly own-mod: the host resolves `(modId, data_root)` from the registered
 * active owner, so there is no modId argument and no cross-mod API. After the owning generation is
 * deactivated or drained, every callback returns SD_STALE without touching persisted state.
 */
typedef struct SdSettingsApiV2 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Owner-checked read callback; non-NULL. */
    SdSettingsGetFn get_settings;
    /* @summary Owner-checked full-replace callback; non-NULL. */
    SdSettingsMutateFn set_settings;
    /* @summary Owner-checked merge-patch callback (JSON null removes a key); non-NULL. */
    SdSettingsMutateFn patch_settings;
    /* @summary Owner-checked reset-to-defaults callback; non-NULL. */
    SdSettingsResetFn reset_settings;
} SdSettingsApiV2;

/* @summary Native tool callback invoked by simoder_mcp on the MCP caller thread.
 * @param user Caller-supplied context retained for the loaded module lifetime.
 * @param args_ptr UTF-8 JSON arguments (<= 131072 bytes).
 * @param args_len Byte length of args_ptr.
 * @param out_buf Response buffer; host provides 262144 bytes.
 * @param out_cap Capacity of out_buf in bytes.
 * @param out_len Required/actual response length; required even when returning BUFFER_SMALL.
 * @return SD_OK with UTF-8 JSON, or an explicit SdResult error with a UTF-8 message in out_buf.
 */
typedef uint32_t (SD_CALL *SdModToolCallback)(
    void *user,
    const uint8_t *args_ptr, size_t args_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len
);

/* @summary Native tool registration callback (SdToolApiV2::register_tool).
 * @param owner Host-issued owner handle; must be admitted and not quiescing.
 * @param descriptor_ptr UTF-8 strict tool descriptor JSON (<= 65536 bytes).
 * @param descriptor_len Byte length of descriptor_ptr.
 * @param handler Non-NULL native tool callback.
 * @param user Context passed to handler; retained until DrainV2.
 * @param out_tool Receives an opaque host-issued tool handle on SD_OK.
 * @return SD_OK, SD_STALE, SD_INVALID, SD_CONFLICT, SD_RESOURCE_LIMIT or SD_OPERATION_FAILED.
 */
typedef SdResult (SD_CALL *SdRegisterModToolFn)(
    SdHandle owner,
    const uint8_t *descriptor_ptr, size_t descriptor_len,
    SdModToolCallback handler, void *user, SdHandle *out_tool
);

/* @summary Additive native tool-registration table delivered to SetToolApiV2. */
typedef struct SdToolApiV2 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Host-issued owner identity of this module generation. */
    SdHandle owner;
    /* @summary Owner-checked tool-registration callback; non-NULL. */
    SdRegisterModToolFn register_tool;
} SdToolApiV2;

/* @summary Owner-checked renderer request callback (SdRendererApiV1::request).
 * @param owner Host-issued owner handle of this module generation.
 * @param method_ptr UTF-8 method token: status, packs, programs, errors, inspect, select, reload or refresh.
 * @param method_len Byte length of method_ptr (1..=32).
 * @param args_ptr UTF-8 JSON object request bytes (empty means {}); NULL only when args_len is 0.
 * @param args_len Byte length of args_ptr (<= 4096).
 * @param out_buf Caller response buffer (UTF-8 JSON).
 * @param out_cap Capacity of out_buf in bytes (bounded to 65536 by the host).
 * @param out_len Required/actual response length; required even when returning SD_BUFFER_SMALL.
 * @return SD_OK, SD_STALE for a retired owner, SD_DENIED without the renderer.shader capability,
 *         SD_INVALID for malformed arguments, SD_BUFFER_SMALL for a short output buffer, or
 *         SD_OPERATION_FAILED for a refused renderer operation. Owner-bound: select/clear/reload/
 *         refresh may affect only packs owned by the calling mod.
 */
typedef SdResult (SD_CALL *SdRendererRequestFn)(
    SdHandle owner,
    const uint8_t *method_ptr, size_t method_len,
    const uint8_t *args_ptr, size_t args_len,
    uint8_t *out_buf, size_t out_cap, size_t *out_len
);

/* @summary Additive renderer table delivered to SetRendererApiV1; native counterpart of api.renderer.
 * The module must declare the renderer.shader capability in its manifest; requests use the same
 * bounded JSON methods and owner-bound rules as standalone script mods.
 */
typedef struct SdRendererApiV1 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Owner-checked renderer request callback; non-NULL. */
    SdRendererRequestFn request;
} SdRendererApiV1;

/* @summary Owner-checked generic UI action set callback (SdUiActionsApiV1::set).
 * @param owner Host-issued owner handle of this module generation.
 * @param action_ptr UTF-8 action identifier ([A-Za-z0-9_.:-]{1,64}); NULL is SD_INVALID.
 * @param action_len Byte length of action_ptr (1..=64).
 * @param enabled Non-zero requests the action; zero withdraws it.
 * @return SD_OK, SD_STALE for a retired owner, or SD_INVALID for a malformed identifier.
 */
typedef SdResult (SD_CALL *SdUiActionSetFn)(
    SdHandle owner,
    const uint8_t *action_ptr, size_t action_len,
    uint32_t enabled
);

/* @summary Owner-checked generic UI action state callback (SdUiActionsApiV1::get).
 * @param owner Host-issued owner handle of this module generation.
 * @param action_ptr UTF-8 action identifier ([A-Za-z0-9_.:-]{1,64}); NULL is SD_INVALID.
 * @param action_len Byte length of action_ptr (1..=64).
 * @param out_enabled Receives 1 when any active owner currently requests the action, else 0;
 *        initialized to 0 before owner/argument checks. Non-NULL required.
 * @return SD_OK, SD_STALE for a retired owner, or SD_INVALID for a malformed identifier.
 */
typedef SdResult (SD_CALL *SdUiActionGetFn)(
    SdHandle owner,
    const uint8_t *action_ptr, size_t action_len,
    uint32_t *out_enabled
);

/* @summary Additive generic UI-actions table delivered to SetUiActionsApiV1; native counterpart
 * of api.uiActions. Actions are generation-scoped and revoked when the owning generation retires.
 */
typedef struct SdUiActionsApiV1 {
    /* @summary Negotiation header (size, version = 1). */
    SdHeader header;
    /* @summary Owner-checked action set callback; non-NULL. */
    SdUiActionSetFn set;
    /* @summary Owner-checked action state query callback; non-NULL. */
    SdUiActionGetFn get;
} SdUiActionsApiV1;
#pragma pack(pop)

/* @summary Optional export called before PrepareV2 to deliver SdHostExtV2.
 * @param ext Borrowed host extension table; must not be retained past DrainV2.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetHostExtV2)(const SdHostExtV2 *ext);

/* @summary Optional export called before PrepareV2 to deliver the read-only observation table.
 * @param api Borrowed table retained by the host until process exit; NULL is SD_INVALID.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetObservationApiV2)(const SdObservationApiV2 *api);

/* @summary Optional export called before PrepareV2 to deliver the per-mod settings table.
 * @param api Borrowed table retained by the host until process exit; NULL is SD_INVALID.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetSettingsApiV2)(const SdSettingsApiV2 *api);

/* @summary Optional export called before PrepareV2 to deliver the native tool-registration table.
 * @param api Borrowed table retained by the host until process exit; NULL is SD_INVALID.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetToolApiV2)(const SdToolApiV2 *api);

/* @summary Optional export called before PrepareV2 to deliver the native renderer table.
 * @param api Borrowed table retained by the host until process exit; NULL is SD_INVALID.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetRendererApiV1)(const SdRendererApiV1 *api);

/* @summary Optional export called before PrepareV2 to deliver the native UI-actions table.
 * @param api Borrowed table retained by the host until process exit; NULL is SD_INVALID.
 * @return SD_OK on success, SD_INVALID on NULL, SD_VERSION on header mismatch.
 */
typedef SdResult (SD_CALL *SdModuleSetUiActionsApiV1)(const SdUiActionsApiV1 *api);

#if defined(_WIN32) && !defined(_WIN64)
typedef char check_SdVehicleDtUpdateApi[(sizeof(SdVehicleDtUpdateApi) == 16) ? 1 : -1];
typedef char check_SdHostExtV2[(sizeof(SdHostExtV2) == 28) ? 1 : -1];
typedef char check_SdObservationApiV2[(sizeof(SdObservationApiV2) == 20) ? 1 : -1];
typedef char check_SdSettingsApiV2[(sizeof(SdSettingsApiV2) == 32) ? 1 : -1];
typedef char check_SdSettingsApiV2_get_settings[(offsetof(SdSettingsApiV2, get_settings) == 16) ? 1 : -1];
typedef char check_SdToolApiV2[(sizeof(SdToolApiV2) == 20) ? 1 : -1];
typedef char check_SdRendererApiV1[(sizeof(SdRendererApiV1) == 12) ? 1 : -1];
typedef char check_SdRendererApiV1_request[(offsetof(SdRendererApiV1, request) == 8) ? 1 : -1];
typedef char check_SdUiActionsApiV1[(sizeof(SdUiActionsApiV1) == 16) ? 1 : -1];
typedef char check_SdUiActionsApiV1_set[(offsetof(SdUiActionsApiV1, set) == 8) ? 1 : -1];
typedef char check_SdUiActionsApiV1_get[(offsetof(SdUiActionsApiV1, get) == 12) ? 1 : -1];
#endif

#ifdef __cplusplus
}
#endif
#endif
