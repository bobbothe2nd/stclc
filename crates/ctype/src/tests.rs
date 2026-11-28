#[cfg(feature = "stclc")]
macro_rules! expect {
    ($path:expr) => {
        concat!(":: stclc :: ", $path)
    };
}
#[cfg(not(feature = "stclc"))]
macro_rules! expect {
    ($path:expr) => {
        concat!(":: core :: ", $path)
    };
}

use crate::ctype_internal;

#[test]
fn ctype_prim() {
    let primitives = [
        "int32_t",
        "long long int",
        "signed long",
        "unsigned int",
        "float*",
        "long double",
        "const int*",
        "int *const",
        "int (void)",
        "int (*)(void)",
        "int (*)(int)",
    ];
    let expected = [
        ":: core :: primitive :: i32",
        expect!("ffi :: c_longlong"),
        expect!("ffi :: c_long"),
        expect!("ffi :: c_uint"),
        concat!("* mut ", expect!("ffi :: c_float")),
        expect!("ffi :: c_long_double"),
        concat!("* const ", expect!("ffi :: c_int")),
        concat!("* mut ", expect!("ffi :: c_int")),
        concat!("unsafe extern \"C\" fn () -> ", expect!("ffi :: c_int")),
        concat!(
            ":: core :: option :: Option < unsafe extern \"C\" fn () -> ",
            expect!("ffi :: c_int"),
            " >"
        ),
        concat!(
            ":: core :: option :: Option < unsafe extern \"C\" fn (",
            expect!("ffi :: c_int"),
            ") -> ",
            expect!("ffi :: c_int"),
            " >"
        ),
    ];

    for prim in primitives.iter().zip(expected) {
        let parsed = ctype_internal(prim.0.parse().unwrap()).0.to_string();
        assert_eq!(parsed, prim.1);
    }
}
