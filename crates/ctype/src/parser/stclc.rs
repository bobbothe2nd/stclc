use briny_proc::{
    _proc_macro2::{Delimiter, Literal, TokenStream, TokenTree, Ident},
    generics::{extract_angle_group, extract_where_clause},
};

use crate::{
    codegen::stclc::{Func, Funcs},
    parser::Parser,
};

impl Parser {
    pub fn parse_funcs(&mut self, mut link_name: Option<Literal>) -> Result<Funcs, TokenStream> {
        let mut attrs = TokenStream::new();

        while self.peek_punct('#') {
            attrs.extend(self.eat_punct('#'));

            let attr = self.expect_group(Delimiter::Bracket)?;

            if let Some(TokenTree::Ident(ident)) = attr.stream().into_iter().next() {
                match ident.to_string().as_str() {
                    "link" => {
                        // TODO: parse #[link(wasm_import_module = "...")] and #[link(kind = "...")]

                        let mut group = Parser::new(self.expect_group(Delimiter::Parenthesis)?.stream());

                        group.expect_ident("name")?;
                        group.expect_punct('=')?;

                        let new_link_name = group.eat_lit().ok_or_else(|| group.expect("expected link name"))?;

                        link_name
                            .replace(new_link_name)
                            .ok_or_else(|| self.error("found multiple potential link names"))?;
                    }
                    _ => attrs.extend([attr]),
                }
            } else {
                attrs.extend([attr]);
            }
        }

        let mut funcs = Vec::new();

        self.expect_ident("extern")?;
        let abi = match self.peek() {
            Some(TokenTree::Literal(abi)) => {
                let abi = abi.clone();
                self.pos += 1;
                abi
            }
            Some(_) => Literal::string("C"),
            _ => return Err(self.expect("expected ABI")),
        };

        {
            let ffi = self
                .eat_group(Delimiter::Brace)
                .ok_or_else(|| self.expect("expected extern body"))?
                .stream();
            let mut parser = Parser::new(ffi);

            while !self.is_empty() {
                funcs.push(parser.parse_func()?);
            }
        }

        Ok(Funcs {
            abi,
            link_name,
            attrs,
            funcs: funcs.into_boxed_slice(),
        })
    }

    pub fn parse_func(&mut self) -> Result<Func, TokenStream> {
        let (link_name, ffi_attrs, attrs) = {
            let mut attrs = TokenStream::new();
            let mut ffi_attrs = TokenStream::new();
            let mut link_name = None;

            while self.peek_punct('#') {
                attrs.extend(self.eat_punct('#'));

                let attr = self.expect_group(Delimiter::Bracket)?;

                if let Some(TokenTree::Ident(ident)) = attr.stream().into_iter().next() {
                    match ident.to_string().as_str() {
                        "link_name" => {
                            self.expect_punct('=')?;
                            link_name = self.eat_lit();
                        }
                        "link" | "link_ordinal" => ffi_attrs.extend([attr]),
                        _ => attrs.extend([attr]),
                    }
                } else {
                    attrs.extend([attr]);
                }
            }

            (link_name, ffi_attrs, attrs)
        };

        let mut visibility = TokenStream::new();

        visibility.extend(self.eat_ident("pub"));
        visibility.extend(self.eat_group(Delimiter::Parenthesis));

        let mut prefix = TokenStream::new();
        let mut safe = None;

        while !self.is_empty() && !self.peek_ident("fn") {
            if self.peek_ident("safe") {
                if safe.is_some() {
                    return Err(self.error("duplicate `safe` qualifier"));
                }

                safe = self.eat_ident("safe");
            } else {
                prefix.extend(self.next());
            }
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
        let (arg_names, arg_tys) = extract_args(args.stream())?;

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
            safe,
            ffi_attrs,
            link_name,
            visibility,
            prefix,
            name,
            generics,
            arg_names,
            arg_tys,
            ret,
            where_clause,
        })
    }

    pub fn parse_stclc_attr(&mut self) -> Result<(TokenStream, Option<Literal>), TokenStream> {
        // #[stclc(
        //     library = "amdhip64",
        //     search = [
        //         "{env:ROCM_PATH}/lib",
        //         "{build:ROCM_PATH}/lib",
        //         "/opt/rocm/lib"
        //     ]
        // )]
        //
        // search is optional
        // library can be omitted iff search is too:
        //
        // #[stclc("amdhip64")]
        //
        // {env:ENV} inserts the runtime value of environment variable `ENV`
        // {build:ENV} inserts the compile time value of environment variable `ENV`

        todo!()
    }
}

fn extract_args(
    args: TokenStream,
) -> Result<(Box<[Ident]>, Box<[TokenStream]>), TokenStream> {
    let mut arg_names = Vec::new();
    let mut arg_tys = Vec::new();

    let mut current = TokenStream::new();
    let mut angle_depth = 0isize;

    for token in args {
        match &token {
            TokenTree::Punct(punct) => match punct.as_char() {
                '<' => angle_depth += 1,
                '>' => angle_depth -= 1,
                ',' if angle_depth == 0 => {
                    if !current.is_empty() {
                        let (name, ty) = extract_arg(current)?;
                        arg_names.push(name);
                        arg_tys.push(ty);
                    }

                    current = TokenStream::new();
                    continue;
                }
                _ => {}
            },
            _ => {}
        }

        current.extend([token]);
    }

    if !current.is_empty() {
        let (name, ty) = extract_arg(current)?;

        arg_names.push(name);
        arg_tys.push(ty);
    }

    Ok((arg_names.into_boxed_slice(), arg_tys.into_boxed_slice()))
}

fn extract_arg(
    arg: TokenStream,
) -> Result<(Ident, TokenStream), TokenStream> {
    let mut iter = arg.into_iter();

    let Some(TokenTree::Ident(name)) = iter.next() else {
        return Err(TokenStream::new());
    };

    let Some(TokenTree::Punct(colon)) = iter.next() else {
        return Err(TokenStream::new());
    };

    if colon.as_char() != ':' {
        return Err(TokenStream::new());
    }

    let ty: TokenStream = iter.collect();

    if ty.is_empty() {
        return Err(TokenStream::new());
    }

    Ok((name, ty))
}
