#[cfg(feature = "stclc")]
macro_rules! path_to {
    ($path:expr) => {
        concat!(":: stclc :: ", $path)
    };
}
#[cfg(not(feature = "stclc"))]
macro_rules! path_to {
    ($path:expr) => {
        concat!(":: core :: ", $path)
    };
}

use crate::{cdecl_internal, codegen::types::CTypeData, ctype_internal, parser::Parser};
use briny_proc::_proc_macro2::TokenStream;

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
        path_to!("ffi :: c_longlong"),
        path_to!("ffi :: c_long"),
        path_to!("ffi :: c_uint"),
        concat!("* mut ", path_to!("ffi :: c_float")),
        path_to!("ffi :: c_long_double"),
        concat!("* const ", path_to!("ffi :: c_int")),
        concat!("* mut ", path_to!("ffi :: c_int")),
        concat!("unsafe extern \"C\" fn () -> ", path_to!("ffi :: c_int")),
        concat!(
            ":: core :: option :: Option < unsafe extern \"C\" fn () -> ",
            path_to!("ffi :: c_int"),
            " >"
        ),
        concat!(
            ":: core :: option :: Option < unsafe extern \"C\" fn (",
            path_to!("ffi :: c_int"),
            ") -> ",
            path_to!("ffi :: c_int"),
            " >"
        ),
    ];

    for prim in primitives.iter().zip(expected) {
        let parsed = ctype_internal(prim.0.parse().unwrap()).to_string();
        assert_eq!(parsed, prim.1);
    }
}

fn assert_cdecl(input: &str, expected: &str) {
    let parsed = cdecl_internal(input.parse().unwrap()).to_string();

    assert_eq!(
        parsed, expected,
        "incorrect translation of C declaration: {input}"
    );
}

#[test]
fn cdecl_objects() {
    assert_cdecl(
        "int value;",
        concat!("pub static mut value : ", path_to!("ffi :: c_int"), " ;"),
    );

    assert_cdecl(
        "const char *name;",
        concat!(
            "pub static mut name : * const ",
            path_to!("ffi :: c_char"),
            " ;"
        ),
    );

    assert_cdecl(
        "int *value;",
        concat!(
            "pub static mut value : * mut ",
            path_to!("ffi :: c_int"),
            " ;"
        ),
    );
}

#[test]
fn cdecl_functions() {
    assert_cdecl(
        "int add(int lhs, int rhs);",
        concat!(
            "pub unsafe extern \"C\" fn add (lhs : ",
            path_to!("ffi :: c_int"),
            " , rhs : ",
            path_to!("ffi :: c_int"),
            ") -> ",
            path_to!("ffi :: c_int"),
            " ;",
        ),
    );

    assert_cdecl(
        "void initialize(void);",
        "pub unsafe extern \"C\" fn initialize () ;",
    );

    assert_cdecl(
        "int printf(const char *format, ...);",
        concat!(
            "pub unsafe extern \"C\" fn printf (format : * const ",
            path_to!("ffi :: c_char"),
            " , ...) -> ",
            path_to!("ffi :: c_int"),
            " ;",
        ),
    );
}

#[test]
fn cdecl_function_pointers() {
    assert_cdecl(
        "int (*callback)(int);",
        concat!(
            "pub static mut callback : :: core :: option :: Option < unsafe extern \"C\" fn (",
            path_to!("ffi :: c_int"),
            ") -> ",
            path_to!("ffi :: c_int"),
            " > ;",
        ),
    );
}

#[test]
fn parse_named_function() {
    let decl = Parser::new(
        "int add(int lhs, int rhs)"
            .parse::<TokenStream>()
            .unwrap()
            .into_iter(),
    )
    .parse_declaration()
    .unwrap();

    assert_eq!(decl.ident.unwrap().to_string(), "add");

    let CTypeData::Function { args, .. } = decl.ctype.data else {
        panic!("expected function type");
    };

    assert_eq!(args.len(), 2);
    assert_eq!(args[0].ident.as_ref().unwrap().to_string(), "lhs");
    assert_eq!(args[1].ident.as_ref().unwrap().to_string(), "rhs");
}
