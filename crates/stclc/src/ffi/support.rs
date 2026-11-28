macro_rules! err_ifn {
    (target_os: $($support:literal),*$(,)?) => {
        #[cfg(not(any(
            $(target_os = $support),*
        )))]
        compile_error!("unsupported target OS for StcLC FFI");
    };

    (target_arch: $($support:literal),*$(,)?) => {
        #[cfg(not(any(
            $(target_arch = $support),*
        )))]
        compile_error!("unsupported target architecture for StcLC FFI");
    };
}

err_ifn!(
    target_os:
    "aix",
    "amdhsa",
    "android",
    "cuda",
    "cygwin",
    "macos",
    "dragonfly",
    "emscripten",
    "freebsd",
    "fuchsia",
    "haiku",
    "hermit",
    "hurd",
    "illumos",
    "ios",
    "l4re",
    "linux",
    "lynxos178",
    "macos",
    "managarm",
    "motor",
    "netbsd",
    "none",
    "nto",
    "openbsd",
    "psp",
    "psx",
    "qnx",
    "redox",
    "solaris",
    "solid_asp3",
    "teeos",
    "trusty",
    "uefi",
    "unknown",
    "vita",
    "visionos",
    "wasi",
    "watchos",
    "windows",
    "xous",
);

err_ifn!(
    target_arch:
    "aarch64",
    "amdgpu",
    "arm",
    "arm64ec",
    "avr",
    "bpf",
    "csky",
    "hexagon",
    "loongarch32",
    "loongarch64",
    "m68k",
    "mips",
    "mips32r6",
    "mips64",
    "mips64r6",
    "msp430",
    "nvptx64",
    "powerpc",
    "powerpc64",
    "riscv32",
    "riscv64",
    "s390x",
    "sparc",
    "sparc64",
    "wasm32",
    "wasm64",
    "x86",
    "x86_64",
    "xtensa",
);
