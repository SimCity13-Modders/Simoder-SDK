//! Verify the additive `settings_api:` arm of `export_module!` and the `SdSettingsApiV2` table.

use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use simoder_abi::{SdHandle, SdHeader, SdHostApiV2, SdResult, SdSettingsApiV2, export_module};

static SETTINGS_CALLS: AtomicU32 = AtomicU32::new(0);
static GET_CALLS: AtomicU32 = AtomicU32::new(0);
static SET_CALLS: AtomicU32 = AtomicU32::new(0);

/// Record receipt of the additive per-mod settings table.
fn settings(_api: *const SdSettingsApiV2) -> SdResult {
    SETTINGS_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

/// Stub settings read callback that returns one empty JSON object.
unsafe extern "C" fn get_settings(
    _owner: SdHandle,
    out_buf: *mut u8,
    out_cap: usize,
    out_len: *mut usize,
) -> SdResult {
    GET_CALLS.fetch_add(1, Ordering::SeqCst);
    let payload = b"{}";
    // SAFETY: the caller supplies a non-null out_len; copying only happens when capacity fits.
    unsafe {
        *out_len = payload.len();
        if out_buf.is_null() || out_cap < payload.len() {
            return SdResult::BUFFER_SMALL;
        }
        ptr::copy_nonoverlapping(payload.as_ptr(), out_buf, payload.len());
    }
    SdResult::OK
}

/// Stub settings mutation callback used for both set and patch.
unsafe extern "C" fn mutate_settings(
    _owner: SdHandle,
    json_ptr: *const u8,
    json_len: usize,
) -> SdResult {
    SET_CALLS.fetch_add(1, Ordering::SeqCst);
    if json_ptr.is_null() || json_len == 0 {
        return SdResult::INVALID;
    }
    SdResult::OK
}

/// Stub settings reset callback.
unsafe extern "C" fn reset_settings(_owner: SdHandle) -> SdResult {
    SdResult::OK
}

fn prepare(_host: *const SdHostApiV2) -> SdResult {
    SdResult::OK
}
fn admit(_owner: SdHandle) -> SdResult {
    SdResult::OK
}
fn quiesce(_owner: SdHandle) -> SdResult {
    SdResult::OK
}
fn drain(_owner: SdHandle) -> SdResult {
    SdResult::OK
}

export_module! {
    settings_api: settings,
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}

#[test]
fn settings_export_rejects_null_and_forwards_non_null_table() {
    SETTINGS_CALLS.store(0, Ordering::SeqCst);
    // SAFETY: null pointer exercises the wrapper guard.
    assert_eq!(
        unsafe { SimoderModule_SetSettingsApiV2(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    assert_eq!(SETTINGS_CALLS.load(Ordering::SeqCst), 0);

    let owner = SdHandle::new(9, 1);
    let api = SdSettingsApiV2 {
        header: SdHeader::new(core::mem::size_of::<SdSettingsApiV2>() as u32, 1),
        owner,
        get_settings: Some(get_settings),
        set_settings: Some(mutate_settings),
        patch_settings: Some(mutate_settings),
        reset_settings: Some(reset_settings),
    };
    // SAFETY: valid local table for the duration of the call.
    assert_eq!(
        unsafe { SimoderModule_SetSettingsApiV2(&api) },
        SdResult::OK.as_raw()
    );
    assert_eq!(SETTINGS_CALLS.load(Ordering::SeqCst), 1);
}

#[test]
fn settings_table_callbacks_honor_owner_and_buffer_contracts() {
    GET_CALLS.store(0, Ordering::SeqCst);
    SET_CALLS.store(0, Ordering::SeqCst);
    let owner = SdHandle::new(9, 2);
    let api = SdSettingsApiV2 {
        header: SdHeader::new(core::mem::size_of::<SdSettingsApiV2>() as u32, 1),
        owner,
        get_settings: Some(get_settings),
        set_settings: Some(mutate_settings),
        patch_settings: Some(mutate_settings),
        reset_settings: Some(reset_settings),
    };
    let get = api.get_settings.expect("get callback");
    let set = api.set_settings.expect("set callback");
    let patch = api.patch_settings.expect("patch callback");
    let reset = api.reset_settings.expect("reset callback");

    let mut small = [0u8; 1];
    let mut required = 0usize;
    // SAFETY: valid local buffer and length pointer; one byte is too small for "{}".
    assert_eq!(
        unsafe { get(owner, small.as_mut_ptr(), small.len(), &mut required) },
        SdResult::BUFFER_SMALL
    );
    assert_eq!(required, 2);

    let mut buf = [0u8; 8];
    let mut len = 0usize;
    // SAFETY: valid local buffer and length pointer with enough capacity.
    assert_eq!(
        unsafe { get(owner, buf.as_mut_ptr(), buf.len(), &mut len) },
        SdResult::OK
    );
    assert_eq!(&buf[..len], b"{}");

    let payload = br#"{"volume":1}"#;
    // SAFETY: valid JSON bytes for the duration of the call.
    assert_eq!(
        unsafe { set(owner, payload.as_ptr(), payload.len()) },
        SdResult::OK
    );
    // SAFETY: valid JSON bytes for the duration of the call.
    assert_eq!(
        unsafe { patch(owner, payload.as_ptr(), payload.len()) },
        SdResult::OK
    );
    // SAFETY: callback accepts the owner handle only.
    assert_eq!(unsafe { reset(owner) }, SdResult::OK);
    assert_eq!(GET_CALLS.load(Ordering::SeqCst), 2);
    assert_eq!(SET_CALLS.load(Ordering::SeqCst), 2);
}
