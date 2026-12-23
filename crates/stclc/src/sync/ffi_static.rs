use core::{cell::UnsafeCell, mem::MaybeUninit, ops::{Deref, DerefMut}};

use super::LazyLock;

/// Only access the internal value through methods or dereferencing this type.
#[expect(non_camel_case_types)]
pub struct data<T: 'static> {
    val: LazyLock<&'static mut UnsafeCell<MaybeUninit<T>>>,
}

unsafe impl<T> Send for data<T> {}
unsafe impl<T> Sync for data<T> {}

impl<T> data<T> {
    #[doc(hidden)]
    pub const fn new(init: fn() -> &'static mut UnsafeCell<MaybeUninit<T>>) -> Self {
        Self {
            val: LazyLock::new(init),
        }
    }

    pub fn as_ptr(&self) -> *const T {
        self.val.get().cast()
    }

    pub fn as_mut_ptr(&self) -> *mut T {
        self.val.get().cast()
    }

    pub unsafe fn get(&self) -> &T {
        unsafe { &*self.as_ptr() }
    }

    pub unsafe fn get_mut(&mut self) -> &mut T {
        unsafe { &mut *self.as_mut_ptr() }
    }

    pub fn as_static_ref(&self) -> &MaybeUninit<T> {
        unsafe { &*self.as_ptr().cast() }
    }

    pub fn as_static_mut(&mut self) -> &mut MaybeUninit<T> {
        unsafe { &mut *self.as_mut_ptr().cast() }
    }
}

impl<T> Deref for data<T> {
    type Target = MaybeUninit<T>;

    fn deref(&self) -> &Self::Target {
        self.as_static_ref()
    }
}

impl<T> DerefMut for data<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_static_mut()
    }
}

impl<T> AsRef<MaybeUninit<T>> for data<T> {
    fn as_ref(&self) -> &MaybeUninit<T> {
        self.as_static_ref()
    }
}

impl<T> AsMut<MaybeUninit<T>> for data<T> {
    fn as_mut(&mut self) -> &mut MaybeUninit<T> {
        self.as_static_mut()
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! __data_new {
    (
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            $(&$mut:ident)?;
            $(^$safety:ident)?;
        }
    ) => {
        #[allow(non_upper_case_globals)]
        static $sym: $crate::ffi::data<$ty> = {
            fn init() -> &'static mut ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>> {
                $(#[$extern_attr])*
                unsafe extern $lang {
                    #[link_name = $symbol]
                    #[allow(non_snake_case)]
                    $(#[$attr])*
                    $($safety)? static $($mut)? __stclc_ffi: ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>>;
                }
                unsafe { &mut *(&raw const __stclc_ffi).cast_mut() }
            }
            $crate::ffi::data::new(init)
        };
    };
}
