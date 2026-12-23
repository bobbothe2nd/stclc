use core::{cell::UnsafeCell, mem::MaybeUninit, ops::Deref};

#[cfg(feature = "dynamic-loading")]
use super::LazyLock;

#[cfg(feature = "dynamic-loading")]
type InitOut<T> = fn() -> *mut UnsafeCell<MaybeUninit<T>>;
#[cfg(feature = "dynamic-loading")]
type DataVal<T> = LazyLock<&'static mut UnsafeCell<MaybeUninit<T>>>;
#[cfg(not(feature = "dynamic-loading"))]
type InitOut<T> = UnsafeCell<MaybeUninit<T>>;
#[cfg(not(feature = "dynamic-loading"))]
type DataVal<T> = UnsafeCell<MaybeUninit<T>>;

/// Only access the internal value through methods or dereferencing this type.
#[repr(transparent)]
#[expect(non_camel_case_types)]
pub struct data<T: 'static, const SAFE: bool, const MUT: bool> {
    val: DataVal<T>,
}

unsafe impl<T: Send, const SAFE: bool, const MUT: bool> Send for data<T, SAFE, MUT> {}
unsafe impl<T: Send + Sync, const SAFE: bool, const MUT: bool> Sync for data<T, SAFE, MUT> {}

impl<T, const SAFE: bool, const MUT: bool> data<T, SAFE, MUT> {
    #[doc(hidden)]
    pub const unsafe fn new(val: InitOut<T>) -> Self {
        Self {
            #[cfg(feature = "dynamic-loading")]
            val: LazyLock::new(val),
            #[cfg(not(feature = "dynamic-loading"))]
            val,
        }
    }

    pub fn as_ptr(this: &Self) -> *const T {
        #[cfg(feature = "dynamic-loading")]
        {
            this.val.cast()
        }
        #[cfg(not(feature = "dynamic-loading"))]
        {
            (&raw const this.val).cast()
        }
    }

    pub unsafe fn get(this: &Self) -> &T {
        unsafe { &*Self::as_ptr(this) }
    }
}

impl<T, const SAFE: bool> data<T, SAFE, true> {
    pub fn as_mut_ptr(this: &mut Self) -> *mut T {
        #[cfg(feature = "dynamic-loading")]
        {
            this.val.cast()
        }
        #[cfg(not(feature = "dynamic-loading"))]
        {
            (&raw mut this.val).cast()
        }
    }

    pub unsafe fn get_mut(this: &mut Self) -> &mut T {
        unsafe { &mut *Self::as_mut_ptr(this) }
    }
}

impl<T> Deref for data<T, true, false> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { Self::get(self) }
    }
}

impl<T> AsRef<T> for data<T, true, false> {
    fn as_ref(&self) -> &T {
        unsafe { &*Self::as_ptr(self) }
    }
}
