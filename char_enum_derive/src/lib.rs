use std::fmt;

use proc_macro::TokenStream;

use proc_macro2::Span;

use syn::{Data, DeriveInput, Error};

use quote::quote;

#[proc_macro_derive(CharEnum)]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate.
    let ast = syn::parse(input).unwrap();

    // Build the trait implementation.
    impl_char_enum(&ast)
}

fn impl_char_enum(ast: &DeriveInput) -> TokenStream {
    panic!("{:?}", ast);
    let name = &ast.ident;
    let Data::Enum(enm) = &ast.data else {
        return error(
            &name.span(),
            "#[derive(CharEnum)] can only be used on enums.",
        );
    };
    let generated = quote! {
        enum Test2{}
    };
    generated.into()
}

fn error(span: &Span, message: impl fmt::Display) -> TokenStream {
    Error::new(*span, message).into_compile_error().into()
}
