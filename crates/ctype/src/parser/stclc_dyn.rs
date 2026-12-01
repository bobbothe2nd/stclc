use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, TokenStream, TokenTree},
    generics::{extract_angle_group, extract_where_clause},
};

use crate::parser::Parser;

pub struct Func {
    visibility: TokenStream,
    prefix: TokenStream,
    name: Ident,
    generics: TokenStream,
    args: Group,
    ret: TokenStream,
    where_clause: TokenStream,
}

impl Func {
    pub fn to_tokens(&self) -> TokenStream {
        todo!()
    }
}

impl Parser {
    pub(super) fn parse_func(&mut self) -> Result<Func, TokenStream> {
        let mut visibility = TokenStream::new();

        visibility.extend(self.eat_ident("pub"));
        visibility.extend(self.eat_group(Delimiter::Parenthesis));

        let mut prefix = TokenStream::new();

        while !self.prev_ident("fn") {
            prefix.extend(self.next());
        }

        let Some(TokenTree::Ident(name)) = self.next() else {
            return Err(self.expect("expected function name"));
        };

        let generics = if self.ate_punct('<') {
            extract_angle_group(self).unwrap_or_default()
        } else {
            TokenStream::new()
        };

        let Some(TokenTree::Group(args)) = self.next() else {
            return Err(self.expect("expected function arguments"));
        };

        let mut ret = TokenStream::new();

        while !self.is_empty()
            && !self.peek_punct(';')
            && !self.peek_ident("where")
        {
            ret.extend(self.next());
        }

        let where_clause = if matches!(self.peek(), Some(TokenTree::Ident(_))) {
            extract_where_clause(&mut self.peekable()).unwrap_or_default()
        } else {
            self.expect_punct(';')?;

            TokenStream::new()
        };

        Ok(Func {
            visibility,
            prefix,
            name,
            generics,
            args,
            ret,
            where_clause,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use briny_proc::_proc_macro2::TokenStream;
    use core::str::FromStr;

    fn parse(input: &str) -> Result<Func, TokenStream> {
        let mut parser = Parser::new(TokenStream::from_str(input).unwrap());
        parser.parse_func()
    }

    #[test]
    fn basic_function() {
        let func = parse("fn foo();").unwrap();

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
        let func = parse("pub fn foo();").unwrap();

        assert_eq!(func.visibility.to_string(), "pub");
        assert_eq!(func.name.to_string(), "foo");
    }

    #[test]
    fn restricted_visibility() {
        let func = parse("pub(crate) fn foo();").unwrap();

        assert_eq!(func.visibility.to_string(), "pub (crate)");
        assert_eq!(func.name.to_string(), "foo");
    }

    #[test]
    fn unsafe_function() {
        let func = parse("unsafe fn foo();").unwrap();

        assert_eq!(func.prefix.to_string(), "unsafe fn");
    }

    #[test]
    fn extern_function() {
        let func = parse("extern \"C\" fn foo();").unwrap();

        assert_eq!(func.prefix.to_string(), "extern \"C\" fn");
    }

    #[test]
    fn async_function() {
        let func = parse("async fn foo();").unwrap();

        assert_eq!(func.prefix.to_string(), "async fn");
    }

    #[test]
    fn const_function() {
        let func = parse("const fn foo();").unwrap();

        assert_eq!(func.prefix.to_string(), "const fn");
    }

    #[test]
    fn function_with_arguments() {
        let func = parse("fn foo(a: i32, b: bool);").unwrap();

        assert_eq!(func.args.to_string(), "(a : i32 , b : bool)");
    }

    #[test]
    fn function_with_return_type() {
        let func = parse("fn foo() -> i32;").unwrap();

        assert_eq!(func.ret.to_string(), "-> i32");
    }

    #[test]
    fn generic_function() {
        let func = parse("fn foo<T, U: Clone>();").unwrap();

        assert_eq!(func.generics.to_string(), "< T , U : Clone >");
    }

    #[test]
    fn generic_function_with_where_clause() {
        let func = parse("fn foo<T>(value: T) -> T where T: Clone;").unwrap();

        assert_eq!(func.generics.to_string(), "< T >");
        assert_eq!(func.args.to_string(), "(value : T)");
        assert_eq!(func.ret.to_string(), "-> T");
        assert_eq!(func.where_clause.to_string(), "where T : Clone");
    }

    #[test]
    fn complex_function() {
        let func = parse(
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
        assert!(parse("fn ;").is_err());
    }

    #[test]
    fn missing_arguments() {
        assert!(parse("fn foo;").is_err());
    }

    #[test]
    fn missing_semicolon() {
        assert!(parse("fn foo()").is_err());
    }

    #[test]
    fn nested_generics() {
        let func = parse(
            "fn foo<T: Iterator<Item = Vec<u8>>>(value: T);",
        ).unwrap();

        assert_eq!(
            func.generics.to_string(),
            "< T : Iterator < Item = Vec < u8 >>>"
        );
    }
}
