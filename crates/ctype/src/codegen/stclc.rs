use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, Span, TokenStream, TokenTree},
    tok::{ident, punct},
};

pub struct FfiItems {
    pub abi: Literal,
    pub link_name: Option<Literal>,
    pub link_attrs: TokenStream,
    pub attrs: TokenStream,
    pub has_link_name: bool,
    pub items: Box<[FfiItem]>,
}

impl FfiItems {
    pub fn to_tokens(&self) -> TokenStream {
        let mut out = self.attrs.clone();

        for item in &self.items {
            out.extend(item.to_tokens(
                self.link_name.as_ref(),
                self.abi.clone(),
                &self.link_attrs,
                self.has_link_name,
            ));
        }

        out
    }
}

pub struct ItemInner {
    pub attrs: TokenStream,
    pub ffi_attrs: TokenStream,
    pub visibility: TokenStream,
    pub name: Ident,
    pub safe: Option<Ident>,
    pub link_name: Option<Literal>,
    pub prefix: TokenStream,
}

pub enum FfiItem {
    Static(Static),
    Func(Func),
}

impl FfiItem {
    pub fn to_tokens(
        &self,
        link_name: Option<&Literal>,
        abi: Literal,
        link_attrs: &TokenStream,
        has_link_name: bool,
    ) -> TokenStream {
        match self {
            Self::Func(func) => func.to_tokens(link_name, abi, link_attrs, has_link_name),
            Self::Static(stc) => stc.to_tokens(link_name, abi, link_attrs, has_link_name),
        }
    }
}

pub struct Static {
    pub item: ItemInner,
    pub ty: TokenStream,
}

impl Static {
    pub fn to_tokens(
        &self,
        link_name: Option<&Literal>,
        abi: Literal,
        link_attrs: &TokenStream,
        has_link_name: bool,
    ) -> TokenStream {
        let mut out = TokenStream::new();

        let mut ffi = TokenStream::new();

        if !has_link_name {
            let mut link_attr = TokenStream::new();
            link_attr.extend([
                ident("name", Span::call_site()),
                punct('=', Spacing::Alone, None),
            ]);
            link_attr.extend(link_name.map(|lit| TokenTree::Literal(lit.clone())));

            let mut link_attr_outer = TokenStream::new();
            link_attr_outer.extend([
                ident("link", Span::call_site()),
                TokenTree::Group(Group::new(
                    Delimiter::Parenthesis,
                    link_attr,
                )),
            ]);

            ffi.extend([
                punct('#', Spacing::Alone, None),
                TokenTree::Group(Group::new(
                    Delimiter::Bracket,
                    link_attr_outer,
                )),
            ]);
        }

        ffi.extend(link_attrs.clone());

        ffi.extend([
            ident("extern", Span::call_site()),
            TokenTree::Literal(abi),
        ]);

        let mut declaration = TokenStream::new();

        let symbol = self
            .item
            .link_name
            .as_ref()
            .cloned()
            .map(TokenTree::Literal)
            .unwrap_or_else(|| {
                TokenTree::Literal(Literal::string(
                    &self.item.name.to_string(),
                ))
            });

        let mut link_attr = TokenStream::new();
        link_attr.extend([
            ident("link_name", Span::call_site()),
            punct('=', Spacing::Alone, None),
            symbol,
        ]);

        declaration.extend([
            punct('#', Spacing::Alone, None),
            TokenTree::Group(Group::new(
                Delimiter::Bracket,
                link_attr,
            )),
        ]);

        declaration.extend(self.item.ffi_attrs.clone());
        declaration.extend(self.item.attrs.clone());
        declaration.extend(self.item.visibility.clone());

        declaration.extend([
            ident("static", Span::call_site()),
            TokenTree::Ident(self.item.name.clone()),
            punct(':', Spacing::Alone, None),
        ]);

        declaration.extend(self.ty.clone());
        declaration.extend([punct(';', Spacing::Alone, None)]);

        let is_mut = self.item.prefix.clone().into_iter().any(
            |token| matches!(
                token,
                TokenTree::Ident(ref id) if id == "mut"
            ),
        );

        if is_mut {
            declaration.extend([
                punct('&', Spacing::Alone, None),
                ident("mut", Span::call_site()),
            ]);
        }

        declaration.extend([punct(';', Spacing::Alone, None)]);

        if let Some(safe) = &self.item.safe {
            declaration.extend([
                punct('^', Spacing::Alone, None),
                TokenTree::Ident(safe.clone()),
            ]);
        }

        declaration.extend([punct(';', Spacing::Alone, None)]);

        // eprintln!("parsed safe: {:?}", safe);
        eprintln!("item safe: {:?}", self.item.safe);
        eprintln!("generated declaration: {}", declaration);

        ffi.extend([
            TokenTree::Group(Group::new(
                Delimiter::Brace,
                declaration,
            )),
        ]);

        let mut invocation = TokenStream::new();
        invocation.extend([
            punct(':', Spacing::Joint, None),
            punct(':', Spacing::Alone, None),
            ident("stclc", Span::call_site()),
            punct(':', Spacing::Joint, None),
            punct(':', Spacing::Alone, None),
            ident("__data_new", Span::call_site()),
            punct('!', Spacing::Alone, None),
            TokenTree::Group(Group::new(
                Delimiter::Brace,
                ffi,
            )),
        ]);

        out.extend(invocation);
        out
    }
}

pub struct Func {
    pub item: ItemInner,
    pub generics: TokenStream,
    pub arg_names: Box<[Ident]>,
    pub arg_tys: Box<[TokenStream]>,
    pub ret: TokenStream,
    pub where_clause: TokenStream,
}

impl Func {
    pub fn to_tokens(
        &self,
        link_name: Option<&Literal>,
        abi: Literal,
        link_attrs: &TokenStream,
        has_link_name: bool,
    ) -> TokenStream {
        let mut out = TokenStream::new();

        let mut param = TokenStream::new();
        param.extend([
            ident("allow", Span::call_site()),
            TokenTree::Group(Group::new(
                Delimiter::Parenthesis,
                TokenStream::from(ident("non_snake_case", Span::call_site())),
            )),
        ]);
        out.extend([
            punct('#', Spacing::Alone, None),
            TokenTree::Group(Group::new(Delimiter::Bracket, param)),
        ]);

        let mut args = TokenStream::new();
        let mut arg_tys = TokenStream::new();
        let mut arg_names = TokenStream::new();

        for (name, ty) in self.arg_names.iter().zip(&self.arg_tys) {
            args.extend([
                TokenTree::Ident(name.clone()),
                punct(':', Spacing::Alone, None),
            ]);
            args.extend(ty.clone());
            args.extend([punct(',', Spacing::Alone, None)]);

            arg_tys.extend(ty.clone());
            arg_tys.extend([punct(',', Spacing::Alone, None)]);

            arg_names.extend([
                TokenTree::Ident(name.clone()),
                punct(',', Spacing::Alone, None),
            ]);
        }

        out.extend(self.item.attrs.clone());
        out.extend(self.item.visibility.clone());
        out.extend(self.item.prefix.clone());
        out.extend([TokenTree::Ident(self.item.name.clone())]);
        out.extend(self.generics.clone());
        out.extend([TokenTree::Group(Group::new(
            Delimiter::Parenthesis,
            args.clone(),
        ))]);
        out.extend(self.ret.clone());
        out.extend(self.where_clause.clone());

        let mut body = TokenStream::new();

        #[cfg(feature = "dynamic-loading")]
        {
            body.extend(self.gen_typ(arg_tys));

            // TODO: generate lazy symbol resolution
        }
        #[cfg(not(feature = "dynamic-loading"))]
        {
            // fn $name($($args: $arg_ty),*) $(-> $ret)? {
            //     $(#[link(name = $link_name)])?
            //     unsafe extern $abi {
            //         #[link_name = $name]
            //         fn __stclc_ffi($($args: $arg_ty),*);
            //     }
            //
            //     __stclc_ffi($($args),*)
            // }

            let _ = arg_tys;

            let mut ffi = TokenStream::new();

            if !has_link_name {
                let mut link_attr = TokenStream::new();
                link_attr.extend([
                    ident("name", Span::call_site()),
                    punct('=', Spacing::Alone, None),
                ]);
                link_attr.extend(link_name.map(|lit| TokenTree::Literal(lit.clone())));
                let link_attr_inner =
                    TokenTree::Group(Group::new(Delimiter::Parenthesis, link_attr));
                let mut link_attr_outer = TokenStream::new();
                link_attr_outer.extend([ident("link", Span::call_site()), link_attr_inner]);
                let link_attr = TokenTree::Group(Group::new(Delimiter::Bracket, link_attr_outer));
                ffi.extend([punct('#', Spacing::Alone, None), link_attr]);
            }

            ffi.extend(link_attrs.clone());

            ffi.extend([
                ident("unsafe", Span::call_site()),
                ident("extern", Span::call_site()),
                TokenTree::Literal(abi),
            ]);

            let mut declaration = TokenStream::new();

            let link_name = self
                .item
                .link_name
                .as_ref()
                .cloned()
                .map(TokenTree::Literal)
                .unwrap_or(TokenTree::Literal(Literal::string(&self.item.name.to_string())));

            let mut link_attr = TokenStream::new();
            link_attr.extend([
                ident("link_name", Span::call_site()),
                punct('=', Spacing::Alone, None),
                link_name,
            ]);

            declaration.extend([
                punct('#', Spacing::Alone, None),
                TokenTree::Group(Group::new(Delimiter::Bracket, link_attr)),
            ]);

            declaration.extend(self.item.ffi_attrs.clone());

            if let Some(safe) = &self.item.safe {
                declaration.extend([safe.clone()]);
            }

            declaration.extend([
                ident("fn", Span::call_site()),
                ident("__stclc_ffi", Span::call_site()),
            ]);

            declaration.extend(self.generics.clone());
            declaration.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, args))]);
            declaration.extend(self.ret.clone());
            declaration.extend(self.where_clause.clone());
            declaration.extend([punct(';', Spacing::Alone, None)]);

            ffi.extend([TokenTree::Group(Group::new(Delimiter::Brace, declaration))]);

            body.extend(ffi);

            let mut call = TokenStream::new();
            call.extend([ident("__stclc_ffi", Span::call_site())]);
            call.extend([TokenTree::Group(Group::new(
                Delimiter::Parenthesis,
                arg_names,
            ))]);

            if self.item.safe.is_some() {
                body.extend(call);
            } else {
                body.extend([ident("unsafe", Span::call_site())]);
                body.extend([TokenTree::Group(Group::new(Delimiter::Brace, call))]);
            }
        }

        out.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);

        out
    }

    #[cfg(feature = "dynamic-loading")]
    fn gen_typ(&self, arg_tys: TokenStream) -> TokenStream {
        let mut out = TokenStream::new();

        out.extend([
            ident("type", Span::call_site()),
            ident("F", Span::call_site()),
        ]);
        out.extend(self.generics.clone());
        out.extend([punct('=', Spacing::Alone, None)]);

        out.extend(self.item.prefix.clone());
        out.extend([TokenTree::Ident(self.item.name.clone())]);
        out.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, arg_tys))]);
        out.extend(self.ret.clone());

        out.extend([punct(';', Spacing::Alone, None)]);

        out
    }
}

pub struct SearchHierarchy {}
