//! Additive host semantic table: [`SdSemanticHostApiV2`] (schema version 7) and the
//! owner-bound v7 game-operation permit ([`SdGameOperationPermit`]).
//!
//! This module mirrors `Native/semantic_host.h` and the current host implementation in
//! `crates/simoder-d3d9/src/win32_semantic_abi.rs` (`SdSemanticHostApiV2Raw` and
//! `GameOperationPermitRaw`). The host publishes the table through the frozen
//! [`SdHostApiV2::semantic`](crate::SdHostApiV2::semantic) pointer. The baseline
//! [`SdSemanticApi`](crate::SdSemanticApi) layout in `Native/native.h` remains the reserved U2a
//! candidate and is not published by the current host.
//!
//! The table is additive to ABI 2.0 and does not change [`SdHostApiV2`](crate::SdHostApiV2),
//! `SdModuleDescriptorV2` or `SD_CONTRACT_SHA256_HEX`. Callback return values are [`SdResult`]
//! in this declaration and raw `u32` codes in the host/MCP Rust declarations; the
//! representations are ABI-identical.

use core::mem::{offset_of, size_of};

use crate::{SdHandle, SdHeader, SdResult};

/// Schema version of [`SdSemanticHostApiV2`] published by the current host (`7`).
pub const SD_SEMANTIC_HOST_API_V2_SCHEMA_VERSION: u32 = 7;

/// v1 EAWebKit UI-script evaluator callback (`eval_ui_js`).
///
/// `script` is UTF-8 JavaScript (`1..=131072` bytes); `arg` is optional UTF-8 JSON
/// (`<= 131072` bytes). `out_len` receives the required/actual result length and is written even
/// when the callback returns [`SdResult::BUFFER_SMALL`]. A timeout returns
/// [`SdResult::DEADLINE`]; an unready EAWebKit returns [`SdResult::NOT_READY`].
pub type SdSemanticEvalUiJsFn = unsafe extern "C" fn(
    script_ptr: *const u8,
    script_len: usize,
    arg_ptr: *const u8,
    arg_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    timeout_ms: u32,
) -> SdResult;

/// v2 attributed log-message callback (`log_message`).
///
/// `level` is `0` trace, `1` debug, `2` info, `3` warn or `4`/higher error; `source` is
/// `1..=128` UTF-8 bytes and `msg` is `1..=4096` UTF-8 bytes.
pub type SdSemanticLogMessageFn = unsafe extern "C" fn(
    level: u32,
    source_ptr: *const u8,
    source_len: usize,
    msg_ptr: *const u8,
    msg_len: usize,
) -> SdResult;

/// v3 mod-tool listing callback (`list_mod_tools`).
///
/// Writes a UTF-8 JSON array of tool descriptors; `out_len` receives the required/actual length
/// and is written even when returning [`SdResult::BUFFER_SMALL`].
pub type SdSemanticListModToolsFn =
    unsafe extern "C" fn(out_buf: *mut u8, out_cap: usize, out_len: *mut usize) -> SdResult;

/// v3 mod-tool invocation callback (`invoke_mod_tool`) with explicit caller grants.
///
/// `name` is `1..=256` UTF-8 bytes; `args` is optional UTF-8 JSON (`<= 131072` bytes, default
/// `{}`); `grants` is optional UTF-8 JSON string array (`<= 16384` bytes). On success `out_buf`
/// carries a UTF-8 JSON result; on failure it carries the UTF-8 diagnostic message.
pub type SdSemanticInvokeModToolFn = unsafe extern "C" fn(
    name_ptr: *const u8,
    name_len: usize,
    args_ptr: *const u8,
    args_len: usize,
    grants_ptr: *const u8,
    grants_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> SdResult;

/// v4 game-thread mod enable/disable callback (`set_mod_enabled`).
///
/// `id` is `1..=256` UTF-8 bytes and `enabled` is `0` or `1`; `out` must be non-null with
/// `cap >= 4096`. The host refuses toggling `simoder.devtools` and `simoder.devtools.mcp`.
pub type SdSemanticSetModEnabledFn = unsafe extern "C" fn(
    id_ptr: *const u8,
    id_len: usize,
    enabled: u32,
    out: *mut u8,
    cap: usize,
    len: *mut usize,
) -> SdResult;

/// v4 read-only loader snapshot callback (`runtime_snapshot`).
///
/// Writes a UTF-8 JSON loader snapshot; returns [`SdResult::CAPABILITY_UNAVAILABLE`] when no
/// snapshot exists yet.
pub type SdSemanticRuntimeSnapshotFn =
    unsafe extern "C" fn(out: *mut u8, cap: usize, len: *mut usize) -> SdResult;

/// v5 retail debug-tool overlay installation callback (`install_debug_tool_overlay`).
///
/// Installs the retail debug-tool overlay on the game thread; `out` must be non-null with
/// `cap >= 4096` and receives a bounded JSON result or diagnostic message.
pub type SdSemanticInstallDebugToolOverlayFn = unsafe extern "C" fn(
    category: u32,
    ui_category: u32,
    out: *mut u8,
    cap: usize,
    len: *mut usize,
) -> SdResult;

/// v6 named game-operation callback (`game_operation`).
///
/// `request` is a UTF-8 JSON operation request (`1..=effective maximum`, default 65536 bytes);
/// `timeout_ms` is clamped to the effective host maximum (default 30000). Returns a UTF-8 JSON
/// reply, [`SdResult::BUFFER_SMALL`] with the required length, [`SdResult::INVALID`] for a
/// malformed/oversized request, or [`SdResult::CAPABILITY_UNAVAILABLE`] for a missing seam.
pub type SdSemanticGameOperationFn = unsafe extern "C" fn(
    request: *const u8,
    request_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    timeout_ms: u32,
) -> SdResult;

/// Nonblocking authorization check stored in a v7 permit.
///
/// Returns [`SdResult::OK`] only while the request client consent, grant and owning generation are
/// current; any other code denies the call. Must not block or reenter the host.
pub type SdSemanticGameOperationCheckFn = unsafe extern "C" fn(context: usize) -> SdResult;

/// Borrowed controller permit for one v7 scoped game-operation call (`SdGameOperationPermit`).
///
/// The host copies and borrows the permit only for the duration of the synchronous
/// [`SdSemanticScopedGameOperationFn`] callback and clears the borrow on return. A module must not
/// retain it or use `check` after the callback returns; late checks return
/// [`SdResult::DENIED`]. `check` must be non-`None`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SdGameOperationPermit {
    /// Native owner handle issued by the loader.
    pub owner: SdHandle,
    /// Authenticated session registration id; non-zero and used to scope status lookup.
    pub scope: u64,
    /// Nonblocking live-authorization callback; must be non-`None`.
    pub check: Option<SdSemanticGameOperationCheckFn>,
    /// Caller-owned opaque context passed to `check`; valid for this call only.
    pub context: usize,
}

/// v7 owner-bound game-operation callback (`scoped_game_operation`) with a live permit and
/// operation status handle.
///
/// `out_len` and `out_id` must be non-null. The host writes `0` to `out_id` when no operation was
/// published; a non-zero id is published before enqueue so a timed-out or failed reply can be
/// resolved through a status request and must never be retried automatically.
pub type SdSemanticScopedGameOperationFn = unsafe extern "C" fn(
    permit: *const SdGameOperationPermit,
    request: *const u8,
    request_len: usize,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
    out_id: *mut u64,
    timeout_ms: u32,
) -> SdResult;

/// Additive host semantic table published at [`SdHostApiV2::semantic`](crate::SdHostApiV2::semantic).
///
/// `header` maps to the leading `size`/`version` fields of the host and MCP declarations; the
/// current host publishes `size = 44` on x86 (`80` on x64) and `version = 7` in every build.
/// The layout is append-only across versions 1..=7; callers must check `header.size` and
/// `header.version` before reading a versioned field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SdSemanticHostApiV2 {
    /// Negotiation header (`size`, `version = 7` on the current host).
    pub header: SdHeader,
    /// v1 EAWebKit UI-script evaluator; non-null.
    pub eval_ui_js: SdSemanticEvalUiJsFn,
    /// v2 attributed log-message callback; non-null.
    pub log_message: SdSemanticLogMessageFn,
    /// v3 mod-tool listing callback; non-null.
    pub list_mod_tools: SdSemanticListModToolsFn,
    /// v3 mod-tool invocation callback; non-null.
    pub invoke_mod_tool: SdSemanticInvokeModToolFn,
    /// v4 game-thread mod enable/disable callback; non-null.
    pub set_mod_enabled: SdSemanticSetModEnabledFn,
    /// v4 read-only loader snapshot callback; non-null.
    pub runtime_snapshot: SdSemanticRuntimeSnapshotFn,
    /// v5 retail debug-tool overlay installation callback; non-null.
    pub install_debug_tool_overlay: SdSemanticInstallDebugToolOverlayFn,
    /// v6 named game-operation callback; optional slot, populated by the current host.
    pub game_operation: Option<SdSemanticGameOperationFn>,
    /// v7 owner-bound game-operation callback; optional slot, populated by the current host.
    pub scoped_game_operation: Option<SdSemanticScopedGameOperationFn>,
}

const _: () = assert!(offset_of!(SdGameOperationPermit, owner) == 0);
const _: () = assert!(offset_of!(SdGameOperationPermit, scope) == 8);
const _: () = assert!(offset_of!(SdGameOperationPermit, check) == 16);
const _: () = assert!(offset_of!(SdSemanticHostApiV2, header) == 0);
const _: () = assert!(offset_of!(SdSemanticHostApiV2, eval_ui_js) == 8);

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(size_of::<SdGameOperationPermit>() == 24);
    assert!(offset_of!(SdGameOperationPermit, context) == 20);
    assert!(size_of::<SdSemanticHostApiV2>() == 44);
    assert!(offset_of!(SdSemanticHostApiV2, log_message) == 12);
    assert!(offset_of!(SdSemanticHostApiV2, list_mod_tools) == 16);
    assert!(offset_of!(SdSemanticHostApiV2, invoke_mod_tool) == 20);
    assert!(offset_of!(SdSemanticHostApiV2, set_mod_enabled) == 24);
    assert!(offset_of!(SdSemanticHostApiV2, runtime_snapshot) == 28);
    assert!(offset_of!(SdSemanticHostApiV2, install_debug_tool_overlay) == 32);
    assert!(offset_of!(SdSemanticHostApiV2, game_operation) == 36);
    assert!(offset_of!(SdSemanticHostApiV2, scoped_game_operation) == 40);
};

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SdGameOperationPermit>() == 32);
    assert!(offset_of!(SdGameOperationPermit, context) == 24);
    assert!(size_of::<SdSemanticHostApiV2>() == 80);
    assert!(offset_of!(SdSemanticHostApiV2, log_message) == 16);
    assert!(offset_of!(SdSemanticHostApiV2, list_mod_tools) == 24);
    assert!(offset_of!(SdSemanticHostApiV2, invoke_mod_tool) == 32);
    assert!(offset_of!(SdSemanticHostApiV2, set_mod_enabled) == 40);
    assert!(offset_of!(SdSemanticHostApiV2, runtime_snapshot) == 48);
    assert!(offset_of!(SdSemanticHostApiV2, install_debug_tool_overlay) == 56);
    assert!(offset_of!(SdSemanticHostApiV2, game_operation) == 64);
    assert!(offset_of!(SdSemanticHostApiV2, scoped_game_operation) == 72);
};
