use briny_proc::_proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use briny_proc::error;

use crate::C_VOID_STR;
use crate::{
    codegen::types::{CType, CTypeData, Qualifiers},
    parser::Parser,
};

impl Parser {
    pub fn parse_type(&mut self) -> Result<CType, TokenStream> {
        let mut qualifiers = self.parse_qualifiers();

        let base = self.parse_base_type()?;

        qualifiers |= self.parse_qualifiers();

        let base = base.apply_qualifiers(qualifiers);
        let ty = self.parse_declarator(base)?;

        if self.pos != self.tokens.len() {
            return Err(error!(
                Span::call_site(),
                "unexpected tokens starting at `{}`", self.tokens[self.pos]
            ));
        }

        Ok(ty)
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
        let mut words = Vec::new();

        while let Some(TokenTree::Ident(id)) = self.peek() {
            let word = id.to_string();

            match word.as_str() {
                "signed" | "unsigned" | "short" | "long" | "void" | "char" | "int" | "float"
                | "double" | "uint8_t" | "uint16_t" | "uint32_t" | "uint64_t" | "int8_t"
                | "int16_t" | "int32_t" | "int64_t" | "uintptr_t" | "intptr_t" | "_Bool" => {
                    words.push(word);
                    self.pos += 1;
                }

                _ => break,
            }
        }

        if words.is_empty() {
            return Err(error!(Span::call_site(), "expected C type"));
        }

        let spelling = words.join(" ");

        let rust = match spelling.as_str() {
            "void" => C_VOID_STR,

            "char" => "::core::ffi::c_char",
            "signed char" => "::core::ffi::c_schar",
            "unsigned char" | "_Bool" => "::core::ffi::c_uchar",

            "short" | "short int" | "signed short" | "signed short int" => "::core::ffi::c_short",

            "unsigned short" | "unsigned short int" => "::core::ffi::c_ushort",

            "int" | "signed" | "signed int" => "::core::ffi::c_int",

            "unsigned" | "unsigned int" => "::core::ffi::c_uint",

            "long" | "long int" | "signed long" | "signed long int" => "::core::ffi::c_long",

            "unsigned long" | "unsigned long int" => "::core::ffi::c_ulong",

            "long long" | "long long int" | "signed long long" | "signed long long int" => {
                "::core::ffi::c_longlong"
            }

            "unsigned long long" | "unsigned long long int" => "::core::ffi::c_ulonglong",

            "float" => "::core::ffi::c_float",
            "double" => "::core::ffi::c_double",

            "uint8_t" => "::core::primitive::u8",
            "uint16_t" => "::core::primitive::u16",
            "uint32_t" => "::core::primitive::u32",
            "uint64_t" => "::core::primitive::u64",
            "int8_t" => "::core::primitive::i8",
            "int16_t" => "::core::primitive::i16",
            "int32_t" => "::core::primitive::i32",
            "int64_t" => "::core::primitive::i64",
            "uintptr_t" => "::core::primitive::usize",
            "intptr_t" => "::core::primitive::isize",

            spelling => spelling,
        };

        Ok(CType::new(
            Qualifiers::default(),
            CTypeData::Primitive(rust.into()),
        ))
    }

    fn parse_declarator(&mut self, base: CType) -> Result<CType, TokenStream> {
        let derived = self.parse_declarator_ops()?;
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

        Ok(ty)
    }

    fn parse_direct_declarator(&mut self) -> Result<Vec<DerivedType>, TokenStream> {
        let mut derived = Vec::new();

        if let Some(TokenTree::Group(g)) = self.peek()
            && g.delimiter() == Delimiter::Parenthesis
            && is_grouped_declarator(g)
        {
            let group = match self.next().unwrap() {
                TokenTree::Group(g) => g,
                _ => unreachable!(),
            };

            let mut inner = Self::new(group.stream());
            derived = inner.parse_declarator_ops()?;

            if inner.pos != inner.tokens.len() {
                return Err(error!(
                    Span::call_site(),
                    "unexpected tokens in grouped declarator"
                ));
            }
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
                    let args = normalize_args(args);

                    derived.push(DerivedType::Function { args, variadic });
                }

                _ => break,
            }
        }

        Ok(derived)
    }

    fn parse_declarator_ops(&mut self) -> Result<Vec<DerivedType>, TokenStream> {
        let mut pointers = Vec::new();

        while self.peek_is('*') {
            self.next();
            pointers.push(self.parse_qualifiers());
        }

        let mut derived = self.parse_direct_declarator()?;

        derived.extend(pointers.into_iter().rev().map(DerivedType::Pointer));

        Ok(derived)
    }
}

enum DerivedType {
    Pointer(Qualifiers),
    Array(TokenStream),
    Function { args: Box<[CType]>, variadic: bool },
}

fn is_grouped_declarator(group: &Group) -> bool {
    let mut tokens = group.stream().into_iter();

    matches!(
        tokens.next(),
        Some(TokenTree::Punct(ref p)) if p.as_char() == '*'
    ) || matches!(
        tokens.next(),
        Some(TokenTree::Group(ref g))
            if g.delimiter() == Delimiter::Parenthesis
    )
}

fn parse_arguments(input: TokenStream) -> Result<(Box<[CType]>, bool), TokenStream> {
    let mut args = Vec::new();
    let mut current = TokenStream::new();

    let tokens: Vec<TokenTree> = input.into_iter().collect();

    for token in tokens {
        match &token {
            TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => {
                current.extend([token]);
            }

            TokenTree::Punct(p) if p.as_char() == ',' => {
                if current.is_empty() {
                    return Err(error!(token.span(), "empty function argument"));
                }

                args.push(Parser::new(current).parse_type()?);
                current = TokenStream::new();
            }

            _ => {
                current.extend([token]);
            }
        }
    }

    let mut variadic = false;

    if !current.is_empty() {
        let s = current.to_string();

        if s == "..." {
            variadic = true;
        } else {
            args.push(Parser::new(current).parse_type()?);
        }
    }

    Ok((args.into_boxed_slice(), variadic))
}

fn normalize_args(args: Box<[CType]>) -> Box<[CType]> {
    if args.len() == 1 && args[0].is_void() {
        let empty_slice: &[CType] = &[];
        Box::from(empty_slice)
    } else {
        args
    }
}
