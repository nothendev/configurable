use proc_macro2::TokenStream;
use quote::quote;

mod configurable;
mod choice_configurable;
mod named_choice;

#[proc_macro_derive(Configurable, attributes(range, default, tree))]
pub fn derive_configurable(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    configurable::configurable(input.into()).into()
}

#[proc_macro_attribute]
pub fn choice_configurable(attrs: proc_macro::TokenStream, input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    choice_configurable::choice_configurable(input.into(), attrs.into()).into()
}

#[proc_macro_derive(NamedChoice, attributes(name))]
pub fn derive_named_choice(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    named_choice::named_choice(input.into()).into()
}
