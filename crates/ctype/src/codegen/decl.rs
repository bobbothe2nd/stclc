use crate::codegen::types::{CType, CTypeData};
use briny_proc::{
    _proc_macro2::{Delimiter, Group, Ident, Literal, Spacing, Span, TokenStream, TokenTree},
    error,
    tok::{ident, punct},
};

#[derive(Debug, Clone)]
pub struct Decl {
    pub ident: Option<Ident>,
    pub ctype: CType,
}

impl Decl {
    pub(super) fn fmt_arg(&self) -> TokenStream {
        let mut out = TokenStream::new();

        if let Some(ident) = &self.ident {
            out.extend([
                TokenTree::Ident(ident.clone()),
                punct(':', Spacing::Alone, None),
            ]);
        }

        out.extend(self.ctype.to_tokens());

        out
    }

    pub fn to_tokens(&self) -> TokenStream {
        let Some(name) = &self.ident else {
            return error!(Span::call_site(), "expected declarator identifier");
        };

        let mut out = TokenStream::new();

        if let CTypeData::Function {
            ret,
            args,
            variadic,
        } = &self.ctype.data
        {
            out.extend([
                ident("pub", Span::call_site()),
                ident("unsafe", Span::call_site()),
                ident("extern", Span::call_site()),
                TokenTree::Literal(Literal::string("C")),
                ident("fn", Span::call_site()),
                TokenTree::Ident(name.clone()),
            ]);

            let mut params = TokenStream::new();

            for (i, arg) in args.iter().enumerate() {
                if i != 0 {
                    params.extend([punct(',', Spacing::Alone, None)]);
                }

                params.extend(arg.fmt_arg());
            }

            if *variadic {
                if !args.is_empty() {
                    params.extend([punct(',', Spacing::Alone, None)]);
                }

                params.extend([
                    punct('.', Spacing::Joint, None),
                    punct('.', Spacing::Joint, None),
                    punct('.', Spacing::Alone, None),
                ]);
            }

            let mut group = Group::new(Delimiter::Parenthesis, params);
            group.set_span(Span::call_site());
            out.extend([TokenTree::Group(group)]);

            if let Some(ret) = ret {
                out.extend([
                    punct('-', Spacing::Joint, None),
                    punct('>', Spacing::Alone, None),
                ]);
                out.extend(ret.to_tokens());
            }
        } else {
            out.extend([
                ident("pub", Span::call_site()),
                ident("static", Span::call_site()),
                ident("mut", Span::call_site()),
                TokenTree::Ident(name.clone()),
                punct(':', Spacing::Alone, None),
            ]);
            out.extend(self.ctype.to_tokens());
        }

        out.extend([punct(';', Spacing::Alone, None)]);
        out
    }
}
