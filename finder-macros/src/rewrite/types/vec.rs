//! Getter planning for `Vec<T>` fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Type, parse_quote};

use crate::rewrite::getter_plan::GetterPlan;

/// Builds a slice getter plan for a `Vec<T>` field.
///
/// The return type preserves `element_ty` as `&[T]`, and the body borrows the
/// field through `Vec::as_slice`.
pub(in crate::rewrite) fn build_vec_plan(element_ty: &Type, value: TokenStream) -> GetterPlan {
    // Borrow a slice view from the Vec field.
    GetterPlan {
        return_ty: parse_quote!(&[#element_ty]),
        body: quote!(#value.as_slice()),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn vec_is_terminal_and_keeps_element_type() {
        // Build a plan for a Vec of owned strings.
        let plan = plan_for("Vec<String>");

        // Check that the return type preserves the element type and borrows a slice.
        assert_eq!(tokens(&plan.return_ty), tokens(quote!(&[String])));
        assert_eq!(plan.body.to_string(), tokens(quote!(self.field.as_slice())));
    }
}
