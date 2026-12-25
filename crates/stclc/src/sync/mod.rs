//! Lightwieght, `no_std`-compatible `LazyLock`

#[cfg(not(feature = "std"))]
mod lazy;

#[cfg(feature = "std")]
pub type LazyLock<T, F = fn() -> T> = std::sync::LazyLock<T, F>;
#[cfg(not(feature = "std"))]
pub type LazyLock<T, F = fn() -> T> = lazy::LazyLock<T, F>;

mod data_new;
pub(crate) mod ffi_static;
