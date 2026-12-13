use std::fmt;

use proc_macro::TokenStream;

use proc_macro2::Span;

use syn::{punctuated::Punctuated, token::Comma, Attribute, Data, DeriveInput, Variant};

use quote::quote;

fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    syn::Error::new(*span, message).into_compile_error().into()
}

macro_rules! error {
    ( $s:expr, $m:expr ) => {
        return error($s, $m);
    };
}

#[proc_macro_derive(CharEnum, attributes(char))]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate.
    let ast = syn::parse(input).unwrap();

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
    variants(&enm.variants);

    let generated = quote! {
        enum Test2{}
    };
    generated.into()
}

fn variants(v: &Punctuated<Variant, Comma>) {
    v.iter().for_each(|v| variant(v));
}

fn variant(v: &Variant) {
    variant_attrs(&v.attrs).unwrap();
    panic!("{:?}", v);
}

fn variant_attrs(a: &Vec<Attribute>) -> Result<char, ()> {
    panic!("{:?}", a);
}
