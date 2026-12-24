#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Declaration-only Rust bindings for the Simoder native module **ABI v2**.
//!
//! This crate mirrors `Native/native.h`, `Native/host_ext.h`, `Native/hooks.h` and
//! `Native/semantic_host.h` for Rust authors. It contains no runtime, no host
//! implementation and no loader: it defines the wire layout, the canonical
//! descriptor, and the [`export_module!`] macro that emits the five required
//! `SimoderModule_*V2` exports around author-provided lifecycle functions.
//!
//! The C header remains the canonical cross-language artifact. Rust callers must
//! use the same `#[repr(C, packed(4))]` layout; the compile-time assertions in this
//! crate are the Rust side of the header's `sizeof`/`offsetof` checks.
//!
//! # Example
//!
//! ```ignore
//! use simoder_abi::{SdHostApiV2, SdResult, export_module};
//!
//! fn prepare(_host: *const SdHostApiV2) -> SdResult {
//!     SdResult::OK
//! }
//!
//! fn admit(_owner: simoder_abi::SdHandle) -> SdResult {
//!     SdResult::OK
//! }
//!
//! fn quiesce(_owner: simoder_abi::SdHandle) -> SdResult {
//!     SdResult::OK
//! }
//!
//! fn drain(_owner: simoder_abi::SdHandle) -> SdResult {
//!     SdResult::OK
//! }
//!
//! export_module! {
//!     prepare: prepare,
//!     admit: admit,
//!     quiesce: quiesce,
//!     drain: drain,
//! }
//! ```
//!
//! The macro expands to `#[unsafe(no_mangle)] pub unsafe extern "C"` wrappers, so
//! the consuming crate must permit `unsafe` code (the wrappers dereference the
//! caller's descriptor pointer). The crate itself remains `#![forbid(unsafe_code)]`.

mod hooks;
mod host_ext;
mod semantic_host;
mod types;

pub use hooks::*;
pub use host_ext::*;
pub use semantic_host::*;
pub use types::*;

/// Fill `descriptor` with the canonical ABI v2 identity.
///
/// A caller-supplied header may be zero-initialized or already contain the v2
/// size/version; any other value fails with [`SdResult::VERSION`] and leaves the
/// descriptor untouched. On success every identity field is overwritten.
pub fn fill_canonical_descriptor(descriptor: &mut SdModuleDescriptorV2) -> SdResult {
    let size = descriptor.header.size;
    let version = descriptor.header.version;
    if (size != 0 && size != SD_MODULE_DESCRIPTOR_V2_SIZE)
        || (version != 0 && version != SD_ABI_MAJOR)
    {
        return SdResult::VERSION;
    }
    descriptor.header = SdHeader {
        size: SD_MODULE_DESCRIPTOR_V2_SIZE,
        version: SD_ABI_MAJOR,
    };
    descriptor.host_version = SD_HOST_VERSION;
    descriptor.base_contract_version = SD_BASE_CONTRACT_VERSION;
    descriptor.reserved0 = 0;
    descriptor.reserved1 = 0;
    descriptor.contract_sha256 = SD_CONTRACT_SHA256;
    SdResult::OK
}

/// Validate a descriptor returned by `SimoderModule_QueryV2` or supplied by a host.
///
/// The check is intentionally exact: header size/version, host ABI, base contract,
/// reserved fields and the canonical contract digest must all match this crate.
pub fn validate_canonical_descriptor(descriptor: &SdModuleDescriptorV2) -> SdResult {
    let size = descriptor.header.size;
    let version = descriptor.header.version;
    let host_version = descriptor.host_version;
    let base_contract_version = descriptor.base_contract_version;
    let reserved0 = descriptor.reserved0;
    let reserved1 = descriptor.reserved1;
    let contract_sha256 = descriptor.contract_sha256;
    if size != SD_MODULE_DESCRIPTOR_V2_SIZE
        || version != SD_ABI_MAJOR
        || host_version != SD_HOST_VERSION
        || base_contract_version != SD_BASE_CONTRACT_VERSION
        || reserved0 != 0
        || reserved1 != 0
        || contract_sha256 != SD_CONTRACT_SHA256
    {
        return SdResult::VERSION;
    }
    SdResult::OK
}

/// Fill `descriptor` with the canonical ABI 2.1 identity.
///
/// A caller-supplied header may be zero-initialized or already contain the 2.1
/// size/version; any other value fails with [`SdResult::VERSION`] and leaves the
/// descriptor untouched. On success every field is overwritten. The contract
/// digest stays the v2 baseline digest; 2.1 is additive.
pub fn fill_canonical_descriptor_ex(descriptor: &mut SdModuleDescriptorV2Ex) -> SdResult {
    let size = descriptor.header.size;
    let version = descriptor.header.version;
    if (size != 0 && size != SD_MODULE_DESCRIPTOR_V2EX_SIZE)
        || (version != 0 && version != SD_MODULE_DESCRIPTOR_V2EX_VERSION)
    {
        return SdResult::VERSION;
    }
    descriptor.header = SdHeader {
        size: SD_MODULE_DESCRIPTOR_V2EX_SIZE,
        version: SD_MODULE_DESCRIPTOR_V2EX_VERSION,
    };
    descriptor.abi_major = SD_ABI_MAJOR;
    descriptor.abi_minor = SD_ABI_MINOR;
    descriptor.min_host_minor = 0;
    descriptor.feature_bits = SD_FEATURE_NONE;
    descriptor.contract_sha256 = SD_CONTRACT_SHA256;
    SdResult::OK
}

/// Validate a descriptor returned by `SimoderModule_QueryV2Ex`.
///
/// The check is exact for the canonical 2.1 descriptor: header size/version,
/// major/minor, minimum host minor, reserved feature bits and the baseline digest.
pub fn validate_canonical_descriptor_ex(descriptor: &SdModuleDescriptorV2Ex) -> SdResult {
    let size = descriptor.header.size;
    let version = descriptor.header.version;
    let abi_major = descriptor.abi_major;
    let abi_minor = descriptor.abi_minor;
    let min_host_minor = descriptor.min_host_minor;
    let feature_bits = descriptor.feature_bits;
    let contract_sha256 = descriptor.contract_sha256;
    if size != SD_MODULE_DESCRIPTOR_V2EX_SIZE
        || version != SD_MODULE_DESCRIPTOR_V2EX_VERSION
        || abi_major != SD_ABI_MAJOR
        || abi_minor != SD_ABI_MINOR
        || min_host_minor != 0
        || feature_bits != SD_FEATURE_NONE
        || contract_sha256 != SD_CONTRACT_SHA256
    {
        return SdResult::VERSION;
    }
    SdResult::OK
}

/// Emit the five baseline `SimoderModule_*V2` exports, the optional
/// `SimoderModule_QueryV2Ex` ABI 2.1 negotiation export, and any selected additive
/// host-service exports (`SetHostExtV2`, `SetObservationApiV2`, `SetSettingsApiV2`,
/// `SetToolApiV2`, `SetHostHooksV1`, `SetRendererApiV1`, `SetUiActionsApiV1`).
///
/// The author supplies safe functions with these signatures:
///
/// - `prepare: fn(*const SdHostApiV2) -> SdResult`
/// - `admit: fn(SdHandle) -> SdResult`
/// - `quiesce: fn(SdHandle) -> SdResult`
/// - `drain: fn(SdHandle) -> SdResult`
/// - optional `host_ext: fn(*const SdHostExtV2) -> SdResult`
/// - optional `observation_api: fn(*const SdObservationApiV2) -> SdResult`
/// - optional `settings_api: fn(*const SdSettingsApiV2) -> SdResult`
/// - optional `tool_api: fn(*const SdToolApiV2) -> SdResult`
/// - optional `host_hooks: fn(*const SdHostHooksV1) -> SdResult`
/// - optional `renderer_api: fn(*const SdRendererApiV1) -> SdResult`
/// - optional `ui_actions_api: fn(*const SdUiActionsApiV1) -> SdResult`
///
/// The generated `SimoderModule_QueryV2` validates the host version, fills the
/// canonical descriptor and returns the result code. `SimoderModule_QueryV2Ex`
/// fills the additive 2.1 descriptor; an old host simply never calls it. The
/// other wrappers reject a null host pointer and forward the owner handle unchanged.
/// Optional host-service setters reject a null table with `SD_INVALID` and forward
/// the borrowed table to the author callback.
///
/// # Safety
///
/// The exported functions are called by the host with pointers valid for the
/// duration of the call. The author's `prepare` must treat `host` as borrowed and
/// must not retain it after returning.
#[macro_export]
macro_rules! export_module {
    (
        $(host_ext: $host_ext:path,)?
        $(observation_api: $observation_api:path,)?
        $(settings_api: $settings_api:path,)?
        $(tool_api: $tool_api:path,)?
        $(host_hooks: $host_hooks:path,)?
        $(renderer_api: $renderer_api:path,)?
        $(ui_actions_api: $ui_actions_api:path,)?
        prepare: $prepare:path,
        admit: $admit:path,
        quiesce: $quiesce:path,
        drain: $drain:path $(,)?
    ) => {
        /// `SimoderModule_QueryV2`: negotiate ABI v2 and populate the canonical descriptor.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_QueryV2(
            host_version: u32,
            descriptor: *mut $crate::SdModuleDescriptorV2,
        ) -> i32 {
            if descriptor.is_null() {
                return $crate::SdResult::INVALID.as_raw();
            }
            if host_version != $crate::SD_HOST_VERSION {
                return $crate::SdResult::VERSION.as_raw();
            }
            // SAFETY: Non-null descriptor supplied by the host for this call.
            let descriptor = unsafe { &mut *descriptor };
            $crate::fill_canonical_descriptor(descriptor).as_raw()
        }

        /// `SimoderModule_QueryV2Ex`: negotiate additive ABI 2.1 and fill its descriptor.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_QueryV2Ex(
            host_version: u32,
            descriptor: *mut $crate::SdModuleDescriptorV2Ex,
        ) -> i32 {
            if descriptor.is_null() {
                return $crate::SdResult::INVALID.as_raw();
            }
            if host_version != $crate::SD_HOST_VERSION {
                return $crate::SdResult::VERSION.as_raw();
            }
            // SAFETY: Non-null descriptor supplied by the host for this call.
            let descriptor = unsafe { &mut *descriptor };
            $crate::fill_canonical_descriptor_ex(descriptor).as_raw()
        }

        /// `SimoderModule_PrepareV2`: stage the module without starting listeners.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_PrepareV2(host: *const $crate::SdHostApiV2) -> i32 {
            if host.is_null() {
                return $crate::SdResult::INVALID.as_raw();
            }
            $prepare(host).as_raw()
        }

        /// `SimoderModule_AdmitV2`: activate the module after host readiness.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_AdmitV2(owner: $crate::SdHandle) -> i32 {
            $admit(owner).as_raw()
        }

        /// `SimoderModule_QuiesceV2`: close admission without blocking.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_QuiesceV2(owner: $crate::SdHandle) -> i32 {
            $quiesce(owner).as_raw()
        }

        /// `SimoderModule_DrainV2`: confirm that no callbacks remain in flight.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn SimoderModule_DrainV2(owner: $crate::SdHandle) -> i32 {
            $drain(owner).as_raw()
        }

        $(
            /// `SimoderModule_SetHostExtV2`: receive additive host services before `PrepareV2`.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetHostExtV2(
                ext: *const $crate::SdHostExtV2,
            ) -> i32 {
                if ext.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $host_ext(ext).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetObservationApiV2`: receive the read-only observation table.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetObservationApiV2(
                api: *const $crate::SdObservationApiV2,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $observation_api(api).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetSettingsApiV2`: receive the additive per-mod settings table.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetSettingsApiV2(
                api: *const $crate::SdSettingsApiV2,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $settings_api(api).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetToolApiV2`: receive the native tool-registration table.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetToolApiV2(
                api: *const $crate::SdToolApiV2,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $tool_api(api).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetHostHooksV1`: receive the additive seam-hook table before `PrepareV2`.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetHostHooksV1(
                api: *const $crate::SdHostHooksV1,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $host_hooks(api).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetRendererApiV1`: receive the native renderer table before `PrepareV2`.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetRendererApiV1(
                api: *const $crate::SdRendererApiV1,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $renderer_api(api).as_raw()
            }
        )?

        $(
            /// `SimoderModule_SetUiActionsApiV1`: receive the native UI-actions table before `PrepareV2`.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn SimoderModule_SetUiActionsApiV1(
                api: *const $crate::SdUiActionsApiV1,
            ) -> i32 {
                if api.is_null() {
                    return $crate::SdResult::INVALID.as_raw();
                }
                $ui_actions_api(api).as_raw()
            }
        )?
    };
}
