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

mod atomic;
pub use atomic::*;

mod prim;
pub use prim::*;

mod layout;
mod support;

pub use core::ffi::{CStr, FromBytesUntilNulError, FromBytesWithNulError, VaList, c_str, c_void};
