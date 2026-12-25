#![no_std]

#[cfg(feature = "std")]
extern crate std;

/// Synchronization module is an implementation detail.
#[doc(hidden)]
pub mod sync;

/// Platform-specific types, as defined by C.
///
/// Partly derived and extended from [`core::ffi`].
pub mod ffi;

pub use ctype::{cdecl, ctype, stclc};

/// Crate re-exports are an implementation detail.
#[cfg(feature = "dynamic-loading")]
#[doc(hidden)]
pub mod _libloading {
    pub use libloading::*;
}

#[cfg(feature = "dynamic-loading")]
#[doc = include_str!("../README.md")]
#[expect(dead_code)]
fn doctests() {}
