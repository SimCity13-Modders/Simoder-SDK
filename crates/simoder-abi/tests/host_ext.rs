//! Verify the `host_ext:` arm of `export_module!`.

use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use simoder_abi::{SdHandle, SdHeader, SdHostApiV2, SdHostExtV2, SdResult, export_module};

static EXT_CALLS: AtomicU32 = AtomicU32::new(0);

/// Record receipt of an `SdHostExtV2` extension table.
fn host_ext(_ext: *const SdHostExtV2) -> SdResult {
    EXT_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

/// Stub `PrepareV2` handler for the host-extension export test.
fn prepare(_host: *const SdHostApiV2) -> SdResult {
    SdResult::OK
}

/// Stub `AdmitV2` handler for the host-extension export test.
fn admit(_owner: SdHandle) -> SdResult {
    SdResult::OK
}

/// Stub `QuiesceV2` handler for the host-extension export test.
fn quiesce(_owner: SdHandle) -> SdResult {
    SdResult::OK
}

/// Stub `DrainV2` handler for the host-extension export test.
fn drain(_owner: SdHandle) -> SdResult {
    SdResult::OK
}

export_module! {
    host_ext: host_ext,
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}

#[test]
fn set_host_ext_rejects_null_and_forwards_non_null() {
    EXT_CALLS.store(0, Ordering::SeqCst);
    // SAFETY: Null pointer exercises the guard.
    assert_eq!(
        unsafe { SimoderModule_SetHostExtV2(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    let ext = SdHostExtV2 {
        header: SdHeader::new(core::mem::size_of::<SdHostExtV2>() as u32, 1),
        owner: SdHandle::new(2, 1),
        log_message: None,
        query_mod_path: None,
        vehicle_dt_update: ptr::null(),
    };
    // SAFETY: `ext` is a valid local value for this call.
    assert_eq!(
        unsafe { SimoderModule_SetHostExtV2(&ext) },
        SdResult::OK.as_raw()
    );
    assert_eq!(EXT_CALLS.load(Ordering::SeqCst), 1);
}
