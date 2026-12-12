use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, Span, TokenStream, TokenTree},
    tok::{ident, punct},
};

pub struct Funcs {
    pub abi: Literal,
    pub link_name: Option<Literal>,
    pub attrs: TokenStream,
    pub funcs: Box<[Func]>,
}

impl Funcs {
    pub fn to_tokens(&self) -> TokenStream {
        let mut out = self.attrs.clone();

        for func in &self.funcs {
            out.extend(func.to_tokens(self.link_name.as_ref(), self.abi.clone()));
        }

        out
    }
}

pub struct Func {
    pub attrs: TokenStream,
    pub ffi_attrs: TokenStream,
    pub safe: Option<Ident>,
    pub link_name: Option<Literal>,
    pub visibility: TokenStream,
    pub prefix: TokenStream,
    pub name: Ident,
    pub generics: TokenStream,
    pub arg_names: Box<[Ident]>,
    pub arg_tys: Box<[TokenStream]>,
    pub ret: TokenStream,
    pub where_clause: TokenStream,
}

impl Func {
    pub fn to_tokens(&self, link_name: Option<&Literal>, abi: Literal) -> TokenStream {
        let mut out = TokenStream::new();

        let mut args = TokenStream::new();
        let mut arg_names = TokenStream::new();

        for (name, ty) in self.arg_names.iter().zip(&self.arg_tys) {
            args.extend([TokenTree::Ident(name.clone()), punct(':', Spacing::Alone, None)]);
            args.extend(ty.clone());
            args.extend([punct(',', Spacing::Alone, None)]);

            arg_names.extend([TokenTree::Ident(name.clone()), punct(',', Spacing::Alone, None)]);
        }

        {
            out.extend(self.attrs.clone());
            out.extend(self.visibility.clone());
            out.extend(self.prefix.clone());
            out.extend([TokenTree::Ident(self.name.clone())]);
            out.extend(self.generics.clone());
            out.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, args.clone()))]);
            out.extend(self.ret.clone());
            out.extend(self.where_clause.clone());
        }

        #[cfg(feature = "dynamic-loading")]
        {
            let _ = link_name;

            let mut body = TokenStream::new();

            body.extend(self.gen_typ());

            // TODO: generate lazy symbol resolution

            out.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);
        }
        #[cfg(not(feature = "dynamic-loading"))]
        {
            let mut body = TokenStream::new();

            // fn $name($($args: $arg_ty),*) $(-> $ret)? {
            //     $(#[link(name = $link_name)])?
            //     extern $abi {
            //         #[link_name = $name]
            //         fn __stclc_ffi($($args: $arg_ty),*);
            //     }
            //
            //     __stclc_ffi($($args),*)
            // }

            let mut ffi = TokenStream::new();

            ffi.extend(link_name.map(|lit| TokenTree::Literal(lit.clone())));

            ffi.extend([ident("extern", Span::call_site()), TokenTree::Literal(abi)]);

            let mut declaration = TokenStream::new();

            let link_name = self
                .link_name
                .as_ref()
                .cloned()
                .map(TokenTree::Literal)
                .unwrap_or(TokenTree::Literal(Literal::string(&self.name.to_string())));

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

            declaration.extend(self.ffi_attrs.clone());

            if let Some(safe) = &self.safe {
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

            body.extend([ident("unsafe", Span::call_site())]);

            let mut call = TokenStream::new();
            call.extend([ident("__stclc_ffi", Span::call_site())]);
            call.extend([TokenTree::Group(Group::new(Delimiter::Parenthesis, arg_names))]);

            body.extend([TokenTree::Group(Group::new(Delimiter::Brace, call))]);

            out.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);
        }

        out
    }

    #[cfg(feature = "dynamic-loading")]
    fn gen_typ(&self) -> TokenStream {
        let mut out = TokenStream::new();

        out.extend([
            ident("type", Span::call_site()),
            ident("F", Span::call_site()),
        ]);
        out.extend(self.generics.clone());
        out.extend([punct('=', Spacing::Alone, None)]);

        out.extend(self.prefix.clone());
        out.extend([TokenTree::Ident(self.name.clone())]);
        out.extend([TokenTree::Group(self.arg_tys.clone())]);
        out.extend(self.ret.clone());

        out.extend([punct(';', Spacing::Alone, None)]);

        out
    }
}
