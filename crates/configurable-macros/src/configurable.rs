use syn::{ext::IdentExt, parse2, Field, Fields, Ident, Meta, Type};

use super::*;

struct FieldData {
    name: String,
    ranged: Option<syn::Expr>,
    default: Option<syn::Expr>,
    tree: bool,
    choice: Option<syn::Expr>,
    ty: Type
}

impl FieldData {
    pub fn parse(field: Field) -> Self {
        let mut ranged = None;
        let mut default = None;
        let mut tree = false;
        let mut choice = None;

        for attr in field.attrs.iter() {
            match attr.meta {
                Meta::NameValue(meta) => {
                    let Some(ident) = meta.path.get_ident() else {
                        continue;
                    };

                    match ident.to_string().as_str() {
                        "default" => default = meta.value.clone(),
                        "choice" => choice = meta.value.clone(),
                        _ => continue,
                    }
                }
                Meta::Path(path) => {
                    if path.is_ident("tree") {
                        tree = true;
                    }
                }
                Meta::List(list) => {
                    if list.path.is_ident("ranged") {
                        ranged = parse2(list.tokens).expect("parse ranged content");
                    }
                }
                _ => continue,
            }
        }

        Self {
            ranged,
            default,
            tree,
            choice,
            name: field.ident.unwrap().unraw().to_string(),
            ty: field.ty
        }
    }

    fn accept(&self) -> TokenStream {
    }
}

pub fn configurable(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    let name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let fields = match match input.data {
        syn::Data::Struct(syn::DataStruct { fields, .. }) => fields,
        _ => panic!("Configurable can only be derived for structs"),
    } {
        Fields::Named(fields) => fields.named.into_iter().map(|field| FieldData::parse(field)).collect(),
        Fields::Unit => Vec::new(),
        _ => panic!("Configurable can only be derived for structs with named fields or unit structs"),
    };

    let accepts = fields.iter().map(|field| field.accept());
    let restores = fields.iter().map(|field| field.restore());

    quote! {
        impl #impl_generics ::configurable::Configurable for #name #ty_generics #where_clause {
            fn accept<V: ::configurable::Visitor>(&mut self, __configurable_visitor: &mut V) {
                #(#accepts)*
            }

            fn restore(&mut self) {
                #(#restores)*
            }
        }
    }
}
