mod codegen;
mod parser;

const C_VOID_STR: &str = "::core::ffi::c_void";

use briny_proc::_proc_macro2::TokenStream as TokenStream2;
use proc_macro::TokenStream;

#[proc_macro]
pub fn ctype(input: TokenStream) -> TokenStream {
    ctype_internal(input.into()).into()
}

fn ctype_internal(input: TokenStream2) -> TokenStream2 {
    match parser::Parser::new(input).parse_type() {
        Ok(ty) => ty.to_tokens(),
        Err(e) => e,
    }
}

/// ```rust
#[doc = include_str!("../docs/doctests.txt")]
/// ```
#[expect(dead_code)]
fn doctests() {}

#[cfg(test)]
mod tests;
