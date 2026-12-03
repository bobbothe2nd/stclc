use briny_proc::{
    _proc_macro2::{Delimiter, TokenStream, TokenTree},
    generics::{extract_angle_group, extract_where_clause},
};

use crate::{codegen::stclc::Func, parser::Parser};

impl super::Parser {
    pub fn parse_funcs(&mut self) -> Result<Funcs, TokenStream> {
        let mut funcs = Vec::new();

        while !self.is_empty() {
            funcs.push(self.parse_func()?);
        }

        Ok(Funcs(funcs.into_boxed_slice()))
    }
}

pub struct Funcs(pub(super) Box<[Func]>);

impl Funcs {
    pub fn to_tokens(&self) -> TokenStream {
        let mut out = TokenStream::new();

        for func in &self.0 {
            out.extend(func.to_tokens());
        }

        out
    }
}

impl Parser {
    pub fn parse_func(&mut self) -> Result<Func, TokenStream> {
        let (link_name, attrs) = {
            // TODO: parse attrs

            let mut attrs = TokenStream::new();
            let mut link_name = None;

            while self.peek_punct('#') {
                attrs.extend(self.eat_punct('#'));

                self.expect_group(Delimiter::Bracket)?;
                let attr = self.eat_group(Delimiter::Bracket).unwrap();

                if let Some(TokenTree::Ident(ident)) = attr.stream().into_iter().next()
                    && ident == "link_name"
                {
                    self.expect_punct('=')?;
                    link_name = self.eat_lit();
                }

                attrs.extend([attr]);
            }

            (link_name, attrs)
        };

        let mut visibility = TokenStream::new();

        visibility.extend(self.eat_ident("pub"));
        visibility.extend(self.eat_group(Delimiter::Parenthesis));

        let mut prefix = TokenStream::new();

        while !self.is_empty() && !self.peek_ident("fn") {
            prefix.extend(self.next());
        }

        prefix.extend(self.eat_ident("fn"));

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

        while !self.is_empty() && !self.peek_punct(';') && !self.peek_ident("where") {
            ret.extend(self.next());
        }

        let where_clause = if matches!(self.peek(), Some(TokenTree::Ident(_))) {
            extract_where_clause(&mut self.peekable()).unwrap_or_default()
        } else {
            self.expect_punct(';')?;

            TokenStream::new()
        };

        Ok(Func {
            attrs,
            link_name,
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
