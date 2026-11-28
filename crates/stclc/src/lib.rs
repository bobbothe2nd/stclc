#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod link;
pub mod parse;

/// Synchronization module is an implementation detail
///
#[doc(hidden)]
pub mod sync;

/// FFI module is an implementation detail
///
#[doc(hidden)]
pub mod ffi;
