use briny_proc::_proc_macro2::{Span, TokenStream, TokenTree};
#[cfg(feature = "stclc")]
use briny_proc::_proc_macro2::{Delimiter, Group, Ident, Literal, Punct};

#[cfg(feature = "stclc")]
pub mod stclc;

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

    #[cfg(feature = "stclc")]
    pub fn remaining(&self) -> TokenStream {
        let mut out = TokenStream::new();
        out.extend(self.tokens.iter().skip(self.pos).cloned());
        out
    }

    pub fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.pos)
    }

    #[cfg(feature = "stclc")]
    pub fn peek_nth(&self, n: usize) -> Option<&TokenTree> {
        self.tokens.get(self.pos + n)
    }

    fn peek_punct(&self, punct: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(tok)) if tok.as_char() == punct)
    }

    #[cfg(feature = "stclc")]
    fn peek_ident(&self, expected: &str) -> bool {
        matches!(self.peek(), Some(TokenTree::Ident(ident)) if ident == expected)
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

    #[cfg(feature = "stclc")]
    pub fn expect_group(&mut self, delimiter: Delimiter) -> Result<Group, TokenStream> {
        if let Some(group) = self.eat_group(delimiter) {
            Ok(group)
        } else {
            let expected = match delimiter {
                Delimiter::Brace => "{ ... }",
                Delimiter::Bracket => "[...]",
                Delimiter::Parenthesis => "(...)",
                Delimiter::None => "`...`",
            };

            Err(self.expect(expected))
        }
    }

    #[cfg(feature = "stclc")]
    pub fn expect_ident(&mut self, expected: &str) -> Result<(), TokenStream> {
        if !self.ate_ident(expected) {
            Err(self.expect(expected))
        } else {
            Ok(())
        }
    }

    #[cfg(feature = "stclc")]
    pub fn expect_punct(&mut self, expected: char) -> Result<(), TokenStream> {
        if !self.ate_punct(expected) {
            Err(self.expect(&format!("{expected}")))
        } else {
            Ok(())
        }
    }

    #[cfg(feature = "stclc")]
    fn eat_lit(&mut self) -> Option<Literal> {
        match self.peek() {
            Some(TokenTree::Literal(lit)) => {
                let lit = lit.clone();
                self.pos += 1;
                Some(lit)
            }
            _ => None,
        }
    }

    #[cfg(feature = "stclc")]
    fn eat_group(&mut self, delimiter: Delimiter) -> Option<Group> {
        match self.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {
                let group = group.clone();
                self.pos += 1;
                Some(group)
            }
            _ => None,
        }
    }

    #[cfg(feature = "stclc")]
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

    #[cfg(feature = "stclc")]
    fn eat_punct(&mut self, expected: char) -> Option<Punct> {
        match self.peek() {
            Some(TokenTree::Punct(punct)) if punct.as_char() == expected => {
                let punct = punct.clone();
                self.pos += 1;
                Some(punct)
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
            "expected {msg}{tok_str}"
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
