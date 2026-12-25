use stclc::{ctype, stclc};

#[stclc(library = "amdhip64")]
unsafe extern "C" {}

#[stclc(library = "amdhip64")]
unsafe extern "C" {
    fn hipInit(flags: core::ffi::c_uint) -> i32;
}

#[stclc(library = "amdhip64")]
unsafe extern "C" {
    static mut THIS: u8;
    #[link_name = "hipInit"]
    unsafe fn hipInit_unsafe(flags: core::ffi::c_uint) -> i32;
}

#[stclc("amdhip64")]
unsafe extern "C" {
    #[link_name = "THAT"]
    pub static THIS_THAT: u8;
    #[link_name = "hipInit"]
    pub fn hipInit_export(flags: core::ffi::c_uint) -> i32;
}

#[stclc(library = "amdhip64")]
unsafe extern "C" {
    unsafe static THIS_unsafe: u8;
    #[link_name = "hipInit"]
    pub safe fn hipInit_safe(flags: core::ffi::c_uint) -> i32;
}

#[stclc(library = "amdhip64")]
#[link(kind = "static", name = "amdhip64")]
unsafe extern "C" {
    // note: cargo expand displays an unsafe static even with the safe qualifier
    // fix: to display safe qualifiers on statics, use cargo expand --ugly
    pub safe static THIS_safe: u8;
    #[link_name = "hipInit"]
    pub fn hipInit_static(flags: core::ffi::c_uint) -> i32;
}

#[stclc("amdhip64")]
#[link(kind = "dylib", name = "amdhip64")]
unsafe extern "C" {
    unsafe static mut THIS_unsafe_mut: ctype!(uint8_t);
    #[link_name = "hipInit"]
    pub safe fn hipInit_dylib(flags: core::ffi::c_uint) -> i32;
}

#[stclc("amdhip64")]
#[link(kind = "static")]
unsafe extern "C" {
    safe static mut THIS_safe_mut: u8;
    #[link_name = "hipInit"]
    fn hipInit_static_implicit(flags: core::ffi::c_uint) -> i32;
}

#[rustfmt::skip]
#[stclc("amdhip64")]
#[link(kind = "dylib",)]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_dylib_implicit(flags: core::ffi::c_uint) -> i32;
}

#[stclc("amdhip64")]
#[link(name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_implicit(flags: core::ffi::c_uint) -> i32;
}

#[stclc]
#[link(name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_link_name_explicit(flags: core::ffi::c_uint) -> i32;
}

#[cfg(not(feature = "dynamic-loading"))]
#[stclc]
#[link(wasm_import_module = "foo")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_wasm(flags: core::ffi::c_uint) -> i32;
}

/*
#[link_name = "hipInit"]
int32_t hipInit_C(unsigned int flags);
*/
