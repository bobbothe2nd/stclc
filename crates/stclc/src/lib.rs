#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod link;

/// Synchronization module is an implementation detail.
#[doc(hidden)]
pub mod sync;

/// Platform-specific types, as defined by C.
///
/// Partly derived and extended from [`core::ffi`].
pub mod ffi;

pub use ctype::{cdecl, ctype, stclc};
