use proc_macro2::TokenStream;
use quote::quote;

mod configurable;
mod named_choice;

#[proc_macro_derive(Configurable, attributes(range, default, tree, choice))]
pub fn derive_configurable(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    configurable::configurable(input.into()).into()
}

#[proc_macro_derive(NamedChoice, attributes(name))]
pub fn derive_named_choice(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    named_choice::named_choice(input.into()).into()
}
