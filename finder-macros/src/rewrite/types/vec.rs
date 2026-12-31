use proc_macro2::TokenStream;
use quote::quote;
use syn::{Type, parse_quote};

use crate::rewrite::getter_plan::GetterPlan;

/// Builds a terminal slice plan for a `Vec` field.
pub(in crate::rewrite) fn build_vec_plan(element_ty: &Type, value: TokenStream) -> GetterPlan {
    GetterPlan {
        return_ty: parse_quote!(&[#element_ty]),
        body: quote!((#value).as_slice()),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn vec_is_terminal_and_keeps_element_type() {
        let plan = plan_for("Vec<String>");

        assert_eq!(tokens(&plan.return_ty), tokens(quote!(&[String])));
        assert_eq!(
            plan.body.to_string(),
            tokens(quote!((&self.field).as_slice()))
        );
    }
}
