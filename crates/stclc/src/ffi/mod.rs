//! Extensions of [`core::ffi`] for atomic integers

#![allow(non_camel_case_types)]

macro_rules! type_alias {
    {
        $Alias:ident = $Real:ty
    } => {
        #[doc = include_str!(concat!("../../docs/ffi/", stringify!($Alias), ".md"))]
        pub type $Alias = $Real;
    }
}

#[cfg(feature = "c_atomic")]
pub mod atomic;

mod prim;
pub use prim::*;

mod layout;
mod support;

pub use core::ffi::c_void;

pub use crate::sync::ffi_static::data;
