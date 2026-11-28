#![no_std]

mod link;
pub mod parse;

// FFI module is an implementation detail
#[doc(hidden)]
pub mod ffi;
