#[cfg(feature = "dynamic-loading")]
use core::sync::atomic::{AtomicUsize, Ordering};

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

#[cfg(feature = "dynamic-loading")]
static MACRO_INVOCAIONS: AtomicUsize = AtomicUsize::new(0);

impl FfiItems {
    pub fn to_tokens(&self) -> TokenStream {
        let mut out = self.attrs.clone();

        #[cfg(feature = "dynamic-loading")]
        let lib_name = {
            let lib_num: usize = MACRO_INVOCAIONS.fetch_add(1, Ordering::Relaxed);
            Ident::new(&format!("__stclc_LIB_{lib_num}"), Span::call_site())
        };

        #[cfg(feature = "dynamic-loading")]
        {
            use briny_proc::{error, try_stream};

            let mut attr = TokenStream::new();
            attr.extend([
                ident("allow", Span::call_site()),
                TokenTree::Group(Group::new(
                    Delimiter::Parenthesis,
                    TokenStream::from(ident("non_upper_case_globals", Span::call_site())),
                )),
            ]);

            out.extend([
                punct('#', Spacing::Alone, None),
                TokenTree::Group(Group::new(Delimiter::Bracket, attr)),
                ident("static", Span::call_site()),
                TokenTree::Ident(lib_name.clone()),
                punct(':', Spacing::Alone, None),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("sync", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("LazyLock", Span::call_site()),
                punct('<', Spacing::Alone, None),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("_libloading", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("Library", Span::call_site()),
                punct('>', Spacing::Alone, None),
                punct('=', Spacing::Alone, None),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("sync", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("LazyLock", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("new", Span::call_site()),
            ]);

            let link_name = TokenTree::Literal(
                try_stream!(
                    self.link_name
                        .as_ref()
                        .ok_or_else(|| error!(Span::call_site(), "requires library name"))
                )
                .clone(),
            );

            let mut closure = TokenStream::new();

            closure.extend([
                punct('|', Spacing::Alone, None),
                punct('|', Spacing::Alone, None),
                ident("unsafe", Span::call_site()),
            ]);

            let mut lib_init = TokenStream::new();

            lib_init.extend([
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("_libloading", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("Library", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("new", Span::call_site()),
                TokenTree::Group(Group::new(Delimiter::Parenthesis, link_name.into())),
                punct('.', Spacing::Alone, None),
                ident("unwrap", Span::call_site()),
                TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenStream::new())),
            ]);

            closure.extend([TokenTree::Group(Group::new(Delimiter::Brace, lib_init))]);

            out.extend([
                TokenTree::Group(Group::new(Delimiter::Parenthesis, closure)),
                punct(';', Spacing::Alone, None),
            ]);
        }

        for item in &self.items {
            out.extend(item.to_tokens(
                self.link_name.as_ref(),
                self.abi.clone(),
                &self.link_attrs,
                self.has_link_name,
                #[cfg(feature = "dynamic-loading")]
                lib_name.clone(),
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
        #[cfg(feature = "dynamic-loading")] lib_name: Ident,
    ) -> TokenStream {
        match self {
            Self::Func(func) => func.to_tokens(
                #[cfg(not(feature = "dynamic-loading"))]
                link_name,
                abi,
                #[cfg(not(feature = "dynamic-loading"))]
                link_attrs,
                #[cfg(not(feature = "dynamic-loading"))]
                has_link_name,
                #[cfg(feature = "dynamic-loading")]
                lib_name,
            ),
            Self::Static(stc) => stc.to_tokens(
                link_name,
                abi,
                link_attrs,
                has_link_name,
                #[cfg(feature = "dynamic-loading")]
                lib_name,
            ),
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
        #[cfg(feature = "dynamic-loading")] lib_name: Ident,
    ) -> TokenStream {
        let mut out = TokenStream::new();

        let mut ffi = TokenStream::new();

        #[cfg(feature = "dynamic-loading")]
        {
            ffi.extend([punct('#', Spacing::Alone, None)]);
            let mut lib_attr = TokenStream::new();
            lib_attr.extend([
                ident("lib_name", Span::call_site()),
                punct('=', Spacing::Alone, None),
            ]);
            lib_attr.extend([TokenTree::Ident(lib_name)]);
            ffi.extend([TokenTree::Group(Group::new(Delimiter::Bracket, lib_attr))]);
        }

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
                TokenTree::Group(Group::new(Delimiter::Parenthesis, link_attr)),
            ]);

            ffi.extend([
                punct('#', Spacing::Alone, None),
                TokenTree::Group(Group::new(Delimiter::Bracket, link_attr_outer)),
            ]);
        }

        ffi.extend(link_attrs.clone());

        ffi.extend([ident("extern", Span::call_site()), TokenTree::Literal(abi)]);

        let mut declaration = TokenStream::new();

        let symbol = self
            .item
            .link_name
            .as_ref()
            .cloned()
            .map(TokenTree::Literal)
            .unwrap_or_else(|| TokenTree::Literal(Literal::string(&self.item.name.to_string())));

        let mut link_attr = TokenStream::new();
        link_attr.extend([
            ident("link_name", Span::call_site()),
            punct('=', Spacing::Alone, None),
            symbol,
        ]);

        declaration.extend([
            punct('#', Spacing::Alone, None),
            TokenTree::Group(Group::new(Delimiter::Bracket, link_attr)),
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

        let is_mut = self.item.prefix.clone().into_iter().any(|token| {
            matches!(
                token,
                TokenTree::Ident(ref id) if id == "mut"
            )
        });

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

        ffi.extend([TokenTree::Group(Group::new(Delimiter::Brace, declaration))]);

        let mut invocation = TokenStream::new();
        invocation.extend([
            punct(':', Spacing::Joint, None),
            punct(':', Spacing::Alone, None),
            ident("stclc", Span::call_site()),
            punct(':', Spacing::Joint, None),
            punct(':', Spacing::Alone, None),
            ident("__data_new", Span::call_site()),
            punct('!', Spacing::Alone, None),
            TokenTree::Group(Group::new(Delimiter::Brace, ffi)),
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
        #[cfg(not(feature = "dynamic-loading"))] link_name: Option<&Literal>,
        abi: Literal,
        #[cfg(not(feature = "dynamic-loading"))] link_attrs: &TokenStream,
        #[cfg(not(feature = "dynamic-loading"))] has_link_name: bool,
        #[cfg(feature = "dynamic-loading")] lib_name: Ident,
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
            // fn $name($($args: $arg_ty),*) $(-> $ret)? {
            //     type __stclc_func = unsafe extern $abi fn($($args: $arg_ty),*) $(-> $ret)?;
            //     static __stclc_SYMBOL: ::stclc::sync::LazyLock<__stclc_func> = ::stclc::sync::LazyLock::new(|| unsafe {
            //         *$lib_name.get::<__stclc_func>($name).unwrap()
            //     });
            //     unsafe {
            //         (*__stclc_SYMBOL)($($arg),*)
            //     }
            // }

            body.extend(self.gen_typ(arg_tys, abi));

            let symbol = self
                .item
                .link_name
                .as_ref()
                .cloned()
                .unwrap_or_else(|| Literal::string(&self.item.name.to_string()));

            let mut attr = TokenStream::new();
            attr.extend([
                ident("allow", Span::call_site()),
                TokenTree::Group(Group::new(
                    Delimiter::Parenthesis,
                    TokenStream::from(ident("non_upper_case_globals", Span::call_site())),
                )),
            ]);

            let mut symbol_decl = TokenStream::new();
            symbol_decl.extend([
                punct('#', Spacing::Alone, None),
                TokenTree::Group(Group::new(Delimiter::Bracket, attr)),
                ident("static", Span::call_site()),
                ident("__stclc_SYMBOL", Span::call_site()),
                punct(':', Spacing::Alone, None),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("sync", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("LazyLock", Span::call_site()),
                punct('<', Spacing::Alone, None),
                ident("__stclc_func", Span::call_site()),
                punct('>', Spacing::Alone, None),
                punct('=', Spacing::Alone, None),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("stclc", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("sync", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("LazyLock", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Alone, None),
                ident("new", Span::call_site()),
            ]);

            let mut closure = TokenStream::new();

            closure.extend([
                punct('|', Spacing::Alone, None),
                punct('|', Spacing::Alone, None),
                ident("unsafe", Span::call_site()),
            ]);

            let mut initializer = TokenStream::new();

            initializer.extend([
                punct('*', Spacing::Alone, None),
                TokenTree::Ident(lib_name),
                punct('.', Spacing::Alone, None),
                ident("get", Span::call_site()),
                punct(':', Spacing::Joint, None),
                punct(':', Spacing::Joint, None),
                punct('<', Spacing::Alone, None),
                ident("__stclc_func", Span::call_site()),
                punct('>', Spacing::Alone, None),
            ]);

            initializer.extend([
                TokenTree::Group(Group::new(
                    Delimiter::Parenthesis,
                    TokenStream::from(TokenTree::Literal(symbol)),
                )),
                punct('.', Spacing::Alone, None),
                ident("unwrap", Span::call_site()),
                TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenStream::new())),
            ]);

            closure.extend([TokenTree::Group(Group::new(Delimiter::Brace, initializer))]);

            symbol_decl.extend([
                TokenTree::Group(Group::new(Delimiter::Parenthesis, closure)),
                punct(';', Spacing::Alone, None),
            ]);

            body.extend(symbol_decl);

            let mut invocation = TokenStream::new();

            let mut dereference = TokenStream::new();
            dereference.extend([
                punct('*', Spacing::Alone, None),
                ident("__stclc_SYMBOL", Span::call_site()),
            ]);

            invocation.extend([
                TokenTree::Group(Group::new(Delimiter::Parenthesis, dereference)),
                TokenTree::Group(Group::new(Delimiter::Parenthesis, arg_names)),
            ]);

            let mut unsafe_block = TokenStream::new();

            unsafe_block.extend([
                ident("unsafe", Span::call_site()),
                TokenTree::Group(Group::new(Delimiter::Brace, invocation)),
            ]);

            body.extend(unsafe_block);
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
                .unwrap_or(TokenTree::Literal(Literal::string(
                    &self.item.name.to_string(),
                )));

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
    fn gen_typ(&self, arg_tys: TokenStream, abi: Literal) -> TokenStream {
        // type __stclc_func = unsafe extern $abi fn($arg_tys) $ret;

        let mut out = TokenStream::new();

        out.extend([
            ident("type", Span::call_site()),
            ident("__stclc_func", Span::call_site()),
            punct('=', Spacing::Alone, None),
            ident("unsafe", Span::call_site()),
            ident("extern", Span::call_site()),
            TokenTree::Literal(abi),
            ident("fn", Span::call_site()),
            TokenTree::Group(Group::new(Delimiter::Parenthesis, arg_tys)),
        ]);

        out.extend(self.ret.clone());

        out.extend([punct(';', Spacing::Alone, None)]);

        out
    }
}

pub struct SearchHierarchy {}
