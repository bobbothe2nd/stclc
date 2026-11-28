use briny_proc::_proc_macro2::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};
use briny_proc::error;

use crate::C_VOID_STR;
use crate::codegen::decl::Decl;
use crate::{
    codegen::types::{CType, CTypeData, Qualifiers},
    parser::Parser,
};

impl Parser {
    pub fn parse_type(&mut self) -> Result<CType, TokenStream> {
        let base = self.parse_type_specifiers()?;
        let (_, derived) = self.parse_declarator_ops(false)?;
        let ty = apply_declarator_ops(base, derived);

        if !self.is_empty() {
            return Err(self.error(&format!(
                "unexpected tokens starting at `{}`",
                self.tokens[self.pos]
            )));
        }

        Ok(ty)
    }

    pub fn parse_declaration(&mut self) -> Result<Decl, TokenStream> {
        let base = self.parse_type_specifiers()?;
        let (ident, derived) = self.parse_declarator_ops(true)?;

        let ident: Result<Ident, TokenStream> =
            ident.ok_or_else(|| self.error("expected declarator identifier"));

        let ctype = apply_declarator_ops(base, derived);

        Ok(Decl {
            ident: Some(ident?),
            ctype,
        })
    }

    fn parse_type_specifiers(&mut self) -> Result<CType, TokenStream> {
        let mut qualifiers = self.parse_qualifiers();
        let base = self.parse_base_type()?;
        qualifiers |= self.parse_qualifiers();

        Ok(base.apply_qualifiers(qualifiers))
    }

    fn parse_qualifiers(&mut self) -> Qualifiers {
        let mut q = Qualifiers::default();

        loop {
            if self.eat_ident("const") {
                q.is_const = true;
            } else if self.eat_ident("volatile") {
                q.is_volatile = true;
            } else if self.eat_ident("restrict") {
                q.is_restrict = true;
            } else {
                break;
            }
        }

        q
    }

    fn parse_base_type(&mut self) -> Result<CType, TokenStream> {
        if self.eat_ident("_Atomic") {
            if let Some(TokenTree::Group(group)) = self.peek()
                && group.delimiter() == Delimiter::Parenthesis
            {
                let group = match self.next().unwrap() {
                    TokenTree::Group(g) => g,
                    _ => unreachable!(),
                };

                let inner = Parser::new(group.stream().into_iter()).parse_type()?;

                return Ok(CType::new(
                    Qualifiers::default(),
                    CTypeData::Atomic(Box::new(inner)),
                ));
            }

            let base = self.parse_base_type()?;

            return Ok(CType::new(
                Qualifiers::default(),
                CTypeData::Atomic(Box::new(base)),
            ));
        }

        let mut words = Vec::new();

        while let Some(TokenTree::Ident(id)) = self.peek() {
            let word = id.to_string();

            match word.as_str() {
                "signed" | "unsigned" | "short" | "long" | "void" | "char" | "int" | "float"
                | "double" | "uint8_t" | "uint16_t" | "uint32_t" | "uint64_t" | "int8_t"
                | "int16_t" | "int32_t" | "int64_t" | "uintptr_t" | "intptr_t" | "_Bool"
                | "size_t" | "ssize_t" | "ptrdiff_t" => {
                    words.push(word);
                    self.pos += 1;
                }

                _ => break,
            }
        }

        if words.is_empty() {
            return Err(self.error("expected C type"));
        }

        let spelling = words.join(" ");

        let rust = if cfg!(feature = "stclc") {
            match_spelling!("stclc" spelling)
        } else {
            match_spelling!("core" spelling)
        };

        Ok(CType::new(
            Qualifiers::default(),
            CTypeData::Primitive(rust.into()),
        ))
    }

    fn parse_direct_declarator(
        &mut self,
        allow_identifier: bool,
    ) -> Result<(Option<Ident>, Vec<DerivedType>), TokenStream> {
        let mut ident = None;
        let mut derived = Vec::new();

        match self.peek() {
            Some(TokenTree::Ident(_)) if allow_identifier => {
                ident = match self.next().unwrap() {
                    TokenTree::Ident(id) => Some(id),
                    _ => unreachable!(),
                };
            }

            Some(TokenTree::Group(g))
                if g.delimiter() == Delimiter::Parenthesis
                    && is_grouped_declarator(g, allow_identifier) =>
            {
                let group = match self.next().unwrap() {
                    TokenTree::Group(g) => g,
                    _ => unreachable!(),
                };

                let mut inner = Self::new(group.stream().into_iter());

                let (inner_ident, inner_derived) = inner.parse_declarator_ops(allow_identifier)?;

                if inner.pos != inner.tokens.len() {
                    return Err(self.error("unexpected tokens in grouped declarator"));
                }

                ident = inner_ident;
                derived = inner_derived;
            }

            _ => {}
        }

        loop {
            match self.peek() {
                Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Bracket => {
                    let group = match self.next().unwrap() {
                        TokenTree::Group(g) => g,
                        _ => unreachable!(),
                    };

                    derived.push(DerivedType::Array(group.stream()));
                }

                Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
                    let group = match self.next().unwrap() {
                        TokenTree::Group(g) => g,
                        _ => unreachable!(),
                    };

                    let (args, variadic) = parse_arguments(group.stream())?;

                    derived.push(DerivedType::Function {
                        args: normalize_args(args)?,
                        variadic,
                    });
                }

                _ => break,
            }
        }

        Ok((ident, derived))
    }

    fn parse_declarator_ops(
        &mut self,
        allow_identifier: bool,
    ) -> Result<(Option<Ident>, Vec<DerivedType>), TokenStream> {
        let mut pointers = Vec::new();

        while self.peek_is('*') {
            self.next();
            pointers.push(self.parse_qualifiers());
        }

        let (ident, mut derived) = self.parse_direct_declarator(allow_identifier)?;

        derived.extend(pointers.into_iter().rev().map(DerivedType::Pointer));

        Ok((ident, derived))
    }
}

enum DerivedType {
    Pointer(Qualifiers),
    Array(TokenStream),
    Function { args: Box<[Decl]>, variadic: bool },
}

fn is_grouped_declarator(group: &Group, allow_identifier: bool) -> bool {
    let mut tokens = group.stream().into_iter();

    match tokens.next() {
        Some(TokenTree::Punct(p)) if p.as_char() == '*' => true,

        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => true,

        Some(TokenTree::Ident(id)) if allow_identifier => !is_type_keyword(&id.to_string()),

        _ => false,
    }
}

fn is_type_keyword(word: &str) -> bool {
    matches!(
        word,
        "const"
            | "volatile"
            | "restrict"
            | "signed"
            | "unsigned"
            | "short"
            | "long"
            | "void"
            | "char"
            | "int"
            | "float"
            | "double"
            | "_Bool"
            | "_Atomic"
    )
}

fn apply_declarator_ops(base: CType, derived: Vec<DerivedType>) -> CType {
    let mut ty = base;

    for op in derived.into_iter().rev() {
        ty = match op {
            DerivedType::Pointer(q) => CType::new(q, CTypeData::Pointer(Box::new(ty))),

            DerivedType::Array(size) => CType::new(
                Qualifiers::default(),
                CTypeData::Array {
                    data: Box::new(ty),
                    size,
                },
            ),

            DerivedType::Function { args, variadic } => CType::new(
                Qualifiers::default(),
                CTypeData::Function {
                    ret: (!ty.is_void()).then(|| Box::new(ty)),
                    args,
                    variadic,
                },
            ),
        };
    }

    ty
}

fn parse_arguments(input: TokenStream) -> Result<(Box<[Decl]>, bool), TokenStream> {
    fn parse_parameter_decl(input: TokenStream) -> Result<Decl, TokenStream> {
        let mut parser = Parser::new(input.into_iter());

        let base = parser.parse_type_specifiers()?;
        let (ident, derived) = parser.parse_declarator_ops(true)?;

        if parser.pos != parser.tokens.len() {
            return Err(parser.error("unexpected tokens in parameter declaration"));
        }

        Ok(Decl {
            ident,
            ctype: apply_declarator_ops(base, derived),
        })
    }

    let tokens: Vec<TokenTree> = input.into_iter().collect();

    if tokens.is_empty() {
        return Ok((Box::new([]), false));
    }

    let mut args = Vec::new();
    let mut current = TokenStream::new();
    let mut variadic = false;

    for (i, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Punct(p) if p.as_char() == ',' => {
                if current.is_empty() {
                    return Err(error!(p.span(), "empty function argument"));
                }

                args.push(parse_parameter_decl(current)?);
                current = TokenStream::new();
            }

            _ => current.extend([token.clone()]),
        }

        if current.to_string() == "..." {
            if i + 1 != tokens.len() {
                return Err(error!(token.span(), "variadic marker must be last"));
            }

            variadic = true;
            current = TokenStream::new();
        }
    }

    if !current.is_empty() {
        args.push(parse_parameter_decl(current)?);
    } else if !variadic && matches!(tokens.last(), Some(TokenTree::Punct(p)) if p.as_char() == ',')
    {
        return Err(error!(
            tokens.last().unwrap().span(),
            "trailing comma in function arguments"
        ));
    }

    if variadic && args.is_empty() {
        return Err(error!(
            Span::call_site(),
            "variadic function requires at least one fixed parameter"
        ));
    }

    Ok((normalize_args(args.into_boxed_slice())?, variadic))
}

fn normalize_args(args: Box<[Decl]>) -> Result<Box<[Decl]>, TokenStream> {
    if args.len() == 1 && args[0].ctype.is_void() {
        if args[0].ident.is_some() {
            return Err(error!(
                Span::call_site(),
                "`void` parameter cannot have a name"
            ));
        }

        Ok(Box::new([]))
    } else {
        Ok(args)
    }
}
