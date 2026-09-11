use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprLit, Ident, Lit, parse_macro_input, parse_quote,
};

#[proc_macro_attribute]
pub fn gtfs_enum(_attr: TokenStream, input_tokens: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input_tokens as DeriveInput);
    let enum_name = &input.ident;
    let vis = &input.vis;
    let doc_attrs = input
        .attrs
        .into_iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .collect::<Vec<_>>();

    let mut variants_doc_attrs: Vec<Attribute> = vec![];

    let variants = if let Data::Enum(ref data) = input.data {
        &data.variants
    } else {
        panic!("#[gtfs_enum] Can only be used on enums!");
    };

    // Start from -1 because first variant should be 0
    let mut current_dis = -1;
    let mut enum_variants: Vec<(&Ident, i16)> = vec![];
    let mut enum_arms = vec![];
    let mut match_arms = vec![];

    for variant in variants {
        let v_ident = &variant.ident;
        current_dis = if let Some((_tok, ref lit)) = variant.discriminant {
            if let Expr::Lit(ExprLit {
                lit: Lit::Int(number),
                ..
            }) = lit
            {
                number.base10_parse::<i16>().unwrap_or_else(|_| {
                    panic!("{} variants must be i16", v_ident);
                })
            } else {
                panic!("All enum variants of {} should be strings", v_ident);
            }
        } else {
            current_dis + 1
        };
        enum_variants.push((v_ident, current_dis));
        enum_arms.push(quote! {
            #v_ident = #current_dis
        });
        match_arms.push(quote! {
            #current_dis => Ok(#enum_name::#v_ident),
        });
        let doc_str = format!("- {} => {}", v_ident, current_dis);
        variants_doc_attrs.push(parse_quote! {
            #[doc = #doc_str]
        });
    }

    quote! {
        #(#doc_attrs)*
        #(#variants_doc_attrs)*
        #[derive(
            ::core::fmt::Debug,
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::diesel::expression::AsExpression,
            ::diesel::deserialize::FromSqlRow,
            ::utoipa::ToSchema,
            ::serde_repr::Serialize_repr,
            ::serde_repr::Deserialize_repr,
        )]
        #[diesel(sql_type = ::diesel::sql_types::SmallInt)]
        #[repr(i16)]
        #vis enum #enum_name {
            #(#enum_arms),*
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
    }.into()
}
