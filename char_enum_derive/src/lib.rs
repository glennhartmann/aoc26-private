use proc_macro::TokenStream;

use quote::quote;

#[proc_macro_derive(HelloMacro)]
pub fn char_enum_derive(input: TokenStream) -> TokenStream {
    // Construct a representation of Rust code as a syntax tree
    // that we can manipulate.
    let ast = syn::parse(input).unwrap();

    // Build the trait implementation.
    impl_char_enum(&ast)
}

fn impl_char_enum(ast: &syn::DeriveInput) -> TokenStream {
    let generated = quote! {};
    generated.into()
}
