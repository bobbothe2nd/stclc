#[stclc::stclc(
    library = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
unsafe extern "C" {}

#[stclc::stclc(
    library = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ]
)]
unsafe extern "C" {
    fn hipInit(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc(
    library = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
unsafe extern "C" {
    #[link_name = "hipInit"]
    unsafe fn hipInit_unsafe(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc("amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub fn hipInit_export(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc(library = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_safe(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc(library = "amdhip64")]
#[link(kind = "static", name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub fn hipInit_static(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc("amdhip64")]
#[link(kind = "dylib", name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_dylib(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc("amdhip64")]
#[link(kind = "static")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    fn hipInit_static_implicit(flags: core::ffi::c_uint) -> i32;
}

#[rustfmt::skip]
#[stclc::stclc("amdhip64")]
#[link(kind = "dylib",)]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_dylib_implicit(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc("amdhip64")]
#[link(name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_implicit(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc]
#[link(name = "amdhip64")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_link_name_explicit(flags: core::ffi::c_uint) -> i32;
}

#[stclc::stclc]
#[link(wasm_import_module = "foo")]
unsafe extern "C" {
    #[link_name = "hipInit"]
    pub safe fn hipInit_wasm(flags: core::ffi::c_uint) -> i32;
}

/*
#[stclc::stclc(
    library = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
unsafe extern "C" {
    stclc::cdecl! {
        int32_t hipInit(unsigned int flags)
    }
}
*/
