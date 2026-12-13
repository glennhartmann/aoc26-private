use std::fmt;

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{punctuated::Punctuated, token::Comma, Attribute, Data, DeriveInput, Ident, Variant};

fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    syn::Error::new(*span, message).into_compile_error().into()
}

macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m))
    };
}

#[proc_macro_derive(CharEnum, attributes(char))]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate.
    let ast = match syn::parse(input) {
        Ok(ast) => ast,
        Err(e) => return e.into_compile_error().into(),
    };

    // Build the trait implementation.
    match impl_char_enum(&ast) {
        Ok(ts) => ts,
        Err(ts) => ts,
    }
}

fn impl_char_enum(ast: &DeriveInput) -> Result<TokenStream, TokenStream> {
    const NON_ENUM_ERROR: &str = "#[derive(CharEnum)] can only be used on enums.";

    let enum_name = &ast.ident;
    let enm = match &ast.data {
        Data::Enum(enm) => enm,
        Data::Union(u) => error!(&u.union_token.span, NON_ENUM_ERROR),
        Data::Struct(s) => error!(&s.struct_token.span, NON_ENUM_ERROR),
    };
    let r = variants(&enm.variants)?;

    let generated = quote! {
        enum Test2{}
    };
    Ok(generated.into())
}

fn variants(v: &Punctuated<Variant, Comma>) -> Result<(), TokenStream> {
    for v in v.iter() {
        variant(v)?;
    }
    Ok(())
}

fn variant(v: &Variant) -> Result<char, TokenStream> {
    let c = variant_attrs(&v.attrs, &v.ident)?;
    panic!("{:?}", v);
}

fn variant_attrs(a: &Vec<Attribute>, i: &Ident) -> Result<char, TokenStream> {
    panic!("{:?}", a);
    error!(&i.span(), "");
}
