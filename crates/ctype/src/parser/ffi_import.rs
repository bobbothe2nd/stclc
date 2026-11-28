macro_rules! match_spelling {
    ($ffi_crate:literal $spelling:expr) => {
        match ($spelling).as_str() {
            "void" => C_VOID_STR,

            "char" => concat!("::", $ffi_crate, "::ffi::c_char"),
            "signed char" => concat!("::", $ffi_crate, "::ffi::c_schar"),
            "unsigned char" | "_Bool" => concat!("::", $ffi_crate, "::ffi::c_uchar"),

            "short" | "short int" | "signed short" | "signed short int" => {
                concat!("::", $ffi_crate, "::ffi::c_short")
            }

            "unsigned short" | "unsigned short int" => concat!("::", $ffi_crate, "::ffi::c_ushort"),

            "int" | "signed" | "signed int" => concat!("::", $ffi_crate, "::ffi::c_int"),

            "unsigned" | "unsigned int" => concat!("::", $ffi_crate, "::ffi::c_uint"),

            "long" | "long int" | "signed long" | "signed long int" => {
                concat!("::", $ffi_crate, "::ffi::c_long")
            }

            "unsigned long" | "unsigned long int" => concat!("::", $ffi_crate, "::ffi::c_ulong"),

            "long long" | "long long int" | "signed long long" | "signed long long int" => {
                concat!("::", $ffi_crate, "::ffi::c_longlong")
            }

            "unsigned long long" | "unsigned long long int" => {
                concat!("::", $ffi_crate, "::ffi::c_ulonglong")
            }

            "float" => concat!("::", $ffi_crate, "::ffi::c_float"),
            "double" => concat!("::", $ffi_crate, "::ffi::c_double"),
            "long double" => concat!("::", $ffi_crate, "::ffi::c_long_double"),

            "size_t" => concat!("::", $ffi_crate, "::ffi::c_size_t"),
            "ssize_t" => concat!("::", $ffi_crate, "::ffi::c_ssize_t"),
            "ptrdiff_t" => concat!("::", $ffi_crate, "::ffi::c_ptrdiff_t"),
            "uintptr_t" => concat!("::", $ffi_crate, "::ffi::c_uintrptr_t"),
            "intptr_t" => concat!("::", $ffi_crate, "::ffi::c_intrptr_t"),

            "uint8_t" => "::core::primitive::u8",
            "uint16_t" => "::core::primitive::u16",
            "uint32_t" => "::core::primitive::u32",
            "uint64_t" => "::core::primitive::u64",
            "int8_t" => "::core::primitive::i8",
            "int16_t" => "::core::primitive::i16",
            "int32_t" => "::core::primitive::i32",
            "int64_t" => "::core::primitive::i64",

            spelling => spelling,
        }
    };
}
