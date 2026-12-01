use briny_proc::_proc_macro2::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};

pub mod stclc_meta;

#[cfg(all(feature = "stclc", feature = "dynamic-loading"))]
pub mod stclc_dyn;

#[cfg(feature = "stclc")]
pub mod stclc {
    #[cfg(feature = "dynamic-loading")]
    use super::stclc_dyn::Func;

    use briny_proc::_proc_macro2::TokenStream;

    #[cfg(feature = "dynamic-loading")]
    impl super::Parser {
        pub fn parse_funcs(&mut self) -> Result<Funcs, TokenStream> {
            let mut funcs = Vec::new();

            while !self.is_empty() {
                funcs.push(self.parse_func()?);
            }

            Ok(Funcs(funcs.into_boxed_slice()))
        }
    }

    #[cfg(feature = "dynamic-loading")]
    pub struct Funcs(pub(super) Box<[Func]>);

    #[cfg(feature = "dynamic-loading")]
    impl Funcs {
        pub fn to_tokens(&self) -> TokenStream {
            let mut out = TokenStream::new();

            for func in &self.0 {
                out.extend(func.to_tokens());
            }

            out
        }
    }
}

#[macro_use]
mod ffi_import;

mod types;

pub struct Parser {
    tokens: Box<[TokenTree]>,
    pos: usize,
}

impl Parser {
    pub fn new<I>(input: I) -> Self
    where
        I: IntoIterator<Item = TokenTree>,
    {
        Self {
            tokens: input.into_iter().collect(),
            pos: 0,
        }
    }

    pub fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.pos)
    }

    fn peek_punct(&self, punct: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(tok)) if tok.as_char() == punct)
    }

    fn peek_ident(&self, expected: &str) -> bool {
        matches!(self.peek(), Some(TokenTree::Ident(ident)) if ident == expected)
    }

    fn prev(&self) -> Option<TokenTree> {
        self.tokens.get(self.pos.checked_sub(1)?).cloned()
    }

    fn prev_ident(&self, expected: &str) -> bool {
        matches!(self.prev(), Some(TokenTree::Ident(ident)) if ident == expected)
    }

    fn next(&mut self) -> Option<TokenTree> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += t.is_some() as usize;
        t
    }

    fn ate_ident(&mut self, expected: &str) -> bool {
        match self.peek() {
            Some(TokenTree::Ident(ident)) if ident == expected => {
                self.pos += 1;
                true
            }

            _ => false,
        }
    }

    pub fn ate_punct(&mut self, expected: char) -> bool {
        match self.peek() {
            Some(TokenTree::Punct(punct)) if punct.as_char() == expected => {
                self.pos += 1;
                true
            }

            _ => false,
        }
    }

    pub fn expect_punct(&mut self, expected: char) -> Result<(), TokenStream> {
        if !self.ate_punct(expected) {
            Err(self.expect(&format!("expected {expected}")))
        } else {
            Ok(())
        }
    }

    fn eat_group(&mut self, delimiter: Delimiter) -> Option<Group> {
        match self.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {
                match self.next()? {
                    TokenTree::Group(group) => Some(group),
                    _ => unreachable!(),
                }
            }
            _ => None,
        }
    }

    fn eat_ident(&mut self, expected: &str) -> Option<Ident> {
        match self.peek() {
            Some(TokenTree::Ident(ident)) if ident == expected => {
                let ident = ident.clone();
                self.pos += 1;
                Some(ident)
            }

            _ => None,
        }
    }

    pub fn error(&self, msg: &str) -> TokenStream {
        briny_proc::error!(
            self.tokens
                .get(self.pos)
                .map(TokenTree::span)
                .unwrap_or_else(Span::call_site),
            "{msg}"
        )
    }

    pub fn expect(&self, msg: &str) -> TokenStream {
        let tok = self.tokens.get(self.pos);
        let tok_str = match tok {
            Some(tok) => format!(", found {tok}"),
            None => "".to_string(),
        };

        briny_proc::error!(
            tok.map(TokenTree::span).unwrap_or_else(Span::call_site),
            "{msg}{tok_str}"
        )
    }

    pub fn is_empty(&self) -> bool {
        self.pos == self.tokens.len()
    }
}

impl Iterator for Parser {
    type Item = TokenTree;

    #[forbid(unconditional_recursion)]
    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}
