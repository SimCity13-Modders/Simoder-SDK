//! Wire-layout declarations for the Simoder native module ABI v2.
//!
//! Every structure mirrors `Native/native.h` under `#pragma pack(push, 4)` on
//! 32-bit Windows. Pointer-bearing structures are checked on `target_pointer_width
//! = "32"`; pointer-free structures are checked on every target.

use core::ffi::c_void;
use core::mem::size_of;

/// Root native host ABI major version (`SD_U2A_HOST_VERSION`).
pub const SD_ABI_MAJOR: u32 = 2;
/// Native host ABI minor version represented by this crate.
pub const SD_ABI_MINOR: u32 = 1;
/// Root host version accepted by `SimoderModule_QueryV2`.
pub const SD_HOST_VERSION: u32 = SD_ABI_MAJOR;
/// Required base contract version (`SD_BASE_CONTRACT_VERSION`).
pub const SD_BASE_CONTRACT_VERSION: u32 = 1;
/// Exact byte size of [`SdModuleDescriptorV2`] (`56`).
pub const SD_MODULE_DESCRIPTOR_V2_SIZE: u32 = 56;
/// Schema version of [`SdModuleDescriptorV2Ex`].
pub const SD_MODULE_DESCRIPTOR_V2EX_VERSION: u32 = 1;
/// Exact byte size of [`SdModuleDescriptorV2Ex`] (`56`).
pub const SD_MODULE_DESCRIPTOR_V2EX_SIZE: u32 = 56;
/// No optional feature bits are defined for ABI 2.1.
pub const SD_FEATURE_NONE: u32 = 0;
/// Exact byte size of [`SdHostApiV2`] on x86 (`32`).
pub const SD_HOST_API_V2_SIZE: u32 = 32;
/// Canonical normative contract bundle SHA-256 (`SD_CONTRACT_SHA256_HEX`).
pub const SD_CONTRACT_SHA256_HEX: &str =
    "00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236";
/// Pre-decoded canonical contract digest matching [`SD_CONTRACT_SHA256_HEX`].
pub const SD_CONTRACT_SHA256: [u8; 32] = [
    0x00, 0xc9, 0x8e, 0x36, 0xf6, 0x69, 0xc6, 0xc4, 0xf1, 0x6f, 0x7f, 0xfd, 0x90, 0x73, 0x13, 0x0a,
    0xe9, 0x79, 0x85, 0x43, 0xb3, 0xd0, 0x75, 0x9d, 0x7c, 0x19, 0x37, 0xf4, 0x43, 0xe6, 0xe2, 0x36,
];

/// Explicit status code returned across the native boundary.
///
/// The C header uses an `int`-backed enum; the transparent `i32` newtype keeps
/// unknown future host values representable without undefined behaviour.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SdResult(pub i32);

impl SdResult {
    /// `SD_OK`.
    pub const OK: Self = Self(0);
    /// `SD_INVALID`.
    pub const INVALID: Self = Self(1);
    /// `SD_VERSION`.
    pub const VERSION: Self = Self(2);
    /// `SD_STALE`.
    pub const STALE: Self = Self(3);
    /// `SD_DENIED`.
    pub const DENIED: Self = Self(4);
    /// `SD_NOT_READY`.
    pub const NOT_READY: Self = Self(5);
    /// `SD_BUSY`.
    pub const BUSY: Self = Self(6);
    /// `SD_CONFLICT`.
    pub const CONFLICT: Self = Self(7);
    /// `SD_CANCELLED`.
    pub const CANCELLED: Self = Self(8);
    /// `SD_INDETERMINATE`.
    pub const INDETERMINATE: Self = Self(9);
    /// `SD_RESTART_REQUIRED`.
    pub const RESTART_REQUIRED: Self = Self(10);
    /// `SD_BUFFER_SMALL`.
    pub const BUFFER_SMALL: Self = Self(11);
    /// `SD_CAPABILITY_UNAVAILABLE`.
    pub const CAPABILITY_UNAVAILABLE: Self = Self(12);
    /// `SD_CONTEXT_EXPIRED`.
    pub const CONTEXT_EXPIRED: Self = Self(13);
    /// `SD_OPERATION_FAILED`.
    pub const OPERATION_FAILED: Self = Self(14);
    /// `SD_RESOURCE_LIMIT`.
    pub const RESOURCE_LIMIT: Self = Self(15);
    /// `SD_DEADLINE`.
    pub const DEADLINE: Self = Self(16);

    /// Return the raw `int` value carried across the C boundary.
    #[must_use]
    pub const fn as_raw(self) -> i32 {
        self.0
    }

    /// Wrap a raw `int` returned by a host callback without validating it.
    #[must_use]
    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }

    /// Return `true` for [`Self::OK`].
    #[must_use]
    pub const fn is_ok(self) -> bool {
        self.0 == 0
    }
}

/// Observed lifecycle values (`SdLifecycleState`).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SdLifecycleState(pub u32);

impl SdLifecycleState {
    /// `SD_STATE_COLD`.
    pub const COLD: Self = Self(0);
    /// `SD_STATE_STARTING`.
    pub const STARTING: Self = Self(1);
    /// `SD_STATE_READY`.
    pub const READY: Self = Self(2);
    /// `SD_STATE_STOPPING`.
    pub const STOPPING: Self = Self(3);
    /// `SD_STATE_STOPPED`.
    pub const STOPPED: Self = Self(4);
    /// `SD_STATE_FAULTED`.
    pub const FAULTED: Self = Self(5);
}

/// Independent readiness facts (`SdReadiness`).
pub mod readiness {
    /// `SD_READY_RUNTIME`.
    pub const RUNTIME: u32 = 1;
    /// `SD_READY_MENU`.
    pub const MENU: u32 = 2;
    /// `SD_READY_CITY`.
    pub const CITY: u32 = 4;
}

/// Structure negotiation header (`SdHeader`).
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdHeader {
    /// Exact structure byte size.
    pub size: u32,
    /// Structure schema version.
    pub version: u32,
}

impl SdHeader {
    /// Construct a header with an explicit size and version.
    #[must_use]
    pub const fn new(size: u32, version: u32) -> Self {
        Self { size, version }
    }

    /// Construct the exact header for `T` at [`SD_ABI_MAJOR`].
    #[must_use]
    pub const fn for_type<T>() -> Self {
        Self {
            size: size_of::<T>() as u32,
            version: SD_ABI_MAJOR,
        }
    }

    /// Return `true` when the header names exactly `T` at [`SD_ABI_MAJOR`].
    #[must_use]
    pub const fn is_exact<T>(&self) -> bool {
        let size = self.size;
        let version = self.version;
        size as usize == size_of::<T>() && version == SD_ABI_MAJOR
    }
}

/// Host-allocated opaque identity (`SdHandle`); never a pointer or authority.
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SdHandle {
    /// Slot index in the host registry.
    pub slot: u32,
    /// Slot generation used for ABA protection.
    pub generation: u32,
}

impl SdHandle {
    /// The all-zero handle (never issued by a well-behaved host).
    pub const NULL: Self = Self {
        slot: 0,
        generation: 0,
    };

    /// Construct a handle from a slot and generation.
    #[must_use]
    pub const fn new(slot: u32, generation: u32) -> Self {
        Self { slot, generation }
    }
}

/// Host-issued immutable context (`SdContext`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdContext {
    /// Negotiation header.
    pub header: SdHeader,
    /// Owner identity.
    pub owner: SdHandle,
    /// Principal identity.
    pub principal: SdHandle,
    /// Session identity.
    pub session: SdHandle,
    /// Lifecycle epoch.
    pub epoch: u64,
    /// Context revision.
    pub revision: u64,
    /// Grant generation.
    pub grant_generation: u64,
    /// Operation code.
    pub opcode: u32,
    /// Reserved field; must be zero.
    pub reserved: u32,
}

/// Caller buffer copied by the callee (`SdBytes`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdBytes {
    /// Data pointer; valid for the duration of the call.
    pub data: *const u8,
    /// Data size in bytes.
    pub size: u32,
}

impl SdBytes {
    /// Construct a borrowed byte range.
    #[must_use]
    pub const fn new(data: *const u8, size: u32) -> Self {
        Self { data, size }
    }
}

/// Lifecycle snapshot (`SdState`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdState {
    /// Negotiation header.
    pub header: SdHeader,
    /// Lifecycle epoch.
    pub epoch: u64,
    /// Publication sequence.
    pub sequence: u64,
    /// Snapshot revision.
    pub revision: u64,
    /// `SdLifecycleState` value.
    pub lifecycle: u32,
    /// `SdReadiness` flags.
    pub readiness_flags: u32,
}

/// Callback borrowed for the duration of one lifecycle notification.
pub type SdStateCallback = unsafe extern "C" fn(user: *mut c_void, state: *const SdState);

/// Lifecycle interface (`SdLifecycleApi`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdLifecycleApi {
    /// Negotiation header.
    pub header: SdHeader,
    /// `snapshot(owner, out_state)`.
    pub snapshot:
        Option<unsafe extern "C" fn(owner: SdHandle, out_state: *mut SdState) -> SdResult>,
    /// `subscribe_current(owner, callback, user, out_subscription)`.
    pub subscribe_current: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            callback: Option<SdStateCallback>,
            user: *mut c_void,
            out_subscription: *mut SdHandle,
        ) -> SdResult,
    >,
    /// `unsubscribe(subscription)`.
    pub unsubscribe: Option<unsafe extern "C" fn(subscription: SdHandle) -> SdResult>,
}

/// Dispatch interface (`SdDispatchApi`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdDispatchApi {
    /// Negotiation header.
    pub header: SdHeader,
    /// `submit(context, opcode, request, out_operation)`.
    pub submit: Option<
        unsafe extern "C" fn(
            context: *const SdContext,
            opcode: u32,
            request: SdBytes,
            out_operation: *mut SdHandle,
        ) -> SdResult,
    >,
    /// `poll(context, operation, output, capacity, required)`.
    pub poll: Option<
        unsafe extern "C" fn(
            context: *const SdContext,
            operation: SdHandle,
            output: *mut u8,
            capacity: u32,
            required: *mut u32,
        ) -> SdResult,
    >,
    /// `cancel(context, operation)`.
    pub cancel:
        Option<unsafe extern "C" fn(context: *const SdContext, operation: SdHandle) -> SdResult>,
    /// `release(owner, operation)`.
    pub release: Option<unsafe extern "C" fn(owner: SdHandle, operation: SdHandle) -> SdResult>,
}

/// Credential interface (`SdCredentialApi`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdCredentialApi {
    /// Negotiation header.
    pub header: SdHeader,
    /// `authenticate(owner, credential, channel_proof, out_session)`.
    pub authenticate: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            credential: SdBytes,
            channel_proof: SdBytes,
            out_session: *mut SdHandle,
        ) -> SdResult,
    >,
    /// `obtain_context(owner, session, opcode, out_context)`.
    pub obtain_context: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            session: SdHandle,
            opcode: u32,
            out_context: *mut SdContext,
        ) -> SdResult,
    >,
    /// `release_session(owner, session)`.
    pub release_session:
        Option<unsafe extern "C" fn(owner: SdHandle, session: SdHandle) -> SdResult>,
}

/// Original task observation (`SdTaskInfo`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdTaskInfo {
    /// Negotiation header.
    pub header: SdHeader,
    /// Task handle.
    pub task: SdHandle,
    /// Execution context handle.
    pub context: SdHandle,
    /// `SdTaskPhase` value.
    pub phase: u32,
    /// `SdResult` domain error.
    pub error: u32,
    /// Defined task flags.
    pub flags: u32,
    /// Admission or exact commit writer revision.
    pub revision: u64,
    /// Publication sequence; starts at 1.
    pub sequence: u64,
}

/// Metadata for an immutable snapshot (`SdSnapshotInfo`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdSnapshotInfo {
    /// Negotiation header.
    pub header: SdHeader,
    /// Runtime epoch.
    pub runtime_epoch: u64,
    /// Base generation.
    pub base_generation: u64,
    /// Context handle.
    pub context: SdHandle,
    /// Context epoch.
    pub context_epoch: u64,
    /// Snapshot revision.
    pub revision: u64,
    /// Publication sequence.
    pub sequence: u64,
    /// Monotonic observation time in milliseconds.
    pub observed_monotonic_ms: u64,
}

/// Host-mediated value interface (`SdSemanticApi`, reserved U2a candidate layout).
///
/// The current host does not publish this layout at `SdHostApiV2::semantic`; it
/// publishes [`SdSemanticHostApiV2`](crate::SdSemanticHostApiV2) (schema version 7)
/// declared in `Native/semantic_host.h`. The baseline declaration remains frozen in
/// `Native/native.h` for the contract digest.
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdSemanticApi {
    /// Negotiation header.
    pub header: SdHeader,
    /// Resolve existing host authority for one invocation.
    pub bind_invocation: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            session: SdHandle,
            method: u32,
            target: SdHandle,
            revision: u64,
            invocation: *mut SdHandle,
        ) -> SdResult,
    >,
    /// Read cached immutable values.
    pub snapshot: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            invocation: SdHandle,
            method: u32,
            metadata: *mut SdSnapshotInfo,
            output: *mut u8,
            capacity: u32,
            required: *mut u32,
        ) -> SdResult,
    >,
    /// Copy and enqueue a bounded request.
    pub invoke: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            invocation: SdHandle,
            method: u32,
            input: SdBytes,
            task: *mut SdHandle,
        ) -> SdResult,
    >,
    /// Observe a task without executing it again.
    pub poll: Option<
        unsafe extern "C" fn(
            owner: SdHandle,
            invocation: SdHandle,
            task: SdHandle,
            info: *mut SdTaskInfo,
            output: *mut u8,
            capacity: u32,
            required: *mut u32,
        ) -> SdResult,
    >,
    /// Request cancellation without undo.
    pub cancel: Option<
        unsafe extern "C" fn(owner: SdHandle, invocation: SdHandle, task: SdHandle) -> SdResult,
    >,
    /// Release owned task storage.
    pub release: Option<unsafe extern "C" fn(owner: SdHandle, task: SdHandle) -> SdResult>,
    /// Release an owned invocation.
    pub release_invocation:
        Option<unsafe extern "C" fn(owner: SdHandle, invocation: SdHandle) -> SdResult>,
}

/// Borrowed host interfaces handed to `SimoderModule_PrepareV2` (`SdHostApiV2`).
#[repr(C, packed(4))]
#[derive(Clone, Copy)]
pub struct SdHostApiV2 {
    /// Negotiation header (`32`, `2`).
    pub header: SdHeader,
    /// Host-issued owner identity of this module.
    pub owner: SdHandle,
    /// Lifecycle table; null when unavailable.
    pub lifecycle: *const SdLifecycleApi,
    /// Dispatch table; null when unavailable.
    pub dispatch: *const SdDispatchApi,
    /// Credential table; null when unavailable.
    pub credentials: *const SdCredentialApi,
    /// Semantic table; null when unavailable. The current host points this slot at
    /// [`SdSemanticHostApiV2`](crate::SdSemanticHostApiV2) (`version = 7`, declared in
    /// `Native/semantic_host.h`); the baseline [`SdSemanticApi`] layout is the reserved
    /// U2a candidate and is not published by the current host.
    pub semantic: *const SdSemanticApi,
}

/// Exact module contract identity returned by `SimoderModule_QueryV2`.
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdModuleDescriptorV2 {
    /// Negotiation header (`56`, `2`).
    pub header: SdHeader,
    /// Host ABI version requested by the module.
    pub host_version: u32,
    /// Required base contract version.
    pub base_contract_version: u32,
    /// Reserved field; must be zero.
    pub reserved0: u32,
    /// Reserved field; must be zero.
    pub reserved1: u32,
    /// Exact canonical contract SHA-256.
    pub contract_sha256: [u8; 32],
}

impl SdModuleDescriptorV2 {
    /// Construct a zeroed caller-sized descriptor ready for `SimoderModule_QueryV2`.
    #[must_use]
    pub const fn new_for_query() -> Self {
        Self {
            header: SdHeader::new(SD_MODULE_DESCRIPTOR_V2_SIZE, SD_ABI_MAJOR),
            host_version: 0,
            base_contract_version: 0,
            reserved0: 0,
            reserved1: 0,
            contract_sha256: [0; 32],
        }
    }

    /// Construct the canonical descriptor for this crate.
    #[must_use]
    pub const fn canonical() -> Self {
        Self {
            header: SdHeader::new(SD_MODULE_DESCRIPTOR_V2_SIZE, SD_ABI_MAJOR),
            host_version: SD_HOST_VERSION,
            base_contract_version: SD_BASE_CONTRACT_VERSION,
            reserved0: 0,
            reserved1: 0,
            contract_sha256: SD_CONTRACT_SHA256,
        }
    }
}

/// Additive ABI 2.1 descriptor returned by `SimoderModule_QueryV2Ex`.
#[repr(C, packed(4))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SdModuleDescriptorV2Ex {
    /// Negotiation header (`56`, `1`).
    pub header: SdHeader,
    /// Root ABI major version requested by the module (`2`).
    pub abi_major: u32,
    /// Additive ABI minor version implemented by the module (`1`).
    pub abi_minor: u32,
    /// Minimum host minor version required by the module (`0`).
    pub min_host_minor: u32,
    /// Reserved feature bits; must be zero in ABI 2.1.
    pub feature_bits: u32,
    /// Exact v2 baseline contract SHA-256.
    pub contract_sha256: [u8; 32],
}

impl SdModuleDescriptorV2Ex {
    /// Construct a zeroed caller-sized descriptor ready for `SimoderModule_QueryV2Ex`.
    #[must_use]
    pub const fn new_for_query() -> Self {
        Self {
            header: SdHeader::new(
                SD_MODULE_DESCRIPTOR_V2EX_SIZE,
                SD_MODULE_DESCRIPTOR_V2EX_VERSION,
            ),
            abi_major: 0,
            abi_minor: 0,
            min_host_minor: 0,
            feature_bits: 0,
            contract_sha256: [0; 32],
        }
    }

    /// Construct the canonical ABI 2.1 descriptor for this crate.
    #[must_use]
    pub const fn canonical() -> Self {
        Self {
            header: SdHeader::new(
                SD_MODULE_DESCRIPTOR_V2EX_SIZE,
                SD_MODULE_DESCRIPTOR_V2EX_VERSION,
            ),
            abi_major: SD_ABI_MAJOR,
            abi_minor: SD_ABI_MINOR,
            min_host_minor: 0,
            feature_bits: SD_FEATURE_NONE,
            contract_sha256: SD_CONTRACT_SHA256,
        }
    }
}

// Pointer-free structures: identical layout on every target.

const _: () = assert!(size_of::<SdHeader>() == 8);
const _: () = assert!(size_of::<SdHandle>() == 8);
const _: () = assert!(size_of::<SdContext>() == 64);
const _: () = assert!(size_of::<SdState>() == 40);
const _: () = assert!(size_of::<SdResult>() == 4);
const _: () = assert!(size_of::<SdLifecycleState>() == 4);
const _: () = assert!(size_of::<SdModuleDescriptorV2>() == SD_MODULE_DESCRIPTOR_V2_SIZE as usize);
const _: () =
    assert!(size_of::<SdModuleDescriptorV2Ex>() == SD_MODULE_DESCRIPTOR_V2EX_SIZE as usize);
const _: () = assert!(core::mem::align_of::<SdContext>() == 4);
const _: () = assert!(core::mem::align_of::<SdState>() == 4);
const _: () = assert!(core::mem::offset_of!(SdContext, epoch) == 32);
const _: () = assert!(core::mem::offset_of!(SdContext, opcode) == 56);
const _: () = assert!(core::mem::offset_of!(SdState, readiness_flags) == 36);
const _: () = assert!(core::mem::offset_of!(SdModuleDescriptorV2, contract_sha256) == 24);
const _: () = assert!(core::mem::offset_of!(SdModuleDescriptorV2Ex, abi_major) == 8);
const _: () = assert!(core::mem::offset_of!(SdModuleDescriptorV2Ex, contract_sha256) == 24);

// Pointer-carrying structures: the C header's sizes hold on 32-bit x86.

#[cfg(target_pointer_width = "32")]
const _: () = {
    assert!(size_of::<SdBytes>() == 8);
    assert!(size_of::<SdLifecycleApi>() == 20);
    assert!(size_of::<SdDispatchApi>() == 24);
    assert!(size_of::<SdCredentialApi>() == 20);
    assert!(size_of::<SdTaskInfo>() == 52);
    assert!(size_of::<SdSnapshotInfo>() == 64);
    assert!(size_of::<SdSemanticApi>() == 36);
    assert!(size_of::<SdHostApiV2>() == SD_HOST_API_V2_SIZE as usize);
    assert!(core::mem::offset_of!(SdHostApiV2, owner) == 8);
    assert!(core::mem::offset_of!(SdHostApiV2, lifecycle) == 16);
    assert!(core::mem::offset_of!(SdHostApiV2, semantic) == 28);
    assert!(core::mem::offset_of!(SdTaskInfo, revision) == 36);
};

// On 64-bit hosts (unit tests only) pointer-bearing structures still pack to 4.
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<SdBytes>() == 12);
    assert!(size_of::<SdHostApiV2>() == 48);
    assert!(core::mem::align_of::<SdHostApiV2>() == 4);
};
