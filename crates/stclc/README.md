# StaTiC Linking for C bindings (STCLC)

Convenient creation of bindings with a stable API across dynamically loaded, dynamically linked, and statically linked backends. Configurable via features.

## Usage

To link `hipInit` from ROCm HIP:

```rust
#[stclc::stclc(library = "amdhip64")]
unsafe extern "C" {
    fn hipInit(flags: core::ffi::c_uint) -> i32;
}
```
