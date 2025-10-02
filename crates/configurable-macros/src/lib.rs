use proc_macro2::TokenStream;
use quote::quote;

mod configurable;

#[proc_macro_derive(Configurable)]
pub fn derive_configurable(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    configurable::configurable(input.into()).into()
}
