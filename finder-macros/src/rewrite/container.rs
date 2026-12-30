use proc_macro2::TokenStream;
use quote::quote;
use syn::Type;

use crate::rewrite::{AccessorIdents, generic_type_args, single_type_arg};

/// Rewrites a `Vec<T>` getter to return a slice of its element type.
pub(crate) fn rewrite_vec_getter(ty: &Type, idents: AccessorIdents<'_>) -> Option<TokenStream> {
    let AccessorIdents { getter, field } = idents;

    // Require Vec to contain exactly one type argument.
    let inner_ty = single_type_arg(generic_type_args(ty, &["Vec"])?)?;

    Some(quote! {
        pub fn #getter(&self) -> &[#inner_ty] {
            self.#field.as_slice()
        }
    })
}
