use quote::{ToTokens, quote_spanned};
use syn::{Field, Fields, Ident, LitStr, Meta, Type, ext::IdentExt, parse2};

use super::*;

struct FieldData {
    name: String,
    range: Option<syn::Expr>,
    default: Option<syn::Expr>,
    tree: bool,
    ty: Type,
    ident: Ident,
}

impl FieldData {
    pub fn parse(field: Field) -> Self {
        let mut range = None;
        let mut default = None;
        let mut tree = false;

        for attr in field.attrs {
            match attr.meta {
                Meta::NameValue(meta) => {
                    if meta.path.is_ident("default") {
                        default = Some(meta.value.clone());
                    }
                }
                Meta::Path(path) => {
                    if path.is_ident("tree") {
                        tree = true;
                    }
                }
                Meta::List(list) => {
                    if list.path.is_ident("range") {
                        range = Some(parse2(list.tokens).expect("parse range content"));
                    } else if list.path.is_ident("default") {
                        default = Some(parse2(list.tokens).expect("parse default content"));
                    }
                }
            }
        }

        Self {
            range,
            default,
            tree,
            name: field.ident.as_ref().unwrap().unraw().to_string(),
            ty: field.ty,
            ident: field.ident.unwrap(),
        }
    }

    fn default(&self) -> TokenStream {
        self.default
            .as_ref()
            .map(|default| default.to_token_stream())
            .unwrap_or_else(|| quote!(::core::default::Default::default()))
    }

    fn range(&self) -> TokenStream {
        self.range
            .as_ref()
            .map(|range| range.to_token_stream())
            .unwrap_or_else(|| quote!(()))
    }

    fn data(&self) -> TokenStream {
        let name = LitStr::new(&self.name, self.ident.span());
        let ty = &self.ty;
        let default = self.default();
        let range = self.range();

        if self.tree {
            quote! {
                <<#ty as ::configurable::Value>::Data as ::configurable::support::Data>::construct(#name, (#default), (#range).into())
            }
        } else {
            quote! {
                 <<::configurable::support::PrimitiveValue<&'a mut #ty> as ::configurable::Value>::Data as ::configurable::support::Data>::construct(
                     #name,
                     (#default),
                     (#range).into()
                 )
            }
        }
    }

    fn accept(&self) -> TokenStream {
        let name = &self.ident;
        let data = self.data();

        if self.tree {
            quote! {
                self.#name.accept_me(&#data, __configurable_visitor);
            }
        } else {
            quote! {
                ::configurable::support::PrimitiveValue(&mut self.#name)
                    .accept_me(
                        &#data,
                        __configurable_visitor
                    );
            }
        }
    }

    fn restore(&self) -> TokenStream {
        let name = &self.ident;
        let data = self.data();

        if self.tree {
            quote! {
                self.#name.restore(&#data);
            }
        } else {
            quote! {
                ::configurable::support::PrimitiveValue(&mut self.#name)
                    .restore(
                        &#data
                    );
            }
        }
    }

    fn ident_with_default(&self) -> TokenStream {
        let name = &self.ident;
        let default = self.default();

        if self.tree {
            let ty = &self.ty;
            quote! {
                #name: ::configurable::support::FromDefault::from_default(#default)
            }
        } else {
            quote! {
                #name: #default
            }
        }
    }
}

pub fn configurable(input: TokenStream) -> TokenStream {
    let input: syn::DeriveInput = syn::parse2(input).unwrap();
    let name = input.ident;
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let fields = match match input.data {
        syn::Data::Struct(syn::DataStruct { fields, .. }) => fields,
        _ => panic!("Configurable can only be derived for structs"),
    } {
        Fields::Named(fields) => fields
            .named
            .into_iter()
            .map(|field| FieldData::parse(field))
            .collect(),
        Fields::Unit => Vec::new(),
        _ => {
            panic!("Configurable can only be derived for structs with named fields or unit structs")
        }
    };

    let accepts = fields.iter().map(|field| field.accept());
    let restores = fields.iter().map(|field| field.restore());
    let defaults = fields.iter().map(|field| field.ident_with_default());

    quote! {
        #[doc(hidden)]
        #[allow(non_upper_case_globals, unused_attributes, unused_qualifications, clippy::absolute_paths)]
        const _: () = {
            use ::configurable::Value as _;
            use ::configurable::Visitor as _;
            use ::configurable::support::Data as _;

            #[automatically_derived]
            impl #impl_generics ::configurable::Value for #name #ty_generics #where_clause {
                type Data = ::configurable::support::ConfigurableData;

                fn accept_me<V: ::configurable::Visitor>(&mut self, __configurable_data: &Self::Data, __configurable_visitor: &mut V) {
                    __configurable_visitor.visit_configurable(__configurable_data.name, self);
                }

                fn restore<'a>(&'a mut self, __configurable_data: &'a Self::Data) {
                    #(#restores)*
                }
            }

            #[automatically_derived]
            impl #impl_generics ::configurable::Configurable for #name #ty_generics #where_clause {
                fn accept_values<'a, V: ::configurable::Visitor>(&'a mut self, __configurable_data: &'a Self::Data, __configurable_visitor: &'a mut V) {
                    #(#accepts)*
                }
            }

            #[automatically_derived]
            impl #impl_generics ::configurable::support::FromDefault<()> for #name #ty_generics #where_clause {
                fn from_default(_: ()) -> Self {
                    Self {
                        #(#defaults),*
                    }
                }
            }
        };
    }
}
