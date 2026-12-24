# Native host ABI version 2

This declaration-only package is the canonical source for the native module
boundary. Runtime compatibility is qualified by the separate DevTools native-module
fixtures; it is not a compiler, runtime implementation or execution permission.
SDK 0.4.0 is verified against Simoder 0.4.0 (commit `1e89185c3338c9cc0c748e4a7085242506fe890a`; see `../CONTRACTS.md`).
The current host supports Query/Prepare/Admit/Quiesce/Drain and the optional `QueryV2Ex`,
`SetHostExtV2`, `SetHostHooksV1`, `SetDiagnosticSeamsV1`, `SetObservationApiV2`,
`SetSettingsApiV2`, `SetToolApiV2`, `SetRendererApiV1` and `SetUiActionsApiV1` extensions.
Production admission is gated by the mandatory `simoder.base` module. The
host passes a non-null semantic table ([`semantic_host.h`](semantic_host.h),
`SdSemanticHostApiV2` schema version 7 in every build: the automation host is always
compiled, not a Cargo feature) and a non-null `SdLifecycleApi` table in
`SdHostApiV2::lifecycle_api_ptr` (`snapshot`, `subscribe_current`, `unsubscribe`).
The frozen baseline `Native/native.h` types the semantic slot as `const SdSemanticApi *`;
that reserved U2a candidate layout is not published by the current host.
Runtime opt-in (strict automation scope + owner/client grant + consent) is the security
boundary; diagnostic capability lives in inert runtime-armed seams and a separate diagnostic mod
(no probe Cargo features).
Hosts that support `SdHostExtV2` ([`host_ext.h`](host_ext.h)) also probe the optional `SimoderModule_SetHostExtV2`
export before `PrepareV2`, supplying attributed logging (`log_message`), owner-scoped
host-managed path queries (`query_mod_path`; no existence or canonicalization check), and shared
`cTransportVehicle::DtUpdate` hook chaining (`SdVehicleDtUpdateApi`). Dispatch and credentials
remain NULL. Their declarations reserve the accepted contract layout, but a non-null assertion in
a header is not a runtime capability. The lifecycle table implements the `Native/abi_v1.h` C08
lifecycle contract (admission, in-flight tracking, self/callback `SD_BUSY`, outside-thread drain,
owner-deactivation cleanup; the separate `Native/conformance.md` C08/BASE007 ordered-sequence /
overflow-mailbox items remain open design work / NOT_RUN): callbacks must not block or mutate reentry,
`unsubscribe` from inside a lifecycle callback (including
self-unsubscribe) returns `SD_BUSY`, an `unsubscribe` from another thread closes admission and
drains in-flight callbacks before returning `SD_OK`, owner deactivation closes, drains and
removes that owner's subscriptions, and removed or stale handles return `SD_STALE` (see
`../CONTRACTS.md`).
Admission returns `SD_NOT_READY` whenever Base readiness or host `Ready` is absent.
The same header declares three further additive optional exports under ABI v2:
`SimoderModule_SetObservationApiV2` (`SdObservationApiV2`: owner-checked read-only host
observations `host-status`, `region-load`, `surface-lane`, `runtime`, `logs`),
`SimoderModule_SetSettingsApiV2` (`SdSettingsApiV2`: strictly own-mod persisted settings —
`get_settings`, `set_settings`, `patch_settings` and `reset_settings`, with no `modId` argument
and no cross-mod API; a deactivated owner returns `SD_STALE`), and
`SimoderModule_SetToolApiV2` (`SdToolApiV2`: owner-checked native MCP tool registration into
`HostToolRegistry`, with callbacks on the MCP caller thread and an in-flight drain guard),
`SimoderModule_SetRendererApiV1` (`SdRendererApiV1`: owner-bound renderer control shared with
script `api.renderer`, gated by the manifest `renderer.shader` capability) and
`SimoderModule_SetUiActionsApiV1` (`SdUiActionsApiV1`: generation-scoped generic UI action
set/get shared with script `api.uiActions`).
Each table carries its own `SdHeader` and owner handle. The current Simoder host resolves and
delivers all eight optional extension tables before `PrepareV2` in the order `SetHostExtV2` →
`SetHostHooksV1` → `SetDiagnosticSeamsV1` → `SetObservationApiV2` → `SetSettingsApiV2` →
`SetToolApiV2` → `SetRendererApiV1` → `SetUiActionsApiV1` → `PrepareV2`;
each setter is optional independently and a non-`SD_OK` result from any delivered setter fails
preparation. They do not change `SdHostApiV2`, `SdHostExtV2` or `SD_CONTRACT_SHA256_HEX`
(see `../CONTRACTS.md`).

[`hooks.h`](hooks.h) declares the optional `SimoderModule_SetHostHooksV1` export and the
owner-scoped `SdHostHooksV1` hook table. It runs after `SetHostExtV2` and before
`SetObservationApiV2`/`PrepareV2`; a non-`SD_OK` result fails admission. The current Simoder host
delivers it when exported (see `../CONTRACTS.md`). Modules can
register `pre`/`post`/`override`
callbacks on catalogued targets, read bounded UTF-8 JSON target/hook metadata, and access the
current invocation frame (`get_arg`/`set_arg`/`get_return`/`set_return`/`block`/`next`/
`get_field`/`set_field`). Pointer-typed values and receiver addresses are opaque (`self_present`
only; pointer slots return `SD_DENIED`), and the frame is valid only during its callback.
`GetFunction`, data leases and custom events are not part of V1. The hook surface is additive to
ABI 2.0 and does not alter `SdHostExtV2` or `SD_CONTRACT_SHA256_HEX`.

[`diagnostic_seams.h`](diagnostic_seams.h) declares the optional
`SimoderModule_SetDiagnosticSeamsV1` export and the owner-scoped `SdDiagnosticSeamsV1` table
(layer-scaling override mask and render-capture sink/readback control). The host keeps the seams
inert: no hook, capture work or file output exists until an admitted diagnostic mod arms them,
and owner teardown clears that owner's arming. `SdRenderCaptureSinkV1` carries the seven required
surface callbacks plus an optional draw-capture pair with the layout handshake (`332` x86 / `480`
x64, prefix `256`, max shader copy `65536`). The host owns only the raw D3D9 readback shims;
selection, scheduling, encoding and output belong to `Simoder-DevTools-Diagnostics`. This table
is additive to ABI 2.0 and does not alter `SdHostApiV2`, `SdHostExtV2`, `hooks.h` or
`SD_CONTRACT_SHA256_HEX`. The Rust `simoder-abi` crate does not yet wrap this table; native
modules that consume it use the C header directly.

[`semantic_host.h`](semantic_host.h) declares the host semantic table `SdSemanticHostApiV2`
(schema version 7; x86 size `44`, x64 size `80`) published at `SdHostApiV2::semantic` in every
build, plus the v7 `SdGameOperationPermit` borrowed for `scoped_game_operation`. The layout is
append-only from v1 (`eval_ui_js`) through v7 (`scoped_game_operation`); callers gate optional
fields on `header.version` and `header.size`. The table is not a sandbox: game operations still
require the armed automation scope, owner/client grant, consent and per-request admission. The
Rust `simoder-abi` crate declares `SdSemanticHostApiV2` and `SdGameOperationPermit`.

The documented alpha loading target is PE32 x86 with no entry point, TLS, resources,
bound/delay imports or CLR, named kernel32 imports only and no CRT dependency.
The current host loader validates PE32/x86, file/`SizeOfImage` bounds and SHA-256;
it does not yet reject entry-point, TLS or import deviations. Do not rely on the
stricter target as if it were enforced. Explicit reviewed content and native trust
are required before loading; native code is unrestricted. Images and borrowed host
tables stay retained until process exit. This is not yet the general native-mod
installation workflow or publisher authentication.

The generated `native.h` header still carries a stale candidate-only comment from
`generate.py`; the ABI v2 exports and contract digest are shipped. Do not infer
from that comment that native modules are unimplemented. The Rust declaration
surface lives in [`../crates/simoder-abi`](../crates/simoder-abi).

## Compatibility

The baseline **ABI 2.0** is frozen: `SdHostApiV2`, `SdModuleDescriptorV2`, the
five required `SimoderModule_*V2` exports and the v2 loading profile do not
change within major 2. Additive **ABI 2.1** is negotiated through the optional
`SimoderModule_QueryV2Ex` export declared in [`native_ex.h`](native_ex.h); a
2.1 module also exports baseline `QueryV2`, so a 2.0 host loads it with baseline
behavior. The current host resolves the required `QueryV2` first, then optional
`QueryV2Ex`, then the optional additive tables in the order listed above before `PrepareV2`;
`QueryV3` is reserved for a future major and is not probed yet.

[`compatibility.md`](compatibility.md) defines the version axes, negotiation,
hash semantics, manifest fields and deprecation window.
[`native-compat.json`](native-compat.json) lists supported
`(major, minor, contract digest, SDK version)` tuples. The baseline digest stays
`00c98e36f669c6c4f16f7ffd9073130ae9798543b3d0759d7c1937f443e6e236`.

Numeric registry schema.json, generate.py, inherited abi_v1.h/baseline-schema.json
and the joint/native/value/conformance contracts form identity.json. Regeneration
changes the ABI identity when any normative input changes. Generated native.h and
identity.json are excluded from the input hash map; the additive headers (`host_ext.h`,
`hooks.h`, `diagnostic_seams.h`, `semantic_host.h`) are outside the baseline input
bundle and are pinned by `sdk-manifest.json`. Relocation from the accepted baseline
intentionally rebinds the identity; the original accepted bundle digest is
273d45c89b5605f012e6eff0fabb917e92dd0ad94507521c8980a1a1b8c0e3ea.
Consumers pin canonical generated file hashes and explicitly refresh copies.
The contract documents (`joint-contract.md`, `native-boundary.md`, `value-contract.md`,
`conformance.md`) are normative inputs of the frozen baseline digest and retain historical stage
wording; current host behavior is described by this README, `compatibility.md` and
`../CONTRACTS.md`. C01-C18 are not all implemented or tested by this host revision. Runtime
behavioral evidence belongs to its release record.
