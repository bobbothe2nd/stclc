#[cfg(feature = "dynamic-loading")]
#[doc(hidden)]
#[macro_export]
macro_rules! __data_new {
    (
        #[lib_name = $lib_name:ident]
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            &mut;
            ^safe;
        }
    ) => {
        $(#[$attr])*
        #[allow(non_upper_case_globals)]
        static mut $sym: $crate::ffi::data<$ty, true, true> = {
            fn init() -> *mut ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>> {
                (unsafe { &raw const *$lib_name.get::<$ty>($symbol).unwrap() }) as *mut _
            }
            unsafe { $crate::ffi::data::new(init) }
        };
    };
    (
        #[lib_name = $lib_name:ident]
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            ;
            ^safe;
        }
    ) => {
        $(#[$attr])*
        #[allow(non_upper_case_globals)]
        static $sym: $crate::ffi::data<$ty, true, false> = {
            fn init() -> *mut ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>> {
                (unsafe { &raw const *$lib_name.get::<$ty>($symbol).unwrap() }) as *mut _
            }
            unsafe { $crate::ffi::data::new(init) }
        };
    };

    (
        #[lib_name = $lib_name:ident]
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            &mut;
            $(^$safety:ident)?;
        }
    ) => {
        $(#[$attr])*
        #[allow(non_upper_case_globals)]
        static mut $sym: $crate::ffi::data<$ty, false, true> = {
            fn init() -> *mut ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>> {
                (unsafe { &raw const *$lib_name.get::<$ty>($symbol).unwrap() }) as *mut _
            }
            unsafe { $crate::ffi::data::new(init) }
        };
    };
    (
        #[lib_name = $lib_name:ident]
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            ;
            $(^$safety:ident)?;
        }
    ) => {
        $(#[$attr])*
        #[allow(non_upper_case_globals)]
        static $sym: $crate::ffi::data<$ty, false, false> = {
            fn init() -> *mut ::core::cell::UnsafeCell<::core::mem::MaybeUninit<$ty>> {
                (unsafe { &raw const *$lib_name.get::<$ty>($symbol).unwrap() }) as *mut _
            }
            unsafe { $crate::ffi::data::new(init) }
        };
    };
}

#[cfg(not(feature = "dynamic-loading"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __data_new {
    (
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            &mut;
            ^safe;
        }
    ) => {
        $(#[$extern_attr])*
        unsafe extern $lang {
            #[link_name = $symbol]
            $(#[$attr])*
            safe static mut $sym: $crate::ffi::data<$ty, true, true>;
        }
    };
    (
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            ;
            ^safe;
        }
    ) => {
        $(#[$extern_attr])*
        unsafe extern $lang {
            #[link_name = $symbol]
            $(#[$attr])*
            safe static $sym: $crate::ffi::data<$ty, true, false>;
        }
    };

    (
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            &mut;
            $(^$safety:ident)?;
        }
    ) => {
        $(#[$extern_attr])*
        unsafe extern $lang {
            #[link_name = $symbol]
            $(#[$attr])*
            $($safety)? static mut $sym: $crate::ffi::data<$ty, false, true>;
        }
    };
    (
        $(#[$extern_attr:meta])*
        extern $lang:literal {
            #[link_name = $symbol:literal]
            $(#[$attr:meta])*
            $vis:vis static $sym:ident: $ty:ty;
            ;
            $(^$safety:ident)?;
        }
    ) => {
        $(#[$extern_attr])*
        unsafe extern $lang {
            #[link_name = $symbol]
            $(#[$attr])*
            $($safety)? static $sym: $crate::ffi::data<$ty, false, false>;
        }
    };
}
