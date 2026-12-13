use std::fmt;

use proc_macro::TokenStream;
use proc_macro2::{Literal, Span};
use quote::{quote, ToTokens};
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

// TODO: more_derived?
struct ParsedInput(Vec<(Ident, Char)>);

struct Char(String);

impl ToTokens for Char {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        tokens.extend(vec![Literal::character(self.0.chars().next().unwrap())]);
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

    let r = vec![("Tile", "t"), ("Upper", "u"), ("Down", "d")];
    let r = vec![
        Ident::new("Tile", Span::call_site()),
        Ident::new("Upper", Span::call_site()),
        Ident::new("Down", Span::call_site()),
    ];
    let s = vec![
        Char("a".to_string()),
        Char("b".to_string()),
        Char("c".to_string()),
    ];

    let generated = quote! {
        impl From<char> for #enum_name {
            fn from(c: char) -> Self {
                match c {
                    #(
                        #s => Self::#r,
                    )*
                    _ => panic!("invalid input"),
                }
            }
        }

        impl std::fmt::Display for #enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    #(
                        Self::#r => write!(f, "{}", #s)?,
                    )*
                }
                Ok(())
            }
        }
    };
    Ok(generated.into())
}

fn variants(v: &Punctuated<Variant, Comma>) -> Result<ParsedInput, TokenStream> {
    for v in v.iter() {
        variant(v)?;
    }
    Ok(ParsedInput(Vec::new()))
}

fn variant(v: &Variant) -> Result<char, TokenStream> {
    let c = variant_attrs(&v.attrs, &v.ident)?;
    Ok('a')
    //panic!("{:?}", v);
}

fn variant_attrs(a: &Vec<Attribute>, i: &Ident) -> Result<char, TokenStream> {
    //panic!("{:?}", a);
    //error!(&i.span(), "");
    Ok('a')
}
