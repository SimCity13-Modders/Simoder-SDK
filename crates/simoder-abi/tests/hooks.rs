//! Verify the `hooks` ABI declarations (`Native/hooks.h`) and the optional `host_hooks:` arm of
//! `export_module!` (`SimoderModule_SetHostHooksV1`).

use core::ffi::c_void;
use core::mem::{align_of, offset_of, size_of};
use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use simoder_abi::{
    SD_HOOK_KIND_OVERRIDE, SD_HOOK_KIND_POST, SD_HOOK_KIND_PRE, SD_HOOK_VALUE_F32,
    SD_HOOK_VALUE_F64, SD_HOOK_VALUE_I32, SD_HOOK_VALUE_U32, SD_HOOK_VALUE_U64,
    SD_HOOKS_MAX_FIELD_BYTES, SD_HOOKS_MAX_JSON_BYTES, SD_HOOKS_MAX_KEY_BYTES,
    SD_HOOKS_MAX_TARGET_BYTES, SD_HOST_HOOKS_V1_VERSION, SdHandle, SdHeader, SdHookCallback,
    SdHookFrame, SdHookValue, SdHostApiV2, SdHostHooksV1, SdResult, export_module,
};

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

static HOOK_BINDINGS: AtomicU32 = AtomicU32::new(0);

fn host_hooks(_api: *const SdHostHooksV1) -> SdResult {
    HOOK_BINDINGS.fetch_add(1, Ordering::SeqCst);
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
    host_hooks: host_hooks,
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}

unsafe extern "C" fn stub_callback(user: *mut c_void, frame: *const SdHookFrame) -> SdResult {
    let _ = (user, frame);
    SdResult::OK
}

#[test]
fn set_host_hooks_rejects_null_and_forwards_non_null() {
    HOOK_BINDINGS.store(0, Ordering::SeqCst);
    // SAFETY: null pointer exercises the guard.
    assert_eq!(
        unsafe { SimoderModule_SetHostHooksV1(ptr::null()) },
        SdResult::INVALID.as_raw()
    );
    let api = SdHostHooksV1 {
        header: SdHeader::new(size_of::<SdHostHooksV1>() as u32, SD_HOST_HOOKS_V1_VERSION),
        owner: SdHandle::new(7, 2),
        register_hook: None,
        unregister_hook: None,
        list_targets: None,
        describe_target: None,
        list_hooks: None,
        inspect_target: None,
    };
    // SAFETY: `api` is a valid local value for this call.
    assert_eq!(
        unsafe { SimoderModule_SetHostHooksV1(&api) },
        SdResult::OK.as_raw()
    );
    assert_eq!(HOOK_BINDINGS.load(Ordering::SeqCst), 1);
}

#[test]
fn hook_value_constants_and_table_signatures_match_the_c_header() {
    assert_eq!(SD_HOST_HOOKS_V1_VERSION, 1);
    assert_eq!(
        (SD_HOOK_KIND_PRE, SD_HOOK_KIND_POST, SD_HOOK_KIND_OVERRIDE),
        (0, 1, 2)
    );
    assert_eq!(
        (SD_HOOK_VALUE_I32, SD_HOOK_VALUE_U32, SD_HOOK_VALUE_F32),
        (1, 2, 3)
    );
    assert_eq!((SD_HOOK_VALUE_F64, SD_HOOK_VALUE_U64), (4, 5));
    assert_eq!(
        (
            SD_HOOKS_MAX_TARGET_BYTES,
            SD_HOOKS_MAX_KEY_BYTES,
            SD_HOOKS_MAX_FIELD_BYTES,
            SD_HOOKS_MAX_JSON_BYTES
        ),
        (128, 128, 64, 262_144)
    );

    assert_eq!(size_of::<SdHookCallback>(), size_of::<usize>());
    let value = SdHookValue {
        value_type: SD_HOOK_VALUE_U32,
        reserved: 0,
        bits: 42,
    };
    let bits = value.bits;
    assert_eq!(bits, 42);
    let frame = SdHookFrame {
        header: SdHeader::new(size_of::<SdHookFrame>() as u32, SD_HOST_HOOKS_V1_VERSION),
        owner: SdHandle::new(1, 1),
        kind: SD_HOOK_KIND_POST,
        target_len: 0,
        target_ptr: ptr::null(),
        self_present: 0,
        arg_count: 0,
        get_arg: None,
        set_arg: None,
        get_return: None,
        set_return: None,
        block: None,
        next: None,
        get_field: None,
        set_field: None,
    };
    let callback: SdHookCallback = stub_callback;
    // SAFETY: the stub only observes its arguments.
    assert_eq!(unsafe { callback(ptr::null_mut(), &frame) }, SdResult::OK);

    let table = SdHostHooksV1 {
        header: SdHeader::new(size_of::<SdHostHooksV1>() as u32, SD_HOST_HOOKS_V1_VERSION),
        owner: SdHandle::new(3, 4),
        register_hook: None,
        unregister_hook: None,
        list_targets: None,
        describe_target: None,
        list_hooks: None,
        inspect_target: None,
    };
    let header = table.header;
    assert_eq!(header.version, SD_HOST_HOOKS_V1_VERSION);
    assert_eq!(header.size as usize, size_of::<SdHostHooksV1>());
}
