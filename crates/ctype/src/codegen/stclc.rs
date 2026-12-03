use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, Span, TokenStream, TokenTree},
    tok::{ident, punct},
};

pub struct Func {
    pub attrs: TokenStream,
    pub link_name: Option<Literal>,
    pub visibility: TokenStream,
    pub prefix: TokenStream,
    pub name: Ident,
    pub generics: TokenStream,
    pub args: Group,
    pub ret: TokenStream,
    pub where_clause: TokenStream,
}

impl Func {
    pub fn to_tokens(&self) -> TokenStream {
        let mut out = TokenStream::new();

        {
            out.extend(self.visibility.clone());
            out.extend(self.prefix.clone());
            out.extend([TokenTree::Ident(self.name.clone())]);
            out.extend(self.generics.clone());
            out.extend([TokenTree::Group(self.args.clone())]);
            out.extend(self.ret.clone());
            out.extend(self.where_clause.clone());
        }

        #[cfg(feature = "dynamic-loading")]
        {
            let mut body = TokenStream::new();

            body.extend(self.gen_typ());

            // TODO: generate lazy symbol resolution

            out.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);
        }
        #[cfg(not(feature = "dynamic-loading"))]
        {
            let mut body = TokenStream::new();

            // extern "C" {
            //     #[link_name = $name]
            //     fn __stclc_ffi(...);
            // }

            let mut ffi = TokenStream::new();

            ffi.extend([
                ident("extern", Span::call_site()),
                TokenTree::Literal(briny_proc::_proc_macro2::Literal::string("C")),
            ]);

            let mut declaration = TokenStream::new();

            declaration.extend([
                ident("fn", Span::call_site()),
                ident("__stclc_ffi", Span::call_site()),
            ]);

            declaration.extend(self.generics.clone());
            declaration.extend([TokenTree::Group(self.args.clone())]);
            declaration.extend(self.ret.clone());
            declaration.extend(self.where_clause.clone());
            declaration.extend([punct(';', Spacing::Alone, None)]);

            ffi.extend([TokenTree::Group(Group::new(Delimiter::Brace, declaration))]);

            body.extend(ffi);

            body.extend([ident("unsafe", Span::call_site())]);

            let mut call = TokenStream::new();
            call.extend([ident("__stclc_ffi", Span::call_site())]);
            call.extend([TokenTree::Group(self.args.clone())]);

            body.extend([TokenTree::Group(Group::new(Delimiter::Brace, call))]);

            out.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);
        }

        out
    }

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
        out.extend([TokenTree::Group(self.args.clone())]);
        out.extend(self.ret.clone());

        out.extend([punct(';', Spacing::Alone, None)]);

        out
    }
}
