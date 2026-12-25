use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, Span, TokenStream, TokenTree},
    generics::{extract_angle_group, extract_where_clause},
    tok::{ident, is_ident, punct},
};

use crate::{
    codegen::stclc::{FfiItem, FfiItems, Func, ItemInner, SearchHierarchy, Static},
    parser::Parser,
};

impl Parser {
    pub fn parse_ffi_items(
        &mut self,
        mut link_name: Option<Literal>,
    ) -> Result<FfiItems, TokenStream> {
        let (link_attrs, attrs, has_link_name) = self.parse_attrs(&mut link_name)?;

        let mut items = Vec::new();

        let _ = self.eat_ident("unsafe");

        self.expect_ident("extern")?;
        let abi = match self.peek() {
            Some(TokenTree::Literal(abi)) => {
                let abi = abi.clone();
                self.pos += 1;
                abi
            }
            Some(_) => Literal::string("C"),
            _ => return Err(self.expect("ABI")),
        };

        {
            let ffi = self
                .eat_group(Delimiter::Brace)
                .ok_or_else(|| self.expect("extern body"))?
                .stream();
            let mut parser = Parser::new(ffi);

            while !parser.is_empty() {
                if parser.is_static() {
                    items.push(FfiItem::Static(parser.parse_static()?));
                } else {
                    items.push(FfiItem::Func(parser.parse_func()?));
                }
            }
        }

        Ok(FfiItems {
            abi,
            link_name,
            link_attrs,
            attrs,
            has_link_name,
            items: items.into_boxed_slice(),
        })
    }

    fn parse_attrs(
        &mut self,
        link_name: &mut Option<Literal>,
    ) -> Result<(TokenStream, TokenStream, bool), TokenStream> {
        let mut link_attrs = TokenStream::new();
        let mut attrs = TokenStream::new();
        let mut has_link_name = false;

        while self.peek_punct('#') {
            let hash = self
                .eat_punct('#')
                .map(TokenTree::Punct)
                .ok_or_else(|| self.expect("#"))?;
            let mut attr = Parser::new(self.expect_group(Delimiter::Bracket)?.stream());

            if let Some(TokenTree::Ident(meta)) = attr.next() {
                if meta == "link" {
                    let original_group = attr.expect_group(Delimiter::Parenthesis)?;
                    let mut group = Parser::new(original_group.stream());

                    if group.is_empty() {
                        return Err(group.expect("non-empty metadata"));
                    }

                    let mut kind = None;
                    let mut name = None;

                    while let Some(meta) = group.next() {
                        group.expect_punct('=')?;

                        let value = group.next().ok_or_else(|| group.expect("metadata value"))?;

                        if is_ident(&meta, "name") {
                            if name.replace(value).is_some() {
                                return Err(self.error("found multiple potential link names"));
                            }
                        } else if is_ident(&meta, "kind") && kind.replace(value).is_some() {
                            return Err(self.error("found multiple link kinds"));
                        }

                        if !group.is_empty() {
                            group.expect_punct(',')?;

                            if group.is_empty() {
                                break;
                            }
                        }
                    }

                    let needs_name = kind.as_ref().is_none_or(|kind| {
                        matches!(kind.to_string().as_str(), "\"dylib\"" | "\"static\"")
                    });
                    if needs_name {
                        has_link_name = true;
                    }

                    let had_no_name = name.is_none();

                    if let Some(name) = name {
                        let TokenTree::Literal(name) = name else {
                            return Err(self.expect("link name literal"));
                        };

                        if let Some(current) = &link_name {
                            if current.to_string() != name.to_string() {
                                return Err(self.error("conflicting link names"));
                            }
                        } else {
                            *link_name = Some(name);
                        }
                    }

                    if needs_name && had_no_name {
                        if let Some(name) = &link_name {
                            let mut stream = original_group.stream();

                            let has_trailing_comma = matches!(
                                stream.clone().into_iter().last(),
                                Some(TokenTree::Punct(punct)) if punct.as_char() == ','
                            );

                            if !stream.is_empty() && !has_trailing_comma {
                                stream.extend([punct(',', Spacing::Alone, None)]);
                            }

                            stream.extend([
                                ident("name", Span::call_site()),
                                punct('=', Spacing::Alone, None),
                                TokenTree::Literal(name.clone()),
                            ]);

                            link_attrs.extend([
                                hash,
                                TokenTree::Group(Group::new(Delimiter::Bracket, {
                                    let mut contents = TokenStream::new();
                                    contents.extend([
                                        ident("link", Span::call_site()),
                                        TokenTree::Group(Group::new(
                                            Delimiter::Parenthesis,
                                            stream,
                                        )),
                                    ]);
                                    contents
                                })),
                            ]);
                        } else {
                            link_attrs.extend([
                                hash,
                                TokenTree::Group(Group::new(Delimiter::Bracket, {
                                    let mut contents = TokenStream::new();
                                    contents.extend([
                                        ident("link", Span::call_site()),
                                        TokenTree::Group(original_group),
                                    ]);
                                    contents
                                })),
                            ]);
                        }
                    } else {
                        link_attrs.extend([
                            hash,
                            TokenTree::Group(Group::new(Delimiter::Bracket, {
                                let mut contents = TokenStream::new();
                                contents.extend([
                                    ident("link", Span::call_site()),
                                    TokenTree::Group(original_group),
                                ]);
                                contents
                            })),
                        ]);
                    }
                } else {
                    let mut new_attr = TokenStream::from(TokenTree::Ident(meta));
                    new_attr.extend(attr.remaining());
                    attrs.extend([hash]);
                    attrs.extend([TokenTree::Group(Group::new(Delimiter::Bracket, new_attr))]);
                }
            } else {
                attrs.extend([hash]);
                attrs.extend([TokenTree::Group(Group::new(
                    Delimiter::Bracket,
                    attr.remaining(),
                ))]);
            }
        }

        Ok((link_attrs, attrs, has_link_name))
    }

    pub fn parse_static(&mut self) -> Result<Static, TokenStream> {
        let (link_name, ffi_attrs, attrs) = {
            let mut attrs = TokenStream::new();
            let mut ffi_attrs = TokenStream::new();
            let mut link_name = None;

            while self.peek_punct('#') {
                let hash = self
                    .eat_punct('#')
                    .map(TokenTree::Punct)
                    .ok_or_else(|| self.expect("#"))?;

                let group = self.expect_group(Delimiter::Bracket)?;
                let mut attr = Parser::new(group.stream());

                if let Some(TokenTree::Ident(ident)) = attr.next() {
                    match ident.to_string().as_str() {
                        "link_name" => {
                            attr.expect_punct('=')?;

                            let lit = attr
                                .eat_lit()
                                .ok_or_else(|| attr.expect("string literal"))?;

                            link_name = Some(lit);
                        }
                        "link" | "link_ordinal" => {
                            ffi_attrs.extend([hash]);
                            ffi_attrs.extend([group]);
                        }
                        _ => {
                            attrs.extend([hash]);
                            attrs.extend([group]);
                        }
                    }
                } else {
                    attrs.extend([hash]);
                    attrs.extend([group]);
                }
            }

            (link_name, ffi_attrs, attrs)
        };

        let mut visibility = TokenStream::new();

        visibility.extend(self.eat_ident("pub"));
        visibility.extend(self.eat_group(Delimiter::Parenthesis));

        let mut prefix = TokenStream::new();
        let mut safe = None;

        if self.peek_ident("safe") {
            safe = self.eat_ident("safe");
            prefix.extend(safe.clone());
        }
        if self.peek_ident("unsafe") {
            safe = self.eat_ident("unsafe");
            prefix.extend(safe.clone());
        }

        self.expect_ident("static")?;
        prefix.extend([ident("static", Span::call_site())]);

        if let Some(mut_token) = self.eat_ident("mut") {
            prefix.extend([mut_token]);
        }

        let Some(TokenTree::Ident(name)) = self.next() else {
            return Err(self.expect("static name"));
        };

        self.expect_punct(':')?;

        let mut ty = TokenStream::new();

        while !self.is_empty() && !self.peek_punct(';') {
            ty.extend(self.next());
        }

        if ty.is_empty() {
            return Err(self.expect("static type"));
        }

        self.expect_punct(';')?;

        Ok(Static {
            item: ItemInner {
                attrs,
                ffi_attrs,
                visibility,
                name,
                safe,
                link_name,
                prefix,
            },
            ty,
        })
    }

    pub fn parse_func(&mut self) -> Result<Func, TokenStream> {
        let (link_name, ffi_attrs, attrs) = {
            let mut attrs = TokenStream::new();
            let mut ffi_attrs = TokenStream::new();
            let mut link_name = None;

            while self.peek_punct('#') {
                let hash = self
                    .eat_punct('#')
                    .map(TokenTree::Punct)
                    .ok_or_else(|| self.expect("#"))?;

                let group = self.expect_group(Delimiter::Bracket)?;
                let mut attr = Parser::new(group.stream());

                if let Some(TokenTree::Ident(ident)) = attr.next() {
                    match ident.to_string().as_str() {
                        "link_name" => {
                            attr.expect_punct('=')?;
                            let lit = attr
                                .eat_lit()
                                .ok_or_else(|| attr.expect("string literal"))?;

                            link_name = Some(lit);
                        }
                        "link" | "link_ordinal" => {
                            ffi_attrs.extend([hash]);
                            ffi_attrs.extend([group]);
                        }
                        _ => {
                            attrs.extend([hash]);
                            attrs.extend([group]);
                        }
                    }
                } else {
                    attrs.extend([hash]);
                    attrs.extend([group]);
                }
            }

            (link_name, ffi_attrs, attrs)
        };

        let mut visibility = TokenStream::new();

        visibility.extend(self.eat_ident("pub"));
        visibility.extend(self.eat_group(Delimiter::Parenthesis));

        let mut prefix = TokenStream::new();
        let mut safe = None;
        let mut unsafes = 0;

        while !self.is_empty() && !self.peek_ident("fn") {
            if self.peek_ident("safe") {
                if safe.is_some() {
                    return Err(self.error("duplicate `safe` qualifier"));
                }

                safe = self.eat_ident("safe");
            } else if !self.ate_ident("unsafe") {
                prefix.extend(self.next());
            } else {
                if safe.is_some() {
                    return Err(self.error("conflicting safety qualifiers"));
                }

                if unsafes != 0 {
                    return Err(self.error("duplicate `unsafe` qualifier"));
                }

                unsafes += 1;
            }
        }

        if safe.is_none() {
            prefix.extend([ident("unsafe", Span::call_site())]);
        }

        prefix.extend(self.eat_ident("fn"));

        let Some(TokenTree::Ident(name)) = self.next() else {
            return Err(self.expect("function name"));
        };

        let generics = if self.ate_punct('<') {
            extract_angle_group(self).unwrap_or_default()
        } else {
            TokenStream::new()
        };

        let Some(TokenTree::Group(args)) = self.next() else {
            return Err(self.expect("function arguments"));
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
            item: ItemInner {
                attrs,
                ffi_attrs,
                visibility,
                name,
                safe,
                link_name,
                prefix,
            },
            generics,
            arg_names,
            arg_tys,
            ret,
            where_clause,
        })
    }

    pub fn parse_stclc_attr(
        &mut self,
    ) -> Result<(Option<SearchHierarchy>, Option<Literal>), TokenStream> {
        // #[stclc(
        //     library = "amdhip64",
        //     search = [
        //         "{env:ROCM_PATH}/lib",
        //         "{build:ROCM_PATH}/lib",
        //         "/opt/rocm/lib"
        //     ]
        // )]
        //
        // #[stclc(
        //     library = "amdhip64",
        //     search = "{env:ROCM_PATH}/lib"
        // )]
        //
        // search is optional
        // library can be omitted iff search is too:
        //
        // #[stclc("amdhip64")]
        //
        // {env:ENV} inserts the runtime value of environment variable `ENV`
        // {build:ENV} inserts the compile time value of environment variable `ENV`

        if self.is_empty() {
            return Ok((None, None));
        }

        if let Some(library) = self.eat_lit() {
            if !self.is_empty() {
                return Err(self.expect("string literal"));
            }

            return Ok((None, Some(library)));
        }

        let mut link_name = None;

        while !self.is_empty() {
            if self.ate_ident("library") {
                self.expect_punct('=')?;
                let lit = self.eat_lit().ok_or_else(|| self.expect("library name"))?;
                link_name = Some(lit);
            } else if self.ate_ident("search") {
                // self.expect_punct('=')?;
                // let _hierarchy = self.expect_group(Delimiter::Bracket);
                return Err(self.error("search hierarchy is unimplemented"));
            }

            if !(self.ate_punct(',') || self.is_empty()) {
                return Err(self.expect("comma"));
            }
        }

        Ok((None, link_name))
    }

    fn is_static(&self) -> bool {
        let mut n = 0;

        while matches!(self.peek_nth(n), Some(TokenTree::Punct(p)) if p.as_char() == '#') {
            n += 2; // # and attribute group
        }

        if matches!(self.peek_nth(n), Some(TokenTree::Ident(id)) if id == "pub") {
            n += 1;

            if matches!(self.peek_nth(n), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
            {
                n += 1;
            }
        }

        if matches!(self.peek_nth(n), Some(TokenTree::Ident(id)) if id == "unsafe" || id == "safe")
        {
            n += 1;
        }

        matches!(self.peek_nth(n), Some(TokenTree::Ident(id)) if id == "static")
    }
}

type Args = (Box<[Ident]>, Box<[TokenStream]>);

fn extract_args(args: TokenStream) -> Result<Args, TokenStream> {
    let mut arg_names = Vec::new();
    let mut arg_tys = Vec::new();

    let mut current = TokenStream::new();
    let mut angle_depth = 0isize;

    for token in args {
        if let TokenTree::Punct(punct) = &token {
            match punct.as_char() {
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
            }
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

fn extract_arg(arg: TokenStream) -> Result<(Ident, TokenStream), TokenStream> {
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
