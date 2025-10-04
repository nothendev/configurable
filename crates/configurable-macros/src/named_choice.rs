use syn::{Ident, LitStr, Meta, ext::IdentExt};

use super::*;

struct Choice {
    name: LitStr,
    ident: Ident,
}

impl Choice {
    pub fn parse(choice: syn::Variant) -> Self {
        let name = choice
            .attrs
            .iter()
            .find_map(|attr| {
                if let Meta::NameValue(meta) = &attr.meta {
                    if meta.path.is_ident("name") {
                        if let syn::Expr::Lit(syn::ExprLit {
                            lit: syn::Lit::Str(s),
                            ..
                        }) = &meta.value
                        {
                            return Some(s.clone());
                        }
                    }
                };

                None
            })
            .unwrap_or_else(|| LitStr::new(&choice.ident.unraw().to_string(), choice.ident.span()));

        Self {
            name,
            ident: choice.ident,
        }
    }

    pub fn name_arm(&self) -> TokenStream {
        let name = &self.name;
        let ident = &self.ident;

        quote! {
            Self::#ident => #name
        }
    }
}

pub fn named_choice(input: TokenStream) -> TokenStream {
    let input: syn::DeriveInput = syn::parse2(input).unwrap();
    let name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let variants = match input.data {
        syn::Data::Enum(syn::DataEnum { variants, .. }) => variants,
        _ => panic!("NamedChoice can only be derived for enums"),
    }
    .into_iter()
    .map(|variant| Choice::parse(variant))
    .collect::<Vec<_>>();

    let name_arms = variants.iter().map(|choice| choice.name_arm());
    let idents = variants.iter().map(|choice| &choice.ident);

    quote! {
        #[doc(hidden)]
        #[allow(non_upper_case_globals, unused_attributes, unused_qualifications, clippy::absolute_paths)]
        const _: () = {
            impl #impl_generics ::configurable::NamedChoice for #name #ty_generics #where_clause {
                fn name(&self) -> &'static str {
                    match self {
                        #(#name_arms),*
                    }
                }

                fn values() -> &'static [Self] {
                    &[#(Self::#idents),*]
                }
            }
        };
    }
}
