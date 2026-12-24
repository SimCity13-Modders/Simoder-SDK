#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Offline SDK declaration verifier, Alpha 0.4 contract matrix validator, and
//! source/declaration conformance checker for `Simoder-SDK`.

pub mod conformance;
pub mod manifest;
pub mod matrix;

pub use {conformance::*, manifest::*, matrix::*};
