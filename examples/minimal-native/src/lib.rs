//! Minimal native module used as an authoring reference.
//!
//! It exports the five baseline ABI v2 functions and the optional 2.1
//! `QueryV2Ex` negotiation export, and does no work beyond accepting the
//! lifecycle. A real module would validate its game profile in `prepare`, install
//! hooks in `admit`, bypass them in `quiesce`, and restore in `drain`.
//!
//! Build for the host target:
//!
//! ```text
//! cargo build -p simoder-native-minimal --target i686-pc-windows-msvc
//! ```
//!
//! The resulting `simoder_native_minimal.dll` must be declared in a `mod.toml`
//! `[native]` entry and approved in the in-game Mods UI.

// The `export_module!` expansion contains unsafe FFI wrappers and a pointer
// dereference in `QueryV2`; the module author is responsible for that boundary.
#![allow(unsafe_code)]

use simoder_abi::{SdHandle, SdHostApiV2, SdResult, export_module};

fn prepare(_host: *const SdHostApiV2) -> SdResult {
    // A real module verifies its supported game build here and fails closed.
    SdResult::OK
}

fn admit(_owner: SdHandle) -> SdResult {
    // A real module installs its hooks here.
    SdResult::OK
}

fn quiesce(_owner: SdHandle) -> SdResult {
    // A real module closes admission without blocking here.
    SdResult::OK
}

fn drain(_owner: SdHandle) -> SdResult {
    // A real module confirms that no callbacks remain in flight here.
    SdResult::OK
}

export_module! {
    prepare: prepare,
    admit: admit,
    quiesce: quiesce,
    drain: drain,
}
