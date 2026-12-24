//! Additive native host extensions: `SdHostExtV2`, shared vehicle tick chain (`SdVehicleDtUpdateApi`),
//! read-only observations (`SdObservationApiV2`), per-mod settings (`SdSettingsApiV2`), native
//! tool registration (`SdToolApiV2`), native renderer control (`SdRendererApiV1`) and generic UI
//! actions (`SdUiActionsApiV1`).
//!
//! These declarations are delivered through the optional `SimoderModule_SetHostExtV2`
//! export without altering the frozen ABI 2.0 baseline structures (`SdHostApiV2`,
//! `SdModuleDescriptorV2`).

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};

use crate::{SdHandle, SdHeader, SdResult};

/// Schema version of [`SdHostExtV2`] (`1`).
pub const SD_HOST_EXT_V2_VERSION: u32 = 1;

/// Schema version of [`SdVehicleDtUpdateApi`] (`1`).
pub const SD_VEHICLE_DT_UPDATE_API_VERSION: u32 = 1;

/// Schema version of [`SdObservationApiV2`] (`1`).
pub const SD_OBSERVATION_API_V2_VERSION: u32 = 1;

/// Schema version of [`SdSettingsApiV2`] (`1`).
pub const SD_SETTINGS_API_V2_VERSION: u32 = 1;

/// Schema version of [`SdToolApiV2`] (`1`).
pub const SD_TOOL_API_V2_VERSION: u32 = 1;

/// Schema version of [`SdRendererApiV1`] (`1`).
pub const SD_RENDERER_API_V1_VERSION: u32 = 1;

/// Schema version of [`SdUiActionsApiV1`] (`1`).
pub const SD_UI_ACTIONS_API_V1_VERSION: u32 = 1;

/// Log level `TRACE` passed to [`SdHostExtV2::log_message`].
pub const SD_LOG_TRACE: u32 = 0;
/// Log level `DEBUG` passed to [`SdHostExtV2::log_message`].
pub const SD_LOG_DEBUG: u32 = 1;
/// Log level `INFO` passed to [`SdHostExtV2::log_message`].
pub const SD_LOG_INFO: u32 = 2;
/// Log level `WARN` passed to [`SdHostExtV2::log_message`].
pub const SD_LOG_WARN: u32 = 3;
/// Log level `ERROR` passed to [`SdHostExtV2::log_message`].
pub const SD_LOG_ERROR: u32 = 4;

/// Mod directory (`<game_root>/mods/<mod_id>`) queried via [`SdHostExtV2::query_mod_path`].
pub const SD_PATH_MOD_DIR: u32 = 1;
/// User config override directory (`<game_root>/simoder/config`) queried via [`SdHostExtV2::query_mod_path`].
pub const SD_PATH_CONFIG_DIR: u32 = 2;
/// Simoder logs directory (`<game_root>/simoder/logs`) queried via [`SdHostExtV2::query_mod_path`].
pub const SD_PATH_LOGS_DIR: u32 = 3;
/// Game installation root (`<game_root>`) queried via [`SdHostExtV2::query_mod_path`].
pub const SD_PATH_GAME_ROOT: u32 = 4;
/// Canonical manifest `mod_id` queried via [`SdHostExtV2::query_mod_path`].
pub const SD_PATH_MOD_ID: u32 = 5;

/// Pre-tick callback invoked before the engine's `cTransportVehicle::DtUpdate(this, dt)`.
pub type SdVehicleDtPreCallback =
    unsafe extern "C" fn(user: *mut c_void, vehicle_this: u32, dt: f32);

/// Post-tick callback invoked after the engine's `cTransportVehicle::DtUpdate(this, dt)` with elapsed nanoseconds.
pub type SdVehicleDtPostCallback =
    unsafe extern "C" fn(user: *mut c_void, vehicle_this: u32, dt: f32, engine_dt_ns: u64);

/// Host-owned shared `cTransportVehicle::DtUpdate` hook chain (`SdVehicleDtUpdateApi`).
///
/// Allows multiple admitted native modules to observe or wrap `cTransportVehicle::DtUpdate`
/// cooperatively without contending on vtable slot 8.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdVehicleDtUpdateApi {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Subscribe a `(pre, post)` callback pair for `owner`.
    pub subscribe: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            pre: Option<SdVehicleDtPreCallback>,
            post: Option<SdVehicleDtPostCallback>,
            user: *mut c_void,
            out_subscription: *mut SdHandle,
        ) -> SdResult,
    >,
    /// Remove a previously registered subscription for `owner`.
    pub unsubscribe:
        Option<unsafe extern "C" fn(owner: SdHandle, subscription: SdHandle) -> SdResult>,
}

/// Additive host services handed to `SimoderModule_SetHostExtV2` before `PrepareV2`.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdHostExtV2 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module generation.
    pub owner: SdHandle,
    /// Emit an attributed UTF-8 log message (`1..=4096` bytes) into Simoder's log pipeline.
    pub log_message: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            level: u32,
            msg_ptr: *const u8,
            msg_len: usize,
        ) -> SdResult,
    >,
    /// Query a host-managed UTF-8 path or identifier by [`SD_PATH_MOD_DIR`]..=[`SD_PATH_MOD_ID`].
    pub query_mod_path: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            kind: u32,
            out_buf: *mut u8,
            out_cap: usize,
            out_len: *mut usize,
        ) -> SdResult,
    >,
    /// Optional shared `cTransportVehicle::DtUpdate` chain; null when the game build is unsupported.
    pub vehicle_dt_update: *const SdVehicleDtUpdateApi,
}

/// Owner-checked read-only observation callback (`SdObservationApiV2::observe`).
///
/// `kind` is a `[a-z0-9-]{1,32}` token; `request` is a UTF-8 JSON object (empty means `{}`);
/// `out_len` receives the required/actual response length. The callback never reads game or
/// EAWebKit state and never mutates host state.
pub type SdObserveFn = unsafe extern "C" fn(
    owner: SdHandle,
    kind_ptr: *const u8,
    kind_len: usize,
    request_ptr: *const u8,
    request_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> SdResult;

/// Additive owner-checked read-only observation table delivered to `SetObservationApiV2`.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdObservationApiV2 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module generation.
    pub owner: SdHandle,
    /// Owner-checked observation callback; non-`None`.
    pub observe: Option<SdObserveFn>,
}

/// Owner-checked per-mod settings read callback (`SdSettingsApiV2::get_settings`).
///
/// The response is the active owner's settings document as a UTF-8 JSON object. `out_len` receives
/// the required/actual length; a null or too-small buffer returns [`SdResult::BUFFER_SMALL`] with
/// the required length. A deactivated owner returns [`SdResult::STALE`]; a document above 64 KiB
/// returns [`SdResult::RESOURCE_LIMIT`]. There is no `modId` parameter: the target is always the
/// caller's registered identity.
pub type SdSettingsGetFn = unsafe extern "C" fn(
    owner: SdHandle,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> SdResult;

/// Owner-checked per-mod settings mutation callback, used for both `set_settings` and
/// `patch_settings`.
///
/// `json` is a UTF-8 JSON object (`1..=65536` bytes). `set_settings` replaces the owner's document;
/// `patch_settings` applies a merge patch where JSON `null` removes a key. A malformed non-object
/// payload returns [`SdResult::INVALID`]; a deactivated owner returns [`SdResult::STALE`].
pub type SdSettingsMutateFn =
    unsafe extern "C" fn(owner: SdHandle, json_ptr: *const u8, json_len: usize) -> SdResult;

/// Owner-checked per-mod settings reset callback (`SdSettingsApiV2::reset_settings`).
///
/// Removes the active owner's settings document (or succeeds when it is already absent); a
/// deactivated owner returns [`SdResult::STALE`].
pub type SdSettingsResetFn = unsafe extern "C" fn(owner: SdHandle) -> SdResult;

/// Additive per-mod settings table delivered to `SimoderModule_SetSettingsApiV2` before `PrepareV2`.
///
/// Every callback is strictly own-mod: the host resolves `(mod_id, data_root)` from the registered
/// active owner, so the table has no `modId` argument and exposes no cross-mod API. After the owning
/// generation is deactivated or drained, callbacks return [`SdResult::STALE`] without touching
/// persisted state.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdSettingsApiV2 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module generation.
    pub owner: SdHandle,
    /// Owner-checked settings read callback; non-`None`.
    pub get_settings: Option<SdSettingsGetFn>,
    /// Owner-checked full-replace settings callback; non-`None`.
    pub set_settings: Option<SdSettingsMutateFn>,
    /// Owner-checked merge-patch settings callback; non-`None`.
    pub patch_settings: Option<SdSettingsMutateFn>,
    /// Owner-checked reset-to-defaults callback; non-`None`.
    pub reset_settings: Option<SdSettingsResetFn>,
}

/// Native tool callback invoked by `simoder_mcp` on the MCP caller thread.
///
/// `args` is UTF-8 JSON (<= 131072 bytes); the host provides a 262144-byte response buffer.
/// `out_len` receives the required/actual response length. Return `SdResult::OK` with UTF-8 JSON,
/// `SdResult::BUFFER_SMALL` when the response exceeds `out_cap`, or another explicit error code with
/// a UTF-8 message in `out_buf`.
pub type SdModToolCallback = unsafe extern "C" fn(
    user: *mut c_void,
    args_ptr: *const u8,
    args_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> u32;

/// Native tool registration callback (`SdToolApiV2::register_tool`).
///
/// The owner must be admitted and not quiescing. `descriptor` is a strict UTF-8 JSON tool
/// declaration (<= 65536 bytes); the host supplies the owner identity and returns an opaque tool
/// handle on success.
pub type SdRegisterModToolFn = unsafe extern "C" fn(
    owner: SdHandle,
    descriptor_ptr: *const u8,
    descriptor_len: usize,
    handler: Option<SdModToolCallback>,
    user: *mut c_void,
    out_tool: *mut SdHandle,
) -> SdResult;

/// Additive native tool-registration table delivered to `SetToolApiV2`.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdToolApiV2 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module generation.
    pub owner: SdHandle,
    /// Owner-checked tool-registration callback; non-`None`.
    pub register_tool: Option<SdRegisterModToolFn>,
}


/// Owner-checked renderer request callback (`SdRendererApiV1::request`).
///
/// `method` is a UTF-8 token (`status`, `packs`, `programs`, `errors`, `inspect`, `select`,
/// `reload`, `refresh`); `args` is a UTF-8 JSON object (empty means `{}`). `out_len` receives the
/// required/actual response length. Stale owner returns `STALE`; missing `renderer.shader`
/// capability returns `DENIED`; malformed arguments return `INVALID`; a short buffer returns
/// `BUFFER_SMALL`; owner-bound pack operations affect only packs owned by the calling mod.
pub type SdRendererRequestFn = unsafe extern "C" fn(
    owner: SdHandle,
    method_ptr: *const u8,
    method_len: usize,
    args_ptr: *const u8,
    args_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> SdResult;

/// Additive renderer table delivered to `SimoderModule_SetRendererApiV1` before `PrepareV2`.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdRendererApiV1 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Owner-checked renderer request callback; non-`None`.
    pub request: Option<SdRendererRequestFn>,
}

/// Owner-checked generic UI action set callback (`SdUiActionsApiV1::set`).
///
/// `action_id` is a UTF-8 identifier matching `[A-Za-z0-9_.:-]{1,64}`; non-zero `enabled`
/// requests the action and zero withdraws it. A stale owner returns `STALE`; a malformed
/// identifier returns `INVALID`.
pub type SdUiActionSetFn = unsafe extern "C" fn(
    owner: SdHandle,
    action_ptr: *const u8,
    action_len: usize,
    enabled: u32,
) -> SdResult;

/// Owner-checked generic UI action state callback (`SdUiActionsApiV1::get`).
///
/// Writes `1` when any active owner currently requests the action, else `0`; the output is
/// initialized to `0` before owner/argument checks. A stale owner returns `STALE`; a malformed
/// identifier returns `INVALID`.
pub type SdUiActionGetFn = unsafe extern "C" fn(
    owner: SdHandle,
    action_ptr: *const u8,
    action_len: usize,
    out_enabled: *mut u32,
) -> SdResult;

/// Additive generic UI-actions table delivered to `SimoderModule_SetUiActionsApiV1` before `PrepareV2`.
///
/// Actions are generation-scoped and revoked when the owning generation retires; the host never
/// interprets an action identifier.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdUiActionsApiV1 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Owner-checked action set callback; non-`None`.
    pub set: Option<SdUiActionSetFn>,
    /// Owner-checked action state query callback; non-`None`.
    pub get: Option<SdUiActionGetFn>,
}

const _: () = assert!(align_of::<SdVehicleDtUpdateApi>() <= 4);
const _: () = assert!(align_of::<SdHostExtV2>() <= 4);
const _: () = assert!(offset_of!(SdHostExtV2, owner) == 8);
const _: () = assert!(offset_of!(SdHostExtV2, log_message) == 16);
const _: () = assert!(offset_of!(SdObservationApiV2, owner) == 8);
const _: () = assert!(offset_of!(SdObservationApiV2, observe) == 16);
const _: () = assert!(align_of::<SdSettingsApiV2>() <= 4);
const _: () = assert!(offset_of!(SdSettingsApiV2, owner) == 8);
const _: () = assert!(offset_of!(SdSettingsApiV2, get_settings) == 16);
const _: () = assert!(offset_of!(SdToolApiV2, owner) == 8);
const _: () = assert!(offset_of!(SdToolApiV2, register_tool) == 16);
const _: () = assert!(align_of::<SdRendererApiV1>() <= 4);
const _: () = assert!(offset_of!(SdRendererApiV1, request) == 8);
const _: () = assert!(align_of::<SdUiActionsApiV1>() <= 4);
const _: () = assert!(offset_of!(SdUiActionsApiV1, set) == 8);
const _: () = assert!(offset_of!(SdUiActionsApiV1, get) == 12 || offset_of!(SdUiActionsApiV1, get) == 16);

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(size_of::<SdVehicleDtUpdateApi>() == 16);
    assert!(offset_of!(SdVehicleDtUpdateApi, subscribe) == 8);
    assert!(offset_of!(SdVehicleDtUpdateApi, unsubscribe) == 12);
    assert!(size_of::<SdHostExtV2>() == 28);
    assert!(offset_of!(SdHostExtV2, query_mod_path) == 20);
    assert!(offset_of!(SdHostExtV2, vehicle_dt_update) == 24);
    assert!(size_of::<SdObservationApiV2>() == 20);
    assert!(size_of::<SdSettingsApiV2>() == 32);
    assert!(offset_of!(SdSettingsApiV2, set_settings) == 20);
    assert!(offset_of!(SdSettingsApiV2, patch_settings) == 24);
    assert!(offset_of!(SdSettingsApiV2, reset_settings) == 28);
    assert!(size_of::<SdToolApiV2>() == 20);
    assert!(size_of::<SdRendererApiV1>() == 12);
    assert!(size_of::<SdUiActionsApiV1>() == 16);
    assert!(offset_of!(SdUiActionsApiV1, get) == 12);
};

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SdVehicleDtUpdateApi>() == 24);
    assert!(offset_of!(SdVehicleDtUpdateApi, subscribe) == 8);
    assert!(offset_of!(SdVehicleDtUpdateApi, unsubscribe) == 16);
    assert!(size_of::<SdHostExtV2>() == 40);
    assert!(offset_of!(SdHostExtV2, query_mod_path) == 24);
    assert!(offset_of!(SdHostExtV2, vehicle_dt_update) == 32);
    assert!(size_of::<SdObservationApiV2>() == 24);
    assert!(size_of::<SdSettingsApiV2>() == 48);
    assert!(offset_of!(SdSettingsApiV2, set_settings) == 24);
    assert!(offset_of!(SdSettingsApiV2, patch_settings) == 32);
    assert!(offset_of!(SdSettingsApiV2, reset_settings) == 40);
    assert!(size_of::<SdToolApiV2>() == 24);
    assert!(size_of::<SdRendererApiV1>() == 16);
    assert!(size_of::<SdUiActionsApiV1>() == 24);
    assert!(offset_of!(SdUiActionsApiV1, get) == 16);
};
