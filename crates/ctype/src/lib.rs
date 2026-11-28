mod codegen;
mod parser;

const C_VOID_STR: &str = "::core::ffi::c_void";

use briny_proc::_proc_macro2::TokenStream as TokenStream2;
use proc_macro::TokenStream;

#[proc_macro]
pub fn ctype(input: TokenStream) -> TokenStream {
    ctype_internal(input.into()).0.into()
}

fn ctype_internal(input: TokenStream2) -> (TokenStream2, TokenStream2) {
    let mut parser = parser::Parser::new(input.into_iter());
    let out = match parser.parse_type() {
        Ok(ty) => ty.to_tokens(),
        Err(e) => e,
    };
    (out, parser.remaining().cloned().collect())
}

/// ```rust
#[doc = include_str!("../docs/doctests.txt")]
/// ```
#[expect(dead_code)]
fn doctests() {}

#[cfg(test)]
mod tests;
