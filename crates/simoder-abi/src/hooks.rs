//! Additive native seam-hooks surface: `SdHostHooksV1`, `SdHookFrame` and `SdHookValue`.
//!
//! These declarations mirror `Native/hooks.h` and are delivered through the optional
//! `SimoderModule_SetHostHooksV1` export after `SimoderModule_SetHostExtV2` and before
//! `SimoderModule_PrepareV2`. The frozen ABI 2.0 baseline and `SdHostExtV2` are unchanged.
//!
//! Hooks are registered with the host's single hook registry, so ordering, fixed-base refusal,
//! owner-generation ownership and fail-closed fault isolation match Lua and TypeScript/JS mods.
//! Receiver addresses and pointer-typed values are never exposed: the frame reports only whether
//! a receiver/layout exists and pointer-typed slots fail closed with [`SdResult::DENIED`].

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};

use crate::{SdHandle, SdHeader, SdResult};

/// Schema version of [`SdHostHooksV1`] and [`SdHookFrame`] (`1`).
pub const SD_HOST_HOOKS_V1_VERSION: u32 = 1;

/// Hook kind `pre` passed to [`SdHostHooksV1::register_hook`] and [`SdHookFrame::kind`].
pub const SD_HOOK_KIND_PRE: u32 = 0;
/// Hook kind `post` passed to [`SdHostHooksV1::register_hook`] and [`SdHookFrame::kind`].
pub const SD_HOOK_KIND_POST: u32 = 1;
/// Hook kind `override` passed to [`SdHostHooksV1::register_hook`] and [`SdHookFrame::kind`].
pub const SD_HOOK_KIND_OVERRIDE: u32 = 2;

/// Value type tag for signed 32-bit integers.
pub const SD_HOOK_VALUE_I32: u32 = 1;
/// Value type tag for unsigned 32-bit integers.
pub const SD_HOOK_VALUE_U32: u32 = 2;
/// Value type tag for IEEE-754 single-precision floats.
pub const SD_HOOK_VALUE_F32: u32 = 3;
/// Value type tag for IEEE-754 double-precision floats.
pub const SD_HOOK_VALUE_F64: u32 = 4;
/// Value type tag for unsigned 64-bit integers.
pub const SD_HOOK_VALUE_U64: u32 = 5;

/// Maximum UTF-8 byte length of a target id, alias or legacy seam in one call.
pub const SD_HOOKS_MAX_TARGET_BYTES: u32 = 128;
/// Maximum UTF-8 byte length of a hook uniqueness key in one call.
pub const SD_HOOKS_MAX_KEY_BYTES: u32 = 128;
/// Maximum UTF-8 byte length of a self field name in one call.
pub const SD_HOOKS_MAX_FIELD_BYTES: u32 = 64;
/// Maximum serialized UTF-8 JSON metadata response (`SD_RESOURCE_LIMIT` beyond this).
pub const SD_HOOKS_MAX_JSON_BYTES: u32 = 262_144;

/// One typed value crossing a native hook frame (`SdHookValue`).
///
/// `bits` carries the low 32 bits for `I32`/`U32`/`F32` and the full 64 bits for `F64`/`U64`.
/// `reserved` must be zero. Pointer-typed slots are opaque and fail closed.
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SdHookValue {
    /// One of [`SD_HOOK_VALUE_I32`]..=[`SD_HOOK_VALUE_U64`] (the C field is named `type`).
    pub value_type: u32,
    /// Reserved; must be zero.
    pub reserved: u32,
    /// Raw payload bits.
    pub bits: u64,
}

/// Per-invocation hook frame (`SdHookFrame`); valid only during the callback that received it.
///
/// After the callback returns the host poisons the frame header, so a retained pointer is
/// rejected rather than reading a later invocation. Field access goes through the frame
/// accessors; the receiver address itself is never exposed.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdHookFrame {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Owner handle of the module generation being invoked.
    pub owner: SdHandle,
    /// [`SD_HOOK_KIND_PRE`], [`SD_HOOK_KIND_POST`] or [`SD_HOOK_KIND_OVERRIDE`].
    pub kind: u32,
    /// Byte length of `target_ptr`.
    pub target_len: u32,
    /// UTF-8 canonical target id bytes; not NUL-terminated and valid only during the callback.
    pub target_ptr: *const u8,
    /// `1` when the invocation has a receiver or verified field layout, else `0`.
    pub self_present: u32,
    /// Number of declared positional arguments.
    pub arg_count: u32,
    /// Read one positional argument by zero-based index.
    pub get_arg:
        Option<unsafe extern "C" fn(*const SdHookFrame, u32, *mut SdHookValue) -> SdResult>,
    /// Replace one writable positional argument by zero-based index.
    pub set_arg:
        Option<unsafe extern "C" fn(*const SdHookFrame, u32, *const SdHookValue) -> SdResult>,
    /// Read the current return/fallback value; `*present` is `1` when a value exists, else `0`.
    pub get_return:
        Option<unsafe extern "C" fn(*const SdHookFrame, *mut SdHookValue, *mut u32) -> SdResult>,
    /// Replace the current return/fallback value.
    pub set_return:
        Option<unsafe extern "C" fn(*const SdHookFrame, *const SdHookValue) -> SdResult>,
    /// Block the body from a pre hook; `fallback` may be null when no return value is set.
    pub block: Option<unsafe extern "C" fn(*const SdHookFrame, *const SdHookValue) -> SdResult>,
    /// Invoke the next lower override or the base body (override callbacks only).
    pub next:
        Option<unsafe extern "C" fn(*const SdHookFrame, *mut SdHookValue, *mut u32) -> SdResult>,
    /// Read one named self field from the live receiver.
    pub get_field: Option<
        unsafe extern "C" fn(*const SdHookFrame, *const u8, u32, *mut SdHookValue) -> SdResult,
    >,
    /// Write one named self field on the live receiver.
    pub set_field: Option<
        unsafe extern "C" fn(*const SdHookFrame, *const u8, u32, *const SdHookValue) -> SdResult,
    >,
}

/// Native hook callback (`SdHookCallback`).
///
/// `user` is the caller-supplied context from [`SdHostHooksV1::register_hook`]. `frame` is
/// stack-owned and valid only until this function returns. Return [`SdResult::OK`] to continue;
/// any other result is reported as a hook fault. Mutations happen through the frame accessors.
pub type SdHookCallback =
    unsafe extern "C" fn(user: *mut c_void, frame: *const SdHookFrame) -> SdResult;

/// Callback signature of [`SdHostHooksV1::register_hook`].
pub type SdRegisterHookFn = unsafe extern "C" fn(
    owner: SdHandle,
    kind: u32,
    target_ptr: *const u8,
    target_len: u32,
    key_ptr: *const u8,
    key_len: u32,
    priority: i32,
    callback: Option<SdHookCallback>,
    user: *mut c_void,
    out_hook_id: *mut u64,
) -> SdResult;

/// Owner-scoped seam-hook table (`SdHostHooksV1`) delivered to `SetHostHooksV1`.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdHostHooksV1 {
    /// Negotiation header (`size`, `version = 1`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module generation.
    pub owner: SdHandle,
    /// Register a `pre`/`post`/`override` callback on a catalogued target.
    ///
    /// `target` is a UTF-8 canonical target id, alias or legacy seam (1..=128 bytes); `key` is an
    /// optional UTF-8 uniqueness key (empty/null uses the kind's default key). A repeated
    /// `(owner, origin, target, kind, key)` adopts the previous generation's record. Fixed loader
    /// base seams refuse `override` with [`SdResult::DENIED`].
    pub register_hook: Option<SdRegisterHookFn>,
    /// Remove one hook owned by the calling module generation.
    pub unregister_hook: Option<unsafe extern "C" fn(owner: SdHandle, hook_id: u64) -> SdResult>,
    /// Write a UTF-8 JSON array of hookable target ids.
    pub list_targets: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            out_buf: *mut u8,
            out_cap: u32,
            out_len: *mut u32,
        ) -> SdResult,
    >,
    /// Write the UTF-8 JSON descriptor for one target, alias or legacy seam.
    pub describe_target: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            target_ptr: *const u8,
            target_len: u32,
            out_buf: *mut u8,
            out_cap: u32,
            out_len: *mut u32,
        ) -> SdResult,
    >,
    /// Write a UTF-8 JSON array of hook records (all targets, or one target when `target_len > 0`).
    pub list_hooks: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            target_ptr: *const u8,
            target_len: u32,
            out_buf: *mut u8,
            out_cap: u32,
            out_len: *mut u32,
        ) -> SdResult,
    >,
    /// Write the UTF-8 JSON ordered chain inspection for one target.
    pub inspect_target: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            target_ptr: *const u8,
            target_len: u32,
            out_buf: *mut u8,
            out_cap: u32,
            out_len: *mut u32,
        ) -> SdResult,
    >,
}

const _: () = {
    assert!(align_of::<SdHookValue>() <= 4);
    assert!(align_of::<SdHookFrame>() <= 4);
    assert!(align_of::<SdHostHooksV1>() <= 4);
    assert!(size_of::<SdHookValue>() == 16);
    assert!(offset_of!(SdHookValue, bits) == 8);
    assert!(offset_of!(SdHostHooksV1, owner) == 8);
    assert!(offset_of!(SdHostHooksV1, register_hook) == 16);
};

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(size_of::<SdHookFrame>() == 68);
    assert!(offset_of!(SdHookFrame, target_ptr) == 24);
    assert!(offset_of!(SdHookFrame, self_present) == 28);
    assert!(offset_of!(SdHookFrame, get_arg) == 36);
    assert!(offset_of!(SdHookFrame, get_field) == 60);
    assert!(offset_of!(SdHookFrame, set_field) == 64);
    assert!(size_of::<SdHostHooksV1>() == 40);
    assert!(offset_of!(SdHostHooksV1, inspect_target) == 36);
};

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SdHookFrame>() == 104);
    assert!(offset_of!(SdHookFrame, target_ptr) == 24);
    assert!(offset_of!(SdHookFrame, self_present) == 32);
    assert!(offset_of!(SdHookFrame, get_arg) == 40);
    assert!(offset_of!(SdHookFrame, get_field) == 88);
    assert!(offset_of!(SdHookFrame, set_field) == 96);
    assert!(size_of::<SdHostHooksV1>() == 64);
    assert!(offset_of!(SdHostHooksV1, inspect_target) == 56);
};
