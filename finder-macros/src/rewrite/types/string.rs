//! Getter planning for `String` fields.

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

use crate::rewrite::getter_plan::GetterPlan;

/// Builds a `&str` getter plan for a `String` field.
///
/// The generated body borrows the field through `String::as_str`.
pub(in crate::rewrite) fn build_string_plan(value: TokenStream) -> GetterPlan {
    // Borrow a string slice from the String field.
    GetterPlan {
        return_ty: parse_quote!(&str),
        body: quote!(#value.as_str()),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::rewrite::tests::{plan_for, tokens};

    #[test]
    fn string_accepts_bare_and_standard_paths() {
        // List bare and fully qualified String spellings.
        let cases = ["String", "std::string::String", "alloc::string::String"];

        // Verify each spelling produces the same string-slice view.
        for source in cases {
            // Build the plan for the current field type spelling.
            let plan = plan_for(source);

            // Check the str return type and as_str body.
            assert_eq!(tokens(&plan.return_ty), tokens(quote!(&str)), "{source}");
            assert_eq!(
                plan.body.to_string(),
                tokens(quote!(self.field.as_str())),
                "{source}"
            );
        }
    }
}
