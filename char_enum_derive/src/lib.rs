use std::fmt;

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{punctuated::Punctuated, token::Comma, Attribute, Data, DeriveInput, Ident, Variant};

macro_rules! unwrap {
    ( $e:ident ) => {
        let $e = match $e {
            Ok(o) => o,
            Err(e) => return e,
        };
    };
}

fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    syn::Error::new(*span, message).into_compile_error().into()
}

macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return error($s, $m);
    };
}

macro_rules! werror {
    ( $s:expr, $m:expr ) => {
        return Err(error($s, $m));
    };
}

#[proc_macro_derive(CharEnum, attributes(char))]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate.
    let ast = syn::parse(input).unwrap(); // TODO: unwrap

    // Build the trait implementation.
    impl_char_enum(&ast)
}

fn impl_char_enum(ast: &DeriveInput) -> TokenStream {
    let enum_name = &ast.ident;
    let Data::Enum(enm) = &ast.data else {
        error!(
            &enum_name.span(),
            "#[derive(CharEnum)] can only be used on enums."
        );
    };
    let r = variants(&enm.variants);
    unwrap!(r);

    let generated = quote! {
        enum Test2{}
    };
    generated.into()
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
    werror!(&i.span(), "");
}
