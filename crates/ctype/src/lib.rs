mod codegen;
mod parser;

const C_VOID_STR: &str = "::core::ffi::c_void";

#[proc_macro]
pub fn ctype(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    match parser::Parser::new(input.into()).parse_type() {
        Ok(ty) => ty.to_tokens().into(),
        Err(e) => e.into(),
    }
}

/// ```rust
#[doc = include_str!("../docs/doctests.txt")]
/// ```
#[expect(dead_code)]
fn doctests() {}
