#[doc(hidden)]
#[macro_export]
macro_rules! extern_cdyn {
    (
        $(#![$outer:meta])*

        $(#[$attr:meta])*
        $vis:vis $(unsafe)? fn $name:ident($($args:tt)*) $(-> $ret:ty)?;
    ) => {
        $(#[$outer])*
        unsafe extern "C" {
            $(#[$attr])*
            $vis unsafe fn $name($($args)*) $(-> $ret)?;
        }
    }
}

#[cfg(test)]
mod tests {
    extern_cdyn! {
        // #![stclc(
        //     library = $lib,
        // )]

        unsafe fn test_ptr_deref(ptr: *const u8) -> u8;
    }

    mod private {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn test_ptr_deref(ptr: *const u8) -> u8 {
            unsafe { *ptr }
        }
    }

    #[test]
    fn extern_cdyn_validity() {
        let val = 45;
        let ptr_to_val = &raw const val;

        let val_copy = unsafe { test_ptr_deref(ptr_to_val) };
        assert_eq!(val, val_copy);
    }
}
