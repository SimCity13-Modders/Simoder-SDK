# Native ABI compatibility policy

This document defines how Simoder native modules remain loadable across SDK and
host releases. It is a contract for `Simoder`, `Simoder-SDK` and native-mod
authors, not a runtime implementation.

## Version axes

- **SDK release** (`0.4.0`, `0.4.1`, ...) is a package version. It may change
  documentation, generators or tooling without changing the native ABI.
- **ABI major** is a breaking wire/lifecycle change. A new major gets new
  `SimoderModule_*V{n}` exports; the previous major stays loadable for the
  deprecation window.
- **ABI minor** is additive. It is negotiated through optional exports or
  versioned tables; it never changes an existing structure's size, offset,
  semantics or required export set.

The current baseline is **ABI 2.0**. The additive extension in
[`native_ex.h`](native_ex.h) is **ABI 2.1**.

## Baseline is frozen

For the lifetime of ABI major 2:

- `SdHostApiV2` stays exactly 32 bytes on x86; do not append fields.
- `SdModuleDescriptorV2` stays exactly 56 bytes; do not append fields.
- `SdResult` values `0..=11` and the later `12..=16` keep their meaning.
- `SimoderModule_QueryV2`, `PrepareV2`, `AdmitV2`, `QuiesceV2` and `DrainV2`
  remain the required exports. Every ABI 2.x module exports all five.
- The v2 loading profile is part of the contract. Do not tighten entry-point,
  TLS or import checks within ABI 2; that would reject already-approved modules.

Additive host features use new optional exports or new versioned tables. They
must not grow an existing structure that a 2.0 module validates exactly.

## Additive host tables

The SDK declares the following optional exports. A module exports only the setters
it understands, and a host probes each independently. **Current host projection:**
the Simoder host resolves and delivers all eight optional tables before `PrepareV2`
in the order `SetHostExtV2` → `SetHostHooksV1` → `SetDiagnosticSeamsV1` →
`SetObservationApiV2` → `SetSettingsApiV2` → `SetToolApiV2` → `SetRendererApiV1` →
`SetUiActionsApiV1` (after probing optional `QueryV2Ex`); each setter remains optional and
a non-`SD_OK` result from any delivered setter fails preparation. Treat every one of
them as optional.

| Export | Table | Purpose |
| --- | --- | --- |
| `SimoderModule_SetHostExtV2` | `SdHostExtV2` (version 1) | Attributed logging, owner-scoped host-managed path queries (no existence or canonicalization check), shared vehicle tick chain. |
| `SimoderModule_SetHostHooksV1` | `SdHostHooksV1` (version 1) | Optional native seam hooks (`Native/hooks.h`): `pre`/`post`/`override` registration on catalogued targets, bounded JSON metadata and stack-owned frame access. Pointer-typed values and receiver addresses are opaque; `GetFunction`, data leases and custom events are not part of V1. |
| `SimoderModule_SetDiagnosticSeamsV1` | `SdDiagnosticSeamsV1` (version 1) | Inert runtime-armed diagnostic seams (`Native/diagnostic_seams.h`): owner-scoped layer-scaling override mask and render-capture sink/readback control (`SdRenderCaptureSinkV1`, `SdRenderCaptureControlV1`). The seams change nothing until an admitted diagnostic owner arms them; policy, scheduling, encoding and output live in the diagnostic mod, and owner teardown clears that owner's arming. |
| `SimoderModule_SetObservationApiV2` | `SdObservationApiV2` (version 1) | Owner-checked read-only host observations (`host-status`, `region-load`, `surface-lane`, `runtime`, `logs`). |
| `SimoderModule_SetSettingsApiV2` | `SdSettingsApiV2` (version 1) | Strictly own-mod persisted settings: `get_settings`, `set_settings`, `patch_settings` (merge patch; JSON `null` removes a key) and `reset_settings`. No `modId` argument and no cross-mod API; a deactivated owner returns `SD_STALE`. |
| `SimoderModule_SetToolApiV2` | `SdToolApiV2` (version 1) | Owner-checked native MCP tool registration into `HostToolRegistry`; callbacks run on the MCP caller thread and an in-flight guard makes `DrainV2` return `SD_BUSY`. |
| `SimoderModule_SetRendererApiV1` | `SdRendererApiV1` (version 1, `request`) | Owner-bound renderer control shared with script `api.renderer`: bounded JSON methods `status`, `packs`, `programs`, `errors`, `inspect`, `select`, `reload`, `refresh`; requires the manifest `renderer.shader` capability; stale owners return `SD_STALE`, missing capability `SD_DENIED`, short buffers `SD_BUFFER_SMALL`. |
| `SimoderModule_SetUiActionsApiV1` | `SdUiActionsApiV1` (version 1, `set`, `get`) | Generation-scoped generic UI action channel shared with script `api.uiActions`; `set(actionId, enabled)` validates `[A-Za-z0-9_.:-]{1,64}`, `get(actionId)` aggregates active owners, and retirement revokes the generation's actions. The host never interprets action ids. |

Each table carries its own `SdHeader { size, version = 1 }` and an owner handle;
a host that publishes a table uses a stable owner-scoped address until process
exit. `SdHostHooksV1`, `SdDiagnosticSeamsV1`, `SdObservationApiV2`, `SdSettingsApiV2`,
`SdToolApiV2`, `SdRendererApiV1` and `SdUiActionsApiV1` do not change `SdHostApiV2`, `SdHostExtV2`, the required lifecycle
exports or `SD_CONTRACT_SHA256_HEX`. The current host delivers the setters before
`PrepareV2` in the order `SetHostExtV2`, `SetHostHooksV1`, `SetDiagnosticSeamsV1`,
`SetObservationApiV2`, `SetSettingsApiV2`, `SetToolApiV2`, `SetRendererApiV1`,
`SetUiActionsApiV1`, then `PrepareV2`; each is
optional independently, and a non-`SD_OK` result from any delivered setter fails
preparation (and deactivates the owner). A null table or a header mismatch is rejected
with `SD_INVALID` / `SD_VERSION`; a non-`SD_OK` hook-table delivery fails admission.
Existing traffic-module-compatible layouts remain unchanged.

## Semantic host table

The host also publishes the semantic table `SdSemanticHostApiV2` (declared in
[`semantic_host.h`](semantic_host.h); host implementation
`crates/simoder-d3d9/src/win32_semantic_abi.rs`) through the `SdHostApiV2::semantic`
slot (`semantic_api_ptr` in the host/MCP Rust declarations) rather than through a setter
export. The current host publishes `version = 7` and `size = 44` on x86 (`80` on x64) in
every build, including the production `d3d9.dll`; the automation host is unconditional,
not a Cargo feature.

The layout is append-only: v1 `eval_ui_js`, v2 `log_message`, v3
`list_mod_tools`/`invoke_mod_tool`, v4 `set_mod_enabled`/`runtime_snapshot`, v5
`install_debug_tool_overlay`, v6 `game_operation`, v7
`scoped_game_operation`/`SdGameOperationPermit`. A module checks `header.version` and
`header.size` before reading a versioned field; the current host populates both v6/v7
callbacks. The frozen baseline `Native/native.h` types the slot as `const SdSemanticApi *`;
that reserved U2a candidate layout is not published by the current host. The table is not
a sandbox and does not grant an agent session: game operations still require the armed
automation scope, a current owner/client grant, user consent and per-request admission.
Additive headers such as `semantic_host.h` do not alter `SdHostApiV2` or
`SD_CONTRACT_SHA256_HEX`.

## Negotiation order

The current host resolves and calls exports in this order:

1. `SimoderModule_QueryV2` (required, ABI 2.0 baseline; a missing `QueryV2` refuses the
   module before any optional export is resolved),
2. `SimoderModule_QueryV2Ex` (optional, ABI 2.1),
3. `SimoderModule_SetHostExtV2` (optional; delivered before `PrepareV2`),
4. `SimoderModule_SetHostHooksV1` (optional; delivered before `PrepareV2`),
5. `SimoderModule_SetDiagnosticSeamsV1` (optional; delivered before `PrepareV2`),
6. `SimoderModule_SetObservationApiV2` (optional; delivered before `PrepareV2`),
7. `SimoderModule_SetSettingsApiV2` (optional; delivered before `PrepareV2`),
8. `SimoderModule_SetToolApiV2` (optional; delivered before `PrepareV2`),
9. `SimoderModule_SetRendererApiV1` (optional; delivered before `PrepareV2`),
10. `SimoderModule_SetUiActionsApiV1` (optional; delivered before `PrepareV2`),
11. `SimoderModule_PrepareV2` (required; `AdmitV2`, `QuiesceV2` and `DrainV2` follow as the
   lifecycle proceeds).

A `SD_BUSY` drain is retryable: failed-admission cleanup is queued and retried before
the next admission and at shutdown (the failed generation stays `Stopping` and a
same-`mod_id` re-prepare reports `Conflict` until it drains); `revokeNative` returns
an error on `SD_BUSY`/other results and keeps the owner without recording `denied`
until the user retries; shutdown re-queues `SD_BUSY` owners and marks host `Stopped`
only when an owner's drain returns `SD_OK` (zero admitted owners never mark `Stopped`
through that path).

`SimoderModule_QueryV3` is reserved for a future major and is not probed by the
current host; a future host/major that adds it would probe `QueryV3` before
`QueryV2Ex`. A 2.0-aware host calls only `QueryV2`. A 2.1 module therefore
exports both `QueryV2` and `QueryV2Ex`; on an old host it runs with baseline
behavior and no 2.1 features. `QueryV2Ex` returns:

- `header = { size = 56, version = 1 }`,
- `abi_major = 2`,
- `abi_minor = 1`,
- `min_host_minor = 0` (the baseline is sufficient for the module itself),
- `feature_bits = 0` (reserved in 2.1; unknown bits are rejected),
- `contract_sha256` = the **baseline** v2 contract digest.

`QueryV2Ex` takes the root host major (`2`). A mismatch returns `SD_VERSION` and
writes no partial descriptor.

## Lifecycle table conformance

The current host publishes a non-null `SdHostApiV2.lifecycle` (`snapshot`,
`subscribe_current`, `unsubscribe`) and implements the `Native/abi_v1.h` C08 lifecycle
contract. `snapshot`
reports the global host epoch/sequence/revision counters, lifecycle state and
readiness flags. `subscribe_current` registers a per-owner subscription (cap 64;
`SD_RESOURCE_LIMIT` beyond that), publishes the handle before delivering the
current state synchronously, and returns `SD_STALE` with the out handle cleared
if admission closed before the initial snapshot. Callbacks run with no host lock
held and must not block or mutate; `unsubscribe` issued from inside a lifecycle
callback (self-unsubscribe included) returns `SD_BUSY` without closing
admission. An `unsubscribe` from another thread closes admission and waits for
in-flight callbacks before returning `SD_OK`, so no callback for that
subscription runs after it returns; owner deactivation performs the same
close/drain/removal. Removed or stale handles return `SD_STALE`. The host's
`simoder-d3d9` unit tests cover these C08 behaviors; see `../CONTRACTS.md`.
This conformance claim covers the `Native/abi_v1.h` lifecycle table contract
(admission, in-flight tracking, self/callback `SD_BUSY`, outside-thread drain and
owner-deactivation cleanup). The `Native/conformance.md` C08/BASE007 row also names
ordered-transition sequencing and overflow-mailbox requirements; those remain open design work /
NOT_RUN and are not claimed by this host revision.

## Contract hash

`SD_CONTRACT_SHA256_HEX` identifies the normative v2 baseline bundle. It is a
build identity and an audit anchor, **not** a security boundary: native code is
already trusted by `(mod_id, SHA-256)` after explicit user approval.

- Changing the baseline layout/semantics requires a new ABI major and a new
  contract digest.
- Documentation, generator or SDK-tooling changes must not change the baseline
  digest. The v2 bundle is pinned by `native.h` and `identity.json`.
- [`native-compat.json`](native-compat.json) lists the supported
  `(ABI major, ABI minor, contract digest, SDK version)` tuples.
- A host that sees an unknown digest but a supported major/minor logs a warning
  and continues; an unsupported major returns `SD_VERSION` with the supported
  list. It must never guess compatibility for an unknown major.

## Manifest

A native mod may declare `abi` as the major (`2`; default `2`, alias `contractVersion`)
and, optionally, `abiMinor` (default `0`, alias `contractMinor`) for pre-load checks.
The host manifest parser (`simoder-mods` `NativeDto`) has no `minSimoder` field and
rejects unknown fields. `sha256` remains the trust pin.
The runtime descriptor is authoritative for negotiation; the manifest is an
early, user-visible check.

## Deprecation

A host supports at least the current and previous major ABI. Removing a major
requires a published end-of-life notice and an `SD_VERSION` diagnostic that
names the supported majors. Minor versions are never deprecated; they are
additive.

## Verification

The SDK must keep fixtures for every supported `(major, minor)` combination.
Each fixture must load through the host path and complete
`prepare → admit → quiesce → drain`. A test matrix records fixture × host ×
result. Binary fixture files are immutable and hash-pinned; a new SDK version
adds fixtures rather than editing old ones.

## Out of scope

This policy does not implement the host loader. Host-side probing, warnings,
manifest validation and compatibility tests are tracked in the Simoder repository.
