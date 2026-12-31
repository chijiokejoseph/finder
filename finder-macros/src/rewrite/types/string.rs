use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use crate::rewrite::getter_plan::GetterPlan;

/// Builds a `&str` plan for a `String` field.
pub(in crate::rewrite) fn build_string_plan(value: TokenStream) -> GetterPlan {
    GetterPlan {
        return_ty: parse_quote!(&str),
        body: quote!((#value).as_str()),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn string_accepts_bare_and_standard_paths() {
        let cases = ["String", "std::string::String", "alloc::string::String"];

        for source in cases {
            let plan = plan_for(source);

            assert_eq!(tokens(&plan.return_ty), tokens(quote!(&str)), "{source}");
            assert_eq!(
                plan.body.to_string(),
                tokens(quote!((&self.field).as_str())),
                "{source}"
            );
        }
    }
}
