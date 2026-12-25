mod codegen;
mod parser;
use parser::Parser;

const C_VOID_STR: &str = "::core::ffi::c_void";

use briny_proc::{_proc_macro2::TokenStream as TokenStream2, try_stream};
use proc_macro::TokenStream;

/// Convert C declarators to Rust.
#[proc_macro]
pub fn ctype(input: TokenStream) -> TokenStream {
    ctype_internal(input.into()).into()
}

/// Convert C declarations to Rust.
#[proc_macro]
pub fn cdecl(input: TokenStream) -> TokenStream {
    cdecl_internal(input.into()).into()
}

/// Dispatch FFI to dynamically-loaded backends with a stable API.
///
/// # Support
///
/// Doesn't yet support `link_ordinal` on functions.
///
/// `dynamic-loading` does not yet support `wasm_import_module`.
///
/// # Examples
///
/// To link `hipInit` from ROCm HIP:
///
#[cfg_attr(feature = "dynamic-loading", doc = "```rust")]
#[cfg_attr(not(feature = "dynamic-loading"), doc = "```no_run")]
/// #[stclc::stclc(library = "amdhip64")]
/// unsafe extern "C" {
///     fn hipInit(flags: core::ffi::c_uint) -> i32;
/// }
/// ```
#[cfg(feature = "stclc")]
#[proc_macro_attribute]
pub fn stclc(attr: TokenStream, item: TokenStream) -> TokenStream {
    stclc_internal(attr.into(), item.into()).into()
}

fn ctype_internal(input: TokenStream2) -> TokenStream2 {
    let mut parser = Parser::new(input);
    match parser.parse_type() {
        Ok(ty) => ty.to_tokens(),
        Err(e) => e,
    }
}

fn cdecl_internal(input: TokenStream2) -> TokenStream2 {
    let mut parser = Parser::new(input);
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
    let (_search, link_name) = {
        let mut item_parser = Parser::new(attr);
        try_stream!(item_parser.parse_stclc_attr())
    };

    let mut item_parser = Parser::new(item);

    match item_parser.parse_ffi_items(link_name) {
        Ok(ty) => ty.to_tokens(),
        Err(e) => e,
    }
}

/// ```rust
#[doc = include_str!("../docs/doctests.txt")]
/// ```
#[doc = include_str!("../README.md")]
#[expect(dead_code)]
fn doctests() {}

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "stclc"))]
mod stclc_tests;
