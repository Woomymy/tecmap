use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Expr, ExprLit, Lit, Meta, parse_macro_input};

fn extract_document_attributes(attrs: Vec<Attribute>) -> Vec<Attribute> {
    attrs
        .into_iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .collect()
}

fn document_attributes_to_string(attrs: &[Attribute]) -> String {
    attrs
        .iter()
        .filter_map(|attr| {
            if let Meta::NameValue(nv) = &attr.meta
                && let Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) = &nv.value
            {
                return Some(s.value());
            }

            None
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// Implements Utoipa schema, serde repr and FromSql/ToSql functions on an i16 enum
///
/// # Panics
///
/// - If not used on an enum
/// - If a variant is not i16
/// - If a variant name is not a string
#[proc_macro_attribute]
#[allow(clippy::too_many_lines)]
pub fn gtfs_enum(_attr: TokenStream, input_tokens: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input_tokens as DeriveInput);
    let enum_name = &input.ident;
    let vis = &input.vis;
    let doc_attrs = extract_document_attributes(input.attrs);

    let doc_string = document_attributes_to_string(&doc_attrs);

    let variants = if let Data::Enum(ref data) = input.data {
        &data.variants
    } else {
        panic!("#[gtfs_enum] Can only be used on enums!");
    };

    // Start from -1 because first variant should be 0
    let mut current_dis = -1;
    let mut enum_arms = vec![];
    let mut match_arms = vec![];
    let mut v_idents = vec![];
    let mut v_dis = vec![];
    let mut v_docs = vec![];

    for variant in variants {
        let v_ident = &variant.ident;
        current_dis = if let Some((_tok, ref lit)) = variant.discriminant {
            if let Expr::Lit(ExprLit {
                lit: Lit::Int(number),
                ..
            }) = lit
            {
                number.base10_parse::<i16>().unwrap_or_else(|_| {
                    panic!("{v_ident} variants must be i16");
                })
            } else {
                panic!("All enum variants of {v_ident} should be strings");
            }
        } else {
            current_dis + 1
        };

        v_idents.push(v_ident);
        v_dis.push(current_dis);

        let v_doc_attrs = extract_document_attributes(variant.attrs.clone());
        v_docs.push(document_attributes_to_string(&v_doc_attrs));

        enum_arms.push(quote! {
            #v_ident = #current_dis
        });
        match_arms.push(quote! {
            #current_dis => Ok(#enum_name::#v_ident),
        });
    }

    quote! {
        #(#doc_attrs)*
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::diesel::expression::AsExpression,
            ::diesel::deserialize::FromSqlRow,
            ::serde_repr::Serialize_repr,
            ::serde_repr::Deserialize_repr,
            ::tecmap_macros::EnumAsStr
        )]
        #[diesel(sql_type = ::diesel::sql_types::SmallInt)]
        #[repr(i16)]
        #vis enum #enum_name {
            #(#enum_arms),*
        }

        impl ::std::convert::TryFrom<i16> for #enum_name {
            type Error = ::std::string::String;

            fn try_from(value: i16) -> ::std::result::Result<Self, Self::Error> {
                match value {
                    #(#match_arms)*
                    _ => Err(format!("Invalid variant for enum {}: {}", stringify!(enum_name), value))
                }
            }
        }

        impl ::diesel::serialize::ToSql<::diesel::sql_types::SmallInt, ::diesel::pg::Pg> for #enum_name
        where
            i16: ::diesel::serialize::ToSql<::diesel::sql_types::SmallInt, ::diesel::pg::Pg>,
        {
            fn to_sql<'b>(&'b self, out: &mut ::diesel::serialize::Output<'b, '_, ::diesel::pg::Pg>) -> ::diesel::serialize::Result {
                let v = *self as i16;
                <i16 as ::diesel::serialize::ToSql<::diesel::sql_types::SmallInt, ::diesel::pg::Pg>>::to_sql(&v, &mut out.reborrow())
            }
        }

        impl ::diesel::deserialize::FromSql<::diesel::sql_types::SmallInt, ::diesel::pg::Pg> for #enum_name {
            fn from_sql(bytes: <::diesel::pg::Pg as ::diesel::backend::Backend>::RawValue<'_>) -> ::diesel::deserialize::Result<Self> {
                let v = i16::from_sql(bytes)?;
                match v {
                    #(#match_arms)*
                    _ => Err(format!("Invalid variant for enum {}: {}", stringify!(#enum_name), v).into()),
                }
            }
        }

        impl ::utoipa::PartialSchema for #enum_name {
            fn schema() -> ::utoipa::openapi::RefOr<::utoipa::openapi::schema::Schema> {
                use ::utoipa::openapi::*;
                use schema::SchemaType;

                let schema = schema::OneOfBuilder::new()
                    .description(Some(#doc_string))
                    .schema_type(SchemaType::Type(Type::Integer))
                    #(
                    .item(
                        ObjectBuilder::new()
                            .schema_type(SchemaType::Type(Type::Integer))
                            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Int32)))
                            .title(Some(stringify!(#v_idents)))
                            .enum_values(Some(vec![#v_dis]))
                            .description(Some(#v_docs))
                            .build()
                    )
                    )*
                    .build();

                RefOr::T(schema.into())
            }
        }

        impl ::utoipa::ToSchema for #enum_name {
            fn name() -> ::std::borrow::Cow<'static, str> {
                ::std::borrow::Cow::Borrowed(stringify!(#enum_name))
            }
        }
    }.into()
}

/// Implments `EnumAsStr` on an enum
///
/// # Panics
///
/// - Any variant has no discriminator / is not an i16
/// - Any variant name is not a string
#[proc_macro_derive(EnumAsStr)]
pub fn derive_enum_as_str(input_tokens: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input_tokens as DeriveInput);
    let enum_name = &input.ident;

    let variants = if let Data::Enum(ref data) = input.data {
        &data.variants
    } else {
        panic!("#[derive(EnumAsStr)] Can only be used on enums!");
    };

    let mut match_arms = vec![];

    for variant in variants {
        let v_ident = &variant.ident;
        let dis = if let Some((_tok, ref lit)) = variant.discriminant {
            if let Expr::Lit(ExprLit {
                lit: Lit::Int(number),
                ..
            }) = lit
            {
                number.base10_parse::<i16>().unwrap_or_else(|_| {
                    panic!("{v_ident} variants must be i16");
                })
            } else {
                panic!("All enum variants of {v_ident} should be strings");
            }
        } else {
            panic!("All enum variants of {v_ident} should have discriminants");
        };

        match_arms.push(quote! {
            Self::#v_ident => stringify!(#dis)
        });
    }

    quote! {
        impl ::tecmap_common::EnumAsStr for #enum_name {
            fn to_str(self) -> &'static str {
                match self {
                    #(#match_arms),*
                }
            }
        }
    }
    .into()
}
