//! Verify the additive `observation_api:` and `tool_api:` arms of `export_module!`.

use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use simoder_abi::{
    SdHandle, SdHeader, SdHostApiV2, SdHostExtV2, SdObservationApiV2, SdResult, SdToolApiV2,
    export_module,
};

static HOST_EXT_CALLS: AtomicU32 = AtomicU32::new(0);
static OBSERVATION_CALLS: AtomicU32 = AtomicU32::new(0);
static TOOL_CALLS: AtomicU32 = AtomicU32::new(0);

fn host_ext(_ext: *const SdHostExtV2) -> SdResult {
    HOST_EXT_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

fn observation(_api: *const SdObservationApiV2) -> SdResult {
    OBSERVATION_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

fn tool(_api: *const SdToolApiV2) -> SdResult {
    TOOL_CALLS.fetch_add(1, Ordering::SeqCst);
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
    host_ext: host_ext,
    observation_api: observation,
    tool_api: tool,
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}

#[test]
fn additive_setters_reject_null_and_forward_non_null_tables() {
    HOST_EXT_CALLS.store(0, Ordering::SeqCst);
    OBSERVATION_CALLS.store(0, Ordering::SeqCst);
    TOOL_CALLS.store(0, Ordering::SeqCst);

    // SAFETY: Null pointer exercises the guard.
    assert_eq!(
        unsafe { SimoderModule_SetHostExtV2(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    // SAFETY: Null pointer exercises the guard.
    assert_eq!(
        unsafe { SimoderModule_SetObservationApiV2(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    // SAFETY: Null pointer exercises the guard.
    assert_eq!(
        unsafe { SimoderModule_SetToolApiV2(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    assert_eq!(HOST_EXT_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(OBSERVATION_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(TOOL_CALLS.load(Ordering::SeqCst), 0);

    let owner = SdHandle::new(3, 1);
    let host_ext = SdHostExtV2 {
        header: SdHeader::new(core::mem::size_of::<SdHostExtV2>() as u32, 1),
        owner,
        log_message: None,
        query_mod_path: None,
        vehicle_dt_update: ptr::null(),
    };
    let observation = SdObservationApiV2 {
        header: SdHeader::new(core::mem::size_of::<SdObservationApiV2>() as u32, 1),
        owner,
        observe: None,
    };
    let tool = SdToolApiV2 {
        header: SdHeader::new(core::mem::size_of::<SdToolApiV2>() as u32, 1),
        owner,
        register_tool: None,
    };
    // SAFETY: Valid local tables for the duration of each call.
    assert_eq!(
        unsafe { SimoderModule_SetHostExtV2(&host_ext) },
        SdResult::OK.as_raw()
    );
    // SAFETY: Valid local table for the duration of the call.
    assert_eq!(
        unsafe { SimoderModule_SetObservationApiV2(&observation) },
        SdResult::OK.as_raw()
    );
    // SAFETY: Valid local table for the duration of the call.
    assert_eq!(
        unsafe { SimoderModule_SetToolApiV2(&tool) },
        SdResult::OK.as_raw()
    );
    assert_eq!(HOST_EXT_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(OBSERVATION_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(TOOL_CALLS.load(Ordering::SeqCst), 1);
}
