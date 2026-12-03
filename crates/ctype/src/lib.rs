mod codegen;
mod parser;

const C_VOID_STR: &str = "::core::ffi::c_void";

use briny_proc::{_proc_macro2::TokenStream as TokenStream2, try_stream};
use proc_macro::TokenStream;

#[proc_macro]
pub fn ctype(input: TokenStream) -> TokenStream {
    ctype_internal(input.into()).into()
}

#[proc_macro]
pub fn cdecl(input: TokenStream) -> TokenStream {
    cdecl_internal(input.into()).into()
}

#[cfg(feature = "stclc")]
#[proc_macro_attribute]
pub fn stclc(attr: TokenStream, item: TokenStream) -> TokenStream {
    stclc_internal(attr.into(), item.into()).into()
}

fn ctype_internal(input: TokenStream2) -> TokenStream2 {
    let mut parser = parser::Parser::new(input);
    match parser.parse_type() {
        Ok(ty) => ty.to_tokens(),
        Err(e) => e,
    }
}

fn cdecl_internal(input: TokenStream2) -> TokenStream2 {
    let mut parser = parser::Parser::new(input);
    let mut out = TokenStream2::new();

    while parser.peek().is_some() {
        let decl = try_stream!(parser.parse_declaration());
        out.extend(decl.to_tokens());

        if !parser.ate_punct(';') {
            if !parser.is_empty() {
                return parser.error("expected `;` after declaration");
            }
            break;
        }
    }

    if !parser.is_empty() {
        return parser.error(&format!(
            "unexpected tokens starting at `{}`",
            parser.peek().unwrap()
        ));
    }

    out
}

#[cfg(feature = "stclc")]
fn stclc_internal(attr: TokenStream2, item: TokenStream2) -> TokenStream2 {
    let funcs = {
        let mut item_parser = parser::Parser::new(item);

        match item_parser.parse_funcs() {
            Ok(ty) => ty.to_tokens(),
            Err(e) => e,
        }
    };

    let mut attr: TokenStream2 = todo!();

    attr.extend(funcs);

    attr
}

/// ```rust
#[doc = include_str!("../docs/doctests.txt")]
/// ```
#[expect(dead_code)]
fn doctests() {}

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "stclc"))]
mod stclc_tests;
