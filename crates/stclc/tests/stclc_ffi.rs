use stclc::{stclc, cdecl};

/*
#[stclc(
    name = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
unsafe extern "C" {}

#[stclc(
    name = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
unsafe extern "C" {
    fn hipInit(flags: core::ffi::c_uint) -> i32;
}

#[stclc(
    name = "amdhip64",
    search = [
        "{env:ROCM_PATH}/lib",
        "/opt/rocm/lib",
    ],
)]
*/
unsafe extern "C" {
    cdecl! {
        int32_t hipInit(unsigned int flags)
    }
}
