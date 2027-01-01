//! Getter planning for tuple fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Token, Type, parse_quote, punctuated::Punctuated};

use crate::rewrite::{build_plan::build_plan, getter_plan::GetterPlan};

/// Builds a getter plan for a tuple field.
///
/// Each element type is planned recursively from its tuple-position projection,
/// and the resulting element return types and bodies are assembled into a new
/// tuple. Empty tuples are not handled by the classifier.
pub(in crate::rewrite) fn build_tuple_plan(
    elements: &Punctuated<Type, Token![,]>,
    value: TokenStream,
) -> GetterPlan {
    // Rewrite each element from its place inside the tuple.
    let (return_tys, bodies): (Vec<Type>, Vec<TokenStream>) = elements
        .iter()
        .enumerate()
        .map(|(position, element_ty)| {
            let index = syn::Index::from(position);
            let element_value = quote!(#value.#index);
            let plan = build_plan(element_ty, element_value);

            (plan.return_ty, plan.body)
        })
        .unzip();

    // Return the tuple of element return types and rewritten bodies.
    GetterPlan {
        return_ty: parse_quote!((#(#return_tys,)*)),
        body: quote!((#(#bodies,)*)),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn tuple_returns_tuple_of_element_views() {
        // Build a plan for a tuple containing String and Vec elements.
        let plan = plan_for("(String, Vec<u8>)");

        // Check that each tuple element receives its specialized view.
        assert_eq!(tokens(&plan.return_ty), tokens(quote!((&str, &[u8],))));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote! {
                (self.field.0.as_str(), self.field.1.as_slice(),)
            })
        );
    }
}
