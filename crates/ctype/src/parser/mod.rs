use briny_proc::_proc_macro2::{TokenStream, TokenTree};

#[macro_use]
mod ffi_import;

mod types;

pub struct Parser {
    tokens: Vec<TokenTree>,
    pos: usize,
}

impl Parser {
    pub fn new<I>(input: I) -> Self
    where
        I: Iterator<Item = TokenTree>,
    {
        Self {
            tokens: input.collect(),
            pos: 0,
        }
    }

    pub fn peek(&self) -> Option<&TokenTree> {
        self.tokens.get(self.pos)
    }

    fn peek_is(&self, punct: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(tok)) if tok.as_char() == punct)
    }

    fn next(&mut self) -> Option<TokenTree> {
        let t = self.tokens.get(self.pos).cloned();
        self.pos += t.is_some() as usize;
        t
    }

    fn eat_ident(&mut self, expected: &str) -> bool {
        match self.peek() {
            Some(TokenTree::Ident(id)) if id == expected => {
                self.pos += 1;
                true
            }

            _ => false,
        }
    }

    pub fn eat_punct(&mut self, expected: char) -> bool {
        match self.peek() {
            Some(TokenTree::Punct(punct)) if punct.as_char() == expected => {
                self.pos += 1;
                true
            }

            _ => false,
        }
    }

    pub fn error(&self, msg: &str) -> TokenStream {
        briny_proc::error!(self.tokens[self.pos].span(), "{msg}")
    }

    pub fn is_empty(&self) -> bool {
        self.pos == self.tokens.len()
    }
}
