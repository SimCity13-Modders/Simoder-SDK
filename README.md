# Simoder-SDK

[![Download Latest (Nightly)](https://img.shields.io/github/last-commit/SimCity13-Modders/Simoder-SDK/main?label=Download%20latest%20(nightly)&logo=github)](https://github.com/SimCity13-Modders/Simoder-SDK/archive/refs/heads/main.zip)
[![Download Latest Release](https://img.shields.io/github/v/release/SimCity13-Modders/Simoder-SDK?label=Download%20latest%20release&logo=github)](https://github.com/SimCity13-Modders/Simoder-SDK/releases/latest)
[![Star](https://img.shields.io/github/stars/SimCity13-Modders/Simoder-SDK?style=social)](https://github.com/SimCity13-Modders/Simoder-SDK/stargazers)

**Simoder-SDK** is the authoritative declaration, header, and contract matrix repository for **Simoder** mod authors (SDK `0.4.0`, Alpha 0.4 surface). It ships typed definitions for **Luau** (`simoder.d.luau`, `api.d.luau`), **TypeScript / QuickJS ES2020** (`simoder.d.ts`), **Native C/C++ `ABI v2`** (`Native/native.h`, `Native/host_ext.h`, `Native/hooks.h`, `Native/diagnostic_seams.h`, `Native/semantic_host.h`), and a declaration-only **Rust `simoder-abi`** crate, together with `contracts-matrix.json` and an offline Rust verifier (`simoder-sdk-verifier`).

> [!NOTE]
> `Simoder-SDK` provides API/ABI declarations and IDE type definitions only — it contains no runtime binaries, compilers, or permission grants.

## Dependencies & Requirements

- **Target Runtime**: [Simoder](https://github.com/SimCity13-Modders/Simoder) + [Simoder-Base](https://github.com/SimCity13-Modders/Simoder-Base)
- **IDE Support (optional)**:
  - **Luau**: VS Code / Cursor with [`JohnnyMorganz.luau-lsp`](https://marketplace.visualstudio.com/items?itemName=JohnnyMorganz.luau-lsp)
  - **TypeScript / JS**: VS Code / Cursor / any TS language server
  - **Native C/C++**: Any `i686-pc-windows-msvc` (32-bit x86) C/C++ toolchain
- **Verifier Tests (optional)**: Rust toolchain (`edition = "2024"`) for `crates/simoder-sdk-verifier` and `crates/simoder-abi`

## Installation & IDE Setup

Download the SDK from the **Release** or **Nightly** badge above (or add it as a Git submodule at `vendor/Simoder-SDK`), then configure your editor:

### 1. Luau (VS Code / Cursor)

1. Install **Luau Language Server** (`JohnnyMorganz.luau-lsp`).
2. Add to `.vscode/settings.json`:

```json
{
  "luau-lsp.platform.type": "standard",
  "luau-lsp.types.definitionFiles": [
    "${workspaceFolder}/vendor/Simoder-SDK/Luau/simoder.d.luau",
    "${workspaceFolder}/vendor/Simoder-SDK/Luau/api.d.luau"
  ]
}
```

`simoder.d.luau` covers the standalone Luau script VM's `simoder` global. `api.d.luau` covers the host-built `api` table passed to Base-hosted Luau mods' `onEnable(api)`; load both files together. Standalone Luau and JavaScript/TypeScript VMs receive frozen global `api.renderer` and `api.uiActions` tables (also `simoder.renderer`/`simoder.uiActions`); the other `api.*` tables remain Base-hosted only. JavaScript/TypeScript mods use `simoder` and `TypeScript/simoder.d.ts`; they do not receive `base`.

### 2. TypeScript & JavaScript (QuickJS ES2020)

Add a `tsconfig.json` or `jsconfig.json` in your mod project root:

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "module": "CommonJS",
    "moduleResolution": "node",
    "checkJs": true,
    "strict": true
  },
  "include": [
    "scripts/**/*",
    "vendor/Simoder-SDK/TypeScript/**/*"
  ]
}
```

### 3. Native C/C++ (`ABI v2` x86 DLL Mods)

1. Add `vendor/Simoder-SDK/Native` to your compiler include directories (`/I` or CMake `target_include_directories`).
2. Include `#include "native.h"` and compile for 32-bit `i686-pc-windows-msvc`.
3. Export `SimoderModule_QueryV2`, `SimoderModule_PrepareV2`, `SimoderModule_AdmitV2`, `SimoderModule_QuiesceV2`, and `SimoderModule_DrainV2`.

### 4. Rust (`simoder-abi`)

The [`crates/simoder-abi`](crates/simoder-abi) crate mirrors `Native/native.h` and emits the five baseline v2 exports plus the optional ABI 2.1 `QueryV2Ex` through `export_module!`. Optional additive tables are requested with `host_ext:` (`SetHostExtV2`), `observation_api:` (`SetObservationApiV2`, read-only host observations), `settings_api:` (`SetSettingsApiV2`, strictly own-mod persisted settings), and `tool_api:` (`SetToolApiV2`, native MCP tool registration); see [`Native/host_ext.h`](Native/host_ext.h), [`Native/compatibility.md`](Native/compatibility.md) and [`crates/simoder-abi/README.md`](crates/simoder-abi/README.md). Example baseline usage:

```toml
[dependencies]
simoder-abi = { path = "vendor/Simoder-SDK/crates/simoder-abi" }
```

```rust
use simoder_abi::{SdHandle, SdHostApiV2, SdResult, export_module};

fn prepare(_host: *const SdHostApiV2) -> SdResult { SdResult::OK }
fn admit(_owner: SdHandle) -> SdResult { SdResult::OK }
fn quiesce(_owner: SdHandle) -> SdResult { SdResult::OK }
fn drain(_owner: SdHandle) -> SdResult { SdResult::OK }

export_module! {
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}
```

Build the `cdylib` for `i686-pc-windows-msvc`. The crate is declaration-only; it does not load modules or grant trust. See [crates/simoder-abi/README.md](crates/simoder-abi/README.md).

---

## Contents & Contracts

- [Luau/README.md](Luau/README.md) — Luau editor setup and declaration file reference
- [Luau/BASE_API.md](Luau/BASE_API.md) — `api-luau-alpha-v1`: host-built `api` table for Base-hosted Luau mods
- [Native/README.md](Native/README.md) & [Native/native.h](Native/native.h) — Native `ABI v2` host/module structs and lifecycle contract
- [Native/host_ext.h](Native/host_ext.h) — additive host tables (`SdHostExtV2`, `SdObservationApiV2`, `SdSettingsApiV2`, `SdToolApiV2`)
- [Native/diagnostic_seams.h](Native/diagnostic_seams.h) — inert runtime-armed diagnostic seams (`SdDiagnosticSeamsV1`, `SdRenderCaptureSinkV1`, `SdRenderCaptureControlV1`)
- [Native/semantic_host.h](Native/semantic_host.h) — host semantic table (`SdSemanticHostApiV2`, schema version 7, published at `SdHostApiV2::semantic`) and the v7 `SdGameOperationPermit`
- [crates/simoder-abi](crates/simoder-abi) — Rust `no_std` declarations and `export_module!`
- [CONTRACTS.md](CONTRACTS.md) & [`contracts-matrix.json`](contracts-matrix.json) — Canonical cross-runtime capability matrix and pinned upstream provenance
- `sdk-manifest.json` — Exact source hashes and provenance

## Pinned baseline & synchronization

The contract matrix pins the verified upstream inputs: Simoder `0.4.0` at commit `1e89185c3338c9cc0c748e4a7085242506fe890a` and Simoder-Base `alpha-v0.4.0` at commit `fe4c1bd4e522c960b9594009e7d5c7eb2c454ef8` (whose `mod.toml` reports `0.4.0`). Update the matrix pins, `sdk-manifest.json` and the verifier when the upstream source moves.

Declaration sources of truth:

- **Native ABI** — `Native/native.h` and `Native/identity.json` are generated by `Native/generate.py` from the normative inputs listed in `identity.json`; `Native/host_ext.h`, `Native/hooks.h`, `Native/diagnostic_seams.h` and `Native/semantic_host.h` are hand-maintained additive declarations pinned by `sdk-manifest.json` (not part of the frozen baseline digest). `Native/host_ext.h` also declares `SdRendererApiV1` and `SdUiActionsApiV1`, the native counterparts of script `api.renderer`/`api.uiActions`.
- **Standalone script APIs** — `Luau/simoder.d.luau` and `TypeScript/simoder.d.ts` mirror `crates/simoder-scripting/src/vm/` and `crates/simoder-d3d9/src/base_bridge/` in Simoder; `renderer`/`uiActions` are built for standalone VMs by `simoder-scripting/src/vm/api_extensions.rs` over the host adapters in `script_host_api.rs`. The canonical-symbol blocks inside both files are produced by `simoder_formats::symbol_dictionary::render_luau_declarations` / `render_typescript_declarations`; regenerate those blocks from the pinned Simoder revision and keep the surrounding hand-written declarations in step with the host builders.
- **Base-hosted `api`** — `Luau/api.d.luau` mirrors the host `build_mod_api_table` in `crates/simoder-d3d9/src/base_bridge/mod.rs` plus the Simoder-Base services it binds (`ui-manager`, `window-manager`, `mod-interfaces`, `dev-tools`, `i18n`); its `renderer`/`uiActions` tables are also installed in standalone VMs and exposed to native modules through the `SdRendererApiV1`/`SdUiActionsApiV1` tables.
- **Manifest hashes** — `sdk-manifest.json` pins the SHA-256 of every declared contract artifact. After any content change, recompute the hashes for the manifest's `files` map and run the verifier; `sdk_manifest_and_native_identity_hashes_match_canonical_files` fails on any drift.

## Verification

```powershell
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
```

Optional cross-repository conformance runs when these environment variables point at real checkouts (both are read only; tests never infer sibling paths):

```powershell
$env:SIMODER_ROOT = "<path-to-Simoder-checkout>"
$env:SIMODER_BASE_ROOT = "<path-to-Simoder-Base-checkout>"
cargo test --workspace --offline
```

When `SIMODER_ROOT` is set, the verifier checks the host API members, standalone `simoder` members, semantic table version 7 and `SdSemanticHostApiV2` field parity, and the symbol dictionary version against the checked-out Simoder source. When `SIMODER_BASE_ROOT` is set, it compares Simoder-Base `mod.toml` to the matrix pin. If an environment variable is unset or empty, the corresponding test prints an explicit `SKIP:` reason and returns; a set but invalid path fails. Coverage does not execute the host API builder or Base services — see [Luau/BASE_API.md](Luau/BASE_API.md#verification-and-limits).
