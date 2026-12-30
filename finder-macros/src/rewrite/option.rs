use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

use crate::{
    is_copy_type,
    rewrite::{AccessorIdents, generic_type_args, single_type_arg},
};

/// Rewrites an `Option<T>` getter to return `Option<T>` or `Option<&T>`.
pub(crate) fn rewrite_option_getter(ty: &Type, idents: AccessorIdents<'_>) -> Option<TokenStream> {
    let AccessorIdents { getter, field } = idents;

    // Require a single type argument inside Option.
    let inner_ty = single_type_arg(generic_type_args(ty, &["Option"])?)?;

    // Return Copy inner values directly and borrow all other inner values.
    let getter_tokens = if is_copy_type(inner_ty) {
        quote! {
            pub fn #getter(&self) -> Option<#inner_ty> {
                self.#field.as_ref().copied()
            }
        }
    } else {
        quote! {
            pub fn #getter(&self) -> Option<&#inner_ty> {
                self.#field.as_ref()
            }
        }
    };

    Some(getter_tokens)
}
