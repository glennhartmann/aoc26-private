use std::fmt;

use proc_macro::TokenStream;
use proc_macro2::{Literal, Span};
use quote::quote;
use syn::{
    punctuated::Punctuated, token::Comma, AttrStyle, Attribute, Data, DeriveInput, Ident, Meta,
    MetaList, Path, Variant,
};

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

struct ParsedVariants(Vec<Ident>, Vec<Literal>);
struct ParsedVariant(Ident, Literal);

fn impl_char_enum(ast: &DeriveInput) -> Result<TokenStream, TokenStream> {
    const NON_ENUM_ERROR: &str = "#[derive(CharEnum)] can only be used on enums.";

    let enum_name = &ast.ident;
    let enm = match &ast.data {
        Data::Enum(enm) => enm,
        Data::Union(u) => error!(&u.union_token.span, NON_ENUM_ERROR),
        Data::Struct(s) => error!(&s.struct_token.span, NON_ENUM_ERROR),
    };
    let ParsedVariants(idents, literals) = variants(&enm.variants)?;
    if idents.len() != literals.len() {
        // error
    }
    if idents.is_empty() {
        return Ok(TokenStream::new());
    }

    let generated = quote! {
        impl From<char> for #enum_name {
            fn from(c: char) -> Self {
                match c {
                    #(
                        #literals => Self::#idents,
                    )*
                    _ => panic!("invalid input"),
                }
            }
        }

        impl std::fmt::Display for #enum_name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    #(
                        Self::#idents => write!(f, "{}", #literals)?,
                    )*
                }
                Ok(())
            }
        }
    };
    Ok(generated.into())
}

fn variants(v: &Punctuated<Variant, Comma>) -> Result<ParsedVariants, TokenStream> {
    let (mut idents, mut literals) = (Vec::new(), Vec::new());
    for v in v.iter() {
        let ParsedVariant(ident, literal) = variant(v)?;
        idents.push(ident);
        literals.push(literal);
    }
    Ok(ParsedVariants(idents, literals))
}

fn variant(v: &Variant) -> Result<ParsedVariant, TokenStream> {
    Ok(ParsedVariant(v.ident.clone(), variant_attrs(&v.attrs)?))
}

fn variant_attrs(attribs: &Vec<Attribute>) -> Result<Literal, TokenStream> {
    let char_attrib = None;
    for attrib in attribs {
        let meta = attrib_meta(attrib.meta);
        if attrib.style != AttrStyle::Outer {
            // TODO: continue if not 'char' else error
        }
    }
    panic!("{:?}", attribs);
    //error!(&i.span(), "");
    //Ok('a')
}

fn attrib_meta(meta: Meta) {
    match meta {
        Meta::List(list) => meta_list(list),
        Meta::Path(path) => if meta_path(path) == "char" {},
        Meta::NameValue(name_value) => if meta_path(name_value.path) == "char" {},
    }
}

fn meta_list(list: MetaList) {}

fn meta_path(path: Path) {}
