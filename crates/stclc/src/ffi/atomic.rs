// atomic versions of stclc::ffi::prim::* (excluding floats)

use core::sync::atomic::{
    AtomicI8, AtomicI16, AtomicI64, AtomicIsize, AtomicU8, AtomicU16, AtomicU64, AtomicUsize,
};

#[cfg(target_has_atomic = "8")]
type_alias!(c_atomic_char = c_char_definition::c_atomic_char);

#[cfg(target_has_atomic = "8")]
type_alias!(c_atomic_schar = AtomicI8);
#[cfg(target_has_atomic = "8")]
type_alias!(c_atomic_uchar = AtomicU8);

#[cfg(target_has_atomic = "16")]
type_alias!(c_atomic_short = AtomicI16);
#[cfg(target_has_atomic = "16")]
type_alias!(c_atomic_ushort = AtomicU16);

#[cfg(any(
    all(
        any(target_arch = "avr", target_arch = "msp430"),
        target_has_atomic = "16",
    ),
    all(
        not(any(target_arch = "avr", target_arch = "msp430")),
        target_has_atomic = "32",
    ),
))]
type_alias!(c_atomic_int = c_atomic_int_definition::c_atomic_int);
#[cfg(any(
    all(
        any(target_arch = "avr", target_arch = "msp430"),
        target_has_atomic = "16",
    ),
    all(
        not(any(target_arch = "avr", target_arch = "msp430")),
        target_has_atomic = "32",
    ),
))]
type_alias!(c_atomic_uint = c_atomic_int_definition::c_atomic_uint);

#[cfg(any(
    all(
        any(
            all(target_pointer_width = "64", not(windows)),
            all(target_arch = "wasm32", target_os = "linux")
        ),
        target_has_atomic = "64",
    ),
    all(
        not(any(
            all(target_pointer_width = "64", not(windows)),
            all(target_arch = "wasm32", target_os = "linux")
        )),
        target_has_atomic = "32",
    ),
))]
type_alias!(c_atomic_long = c_atomic_long_definition::c_atomic_long);
#[cfg(any(
    all(
        any(
            all(target_pointer_width = "64", not(windows)),
            all(target_arch = "wasm32", target_os = "linux")
        ),
        target_has_atomic = "64",
    ),
    all(
        not(any(
            all(target_pointer_width = "64", not(windows)),
            all(target_arch = "wasm32", target_os = "linux")
        )),
        target_has_atomic = "32",
    ),
))]
type_alias!(c_atomic_ulong = c_atomic_long_definition::c_atomic_ulong);

#[cfg(target_has_atomic = "64")]
type_alias!(c_atomic_longlong = AtomicI64);
#[cfg(target_has_atomic = "64")]
type_alias!(c_atomic_ulonglong = AtomicU64);

#[cfg(target_has_atomic = "ptr")]
type_alias!(c_atomic_size_t = AtomicUsize);
#[cfg(target_has_atomic = "ptr")]
type_alias!(c_atomic_ssize_t = AtomicIsize);
#[cfg(target_has_atomic = "ptr")]
type_alias!(c_atomic_ptrdiff_t = AtomicIsize);
#[cfg(target_has_atomic = "ptr")]
type_alias!(c_atomic_uintptr_t = AtomicUsize);
#[cfg(target_has_atomic = "ptr")]
type_alias!(c_atomic_intptr_t = AtomicIsize);

mod c_char_definition {
    cfg_select! {
        all(
            not(windows),
            not(target_vendor = "apple"),
            not(target_os = "vita"),
            any(
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "csky",
                target_arch = "hexagon",
                target_arch = "msp430",
                target_arch = "powerpc",
                target_arch = "powerpc64",
                target_arch = "riscv32",
                target_arch = "riscv64",
                target_arch = "s390x",
                target_arch = "xtensa",
            )
        ) => {
            pub(super) type c_atomic_char = core::sync::atomic::AtomicU8;
        }
        _ => {
            pub(super) type c_atomic_char = core::sync::atomic::AtomicI8;
        }
    }
}

mod c_atomic_long_definition {
    cfg_select! {
        any(
            all(target_pointer_width = "64", not(windows)),
            all(target_arch = "wasm32", target_os = "linux")
        ) => {
            pub(super) type c_atomic_long = core::sync::atomic::AtomicI64;
            pub(super) type c_atomic_ulong = core::sync::atomic::AtomicU64;
        }
        _ => {
            pub(super) type c_atomic_long = core::sync::atomic::AtomicI32;
            pub(super) type c_atomic_ulong = core::sync::atomic::AtomicU32;
        }
    }
}

mod c_atomic_int_definition {
    cfg_select! {
        any(target_arch = "avr", target_arch = "msp430") => {
            pub(super) type c_atomic_int = core::sync::atomic::AtomicI16;
            pub(super) type c_atomic_uint = core::sync::atomic::AtomicU16;
        }
        _ => {
            pub(super) type c_atomic_int = core::sync::atomic::AtomicI32;
            pub(super) type c_atomic_uint = core::sync::atomic::AtomicU32;
        }
    }
}
