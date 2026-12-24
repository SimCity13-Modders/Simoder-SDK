# simoder-abi

Declaration-only Rust bindings for the Simoder native module **ABI v2**.

This crate mirrors [`../../Native/native.h`](../../Native/native.h),
[`../../Native/host_ext.h`](../../Native/host_ext.h),
[`../../Native/hooks.h`](../../Native/hooks.h) and
[`../../Native/semantic_host.h`](../../Native/semantic_host.h) and contains no
runtime, loader or host implementation. It provides:

- `#[repr(C)]`/`#[repr(C, packed(4))]` structures and constants for the v2 wire contract;
- compile-time `size_of`/`offset_of` checks matching the C header's assertions;
- `SdSemanticHostApiV2` and `SdGameOperationPermit` for the additive host semantic table
  (schema version 7) published at `SdHostApiV2::semantic`; the table has no module export.
  The frozen baseline `SdSemanticApi` layout in `native.h` remains the reserved U2a candidate
  and is not published by the current host;
- `export_module!`, which emits the five baseline
  `SimoderModule_*V2` exports plus the optional ABI 2.1 `QueryV2Ex` export (and
  optional `host_ext:` -> `SimoderModule_SetHostExtV2` for additive host services
  such as `SdLifecycleApi`, `log_message`, `query_mod_path`, and shared
  `SdVehicleDtUpdateApi` subscription) around author-provided lifecycle callbacks.
  Optional additive tables can also be requested with `observation_api:`
  (`SimoderModule_SetObservationApiV2`, `SdObservationApiV2`), `settings_api:`
  (`SimoderModule_SetSettingsApiV2`, `SdSettingsApiV2`: strictly own-mod read,
  replace, merge-patch and reset of the active module's persisted settings), and
  `tool_api:` (`SimoderModule_SetToolApiV2`, `SdToolApiV2`) for read-only host
  observations and native MCP tool registration, and `host_hooks:`
  (`SimoderModule_SetHostHooksV1`, `SdHostHooksV1`) for optional native seam hooks
  with bounded JSON metadata and stack-owned frame access. These are additive under ABI v2 and do not change
  `SdHostApiV2` or `SD_CONTRACT_SHA256_HEX`.

## Usage

```toml
[dependencies]
simoder-abi = { path = "vendor/Simoder-SDK/crates/simoder-abi" }
```

```rust
use simoder_abi::{SdHandle, SdHostApiV2, SdResult, export_module};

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
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}
```

Build the resulting `cdylib` for `i686-pc-windows-msvc`. The host validates the
canonical descriptor (`SD_CONTRACT_SHA256_HEX`) and the five export names before
admission. A native module also requires `simoder.base` and explicit user trust.

The macro expands `#[unsafe(no_mangle)] pub unsafe extern "C"` wrappers, so the
consuming crate must permit `unsafe` code. The generated `QueryV2` fills the
canonical descriptor; the other wrappers reject a null host and forward the owner
handle unchanged. The author callbacks must not panic or unwind across the FFI
boundary.

## Layout

- Pointer-free structures are checked on every target.
- Pointer-bearing structures are checked on `target_pointer_width = "32"` and, for the hook
  structures (`SdHookFrame`, `SdHostHooksV1`), `SdSettingsApiV2`, `SdSemanticHostApiV2` and
  `SdGameOperationPermit`, also on `target_pointer_width = "64"`.
- The crate is `#![no_std]` and has no runtime dependencies.

## Compatibility

The current crate represents the additive ABI **2.1** extension on top of the
frozen 2.0 baseline. The v2 layout is frozen; additive host facets are negotiated
  through optional exports rather than by growing `SdHostApiV2`. `export_module!`
  always emits the baseline `QueryV2` and the optional `QueryV2Ex`, so a 2.0 host
  loads the module with baseline behavior. `SetObservationApiV2`,
  `SetSettingsApiV2` and `SetToolApiV2` are further optional exports on the same
  terms; see
[`../../Native/compatibility.md`](../../Native/compatibility.md) for the table
versions and delivery order. The contract digest and compatibility policy are
maintained in `Native/compatibility.md` and `Native/native-compat.json`.
