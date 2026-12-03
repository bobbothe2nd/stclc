use core::str::FromStr;

use crate::{codegen::stclc::Func, parser::Parser};
use briny_proc::_proc_macro2::TokenStream;

fn parse_func(input: &str) -> Result<Func, TokenStream> {
    let mut parser = Parser::new(TokenStream::from_str(input).unwrap());
    parser.parse_func()
}

#[test]
fn basic_function() {
    let func = parse_func("fn foo();").unwrap();

    assert_eq!(func.visibility.to_string(), "");
    assert_eq!(func.prefix.to_string(), "fn");
    assert_eq!(func.name.to_string(), "foo");
    assert_eq!(func.generics.to_string(), "");
    assert_eq!(func.args.to_string(), "()");
    assert_eq!(func.ret.to_string(), "");
    assert_eq!(func.where_clause.to_string(), "");
}

#[test]
fn public_function() {
    let func = parse_func("pub fn foo();").unwrap();

    assert_eq!(func.visibility.to_string(), "pub");
    assert_eq!(func.name.to_string(), "foo");
}

#[test]
fn restricted_visibility() {
    let func = parse_func("pub(crate) fn foo();").unwrap();

    assert_eq!(func.visibility.to_string(), "pub (crate)");
    assert_eq!(func.name.to_string(), "foo");
}

#[test]
fn unsafe_function() {
    let func = parse_func("unsafe fn foo();").unwrap();

    assert_eq!(func.prefix.to_string(), "unsafe fn");
}

#[test]
fn extern_function() {
    let func = parse_func("extern \"C\" fn foo();").unwrap();

    assert_eq!(func.prefix.to_string(), "extern \"C\" fn");
}

#[test]
fn async_function() {
    let func = parse_func("async fn foo();").unwrap();

    assert_eq!(func.prefix.to_string(), "async fn");
}

#[test]
fn const_function() {
    let func = parse_func("const fn foo();").unwrap();

    assert_eq!(func.prefix.to_string(), "const fn");
}

#[test]
fn function_with_arguments() {
    let func = parse_func("fn foo(a: i32, b: bool);").unwrap();

    assert_eq!(func.args.to_string(), "(a : i32 , b : bool)");
}

#[test]
fn function_with_return_type() {
    let func = parse_func("fn foo() -> i32;").unwrap();

    assert_eq!(func.ret.to_string(), "-> i32");
}

#[test]
fn generic_function() {
    let func = parse_func("fn foo<T, U: Clone>();").unwrap();

    assert_eq!(func.generics.to_string(), "< T , U : Clone >");
}

#[test]
fn generic_function_with_where_clause() {
    let func = parse_func("fn foo<T>(value: T) -> T where T: Clone;").unwrap();

    assert_eq!(func.generics.to_string(), "< T >");
    assert_eq!(func.args.to_string(), "(value : T)");
    assert_eq!(func.ret.to_string(), "-> T");
    assert_eq!(func.where_clause.to_string(), "where T : Clone");
}

#[test]
fn complex_function() {
    let func = parse_func(
        "pub unsafe extern \"C\" fn foo<T: Clone>(a: T, b: *const T) -> *mut T where T: Send;",
    )
    .unwrap();

    assert_eq!(func.visibility.to_string(), "pub");
    assert_eq!(func.prefix.to_string(), "unsafe extern \"C\" fn");
    assert_eq!(func.name.to_string(), "foo");
    assert_eq!(func.generics.to_string(), "< T : Clone >");
    assert_eq!(func.args.to_string(), "(a : T , b : * const T)");
    assert_eq!(func.ret.to_string(), "-> * mut T");
    assert_eq!(func.where_clause.to_string(), "where T : Send");
}

#[test]
fn missing_function_name() {
    assert!(parse_func("fn ;").is_err());
}

#[test]
fn missing_arguments() {
    assert!(parse_func("fn foo;").is_err());
}

#[test]
fn missing_semicolon() {
    assert!(parse_func("fn foo()").is_err());
}

#[test]
fn nested_generics() {
    let func = parse_func("fn foo<T: Iterator<Item = Vec<u8>>>(value: T);").unwrap();

    assert_eq!(
        func.generics.to_string(),
        "< T : Iterator < Item = Vec < u8 >>>"
    );
}
