use std::{fmt, sync::LazyLock};

use proc_macro::TokenStream;
use proc_macro2::{Literal, Span, TokenTree};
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

const ATTRIBUTE_STR: &str = "char";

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
        error!(
            &enum_name.span(),
            format!(
                "length mismatch between variant idents and '{}' attrib literals",
                ATTRIBUTE_STR
            )
        );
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
    // TODO: make sure there's exactly 1 'char' attr
    let char_attrib = None;
    for attrib in attribs {
        let meta = attrib_meta(attrib.meta)?;
        if attrib.style != AttrStyle::Outer {
            // TODO: continue if not 'char' else error? or just continue regardless??
        }
    }

    if char_attrib.is_none() {
        //error!();
    }

    Ok(())
}

fn attrib_meta(meta: Meta) -> Result<Option<Literal>, TokenStream> {
    match meta {
        Meta::List(list) => Ok(meta_list(list)?),
        Meta::Path(path) => {
            meta_non_list(path)?;
            Ok(None)
        }
        Meta::NameValue(name_value) => {
            meta_non_list(name_value.path)?;
            Ok(None)
        }
    }
}

fn meta_list(list: MetaList) -> Result<Option<Literal>, TokenStream> {
    let (is_char_attrib, last_ident) = meta_path(list.path);

    if !is_char_attrib {
        return Ok(None);
    }

    let mut token_count = 0;
    let mut literal = None;
    for token in list.tokens {
        token_count += 1;

        match token {
            TokenTree::Literal(lit) => literal = Some(lit), // TODO: check it's a char
            _ => error!(
                &last_ident.span(),
                format!(
                    "argument to the '{}' attribute must be a literal",
                    ATTRIBUTE_STR
                )
            ),
        }
    }

    if token_count != 1 {
        error!(
            &last_ident.span(),
            format!(
                "expected exactly 1 token in '{}' attribute meta list",
                ATTRIBUTE_STR
            )
        );
    }

    Ok(Some(literal.unwrap()))
}

fn meta_path(path: Path) -> (bool, Ident) {
    let mut last_ident = None;
    for (i, seg) in path.segments.iter().enumerate() {
        if i == path.segments.len() - 1 {
            last_ident = Some(seg.ident.clone());
        }
    }

    let Some(last_ident) = last_ident else {
        panic!("attribute has no idents");
    };

    if last_ident.to_string() == ATTRIBUTE_STR
        || path.leading_colon.is_none()
        || path.segments.len() == 1
    {
        (true, last_ident)
    } else {
        (false, last_ident)
    }
}

fn meta_non_list(path: Path) -> Result<(), TokenStream> {
    static NON_LIST_ERROR: LazyLock<String> = LazyLock::new(|| {
        format!(
            "Attribute '{}' must be 'list' type (eg. \"#[{}('a')]\")",
            ATTRIBUTE_STR, ATTRIBUTE_STR
        )
    });

    let (is_char_attrib, last_ident) = meta_path(path);
    if is_char_attrib {
        error!(&last_ident.span(), &*NON_LIST_ERROR)
    } else {
        Ok(())
    }
}
