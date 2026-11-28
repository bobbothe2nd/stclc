use std::ops::{BitOr, BitOrAssign};

use briny_proc::_proc_macro2::{Delimiter, Group, Literal, Spacing, Span, TokenStream, TokenTree};
use briny_proc::{
    error,
    tok::{ident, punct},
};

use crate::C_VOID_STR;
use crate::codegen::decl::Decl;

#[derive(Debug, Default, Clone, Copy)]
pub struct Qualifiers {
    pub is_const: bool,
    pub is_volatile: bool,
    pub is_restrict: bool,
}

impl BitOr for Qualifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            is_const: self.is_const || rhs.is_const,
            is_volatile: self.is_volatile || rhs.is_volatile,
            is_restrict: self.is_restrict || rhs.is_restrict,
        }
    }
}

impl BitOrAssign for Qualifiers {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

#[derive(Debug, Clone)]
pub struct CType {
    pub qualifiers: Qualifiers,
    pub data: CTypeData,
}

impl CType {
    pub fn new(qualifiers: Qualifiers, data: CTypeData) -> Self {
        Self { qualifiers, data }
    }

    pub fn apply_qualifiers(mut self, new: Qualifiers) -> Self {
        self.qualifiers |= new;
        self
    }

    pub fn is_void(&self) -> bool {
        matches!(
            &self.data,
            CTypeData::Primitive(ty)
                if ty.as_ref() == C_VOID_STR
        )
    }

    pub fn to_tokens(&self) -> TokenStream {
        match &self.data {
            CTypeData::Primitive(str) => str.parse().unwrap(),

            CTypeData::Pointer(pointee) => {
                let mut out = TokenStream::new();

                if matches!(pointee.data, CTypeData::Function { .. }) {
                    out.extend([
                        punct(':', Spacing::Joint, None),
                        punct(':', Spacing::Alone, None),
                        ident("core", Span::call_site()),
                        punct(':', Spacing::Joint, None),
                        punct(':', Spacing::Alone, None),
                        ident("option", Span::call_site()),
                        punct(':', Spacing::Joint, None),
                        punct(':', Spacing::Alone, None),
                        ident("Option", Span::call_site()),
                        punct('<', Spacing::Alone, None),
                    ]);

                    out.extend(pointee.to_tokens());

                    out.extend([punct('>', Spacing::Alone, None)]);
                } else {
                    out.extend([punct('*', Spacing::Alone, None)]);

                    let _ = (
                        pointee.qualifiers.is_restrict,
                        pointee.qualifiers.is_volatile,
                    );

                    let qualifier = if pointee.qualifiers.is_const {
                        "const"
                    } else {
                        "mut"
                    };
                    out.extend([ident(qualifier, Span::call_site())]);

                    out.extend(pointee.to_tokens());
                }

                out
            }

            CTypeData::Atomic(inner) => {
                #[cfg(not(feature = "c_atomic"))]
                {
                    let _ = inner;
                    error!(Span::call_site(), "Rust atomic types are not ABI safe")
                }

                #[cfg(feature = "c_atomic")]
                match &inner.data {
                    CTypeData::Primitive(name) => match name.as_ref() {
                        "::core::primitive::u8" => "::core::sync::atomic::AtomicU8",
                        "::core::primitive::i8" => "::core::sync::atomic::AtomicI8",
                        "::core::primitive::u16" => "::core::sync::atomic::AtomicU16",
                        "::core::primitive::i16" => "::core::sync::atomic::AtomicI16",
                        "::core::primitive::u32" => "::core::sync::atomic::AtomicU32",
                        "::core::primitive::i32" => "::core::sync::atomic::AtomicI32",
                        "::core::primitive::u64" => "::core::sync::atomic::AtomicU64",
                        "::core::primitive::i64" => "::core::sync::atomic::AtomicI64",
                        "::core::primitive::usize" => "::core::sync::atomic::AtomicUsize",
                        "::core::primitive::isize" => "::core::sync::atomic::AtomicIsize",

                        "::stclc::ffi::c_int" => "::stclc::ffi::atomic::c_atomic_int",
                        "::stclc::ffi::c_uint" => "::stclc::ffi::atomic::c_atomic_uint",
                        "::stclc::ffi::c_short" => "::stclc::ffi::atomic::c_atomic_short",
                        "::stclc::ffi::c_ushort" => "::stclc::ffi::atomic::c_atomic_ushort",
                        "::stclc::ffi::c_long" => "::stclc::ffi::atomic::c_atomic_long",
                        "::stclc::ffi::c_ulong" => "::stclc::ffi::atomic::c_atomic_ulong",
                        "::stclc::ffi::c_longlong" => "::stclc::ffi::atomic::c_atomic_longlong",
                        "::stclc::ffi::c_ulonglong" => "::stclc::ffi::atomic::c_atomic_ulonglong",
                        "::stclc::ffi::c_char" => "::stclc::ffi::atomic::c_atomic_char",
                        "::stclc::ffi::c_uchar" => "::stclc::ffi::atomic::c_atomic_uchar",
                        "::stclc::ffi::c_schar" => "::stclc::ffi::atomic::c_atomic_schar",
                        "::stclc::ffi::c_size_t" => "::stclc::ffi::atomic::c_atomic_size_t",
                        "::stclc::ffi::c_ssize_t" => "::stclc::ffi::atomic::c_atomic_ssize_t",
                        "::stclc::ffi::c_ptrdiff_t" => "::stclc::ffi::atomic::c_atomic_ptrdiff_t",
                        "::stclc::ffi::c_intptr_t" => "::stclc::ffi::atomic::c_atomic_intptr_t",
                        "::stclc::ffi::c_uintptr_t" => "::stclc::ffi::atomic::c_atomic_uintptr_t",

                        _ => return error!(Span::call_site(), "unsupported atomic type"),
                    }
                    .parse()
                    .unwrap(),

                    CTypeData::Pointer(pointee) => {
                        let mut out = TokenStream::new();

                        out.extend([
                            punct(':', Spacing::Joint, None),
                            punct(':', Spacing::Alone, None),
                            ident("core", Span::call_site()),
                            punct(':', Spacing::Joint, None),
                            punct(':', Spacing::Alone, None),
                            ident("sync", Span::call_site()),
                            punct(':', Spacing::Joint, None),
                            punct(':', Spacing::Alone, None),
                            ident("atomic", Span::call_site()),
                            punct(':', Spacing::Joint, None),
                            punct(':', Spacing::Alone, None),
                            ident("AtomicPtr", Span::call_site()),
                            punct('<', Spacing::Alone, None),
                        ]);
                        out.extend(pointee.to_tokens());
                        out.extend([punct('>', Spacing::Alone, None)]);

                        out
                    }

                    _ => error!(Span::call_site(), "unsupported atomic type"),
                }
            }

            CTypeData::Array { data, size } => {
                let mut out = TokenStream::new();

                if size.is_empty() {
                    out.extend([punct('*', Spacing::Alone, None)]);

                    let qualifier = if data.qualifiers.is_const {
                        "const"
                    } else {
                        "mut"
                    };

                    out.extend([ident(qualifier, Span::call_site())]);

                    out.extend(data.to_tokens());

                    out
                } else {
                    out.extend(data.to_tokens());
                    out.extend([punct(';', Spacing::Alone, None)]);
                    out.extend(size.clone());
                    TokenTree::Group(Group::new(Delimiter::Bracket, out)).into()
                }
            }

            CTypeData::Function {
                ret,
                args,
                variadic,
            } => {
                let mut out = TokenStream::new();

                out.extend([
                    ident("unsafe", Span::call_site()),
                    ident("extern", Span::call_site()),
                    TokenTree::Literal(Literal::string("C")),
                    ident("fn", Span::call_site()),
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

                out
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum CTypeData {
    Primitive(Box<str>),

    Pointer(Box<CType>),

    Atomic(Box<CType>),

    Array {
        data: Box<CType>,
        size: TokenStream,
    },

    Function {
        ret: Option<Box<CType>>,
        args: Box<[Decl]>,
        variadic: bool,
    },
}
