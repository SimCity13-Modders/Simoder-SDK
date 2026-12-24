//! The generated exports must negotiate and forward exactly once.

use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use simoder_abi::{
    SdHandle, SdHeader, SdHostApiV2, SdModuleDescriptorV2, SdModuleDescriptorV2Ex, SdResult,
    export_module,
};

static PREPARE_CALLS: AtomicU32 = AtomicU32::new(0);
static ADMIT_CALLS: AtomicU32 = AtomicU32::new(0);
static QUIESCE_CALLS: AtomicU32 = AtomicU32::new(0);
static DRAIN_CALLS: AtomicU32 = AtomicU32::new(0);

fn prepare(_host: *const SdHostApiV2) -> SdResult {
    PREPARE_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

fn admit(_owner: SdHandle) -> SdResult {
    ADMIT_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

fn quiesce(_owner: SdHandle) -> SdResult {
    QUIESCE_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

fn drain(_owner: SdHandle) -> SdResult {
    DRAIN_CALLS.fetch_add(1, Ordering::SeqCst);
    SdResult::OK
}

export_module! {
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}

fn host() -> SdHostApiV2 {
    SdHostApiV2 {
        header: SdHeader::new(32, 2),
        owner: SdHandle::new(7, 3),
        lifecycle: ptr::null(),
        dispatch: ptr::null(),
        credentials: ptr::null(),
        semantic: ptr::null(),
    }
}

#[test]
fn query_ex_fills_the_canonical_2_1_descriptor() {
    let mut descriptor = SdModuleDescriptorV2Ex::new_for_query();
    // SAFETY: The descriptor is a valid local output buffer for this call.
    let code = unsafe { SimoderModule_QueryV2Ex(2, &mut descriptor) };
    assert_eq!(code, SdResult::OK.as_raw());
    assert_eq!(descriptor.header.size, 56);
    assert_eq!(descriptor.header.version, 1);
    assert_eq!(descriptor.abi_major, 2);
    assert_eq!(descriptor.abi_minor, 1);
    assert_eq!(descriptor.min_host_minor, 0);
    assert_eq!(descriptor.feature_bits, 0);
}

#[test]
fn query_ex_rejects_a_wrong_host_version() {
    let mut descriptor = SdModuleDescriptorV2Ex::new_for_query();
    let before = descriptor;
    // SAFETY: The descriptor is a valid local output buffer for this call.
    let code = unsafe { SimoderModule_QueryV2Ex(3, &mut descriptor) };
    assert_eq!(code, SdResult::VERSION.as_raw());
    assert_eq!(descriptor, before);
}

#[test]
fn query_fills_the_canonical_descriptor() {
    let mut descriptor = SdModuleDescriptorV2::new_for_query();
    // SAFETY: The descriptor is a valid local output buffer for this call.
    let code = unsafe { SimoderModule_QueryV2(2, &mut descriptor) };
    assert_eq!(code, SdResult::OK.as_raw());
    assert_eq!(descriptor.header.size, 56);
    assert_eq!(descriptor.host_version, 2);
    assert_eq!(descriptor.base_contract_version, 1);
}

#[test]
fn query_rejects_a_wrong_host_version_without_touching_the_output() {
    let mut descriptor = SdModuleDescriptorV2::new_for_query();
    let before = descriptor;
    // SAFETY: The descriptor is a valid local output buffer for this call.
    let code = unsafe { SimoderModule_QueryV2(3, &mut descriptor) };
    assert_eq!(code, SdResult::VERSION.as_raw());
    assert_eq!(descriptor, before);
}

#[test]
fn null_host_and_null_descriptor_are_invalid() {
    // SAFETY: Explicitly exercises the null-pointer guard.
    let code = unsafe { SimoderModule_QueryV2(2, ptr::null_mut()) };
    assert_eq!(code, SdResult::INVALID.as_raw());

    // SAFETY: Explicitly exercises the null-pointer guard.
    let code = unsafe { SimoderModule_PrepareV2(ptr::null()) };
    assert_eq!(code, SdResult::INVALID.as_raw());
}

#[test]
fn lifecycle_exports_forward_once() {
    PREPARE_CALLS.store(0, Ordering::SeqCst);
    ADMIT_CALLS.store(0, Ordering::SeqCst);
    QUIESCE_CALLS.store(0, Ordering::SeqCst);
    DRAIN_CALLS.store(0, Ordering::SeqCst);

    let host = host();
    let owner = SdHandle::new(1, 1);

    // SAFETY: The host is a valid local value for the duration of the call.
    assert_eq!(
        unsafe { SimoderModule_PrepareV2(&host) },
        SdResult::OK.as_raw()
    );
    // SAFETY: The handle is a plain value.
    assert_eq!(
        unsafe { SimoderModule_AdmitV2(owner) },
        SdResult::OK.as_raw()
    );
    // SAFETY: The handle is a plain value.
    assert_eq!(
        unsafe { SimoderModule_QuiesceV2(owner) },
        SdResult::OK.as_raw()
    );
    // SAFETY: The handle is a plain value.
    assert_eq!(
        unsafe { SimoderModule_DrainV2(owner) },
        SdResult::OK.as_raw()
    );

    assert_eq!(PREPARE_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(ADMIT_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(QUIESCE_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(DRAIN_CALLS.load(Ordering::SeqCst), 1);
}
