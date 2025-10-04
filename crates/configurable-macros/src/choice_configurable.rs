// I want the user to believe they're just using an enum,
// buuut I also need switching between choices to not reset the configs on the choice being
// switched from.
//
// This means that, I basically do this:
// #[choice_configurable]
// enum MyChoice {
//  A(A),
//  B(B)
// }
// =>
// #[derive(NamedChoice)]
// enum MyChoice__Choice {
//  A,
//  B
// }
// enum MyChoice__Ref {
//  A(&A),
//  B(&B)
// }
// enum MyChoice__Mut {
//  A(&mut A),
//  B(&mut B)
// }
// struct MyChoice {
//  __configurable_choice: MyChoice__Choice,
//  A: A,
//  B: B
// }
//
// impl ChoiceConfigurable for MyChoice {
//  type Choice = MyChoice__Choice;
//  type Ref = MyChoice__Ref;
//  type Mut = MyChoice__Mut;
//
//  fn choice(&self) -> Self::Choice {
//      self.__configurable_choice
//  }
//  fn set_choice(&mut self, choice: Self::Choice) {
//      self.__configurable_choice = choice;
//  }
//  fn current(&self) -> Self::Ref {
//      match self.__configurable_choice {
//          MyChoice__Choice::A(a) => MyChoice__Ref::A(&self.A),
//          MyChoice__Choice::B(b) => MyChoice__Ref::B(&self.B),
//      }
//  }
//  fn current_mut(&mut self) -> Self::Mut {
//      match self.__configurable_choice {
//          MyChoice__Choice::A => MyChoice__Mut::A(&mut self.A),
//          MyChoice__Choice::B => MyChoice__Mut::B(&mut self.B),
//      }
//  }
// }
use super::*;
use proc_macro2::Ident;
use quote::format_ident;
use syn::{
    Fields, Generics, ItemEnum, Lifetime, LitStr, Meta, Variant, Visibility, ext::IdentExt,
    parse_quote, punctuated::Punctuated, token::Comma,
};

fn make_current_generics(generics: &Generics) -> Generics {
    let lifetime: Lifetime = parse_quote!('__configurable);
    let mut generics = generics.clone();
    let predicates = generics
            .params
            .iter()
            .map(|param| -> syn::WherePredicate { parse_quote!(#param : #lifetime) }).collect::<Vec<_>>();
    generics.make_where_clause().predicates.extend(
        predicates,
    );
    generics.params.push(parse_quote!(#lifetime));
    generics
}

fn make_current_enum(
    name: &Ident,
    variants: &Punctuated<Variant, Comma>,
    generics: &Generics,
    vis: Visibility,
    mutable: bool,
) -> TokenStream {
    let lifetime: Lifetime = parse_quote!('__configurable);
    let qualifier = if mutable {
        quote!(&'__configurable mut)
    } else {
        quote!(&'__configurable)
    };

    let variants = variants.iter().map(|variant| {
        let ident = &variant.ident;
        match &variant.fields {
            Fields::Unnamed(unnamed) => {
                let ty = &unnamed.unnamed[0].ty;
                quote!(#ident ( #qualifier #ty ) )
            }
            Fields::Unit => quote!(#ident),
            _ => panic!("Only unnamed or unit enum variants are supported"),
        }
    });

    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #vis enum #name #generics {
            #(#variants),*
        }
    }
}

pub fn choice_configurable(input: TokenStream, attrs: TokenStream) -> TokenStream {
    let input: ItemEnum = syn::parse2(input).unwrap();
    let generics = input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let ident = input.ident;
    let vis = input.vis;
    let choice_name = format_ident!("{}__Choice", ident);
    let ref_name = format_ident!("{}__Ref", ident);
    let mut_name = format_ident!("{}__Mut", ident);
    let configurable_choice = format_ident!("__configurable_choice");

    let default = if attrs.is_empty() {
        quote!(::core::default::Default::default())
    } else {
        quote!(#choice_name :: #attrs)
    };

    let mut derives = TokenStream::new();

    if cfg!(feature = "serde") {
        derives.extend(quote! {
            serde::Serialize, serde::Deserialize
        });
    }

    if cfg!(feature = "rkyv") {
        derives.extend(quote! {
            rkyv::Archive, rkyv::Serialize, rkyv::Deserialize
        });
    }

    let choices = input.variants.iter().map(|variant| variant.ident.clone());
    let choice = quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, #derives)]
        #vis enum #choice_name {
            #(#choices),*
        }
    };
    let derive_named_choice = crate::named_choice::named_choice(choice.clone());

    let current_generics = make_current_generics(&generics);
    let my_ref = make_current_enum(&ref_name, &input.variants, &current_generics, vis.clone(), false);
    let my_mut = make_current_enum(&mut_name, &input.variants, &current_generics, vis.clone(), true);

    let st_fields = input.variants.iter().map(|variant| {
        let ident = &variant.ident;
        match &variant.fields {
            Fields::Unnamed(unnamed) => {
                let ty = &unnamed.unnamed[0].ty;
                quote!(#ident : #ty)
            }
            Fields::Unit => return quote!(#ident : ()),
            _ => panic!("Only unnamed structs are supported"),
        }
    });

    let st_attrs = input.attrs;

    let st = quote! {
        #(#st_attrs)*
        #vis struct #ident #generics {
            #configurable_choice: #choice_name,
            #(#st_fields),*
        }
    };

    let accept_values_arms = input.variants.iter().map(|variant| {
        let ident = &variant.ident;

        match &variant.fields {
            Fields::Unnamed(unnamed) => {
                let is_primitive = unnamed.unnamed[0].attrs.iter().any(|a| {
                    if let Meta::List(list) = &a.meta {
                        list.path.is_ident("choice_configurable") && syn::parse2::<Ident>(list.tokens.clone()).expect("tokens").to_string() == "primitive"
                    } else {
                        false
                    }
                });
                let ident_s = ident.unraw().to_string();
                let name = LitStr::new(ident_s.as_str(), ident.span());
                let accept = if is_primitive {
                    let ty = &unnamed.unnamed[0].ty;
                    let data = quote!( 
                        <<::configurable::support::PrimitiveValue<&'a mut #ty> as ::configurable::Value>::Data as ::configurable::support::Data>::construct(
                            #name,
                            ::core::default::Default::default(),
                            ()
                        )
                    );
                    quote!(::configurable::support::PrimitiveValue(&mut #ident).accept_me(&#data, __configurable_visitor))
                } else { quote!(#ident .accept_me(&::configurable::support::Data::construct(#name, (), ()), __configurable_visitor)) };
                quote!(#choice_name :: #ident (#ident) => #accept)
            }
            Fields::Unit => quote!(#choice_name :: #ident => {}),
            _ => panic!("Only unnamed or unit enum variants are supported"),
        }
    });

    let current_arms = input.variants.iter().map(|variant| {
        let ident = &variant.ident;

        match &variant.fields {
            Fields::Unnamed(unnamed) => {
                let ty = &unnamed.unnamed[0].ty;
                quote!(#choice_name :: #ident (#ident) => #ref_name :: #ident (&self.#ident))
            }
            Fields::Unit => quote!(#choice_name :: #ident => #mut_name :: #ident),
            _ => panic!("Only unnamed or unit enum variants are supported"),
        }
    });

    let current_mut_arms = input.variants.iter().map(|variant| {
        let ident = &variant.ident;

        match &variant.fields {
            Fields::Unnamed(unnamed) => {
                let ty = &unnamed.unnamed[0].ty;
                quote!(#choice_name :: #ident (#ident) => #mut_name :: #ident (&mut self.#ident))
            }
            Fields::Unit => quote!(#choice_name :: #ident => #mut_name :: #ident),
            _ => panic!("Only unnamed or unit enum variants are supported"),
        }
    });

    let imp = quote! {
        #[doc(hidden)]
        #[allow(non_upper_case_globals, unused_attributes, unused_qualifications, clippy::absolute_paths)]
        const _: () = {
            impl #impl_generics ::configurable::Value for #ident #ty_generics #where_clause {
                type Data = ::configurable::support::ConfigurableData;

                fn restore<'a>(&'a mut self, __configurable_data: &'a Self::Data) {
                    self.__configurable_choice = #default;
                }

                fn accept_me<V: ::configurable::Visitor>(&mut self, __configurable_data: &Self::Data, __configurable_visitor: &mut V) {
                    __configurable_visitor.visit_choice_configurable(__configurable_data.name, __configurable_data.default, &mut self.__configurable_choice);
                }
            }

            impl #impl_generics ::configurable::Configurable for #ident #ty_generics #where_clause {
                fn accept_values<'a, V: ::configurable::Visitor>(&'a mut self, __configurable_data: &'a Self::Data, __configurable_visitor: &'a mut V) {
                    match self.__configurable_choice {
                        #(#accept_values_arms),*
                    }
                }
            }

            impl #impl_generics ::configurable::ChoiceConfigurable for #ident #ty_generics #where_clause {
                type Choice = #choice_name;
                type Ref<'__configurable> = #ref_name #current_generics;
                type Mut<'__configurable> = #mut_name #current_generics;

                fn choice(&self) -> Self::Choice {
                    self.__configurable_choice
                }
                fn set_choice(&mut self, choice: Self::Choice) {
                    self.__configurable_choice = choice;
                }

                fn current(&self) -> Self::Ref<'_> {
                    match self.__configurable_choice {
                        #(#current_arms),*
                    }
                }

                fn current_mut(&mut self) -> Self::Mut<'_> {
                    match self.__configurable_choice {
                        #(#current_mut_arms),*
                    }
                }
            }
        };
    };

    quote! {
        #choice
        #derive_named_choice

        #my_ref
        #my_mut

        #st

        #imp
    }
}
