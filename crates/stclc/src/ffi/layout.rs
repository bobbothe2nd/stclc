use crate::ffi::{
    c_atomic_char, c_atomic_int, c_atomic_intptr_t, c_atomic_long, c_atomic_longlong, c_atomic_ptrdiff_t, c_atomic_schar, c_atomic_short, c_atomic_size_t, c_atomic_ssize_t, c_atomic_uchar, c_atomic_uint, c_atomic_uintptr_t, c_atomic_ulong, c_atomic_ulonglong, c_atomic_ushort,
};

const _INTERNAL_ATOMIC: () = {
    use crate::ffi::{
        c_char, c_int, c_long, c_longlong, c_ptrdiff_t, c_schar, c_short, c_size_t, c_ssize_t,
        c_uchar, c_uint, c_ulong, c_ulonglong, c_ushort, c_intptr_t, c_uintptr_t,
    };

    // size checks
    assert!(size_of::<c_int>() == size_of::<c_uint>());
    assert!(size_of::<c_int>() == size_of::<c_atomic_int>());
    assert!(size_of::<c_atomic_int>() == size_of::<c_atomic_uint>());

    assert!(size_of::<c_char>() == size_of::<c_uchar>());
    assert!(size_of::<c_char>() == size_of::<c_schar>());
    assert!(size_of::<c_char>() == size_of::<c_atomic_uchar>());
    assert!(size_of::<c_atomic_char>() == size_of::<c_atomic_uchar>());
    assert!(size_of::<c_atomic_char>() == size_of::<c_atomic_schar>());

    assert!(size_of::<c_short>() == size_of::<c_ushort>());
    assert!(size_of::<c_short>() == size_of::<c_atomic_ushort>());
    assert!(size_of::<c_atomic_short>() == size_of::<c_atomic_ushort>());

    assert!(size_of::<c_long>() == size_of::<c_ulong>());
    assert!(size_of::<c_long>() == size_of::<c_atomic_ulong>());
    assert!(size_of::<c_atomic_long>() == size_of::<c_atomic_ulong>());

    assert!(size_of::<c_longlong>() == size_of::<c_ulonglong>());
    assert!(size_of::<c_longlong>() == size_of::<c_atomic_ulonglong>());
    assert!(size_of::<c_atomic_longlong>() == size_of::<c_atomic_ulonglong>());

    assert!(size_of::<c_size_t>() == size_of::<c_ssize_t>());
    assert!(size_of::<c_size_t>() == size_of::<c_atomic_ssize_t>());
    assert!(size_of::<c_atomic_size_t>() == size_of::<c_atomic_ssize_t>());

    assert!(size_of::<c_ptrdiff_t>() == size_of::<c_atomic_ptrdiff_t>());

    // alignment checks
    assert!(align_of::<c_int>() == align_of::<c_uint>());
    assert!(align_of::<c_int>() == align_of::<c_atomic_int>());
    assert!(align_of::<c_atomic_int>() == align_of::<c_atomic_uint>());

    assert!(align_of::<c_char>() == align_of::<c_uchar>());
    assert!(align_of::<c_char>() == align_of::<c_schar>());
    assert!(align_of::<c_char>() == align_of::<c_atomic_uchar>());
    assert!(align_of::<c_atomic_char>() == align_of::<c_atomic_uchar>());
    assert!(align_of::<c_atomic_char>() == align_of::<c_atomic_schar>());

    assert!(align_of::<c_short>() == align_of::<c_ushort>());
    assert!(align_of::<c_short>() == align_of::<c_atomic_ushort>());
    assert!(align_of::<c_atomic_short>() == align_of::<c_atomic_ushort>());

    assert!(align_of::<c_long>() == align_of::<c_ulong>());
    assert!(align_of::<c_long>() == align_of::<c_atomic_ulong>());
    assert!(align_of::<c_atomic_long>() == align_of::<c_atomic_ulong>());

    assert!(align_of::<c_longlong>() == align_of::<c_ulonglong>());
    assert!(align_of::<c_longlong>() == align_of::<c_atomic_ulonglong>());
    assert!(align_of::<c_atomic_longlong>() == align_of::<c_atomic_ulonglong>());

    assert!(align_of::<c_size_t>() == align_of::<c_ssize_t>());
    assert!(align_of::<c_size_t>() == align_of::<c_atomic_ssize_t>());
    assert!(align_of::<c_atomic_size_t>() == align_of::<c_atomic_ssize_t>());

    assert!(align_of::<c_intptr_t>() == align_of::<c_uintptr_t>());
    assert!(align_of::<c_intptr_t>() == align_of::<c_atomic_intptr_t>());
    assert!(align_of::<c_atomic_intptr_t>() == align_of::<c_atomic_uintptr_t>());

    assert!(align_of::<c_ptrdiff_t>() == align_of::<c_atomic_ptrdiff_t>());
};

const _CORE_FFI: () = {
    use core::ffi::{
        c_char, c_int, c_long, c_longlong, c_schar, c_short,
        c_uchar, c_uint, c_ulong, c_ulonglong, c_ushort,
    };

    // size checks
    assert!(size_of::<c_int>() == size_of::<c_uint>());
    assert!(size_of::<c_int>() == size_of::<c_atomic_int>());
    assert!(size_of::<c_atomic_int>() == size_of::<c_atomic_uint>());

    assert!(size_of::<c_char>() == size_of::<c_uchar>());
    assert!(size_of::<c_char>() == size_of::<c_schar>());
    assert!(size_of::<c_char>() == size_of::<c_atomic_uchar>());
    assert!(size_of::<c_atomic_char>() == size_of::<c_atomic_uchar>());
    assert!(size_of::<c_atomic_char>() == size_of::<c_atomic_schar>());

    assert!(size_of::<c_short>() == size_of::<c_ushort>());
    assert!(size_of::<c_short>() == size_of::<c_atomic_ushort>());
    assert!(size_of::<c_atomic_short>() == size_of::<c_atomic_ushort>());

    assert!(size_of::<c_long>() == size_of::<c_ulong>());
    assert!(size_of::<c_long>() == size_of::<c_atomic_ulong>());
    assert!(size_of::<c_atomic_long>() == size_of::<c_atomic_ulong>());

    assert!(size_of::<c_longlong>() == size_of::<c_ulonglong>());
    assert!(size_of::<c_longlong>() == size_of::<c_atomic_ulonglong>());
    assert!(size_of::<c_atomic_longlong>() == size_of::<c_atomic_ulonglong>());

    assert!(size_of::<usize>() == size_of::<isize>());
    assert!(size_of::<usize>() == size_of::<c_atomic_ssize_t>());
    assert!(size_of::<c_atomic_size_t>() == size_of::<c_atomic_ssize_t>());

    assert!(size_of::<isize>() == size_of::<c_atomic_ptrdiff_t>());

    // alignment checks
    assert!(align_of::<c_int>() == align_of::<c_uint>());
    assert!(align_of::<c_int>() == align_of::<c_atomic_int>());
    assert!(align_of::<c_atomic_int>() == align_of::<c_atomic_uint>());

    assert!(align_of::<c_char>() == align_of::<c_uchar>());
    assert!(align_of::<c_char>() == align_of::<c_schar>());
    assert!(align_of::<c_char>() == align_of::<c_atomic_uchar>());
    assert!(align_of::<c_atomic_char>() == align_of::<c_atomic_uchar>());
    assert!(align_of::<c_atomic_char>() == align_of::<c_atomic_schar>());

    assert!(align_of::<c_short>() == align_of::<c_ushort>());
    assert!(align_of::<c_short>() == align_of::<c_atomic_ushort>());
    assert!(align_of::<c_atomic_short>() == align_of::<c_atomic_ushort>());

    assert!(align_of::<c_long>() == align_of::<c_ulong>());
    assert!(align_of::<c_long>() == align_of::<c_atomic_ulong>());
    assert!(align_of::<c_atomic_long>() == align_of::<c_atomic_ulong>());

    assert!(align_of::<c_longlong>() == align_of::<c_ulonglong>());
    assert!(align_of::<c_longlong>() == align_of::<c_atomic_ulonglong>());
    assert!(align_of::<c_atomic_longlong>() == align_of::<c_atomic_ulonglong>());

    assert!(align_of::<usize>() == align_of::<isize>());
    assert!(align_of::<usize>() == align_of::<c_atomic_ssize_t>());
    assert!(align_of::<c_atomic_size_t>() == align_of::<c_atomic_ssize_t>());

    assert!(align_of::<isize>() == align_of::<usize>());
    assert!(align_of::<isize>() == align_of::<c_atomic_intptr_t>());
    assert!(align_of::<c_atomic_intptr_t>() == align_of::<c_atomic_uintptr_t>());

    assert!(align_of::<isize>() == align_of::<c_atomic_ptrdiff_t>());
};
