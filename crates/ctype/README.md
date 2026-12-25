# CType (translator)

Convenient translation of C types and declarations to Rust via macros.

## Usage

To define `hipInit` from ROCm HIP:

```rust
unsafe extern "C" {
    fn hipInit(flags: ctype::ctype!(unsigned)) -> i32;
}
```

or:

```rust
unsafe extern "C" {
    ctype::cdecl! {
        int32_t hipInit(unsigned flags);
    }
}
```
